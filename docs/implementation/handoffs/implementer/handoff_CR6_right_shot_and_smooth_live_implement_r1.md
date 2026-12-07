---
plan: CR6_right_shot_and_smooth_live
role: implement
round: 1
state: DONE
date: 2026-11-29
actor: claude (Opus 5.5, PSM_IMPLEMENTER=claude)
---
# Handoff — CR6 implement r1

## What was built
- **The right shot (U1, LR).** A camera report that arrives after its file now takes only a file of **its own
  session**, filed **at most 15 s** before the report and, for a capture the app asked for, **not before that request**.
  It never changes the exposure's session. So a stray file (no session open, another session, or older) can no longer
  steal a shutter. The shutter's own file then finds it through the normal FIFO rule, and its photo lands in the shot
  that was current when the camera fired. Each late match writes `ledger.late_match exposure= delivery= age_ms=`. The
  helper's `ms_since_capture_request` on `capture.exposed` now reaches the ledger as the request time. The unused
  non-transaction copy of the match was removed.
- **The loading sweep (U2, SW).** Every photo container on the phone (the live screen's strip, the Preview's photo
  row, the Preview's picture) keeps the sweep over the picture until the picture's `load` event. That covers the
  download too, for plain and composed pictures alike. A new version of a picture already shown does not sweep again.
  The sweep is now clearly visible: a darker grey (`--ph-divider`) with a full-white band crossing every 1.4 s. A
  picture that gave up still stays still, and reduced motion still stops the sweep.
- **The live picture (U3).**
  - *Playout (PB).* The phone shows frames at their capture spacing, with at most 150 ms added. The first frame of a
    hold shows at once, and after a stall the newest frame wins.
  - *Clock and frame age (CK, LM6a).* The phone and the Mac exchange `clock` texts. The phone reports how old each
    drawn picture was (`age_ms_avg/max`) and the Mac logs it.
  - *Reconnect (RV).* When the screen comes back over an open socket, the phone probes it. If nothing arrives within
    3 s, it replaces the socket at once and records the close as `4000 stale`.
  - *Helper summary (LM1a).* The helper's `liveview.stats` lines now really carry the window fields, the `final` line
    included. This fixes the C++17 temporary bug.
  - *Helper copy and build (HC).* The SDK helper's `sdk.init` says `build=<git rev>[-dirty]`. The Mac logs
    `camera.helper_copy state= bundle=` at each helper start.

## Tests → criterion rows
| Row | Test |
|---|---|
| CR6·C1(a) | `lv2_current_shot::cr6_c1a_a_stray_filed_with_no_session_never_takes_a_shutter` |
| CR6·C1(b) | `lv2_current_shot::cr6_c1b_a_file_filed_15_s_before_the_report_is_its_file` |
| CR6·C1(c) | `lv2_current_shot::cr6_c1c_a_file_filed_more_than_15_s_before_the_report_is_not_matched` |
| CR6·C1(d) | `lv2_current_shot::cr6_c1d_a_file_filed_before_the_shutters_request_is_not_its_file` |
| CR6·C1(e) | `lv2_current_shot::cr6_c1e_a_file_filed_after_the_shutters_request_is_its_file` |
| CR6·C1(f) | `lv2_current_shot::cr6_c1f_a_report_12_s_after_its_file_matches_and_logs_the_late_match` |
| CR6·C2(a) | `lv5_current_shot::cr6_c2a_a_file_filed_before_an_app_captures_request_is_not_its_file` |
| CR6·C3(a) | `lv2_current_shot::cr6_c3a_strays_before_the_session_never_push_the_shots_along` |
| CR6·C4(a) | `lv2_current_shot::cr6_c4a_a_lost_file_is_not_hidden_by_a_stray` |
| CR6·C5(a) | `cr6_loading_sweep.test.tsx` `cr6_c5a_the_dock_tile_sweeps_over_its_picture_until_it_loads` |
| CR6·C5(b) | `cr6_c5b_the_preview_and_its_photo_row_sweep_until_their_own_pictures_load` |
| CR6·C5(c) | `cr6_c5c_a_composed_picture_sweeps_until_it_loads` |
| CR6·C5(d) | `cr6_c5d_a_new_version_of_a_picture_already_shown_is_not_a_wait` |
| CR6·C5(e) | `cr6_c5e_the_sweep_runs_from_the_shutter_until_the_picture_is_drawn` |
| CR6·C6(a) | `cr6_c6a_the_placeholder_is_a_dark_enough_grey_with_a_white_band_crossing_it_every_1_2_to_1_6_s` |
| CR6·C7(a) | `native/camera-sidecar/tests/test_liveview.cpp` `cr6_c7a_the_stats_event_carries_the_cumulative_counts_and_every_window_field` |
| CR6·C7(b) | `cr6_c7b_the_final_line_goes_through_the_same_function` |
| CR6·C8(a) | `cr6_live::cr6_c8a_a_changed_bundle_is_copied_over_the_installed_helper` |
| CR6·C8(b) | `cr6_live::cr6_c8b_the_same_bundle_again_is_current_and_nothing_changes` |
| CR6·C9(a)–(d) | `cr6_core.test.ts` `cr6_c9a_…`, `cr6_c9b_…`, `cr6_c9c_…`, `cr6_c9d_…` (core mechanism `Playout`) |
| CR6·C10(a) | `cr6_live.test.tsx` `cr6_c10a_a_burst_of_frames_is_drawn_at_its_capture_spacing` |
| CR6·C11(a) | `cr6_live::cr6_c11a_a_clock_request_is_answered_with_the_macs_time_and_invalid_ones_are_not` |
| CR6·C11(b) | `phone::clock::tests::cr6_c11b_parse_accepts_only_a_valid_clock_request` (core mechanism) |
| CR6·C11(c) | `cr6_live.test.tsx` `cr6_c11c_the_report_carries_the_age_of_the_drawn_frames_when_the_clock_is_known` |
| CR6·C11(d) | `phone::client_stats::tests::cr6_c11d_the_age_keys_are_optional_and_ranged` (core mechanism) |
| CR6·C12(a) | `cr6_live.test.tsx` `cr6_c12a_a_socket_that_stays_silent_after_the_probe_is_replaced_at_once` |
| CR6·C12(b) | `cr6_live.test.tsx` `cr6_c12b_a_socket_that_answers_the_probe_is_kept` |

**Earlier tests changed, as the plan listed them:**
- `lv6_images.test.tsx`: `lv6_c4b` and `lv6_c4c` (one wait until `load`).
- `lv9_incoming.test.tsx`: `lv9_c4d` (`fireEvent.load` before its last assertion).
- `cr5_client_stats.test.tsx`: `cr5_c7a` (distinct stamps 50 ms apart, then 150 ms of playout; assertions unchanged).
- `cr5_live_measurements.rs`: `cr5_c6a` (the expected line ends `age_ms_avg=- age_ms_max=-`).
- `lv7_loading_cue.test.tsx` did not change (the CSS keeps its structure).

**Changed by an LR clause:** none. No existing ledger test relied on a late match older than 15 s, across sessions, or
before a request; `lv2_c3b`, `lv2_c7b`, `lv5_c3a`, `lv5_c3b` and `p57::c3a` passed unchanged.

## Assumptions
1. **Where the playout lives.** It is in `PhoneSocket`'s frame path, between the PH7 gen/seq filter and `onFrame`.
   Task 5 allows "PhoneApp (or the socket's frame handler)".
   - The socket already sees every demand generation and every open, so `reset()` sits beside them.
   - One `Playout` serves the visible canvas.
   - `Playout.push` also starts over by itself when a frame of another generation arrives (PB4, belt and braces).
2. **The playout's details.** `nextDue()` is the earliest due time among the buffered frames, and one timer is armed
   for it. Buffered frames are not capped in number (PB2: at most ~150 ms of frames wait).
3. **`ClockSync`.**
   - It remembers up to 16 unanswered requests. A reply counts only for a requested `t`, with a round trip of 0–5 000 ms.
   - It keeps the last 4 samples and uses the offset of the one with the smallest round trip.
   - The phone sends a `clock` request on open (after the demand), at each report tick and as the RV1 probe.
4. **The probe's give-up.** An abandoned socket also stops its report timer and empties the playout before the new
   socket connects (attempt 0).
5. **The C8 test fixture.** It builds the installed-support layout by hand: the version folder named by a test
   manifest (as p50 sets one), holding an executable `camera-sidecar` with the bytes `old helper`. Reason: p50's full
   archive install leaves a running app whose runtime refreshes the installed copy on its own, which would race with
   the test. `support::installed` recognises the hand-made layout exactly as it does a real install.
6. **`HelperCopy` details.**
   - `NotInstalled` still reports the bundle's 12 hex digits when the bundle is readable, else `-`.
   - In `runtime.rs`, `test` (installed version "test") is checked before `no_bundle`.
7. **Only the SDK helper reports its build.** `build=` is added to `camera_discovery.cpp`, the file the plan names.
   The stub helper's `sdk.init` (`sdk_stub.cpp`) is unchanged; the stub never runs live view. The SDK build was
   compiled once in a scratch folder (`/tmp/psm-cr6-sdk-check`, with the SDK on this Mac) to confirm that it builds
   and receives the definition.
8. **Sweep placement.** The download placeholder is a sibling right after the picture, inside the picture's
   positioned parent (the dock tile is `position: relative`; the Preview's `.ph-zoom` is absolute, inset 0).
   `Dock.tsx` and `Preview.tsx` needed no change.
9. **The `clock` answer's time.** `mac_ms` comes from `SystemClock.now_ms()` (`chrono::Utc`), the same clock as
   `SystemClock`.

## Deviations
- These files changed under the §3 Perimeter rule (a), as construction-only edits:
  - `crates/testkit/tests/suite/p45_sidecar_and_protocol.rs`: its `SidecarEvent::CaptureExposed` literal gains
    `ms_since_capture_request: None`. This is the new field's other initialiser; the assertion is unchanged.
  - `apps/desktop/src/phone/components/Stage.tsx`: the `onFrameDrawn` prop type gains `capturedAtMs`. Stage passes
    the prop from `PhoneApp` to `LiveCanvas`.
  - The 11 test files the plan named gained `requested_at: None` (`p48`, `lv2_phone_ops`, `p44`, `p57`,
    `lv2_phone_http`, `t2`, `t4`, `p61`, `lv9_phone_incoming`, `lv2_current_shot`, `lv5_current_shot`).
  - `client_stats.rs`: its existing inline literal in `cr5_c6c` gains the two age fields.
- `cr5_client_stats.test.tsx` `cr5_c7c_time_hidden_is_reported` changed under **RV1**. The plan listed this kind of
  change for `lv3_socket.test.ts`; this test is the same kind: the page is shown again over an open socket and the Mac
  stays silent for 4 s. The Mac now answers with a `demand_ack` right after the page is shown. The assertion
  (`hidden_ms` [4 000]) is unchanged.
- No `lv3_socket.test.ts` row needed a change.
- **Refused command (not needed for the task):** `rm -rf /tmp/psm-cr6-sdk-check /tmp/psm-cr6-cmake.log` was denied by
  a permission rule. Those scratch files from the SDK compile check are still in `/tmp`; nothing in the repository
  depends on them.

## Files changed
U1 (`1b57edbb`):
- Core: `crates/core/src/{domain/camera.rs, ports/store.rs, services/current_shot.rs, services/camera_ledger.rs}`.
- Infra and integrations: `crates/infra/src/sqlite/store.rs`,
  `crates/integrations/src/camera/{sidecar/protocol.rs, direct/adapter.rs}`.
- Suite: `crates/testkit/tests/suite/{lv2_current_shot.rs, lv5_current_shot.rs}` plus the construction-only files above.
- Guide: `docs/guide/{01_product.md, 02_architecture.md, 04_change_impact.md, 05_working.md}`.

U2 (`9d1f515a`):
- Phone: `apps/desktop/src/phone/{components/PhotoImage.tsx, phone.css}`.
- Tests: `__tests__/{cr6_loading_sweep.test.tsx (new), lv6_images.test.tsx, lv9_incoming.test.tsx}`.
- Guide: `docs/guide/{01_product.md, 02_architecture.md}`.

U3 (`6ffea706`):
- Phone:
  - `apps/desktop/src/phone/{playout.ts (new), clock.ts (new), socket.ts, stats.ts, PhoneApp.tsx, components/LiveCanvas.tsx, components/Stage.tsx}`.
  - Tests: `__tests__/{cr6_core.test.ts (new), cr6_live.test.tsx (new), cr5_client_stats.test.tsx}`.
- Mac:
  - `crates/integrations/src/phone/{clock.rs (new), ws.rs, client_stats.rs, mod.rs}`.
  - `crates/integrations/src/camera/{runtime.rs, support/sony.rs}`.
- Suite: `crates/testkit/tests/suite/{cr6_live.rs (new), main.rs, cr5_live_measurements.rs}`.
- Helper and build: `native/camera-sidecar/{CMakeLists.txt, include/crlab/liveview.hpp, src/live_runner.cpp, src/camera_discovery.cpp, tests/test_liveview.cpp}`, `tools/sidecar/build.sh`.
- Guide: `docs/guide/{01_product.md, 02_architecture.md, 03_rules_and_principles.md, 04_change_impact.md, 05_working.md}`.

Closing commit: `docs/implementation/plans/CR6_right_shot_and_smooth_live.md` (Tracker line, Review log) and this handoff.

No archgraph or other tool-recorded state. No mutation-probe files (flow §4: no mutation regime).

## Checkpoint SHA
1. U1: `1b57edbb`
2. U2: `9d1f515a`
3. U3: `6ffea706`
4. Close (tracker, review log, handoff): the `CHECKPOINT (not approved): CR6 close` commit that follows these.

## Stamp
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | built |
| `cargo test --workspace` | green: suite 1 715 passed; integrations 159, core 192, others green; 0 failed |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | clean |
| `tools/sidecar/build.sh --stub --test` | 2/2 ctest passed (`transport_manager`, `liveview` incl. `cr6_c7a`, `cr6_c7b`) |
| `cd apps/desktop && npm run typecheck` | clean |
| `npm test` | 182 files, 1 344 tests passed |

There were no pre-existing failures. The unit commands passed after each unit:
- U1: the seven suite stems (126), protocol, core lib, clippy.
- U2: phone Vitest 299, typecheck.
- U3: sidecar ctest, `phone::clock::`/`phone::client_stats::`, five suite stems (53), phone Vitest 307, typecheck,
  clippy.

## Manual try-out
Build the app from this branch with the camera helper built for the real camera (`tools/sidecar/build.sh --sdk
<Sony SDK>`), then work a real session on the work Mac, wireless:
1. **The right shot.** Work a templated item. Right after each shutter, before its photo appears, tap the next empty
   shot on the phone; each photo must land in the shot it was taken on. Do this five or more times, including two quick
   shots in a row. Once, take a photo with no item open, then open the item and shoot: the stray must not push later
   photos one shot along. In the log, a `ledger.late_match … age_ms=` line shows each time a report came after its file
   (always ≤ 15 000).
2. **The loading sweep.** After each shutter the tile shows a clearly moving white band on grey until the picture is
   really there, including while it downloads. The same in the Preview's picture and its photo row. A picture that
   could not load is plain grey and still.
3. **The live picture.** Hold to see Live. It should move evenly, with no rush of fast motion after a pause, and feel no
   later than before (at most 0.15 s added). The log's `phone.client_stats … age_ms_avg= age_ms_max=` says how old the
   pictures were.
4. **Coming back.** Lock the phone or switch apps for about 30 s, then come back: Live returns within a few seconds. If
   the old connection had died, the next `phone.client_stats` shows `closes=4000:…:stale`.
5. **Which helper ran.** After the camera connects, the log's `camera.event sdk.init … build=` must be this branch's
   commit (no `-dirty`). `camera.helper_copy state=` says whether the installed copy was refreshed or current.
6. Note the clock time of anything wrong and bring back `~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log`.

No live capture was triggered in this session (flow §6A allows it; every row is proved at its boundary without hardware).

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
