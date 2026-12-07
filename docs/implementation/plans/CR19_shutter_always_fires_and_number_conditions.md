---
phase: CR19_shutter_always_fires_and_number_conditions
title: A shutter after tap-to-focus always takes the photo — the tap's focus is held until the shutter, a press that did not fire is pressed again once with focusing, the shot moves on only when the camera fired (else "The camera did not take the picture" on the phone and the Mac) — and set conditions on fields whose choices are numbers compare as numbers (is, greater than, less than, at least, at most, between, is any of)
difficulty: high
projection: no
depends_on: [CR18_smooth_updates]
blocked_on: none
---
# CR19 — The shutter always fires, and number conditions (changelog D30; book 10J LV-D25, 10G §14)

**Tracker:** APPROVED (2026-12-01, opus) — review r1: APPROVED_WITH_NOTES. Perimeter = the declared files per unit (U1–U4 + closing); Review mode green (sidecar ctest 5/5 incl. `shutter_control` 15/15; suite `cr19_shutter_always_fires:: cr19_number_conditions::` 16/16; `mechanisms::property_rules::` 52/52; vitest phone+shell+settings 88 files / 688); all 49 rows have a boundary test that fails on the wrong outcome; H1–H8 hold; 6 notes in `backlog_corrections/CR19_shutter_always_fires_and_number_conditions.md`.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
(U1) **the helper holds the tap's focus and never loses a press** (LV-D25 (1), (2); §5 **FH1–FH3**, **NR1–NR4**): after a
tap-to-focus that found focus the helper keeps the half-press (S1) until the shutter, a new tap or clear, 10 s, the live
view stopping, the camera letting go, or a camera exposure; a shutter on a held focus fires at once; a press made without
focusing that brings no exposure within 1.5 s is pressed again once with focusing; a press with no exposure in its bound
is reported `capture.not_exposed`.
(U2) **the app follows the hold and says when no photo came** (LV-D25 (1)–(3); §5 **FH4**, **NR5–NR6**, **AX1**): the Mac
sends a capture without focusing only while the helper reports a held focus; a capture the camera did not take reaches
the phone as `failed`, the Mac as a toast "The camera did not take the picture" and the log, and moves nothing; a second
exposure of one capture (a late first press beside its retry) lands on the same shot and moves nothing further.
(U3) **the phone moves on at the exposure** (LV-D25 (3); §5 **AX2–AX4**): the shutter's own frame shows on the current
shot at once, the current shot stays until the camera's report, moves on at `exposed`, and comes back with the notice at
`failed` or after 8 s.
(U4) **number conditions** (10G §14; §5 **NC1–NC8**): greater than and less than for number fields; a choice or text field
whose choices (or, without choices, saved values) are all numbers offers is / greater than / less than / at least / at
most / between and still is any of; read-back sentences; stored rules keep working, and an older build reads the new
conditions without an error.
**Not here:** a change of the camera's own settings (AF-S priority, focus mode); a shutter on the Mac's live view
(there is none: the Mac's shutter is "Take photo"); a phone setting for any of this; long exposures (§8 v11: a shutter
speed over about 1 s can be pressed again); number tests on multi-choice, tags or other kinds; changing `predict` or the
prediction case file (the Mac's capture rule CS5 is unchanged; AX2 changes only how the phone shows a capture before its
report).

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 4 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR19·C<n>(<row>)`. Tests are named after their row (`cr19_c1a_<slug>`, C++, Rust and TypeScript).
- **Open details:** read book `10J` LV-D25, `10G` §14 and changelog D30 first, then `master_plan_corrections.md` §5 **FH,
  NR, AX, NC** (v11), the v11 amendments of **SF4**, **QP7**, **PL5 (d)**, **PR**, **RE**, §4.20, §6 (v11), §8 (v11); then
  the smallest option. Record each under **Assumptions**.
- §3's Perimeter rule applies.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR19_shutter_always_fires_and_number_conditions.md`.
- **Implementer: Claude** (the orchestrator launches with `PSM_IMPLEMENTER=claude`). The plan sets no `implementer:` key.
- **Never in the suite:** the camera, the Sony SDK (the helper's tests run on the stub build), the phone, Capture One,
  Shopify, the network.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The helper: focus held, the retry with focusing, the bound, the association (FH1–FH3, NR1–NR4) | 3 | 15 | yes (C++ helper; ctest) |
| U2 | The app: af from the hold, not taken, a second exposure of one capture, the Mac's toast (FH4, NR5–NR6, AX1) | 4 | 11 | yes (Rust core, integrations, desktop bridge; Mac shell; suite; vitest) |
| U3 | The phone moves on at the exposure (AX2–AX4) | 1 | 6 | yes (phone) |
| U4 | Number conditions (NC1–NC8) | 4 | 17 | yes (Rust core, infra, desktop command; Settings editor) |
| **Total** | | **12** | **49** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §3 (v11 delta), **§4.20, §5 FH, NR, AX, NC** and the v11 amendments, §6 (v11), §8 (v11),
  §9; for context §5 **SF** (CR15), **QP7**, **PL**, **PR**, **RE**.
- `master_plan_live.md` §5 **CS2–CS5** (slots, a second photo of one binding goes to Condition, the binding at the
  exposure), **PH5** (the `capture` message).
- Book `10J` LV-D24, LV-D25; `10G` §11, §12 rule 5, §14; changelog D28, D30.
- Guide: `02_architecture.md` §Camera runtime, sidecar protocol, FTP receiver, §The phone server, §Shooting templates;
  `04_change_impact.md` §Camera sidecar and support, §The phone, §Shooting templates; `05_working.md` §Where the logs are.

## What planning found (verified in code)
- **Why the shutter after a tap did not fire.** The tap's focus job (`native/camera-sidecar/src/live_runner.cpp:110–135`
  → `CameraSession::autofocus`, `src/live_view.cpp:209–236`) writes S1 Locked, waits for the AF verdict, and **writes S1
  Unlocked in every case** (`:231`), so the camera's focus lock is let go 0.1–0.4 s after it was found (the log's
  `camera.af_status focused` then `unlocked`). CR15 then sends `af=0` (`crates/integrations/src/camera/direct/adapter.rs:
  1055–1067`, `FocusMemory::capture_af` `:149–152`, remembered at any `focus.result` = focused `:785–809`), and the helper's
  `af=false` capture is a bare full press (`src/camera_capture.cpp:132–212`: no S1 step; `ShutterRelease` 1 → 35 ms → 0).
  A camera whose AF-S release priority is "AF" starts focusing at that press and does not fire. The helper reports only
  `capture.acknowledged success=true` (the SDK accepted it, `:180–191`); nothing reports that no exposure came.
