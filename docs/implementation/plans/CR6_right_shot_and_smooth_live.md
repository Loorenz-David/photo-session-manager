---
phase: CR6_right_shot_and_smooth_live
title: The right shot, a visible loading sweep and a smoother live picture — every photo lands in the shot that was current when the camera fired, even with stray files filed earlier (a late camera report may take a file only from its own session, filed at most 15 s before the report and after the shutter's own request); every photo container on the phone shows a clearly visible gradient sweep from the shutter until its picture has actually loaded; and the phone's live picture is shown at an even pace with at most 150 ms added, comes back at once when the screen is shown again, and reports how old each picture is when drawn, with the camera helper's own summary fixed and its build visible in the log
difficulty: high
projection: no
depends_on: [CR5_live_measurements]
blocked_on: none
---
# CR6 — The right shot, a visible loading sweep, a smoother live picture (changelog D23)

**Tracker:** APPROVED (2026-11-29, opus) — review r1 APPROVED_WITH_NOTES: perimeter = the declared paths (`1b57edbb^..a2ec7fd4`); Review mode green on `1e2a2f2f` (suite stems 52, clock/client_stats 4, sidecar ctest 2/2, phone Vitest 307, typecheck); all 30 rows have a boundary test that fails on the wrong outcome; LR SQL has the four conditions and never writes the exposure's session; H1–H8 hold; 6 notes in `backlog_corrections/CR6_right_shot_and_smooth_live.md`. (implement r1: U1 `1b57edbb`, U2 `9d1f515a`, U3 `6ffea706`; closing gate green: suite 1715, clippy, fmt, sidecar ctest, typecheck, `npm test` 1344.)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
Changelog **D23** (owner 2026-11-29, after the measured work session with the CR5 build):
(U1) **the right shot** (D23 (1), book 10J MC-LV3 / M-LV4): the late-exposure match ("the file came first", F20) may
take only a file of the exposure's own session, filed at most `LATE_REPORT_MS` (15 s) before the report and, for an app
capture, after the shutter's own request; it never rewrites the exposure's session. So a stray file filed earlier
(another session, no session, or long before) never steals a shutter, and the shutter's own file finds its exposure
(§5 **LR**).
(U2) **a visible loading sweep** (D23 (2)): every photo container on the phone shows one clearly visible gradient
sweep from the shutter until its picture has loaded (`load`), the same everywhere; a picture that gave up stays still
(§5 **SW**).
(U3) **a smoother live picture** (D23 (3)): a playout buffer on the phone shows frames at their even capture spacing,
with at most 150 ms added and the newest frame winning after a stall (§5 **PB**); a stale socket is replaced at once
when the screen is shown again (§5 **RV**); the phone measures each frame's age at draw with a clock offset from a
small `clock` exchange and reports it in `client_stats` (§5 **CK**, **LM6a**); the camera helper's `liveview.stats`
window fields reach the log (helper bug fixed, §5 **LM1a**); the Mac logs whether it refreshed the installed helper copy,
and the helper reports its build in `sdk.init` (§5 **HC**).
**Not here** (D23: camera-side, only on the owner's word or a measured gain): RAW size or compression, lowering the
pull rate during uploads, re-encoding frames for phones. Also not here: the FIFO rule of 10E R-I26 (3) itself (a shutter
whose file never comes still takes its session's next file within 300 s; §8 of the master plan), the Mac's own live
view, the reframe editor (it opens on an already loaded picture).

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 3 units, **in order** (correctness first); after each, its **Unit test commands**, then a
`CHECKPOINT (not approved):` commit of that unit's paths. Row ids `CR6·C<n>(<row>)`; tests named after their row
(`cr6_c1a_<slug>`, Rust, C++ and TypeScript alike). Open details: D23 first, then `master_plan_corrections.md` §5 LR,
SW, PB, CK, RV, HC, LM1a, LM6a, then the smallest option; recorded under **Assumptions**. §3's Perimeter rule applies
(it names the construction-only edits this plan expects). Reviewer notes:
`docs/implementation/backlog_corrections/CR6_right_shot_and_smooth_live.md`. **Implementer: Claude** (the orchestrator
launches with `PSM_IMPLEMENTER=claude`); no `implementer:` key.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The right shot: the late match narrowed (same session, 15 s, after the request), the request time from the helper, the log line (LR; D23 (1)) | 4 | 9 | yes (Rust core, infra, integrations; testkit; guide) |
| U2 | The loading sweep: visible, from the shutter until the picture's `load`, the same in every container (SW; D23 (2)) | 2 | 6 | yes (TypeScript phone, CSS, guide) |
| U3 | The live picture: playout buffer, reconnect when shown, clock and frame age, helper summary fix, helper copy and build lines (PB, RV, CK, LM6a, LM1a, HC; D23 (3)) | 6 | 15 | yes (C++ sidecar + build script, Rust integrations, TypeScript phone, guide) |
| **Total** | | **12** | **30** | |

## Read first (whole milestone)
`docs/process/flow.md` (§4, §4A, §6, §7A, §10) · `master_plan_corrections.md` §3, **§4.7, §5 LR, SW, PB, CK, RV, HC,
LM1a, LM6a**, §5 LM (CR5's lines, extended here), §8, §9 · changelog **D19–D23** · book `10J` MC-LV3, M-LV1, M-LV2,
M-LV4, §Architecture (Delivery) · book `10E` §Inventory additions R-I25, R-I26 (association order, FIFO window),
the watchdog paragraph · `master_plan_live.md` §5 **CS2–CS6** (CS4a on the way, CS5 binding an exposure, CS6 binding at
arrival), **PH5, PH5a, PH6a, PH6b, PH6c, PH7** · evidence `sony_camera_lab.md` rows **F16, F20** (late helper events,
~12 s) · `docs/implementation/backlog.md` "P57 reviewer r1, late-exposure match runs on every exposure" · guide
`02_architecture.md` (current shot, phone app, WebSocket), `05_working.md` (§Where the logs are, "How to read a drop"),
`04_change_impact.md`.

## What planning found (verified in code and in the owner's log)
- **Wrong shot, root cause (D23 (a)).** `CurrentShots::bind_exposure` (`crates/core/src/services/current_shot.rs:377`
  untemplated, `:389` templated) calls `tx.match_late_exposure` for **every** exposure. The SQL
  (`crates/infra/src/sqlite/store.rs:943–981`) takes the oldest done, non-duplicate delivery with `exposure_id IS NULL`
  completed within `FIFO_WINDOW_MS` (300 s) before `exposed_at`, **from any session**, marks the exposure `received`
  and sets its `session_id` to the delivery's. In the log, DSC07578/79 were filed at 12:35:34 with no session open
  (delivery `session_id` NULL). Exposure 2303 claimed one, so its `session_id` became NULL and its status `received`.
  The binding stayed: `current_shot.bound … exposure=2303 container=57`, then `set container=58 by=advance`, because a
  claimed delivery whose photo has no bound place row returns no binding and the code advances. Its own file DSC07580
  then found no `Expecting` exposure (`camera_ledger.rs:201`; FIFO candidates `capture_ledger.rs:113–137`). It was not
  on the way either: `hold_times` (`store.rs:915`) and CS4a need `e.session_id = session`. So
  `template_placement.rs:59–66` fell to `bind_arrival` (`current_shot.rs:430–468`), the shot current at arrival:
  `current_shot.bound session=159 exposure=none photo=… container=…` (log line 8272: every later arrival the same,
  the chain). The P57 reviewer predicted this (backlog). The non-transaction `Store::match_late_exposure`
  (`store.rs:3404`, `ports/store.rs:477`) has **no caller**; it goes.
- **What "late" really is (F16, F20).** In the lab, a camera-initiated exposure's helper event reached the app ~12 s
  after its file was filed. `exposed_at` is the helper's own line timestamp (`protocol.rs:198–220`
  `timestamp_ms`; the adapter passes `stamped.timestamp_ms`, `adapter.rs:534–547`), so a late *helper report* (not a
  late read) is what puts a file before its exposure. 15 s covers the evidence with a small margin. A report later
  than that leaves the file bound at arrival (CS6) and the exposure waiting: the "taken but not received" notice after
  60 s says so. That is visible, never a silent misplacement.
- **The helper already says when an app capture was requested.** `capture.exposed` carries `ms_since_capture_request`
  (and `capture_id`) for a capture the app sent (`native/camera-sidecar/src/camera_connection.cpp:150–153`;
  camera-initiated: `association` "none: …", no `capture_id`). Today's parser drops it
  (`protocol.rs:82–86, 292–296`). `requested_at = timestamp_ms − ms_since_capture_request` is on the helper's clock,
  like `exposed_at`. Nothing new needs storing.
- **The watchdog cannot see a lost file while a stray is claimed** (P57 note). An exposure that claims a stray is
  `received`, so if its own file never comes, `watchdog` counts nothing (`camera_ledger.rs:447–530`: it counts
  `Expecting` only). LR fixes this as a side effect; row C4(a) holds it.
- **Already covered, kept green, not new rows.** The prompt proposed rows R2 (shot changed before the file arrives),
  R6 (F20 kept), R7 (burst, files out of order) and R9 (retake with a stray). Here is where each lives:
  - R2: `lv2_c3b_a_late_file_after_a_tap_goes_to_its_shutters_shot`, plus the tap inside C3(a).
  - R6: `lv2_c7b_…` and `p57_…::c3a_late_exposure_finds_filed_photo`. That test has both sessions NULL, so LR's
    same-session rule is NULL-safe. Plus C1(b) and C1(f).
  - R7: `lv5_c3a_five_fast_wifi_shutters_…` and `lv5_c3b_a_phone_tap_and_out_of_order_files_…`.
  - R9: the retake path uses the same `bind_exposure` (`set_after_retake`). The single-cause rows C1(a)–(e) cover its
    rule, and `lv2_c5b` its placement.
  They must stay green unchanged.
- **The loading cue disappears while the picture downloads (D23 (2)).** `PhotoImage.tsx:46–51` shows `.ph-photo-wait`
  only while `previewUrl` is null or after an error. The moment the `<img>` gets its URL the placeholder goes, so
  during the download (seconds on the shared Wi-Fi) the tile is blank. The look (`phone.css:179–220`) is a 10 % band
  at opacity 0.8 over `--ph-chip-border` (#e2e2e0) that the owner found too quiet. Sites:
  - `Dock.tsx:367–368`: one component for the live screen's strip **and** the Preview's photo row (`PhoneApp.tsx:519, 531`).
    Its waiting tile (`isWaiting`, `state.ts:318`) renders the class directly.
  - `Preview.tsx:321`: the Preview's picture.
  The "photo drawer" of D23 is this photo row: `PhotoDrawer.tsx` shows no image. `ReframeEditor.tsx:221` opens on an
  already loaded picture. Today `lv7_c1b` fires `load` but cannot fail on a missing wait, because the placeholder is
  already gone before `load`.
- **The live picture: frames arrive in clumps; nothing paces them.** `LiveCanvas.draw` (`LiveCanvas.tsx:33–63`)
  decodes and draws each accepted frame as soon as it arrives (a newer one replaces one still waiting). Measured
  (D23 (b)): phone rx ≈ drawn, draw 15–18 ms, yet in 29 of 63 windows the longest gap between draws was ≥ 400 ms. The
  frames came in bursts. The Mac already stamps each frame: `captured_at_ms` = the Mac clock when the frame left the
  helper's channel (`crates/core/src/services/live_view.rs:137`; header bytes 24..32, `phone/wire.rs:48–63`;
  phone `decodeFrame`). So the even spacing can be restored on the phone from the frames' own stamps. No Mac change is
  needed for pacing.
- **What a playout buffer can and cannot fix.** It turns clumps of up to its delay (150 ms) into even motion, and after
  a longer stall (e.g. 12:37:17's 1 558 ms with no frame) it shows the newest frame instead of fast-forwarding through
  the burst. It cannot make frames the camera did not send. The camera's own rate (≈19 → 14 fps during a RAW upload,
  D23 (b)) stays a camera-side question (not in CR6).
- **The drop when the page was hidden.** The log shows:
  - From 12:40:58 the phone was hidden (`hidden_ms=3949`, then `hidden_ms=13293 … drawn=0`).
  - Its pongs slowed (`ping_ms_max` 1 361 → 3 514 ms), then the Mac closed it idle.
  - It reconnected at 12:42:21 with `closes=1006:6613:-` and `gap_ms_max=87624.0`.

  `socket.ts:135–150` reconnects at once on `visible` only when no socket object exists. A socket the OS still
  reports `OPEN` after a wake is kept, however dead, until the browser notices (an unknown time). Then the PH7
  delays (500, 1 000 ms …) apply. The browser hides WebSocket pings from the page, so the page needs its own probe:
  the `clock` message (below) is answered by the Mac at once.
- **Frame age needs a clock offset.** `captured_at_ms` is on the Mac's clock and the phone's `Date.now()` on another.
  A `clock` request/answer gives the offset with an error of at most half its round trip, and the smallest round trip
  of the recent samples is used. The age then covers Mac → phone delivery, the playout hold and decoding, not
  camera → Mac (the Mac stamps on arrival from the helper). That hop is in the helper's `pull_ms_*` and `frame_gaps`.
- **Helper summary bug (D23 (c)), verified.**
  - `live_runner.cpp:46`: `for (const auto& kv:stats.window(now,final).items())`. `Fields::items()`
    (`json_log.hpp:43`) returns a reference into the temporary `Fields`, which is destroyed before the loop body
    runs under C++17 (`CMakeLists.txt:20`; the lifetime extension is C++23's P2718).
  - The log's `liveview.stats` lines carry only `epoch errors fps frames repeats`, e.g. log line 8388. The `final`
    line of `LiveRunner::stop` goes through the same function.
  - `tests/test_liveview.cpp:114–161` tests `LiveStats::window()` alone, never the merge.
  - In the stub build `LiveRunner` never streams (`live_view_state` ≠ 2 → `liveview.unavailable`,
    `live_runner.cpp:146–150`). So the test reaches the merge through a function that `emit_stats` calls and that
    builds the whole event's fields.
- **Helper copy refresh is silent.** `crates/integrations/src/camera/runtime.rs:725–737` calls
  `support::sony::refresh_sidecar_copy` (`sony.rs:205–226`) before each helper start. It returns `()`, logs only a
  failure, and `bundled_for → None` skips it with no line. There is also a suspicion, not verified on the work Mac:
  the installed copy is re-signed ad hoc (`sign`, `sony.rs:39–56`), so its bytes differ from the bundled helper and it
  may be "refreshed" at every start. That is harmless (a copy and a sign) but invisible. The new line shows it. Not
  changed here.
- **No build identity in `sdk.init`.** `camera_discovery.cpp:31` writes `success`, `duration_ms` and `sdk_version`
  only, so nothing in the log ties a helper run to the binary that was built. `tools/sidecar/build.sh:44–52` configures
  CMake. It can pass a compile definition.

## Shared for all units
- **Rust boundaries (U1):** `TestApp::with_camera()` and `lv2_current_shot.rs`'s helpers (`t3` = containers A final 1 /
  shoot 2, B final 2 / shoot 1, C final 3 / shoot 3, shooting order B, A, C; `session`, `expose`, `arrive`,
  `place`, `place_binding`, `exposure_binding`, `current`, `set`, `logged`); `TestApp::file_photo(name)` (files a
  delivery with `completed_at` = the fake clock now, session = the active session at that moment, no take-in) and
  `take_in_photo` (it ticks the fake clock by 1 000 ms: row times are absolute from t0, so a test sets the clock to each
  stated time, as `lv5_current_shot.rs`'s `at(a, origin, offset)` does); `a.sessions().deactivate()` / `activate(s)`
  for a file filed with no session; `a.ledger()` (its
  `exposure_observed`, `exposures(None)`, `deliveries()`, `watchdog(now, false)`); the fake clock
  (`a.clock.advance(ms)`). The adapter row uses `lv5_current_shot.rs` fixture4 (`TestApp::with_camera_script(ready)`,
  `a.inject("capture.exposed", json)`, stamped with the fake clock, `inject_text`).
- **Phone (Vitest, U2, U3):** `phoneEnv()` / `startPhone()` (`__tests__/helpers.ts`: fake timers and `Date` from the
  start, `FakeSocket` with `sent`, `accept`, `text`, `binary`, `drop(code)`; `frameBytes({seq, gen, capturedAtMs})`;
  `createImageBitmap` stubbed; `env.drawImage` the canvas spy); fixtures `chairSession`, `waitingSession`,
  `composedSession` (LV10 fixture K); `fireEvent.load` / `fireEvent.error` on the `<img>`. The phone's clocks for PB,
  CK and RV are `Date.now()` (faked), as LM7's.
- **Suite (U3):** `TestPhone::start_with(a, timings)` and a `tokio_tungstenite` client as `lv5_phone_socket.rs:28–59`;
  the installed-support precedent `p50_camera_settings_and_support.rs` (`support::sony::install`); files that are not
  Mach-O are never signed (`sony.rs:40–42`), so test bytes need no `codesign`.
- **C++ (U3):** `tests/test_liveview.cpp`'s `feed_c1a` (the CR5·C1(a) pulls) and a `LivePacer` fed through
  `on_pull`; `Fields::encode_object()`.
- **Core mechanisms** (the only unit tests, flow §4): `Playout` (C9), `ClockSync` (inside C11(c)'s collector path, no
  separate rows), `clock::parse` (C11(b)), `client_stats::parse`/`line` with the age keys (C11(d)),
  `stats_event_fields` (C7).

## Unit 1 — The right shot (D23 (1); LR)

**Unit id:** `CR6·U1` · **Rows:** CR6·C1–C4 · **Changes app files:** yes

### Goal
The late-exposure match of `bind_exposure` takes a delivery only of the exposure's own session (NULL-safe), filed at
most `LATE_REPORT_MS` = 15 000 ms before `exposed_at` and, when the exposure has a request time, not before it; it never
writes the exposure's `session_id`; a match logs `ledger.late_match exposure= delivery= age_ms=`. The direct adapter
passes the request time of an app capture from `capture.exposed`'s `ms_since_capture_request`. The dead non-transaction
copy of the match goes. Nothing else in the ledger, the FIFO rule, CS1–CS8 or the windows of holds changes.

### Read first
`crates/core/src/{domain/camera.rs (FIFO_WINDOW_MS, ExposureObserved, NewExposure), ports/store.rs (StoreTx::match_late_exposure, Store::match_late_exposure),
services/current_shot.rs (bind_exposure, bind_arrival), services/camera_ledger.rs (exposure_observed, decide_and_place, watchdog),
mechanisms/capture_ledger.rs (associate), services/template_placement.rs (place_arrival)}` · `crates/infra/src/sqlite/store.rs`
(`match_late_exposure` both copies, `hold_times`) · `crates/integrations/src/camera/{sidecar/protocol.rs (CaptureExposed),
direct/adapter.rs (apply: CaptureExposed)}` · `native/camera-sidecar/src/camera_connection.cpp:130–160` (what
`capture.exposed` carries) · tests `crates/testkit/tests/suite/{lv2_current_shot.rs (C3, C7), lv5_current_shot.rs
(fixture4, C3), p57_camera_auto_take_back_and_run2_fixes.rs (c3a), p44_capture_ledger.rs}`.

### Files
Edited:
- Core:
  - `crates/core/src/domain/camera.rs`: `LATE_REPORT_MS`, and `ExposureObserved.requested_at`.
  - `crates/core/src/ports/store.rs`: the `StoreTx::match_late_exposure` signature changes, and
    `Store::match_late_exposure` is removed.
  - `crates/core/src/services/current_shot.rs`: `bind_exposure` gains `requested_at`.
  - `crates/core/src/services/camera_ledger.rs`: passes it.
- Infra: `crates/infra/src/sqlite/store.rs`: the SQL of LR1, and the non-transaction copy removed.
- Integrations:
  - `crates/integrations/src/camera/sidecar/protocol.rs`: `CaptureExposed.ms_since_capture_request`, plus its
    existing inline parse test literal.
  - `crates/integrations/src/camera/direct/adapter.rs`: `requested_at`.
- Tests: `crates/testkit/tests/suite/lv2_current_shot.rs` (rows C1, C3, C4) and
  `crates/testkit/tests/suite/lv5_current_shot.rs` (row C2).

**Construction-only edits expected** (§3 Perimeter rule (a), assertions unchanged, listed in the handoff): every other
`ExposureObserved { … }` literal gains `requested_at: None`. These are `crates/testkit/tests/suite/{p48_camera_ownership.rs,
lv2_phone_ops.rs, p44_capture_ledger.rs, p57_camera_auto_take_back_and_run2_fixes.rs, lv2_phone_http.rs,
t2_template_placement.rs, t4_template_retake_shift.rs, p61_storage_cleanup_and_budget.rs, lv9_phone_incoming.rs}`
plus the helpers in `lv2_current_shot.rs` and `lv5_current_shot.rs`. 11 files construct it in tests (counted with
`grep -c "ExposureObserved {"`).

An existing test that relied on a late match older than 15 s, across sessions, or before an app capture's request
changes behaviour under LR. Each one is listed in the handoff as a changed test, with the LR clause that changed it.

Guide:
- `02_architecture.md` §Current shot (the late match: same session, 15 s, after the request; the log line).
- `05_working.md` §Where the logs are: a row `ledger.late_match`, and a recipe line "A photo in the wrong shot".
- `01_product.md` §Book pending updates: a row "10E R-I25 late match: same session, ≤ 15 s, after the capture request
  (CR6·U1, LR)".
- `04_change_impact.md`: a row "changing `LATE_REPORT_MS` or the late match → CS5, CS4a holds, the watchdog and the
  rows of CR6·U1 together".

### Core mechanisms
None (the rule is SQL in one transaction; every row is at the ledger boundary).

### Ordered tasks
1. `domain/camera.rs`: `pub const LATE_REPORT_MS: i64 = 15_000;` beside `FIFO_WINDOW_MS` (unchanged), with a doc
   line citing F16/F20; `ExposureObserved.requested_at: Option<i64>`.
2. `ports/store.rs` + `store.rs`: `StoreTx::match_late_exposure(&mut self, exposure_id: i64, session_id: Option<i64>,
   from: i64, to: i64) -> Result<Option<ShotBinding>>` with LR1's SQL; returns also the matched delivery's id and
   `completed_at` for the log (shape delegated, e.g. `Option<LateMatch {delivery_id, completed_at, binding}>`). Remove
   `Store::match_late_exposure` and its SQLite implementation.
3. `current_shot.rs::bind_exposure(store, events, exposure, requested_at: Option<i64>)`: both call sites pass
   `from = max(exposure.exposed_at − LATE_REPORT_MS, requested_at.unwrap_or(i64::MIN))`, `to = exposure.exposed_at`,
   `session_id = exposure.session_id`; on a match log `ledger.late_match exposure=<id> delivery=<d>
   age_ms=<exposed_at − completed_at>` (target `psm::camera`, after the commit, beside `current_shot.bound`). The CS5
   binding rule on a match is unchanged.
4. `camera_ledger.rs::exposure_observed`: passes `e.requested_at`.
5. `protocol.rs`: `CaptureExposed { …, ms_since_capture_request: Option<i64> }` (`f` optional integer); `adapter.rs`:
   for a non-camera-initiated `capture.exposed` with a `capture_id` and that field,
   `requested_at = Some(stamped.timestamp_ms − ms)`; otherwise `None`.
6. Tests; construction-only edits; guide.

### Criteria (4 criteria, 9 rows)
Fixture for C1, C3, C4: `t3`, a session `s` of type "Chair" active (so shooting order B, A, C; the default current shot
is B). "Stray" = `file_photo("DSC07578.ARW")` (and `…79` where two) filed at the stated time; "taken in" =
`take_in_photo`. Exposures through `a.ledger().exposure_observed` with `initiated: Camera`, `capture_id: None`,
`requested_at` as stated, `at` = the fake clock now.

| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR6·C1(a) | the ledger (`exposure_observed`, `deliveries()`, `exposures(None)`), placement | **session only:** with no session active, a stray filed at t0; then `s` activated; at t0 + 5 000 a shutter (`requested_at` None); at t0 + 9 000 its file `DSC07580.ARW` filed and taken in | the stray's delivery keeps `exposure_id` NULL; the exposure's `session_id` = `s` and its delivery = `DSC07580`'s (association `fifo`); `DSC07580`'s photo is Main in B (slot 2); current shot after = A | LR1 (2), D23 (1), M-LV4 |
| CR6·C1(b) | same (fresh app) | **window edge, inside:** `s` active; a stray filed at t0 and taken in (bound at arrival to B; current → A); at t0 + 15 000 a shutter | the stray's delivery `exposure_id` = the exposure; the exposure's binding = B (`exposure_binding` = (1, B)); current shot still A (no second advance) | LR1 (3) (`completed_at = exposed_at − 15 000` matches), CS5, F20 |
| CR6·C1(c) | same (fresh app) | **window edge, outside:** as (b) with the shutter at t0 + 15 001 | the stray's delivery `exposure_id` NULL; the exposure's binding = A; current shot after = C; the exposure's status `expecting` | LR1 (3) |
| CR6·C1(d) | same (fresh app) | **request rule:** as (b), stray at t0; the shutter at t0 + 3 000 with `requested_at` = t0 + 1 000 | the stray's delivery `exposure_id` NULL; the exposure's binding = A, status `expecting`; current shot after = C | LR1 (4) (a file filed before the shutter's own request is never its file) |
| CR6·C1(e) | same (fresh app) | as (d) with `requested_at` = t0 − 1 000 | the stray's delivery `exposure_id` = the exposure; binding = B; current shot still A | LR1 (4) (only a file before the request is refused) |
| CR6·C1(f) | the log (thread-scoped `logged`), the ledger | **F20 shape:** `s` active; a file filed at t0 and taken in; at t0 + 12 000 a shutter (the call inside `logged`) | exactly one line containing `ledger.late_match exposure=<the exposure id> delivery=<the file's delivery id> age_ms=12000`; the exposure's binding = B; at t0 + 12 000 + 61 000, `watchdog(now, false).raised` is false | LR1 (log line), F20, P57 C3(a) |
| CR6·C2(a) | the ledger through the fake helper (`lv5_current_shot.rs` fixture4: connected, a templated session active) | a delivery filed at t0 in the session (`file_photo`, taken in); at t0 + 3 000 `inject("capture.exposed", {success: true, transport: "wifi", capture_id: "c-1", ms_since_capture_request: 2000, association: "latest_release_provisional"})`, ticked until the exposure exists | the new exposure's status `expecting`; the delivery's `exposure_id` NULL (requested at t0 + 1 000, after the file) | LR2 (the adapter turns `ms_since_capture_request` into `requested_at`) |
| CR6·C3(a) | the ledger, placement (the log's shape, end to end) | with no session active, strays `DSC07578`, `DSC07579` filed at t0; `s` activated at t0 + 100 000; at t1 = t0 + 154 000 shutter E1; at t1 + 3 000 `set(s, Shot(C))` (the person moves on); at t1 + 6 000 `DSC07580` filed and taken in; at t1 + 10 000 shutter E2; at t1 + 14 000 `DSC07581`; at t1 + 20 000 shutter E3; at t1 + 25 000 `DSC07582` | `DSC07580` Main in B (slot 2), `DSC07581` Main in C (slot 3), `DSC07582` Main in A (slot 1); each file's delivery `exposure_id` = E1, E2, E3 in that order; both strays' deliveries `exposure_id` NULL; E1–E3 each `session_id` = `s` | D23 (1) (the log's chain, 12:35–12:41), M-LV4, LR1 (regression of the whole; single causes are C1(a)–(e)) |
| CR6·C4(a) | the ledger's watchdog | `s` active; a stray filed at t0 and taken in; at t0 + 20 000 a shutter whose file never comes; then the clock at t0 + 20 000 + 61 000 | `watchdog(now, false)`: `pending_count` 1, `raised` true; the stray's delivery `exposure_id` NULL | LR1 (3), 10E watchdog, backlog P57 note (a lost file is no longer hidden by a stray) |

### Delegated choices
The return shape of the transaction's match (binding plus the delivery id and time for the log) · whether
`requested_at` reaches `bind_exposure` as a parameter or inside a small struct · the name of the optional-integer
accessor in `protocol.rs`.

### Notes
- Unchanged and kept green: `FIFO_WINDOW_MS` (300 s) and every use of it (`associate`'s FIFO rule, `hold_times`, CS4a
  on the way, `shot_order` counter runs); `lv2_c3b`, `lv2_c7b`, `lv5_c3a`, `lv5_c3b`, `p57::c3a` (both sessions NULL:
  LR1 (2) is NULL-safe, `d.session_id IS e.session_id`).
- A report later than 15 s, or after a session switch between the file and the report, does not match: the file stays
  bound at arrival and the exposure waits; the notice after 60 s makes it visible (§8 of the master plan).
- Strays filed with no session stay unmatched; they are Unassigned files, as 10E R-I28 files them.

### Unit test commands
`cargo test -p psm-testkit --test suite -- lv2_current_shot:: lv5_current_shot:: p57_camera_auto_take_back_and_run2_fixes::
p44_capture_ledger:: lv9_phone_incoming:: t2_template_placement:: t4_template_retake_shift::` · `cargo test -p psm-integrations
--lib camera::sidecar::protocol::` · `cargo test -p psm-core --lib` · `cargo clippy -p psm-core -p psm-infra -p
psm-integrations -p psm-testkit --all-targets -- -D warnings`

## Unit 2 — The loading sweep (D23 (2); SW)

**Unit id:** `CR6·U2` · **Rows:** CR6·C5–C6 · **Changes app files:** yes (TypeScript phone, CSS, guide)

### Goal
`PhotoImage` keeps its placeholder over the picture until the picture's `load` event for its current preview and
attempt; a later preview of a photo already shown in that container shows no placeholder (the old picture stays until the
new one has loaded); a failure and giving up behave as today. The placeholder's look becomes a clearly visible gradient
sweep (SW3), one class for every container, so the waiting tile from the shutter, the "no preview yet" state and the
download look the same.

### Read first
`apps/desktop/src/phone/{components/PhotoImage.tsx, components/Dock.tsx (waiting tile, PhotoImage), components/Preview.tsx
(:315–325), state.ts (isWaiting), api.ts (previewUrl), phone.css (:1–21 tokens, :170–225)}` · tests
`__tests__/{lv6_images.test.tsx, lv7_loading_cue.test.tsx, lv9_incoming.test.tsx (C4, C6), helpers.ts (chairSession, waitingSession, composedSession)}`.

### Files
New: `apps/desktop/src/phone/__tests__/cr6_loading_sweep.test.tsx`. Edited:
`apps/desktop/src/phone/{components/PhotoImage.tsx, phone.css}` (and `components/Preview.tsx` / `components/Dock.tsx`
only if the overlay needs a positioned parent there). **Earlier tests expected to change** (behaviour D23 changed; listed
in the handoff):
- `lv6_images.test.tsx`:
  - `lv6_c4b`: `waits` is 1, not 0, until the `<img>` loads; add `fireEvent.load` before the 0.
  - `lv6_c4c`: after each retry's request, and after the new version `k2` at its end (that photo never loaded),
    `waits` is 1 until `load`.
- `lv9_incoming.test.tsx` `lv9_c4d`: its last assertion holds after `fireEvent.load` of the tile's `<img>`.
- `lv7_loading_cue.test.tsx`: unchanged if SW3's CSS keeps one moving rule and the two placeholder rules
  (`.ph-photo-wait`, `::before`) with `pointer-events: none`. Keep that structure.

Guide:
- `01_product.md` §Phone (line ~283): "a quiet loading cue" becomes "a clearly visible loading sweep from the shutter
  until the picture is shown".
- `02_architecture.md` §Phone app (line ~1218): the placeholder stays until the `<img>` loads, plus SW3.

### Core mechanisms
None.

### Ordered tasks
1. `PhotoImage.tsx`: state per `(photo_id, preview, attempt)` gains `loaded`; while `src` is a string, not failed, not
   loaded, and the photo has not shown a picture in this component instance before, render the picture **and** the
   placeholder (`.ph-photo-wait`, `data-testid="photo-wait"`, no `data-gave-up`, no children text) covering the picture's
   box; `onLoad` on the `<img>` (both the plain and the composed path) sets `loaded` and records the photo as shown.
   Text children ("Preparing preview…", dock tags stay outside) show only in today's cases (no preview, failure).
2. `phone.css`: SW3 (base, band, timing); keep the gave-up rule and the reduced-motion rule; keep exactly the two
   `.ph-photo-wait` / `.ph-photo-wait::before` rules.
3. Tests; changed tests; guide.

### Criteria (2 criteria, 6 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR6·C5(a) | the dock tile (Vitest, `startPhone`, `chairSession` with photo 201 in shot B, preview `"k1"`) | the phone starts; then `fireEvent.load` on tile "02 · Back"'s `<img>` | before the load: the tile holds the `<img>` with src `/api/phone/v1/photos/201/preview?pair=T&v=k1` **and** one `photo-wait` without `data-gave-up`; after: no `photo-wait`, the `<img>` still there | SW2, D23 (2) ("until its picture is actually shown") |
| CR6·C5(b) | the Preview (same fixture, preview `"k1"`) | tap tile B; then `fireEvent.load` on `preview-photo` | before: `preview-photo` present and a `photo-wait` inside the Preview's viewport, no "Preparing preview…" text; the Preview's strip tile "02 · Back" also shows a `photo-wait` until its own `<img>` loads; after the viewport's load: no `photo-wait` in the viewport | SW1 (every container), SW2 |
| CR6·C5(c) | the dock tile (`composedSession`) | the phone starts; then `fireEvent.load` on the `<img>` inside tile B's `composed-frame` | before: `composed-frame` present and a `photo-wait` in the tile; after: none | SW2 (the composed path, PH6c) |
| CR6·C5(d) | the dock tile (`chairSession`, preview `"k1"`) | the tile's `<img>` loads; then the Mac sends preview `"k2"` (`macChanges`) | after `"k2"`: the `<img>` src ends `&v=k2` and the tile has no `photo-wait` (before and after any `load`) | SW2 (a new version of a picture already shown is not a wait) |
| CR6·C5(e) | the dock tile, end to end (`waitingSession`: a photo on its way to shot C, "03 · Container 3") | (1) start; (2) the photo exists, preview null (`macChanges`); (3) preview `"k1"`; (4) `fireEvent.load` on its `<img>` | `photo-wait` present at (1), (2) and (3); at (3) the `<img>` is requested; absent at (4) | SW2 ("from the shutter until the picture is drawn"), PH6b |
| CR6·C6(a) | the phone's stylesheet as shipped (comments removed, as `lv7_loading_cue.test.tsx` reads it) | the `.ph-photo-wait` and `.ph-photo-wait::before` rules outside `@media`, and the `:root` tokens | the placeholder's `background` is `var(--ph-<token>)` whose `:root` value has a relative luminance ≤ 0.65 (sRGB, WCAG formula); the `::before` background is a `linear-gradient` naming `var(--ph-white)`, and its `opacity` is absent or ≥ 0.9; exactly one `animation` among the two rules, its duration 1.2–1.6 s and `infinite` | SW3 ("clearly visible"; fails on today's `--ph-chip-border` #e2e2e0 ≈ 0.76 at opacity 0.8) |

### Delegated choices
The placeholder's DOM placement over the picture (a sibling in the tile / viewport, or a wrapper) as long as it covers the
picture's box and the existing tests' selectors still find the picture · the band's angle and width, easing (linear or
ease-in-out) inside SW3 · how "already shown" is kept (a ref of the photo id that loaded).

### Notes
- Kept: the gave-up placeholder stays still (`data-gave-up`, `lv9_c6a`); reduced motion stops the sweep (`lv7_c2a`);
  the placeholder takes no pointer events (`lv7_c3a`); a waiting tile takes no tap (`lv9_c4c`, `lv9_c5b`).
- `ReframeEditor` is not changed (it opens on a picture already loaded in the Preview).
- The sweep starts when the phone learns of the shutter (PH6b's `incoming`, after CS5's `SessionChanged`, ≈ 0.6–1 s
  after the press); no optimistic tile is added.

### Unit test commands
`cd apps/desktop && npx vitest run src/phone` · `npm run typecheck`

## Unit 3 — The live picture (D23 (3); PB, RV, CK, LM6a, LM1a, HC)

**Unit id:** `CR6·U3` · **Rows:** CR6·C7–C12 · **Changes app files:** yes

### Goal
- **Pacing (PB).** The phone passes each accepted frame through a `Playout` before `LiveCanvas.draw`. It shows frames
  at their capture spacing, with at most `PLAYOUT_DELAY_MS` (150 ms) added after the fastest recent transit. The first
  frame of a generation shows at once. After a stall the newest due frame wins.
- **Clock (CK).** The phone and the Mac exchange `clock` texts. The Mac answers with its time.
- **Frame age (CK, LM6a).** The phone keeps the offset from the sample with the smallest round trip. It measures
  each drawn frame's age and sends `age_ms_avg` / `age_ms_max` in `client_stats`. The Mac validates the two keys and
  logs them.
- **Reconnect (RV).** When the screen is shown again with an open socket, the phone sends a `clock` probe. If nothing
  arrives within `PROBE_MS` (3 000 ms), it abandons the socket and opens a new one at once.
- **Helper summary (LM1a).** The helper builds `liveview.stats` through `stats_event_fields`, so the LM1 window fields
  reach the log, the `final` line included.
- **Helper copy and build (HC).** The Mac logs `camera.helper_copy state= bundle=` at each helper start. The helper's
  `sdk.init` carries `build=`.

### Read first
`apps/desktop/src/phone/{socket.ts, stats.ts, components/LiveCanvas.tsx, PhoneApp.tsx (onFrame, onDemand, LiveCanvas
wiring)}` · `crates/integrations/src/phone/{ws.rs (:455–500 reader, outlet.push), client_stats.rs, mod.rs}` ·
`crates/integrations/src/camera/{runtime.rs (:715–740), support/sony.rs (:22–56, :205–226), support/mod.rs (installed,
bundled_for)}` · `native/camera-sidecar/{include/crlab/liveview.hpp (LivePacer, LiveStats), include/crlab/json_log.hpp,
src/live_runner.cpp (:37–50 emit_stats, :160–170 stop), src/camera_discovery.cpp (:25–33), CMakeLists.txt,
tests/test_liveview.cpp}` · `tools/sidecar/build.sh` · tests `__tests__/{helpers.ts, cr5_client_stats.test.tsx,
lv3_socket.test.ts, lv3_shell.test.tsx}`, `crates/testkit/tests/suite/{lv5_phone_socket.rs, cr5_live_measurements.rs,
p50_camera_settings_and_support.rs}`.

### Files
New:
- Phone:
  - `apps/desktop/src/phone/playout.ts` (PB `Playout`).
  - `apps/desktop/src/phone/clock.ts` (CK `ClockSync`).
  - `apps/desktop/src/phone/__tests__/cr6_core.test.ts` (C9).
  - `apps/desktop/src/phone/__tests__/cr6_live.test.tsx` (C10, C11(c), C12).
- Mac: `crates/integrations/src/phone/clock.rs` (`parse`, `reply`; inline rows C11(b)).
- Suite: `crates/testkit/tests/suite/cr6_live.rs` (C8, C11(a)), plus `mod cr6_live;` in `suite/main.rs`.

Edited:
- Phone:
  - `apps/desktop/src/phone/socket.ts`: the clock requests, the probe on visible, the stale close and reconnect.
  - `apps/desktop/src/phone/stats.ts`: the age fields.
  - `apps/desktop/src/phone/components/LiveCanvas.tsx`: `onFrameDrawn(drawMs, capturedAtMs)`.
  - `apps/desktop/src/phone/PhoneApp.tsx`: the playout between `onFrame` and `draw`, reset on a generation change.
- Mac:
  - `crates/integrations/src/phone/ws.rs`: answers `clock`.
  - `crates/integrations/src/phone/client_stats.rs`: the age keys, plus inline rows C11(d).
  - `crates/integrations/src/phone/mod.rs`.
  - `crates/integrations/src/camera/support/sony.rs`: `HelperCopy`.
  - `crates/integrations/src/camera/runtime.rs`: the `camera.helper_copy` line.
- Sidecar:
  - `native/camera-sidecar/include/crlab/liveview.hpp`: `stats_event_fields`.
  - `native/camera-sidecar/src/live_runner.cpp`: `emit_stats` uses it.
  - `native/camera-sidecar/src/camera_discovery.cpp`: `build=`.
  - `native/camera-sidecar/CMakeLists.txt`: `CRLAB_BUILD_ID`.
  - `native/camera-sidecar/tests/test_liveview.cpp`.
  - `tools/sidecar/build.sh`: passes the build id.

**Earlier tests expected to change** (listed in the handoff):
- `cr5_client_stats.test.tsx` `cr5_c7a…`: its three frames get distinct `capturedAtMs`, 50 ms apart, delivered
  50 ms apart, and the phone advances ≥ 150 ms before the "3 drawn" assertion. Same-instant frames with one stamp
  never happen live, and under PB only the newest of them is drawn. The assertions are unchanged.
- `cr5_live_measurements.rs` `cr5_c6a…`: the expected `phone.client_stats` line ends ` age_ms_avg=- age_ms_max=-`
  (LM6a, keys absent in V).
- Any `lv3_socket.test.ts` row that shows the page again over an open socket and expects no new socket after ≥ 3 s
  without a message from the Mac: it gets a Mac message within 3 s (RV1).

Guide:
- `02_architecture.md`:
  - §Phone app: `playout.ts`, `clock.ts`, RV.
  - §WebSocket: the `clock` text both ways, and the `client_stats` age keys.
  - The helper's stats function, and the helper copy line.
- `05_working.md`:
  - Log rows: `camera.helper_copy`, `sdk.init … build=`, and the extended `phone.client_stats`.
  - "How to read a drop" step 5 gains "`age_ms_*` = how old the picture was when drawn (Mac → phone + ≤ 150 ms
    playout + decode)".
  - §Release build: check that `sdk.init build=` matches the build.
- `04_change_impact.md`: a row "changing `PLAYOUT_DELAY_MS`, the `clock` message or `PROBE_MS` → PB/CK/RV, the age
  in `client_stats`, the recipe".
- `03_rules_and_principles.md`: under live logs, "the phone's picture is paced, never delayed more than 150 ms".

### Core mechanisms
`Playout` (C9), `clock::parse` (C11(b)), `client_stats::parse` / `line` with LM6a (C11(d)), `stats_event_fields` (C7).

### Ordered tasks
1. Sidecar (LM1a): `Fields stats_event_fields(uint32_t epoch, const LivePacer& pacer, double fps, const Fields& window)`
   in `liveview.hpp` (the cumulative `epoch frames repeats errors fps` then every field of `window`, in its order);
   `emit_stats` = `Fields window = stats.window(now, final); log.emit("liveview.stats", stats_event_fields(epoch, pacer,
   fps, window));` (`fps` computed as today).
2. Sidecar (HC2): `CRLAB_BUILD_ID` compile definition (CMake cache string, default `"unknown"`); `sdk.init` gains
   `.str("build", CRLAB_BUILD_ID)`; `tools/sidecar/build.sh` passes `-DCRLAB_BUILD_ID=<git rev-parse --short=12
   HEAD>[-dirty]` (`-dirty` when `git status --porcelain -- native/camera-sidecar` is not empty; `unknown` outside git).
3. Mac (HC1): `refresh_sidecar_copy` returns `HelperCopy {state, bundle}`; `runtime.rs` logs `camera.helper_copy
   state=<refreshed|current|not_installed|test|no_bundle|failed> bundle=<12 hex|->` once per helper start.
4. Mac (CK1, LM6a): `phone/clock.rs` (`parse(text) -> Option<i64>`, `reply(t, mac_ms) -> String`); `ws.rs` reader:
   demand → clock → `client_stats` → rejected, in that order; a clock request is answered through `outlet.push` with
   `mac_ms` = `SystemTime` ms; `client_stats.rs`: the optional `age_ms_avg`, `age_ms_max` keys (R8 range) and their two
   fields at the end of the line.
5. Phone (PB): `playout.ts` `Playout` (PB1–PB4); `PhoneApp` (or the socket's frame handler): every accepted frame →
   `push(frame, Date.now())`, one timer at `nextDue()`, on it `take(Date.now())` → `LiveCanvas.draw`; `reset()` on every
   new demand generation and on every socket open.
6. Phone (CK2): `clock.ts` `ClockSync`; `socket.ts` sends `{"type":"clock","t":Date.now()}` on each open and at each
   report tick, hands each `clock` reply to `ClockSync`; `LiveCanvas.onFrameDrawn(drawMs, capturedAtMs)`; the collector
   records `age = drawnAt + offset − capturedAtMs` (clamped to 0…600 000) when an offset exists; `stats.ts` reports
   `age_ms_avg`, `age_ms_max` (one decimal, `null` without values).
7. Phone (RV1): on `visible`, an `OPEN` socket gets a probe; no message within `PROBE_MS` → abandon, record the close
   `(4000, "stale")`, connect now (attempt 0); `CONNECTING` → nothing; none → connect now (as today).
8. Tests; changed tests; guide.

### Criteria (6 criteria, 15 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR6·C7(a) | `stats_event_fields` (C++ core mechanism; `encode_object()`) | a `LivePacer` after `reset(1)` and three `on_pull` calls (Ok frame 7, Ok repeat 7, Ok frame 8, 1 000 bytes each, 50 ms apart); a `LiveStats` fed with `feed_c1a`; window read at 10 000; epoch 1, fps 20.0 | the object holds `"epoch":1`, `"frames":<pacer.frames()>`, `"repeats":<pacer.repeats()>`, `"errors":<pacer.errors()>`, `"fps"` encoded exactly as `Fields().dbl("fps", 20.0)` encodes it, **and** every LM1 window field with CR5·C1(a)'s values: `"window_ms":10000,"pulls":8,"new_frames":2,"same_frames":1,"not_updated":1,"empty":1,"failed":3,"error_codes":"0x00008000:2,0x00008207:1","pull_ms_avg":0.6,"pull_ms_max":2.0,"jpeg_bytes_avg":2000,"jpeg_bytes_max":3000,"frame_gaps":0,"final":false` | LM1a, D23 (c) ("the helper's summary fixed") |
| CR6·C7(b) | same | after (a), one pull (Ok, 0, 300 µs, not forwarded, 8, 3 000) and `stats_event_fields` with the window read as final at 12 500 | `"window_ms":2500`, `"pulls":1`, `"same_frames":1`, `"error_codes":"-"`, `"final":true`, and the cumulative keys present | LM1a (the `final` line through the same function) |
| CR6·C8(a) | `support::sony::refresh_sidecar_copy` (suite `cr6_live.rs`; support installed as `p50` does, its `camera-sidecar` = the bytes `"old helper"`) | the bundled file holds `"new helper"` | returns `HelperCopy {state: Refreshed, bundle: <first 12 hex of SHA-256("new helper")>}`; the installed `camera-sidecar` now holds `"new helper"` | HC1, D23 (3) ("a log line when the helper copy is refreshed or current") |
| CR6·C8(b) | same | after (a), called again with the same bundle | `HelperCopy {state: Current, bundle: <same 12 hex>}`; the installed bytes unchanged | HC1 |
| CR6·C9(a) | `Playout` (TS core mechanism; `push(frame, now)` then `take(now)` at each listed time; frames gen 1) | (seq, captured `c`, arrival `a`): (1, 0, 1 000), (2, 50, 1 010), (3, 100, 1 160), (4, 150, 1 165), (5, 200, 1 170), (6, 250, 1 250); `take` called at every whole ms 1 000…1 400 | `take` returns seq 1 at 1 000, 2 at 1 160, 3 at 1 210, 4 at 1 260, 5 at 1 310, 6 at 1 360, and `null` at every other call; no frame returned more than 150 ms after its arrival | PB1–PB3 (even spacing from the frames' stamps; first frame of a generation at once; bound 150 ms) |
| CR6·C9(b) | same (continues (a)) | seq 7…12 with `c` 300, 350, …, 550 all arriving at 2 600; `take(2 600)`; then seq 13 (`c` 600) arriving at 2 610 and `take(2 610)` | `take(2 600)` returns seq 12; seq 7–11 are never returned by any later `take`; `take(2 610)` returns seq 13 | PB3 (after a stall the newest due frame wins; a late frame is shown on arrival, never queued) |
| CR6·C9(c) | same (continues (b)) | seq 14… with `c` 650, 700, …, 1 400 (step 50), each arriving at `c` + 2 010; `take` at every whole ms to 3 600 | each frame arriving at ≤ 3 210 is returned at its arrival; each arriving at ≥ 3 260 is returned at arrival + 150; no frame is returned more than 150 ms after its arrival | PB2 (the delay is a constant bound: after the network got slower the buffer re-bases on the window, it never grows) |
| CR6·C9(d) | same (fresh) | gen 1: (1, 0, 0), `take(0)`; (2, 50, 20); (3, 100, 60); then gen 2: (1, 120, 100); `take` at 100, 170, 210 | `take(0)` → gen 1 seq 1; `take(100)` → gen 2 seq 1; `take(170)`, `take(210)` → `null` (gen 1's seq 2 and 3 never returned) | PB4 (a new demand generation empties the buffer; its first frame shows at once) |
| CR6·C10(a) | the live canvas (Vitest, `startPhone`, hold so Live is demanded, gen = the last demand's) | at T `binary(frameBytes({seq: 1, gen, capturedAtMs: K}))`; at T + 200 seq 2, 3, 4 with `capturedAtMs` K + 50, K + 100, K + 150 in one go; then `advance` 49, 1, 50 | `env.drawImage` call count: 1 after seq 1; 2 right after the burst (T + 200); still 2 at T + 249; 3 at T + 250; 4 at T + 300 | PB at the phone's boundary, D23 (3) ("steady pacing on the phone instead of bursts") |
| CR6·C11(a) | the phone socket (suite `cr6_live.rs`, `TestPhone::start_with`, `tokio_tungstenite` client) | the client sends `{"type":"clock","t":123}`; then `{"type":"clock","t":-1}` and `{"type":"clock","t":1,"x":0}`; then `{"type":"clock","t":456}` | to the first: one text `{"type":"clock","t":123,"mac_ms":m}` with `before ≤ m ≤ after` (system ms taken before the send and after the read); to the two invalid ones: no `clock` text within 500 ms; to the last: `t` 456 answered; the socket stays open throughout | CK1 |
| CR6·C11(b) | `clock::parse` (Rust core mechanism, inline) | `{"type":"clock","t":0}`, `{"type":"clock","t":9007199254740991}`; then `t` −1, 1.5, `"1"`, 9007199254740992, no `t`, an extra key, `type` `"demand"`, a 129-byte text, `not json` | the first two → `Some(0)`, `Some(9007199254740991)`; each of the other nine → `None` | CK1 (the clock text's rules, enumerated) |
| CR6·C11(c) | the reports the phone sends (`FakeSocket.sent`) | phone A: socket accepted at t₀ (the phone sends `clock` `{t: t₀}`); at t₀ + 40 the Mac answers `{type: "clock", t: t₀, mac_ms: M}`; hold; at t₀ + 200 frame seq 1 with `capturedAtMs` M + 100; report at t₀ + 10 000. Phone B (fresh): the same with no clock answer | A: the report has `age_ms_avg` 80, `age_ms_max` 80 (= (t₀ + 200) + (M − (t₀ + 20)) − (M + 100)); B: `frames_drawn` 1, `age_ms_avg` null, `age_ms_max` null; both sent a `clock` request on open | CK2, LM6a, D23 (3) ("the frame's age at draw measured") |
| CR6·C11(d) | `client_stats::parse` and `line` (Rust core mechanism, inline) | CR5's V; V + `"age_ms_avg":80.0,"age_ms_max":120.5`; V + both `null`; V + `"age_ms_avg":600001`; V + `"age_ms_max":-1`; V + `"age_ms_avg":"x"` | V and the two next accepted; their lines end `age_ms_avg=- age_ms_max=-`, `age_ms_avg=80.0 age_ms_max=120.5`, `age_ms_avg=- age_ms_max=-`; the last three rejected | LM6a (optional keys, R8's range) |
| CR6·C12(a) | the phone's sockets (`env.sockets`, `FakeSocket.sent`) | socket accepted at t₀; hidden at t₀ + 1 000; visible at t₀ + 5 000; the Mac sends nothing; the second socket accepted at t₀ + 8 100 | at t₀ + 5 000 one `clock` text sent on the first socket; one socket at t₀ + 7 999; at t₀ + 8 000 a second socket exists and the first is closed; the second socket's first report has `reconnects` `[{"code":4000,"reason":"stale","down_ms":100}]` | RV1, D23 (3) ("an immediate reconnect when the page becomes visible again") |
| CR6·C12(b) | same | as (a), but at t₀ + 5 500 the Mac answers the probe (`{type: "clock", t: t₀ + 5 000, mac_ms: …}`) | one socket at t₀ + 10 000; no reconnect entry in the next report | RV1 (a live socket is kept) |

### Delegated choices
Where the playout timer lives (`PhoneApp` or a small hook) as long as one `Playout` serves the visible live canvas · how
`ClockSync` keeps its samples (the last 4) and drops a reply whose `t` was not requested or whose round trip exceeds
5 000 ms · the C++ test's pacer pulls (any that give known `frames`/`repeats`/`errors`) · how `HelperCopy` is spelled in
Rust (`enum` + struct) · where the `-dirty` check runs in `build.sh`.

### Notes
- Unchanged: the Mac's hub, `LatestSlot`s and skips (HB1–HB5), `PhoneTimings` (ping 5 s, idle 15 s, stall 15 s, report
  10 s), PH5a, `reconnectDelay` and the PH7 delays after a close while visible, the PH7 gen/seq filter (Playout sits
  after it), the camera-side pacing (`LivePacer`, FC2), frame bytes (H3: never re-encoded).
- Taps (hold, lock, focus) act on the picture as shown: the canvas shows the frame the playout released; focus taps
  use screen coordinates (unchanged); a release of the hold is a new generation and empties the buffer (PB4).
- `client_stats` stays `v: 1`: the two keys are optional, so an older phone page still validates; the phone page is
  served by the Mac each time (no service worker), so new pages send them.
- A `clock` text counts as heard (PH5: any message), so the probe also keeps the Mac's idle rule satisfied.
- The browser allows a page to close with 4000 (codes 3000–4999); the phone records its own stale close itself (it
  does not wait for a close event on a socket that may be dead).

### Unit test commands
`tools/sidecar/build.sh --stub --test` · `cargo test -p psm-integrations --lib -- phone::clock:: phone::client_stats::` ·
`cargo test -p psm-testkit --test suite -- cr6_live:: cr5_live_measurements:: lv5_phone_socket:: lv2_phone_ws::
p50_camera_settings_and_support::` · `cd apps/desktop && npx vitest run src/phone` · `npm run typecheck` · `cargo clippy
-p psm-integrations -p psm-testkit --all-targets -- -D warnings`

## Guide files (flow §7A)
Each unit above names its files.
- `02_architecture.md`: the late match; the placeholder until `load`; the playout, clock and probe; the helper's stats
  function and copy line.
- `05_working.md`: log rows `ledger.late_match`, `camera.helper_copy`, `sdk.init … build=` and the extended
  `phone.client_stats`; the recipe lines "A photo in the wrong shot" and frame age; the release-build check.
- `04_change_impact.md`: two rows (late match; playout, clock and probe).
- `03_rules_and_principles.md`: one line (the paced picture's bound).
- `01_product.md`: §Phone sweep; two Book pending rows (10E late match; 10J the phone's playout ≤ 150 ms and the
  `clock` text).

## Closing gate (once, after the last unit)
`cd apps/desktop && npm run build` (first) · `cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D
warnings` · `cargo fmt --all -- --check` · `tools/sidecar/build.sh --stub --test` · `cd apps/desktop && npm run
typecheck` · `npm test`. One command at a time.

## Review mode
The reviewer reads the units in order and runs each command below once:
- `cargo test -p psm-testkit --test suite -- lv2_current_shot:: lv5_current_shot:: cr6_live::`
- `cargo test -p psm-integrations --lib -- phone::clock:: phone::client_stats::`
- `tools/sidecar/build.sh --stub --test`
- `cd apps/desktop && npx vitest run src/phone`
- `npm run typecheck`

Only B1–B4 block. Also check, by reading:
- **Ledger.**
  - `FIFO_WINDOW_MS` and its uses (`associate`, `hold_times`, CS4a, `shot_order`) are unchanged.
  - The late-match SQL has the four LR1 conditions and never writes `camera_exposures.session_id`.
  - `Store::match_late_exposure` is gone.
- **Phone.** `reconnectDelay`, `PhoneTimings::default()`, the hub and `LatestSlot` are unchanged. No frame is
  re-encoded, and no camera-side pacing changed.
- **Playout.** `Playout` never holds a frame more than `PLAYOUT_DELAY_MS` after its arrival. Its delay is a constant,
  not adapted.
- **Sweep.** `PhotoImage` shows the sweep only until `load`, and the gave-up and reduced-motion rules stay.
- **Helper.** `emit_stats` calls `stats_event_fields` with a named window, and the `final` line goes through it.
  `build.sh` passes `CRLAB_BUILD_ID`.
- **Logs.** No new line holds an address, token or path.
- **Tests.** The changed tests are exactly those listed, plus any listed by the handoff with its LR clause.

Notes go to `docs/implementation/backlog_corrections/CR6_right_shot_and_smooth_live.md`.

## Manual try-out (the narrative is built from this)
A real work session on the work Mac, wireless as before. The orchestrator builds the app from this branch **with the
camera helper built for the real camera** (`tools/sidecar/build.sh --sdk …`).
1. **The right shot.** Work a templated item as usual. Right after each shutter, before its photo appears, tap the
   next empty shot on the phone, which is what happened on 29 November. Each photo must land in the shot it was taken
   on, never in the next one. Do this at least five times, including two quick shots in a row. Once, take a photo
   with no item open (or before opening one), then open the item and shoot: that stray photo must not push your next
   photos one shot along.
2. **The loading sweep.** After each shutter, the shot's tile on the phone shows a clearly moving light sweep. It
   keeps moving until the picture is really there, also while the picture is still downloading. The same sweep shows
   in the Preview's large picture and in its photo row. A picture that could not be loaded shows plain grey, with
   nothing moving.
3. **The live picture.** Hold to see Live and watch it for a while, with and without photos uploading. It should move
   evenly, with no rushes of fast motion after a pause. During an upload it may be slower, but steady. It should not
   feel later than before (the phone adds at most 0.15 s).
4. **Coming back.** Lock the phone (or switch apps) for about 30 seconds, then come back. The live picture should be
   back within a few seconds without touching anything.
5. **Your comparison (owner 2026-11-29).** The camera now shoots **RAW S** (was M): note the time you switched. If you
   can, one stretch of about 15 minutes **with the camera on its cable**, and note when it starts and ends; the rest
   wireless as usual. The log then shows the live picture with smaller uploads, and with none over Wi-Fi.
6. Note the clock time of anything that went wrong (wrong shot, a frozen or jerky picture, a slow return), and bring
   back that day's log file: `~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log`.

## Review log

### 2026-11-29 — implement r1 (Claude Opus 5.5, `PSM_IMPLEMENTER=claude`)
**Built.** U1 (`1b57edbb`): `LATE_REPORT_MS` = 15 000 and `ExposureObserved.requested_at` (`domain/camera.rs`);
`StoreTx::match_late_exposure(exposure_id, session_id, from, to) -> Option<LateMatch {delivery_id, completed_at,
binding}>` with LR1's SQL (`d.session_id IS ?`, `completed_at BETWEEN from AND to`; the exposure's `session_id` is never
written); `Store::match_late_exposure` and its SQLite copy removed; `bind_exposure(…, requested_at)` passes
`from = max(exposed_at − 15 000, requested_at)` and logs `ledger.late_match exposure= delivery= age_ms=` after the commit;
`CaptureExposed.ms_since_capture_request` parsed; the direct adapter sets `requested_at` for an app capture. U2
(`9d1f515a`): `PhotoImage` keeps a text-less `.ph-photo-wait` over the picture until the `<img>`'s `load` (plain and
composed path), none for a later preview of a photo already shown in that instance; SW3 look (`--ph-divider`, full-white
band, 1.4 s ease-in-out). U3 (`6ffea706`): `stats_event_fields` + `emit_stats` through a named window (LM1a);
`CRLAB_BUILD_ID` → `sdk.init build=` (SDK backend), `build.sh` passes the git revision (+`-dirty`); `HelperCopy`/`CopyState`
and the `camera.helper_copy` line; `phone/clock.rs` and the `clock` answer in `ws.rs`; `client_stats` age keys (LM6a);
phone `Playout`, `ClockSync`, `PROBE_MS` probe with the `(4000, "stale")` close, frame age in `client_stats`.
**Assumptions** (handoff §Assumptions): the playout lives in `PhoneSocket`'s frame path (between the PH7 filter and
`onFrame`), not in `PhoneApp`; the C8 fixture builds the installed-support layout by hand instead of p50's archive
install; the stub helper's `sdk.init` is unchanged (only the SDK backend gains `build=`).
**Deviations:** construction-only edits in `p45_sidecar_and_protocol.rs` (the new `CaptureExposed` field) and
`components/Stage.tsx` (the `onFrameDrawn` prop type); `cr5_client_stats.test.tsx` `cr5_c7c` gains a Mac message after
the page is shown again (RV1), its assertion unchanged. No existing ledger test changed behaviour under LR.


### 2026-11-29 — review r1 (Claude Opus 5.5): APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED; checkpoints `1b57edbb`, `9d1f515a`, `6ffea706`, close `a2ec7fd4` in `git log`.
**Perimeter.** `git diff --stat 1b57edbb^ a2ec7fd4` = 56 paths, exactly the handoff's declared files (units, the
construction-only edits incl. `p45` and `Stage.tsx`, the guide, the plan line and the handoff).
**Checks (Review mode, once, tree `1e2a2f2f` clean).** Suite `lv2_current_shot:: lv5_current_shot:: cr6_live::` 52
passed; `phone::clock:: phone::client_stats::` 4 passed; `tools/sidecar/build.sh --stub --test` 2/2 (33 liveview cases
incl. `cr6_c7a`, `cr6_c7b`); phone Vitest 307 passed; typecheck clean. The implementer's full-suite stamp stands.
**Verified correct (by reading the code, then its test).**
- *Ledger (U1).* `StoreTx::match_late_exposure` SQL has LR1 (1)–(4): `exposure_id IS NULL`, `done`, not duplicate;
  `d.session_id IS ?3` (NULL-safe); `completed_at BETWEEN from AND to` with `from = max(exposed_at − 15 000,
  requested_at)` in `bind_exposure`; the exposure update writes only `status='received'`. `Store::match_late_exposure`
  is gone (port and SQLite). `FIFO_WINDOW_MS` and its uses (`associate`, `hold_times`, CS4a, `shot_order`) are
  untouched. `ledger.late_match` logs after the commit. LR2: `ms_since_capture_request` is an integer
  (`Fields::num`, `camera_connection.cpp:153`), parsed with `opt_i64`; `requested_at` only for a non-`none`
  association with a `capture_id`. C1(a)–(f), C3(a), C4(a) each fail under the old rule (any session, 300 s) and
  C1(b)/(c) pin both sides of the 15 000 ms edge; C2(a) fails without LR2 (same session, 3 s: the old path matches).
- *Sweep (U2).* `PhotoImage` renders a text-less `photo-wait` beside the `<img>` until its `onLoad` (plain and composed
  path), none for a later preview of a photo already shown in that instance; failure/gave-up unchanged. CSS: base
  `--ph-divider` #cfcfcc (luminance ≈ 0.62), white band, no opacity, one `animation` 1.4 s `infinite`; gave-up and
  reduced-motion rules kept. C5(a)–(e) observe the wait before and after `load`; C6(a) fails on the old look.
- *Live (U3).* `Playout`: `due = now` for the first sample, else `c + base + 150` with `base ≤ transit`, so release ≤
  arrival + 150 (constant, not adapted); `take` returns the newest due and drops older; reset on demand, on open, on
  close, on stale. C9(a)–(d) are the plan's tables exactly; C10(a) fails without pacing (3 at T + 250). `ClockSync` and
  the age (`now + offset − capturedAtMs`, clamped) give C11(c)'s 80. RV1: `OPEN` → probe; no message within 3 000 →
  socket detached, `close(4000,"stale")`, recorded, connect at attempt 0; any message clears the probe (C12(a)/(b)).
  Mac: reader order demand → clock → `client_stats`; `clock::parse` enumerated (C11(b)); age keys optional with R8
  (C11(d)); `mac_ms` from `SystemClock`. Helper: `emit_stats` names its window and calls `stats_event_fields`;
  `stop`'s final line uses the same function; `build.sh` passes `CRLAB_BUILD_ID` (`-dirty` per sidecar sources);
  `HelperCopy` states and `camera.helper_copy` line (C8(a)/(b)).
- *Unchanged by reading.* `reconnectDelay`, `PhoneTimings::default()`, hub and `LatestSlot`; no frame re-encoded;
  `LivePacer` untouched. New log lines hold ids, states and hex digests only (no address, token or path).
- *Changed tests.* The plan's list (`lv6_c4b`, `lv6_c4c`, `lv9_c4d`, `cr5_c7a`, `cr5_c6a`) plus `cr5_c7c`, which the
  handoff lists under RV1 (correct; note 2). No ledger test changed under LR.
- *Assumptions* 1–9: none contradicts the intention or the plan (narrative states them).
- *H1–H8:* hold (no external write, no RAW touched, no pixel work, transactional match, no UI automation, core free of
  device/Tauri concepts: `requested_at` is a plain time).
**Findings.** None blocking.
**Notes** (`docs/implementation/backlog_corrections/CR6_right_shot_and_smooth_live.md`): `emit_stats` reached by no test
(check the next log); `cr5_c7c` unlisted (planner lesson); stub helper has no `build=`; `CRLAB_BUILD_ID` cached by CMake;
`refresh_sidecar_copy` runs with no support installed; the "refreshed at every start" suspicion is for the next log.
