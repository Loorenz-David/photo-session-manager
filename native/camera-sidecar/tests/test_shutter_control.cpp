// CR19·C1–C3 (FH1–FH3, NR1–NR4): ShutterControl over a scripted camera on a manual clock.
//
// The fake records each call with its clock time. The clock moves only when the fake is asked to
// wait (the AF wait, the exposure wait, the 35 ms press), to the earlier of the deadline and the
// next scripted event. Nothing here says how the Sony SDK or the a7R V behave (the try-out does).
#include <functional>
#include <map>
#include <string>
#include <vector>

#include "crlab/shutter_control.hpp"
#include "mini_test.hpp"

using namespace crlab;

namespace {

struct Call {
  std::string name;
  int64_t at;
};

struct FakeOps : ShutterOps {
  int64_t clock = 0;
  std::vector<Call> calls;
  std::multimap<int64_t, std::function<void()>> timeline;
  // One entry per wait_af call in order: {ms after the wait started, verdict}; none = no verdict.
  std::vector<std::pair<int64_t, int>> verdicts;
  size_t waits_af = 0;
  // Press n (0-based) is exposed this many ms after its release (absent or < 0: not exposed).
  std::vector<int64_t> expose_after_release;
  // The AF wait n (0-based) sees an exposure this many ms after it started.
  std::map<size_t, int64_t> expose_in_af_wait;
  size_t presses = 0;
  std::function<void()> on_exposure;

  int64_t now_ms() override { return clock; }
  void fire_next() {
    auto it = timeline.begin();
    if (it->first > clock) clock = it->first;
    auto fn = it->second;
    timeline.erase(it);
    fn();
  }
  void advance_to(int64_t t) {
    while (!timeline.empty() && timeline.begin()->first <= t) fire_next();
    if (t > clock) clock = t;
  }
  uint32_t s1(bool lock) override {
    calls.push_back({lock ? "s1(true)" : "s1(false)", clock});
    return 0;
  }
  int wait_af(int timeout_ms, bool) override {
    calls.push_back({"wait_af", clock});
    int64_t start = clock;
    size_t n = waits_af++;
    auto in_wait = expose_in_af_wait.find(n);
    if (in_wait != expose_in_af_wait.end()) timeline.emplace(start + in_wait->second, on_exposure);
    if (n < verdicts.size() && verdicts[n].second != 0 && verdicts[n].first <= timeout_ms) {
      advance_to(start + verdicts[n].first);
      return verdicts[n].second;
    }
    advance_to(start + timeout_ms);
    return 0;
  }
  PressResult press() override {
    calls.push_back({"press", clock});
    size_t n = presses++;
    advance_to(clock + 35);
    if (n < expose_after_release.size() && expose_after_release[n] >= 0)
      timeline.emplace(clock + expose_after_release[n], on_exposure);
    return {};
  }
  bool wait_until(int64_t deadline_ms, const std::function<bool()>& done) override {
    while (true) {
      if (done()) return true;
      if (timeline.empty() || timeline.begin()->first > deadline_ms) {
        advance_to(deadline_ms);
        return done();
      }
      fire_next();
    }
  }
  bool focus_point_movable() override { return true; }
  bool set_focus_point(int, int, int64_t*, uint32_t*) override {
    calls.push_back({"point", clock});
    return true;
  }
};

struct Ev {
  std::string name;
  std::string json;
  int64_t at;
};

struct Sink : EventSink {
  FakeOps* ops = nullptr;
  std::vector<Ev> events;
  void emit(const std::string& e, const Fields& f) override { events.push_back({e, f.encode_object(), ops->clock}); }
  std::vector<Ev> named(const std::string& e) const {
    std::vector<Ev> out;
    for (const auto& x : events)
      if (x.name == e) out.push_back(x);
    return out;
  }
};

bool has(const std::string& json, const std::string& frag) { return json.find(frag) != std::string::npos; }

struct Rig {
  FakeOps ops;
  Sink sink;
  ShutterControl control{ops, sink};
  Rig() {
    sink.ops = &ops;
    ops.on_exposure = [this] { control.notify_exposure("usb"); };
  }
  // C1(a)'s fixture: focus job (af=1) whose verdict `focused` comes at +120 ms.
  void hold(const std::string& id = "f1") {
    ops.verdicts.push_back({120, kAfFocused});
    control.run_focus(FocusJob{320, 240, true, id});
  }
  int count(const std::string& name, size_t from = 0) const {
    int n = 0;
    for (size_t i = from; i < ops.calls.size(); ++i) n += ops.calls[i].name == name;
    return n;
  }
  std::vector<Call> calls_named(const std::string& name, size_t from = 0) const {
    std::vector<Call> out;
    for (size_t i = from; i < ops.calls.size(); ++i)
      if (ops.calls[i].name == name) out.push_back(ops.calls[i]);
    return out;
  }
  std::vector<std::string> names(size_t from = 0) const {
    std::vector<std::string> out;
    for (size_t i = from; i < ops.calls.size(); ++i) out.push_back(ops.calls[i].name);
    return out;
  }
  // The release of press n: the press call's time + 35 ms.
  int64_t release(size_t n, size_t from = 0) const { return calls_named("press", from).at(n).at + 35; }
};

using Names = std::vector<std::string>;

}  // namespace

