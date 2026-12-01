---
plan: CR5_live_measurements
role: implement
round: 1
state: DONE
date: 2026-11-29
actor: claude (Opus 5.5, PSM_IMPLEMENTER=claude)
---
# Handoff — CR5 live measurements and no help texts, implement r1

## What was built
**The live picture is measured end to end (U1, changelog D22 (1)).** Every 10 seconds the Mac's log now says, for
each hop, what moved and how long it took. Nothing in the live picture itself changed: pacing, the hub, the phone
timings and the reconnect rules are untouched.
- **Camera → Mac (the camera helper).** `camera.event liveview.stats` keeps its old fields and adds the window since
  the last line. It counts every pull by result: a new frame, the same frame again, "not updated", empty, or an SDK
  error. It also gives the SDK error codes with counts (`0x00008207:2`), how long a pull took (avg/max, one decimal),
  the JPEG sizes, and how many frame numbers the camera skipped (`frame_gaps`).
  - When live view stops, one more line with `final=true` keeps the last partial window. It comes just before
    `liveview.stopped`.
  - `liveview.frame_size` is written when the frame size changes.
  - No camera call was added: the existing pulls are timed with a steady clock.
- **The camera's route.** `live.source … via=` names how the camera is reached: `usb`, or the Mac interface its
  Wi-Fi address belongs to (`en0`), or `unknown`.