- **Where the shot moves on (each side, with evidence).**
  - **Mac: at the exposure.** The current shot moves only in `CurrentShots::bind_exposure` (`crates/core/src/services/
    current_shot.rs:450–541`, `advance_after_binding` `:236–250`), called from `LedgerService::exposure_observed`
    (`services/camera_ledger.rs:595–615`), which the adapter calls only for a `capture.exposed` event (`adapter.rs:
    564–590`); `CurrentShots::capture_named` (`:318–338`) only records the named shot. Accepting `POST /capture` or
    `camera_capture` moves nothing (AX1 states it; U2's C5(a) proves it).
  - **Phone: at the press.** The shutter is a pending `capture` (`apps/desktop/src/phone/PhoneApp.tsx:487–512`) whose
    prediction (`phone/predict.ts:225–247`) marks the shot `incoming` and moves `current` to the next not taken
    **at once**; it stays applied until `exposed` (answered), `failed` (dropped, "Not taken. Try again.",
    `PhoneApp.tsx:340–357`) or the 8 s bound (`:184–195`, dropped **without** a notice). With no exposure and no
    `failed`, the phone shows the next shot for 8 s, and a second press in that time names the shot after the missing
    one (SF6) — the owner's "moves to the next shot; it never took that picture". `failed` comes today only from
    `capture.acknowledged success=false` or `capture.exposure_missing` (`adapter.rs:819–844`).
- **Exposure association** (`src/camera_connection.cpp:118–169`): a notification is matched to the **latest** release
  at or before it; earlier pending releases are reported `capture.exposure_missing`; with none pending →
  `association: "none: …"` = camera-initiated (bound to the current shot by the Mac). The capture command runs on the
  helper's main loop (`src/main.cpp:587–599`, `ActionLock` with the focus thread, `include/crlab/liveview.hpp:246–261`).
- **Callbacks.** `af_status` and exposures arrive on SDK callbacks (`OnWarningExt`, `OnWarning`); the existing code makes
  no SDK call inside them (it only sets state and notifies), and FH2 keeps it so.
- **The stub build cannot reach the SDK** (`src/sdk_stub.cpp`: every camera call fails). The hold/press/retry/bound
  decisions therefore go into one class driven through an operations interface (`ShutterControl` over `ShutterOps`,
  §4.20), which the SDK build implements with `CameraSession` and the ctest with a scripted fake on a manual clock.
- **A capture id can bind twice today?** No: `take_named` forgets at use (`current_shot.rs:342–356`); a second exposure
  with the same id would be bound to the (already advanced) current shot. `camera_exposures.capture_id` has no unique
  index (`crates/infra/src/sqlite/store.rs:2463`, `ensure.rs:234`), so two rows of one capture are storable. CS3 (`master_
  plan_live.md`): a later photo of a binding whose container already holds one goes to Condition.
- **Number conditions.** `fits` (`crates/core/src/mechanisms/property_rules.rs:38–53`) gives choice/text only `any_of`;
  `holds_number` (`:166–200`) reads numbers only for number kinds (`number` `:142–164`); `condition_text` (`:280–300`);
  the editor offers number tests only for `NUMBER_KINDS` (`apps/desktop/src/features/settings/RuleConditions.tsx:15–24`).
  `TestKind` is stored by name in `template_rule_conditions.test` and read with `TestKind::parse(..).ok_or(InvalidData)`
  (`crates/infra/src/sqlite/store.rs:287–318`): **an older build reading `greater_than` would fail the whole rule read**
  (every session of that type) — hence NC8's old-readable `test` plus a new `test_exact` column. The "values in use" of a
  field without choices = `StoreTx::saved_attribute_values(item_type, key)` (`ports/store.rs:274–276`, P67's saved values,
  canonical JSON, newest first).
- **Fixtures by type.** Helper: `tests/mini_test.hpp` (`TEST_CASE`, `CHECK`, `CHECK_EQ`), a CMake test per program
  (`CMakeLists.txt:52–63`). Rust: `TestApp::with_camera_script(READY)`, `TestApp::inject(event, fields)` (a helper line),
  the fake's recorded stdin (`capture id=<id> af=<0|1>`), `TestApp::events` (`CollectingEventSink`), `TestPhone` and the
  phone socket, `Log::capture()` + `in_own_process` for log lines — all as `crates/testkit/tests/suite/
  cr15_shutter_first.rs` uses them (`F::new`, `F::focus`, `F::exposed`, `F::capture`). Phone: `__tests__/helpers.ts`
  (`phoneEnv`, `startPhone`, `chairSession`: shooting order Back (has a photo), **Front (current)**, Container 3 — so the
  next not taken after Front is Container 3, never the current shot); `cr14_quick_picture.test.tsx`'s `shotWithLive`,
  `shoot`, `front`, `current`, `toast`. Mac: `vi.mock('@/services/events', …)` as `features/settings/__tests__/
  p51_camera_section.test.tsx` does.

## Shared for all units
- **Suites:** `crates/testkit/tests/suite/cr19_shutter_always_fires.rs` (U2) and `cr19_number_conditions.rs` (U4), each
  with its `mod` line in `main.rs`; helper `native/camera-sidecar/tests/test_shutter_control.cpp` (CMake test
  `shutter_control`); vitest `apps/desktop/src/features/shell/__tests__/cr19_capture_not_taken.test.tsx` (U2),
  `apps/desktop/src/phone/__tests__/cr19_advance_at_exposure.test.tsx` (U3),
  `apps/desktop/src/features/settings/__tests__/cr19_number_conditions.test.tsx` (U4).
- **Core mechanisms (unit tests allowed):** `ShutterControl` (C++), `property_rules` (Rust, C9–C10's rows (a)–(b)).

## Unit 1 — The helper holds the focus and never loses a press (LV-D25 (1), (2); FH1–FH3, NR1–NR4)

**Unit id:** `CR19·U1` · **Rows:** CR19·C1–C3 · **Changes app files:** yes

### Goal
One class, `ShutterControl`, decides every half-press, press, wait and report of the focus job and the capture, through
`ShutterOps`; `CameraSession`, `LiveRunner` and the auto loop call it; the exposure association lives in it too. The SDK
build's behaviour is FH1–FH3 and NR1–NR4; the stub build's ctest proves the decisions.

### Read first
- `native/camera-sidecar/src/{camera_capture.cpp (capture), live_view.cpp (autofocus), live_runner.cpp (focus(), stop),
  camera_connection.cpp (OnWarning, OnWarningExt), main.cpp (cmd_auto: capture, focus, live), sdk_internal.hpp}`,
  `include/crlab/{camera.hpp, liveview.hpp (FocusJob, FocusQueue, ActionLock)}`, `CMakeLists.txt`, `tests/test_liveview.cpp`.

### Files
- **New:** `native/camera-sidecar/include/crlab/shutter_control.hpp`, `src/shutter_control.cpp`,
  `tests/test_shutter_control.cpp`.
- **Edited:** `src/camera_capture.cpp`, `src/live_view.cpp`, `src/live_runner.cpp`, `src/camera_connection.cpp`,
  `src/main.cpp` (usage text: `capture … af=0|1` "af=0 uses a held focus, else focuses"), `src/sdk_internal.hpp`,
  `include/crlab/camera.hpp`, `include/crlab/liveview.hpp` (if `LiveRunner` takes the control), `CMakeLists.txt` (the class
  in `CRLAB_CLI_SOURCES`/the SDK sources as it needs; the test program and `add_test(NAME shutter_control …)`),
  `native/camera-sidecar/README.md` (the stdin `capture` and the new events).
- **Earlier tests expected to change in behaviour:** none. **Construction:** `crates/testkit/tests/suite/
  p45_sidecar_and_protocol.rs:202` counts the stub ctests (`out of 4` → `out of 5`).

Guide: `02_architecture.md` §Camera runtime (the hold, the retry, the bound, the association); `05_working.md` (helper
events `focus.hold`, `capture.retry_af`, `capture.not_exposed`, association `retry_second`).

### Ordered tasks
1. **`ShutterControl` + `ShutterOps`** (§4.20): the hold (FH1, FH2), the shutter (FH3, NR1–NR3), the association and tail
   (NR4). No SDK type in the header (the ctest links without the SDK).
2. **Wire it:** `CameraSession` implements `ShutterOps` (S1 write, the press, the AF verdict wait, the exposure wait on
   `cv`); `LiveRunner::focus()` runs focus jobs through it and ticks it (≤ 25 ms) for FH2's timeout and callback-marked
   ends; `LiveRunner::stop` ends the hold (`live_stopped`) before joining; the auto loop's `capture` calls it under
   `ActionLock`; `OnWarning`'s exposure and `OnWarningExt`'s `unlocked` call the control's notification entry points
   (state only, no SDK call).
3. Tests; README; guide.

### Criteria (3 criteria, 15 rows)
Fixture for every row: `ShutterControl` over a fake `ShutterOps` (records each call in order with its fake-clock time;
the clock moves only when the fake is asked to wait, to the earlier of the deadline and the next scripted event); a
recording `EventSink` (as `tests/test_transport_manager.cpp`'s `CaptureSink`). "A press" = one call of the fake's
`press` (Release down, 35 ms, up); "an unlock" = one `s1(false)`.

| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR19·C1(a) | the focus job (ctest) | focus job `f1` (af=1), the fake's AF verdict `focused` at +120 ms | calls: `s1(true)`, the AF wait; **no** `s1(false)` up to +9 999 ms; events in order `focus.result` (`af":"focused"`), `focus.hold` (`"state":"started"`, `"cmd_id":"f1"`) | FH1, LV-D25 (2) ("the camera keeps that focus") |
| CR19·C1(b) | a new tap ends it | C1(a), then focus job `f2` at +2 000 ms | one `s1(false)` before `f2`'s `s1(true)`; `focus.hold` `"state":"ended"`, `"cmd_id":"f1"`, `"reason":"new_focus"` | FH2, LV-D25 (2) ("a new tap, clear focus") |
| CR19·C1(c) | 10 s | C1(a), ticks at +9 999 and +10 000 ms after the hold started | no unlock at +9 999; exactly one `s1(false)` at +10 000 and `"reason":"timeout"` | FH2, LV-D25 (2) ("or 10 s") |
| CR19·C1(d) | the live view stops | C1(a), then the live stop entry point | one `s1(false)`; `"reason":"live_stopped"` | FH2 (live view stopping, session/transport end, quit) |
| CR19·C1(e) | the camera lets go | C1(a), then the AF-status notification `unlocked`, then one tick | one `s1(false)` (made at the tick, not in the notification call); `"reason":"camera_unlocked"`; then a capture `c1` with af=0 calls `s1(true)` and the AF wait **before** its press | FH2, FH3, LV-D25 (2) ("a hold the camera refuses falls back") |
| CR19·C1(f) | the camera's own shutter | C1(a), then an exposure notification with no capture pending, then one tick | one `s1(false)`; `"reason":"exposure"`; the notification's association is `none` (camera-initiated, as today) | FH2, LV-D25 (2) ("until the shutter") |
| CR19·C1(g) | no focus found | focus job with verdict `not_focused`; a second with no verdict (the 3 000 ms wait ends) | each: `s1(true)`, then one `s1(false)` right after its wait; no `focus.hold` event | FH1 |
| CR19·C2(a) | a shutter on a held focus | C1(a), then capture `c1` af=0; exposure notified 200 ms after the press | calls after the hold: press, then `s1(false)` (after the notification); no `s1(true)`, no AF wait; `focus.hold` ended `"reason":"shutter"`; no `capture.retry_af`, no `capture.not_exposed`; exactly 1 press | FH3, LV-D25 (2) ("fires at once without focusing again") |
| CR19·C2(b) | no exposure in 1.5 s → pressed again | C1(a), capture `c1` af=0, no notification until 300 ms after the **second** press | `capture.retry_af` (`"capture_id":"c1"`, `"skipped":false`) at 1 500 ms after the first press's release; then `s1(true)`, the AF wait, press, `s1(false)` 1 000 ms after that release; exactly 2 presses; no `capture.not_exposed` | NR2, LV-D25 (1) ("pressed again with the normal focusing, once") |
| CR19·C2(c) | never exposed | C1(a), capture `c1` af=0, no notification at all | exactly 2 presses; `capture.not_exposed` (`"capture_id":"c1"`, `"retried":true`) at 1 500 ms after the second press's release; no call after it | NR2, NR3, LV-D25 (1) ("once"), (3) ("no exposure in its bound") |
| CR19·C2(d) | the first press was only late | C1(a), capture `c1` af=0, the notification arrives 400 ms into the retry's AF wait | exactly 1 press; `capture.retry_af` `"skipped":true`; one `s1(false)` after the AF wait; no `capture.not_exposed`; the notification names `c1` | NR2 (no second photo when the first fired) |
| CR19·C2(e) | af=0 without a hold | no hold; capture `c2` af=0; no notification | `s1(true)` and the AF wait **before** the press; `capture.af` carries `"reason":"no_hold"`; exactly 1 press; `capture.not_exposed` `"retried":false` at 1 500 ms after the release | NR1 (ii), NR3 |
| CR19·C2(f) | af=1 (today's path) | no hold; capture `c3` af=1; exposure notified 250 ms after the press | `s1(true)`, AF wait, press, `s1(false)` 1 000 ms after the release; exactly 1 press; no `capture.retry_af`, no `capture.not_exposed` | NR1 (iii) (unchanged path), LV-D24 (2) |
| CR19·C3(a) | the retry's second exposure | C2(b) (exposed after the second press); a second notification 2 999 ms after that exposure; a third 3 001 ms after it | the second: `capture.exposed` with `"capture_id":"c1"`, `"association":"retry_second"`; the third: `"association"` starting `none` | NR4, LV-D25 (1) (a late first press makes no extra shot) |
| CR19·C3(b) | not exposed is forgotten | C2(c), then a notification | `capture.exposed` with `"association"` starting `none` (no `capture_id`) | NR3, NR4 |

### Delegated choices
- `ShutterOps`'s exact method set and how the fake scripts time, as long as each row's calls and times are observable as
  stated and the class holds no SDK type.
- Whether `capture.af` keeps its other fields (`s1_error`, `af_result`, `duration_ms`); `"reason":"no_hold"` is added.
- Who owns the control (the auto loop, passed to `LiveRunner`) and where the pending-exposure list moves (it leaves
  `CameraSession::Impl::awaiting_exposure` or is read by the control), as long as one list decides every association.

### Notes
- The helper's command loop finishes a capture (exposure, or `not_exposed`) before reading the next command; today it
  returns at the release. A second shutter therefore waits for the first's exposure (≈ 0.2–0.5 s; ≤ ≈ 6 s with a retry).
- `capture.acknowledged` keeps its fields; it is emitted after each press (a retried capture emits it twice).
- Nothing in the SDK build is run by the suite; the try-out on the real camera is the proof of FH and NR.

### Unit test commands
- `tools/sidecar/build.sh --stub --test`
- `cargo test -p psm-testkit --test suite -- p45_sidecar_and_protocol::`

## Unit 2 — The app follows the hold and says when no photo came (FH4, NR5–NR6, AX1)

**Unit id:** `CR19·U2` · **Rows:** CR19·C4–C7 · **Changes app files:** yes

### Goal
`af=0` only while the helper reports a held focus (used once); `capture.not_exposed` becomes the phone's `failed`, one
`AppEvent::CaptureNotTaken`, a Mac toast and a log line, and moves nothing; a second exposure of one capture takes the
first's binding and does not move the current shot.

### Read first
- `crates/integrations/src/camera/direct/adapter.rs` (`FocusMemory`, `capture`, `focus`, `apply_live`, the
  `CaptureExposed` arm), `camera/sidecar/protocol.rs` (events and their parse table), `camera/runtime.rs` (the
  delegating `CaptureSink`s `:130–160`), `phone/ws.rs` (`LiveEvent::Capture`).
- `crates/core/src/services/{current_shot.rs (named shots, bind_exposure), camera_ledger.rs (exposure_observed)}`,
  `ports/camera.rs` (`CaptureSink`), `events.rs` (`AppEvent`).
- `apps/desktop/src-tauri/src/lib.rs` (`TauriEvents::emit`), `apps/desktop/src/services/events.ts`,
  `apps/desktop/src/App.tsx` (where `ArrivalToasts` mounts), `features/shell/ArrivalToasts.tsx`,
  `features/settings/FingerprintBox.tsx` (the listener pattern that survives a partial mock).
- Test `cr15_shutter_first.rs` (the `F` fixture).

### Files
- **New:** `crates/testkit/tests/suite/cr19_shutter_always_fires.rs` (+ `mod`); `apps/desktop/src/features/shell/
  CaptureToasts.tsx`; `apps/desktop/src/features/shell/__tests__/cr19_capture_not_taken.test.tsx`.
- **Edited:** `protocol.rs` (`FocusHold`, `CaptureRetryAf`, `CaptureNotExposed`), `adapter.rs` (FH4, NR5), `runtime.rs`
  (forward `capture_not_taken` in every delegating sink), `ports/camera.rs` (`CaptureSink::capture_not_taken`, default
  no-op), `camera_ledger.rs` (emits the event), `events.rs` (`AppEvent::CaptureNotTaken`), `current_shot.rs` (NR6),
  `apps/desktop/src-tauri/src/lib.rs` (the `capture_not_taken` emit), `services/events.ts` (`onCaptureNotTaken`),
  `App.tsx` (mount `CaptureToasts` beside `ArrivalToasts`).
- **Earlier tests expected to change:** none in behaviour. **Construction:** `cr15_shutter_first.rs` `F::focus("focused")`
  also injects `focus.hold {"state":"started","cmd_id":<id>}` after the `focus.result` (the helper's real order), so
  `cr15_c5a`, `cr15_c5b`, `cr15_c5d`, `cr15_c5e`, `cr15_c6a` keep their asserted outcomes; every exhaustive `match` on
  `AppEvent` gains the arm; `testkit/src/collecting_sink.rs` if it implements `CaptureSink` without the default.

Guide: `02_architecture.md` §Camera runtime (FH4, NR5–NR6) and §The phone server (AX1); `04_change_impact.md` §Camera
sidecar and support (capture AF ↔ the helper's hold ↔ the current shot's advance; a new `CaptureSink` method ↔ the
delegating sinks); `05_working.md` (`focus.hold`, `capture.retry_af`, `capture.not_taken`, `current_shot.repeat`).

### Ordered tasks
1. **Protocol:** the three helper events (§4.20), parsed by name; unknown fields ignored as today.
2. **FH4** `FocusMemory`'s held focus; the forgetting points; `capture.request`'s age from the hold.
3. **NR5** `not_exposed` → hub `Failed` + `capture_not_taken` + log; `retry_af` → log.
4. **NR6** the bound-capture memory in `CurrentShots` (beside the named shots, same limits, cleared by `clear`).
5. **AX1** the desktop bridge, `onCaptureNotTaken`, `CaptureToasts` (`toast.error`, §6 v11). Tests; guide.

### Criteria (4 criteria, 11 rows)
Fixture for C4–C6: `cr15_shutter_first.rs`'s `F` (U1 template on a connected camera, current shot **B**, a paired phone);
for C5(b) and C6 the shooting order is chosen so the next not taken after the bound shot is not the current shot (CR15
backlog lesson). Helper lines through `TestApp::inject`; the command through the fake's recorded stdin.

| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR19·C4(a) | the held focus decides `af` (suite, `in_own_process` with `Log::capture()`) | `POST /focus` (id `f`), `focus.result` `focused` for `f`, `focus.hold {"state":"started","cmd_id":f}`, clock +9 999 ms; phone capture 1; then phone capture 2 | capture 1's stdin line `capture id=<1> af=0` and log `capture.request capture=<1> af=0 focus_age_ms=9999`; capture 2's line `af=1` | FH4, LV-D25 (2) ("the shutter fires at once without focusing again") |
| CR19·C4(b) | a success without a hold | `focus.result` `focused` for `f`, no `focus.hold`; phone capture | `capture id=<id> af=1`; log `… af=1 focus_age_ms=-` | FH4 (the CR15 rule it replaces), LV-D25 (2) |
| CR19·C4(c) | the hold ended | as C4(a)'s first three steps, then `focus.hold {"state":"ended","cmd_id":f,"reason":"timeout"}`; phone capture | `af=1` | FH4 |
| CR19·C4(d) | the Mac's own shutter | as C4(a)'s first three steps; `CameraService::capture()` | its stdin line ends `af=0` | FH4 ("the Mac's Take photo follows the same rule") |
| CR19·C4(e) | the live view stopped | as C4(a)'s first three steps; `liveview.stopped` injected; phone capture | `af=1` | FH4 (a lost end line) |
| CR19·C5(a) | not taken (suite, with `Log::capture()`) | phone capture naming B (`shot {container_id: B}`); `capture.not_exposed {"capture_id":<id>,"retried":true}` | the phone socket receives `{"type":"capture","capture_id":<id>,"state":"failed", …}`; `TestApp::events` holds exactly one `CaptureNotTaken {capture_id: <id>}`; log `capture.not_taken capture=<id> retried=1`; the Mac's current shot is B before and after the report; no exposure row has that capture id | NR5, AX1, LV-D25 (3) ("leaves the shot current … with the notice") |
| CR19·C5(b) | the retry that worked | phone capture naming B; `capture.retry_af {"capture_id":<id>,"skipped":false}`; `capture.exposed` for `<id>` | exactly one `capture id=<id>` line in the recorded stdin; one exposure row with that id, bound to B; the current shot = the next not taken after B; log `capture.retry_af capture=<id> skipped=0` | NR5, LV-D25 (1) ("no photo is ever lost") |
| CR19·C6(a) | a second exposure of a named capture | phone capture naming C; `capture.exposed` for `<id>`; then `capture.exposed {"capture_id":<id>,"association":"retry_second"}` | two exposure rows with that id, both bound to C; the current shot after the second equals the current shot after the first; log `current_shot.repeat capture=<id> exposure=<second row id> container=<C>` | NR6, LV-D25 (1) |
| CR19·C6(b) | the Mac's capture exposed twice | `CameraService::capture()` (no named shot, current B); two `capture.exposed` for its id | both rows bound to B; the current shot moved on once (= the next not taken after B) | NR6 |
| CR19·C6(c) | the memory's bound | as C6(a), the second `capture.exposed` after clock +60 001 ms | the second row is bound to the shot current at its report (not C), and the current shot moves on from it | NR6 (`NAMED_SHOT_MS`) |
| CR19·C7(a) | the Mac's toast (vitest) | `CaptureToasts` rendered with a `Toaster`; the mocked `onCaptureNotTaken`'s handler called with `{capture_id: 'c1'}` | one toast whose text is exactly "The camera did not take the picture" | AX1, §6 v11, LV-D25 (3) ("the notice") |

### Delegated choices
- `CaptureToasts`'s toast id (repeated reports may share one toast).
- Whether `retry_second` is passed to the ledger as its own initiator or as `App` with the capture id (C6 holds either
  way as long as the second row carries the capture id).

### Notes
- The delegating sinks in `camera/runtime.rs` (`:130–160`) must forward `capture_not_taken`; the trait's default no-op
  would otherwise swallow it silently (C5(a) catches it: the event count).
- A not-taken capture never had an exposure, so there is no quick picture or waiting tile for it on the Mac (QP3 shows
  only exposures on the way).

### Unit test commands
- `cargo test -p psm-testkit --test suite -- cr19_shutter_always_fires:: cr15_shutter_first::`
- `cd apps/desktop && npx vitest run src/features/shell`
- `cargo clippy -p psm-core -p psm-integrations -p psm-testkit --all-targets -- -D warnings`

## Unit 3 — The phone moves on at the exposure (AX2–AX4)

**Unit id:** `CR19·U3` · **Rows:** CR19·C8 · **Changes app files:** yes

### Goal
Before its camera report a pending capture shows on its shot (the phone's own frame under the sweep, or the sweep) and
does not move `current`; `exposed` moves it on at once; `failed` or the 8 s bound brings the shot back with "The camera
did not take the picture".

### Read first
- `apps/desktop/src/phone/{predict.ts (shownOf, the capture branch, taken, settleCurrent), state.ts (isWaiting, TEXT,
  reduce), PhoneApp.tsx (onCapture, send, captureReport, the 8 s bound), types of PhoneShot}`.
- Tests `cr14_quick_picture.test.tsx`, `cr15_shutter_first.test.tsx`, `helpers.ts`.

### Files
- **New:** `apps/desktop/src/phone/__tests__/cr19_advance_at_exposure.test.tsx`.
- **Edited:** `phone/predict.ts` (`shownOf`, `taking`; `taken` ignores `taking`), `phone/state.ts` (`isWaiting`;
  `TEXT.notTaken` → §6 v11), `phone/PhoneApp.tsx` (the bound's notice for a capture), the phone's `PhoneShot` type (phone-
  only `taking?: true`).
- **Earlier tests expected to change in behaviour:** `cr14_c11a` (the current shot stays at the press), `cr14_c11b` (the
  same), `cr14_c11c` and `lv3_c14e` (the notice text), `cr15_c11b` (after the press with no report, C shows waiting and
  stays current). Any other phone test that asserts the current shot after a press without an `exposed` report is a
  declared deviation.

Guide: `02_architecture.md` §The phone server (the phone's capture before its report); `04_change_impact.md` §The phone
(a capture's `taking` ↔ `taken` ↔ `isWaiting`; `predict` unchanged).

### Ordered tasks
1. **AX2** `taking(view, action)` and `shownOf`'s fold (an unexposed capture → `taking`; exposed → `predict`).
2. **AX3** the notice at `failed` and at the bound for a capture (one read each, as today).
3. Tests; guide.

### Criteria (1 criterion, 6 rows)
Fixture: `cr14_quick_picture.test.tsx`'s helpers on `chairSession` (current Front; next not taken after Front =
Container 3); the Mac answers `POST /capture` with `{capture_id: 'c1', rev: 12}`.

| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR19·C8(a) | the press (vitest) | live shown, a frame drawn; one press | the capture posts `shot: {container_id: <Front>}`; Front's tile shows `blob:frame-1` under the sweep at once; `current()` is still `01 · Front` | AX2, LV-D25 (3) ("the shot moves on only when the camera fired"), LV-D24 (1) (instant press) |
| CR19·C8(b) | the exposure | (a), then the socket's `{type:'capture', capture_id:'c1', state:'exposed', rev:12}` | `current()` is `03 · Container 3` with no session message in between | AX3 (a) |
| CR19·C8(c) | the camera did not fire | (a), then `{… state:'failed'}` | the front tile's `innerHTML` equals its value before the press; `current()` `01 · Front`; the toast's text exactly "The camera did not take the picture" | AX3 (b), LV-D25 (3) ("puts it back … with the notice") |
| CR19·C8(d) | no report at all | (a), then 8 000 ms with no capture message | as (c) (tile back, current Front, the notice); one `GET /session` after the bound | AX3 (c) |
| CR19·C8(e) | a second press while taking | (a), then a second press before any report | the second capture's body has `shot: {container_id: <Front>}`; `current()` `01 · Front` | AX4 |
| CR19·C8(f) | Free | `chairSession` with `current = {kind:'free'}`; a press; then `exposed` | after the press: one more Condition waiting tile and `current()` reads the Free shot; after `exposed`: `current()` `01 · Front` (the first not taken) | AX2, AX3 (a) |

### Delegated choices
- Whether `taking` sits on `PhoneShot` or beside the view, as long as it never reaches `taken` and `isWaiting` shows it.

### Notes
- `predict` and `prediction_cases.json` do not change (the Mac's rule is unchanged); `cr13_predict.test.ts` and the
  suite's `cr13_prediction_cases` stay green untouched.
- A late `exposed` after the bound dropped the capture is handled as today (the photo appears with its landed toast).

### Unit test commands
- `cd apps/desktop && npx vitest run src/phone`

## Unit 4 — Number conditions (10G §14; NC1–NC8)

**Unit id:** `CR19·U4` · **Rows:** CR19·C9–C12 · **Changes app files:** yes

### Goal
Greater than and less than everywhere numbers are compared; a choice or text field compares as a number under the six
number tests; the editor offers them for numeric fields; stored rules keep working in this and older builds.

### Read first
- `crates/core/src/{domain/property_rule.rs, mechanisms/property_rules.rs (+ its tests), services/property_rules.rs
  (rule_fields), services/template_rules.rs (condition_of, rule_fields)}`; `crates/infra/src/sqlite/{store.rs
  (rule_conditions_read, the conditions write ~:1353–1365), ensure.rs (ensure_template_rule_tables, has_column)}`.
- `apps/desktop/src-tauri/src/commands/templates.rs` (`RuleFieldDto`, `template_rule_fields`),
  `apps/desktop/src/features/settings/RuleConditions.tsx`, `services/templateRules.ts`.
- Tests `cr8_template_rules.rs`, `cr11_all_fields.rs`, vitest `cr11_picker.test.tsx` (its `FIELDS`).

### Files
- **New:** `crates/testkit/tests/suite/cr19_number_conditions.rs` (+ `mod`);
  `apps/desktop/src/features/settings/__tests__/cr19_number_conditions.test.tsx`.
- **Edited:** `property_rule.rs` (NC1), `mechanisms/property_rules.rs` (NC2–NC4, NC7; `numeric_texts`; tests),
  `services/property_rules.rs` and `services/template_rules.rs` (`numeric_keys`, NC5; `condition_of` for choice/text
  number tests), `store.rs` and `ensure.rs` (NC8), `commands/templates.rs` (`RuleFieldDto.numeric`), `bindings.ts`
  (generated), `services/templateRules.ts` (`RuleTest`), `RuleConditions.tsx` (NC6).
- **Earlier tests expected to change in behaviour:** none. **Construction:** the `FIELDS` constants of
  `cr9_rules_editor.test.tsx`, `cr10_set_bar.test.tsx`, `cr11_picker.test.tsx` gain `numeric` (true for number kinds,
  false otherwise); a test that lists `template_rule_conditions`' columns gains `test_exact`; the `property_rules` unit
  test that walks `TestKind::ALL` (`:773`) sees 9 kinds.

Guide: `02_architecture.md` §Shooting templates (number tests on choice/text, `numeric`, `test_exact`);
`04_change_impact.md` §Shooting templates (a new `TestKind` ↔ the old-readable `test` column ↔ older builds; `numeric`
↔ saved values).

### Ordered tasks
1. **NC1–NC4, NC7** in the mechanism (+ unit tests C9, C10(a)–(b)).
2. **NC8** the column and the read/write; **NC5** `numeric_keys`; `condition_of`.
3. **NC6** the DTO, bindings (`cargo test -p psm-desktop export_bindings` after `npm run build`), the editor. Tests; guide.

### Criteria (4 criteria, 17 rows)
C9–C10(b): `property_rules` unit tests on `Properties` built as its existing tests build them (a `Field` with the
definition and the item's canonical JSON value). Labels: "Quantity" (choice, choices "1"…"10"), "Extension Quantity"
(choice, "1"…"8").

| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR19·C9(a) | greater / less on a numeric choice | Quantity value `"3"` / `"2"` with `greater_than ["2"]`; value `"2"` / `"3"` with `less_than ["3"]` | true / false; true / false | NC4, 10G §14 (1) |
| CR19·C9(b) | the other number tests on a choice | value `"2"`: `is ["2"]` true; `"3"`: `is ["2"]` false; `at_least ["2"]` on `"2"` true, on `"1"` false; `at_most ["2"]` on `"2"` true, on `"3"` false; `between ["4","2"]` on `"4"` true, on `"5"` false | each as stated | NC4, 10G §14 (1) |
| CR19·C9(c) | a comma decimal value | Quantity value `"1,5"` with `is ["1.5"]`; with `greater_than ["1"]` | true; true | NC4 (comma as today) |
| CR19·C9(d) | not a number never matches | values `"many"`, `""`, no value (`None`), a JSON number `3` on a choice field: each with `is ["3"]`, `greater_than ["1"]`, `less_than ["9"]`, `at_least ["1"]`, `at_most ["9"]`, `between ["1","9"]` | false in all 24 | NC4, 10G §14 (4) |
| CR19·C9(e) | number kinds gain greater / less | integer `3` `greater_than ["2"]` true, `2` false; decimal `"2.5"` `less_than ["2.5"]` false, `"2.4"` true; dimension `{"value":"120","unit":<cm code>}` `greater_than ["1"]` unit m → true | each as stated | NC2, NC4, 10G §14 (2) |
| CR19·C9(f) | a text field | text value `"12"` `greater_than ["10"]` | true | NC4, 10G §14 (1) ("a choice or text field") |
| CR19·C10(a) | the read-back sentence | Extension Quantity `greater_than ["2"]`; `less_than ["2"]`; Quantity `is ["2"]`; integer "Extensions" `at_least ["2"]` | "Extension Quantity is greater than 2"; "Extension Quantity is less than 2"; "Quantity is 2"; "Extensions at least 2" (unchanged) | NC7, 10G §14 (3) |
| CR19·C10(b) | narrowest wins unchanged | candidates: [Extension Quantity `greater_than ["2"]`], [Extension Quantity `greater_than ["1"]`, Quantity `any_of ["1"]`]; item: Extension Quantity `"3"`, Quantity `"1"` | `choose` → index 1 (two conditions beat one); with Quantity `"2"` → index 0 | NC4, PR5, 10G §14 ("a number condition counts as one") |
| CR19·C10(c) | the service validates (suite) | `rule_conditions_set` on a Table set: Extension Quantity `greater_than ["2,5"]`; then `greater_than ["many"]`; then a boolean field with `greater_than ["1"]` | stored values `["2.5"]`; refused "not a number"; refused "the condition does not fit the property" | NC3, RE1 (v11) |
| CR19·C11(a) | stored, and read back (suite) | `rule_conditions_set` with Extension Quantity `greater_than ["2"]`, `less_than ["5"]` and Quantity `is ["2"]`; raw `SELECT test, test_exact` | rows `("at_least","greater_than")`, `("at_most","less_than")`, `("is", NULL)`; `rules()` reads the tests back as `greater_than`, `less_than`, `is` | NC8 |
| CR19·C11(b) | a row as an older build writes it | a condition row inserted by SQL with `test = 'at_least'` and no `test_exact` | it reads as `at_least` | NC8 ("a stored condition keeps working") |
| CR19·C11(c) | an older build can read every row | after C11(a): every `test` value in `template_rule_conditions` | each is one of `any_of`, `yes`, `no`, `is`, `at_least`, `at_most`, `between` (CR17's `TestKind` names) | NC8 (older builds: no error, the set kept) |
| CR19·C11(d) | the column is added once | a database whose `template_rule_conditions` lacks `test_exact`, holding one row; `ensure_template_rule_tables` run twice | the column exists; the row is unchanged | NC8, §3 Data (additive) |
| CR19·C12(a) | which fields are numeric (suite) | Table fields: Quantity (choice "1"…"10"), Extension Quantity (choice "1"…"8"), Shape (choice "Round", "Oval"), Mixed (choice "1", "many"), Width text (saved values `"120"`, `"80,5"`), Notes text (no saved value), Extensions integer, Folding boolean | `numeric_keys("Table")` = the keys of Quantity, Extension Quantity, Width text, Extensions, in `rule_fields` order | NC5, 10G §14 (1) ("whose choices (or values) are all numbers") |
| CR19·C12(b) | the offered tests (vitest) | `templateRuleFields` → Extension Quantity (`choice`, `numeric: true`), Extensions (`integer`, `numeric: true`), Shape (`choice`, `numeric: false`); a condition on each | the test picker's options in order: "is any of, is, greater than, less than, at least, at most, between"; "is, greater than, less than, at least, at most, between, is any of"; "is any of" only | NC6, 10G §14 (1), (2) |
| CR19·C12(c) | saving a greater-than | the Extension Quantity condition: pick "greater than", type "2,5", leave the field | `templateRuleConditionsSet` called with `[{key: <Extension Quantity>, test: 'greater_than', values: ['2.5'], unit: null}]` | NC6, RE1 (comma decimal) |
| CR19·C12(d) | a stored test the field no longer offers | a stored `greater_than ["2"]` on Shape (`numeric: false`) | the picker shows "greater than" selected and the value 2 | NC6 (a stored condition keeps working) |

### Delegated choices
- `numeric_texts`' name and home in the mechanism; how the command joins `rule_fields` and `numeric_keys` (one
  `rules_run`).
- The value input of a number test on a choice field: a typed number (as for number kinds) is the plan's; a select of
  the choices is not asked for.

### Notes
- `fits` decides what the service stores; `numeric_keys` only decides what the editor offers. A stored number test on a
  field whose choices later stop being numbers keeps working (non-number values never match, C9(d)).
- Older builds (§8 v11): `greater_than` reads as `at_least` there, `less_than` as `at_most` (the bound itself also
  matches); a number test on a choice/text field is incomplete there and its set matches nothing; nothing errors, the
  set and its shots stay. Editing that set's conditions in an older build writes them without `test_exact`.

### Unit test commands
- `cargo test -p psm-core --lib mechanisms::property_rules::`
- `cargo test -p psm-testkit --test suite -- cr19_number_conditions:: cr8_template_rules:: cr11_all_fields::`
- `cd apps/desktop && npm run build && cargo test -p psm-desktop export_bindings` (bindings), then
  `npx vitest run src/features/settings`

## Guide files (flow §7A)
- `02_architecture.md`: §Camera runtime (the helper's hold, the retry, the bound, the association; the app's held
  focus; not taken; a second exposure of one capture), §The phone server (a capture before its report), §Shooting
  templates (number tests on choice/text, `numeric`, `test_exact`).
- `04_change_impact.md`: capture `af` ↔ the helper's focus hold ↔ the current shot's advance (the Mac at the binding,
  the phone at `exposed`); a new `CaptureSink` method ↔ the delegating sinks in `camera/runtime.rs`; the phone's
  `taking` ↔ `taken` ↔ `isWaiting`; rule test kinds ↔ the old-readable `test` column ↔ older builds.
- `05_working.md` §Where the logs are: helper events `focus.hold`, `capture.retry_af`, `capture.not_exposed`,
  association `retry_second`; app lines `focus.hold state= focus= [reason=]`, `capture.retry_af capture= skipped=`,
  `capture.not_taken capture= retried=`, `current_shot.repeat capture= exposure= container=`; the recipe "the shutter
  did not fire" (read `capture.request af=`, then the helper's `focus.hold`, `capture.retry_af`, `capture.not_exposed`).
- No book row is led by the code (`01_product.md` unchanged).

## Closing gate (once, after the last unit)
Run one command at a time:
1. `cd apps/desktop && npm run build` (first)
2. `cargo test --workspace`
3. `cargo clippy --workspace --all-targets -- -D warnings`
4. `cargo fmt --all -- --check`
5. `tools/sidecar/build.sh --stub --test`
6. `cd apps/desktop && npm run typecheck`
7. `npm test`

## Review mode
The reviewer reads the units in order and runs each command below once:
- `tools/sidecar/build.sh --stub --test`
- `cargo test -p psm-testkit --test suite -- cr19_shutter_always_fires:: cr19_number_conditions::`
- `cargo test -p psm-core --lib mechanisms::property_rules::`
- `cd apps/desktop && npx vitest run src/phone src/features/shell src/features/settings`

Only B1–B4 block. Also check, by reading:
- **FH / NR (SDK build, not run):** no SDK call inside an SDK callback; every S1 write of the hold happens under
  `ActionLock`; every path that stops the live runner ends the hold; never more than two presses per capture; a capture
  always ends with `capture.exposed` or `capture.not_exposed` within its bound.
- **FH4:** `af=0` is sent only while a `focus.hold started` of the newest request is remembered and not used; the camera
  body's shutter is never sent anything.
- **NR5:** every `CaptureSink` wrapper forwards `capture_not_taken`.
- **AX:** `predict` and the case file unchanged; `taking` never counted in `taken`.
- **NC8:** the `test` column only ever holds CR17's seven names.

Notes go to `docs/implementation/backlog_corrections/CR19_shutter_always_fires_and_number_conditions.md`.

## Manual try-out (the narrative is built from this; D30)
On the work Mac with the camera on Wi-Fi and the phone (the build made with `tools/release/release.sh --sdk <root>`).
1. **Tap, then shoot at once (phone).** On the live screen tap the product to focus; as soon as the mark turns
   confirmed, press the shutter. The camera fires at once (no second focusing sound or hunting); the shot shows your
   picture and the next shot comes up when the camera has fired.
2. **The same from the Mac.** Tap to focus on the phone, then press "Take photo" on the Mac: the same, at once.
3. **Tap, wait 12 s, shoot.** Tap to focus, wait about 12 seconds, press the shutter: the camera focuses first (as it
   did before CR15), then fires; the photo lands in the shot you saw.
4. **No focus possible.** Put the lens cap on (or point at a plain white wall) and press the shutter: the camera tries
   to focus, and after a few seconds the phone says "The camera did not take the picture" and stays on the same shot;
   the Mac shows the same message. Take the cap off and press again: the photo lands in that same shot.
5. **Tap, then the cap.** Tap to focus on the product, put the cap on within a few seconds and press: if the first press
   does not fire, the helper presses once more with focusing; either a photo lands in the shot, or the message comes —
   never a skipped shot.
6. **A table set.** In Settings → Shooting templates → Tables, open a set (or + Set), choose the property "Extension
   Quantity": the condition list offers is any of, is, greater than, less than, at least, at most, between. Pick
   "greater than" and type 2: the set reads "Tables where Extension Quantity is greater than 2". Open a table session
   whose Extension Quantity is 3: that set is in use; with 2 it is not.
7. **Log check.** In the day's log: `focus.hold state=started` after a tap, `capture.request … af=0` for step 1, and for
   step 4 `capture.not_taken`.

## Review log

### 2026-12-01 — implement r1 (Claude Opus, `PSM_IMPLEMENTER=claude`)
**Built.** U1: `ShutterControl` over `ShutterOps` (`native/camera-sidecar/{include/crlab/shutter_control.hpp,
src/shutter_control.cpp}`) owns the hold (FH1–FH2), the shutter on a hold, the retry with focusing, the bound and the
exposure association (FH3, NR1–NR4); `CameraSession` owns it (`shutter()`), its SDK ops are in `camera_capture.cpp`, the
callbacks only mark state, the live runner runs focus jobs and ticks through it and ends the hold at stop; ctest
`shutter_control` (15 rows). U2: FH4 in `FocusMemory` (held focus, used once), the three helper events in `protocol.rs`,
`capture_not_exposed` → phone `failed` + `CaptureSink::capture_not_taken` (forwarded by `RoutingSink`) →
`AppEvent::CaptureNotTaken` → `capture_not_taken` → `CaptureToasts` ("The camera did not take the picture"); NR6's
bound-capture memory in `CurrentShots`. U3: `predict.ts::taking` and `shownOf` (a capture folds with `predict` only after
`exposed`), `isWaiting`, `TEXT.notTaken`, the bound's notice for a capture. U4: `GreaterThan`/`LessThan`, number tests on
choice/text, `numeric_texts`, `numeric_keys`, `RuleFieldDto.numeric`, `testsOf(kind, numeric)`, `test_exact` (NC8).
**Assumptions** (handoff §Assumptions): `retry_af` emitted after the retry's AF wait (`waited_ms` = 1 500); a press the SDK
refuses ends the capture (no retry, no `not_exposed`); the retry tail is cleared by a new capture; the hold ends after the
focus thread is joined; the control lives in `CameraSession`; a stale hold sends `af=1` with its age; the phone's taking
shot is the current shot (CR15·C11(b)); AX2's waiting tile for a named shot holding a photo; NR6 keeps the row's binding
and is not used up.
**Deviations:** `cr11_all_fields::cr11_c7c` (choice + `is ["Round"]` now "not a number"), `cr9_c4a` and `cr11_c9b`
(number kinds gain greater/less than), `p01_storage_identity::c1a` (`test_exact` column) — beyond the plan's lists; the
plan's listed phone tests and construction edits. The SDK half of the helper could not be compiled here (no Sony SDK on
this Mac): build the work-Mac app with `--sdk` before the try-out.

### 2026-12-01 — review r1 (opus): APPROVED_WITH_NOTES
**Gate:** Tracker `IMPLEMENTED`; checkpoints `4c8d1579` (U1), `dbb18bcd` (U2), `f484c032` (U3), `6a76f249` (U4), closing
`ff9620cf` present; `git status` clean at `5d239571` (= closing + the review prompt). **Perimeter:** each unit's
`git show --stat` equals the handoff's declared list (incl. the declared extras `sdk_stub.cpp`, `phone/api.ts`,
`services/property_rules.rs`, `p01_storage_identity.rs`); one undeclared path: U2 created a 1-line placeholder
`crates/testkit/tests/suite/cr19_number_conditions.rs` (its `mod` line), filled in U4 (note 3).
**Runs (Review mode, once each, one at a time):** `tools/sidecar/build.sh --stub --test` 5/5 (`shutter_control` 15 cases);
`cargo test -p psm-testkit --test suite -- cr19_shutter_always_fires:: cr19_number_conditions::` 16/16;
`cargo test -p psm-core --lib mechanisms::property_rules::` 52/52; `npx vitest run src/phone src/features/shell
src/features/settings` 88 files / 688. Clippy, fmt, typecheck, full suite: the implementer's closing stamp stands (same
code tree).
**Verified correct (by reading).** U1: `ShutterControl` holds no SDK type; `run_focus` keeps S1 only on `focused` with an
accepted lock (FH1); every hold end goes through `end_hold_locked_out` (one `s1(false)`, one `focus.hold ended`); the
callbacks (`notify_af_status`, `notify_exposure`) only mark state, the unlock comes at `tick()` (focus thread under
`lock_focus`) or from the capture under `lock_capture`; `LiveRunner::stop` ends the hold under `lock_capture` after the
focus thread joined, on every stop path (`before_disconnect` via `tm.step()` on the main loop and `quit`, neither inside
ActionLock); at most two presses (`presses_`); one pending list decides every association; C1–C3's ctest cases assert
the exact call order, times and event fields of each row. U2: `FocusMemory` sets `held` only for the newest request,
forgets at hold end / new request / `liveview.stopped` / session closed or lost, and `capture_af` takes it once; every
capture goes through `DirectCameraAdapter::capture`; `capture.not_exposed` → hub `Failed` + `capture_not_taken` (the
only delegating sink, `RoutingSink`, forwards it; `Unbound` has no ledger) + log; NR6's memory is separate from SF3's
named shots and cleared by `clear`; C4–C6 observe the helper's stdin line, the log line, the event list, the exposure rows'
bindings and the current shot, each of which goes wrong without the change (C6(a)/(b) bind to the current shot without
NR6). U3: `predict` and the case file unchanged (diff adds `taking` and the `shownOf` fold only); `taken` counts
`photo`/`incoming`, never `taking`; C8 asserts the tile, `current()`, the toast text and the read count. U4: `fits`,
`holds_number`, `condition_text`, `condition_of`, `numeric_keys`, the write maps `greater_than`/`less_than` to
`at_least`/`at_most` + `test_exact`, the read prefers a known `test_exact`; the `test` column only ever holds CR17's seven
names; C9–C12 assert exact values. Assumptions 1–10 checked against LV-D25 and §5 FH/NR/AX/NC: none contradicts the
intention. Guide 02/04/05 carry the new lines. H1–H8 hold (no camera word in core; Tauri emit thin).
**Notes** (`backlog_corrections/CR19_shutter_always_fires_and_number_conditions.md`): (1) a press the SDK refuses ends
with `capture.acknowledged success=false` only — no `capture.not_exposed`, so no Mac toast, no retry (Assumption 2;
Invariant NR's "every capture ends with an exposure or `not_exposed`" holds only for accepted presses); (2) C3(a)'s third
notification is `none` because the tail is used by the second, so the 3 000 ms tail bound is not discriminated
(route: plan); (3) the U2 placeholder file; (4) `LiveRunner::stop` now takes ActionLock; (5) `cr11_c7c`'s refusal text
changed ("not a number"), consistent with NC2/NC3; (6) the tracker actor written as `codex` on a Claude run.