// ---------------------------------------------------------------- C1: the hold (FH1, FH2)

TEST_CASE("cr19_c1a_focused_focus_job_keeps_the_half_press") {
  Rig r;
  r.hold();
  CHECK((r.names() == Names{"point", "s1(true)", "wait_af"}));
  for (int64_t t : {1000, 5000, 9000, 120 + 9999}) {
    r.ops.advance_to(t);
    CHECK(!r.control.tick_due());
    r.control.tick();
  }
  CHECK_EQ(r.count("s1(false)"), 0);
  CHECK_EQ(r.sink.events.size(), size_t(2));
  CHECK_EQ(r.sink.events[0].name, std::string("focus.result"));
  CHECK(has(r.sink.events[0].json, "\"af\":\"focused\""));
  CHECK_EQ(r.sink.events[1].name, std::string("focus.hold"));
  CHECK(has(r.sink.events[1].json, "\"state\":\"started\""));
  CHECK(has(r.sink.events[1].json, "\"cmd_id\":\"f1\""));
}

TEST_CASE("cr19_c1b_a_new_tap_ends_the_hold") {
  Rig r;
  r.hold("f1");
  size_t from = r.ops.calls.size();
  r.ops.advance_to(2000);
  r.hold("f2");
  // The old hold's unlock comes before the new point and the new half-press.
  CHECK((r.names(from) == Names{"s1(false)", "point", "s1(true)", "wait_af"}));
  auto ends = r.sink.named("focus.hold");
  CHECK_EQ(ends.size(), size_t(3));  // f1 started, f1 ended, f2 started
  CHECK(has(ends[1].json, "\"state\":\"ended\""));
  CHECK(has(ends[1].json, "\"cmd_id\":\"f1\""));
  CHECK(has(ends[1].json, "\"reason\":\"new_focus\""));
}

TEST_CASE("cr19_c1c_the_hold_ends_after_10_s") {
  Rig r;
  r.hold();
  int64_t since = 120;
  r.ops.advance_to(since + 9999);
  r.control.tick();
  CHECK_EQ(r.count("s1(false)"), 0);
  r.ops.advance_to(since + 10000);
  CHECK(r.control.tick_due());
  r.control.tick();
  r.control.tick();
  auto unlocks = r.calls_named("s1(false)");
  CHECK_EQ(unlocks.size(), size_t(1));
  CHECK_EQ(unlocks[0].at, since + 10000);
  auto ends = r.sink.named("focus.hold");
  CHECK(has(ends.back().json, "\"reason\":\"timeout\""));
  CHECK(has(ends.back().json, "\"held_ms\":10000"));
}

TEST_CASE("cr19_c1d_the_live_view_stopping_ends_the_hold") {
  Rig r;
  r.hold();
  r.ops.advance_to(3000);
  r.control.end_hold("live_stopped");
  r.control.end_hold("live_stopped");
  CHECK_EQ(r.count("s1(false)"), 1);
  CHECK(has(r.sink.named("focus.hold").back().json, "\"reason\":\"live_stopped\""));
  CHECK(!r.control.held());
}

TEST_CASE("cr19_c1e_the_camera_letting_go_ends_the_hold_at_the_tick") {
  Rig r;
  r.hold();
  r.ops.advance_to(1000);
  r.control.notify_af_status(kAfUnlocked);
  CHECK_EQ(r.count("s1(false)"), 0);  // nothing written inside the notification
  r.control.tick();
  CHECK_EQ(r.count("s1(false)"), 1);
  CHECK(has(r.sink.named("focus.hold").back().json, "\"reason\":\"camera_unlocked\""));
  // The fallback: a capture with af=0 now focuses before its press.
  size_t from = r.ops.calls.size();
  r.ops.verdicts.push_back({100, kAfFocused});
  r.ops.expose_after_release = {200};
  r.control.capture("c1", false, "usb");
  CHECK((r.names(from) == Names{"s1(true)", "wait_af", "press", "s1(false)"}));
}

