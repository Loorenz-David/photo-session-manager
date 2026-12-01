// CR19 (FH1–FH3, NR1–NR4): one class decides every half-press, press, wait and report of the
// focus job and the capture, through an operations interface. The SDK build implements the
// operations with CameraSession; the stub build's ctest drives them with a scripted fake on a
// manual clock. No Sony type appears here.
#pragma once

#include <atomic>
#include <cstdint>
#include <deque>
#include <functional>
#include <mutex>
#include <optional>
#include <string>

#include "crlab/camera.hpp"
#include "crlab/json_log.hpp"
#include "crlab/liveview.hpp"

namespace crlab {

constexpr int64_t kFocusHoldMs = 10000;      // FH2: the longest hold
constexpr int64_t kRetryAfAfterMs = 1500;    // NR2: a press without focusing and no exposure by then is pressed again
constexpr int64_t kExposeWaitMs = 1500;      // NR3: a focusing press's bound
constexpr int64_t kRetryTailMs = 3000;       // NR4: a retried capture's second exposure
constexpr int kAfTimeoutMs = 3000;           // the AF verdict wait (focus job and capture)
constexpr int64_t kS1ReleaseAfterMs = 1000;  // a focusing press lets go of S1 this long after its release

// AF verdicts as the camera reports them (CrWarningExt_AFStatus).
constexpr int kAfUnlocked = 1;
constexpr int kAfFocused = 2;
constexpr int kAfNotFocused = 3;

struct PressResult {
  uint32_t error_down = 0;
  uint32_t error_up = 0;
  bool ok() const { return error_down == 0 && error_up == 0; }
};

// What the control asks of the camera. Every call is made by the thread holding ActionLock
// (never from an SDK callback).
struct ShutterOps {
  virtual ~ShutterOps() = default;
  virtual int64_t now_ms() = 0;
  // The S1 (half-press) write: 0 = accepted, else the SDK error.
  virtual uint32_t s1(bool lock) = 0;
  // The AF verdict reported after the latest s1(true): kAfFocused, kAfNotFocused, or 0 when none
  // came within timeout_ms (or, when cancellable, the live view stopped).
  virtual int wait_af(int timeout_ms, bool cancellable) = 0;
  // The full press: Release down, 35 ms, Release up. Returns at the release.
  virtual PressResult press() = 0;
  // Waits until done() holds or the clock reaches deadline_ms; returns done().
  virtual bool wait_until(int64_t deadline_ms, const std::function<bool()>& done) = 0;
  // The focus job's point: whether the focus area takes a point, and the point write (FC4a).
  virtual bool focus_point_movable() = 0;
  virtual bool set_focus_point(int x, int y, int64_t* verify_ms, uint32_t* sdk_error) = 0;
};

// Real-time clock and wait for the SDK build and the stub (polling, 5 ms).
struct RealtimeShutterOps : ShutterOps {
  int64_t now_ms() override;
  bool wait_until(int64_t deadline_ms, const std::function<bool()>& done) override;
};

class ShutterControl {
 public:
  ShutterControl(ShutterOps& ops, EventSink& log);
  ShutterControl(const ShutterControl&) = delete;
  ShutterControl& operator=(const ShutterControl&) = delete;

  // --- under ActionLock ---------------------------------------------------------------------
  // A focus job: ends a hold (`new_focus`), sets the point, and with af=1 half-presses; a
  // `focused` verdict keeps S1 locked and starts the hold (FH1). Emits focus.result, focus.hold.
  void run_focus(const FocusJob& job, const std::atomic<bool>* stopping = nullptr);
  // A capture (NR1): on a live hold the press without focusing (FH3) and, if no exposure came,
  // the press again with focusing once (NR2); otherwise the focusing path. Ends with the
  // exposure or `capture.not_exposed` (NR3).
  CaptureResult capture(const std::string& capture_id, bool af, const std::string& transport,
                        int af_timeout_ms = kAfTimeoutMs);
  // Ends a hold that timed out or that a callback marked (FH2). Focus thread, every ≤ 25 ms.
  void tick();
  // Ends a live hold now with `reason` (the live view stopping).
  void end_hold(const std::string& reason);

  // --- any thread -----------------------------------------------------------------------
  // True when tick() would end the hold (so the focus thread takes ActionLock only then).
  bool tick_due();
  bool held();

  // --- SDK callbacks: state only, no camera call ----------------------------------------
  void notify_af_status(int status);
  // An exposure notification: associates it (latest release, NR4) and emits capture.exposed.
  void notify_exposure(const std::string& transport);
  // The session ended: pending captures and the retry tail are forgotten.
  void clear();

 private:
  struct Pending {
    std::string capture_id;
    int64_t requested_ms;
    int64_t released_ms;
  };
  struct Hold {
    std::string cmd_id;
    int64_t since;
    std::string marked;  // a reason set by a callback; the unlock waits for the tick
  };
  struct Tail {
    std::string capture_id;
    int64_t exposed_ms;
  };

  void end_hold_locked_out(const std::string& reason);  // writes S1 Unlocked once, emits the end
  bool exposed(const std::string& capture_id);
  void register_pending(const std::string& capture_id, int64_t requested_ms, int64_t released_ms);
  PressResult press_and_ack(const std::string& capture_id, const std::string& requested_at, int64_t t0,
                            CaptureResult& r);
  // The focusing press's tail: S1 unlock 1 000 ms after the release (when locked), then the bound.
  void focusing_tail(const std::string& capture_id, int64_t release_ms, bool s1_locked, bool retried);

  ShutterOps& ops_;
  EventSink& log_;
  std::mutex mu_;  // guards everything below; never held across an ops call
  std::optional<Hold> hold_;
  std::deque<Pending> pending_;
  std::string current_;        // the capture being worked
  bool current_exposed_ = false;
  int presses_ = 0;            // presses of the current capture (NR2: never more than two)
  bool in_shutter_ = false;    // FH3 owns the hold: callbacks do not mark it
  std::optional<Tail> tail_;
};

}  // namespace crlab
