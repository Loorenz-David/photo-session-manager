// CR19: the focus hold, the shutter, the retry with focusing, the bound and the exposure
// association (FH1–FH3, NR1–NR4). See include/crlab/shutter_control.hpp.
#include "crlab/shutter_control.hpp"

#include <algorithm>
#include <chrono>
#include <thread>
#include <vector>

namespace crlab {

int64_t RealtimeShutterOps::now_ms() { return monotonic_ms(); }

bool RealtimeShutterOps::wait_until(int64_t deadline_ms, const std::function<bool()>& done) {
  while (true) {
    if (done()) return true;
    int64_t now = monotonic_ms();
    if (now >= deadline_ms) return done();
    std::this_thread::sleep_for(std::chrono::milliseconds(std::min<int64_t>(5, deadline_ms - now)));
  }
}

namespace {
const char* af_name(int verdict) {
  return verdict == kAfFocused ? "focused" : verdict == kAfNotFocused ? "not_focused" : "no_af_report";
}
}  // namespace

ShutterControl::ShutterControl(ShutterOps& ops, EventSink& log) : ops_(ops), log_(log) {}

bool ShutterControl::held() {
  std::lock_guard<std::mutex> lk(mu_);
  return hold_.has_value();
}

// ------------------------------------------------------------------ the hold (FH1, FH2)

void ShutterControl::end_hold_locked_out(const std::string& reason) {
  Hold h;
  {
    std::lock_guard<std::mutex> lk(mu_);
    if (!hold_) return;
    h = *hold_;
    hold_.reset();
  }
  ops_.s1(false);  // exactly once per hold
  log_.emit("focus.hold", Fields().str("state", "ended").str("cmd_id", h.cmd_id).str("reason", reason)
                              .num("held_ms", ops_.now_ms() - h.since));
}

void ShutterControl::end_hold(const std::string& reason) { end_hold_locked_out(reason); }

bool ShutterControl::tick_due() {
  int64_t now = ops_.now_ms();
  std::lock_guard<std::mutex> lk(mu_);
  return hold_ && !in_shutter_ && (!hold_->marked.empty() || now - hold_->since >= kFocusHoldMs);
}

void ShutterControl::tick() {
  int64_t now = ops_.now_ms();
  std::string reason;
  {
    std::lock_guard<std::mutex> lk(mu_);
    if (!hold_ || in_shutter_) return;
    if (!hold_->marked.empty()) reason = hold_->marked;
    else if (now - hold_->since >= kFocusHoldMs) reason = "timeout";
    else return;
  }
  end_hold_locked_out(reason);
}

void ShutterControl::run_focus(const FocusJob& job, const std::atomic<bool>* stopping) {
  auto stop_requested = [&] { return stopping && stopping->load(); };
  int64_t start = ops_.now_ms();
  end_hold_locked_out("new_focus");  // FH2: before the new point is set
  if (!ops_.focus_point_movable()) {
    log_.emit("focus.result", Fields().str("cmd_id", job.cmd_id).num("x", job.x).num("y", job.y)
                                  .str("af", "skipped").boolean("point_set", false).str("refused", "focus_area_not_movable")
                                  .num("point_ms", 0).num("af_ms", 0).num("total_ms", ops_.now_ms() - start));
    return;
  }
  int64_t point_ms = 0, af_ms = 0;
  uint32_t err = 0;
  bool point = ops_.set_focus_point(job.x, job.y, &point_ms, &err);
  std::string af = "skipped";
  bool keep = false;
  if (point && job.af && !stop_requested()) {
    int64_t t0 = ops_.now_ms();
    uint32_t e = ops_.s1(true);
    int verdict = ops_.wait_af(kAfTimeoutMs, true);
    af_ms = ops_.now_ms() - t0;
    af = af_name(verdict);
    // FH1: only a `focused` verdict on an accepted S1 lock keeps the half-press.
    keep = verdict == kAfFocused && e == 0 && !stop_requested();
    if (!keep) ops_.s1(false);
  }
  if (keep) {
    int64_t since = ops_.now_ms();
    std::lock_guard<std::mutex> lk(mu_);
    hold_ = Hold{job.cmd_id, since, ""};
  }
  log_.emit("focus.result", Fields().str("cmd_id", job.cmd_id).num("x", job.x).num("y", job.y).str("af", af)
                                .boolean("point_set", point).num("point_ms", point_ms).num("af_ms", af_ms)
                                .num("total_ms", ops_.now_ms() - start));
  if (keep) log_.emit("focus.hold", Fields().str("state", "started").str("cmd_id", job.cmd_id));
}

// ------------------------------------------------------------------ the capture (FH3, NR1–NR3)

bool ShutterControl::exposed(const std::string& capture_id) {
  std::lock_guard<std::mutex> lk(mu_);
  return current_ == capture_id && current_exposed_;
}

void ShutterControl::register_pending(const std::string& capture_id, int64_t requested_ms, int64_t released_ms) {
  std::lock_guard<std::mutex> lk(mu_);
  for (auto& p : pending_)
    if (p.capture_id == capture_id) {  // NR4: a retried capture keeps its one entry, released again
      p.released_ms = released_ms;
      return;
    }
  pending_.push_back({capture_id, requested_ms, released_ms});
  while (pending_.size() > 64) pending_.pop_front();
}

PressResult ShutterControl::press_and_ack(const std::string& capture_id, const std::string& requested_at,
                                          int64_t t0, CaptureResult& r) {
  {
    std::lock_guard<std::mutex> lk(mu_);
    ++presses_;
  }
  int64_t t_press = ops_.now_ms();
  PressResult p = ops_.press();
  r.ack_latency_ms = ops_.now_ms() - t_press;
  r.sdk_error = p.error_down != 0 ? p.error_down : p.error_up;
  r.ok = p.ok();
  log_.emit("capture.acknowledged", Fields()
                                        .str("capture_id", capture_id)
                                        .str("capture_requested_at", requested_at)
                                        .boolean("success", r.ok)
                                        .hex("sdk_error", r.sdk_error)
                                        .hex("sdk_error_down", p.error_down)
                                        .hex("sdk_error_up", p.error_up)
                                        .num("duration_ms", r.ack_latency_ms)
                                        .num("total_ms", ops_.now_ms() - t0)
                                        .str("note", "SDK acceptance only; see capture.exposed for the camera's confirmation"));
  return p;
}

void ShutterControl::focusing_tail(const std::string& capture_id, int64_t release_ms, bool s1_locked, bool retried) {
  if (s1_locked) {
    ops_.wait_until(release_ms + kS1ReleaseAfterMs, [] { return false; });
    ops_.s1(false);
  }
  if (ops_.wait_until(release_ms + kExposeWaitMs, [&] { return exposed(capture_id); })) return;
  {
    // NR3: drop the entry, unless the exposure slipped in after the wait.
    std::lock_guard<std::mutex> lk(mu_);
    if (current_exposed_) return;
    for (auto it = pending_.begin(); it != pending_.end(); ++it)
      if (it->capture_id == capture_id) {
        pending_.erase(it);
        break;
      }
  }
  log_.emit("capture.not_exposed", Fields().str("capture_id", capture_id).boolean("retried", retried)
                                       .num("waited_ms", ops_.now_ms() - release_ms));
}

CaptureResult ShutterControl::capture(const std::string& capture_id, bool af, const std::string& transport,
                                      int af_timeout_ms) {
  CaptureResult r;
  int64_t t0 = ops_.now_ms();
  std::string requested_at = iso_utc_now();
  bool held = false;
  std::string marked;
  {
    std::lock_guard<std::mutex> lk(mu_);
    held = hold_ && hold_->marked.empty();
    if (hold_ && !held) marked = hold_->marked;
    current_ = capture_id;
    current_exposed_ = false;
    presses_ = 0;
    tail_.reset();
    if (held) in_shutter_ = true;  // FH2: this capture owns the hold until FH3 ends it
  }
  if (!marked.empty()) end_hold_locked_out(marked);  // a callback's end, written by the lock holder
  log_.emit("capture.requested", Fields().str("capture_id", capture_id).str("transport", transport).boolean("af", af)
                                     .boolean("held", held));
  auto finish = [&] {
    std::lock_guard<std::mutex> lk(mu_);
    current_.clear();
    current_exposed_ = false;
  };
  auto drop = [&] {
    std::lock_guard<std::mutex> lk(mu_);
    for (auto it = pending_.begin(); it != pending_.end(); ++it)
      if (it->capture_id == capture_id) {
        pending_.erase(it);
        break;
      }
  };

  if (held) {
    // FH3: the press under the held S1, no focusing.
    register_pending(capture_id, t0, ops_.now_ms());
    PressResult p = press_and_ack(capture_id, requested_at, t0, r);
    int64_t release = ops_.now_ms();
    bool done = p.ok() && ops_.wait_until(release + kRetryAfAfterMs, [&] { return exposed(capture_id); });
    {
      std::lock_guard<std::mutex> lk(mu_);
      in_shutter_ = false;
    }
    end_hold_locked_out("shutter");
    if (!p.ok()) {  // the SDK refused the press: acknowledged success=false reports it
      drop();
      finish();
      return r;
    }
    if (done) {
      finish();
      return r;
    }
    // NR2: pressed again once, with focusing, same capture id.
    int64_t waited = ops_.now_ms() - release;
    uint32_t e = ops_.s1(true);
    int verdict = ops_.wait_af(af_timeout_ms, false);
    if (exposed(capture_id)) {  // the first press was only late
      ops_.s1(false);
      log_.emit("capture.retry_af", Fields().str("capture_id", capture_id).boolean("skipped", true)
                                        .num("waited_ms", waited).str("af_result", af_name(verdict)));
      finish();
      return r;
    }
    log_.emit("capture.retry_af", Fields().str("capture_id", capture_id).boolean("skipped", false)
                                      .num("waited_ms", waited).str("af_result", af_name(verdict)));
    register_pending(capture_id, t0, ops_.now_ms());
    PressResult p2 = press_and_ack(capture_id, requested_at, t0, r);
    int64_t release2 = ops_.now_ms();
    if (!p2.ok()) {
      if (e == 0) ops_.s1(false);
      drop();
      finish();
      return r;
    }
    focusing_tail(capture_id, release2, e == 0, true);
    finish();
    return r;
  }

  // NR1 (ii), (iii): the focusing path.
  uint32_t e = ops_.s1(true);
  int verdict = ops_.wait_af(af_timeout_ms, false);
  Fields f;
  f.str("capture_id", capture_id).hex("s1_error", e).str("af_result", af_name(verdict))
      .num("duration_ms", ops_.now_ms() - t0).str("note", "no_af_report is expected in manual focus");
  if (!af) f.str("reason", "no_hold");
  log_.emit("capture.af", f);
  register_pending(capture_id, t0, ops_.now_ms());
  PressResult p = press_and_ack(capture_id, requested_at, t0, r);
  int64_t release = ops_.now_ms();
  if (!p.ok()) {
    if (e == 0) ops_.s1(false);
    drop();
    finish();
    return r;
  }
  focusing_tail(capture_id, release, e == 0, false);
  finish();
  return r;
}

// ------------------------------------------------------------------ callbacks (state only)

void ShutterControl::notify_af_status(int status) {
  if (status != kAfUnlocked) return;
  std::lock_guard<std::mutex> lk(mu_);
  if (hold_ && !in_shutter_ && hold_->marked.empty()) hold_->marked = "camera_unlocked";
}

void ShutterControl::notify_exposure(const std::string& transport) {
  int64_t now = ops_.now_ms();
  std::string cid;
  bool retry_second = false;
  int64_t since_request = -1, since_release = -1, since_exposure = -1;
  std::vector<std::string> missing;
  {
    std::lock_guard<std::mutex> lk(mu_);
    // The most recent release at or before now; earlier unmatched releases were overtaken by a
    // later exposure, so they did not expose (provisional).
    int pick = -1;
    for (int i = static_cast<int>(pending_.size()) - 1; i >= 0; --i)
      if (pending_[i].released_ms <= now) {
        pick = i;
        break;
      }
    if (pick >= 0) {
      cid = pending_[pick].capture_id;
      since_request = now - pending_[pick].requested_ms;
      since_release = now - pending_[pick].released_ms;
      for (int i = 0; i < pick; ++i) missing.push_back(pending_[i].capture_id);
      pending_.erase(pending_.begin(), pending_.begin() + pick + 1);
      if (cid == current_) {
        current_exposed_ = true;
        if (presses_ >= 2) tail_ = Tail{cid, now};  // NR4: both presses may fire
      }
    } else {
      if (tail_ && now - tail_->exposed_ms <= kRetryTailMs) {
        cid = tail_->capture_id;
        since_exposure = now - tail_->exposed_ms;
        retry_second = true;
      }
      tail_.reset();
      // FH2: the camera's own shutter ends a hold (the unlock waits for the tick).
      if (hold_ && !in_shutter_ && hold_->marked.empty()) hold_->marked = "exposure";
    }
  }
  for (const auto& m : missing)
    log_.emit("capture.exposure_missing", Fields().str("capture_id", m).boolean("success", false)
                                              .str("reason", "a later capture was exposed first; this release produced no capture notification")
                                              .str("association", "latest_release_provisional"));
  Fields f;
  f.boolean("success", true).str("transport", transport).str("source_notification", "CrNotify_Captured_Event");
  if (retry_second)
    f.str("capture_id", cid).num("ms_since_exposure", since_exposure).str("association", "retry_second");
  else if (!cid.empty())
    f.str("capture_id", cid).num("ms_since_capture_request", since_request).num("ms_since_release", since_release)
        .str("association", "latest_release_provisional");
  else
    f.str("association", "none: no SDK capture pending (camera-initiated?)");
  log_.emit("capture.exposed", f);
}

void ShutterControl::clear() {
  std::lock_guard<std::mutex> lk(mu_);
  pending_.clear();
  tail_.reset();
  hold_.reset();  // the session is gone: nothing is written to it
}

}  // namespace crlab