TEST_CASE("cr19_c1f_the_cameras_own_shutter_ends_the_hold") {
  Rig r;
  r.hold();
  r.ops.advance_to(1500);
  r.control.notify_exposure("usb");
  CHECK_EQ(r.count("s1(false)"), 0);
  auto exposed = r.sink.named("capture.exposed");
  CHECK_EQ(exposed.size(), size_t(1));
  CHECK(has(exposed[0].json, "\"association\":\"none"));
  CHECK(!has(exposed[0].json, "capture_id"));
  r.control.tick();
  CHECK_EQ(r.count("s1(false)"), 1);
  CHECK(has(r.sink.named("focus.hold").back().json, "\"reason\":\"exposure\""));
}

TEST_CASE("cr19_c1g_no_focus_found_no_hold") {
  Rig r;
  r.ops.verdicts.push_back({200, kAfNotFocused});
  r.control.run_focus(FocusJob{10, 10, true, "f1"});
  CHECK((r.names() == Names{"point", "s1(true)", "wait_af", "s1(false)"}));
  CHECK_EQ(r.calls_named("s1(false)")[0].at, 200);  // right after its wait
  size_t from = r.ops.calls.size();
  r.ops.verdicts.push_back({0, 0});  // no verdict: the 3 000 ms wait ends
  int64_t start = r.ops.clock;
  r.control.run_focus(FocusJob{10, 10, true, "f2"});
  CHECK((r.names(from) == Names{"point", "s1(true)", "wait_af", "s1(false)"}));
  CHECK_EQ(r.calls_named("s1(false)", from)[0].at, start + 3000);
  CHECK(r.sink.named("focus.hold").empty());
  CHECK(!r.control.held());
}

// ---------------------------------------------------------------- C2: the shutter (FH3, NR1–NR3)

TEST_CASE("cr19_c2a_a_shutter_on_a_held_focus_fires_at_once") {
  Rig r;
  r.hold();
  size_t from = r.ops.calls.size();
  r.ops.expose_after_release = {200};
  r.control.capture("c1", false, "usb");
  CHECK((r.names(from) == Names{"press", "s1(false)"}));
  int64_t exposed_at = r.release(0, from) + 200;
  CHECK(r.calls_named("s1(false)", from)[0].at >= exposed_at);
  CHECK_EQ(r.sink.named("capture.exposed")[0].at, exposed_at);
  CHECK(has(r.sink.named("focus.hold").back().json, "\"reason\":\"shutter\""));
  CHECK(r.sink.named("capture.retry_af").empty());
  CHECK(r.sink.named("capture.not_exposed").empty());
  CHECK_EQ(r.count("press"), 1);
  CHECK(has(r.sink.named("capture.requested")[0].json, "\"held\":true"));
}

TEST_CASE("cr19_c2b_no_exposure_in_1_5_s_presses_again_with_focusing") {
  Rig r;
  r.hold();
  size_t from = r.ops.calls.size();
  r.ops.verdicts.push_back({120, kAfFocused});  // the retry's AF wait
  r.ops.expose_after_release = {-1, 300};
  r.control.capture("c1", false, "usb");
  CHECK((r.names(from) == Names{"press", "s1(false)", "s1(true)", "wait_af", "press", "s1(false)"}));
  int64_t release1 = r.release(0, from);
  auto unlocks = r.calls_named("s1(false)", from);
  CHECK_EQ(unlocks[0].at, release1 + 1500);                       // the hold ends at the bound
  CHECK_EQ(r.calls_named("s1(true)", from)[0].at, release1 + 1500);  // the retry starts there
  auto retry = r.sink.named("capture.retry_af");
  CHECK_EQ(retry.size(), size_t(1));
  CHECK(has(retry[0].json, "\"capture_id\":\"c1\""));
  CHECK(has(retry[0].json, "\"skipped\":false"));
  CHECK(has(retry[0].json, "\"waited_ms\":1500"));
  int64_t release2 = r.release(1, from);
  CHECK_EQ(unlocks[1].at, release2 + 1000);
  CHECK_EQ(r.count("press"), 2);
  CHECK(r.sink.named("capture.not_exposed").empty());
  auto exposed = r.sink.named("capture.exposed");
  CHECK_EQ(exposed.size(), size_t(1));
  CHECK(has(exposed[0].json, "\"capture_id\":\"c1\""));
}

TEST_CASE("cr19_c2c_never_exposed_is_reported_after_the_second_press") {
  Rig r;
  r.hold();
  size_t from = r.ops.calls.size();
  r.ops.verdicts.push_back({120, kAfFocused});
  r.control.capture("c1", false, "usb");
  CHECK_EQ(r.count("press"), 2);
  int64_t release2 = r.release(1, from);
  auto missing = r.sink.named("capture.not_exposed");
  CHECK_EQ(missing.size(), size_t(1));
  CHECK(has(missing[0].json, "\"capture_id\":\"c1\""));
  CHECK(has(missing[0].json, "\"retried\":true"));
  CHECK_EQ(missing[0].at, release2 + 1500);
  CHECK(r.ops.calls.back().at <= missing[0].at);  // no call after it
  CHECK_EQ(r.ops.calls.back().name, std::string("s1(false)"));
}