- **The Mac's own Wi-Fi.** `live.link wifi=en0 rssi=-61 noise=-92 tx_mbps=866 channel=149 band=5 width_mhz=80
  wired=… camera=wifi` is written every 10 s, but only while live view runs or a phone is open.
  - The values come from CoreWLAN: no admin rights, no Location prompt. SSID, BSSID and hardware address are never
    read.
  - A value macOS does not give is `-`.
- **Mac → each phone.** `live.viewer` adds, per phone, the bytes sent, how long each frame took to hand over, the
  keep-alive pings with their round-trip time, and phone texts that were not understood.
  - Pings now carry a number, so the Mac can match each pong to its ping.
  - `phone.viewer opened … via=` says which Mac interface the phone came through.
  - `phone.viewer closed … reason= heard_ms_ago= life_ms= frames= bytes=` says how long the Mac had heard nothing
    before the close. So "idle" now tells a locked phone apart from a lost link.
- **The phone's own view.** Every 10 s the phone sends a small `client_stats` text over its existing connection. It
  gives frames received and drawn, the time between drawn frames, decode+draw time, time hidden, its reconnects (close
  code, reason, ms disconnected) and its connection type where the browser tells (Android Chrome).
  - The Mac checks it strictly (rules R1–R11) and logs `phone.client_stats …`.
  - Anything malformed is counted (`client_rejected_10s`) and dropped. It is never logged and never closes the socket.
- **Guide.** The guide's log table has a row for every new or changed line. It also has a step-by-step recipe, "How
  to read a drop", in `05_working.md`.

**No help texts over the live preview (U2, changelog D22 (2)).** The phone's live screen has no hint line in any
state: template, holding, locked, Free shot, untemplated. A camera problem ("Camera busy", "Camera not connected",
"Live unavailable on this camera") still shows over the picture, only while live is wanted and the problem lasts. It
takes none of the picture's space. The photo drawer no longer has "Hold to view template · slide sideways for overlay".
Gesture feedback stays as it was (swipe feedback, TEMPLATE pill, mode pill, AF chip, exposure, split labels).

**Task 0 — CoreWLAN on this Mac.** I ran a throwaway example of `psm_infra::wifi::wifi_reading()` (not committed,
deleted). It returned every LM3 value: interface `en0`, RSSI −53, noise −93, transmit rate 1361, channel 44, band code
2 (5 GHz), width code 4 (160 MHz). The call returned at once without blocking, and nothing asked for permission (the
session is non-interactive; Location is never needed because SSID and BSSID are not read). `interfaces()` on this Mac:
`lo0` (loopback), `en0` (Ethernet-typed, the Wi-Fi). So on this Mac nothing turns into `-`.

## Tests → criterion rows
| Row | Test |
|---|---|
| CR5·C1(a) | `native/camera-sidecar/tests/test_liveview.cpp` `cr5_c1a_window_counts_codes_times_and_bytes` (exact `encode_object()`) |
| CR5·C1(b) | `cr5_c1b_frame_gaps_and_epoch_reset` |
| CR5·C1(c) | `cr5_c1c_window_restarts_and_final_keeps_the_partial_window` |
| CR5·C1(d) | `cr5_c1d_frame_size_only_on_change` |
| CR5·C2(a) | `crates/testkit/tests/suite/cr5_live_measurements.rs` `cr5_c2a_window_fields_reach_the_log_and_a_wifi_camera_is_reached_via_its_interface` |
| CR5·C2(b) | `cr5_c2b_a_usb_camera_is_via_usb` |
| CR5·C2(c) | `cr5_c2c_an_older_helpers_stats_line_still_parses` |
| CR5·C3(a) | `cr5_c3a_the_macs_wifi_link_is_logged_while_live` |
| CR5·C3(b) | `cr5_c3b_values_macos_does_not_give_are_dashes` |
| CR5·C3(c) | `cr5_c3c_no_wifi_and_two_wired_links` |
| CR5·C3(d) | `cr5_c3d_no_link_line_without_live_view_or_a_phone` |
| CR5·C3(e) | `crates/integrations/src/phone/link.rs` `tests::cr5_c3e_via_names_the_interface_holding_the_peer` |
| CR5·C4(a) | `cr5_c4a_the_open_line_names_the_interface_the_phone_is_reached_through` |
| CR5·C4(b) | `cr5_c4b_the_viewer_window_counts_frames_bytes_and_send_times` |
| CR5·C4(c) | `cr5_c4c_numbered_pings_measure_the_round_trip` |
| CR5·C5(a) | `cr5_c5a_an_idle_close_says_how_long_the_phone_was_silent` |
| CR5·C5(b) | `cr5_c5b_a_close_by_the_phone_carries_its_totals` |
| CR5·C6(a) | `cr5_c6a_the_phones_report_is_logged_once` |
| CR5·C6(b) | `cr5_c6b_a_bad_report_is_counted_never_logged_and_keeps_the_socket` |
| CR5·C6(c) | `crates/integrations/src/phone/client_stats.rs` `tests::cr5_c6c_parse_accepts_the_shape_with_its_values`, `tests::cr5_c6c_parse_rejects_each_rule` (R1–R11, some rules with a second input) |
| CR5·C7(a) | `apps/desktop/src/phone/__tests__/cr5_client_stats.test.tsx` `cr5_c7a_one_report_per_10_s_while_open_with_counts_that_restart` |
| CR5·C7(b) | `cr5_c7b_a_close_is_reported_on_the_next_open_socket_with_its_code_and_time_down` |
| CR5·C7(c) | `cr5_c7c_time_hidden_is_reported` |
| CR5·C7(d) | `cr5_c7d_the_connection_type_and_downlink_when_offered` |
| CR5·C7(e) | `cr5_c7e_collector_gap_and_draw_arithmetic_reasons_and_the_last_8_reconnects` |
| CR5·C8(a) | `apps/desktop/src/phone/__tests__/cr5_no_help_texts.test.tsx` `cr5_c8a_the_live_screen_shows_no_hint_line_in_any_state` |
| CR5·C8(b) | `cr5_c8b_the_camera_notice_shows_only_while_it_lasts` |
| CR5·C8(c) | `cr5_c8c_the_notice_takes_none_of_the_pictures_space` |
| CR5·C9(a) | `cr5_c9a_the_photo_drawer_has_no_hold_hint` |

The rows that read the Mac's log (C2–C6) run in their own process with a process-wide subscriber, as in the p53
precedent. Unit tests exist only for the four core mechanisms: `LiveStats`, `client_stats::parse`, `link::via` and
`ClientStatsCollector`.

## Assumptions
1. **Tracker actor.** The prompt template says actor `codex`, but this phase ran on Claude (`PSM_IMPLEMENTER=claude`,
   plan "Implementer: Claude"). The tracker line says `opus`, as CR4's does.
2. **"Within 3 report periods" in C3(a)–(d).** The tests wait 3 periods plus one period of scheduling slack (800 ms
   at a 200 ms report), because the suite runs many tests in parallel. The server's first tick is at most one period
   after start.
3. **The `final` line follows `liveview.stopped`'s condition.** It is written under `LiveRunner::stop`'s existing
   `if (streaming)`, so it is always paired with `liveview.stopped`. The pre-existing `streaming` flag is not reset by
   `stop`. That was not changed: it would change when `liveview.stopped` is written.
4. **Camera address.** The adapter keeps the address from its own `camera.discovered` events, not from the runtime's
   `--ip` argument (one place). An address that does not parse counts as no address, so `via=unknown`.
5. **Ping counting.** A ping is counted when it is handed to the socket, not after its write completes. The number is
   taken at the same moment, so a pong can never be counted before its ping.
6. **Per-viewer window.** One small mutex in `PhoneOutlet`. At most 8 pings wait for a pong; older ones are dropped.
   The window's outstanding pings and ping numbering carry across report lines.
7. **`live.link` tick.** Its own task on the server's runtime, one per server. It reads the probe with
   `spawn_blocking` so CoreWLAN never runs on the runtime's worker threads, and uses `MissedTickBehavior::Delay`.
8. **Phone values beyond the Mac's LM6 limits are sent at the limit**, never left to be rejected. Examples: a window
   longer than 600 s after a long time off screen, or a gap or down time over the cap. Otherwise the report that holds
   the long outage would be the one the Mac throws away. An unlisted `navigator.connection.type` is sent as `null`.
9. **Draw time** uses `performance.now()` (sub-millisecond). The gaps between draws and every other stats time use
   `Date.now()`, as the plan says.
10. **The collector lives in `PhoneSocket`**, because the socket sends. `LiveCanvas` gets `onFrameDrawn(drawMs)`,
    passed through `Stage` to `PhoneApp`, which calls `socket.frameDrawn`.
11. **Tests' default link.** `TestPhone::start`/`start_with`/`start_following` use `FakeLink::default()`: one
    interface, `lo0` 127.0.0.1/8, and an empty sample. No test touches CoreWLAN or the real interfaces, except C2(a),
    which LM2 defines over `psm_infra::net::interfaces()` (127.0.0.1 is always on `lo0`).
12. **`interfaces()`** lists an interface once per IPv4 address. A missing netmask counts as 0.0.0.0.
13. **C7(d)** is one test. The "fresh phone" is a `cleanup()` and a new `phoneEnv()` between the two connections.
14. **The camera notice** is placed at the bottom of the viewport, where the old hint was, with the old pill look
    (`.ph-camera-notice`). `TEXT` had no constant that only the removed hints used.

## Deviations
- **`apps/desktop/src/phone/components/Stage.tsx` edited in U1** (one optional prop, `onFrameDrawn`, passed to
  `LiveCanvas`). `Stage` renders `LiveCanvas`, so the draw callback has to pass through it (perimeter rule (a)). U2
  edits the same file as declared.
- **Earlier tests outside the declared list, assertions unchanged:** `lv3_preview.test.tsx` `lv3_c21c`,
  `lv9_preview.test.tsx` `lv9_c11a` and the second `lv9_c12a` (extra). The plan removes both files' `HOLD_HINT`
  constants. These tests assert that text is **absent**, so they now name it as a literal string (perimeter rule
  (b)). The declared changes, the `lv3_c21a` drawer assertion and the drawer text list of the first `lv9_c12a`, were
  made as listed.
- **`Cargo.lock`:** one line, `objc2` added to `psm-infra`'s dependencies. It was already in the lock at 0.6.5; no new
  crate.
- `FakeSocket.drop` in `helpers.ts` was **not** changed. No row needs a close reason, so the optional `reason` was not
  added.

## Files changed
**U1 (`933c3d64`).**
- Sidecar: `native/camera-sidecar/include/crlab/{camera.hpp, json_log.hpp, liveview.hpp}`,
  `native/camera-sidecar/src/{json_log.cpp, live_runner.cpp, live_view.cpp}`,
  `native/camera-sidecar/tests/test_liveview.cpp`.
- Infra: `crates/infra/{Cargo.toml, src/lib.rs, src/net.rs, src/wifi.rs (new)}`.
- Integrations: `crates/integrations/src/camera/direct/adapter.rs`,
  `crates/integrations/src/phone/{mod.rs, server.rs, ws.rs, client_stats.rs (new), link.rs (new)}`.
- Testkit: `crates/testkit/src/phone.rs`,
  `crates/testkit/tests/suite/{main.rs, cr5_live_measurements.rs (new), lv2_phone_ws.rs, lv5_phone_socket.rs}`.
- Desktop: `apps/desktop/src-tauri/src/lib.rs`.
- Phone: `apps/desktop/src/phone/{socket.ts, stats.ts (new), PhoneApp.tsx, components/LiveCanvas.tsx,
  components/Stage.tsx, __tests__/cr5_client_stats.test.tsx (new)}`.
- `Cargo.lock`.
- Guide: `docs/guide/{02_architecture.md, 03_rules_and_principles.md, 04_change_impact.md, 05_working.md}`.

**U2 (`b66b25ef`).**
- Phone: `apps/desktop/src/phone/{components/Stage.tsx, state.ts, components/PhotoDrawer.tsx, phone.css}`.
- Tests: `apps/desktop/src/phone/__tests__/{cr5_no_help_texts.test.tsx (new), lv3_preview.test.tsx,
  lv9_preview.test.tsx}`.
- Guide: `docs/guide/{01_product.md, 02_architecture.md}`.

**Closing commit.** `docs/implementation/plans/CR5_live_measurements.md` (Tracker line and Review log only) and this
handoff.

**Earlier tests changed (construction only):** `lv5_phone_socket.rs::timings` and the two `PhoneTimings` literals in
`lv2_phone_ws.rs` (each gains `report`). Earlier tests changed by U2: see Deviations.

**Not changed (Invariant LM, by reading):** `LivePacer::on_pull`, `FrameRecord`, the hub
(`core/services/live_view.rs`), `PhoneTimings::default()` (ping 5 s, idle 15 s, stall 15 s, plus `report` 10 s) and
`reconnectDelay`.

**Write perimeter outside the repo files:** scratch build directories `target/camera-sidecar/stub` and
`target/camera-sidecar/sdk-check`. The latter was an SDK compile check of `live_view.cpp`; nothing was installed from
it. `tools/sidecar/build.sh --stub` re-copied the stub helper to the gitignored
`apps/desktop/src-tauri/binaries/`. No archgraph or other tool state.

## Checkpoint SHA
1. U1 — `933c3d64` CHECKPOINT (not approved): CR5 U1 live measurements (LM1-LM8)
2. U2 — `b66b25ef` CHECKPOINT (not approved): CR5 U2 no help texts over the live preview (NH1)
3. Closing — see the final commit (tracker, review log, handoff).

## Stamp
Closing gate, once, one command after the other (2026-11-29):
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | built (the usual chunk-size warning only) |
| `cargo test --workspace` | exit 0: 2 905 passed, 0 failed (suite 1 703 passed) |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | clean |
| `tools/sidecar/build.sh --stub --test` | 100 % of 2 ctest programs (incl. `cr5_c1a`–`cr5_c1d`) |
| `cd apps/desktop && npm run typecheck` | clean |
| `npm test` | 179 files, 1 329 tests passed |
No pre-existing failures. During the work: `cr5_live_measurements::` ran 4 times in a row green (no flakes seen). The
SDK path of `live_view.cpp` compiles against `CrSDK_v2.02.00_Mac` (scratch build, nothing installed).

## Manual try-out
This needs the real work session on the work Mac. The app must be built from this branch **with the camera helper
built for the real camera** (`tools/sidecar/build.sh --sdk …/CrSDK_v2.02.00_Mac`, then `npm run tauri -- build
--bundles app`; the orchestrator makes this build, because the test build's helper has no live view).
1. Before starting, open the phone app.
   - The live screen shows no text line over the picture: on the template, while holding, and when locked.
   - The photo drawer (⋯ in a photo's preview) has no "Hold to view template" line.
   - With the camera off, hold the picture: "Camera not connected" shows while you hold and goes when you let go.
2. Work normally with the phone(s) for at least half an hour, as on 29 November. Each time the picture lags, freezes
   or goes missing, note the clock time and what you saw (e.g. "10:42 frozen ~20 s, iPhone").
3. If you can, work about 15 minutes with **one phone only** (close the app on the other). Everything stays on Wi-Fi.
4. Bring back the day's log file, `~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log`,
   and your notes with the times of each stretch and each problem. The recipe "How to read a drop"
   (`docs/guide/05_working.md`) says what to read at each noted time.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