TEST_CASE("cr19_c2d_a_late_first_press_skips_the_second") {
  Rig r;
  r.hold();  // wait_af #0
  size_t from = r.ops.calls.size();
  r.ops.verdicts.push_back({600, kAfFocused});  // wait_af #1: the retry's
  r.ops.expose_in_af_wait[1] = 400;
  r.control.capture("c1", false, "usb");
  CHECK_EQ(r.count("press"), 1);
  CHECK((r.names(from) == Names{"press", "s1(false)", "s1(true)", "wait_af", "s1(false)"}));
  auto retry = r.sink.named("capture.retry_af");
  CHECK_EQ(retry.size(), size_t(1));
  CHECK(has(retry[0].json, "\"skipped\":true"));
  CHECK(r.sink.named("capture.not_exposed").empty());
  auto exposed = r.sink.named("capture.exposed");
  CHECK_EQ(exposed.size(), size_t(1));
  CHECK(has(exposed[0].json, "\"capture_id\":\"c1\""));
}

TEST_CASE("cr19_c2e_af_0_without_a_hold_focuses_first") {
  Rig r;
  r.ops.verdicts.push_back({100, kAfFocused});
  r.control.capture("c2", false, "usb");
  CHECK((r.names() == Names{"s1(true)", "wait_af", "press", "s1(false)"}));
  auto af = r.sink.named("capture.af");
  CHECK_EQ(af.size(), size_t(1));
  CHECK(has(af[0].json, "\"reason\":\"no_hold\""));
  CHECK_EQ(r.count("press"), 1);
  auto missing = r.sink.named("capture.not_exposed");
  CHECK_EQ(missing.size(), size_t(1));
  CHECK(has(missing[0].json, "\"retried\":false"));
  CHECK_EQ(missing[0].at, r.release(0) + 1500);
}

TEST_CASE("cr19_c2f_af_1_keeps_the_focusing_path") {
  Rig r;
  r.ops.verdicts.push_back({100, kAfFocused});
  r.ops.expose_after_release = {250};
  r.control.capture("c3", true, "usb");
  CHECK((r.names() == Names{"s1(true)", "wait_af", "press", "s1(false)"}));
  CHECK_EQ(r.calls_named("s1(false)")[0].at, r.release(0) + 1000);
  CHECK_EQ(r.count("press"), 1);
  CHECK(r.sink.named("capture.retry_af").empty());
  CHECK(r.sink.named("capture.not_exposed").empty());
  CHECK(!has(r.sink.named("capture.af")[0].json, "no_hold"));
}

// ---------------------------------------------------------------- C3: the association (NR4)

TEST_CASE("cr19_c3a_the_retrys_second_exposure_names_the_capture") {
  Rig r;
  r.hold();
  r.ops.verdicts.push_back({120, kAfFocused});
  r.ops.expose_after_release = {-1, 300};
  r.control.capture("c1", false, "usb");
  int64_t exposed_at = r.sink.named("capture.exposed")[0].at;
  r.ops.advance_to(exposed_at + 2999);
  r.control.notify_exposure("usb");
  r.ops.advance_to(exposed_at + 3001);
  r.control.notify_exposure("usb");
  auto exposed = r.sink.named("capture.exposed");
  CHECK_EQ(exposed.size(), size_t(3));
  CHECK(has(exposed[1].json, "\"capture_id\":\"c1\""));
  CHECK(has(exposed[1].json, "\"association\":\"retry_second\""));
  CHECK(has(exposed[2].json, "\"association\":\"none"));
  CHECK(!has(exposed[2].json, "capture_id"));
}

TEST_CASE("cr19_c3b_a_capture_reported_not_exposed_is_forgotten") {
  Rig r;
  r.hold();
  r.ops.verdicts.push_back({120, kAfFocused});
  r.control.capture("c1", false, "usb");
  CHECK_EQ(r.sink.named("capture.not_exposed").size(), size_t(1));
  r.ops.advance_to(r.ops.clock + 500);
  r.control.notify_exposure("usb");
  auto exposed = r.sink.named("capture.exposed");
  CHECK_EQ(exposed.size(), size_t(1));
  CHECK(has(exposed[0].json, "\"association\":\"none"));
  CHECK(!has(exposed[0].json, "capture_id"));
}

int main() { return mt_run_all(); }
