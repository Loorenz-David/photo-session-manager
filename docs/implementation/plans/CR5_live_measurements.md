---
phase: CR5_live_measurements
title: Measure the live picture end to end — every 10 seconds the Mac's log says, for each hop, what moved and how long it took (the camera's pulls and frames and every error code, the Mac's own Wi-Fi link, each phone's frames, bytes, send times and ping, the phone's own view of what it received and drew and why it reconnected), with the reason and the silence before every close; nothing else in the live picture changes; and no standing help texts over the phone's live preview or in its photo drawer
difficulty: medium
projection: no
depends_on: [CR4_photo_numbers_and_paid_cost]
blocked_on: none
---
# CR5 — Live measurements and no help texts (changelog D22)

**Tracker:** APPROVED (2026-11-29, opus) — re-review r2: APPROVED_WITH_NOTES. CR5-R1-F1 resolved as corrected (a close is recorded only for a socket that opened; failure-path test exact). Perimeter clean; phone Vitest 293/293, typecheck, clippy, fmt green. No blocking item left; the two r1 notes stay in `backlog_corrections/CR5_live_measurements.md`.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
Changelog **D22** (owner 2026-11-29, after the first real work session with the phone):
(U1) **measure before changing** (D22 (1)): each hop of the live picture reports a short summary every 10 seconds in
the Mac's log, and every close carries its reason and how long the Mac had heard nothing: the camera → Mac pulls
(sidecar), the Mac's own network link, Mac → each phone (the phone server), and the phone's own view (a small
`client_stats` message over its existing WebSocket, validated by the Mac). The guide's log table gets a row per new line
and a "how to read a drop" recipe (§5 LM).
(U2) **no help texts over the live preview** (D22 (2)): the standing hint line on the phone's live screen and the hold
hint in its photo drawer go; a camera notice still shows, only while it lasts (§5 NH).
**Not here:** any change to the live picture itself: pacing (`LivePacer`, FC2), frame size or quality, the hub (HB1–HB5),
the phone timings (PH5/PH5a: ping 5 s, idle close 15 s, stall close 15 s) or the reconnect rules (PH7) — the cure waits
for the measured session (D22: "the cure follows from the measured session"); the owner's alternative (keep the phone's
picture off the shared Wi-Fi) is weighed then; the Mac's live view (card LV10); the noisy existing `props.read` line.

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 2 units, in order; after each, its **Unit test commands**, then a `CHECKPOINT (not approved):`
commit of that unit's paths. Row ids `CR5·C<n>(<row>)`; tests named after their row (`cr5_c4b_<slug>`, Rust, C++ and
TypeScript alike). Open details: D22 first, then `master_plan_corrections.md` §5 LM and NH, §6, then the smallest
option; recorded under **Assumptions**. §3's Perimeter rule applies. Reviewer notes:
`docs/implementation/backlog_corrections/CR5_live_measurements.md`. **Implementer: Claude** (the orchestrator launches
with `PSM_IMPLEMENTER=claude`); no `implementer:` key.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The measurements: sidecar window, `live.source via=`, `live.link`, per-viewer window and close lines, `client_stats` (phone and Mac), guide log rows and recipe (LM1–LM7; D22 (1)) | 7 | 25 | yes (C++ sidecar, Rust integrations + infra + desktop setup, TypeScript phone, guide) |
| U2 | No standing help texts on the live screen and in the photo drawer; the camera notice only while it lasts (NH1; D22 (2)) | 2 | 4 | yes (TypeScript phone, CSS, guide) |
| **Total** | | **9** | **29** | |

## Read first (whole milestone)
`docs/process/flow.md` (§4, §4A, §6, §7A, §10) · `master_plan_corrections.md` §3, **§4.6, §5 LM, NH**, §6, §8, §9 ·
changelog **D22** whole · book `10J` §Architecture (Sidecar, Shared Wi-Fi, Hub, Delivery), MC-LV1, MC-LV2 ·
`master_plan_live.md` §4.6 (log lines), §5 **FC2, FC3, HB2–HB4, PH5, PH5a, PH7** (unchanged here; read so nothing in
them moves) · evidence `sony_camera_lab.md` §Live view — Experiment 07, `live_preview_lab.md` §Answers and §Hardware
check · guide `02_architecture.md` (the sidecar's live view, §WebSocket, §Phone app), `05_working.md` (§Where the logs
are, the phone paragraph, §LV1 live-view checks), `04_change_impact.md`.

## What planning found (verified in code and evidence)
- **What a "repeat" costs (the question D22 asks; no pacing change follows from it here).** The camera never answers
  "not updated"; a pull faster than its frame interval returns the last frame again with the same `GetFrameNo` (10J
  §Architecture; lab Exp. 07). The lab's unpaced Wi-Fi run (`results/20261125T095612Z_07-A-wifi`, `liveview.summary`:
  23 894 repeat pulls and 1 235 frames in 60 s, avg 40 KB) shows every pull, **new or repeated, returning in ≤ 1 ms**
  (`liveview.second` `pull_ms_avg=0 pull_ms_max=1` each second) while all camera frames still arrived (20.6 fps, 0
  skipped numbers). Around 400 repeats a second at 40 KB would be ~16 MB/s, more than the camera's Wi-Fi carries
  (Auto FTP ~12–13 MB/s, Exp. 07). So the SDK receives the camera's stream on its own and a pull copies its newest
  buffer on the Mac: **a repeat moves no image bytes over the air; it costs one local copy of the last JPEG** (≈ 0.1 ms
  CPU, 40–170 KB). The app's ≈ 2.5 repeats per frame (owner's log: `repeats_10s` 460–605 vs `frames_10s` 184–243) are
  ~50 local copies a second, inside the lab's 5–6.5 % of one core for pulling (`live_preview_lab.md` §Answers, "including
  wasted repeat pulls"). Repeats are not what slows the camera; CR5's `pull_ms_*` over Wi-Fi confirms it in the real
  session (a `pull_ms_max` that stays ≤ 1–2 ms = the SDK buffers; a large one = the Mac or the SDK waits).
- **The sidecar already times each pull and throws it away.** `pull_live_view_frame` sets `LiveViewFrame.pull_ms`
  (`live_view.cpp:55–74`, whole ms: the lab's values are all 0–1) and nothing reads it; `liveview.stats`
  (`live_runner.cpp:54–60`) logs cumulative `frames`, `repeats`, `errors` and `fps` only: no error codes (FC2's
  "`liveview.pull_error`-style log on the 1st and every 50th" was never written; the owner's log shows `errors=2/3`
  and nothing else), no byte sizes, no frame-number gaps (would tell "the camera sent fewer frames" from "we pulled
  too slowly"), no size. The window since the last line is **lost on a stop**: `liveview.stopped` carries totals only
  (`live_runner.cpp:156–158`), so the 0–10 s before a drop is never logged.
- **Other camera calls exist and stay** (FC4): the focus worker reads focus frames every 250 ms and the exposure every
  1 s (`live_runner.cpp:102–128`; the latter already logs `camera.event props.read … duration_ms=0` every second).
  CR5 adds no camera call.
- **Sidecar events reach the Mac's log generically.** Every parsed sidecar line is logged as `camera.event <name>
  k=v …` in key order (`sidecar/client.rs:94–111`); `parse_line` ignores fields it does not read (`protocol.rs:375–381`)
  and turns an unknown event into `Unknown` (`:401`), which is still logged. So new `liveview.stats` fields and a new
  `liveview.frame_size` event appear in the log with no adapter change, and an **older sidecar binary** (no new
  fields) still parses (row CR5·C2(c)).
- **Mac → phone: the counters exist, the ping is blind.** `PhoneOutlet` counts `offered`/`sent` (`ws.rs:175–183`,
  `:535–549`); the 10 s report period is hard-coded (`ws.rs:424`); a ping is sent with an empty payload (`:434`) and
  the reader ignores pongs (`:394–407`, `_ => {}`), though the installed axum 0.8.9 hands them to the stream
  (`axum/src/extract/ws.rs:829–834`, `ts::Message::Pong(pong) => Some(Self::Pong(pong))`) and a tungstenite peer
  answers a ping with its payload (`tungstenite-0.29.0/src/protocol/mod.rs:668–674`; browsers do so by RFC 6455
  §5.5.2–5.5.3). A ping carrying a number therefore measures the round trip at no extra cost on the air.
- **Closes do not say how long the phone was silent.** `phone.viewer closed … reason=` only (`ws.rs:515–519`). The
  nine `idle` closes of 29 Nov cannot tell a locked phone from a lost link; `heard_ms_ago` plus the phone's own
  `hidden_ms` and reconnect list can.
- **The phone logs nothing** (`socket.ts`, `LiveCanvas.tsx`). Its draw loop already has the moments to time
  (`LiveCanvas.tsx:37–60`: `createImageBitmap` → `drawImage`) and its socket the close codes (`socket.ts:182–198`).
- **The phone server logs from its own thread and tokio runtime** (`server.rs:345–392`, thread `phone-server`). A
  thread-scoped capture (`lv2_current_shot.rs:213–226`) cannot see those lines; the precedent for lines written on
  another thread is `psm_testkit::isolation::in_own_process` with a process-wide subscriber (`p53_camera_upload_and_log.rs:235–273`).
- **Where the phones and the camera are reached.** The phone routes already get the peer address
  (`server.rs:383` `into_make_service_with_connect_info`, `routes.rs:86`); the camera's Wi-Fi address is already in the
  log (`camera.event camera.discovered … ip_address=`, `camera_discovery.cpp:132–144`) and on the runtime
  (`runtime.rs:1042–1062`). The Mac's interfaces come from `getifaddrs` (`psm_infra::net::local_addresses`, `net.rs:7`).
  Only interface names are logged, never an address.
- **The Mac's Wi-Fi values without admin rights or a new prompt.** CoreWLAN's `CWWiFiClient.sharedWiFiClient.interface`
  gives the interface name, RSSI, noise, transmit rate and channel (number, band, width). Since macOS 14 only SSID and
  BSSID need Location permission, and CR5 never reads them. Rejected: `airport -I` (removed in macOS 14.4), `wdutil
  info` (needs sudo), `system_profiler SPAirPortDataType` (1–2 s per call, too heavy every 10 s). The repo can call
  CoreWLAN with **no new crate**: `objc2` 0.6.5 is already in `Cargo.lock` (`apps/desktop/src-tauri/Cargo.toml:33`;
  `crates/infra` already uses `objc2-foundation`). **Not probed live by planning** (this session could not run a Swift
  or Rust probe). U1 task 0 checks it on this Mac; a value macOS does not give is logged as absent, never guessed.
- **Hints.** `Stage.tsx:249–251`: an absolutely placed hint row over the bottom of the picture showing `hintText`
  (`state.ts:235–239`: "Hold for live · slide up to lock · slide sideways for overlay", "Tap to focus · double-tap to
  unlock", "No template · each capture adds a condition image | an extra image") or, in its place, `cameraNotice`
  (`state.ts:220–227`: "Camera busy", "Camera not connected", "Live unavailable on this camera", only while Live is
  wanted). `PhotoDrawer.tsx:19, 40`: `HOLD_HINT` "Hold to view template · slide sideways for overlay" for a template
  shot's photo. `Preview.tsx:330–333`: the swipe feedback ("DENY", "MAIN", "CONDITION", "ALREADY …"), shown only while
  a finger has moved past `SWIPE.hintPx`: **gesture feedback, not a standing help text: it stays** (the smallest
  reading of D22, which removes "the standing hint lines"; the same holds for the TEMPLATE pill and overlay readout
  shown during a hold, the mode pill, the AF LOCKED chip, the exposure readout and the split pills: state and
  feedback, not help).

## Shared for all units
- **Rust boundaries:** `TestApp::with_camera_script` (the fake sidecar's JSON lines; `live.source` and `camera.event`
  are written while the app polls it); `TestPhone::start_with` / new `TestPhone::start_with_link` (the phone server on
  127.0.0.1 with short `PhoneTimings` and a fake `LinkProbe`) and a `tokio_tungstenite` client as
  `lv5_phone_socket.rs:28–59` builds it (the client answers pings while it reads); `a.live_hub()` `source_started` /
  `publish(CameraFrame {jpeg: vec![_; 1000], width 640, height 424, …})` for frames of a known size (message = 32-byte
  header + 1 000 = 1 032 bytes).
- **Log capture:** a test reading a line written on another thread (every phone server line; the adapter's when the
  app polls on its own thread) runs its body in `psm_testkit::isolation::in_own_process` with a process-wide
  `tracing_subscriber::fmt()` writer (p53 precedent); a line written on the test's own thread may use the
  thread-scoped `logged` of `lv2_current_shot.rs`. Lines are matched by `key=value` pairs, never by position.
- **Short timings in tests:** `PhoneTimings {ping, idle_close, stall_close, report}` (the new `report` field; default
  10 s, the value `ws.rs:424` hard-codes today).
- **Phone (Vitest):** `phoneEnv()` / `startPhone()` (`__tests__/helpers.ts`: fake timers from the start, `FakeSocket`
  with `sent`, `accept`, `binary`, `drop(code)`; `createImageBitmap` stubbed; a stage layout); the phone's stats clock
  is `Date.now()` (faked with the timers).
- **Core mechanisms** (the only unit tests, flow §4): the sidecar's `LiveStats` window (C1, C++); `client_stats::parse`
  (C6(c)); `link::via` (C3(e)); the phone's `ClientStatsCollector` (C7(e)).

## Unit 1 — The measurements (D22 (1); LM1–LM7)

**Unit id:** `CR5·U1` · **Rows:** CR5·C1–C7 · **Changes app files:** yes

### Goal
The sidecar's `liveview.stats` gains the window fields of LM1, a `final` line on every stop and a `liveview.frame_size`
event on a size change; `live.source` gains `via=` (LM2); the phone server writes `live.link` (LM3), the per-viewer
window line (LM4) and richer open/close lines (LM5), pings with a number and times its pong, and accepts, validates and
logs the phone's `client_stats` (LM6); the phone collects and sends it every 10 s (LM7). The guide's log table gets a
row per new or changed line and the recipe "How to read a drop" (LM8).

### Read first
`native/camera-sidecar/{include/crlab/liveview.hpp (LivePacer, FrameRecord), include/crlab/camera.hpp (LiveViewFrame),
include/crlab/json_log.hpp (Fields), src/live_runner.cpp, src/live_view.cpp (pull_live_view_frame), tests/test_liveview.cpp}`
· `crates/integrations/src/{camera/direct/adapter.rs (apply_live), camera/sidecar/{protocol.rs, client.rs},
phone/{ws.rs, server.rs, host.rs, routes.rs (connect info)}}` · `crates/infra/src/net.rs` ·
`apps/desktop/src/phone/{socket.ts, components/LiveCanvas.tsx, PhoneApp.tsx}` · tests
`crates/testkit/{src/phone.rs, src/isolation.rs, tests/suite/{lv5_phone_socket.rs, lv2_phone_ws.rs, lv1_frame_channel.rs,
p53_camera_upload_and_log.rs (c3a)}}`, `apps/desktop/src/phone/__tests__/{helpers.ts, lv3_socket.test.ts}`.

### Files
New: `crates/integrations/src/phone/client_stats.rs` (LM6 Mac side: `ClientStats`, `parse`, `line`; inline unit tests),
`crates/integrations/src/phone/link.rs` (LM3: `LinkProbe`, `LinkSample`, `WifiSample`, `Band`, `Interface`,
`SystemLink`, `via`, `link_line`; inline unit tests of `via`), `crates/infra/src/wifi.rs` (CoreWLAN read, macOS; `None`
elsewhere), `crates/testkit/tests/suite/cr5_live_measurements.rs` (+ `mod cr5_live_measurements;` in `suite/main.rs`),
`apps/desktop/src/phone/stats.ts` (LM7 `ClientStatsCollector`), `apps/desktop/src/phone/__tests__/cr5_client_stats.test.tsx`.
Edited: `native/camera-sidecar/include/crlab/{liveview.hpp (LiveStats), camera.hpp (LiveViewFrame.pull_us),
json_log.hpp}`, `native/camera-sidecar/src/{live_runner.cpp, live_view.cpp, json_log.cpp (a 1-decimal number)}`,
`native/camera-sidecar/tests/test_liveview.cpp`, `crates/integrations/src/camera/direct/adapter.rs`,
`crates/integrations/src/phone/{mod.rs, ws.rs, server.rs}`, `crates/infra/{Cargo.toml (objc2 = "0.6", already in the
lock), src/lib.rs, src/net.rs (interfaces)}`, `crates/testkit/src/phone.rs` (`FakeLink`, `start_with_link`, `report`
in its timings), `apps/desktop/src-tauri/src/lib.rs` (`PhoneConfig::for_settings` gets `Arc::new(SystemLink)`),
`apps/desktop/src/phone/{socket.ts, components/LiveCanvas.tsx}` (and `PhoneApp.tsx` only if the collector is wired
there). **Earlier tests expected to change** (construction only, assertions unchanged; listed in the handoff):
`lv5_phone_socket.rs::timings` and `lv2_phone_ws.rs` (two `PhoneTimings` literals gain `report`);
`__tests__/helpers.ts` `FakeSocket.drop` may gain an optional `reason`. Guide: `05_working.md` (§Where the logs are: a
row per LM line, the recipe; the phone paragraph's log list; §LV1 checks' `live.source` mention), `02_architecture.md`
(the sidecar's stats window and final line; §WebSocket: numbered pings, per-viewer window, close fields, `client_stats`;
the link line and `LinkProbe`; §Phone app: `stats.ts`), `03_rules_and_principles.md` (live logs: summaries, never per
frame; no address, SSID or token), `04_change_impact.md` (a row: changing a live log line or `client_stats` → the log
table, the recipe, the parser's limits and the phone together).

### Core mechanisms
`LiveStats` (C1), `client_stats::parse` (C6(c)), `link::via` (C3(e)), `ClientStatsCollector` (C7(e)).

### Ordered tasks
0. **CoreWLAN check on this Mac** (once, no test): call the U1 `wifi` read (a scratch `cargo run` of a throwaway example
   or a Swift one-liner, not committed) and record in the handoff which LM3 values came back, and that no permission
   prompt appeared. Values that do not come back are logged as `-` (LM3); nothing else changes.
1. Sidecar (LM1): `LiveViewFrame.pull_us` (steady clock around `GetLiveViewImageInfo` + `GetLiveViewImage`);
   `LiveStats` in `liveview.hpp` fed by the pull loop with the pacer's decision (the pacer is not touched); the window
   fields added to `liveview.stats`; the `final` line in `LiveRunner::stop` before `liveview.stopped`;
   `liveview.frame_size` on a size change; a 1-decimal number in `Fields`.
2. Adapter (LM2): keep the camera's last Wi-Fi `camera.discovered` address; `via=` on `live.source`.
3. Link (LM3): `psm_infra::net::interfaces()`, `psm_infra::wifi` (CoreWLAN through `objc2` `msg_send!`, framework
   linked with `#[link(name = "CoreWLAN", kind = "framework")]`, macOS only); `LinkProbe` + `SystemLink`;
   `PhoneConfig.link`; the server's `report` tick writes `live.link` while the hub is Live or a socket is open.
4. Phone server (LM4, LM5, LM6): `PhoneTimings.report`; per-viewer window (bytes, send times, numbered pings and their
   pongs, rejected texts); open line `via=`, close line fields; `client_stats::parse` on every text that is not a
   demand; `phone.client_stats` line.
5. Phone (LM7): `stats.ts`; `socket.ts` feeds it (frames received, closes, opens, visibility) and sends one report per
   `REPORT_MS` (10 000) while open; `LiveCanvas` reports each drawn frame and its decode+draw ms.
6. Tests; changed tests; guide (LM8: log rows and the recipe).

### Criteria (7 criteria, 25 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR5·C1(a) | `LiveStats` (C++ core mechanism; `Fields::encode_object()` of its window) | epoch 1, window start 0; pulls in order (kind, sdk_error, pull_us, forwarded, frame_no, jpeg bytes): (Ok, 0, 400, yes, 7, 1 000) · (Ok, 0, 200, no, 7, 1 000) · (Ok, 0, 600, yes, 8, 3 000) · (NotUpdated, `CrWarning_Frame_NotUpdated`, 100) · (Error, 0, 100) · (Error, 0x8000, 2 000) · (Error, 0x8000, 800) · (Error, 0x8207, 600); window read at 10 000 | `window_ms` 10000, `pulls` 8, `new_frames` 2, `same_frames` 1, `not_updated` 1, `empty` 1, `failed` 3, `error_codes` "0x00008000:2,0x00008207:1", `pull_ms_avg` 0.6, `pull_ms_max` 2.0, `jpeg_bytes_avg` 2000, `jpeg_bytes_max` 3000, `frame_gaps` 0, `final` false | LM1, D22 (1) ("the camera → Mac … pulls, errors by code, pull time, bytes") |
| CR5·C1(b) | `LiveStats` | forwarded frames numbered 7, 8, 11, 0 (unnumbered), 12 in one window; then `reset(2, …)` and a forwarded frame 3 | first window `frame_gaps` 2 (11 after 8; 0 adds nothing; 12 after 11 adds nothing); the window after the reset `frame_gaps` 0 | LM1 (gaps: the camera sent fewer frames vs. we pulled too slowly) |
| CR5·C1(c) | `LiveStats` | the window of (a) read at 10 000; then one pull (Ok, 0, 300, no, 8, 3 000) and the window read as final at 12 500; then a window read at 20 000 with no pull | second: `window_ms` 2500, `pulls` 1, `same_frames` 1, every other count 0, `error_codes` "-", `pull_ms_avg` 0.3, `pull_ms_max` 0.3, `jpeg_bytes_avg` 0, `jpeg_bytes_max` 0, `final` true; third: `pulls` 0, `pull_ms_avg` 0.0, `pull_ms_max` 0.0, `final` false | LM1 (window restarts; the partial window before a stop is kept) |
| CR5·C1(d) | `LiveStats::size_changed` | (1024, 680), (1024, 680), (640, 424), (640, 424); `reset(2, …)`; (640, 424) | true, false, true, false; after the reset true | LM1 (`liveview.frame_size` only when the size changes) |
| CR5·C2(a) | the Mac's log (fake sidecar; own process) | script: `camera.discovered {transport: "wifi", ip_address: "127.0.0.1", …}`, `liveview.started {epoch: 1, transport: "wifi", status: "enabled", frame_channel: "connected"}`, `liveview.stats {epoch: 1, frames: 200, repeats: 500, errors: 1, fps: 20.0, window_ms: 10000, pulls: 702, new_frames: 200, same_frames: 500, not_updated: 0, empty: 1, failed: 1, error_codes: "0x00008000:1", pull_ms_avg: 0.4, pull_ms_max: 2.5, jpeg_bytes_avg: 96000, jpeg_bytes_max: 140000, frame_gaps: 3, final: false}` | a `camera.event liveview.stats` line holding each of `pulls=702 new_frames=200 same_frames=500 not_updated=0 empty=1 failed=1 error_codes=0x00008000:1 pull_ms_avg=0.4 pull_ms_max=2.5 jpeg_bytes_avg=96000 jpeg_bytes_max=140000 frame_gaps=3 final=false window_ms=10000`; a `live.source start=1 … frames_10s=200 repeats_10s=500 errors_10s=1 via=lo0` line | LM1 (fields reach the log), LM2 (Wi-Fi camera reached through the interface holding its address) |
| CR5·C2(b) | same | as (a) with `liveview.started {transport: "usb"}` and no `camera.discovered` | `live.source … via=usb` | LM2 |
| CR5·C2(c) | same | as (b) with an older helper's `liveview.stats {epoch: 1, frames: 200, repeats: 500, errors: 0, fps: 20.0}` (no window fields) | `live.source start=1 … frames_10s=200 repeats_10s=500 errors_10s=0 via=usb`; no `unparsable sidecar line` | LM2 (an older sidecar binary breaks nothing) |
| CR5·C3(a) | the Mac's log (phone server, fake `LinkProbe`; own process; `report` 200 ms) | `source_started(Wireless, …)`; no socket; sample {wifi: en0, rssi −61, noise −92, tx 866.0, channel 149, band 5 GHz, width 80; wired: ["en7"]} | within 3 report periods a line exactly `live.link wifi=en0 rssi=-61 noise=-92 tx_mbps=866 channel=149 band=5 width_mhz=80 wired=en7 camera=wifi` | LM3, D22 (1) ("the Mac's own Wi-Fi link") |
| CR5·C3(b) | same | `source_started(Cable, …)`; sample {wifi: en0 with rssi, noise, tx, channel, band and width all absent; wired: []} | `live.link wifi=en0 rssi=- noise=- tx_mbps=- channel=- band=- width_mhz=- wired=none camera=usb` | LM3 ("a value macOS will not give is logged as absent, never guessed") |
| CR5·C3(c) | same | `source_started(Cable, …)`; sample {wifi: none; wired: ["en7", "en8"]} | `live.link wifi=none rssi=- noise=- tx_mbps=- channel=- band=- width_mhz=- wired=en7+en8 camera=usb` | LM3 (no Wi-Fi; wired link up) |
| CR5·C3(d) | same | hub never started, no socket, for 5 report periods; then a socket opens | no `live.link` line in the first 5 periods; then within 3 periods `live.link … camera=off` | LM3 (only while live view runs or a phone is open: no cost otherwise) |
| CR5·C3(e) | `link::via` (core mechanism) | interfaces [lo0 127.0.0.1/255.0.0.0, en0 192.168.1.10/255.255.255.0, en7 10.0.0.5/255.0.0.0]; peers 192.168.1.40, 10.2.3.4, 127.0.0.1, 172.16.0.9, ::ffff:192.168.1.40, fe80::1 | en0, en7, lo0, unknown, en0, unknown | LM3 (`via`) |
| CR5·C4(a) | the Mac's log (phone server; own process) | a client connects from 127.0.0.1; fake interfaces include lo0 127.0.0.1/8 | `phone.viewer opened viewer=<v> pairing=<p> reason=open via=lo0` | LM5, LM3 (`via`) |
| CR5·C4(b) | same (`report` 300 ms) | the client demands live; the hub publishes 3 frames of a 1 000-byte JPEG 50 ms apart; the client reads; then 2 more report periods with no frame | over the `live.viewer viewer=<v> …` lines from the open to 3 frames received: Σ `sent_10s` = 3, Σ `skipped_10s` = 0, Σ `bytes_10s` = 3096; each line with `sent_10s` > 0 has `send_ms_avg` and `send_ms_max` with one decimal and avg ≤ max; each line with `sent_10s=0` has `bytes_10s=0 send_ms_avg=- send_ms_max=-`; `client_rejected_10s=0` on every line | LM4 (frames, bytes, send time per viewer), HB4 (skips as before) |
| CR5·C4(c) | same (`ping` 100 ms, `report` 300 ms) | the client reads for 1 500 ms, sending nothing | Σ `pings_10s` ≥ 10; Σ `pongs_10s` ≥ Σ `pings_10s` − 1 and ≤ Σ `pings_10s`; every line with `pongs_10s` > 0 has `ping_ms_avg` ≤ `ping_ms_max`, each with one decimal; a line with `pongs_10s=0` has `ping_ms_avg=- ping_ms_max=-` | LM4 (ping round trip) |
| CR5·C5(a) | same (`ping` 100 ms, `idle_close` 600 ms, `report` 200 ms) | the client demands live, receives 2 frames of 1 000 bytes, then stops reading (socket left open) | `phone.viewer closed viewer=<v> pairing=<p> reason=idle heard_ms_ago=<h> life_ms=<l> frames=2 bytes=2064` with 600 ≤ h ≤ 900 and l ≥ h | LM5 (reason, silence before the close, life totals), PH5 (idle rule unchanged) |
| CR5·C5(b) | same | the client receives 1 frame, then sends a Close | `phone.viewer closed … reason=closed heard_ms_ago=<h> life_ms=<l> frames=1 bytes=1032` with h < 300 | LM5 |
| CR5·C6(a) | the Mac's log (phone server; own process) | the client sends fixture **V**: `{"type":"client_stats","v":1,"window_ms":10000,"frames_rx":240,"frames_drawn":231,"gap_ms_avg":43.3,"gap_ms_max":180.0,"draw_ms_avg":11.2,"draw_ms_max":38.0,"hidden_ms":0,"reconnects":[{"code":1006,"reason":"","down_ms":3200}],"net":{"type":"wifi","downlink_mbps":9.5}}` | exactly one line `phone.client_stats viewer=<v> pairing=<p> window_ms=10000 rx=240 drawn=231 gap_ms_avg=43.3 gap_ms_max=180.0 draw_ms_avg=11.2 draw_ms_max=38.0 hidden_ms=0 reconnects=1 closes=1006:3200:- net=wifi downlink_mbps=9.5` | LM6, D22 (1) ("the phone's own view … travels over its existing connection") |
| CR5·C6(b) | same | after V, 7 texts: a 2 049-byte padded V; `not json`; V + `"x":1`; V with `"frames_rx":-1`; V with 9 reconnect entries; V with reason `"going away"`; V with `"v":2`; then V again | no `phone.client_stats` line for any of the 7; Σ `client_rejected_10s` over the following `live.viewer` lines = 7; the socket stays open and the last V gives its line | LM6 (bounded, known fields, numbers in range; anything else ignored and counted) |
| CR5·C6(c) | `client_stats::parse` (core mechanism) | V; V with the four ms fields `null`, `reconnects` `[]`, `net` `null`; V with `net` `{"type":null,"downlink_mbps":null}`; then one input per rule R1–R11 of LM6 | the three accepted with their values; each R1–R11 input rejected | LM6 (validation rules, enumerated) |
| CR5·C7(a) | the messages the phone sends (`FakeSocket.sent`) | phone started, socket accepted at t₀; hold (Live demanded); 3 frames of the current gen delivered and drawn; `advance(9 999)`, then `advance(1)`, then `advance(10 000)` | none after 9 999 ms; at 10 000 ms exactly one `client_stats` with `v` 1, `window_ms` 10000, `frames_rx` 3, `frames_drawn` 3, `hidden_ms` 0, `reconnects` [], `net` null (jsdom has no `navigator.connection`); at 20 000 ms a second one with `frames_rx` 0, `frames_drawn` 0, `gap_ms_avg` null, `draw_ms_avg` null | LM7 (one report per 10 s while open; counts reset per report) |
| CR5·C7(b) | same | after the first report (t₀ + 10 000), `drop(1006)` at t₀ + 12 000; the phone opens a new socket after its 500 ms delay; the test accepts it at t₀ + 13 000 | no report while closed; the new socket's first report at t₀ + 23 000 with `window_ms` 13000 and `reconnects` `[{"code":1006,"reason":"","down_ms":1000}]` | LM7 (each close: code, reason, ms disconnected; reported on the next open socket) |
| CR5·C7(c) | same | `visibilityState` hidden at t₀ + 2 000, visible at t₀ + 6 000 | the first report's `hidden_ms` 4000 | LM7 (time hidden) |
| CR5·C7(d) | same | `navigator.connection` = `{type: "wifi", downlink: 9.5}`; then (a fresh phone) `{effectiveType: "4g", downlink: 12}` | `net` `{"type":"wifi","downlink_mbps":9.5}`; then `{"type":null,"downlink_mbps":12}` | LM7 (connection type and downlink when offered, else absent) |
| CR5·C7(e) | `ClientStatsCollector` (core mechanism) | draws at 0, 40, 100, 280 ms with decode+draw 10, 12, 14, 8 ms; 9 closes (codes 4001…4009, reason `"going away!"`, each reopened 100 ms later); report at 1 000 | `frames_drawn` 4, `gap_ms_avg` 93.3, `gap_ms_max` 180.0, `draw_ms_avg` 11.0, `draw_ms_max` 14.0; `reconnects` = the last 8 (codes 4002…4009), each `reason` `"going_away_"`, `down_ms` 100 | LM7 (gap and draw arithmetic; the reason's characters; at most 8 entries) |

### Delegated choices
How `LiveStats` is fed (one call per pull after the pacer's decision) and where the 1-decimal formatter lives in
`Fields` · whether the adapter keeps the camera's address from its own events or reads the runtime's `--ip` argument (one
place) · whether the per-viewer window is atomics or one small mutex in `PhoneOutlet` · how outstanding ping numbers are
kept (a map of at most 8; older ones dropped) · whether the `live.link` tick is its own task on the server's runtime or
part of an existing loop (one per server, not per socket) · whether `ClientStatsCollector` is created in `PhoneSocket` or
`PhoneApp` (the socket sends) · the React wiring of the per-frame draw report (a second `LiveCanvas` callback).

### Notes
- `fps` keeps its current computation and format; `frames`, `repeats`, `errors` stay cumulative per epoch (the adapter's
  `live.source` deltas read them, `adapter.rs:670–696`).
- `client_stats` counts as "heard" like any message (PH5: "no pong or message for `idle_close`"), so no close rule
  changes: the phone that sends it also answers pings.
- The `live.link` line is written by the phone server: with the phone server off there are no phones and no link
  line; `live.source` and the sidecar lines still run.
- The replay of an older phone page: a page without `client_stats` sends nothing; the Mac logs no `phone.client_stats`
  line for it and its viewer lines are unchanged (existing phone tests keep passing).

### Unit test commands
`tools/sidecar/build.sh --stub --test` · `cargo test -p psm-integrations --lib -- phone::client_stats:: phone::link::` ·
`cargo test -p psm-testkit --test suite -- cr5_live_measurements:: lv2_phone_ws:: lv5_phone_socket:: lv1_frame_channel::
p53_camera_upload_and_log::` · `cd apps/desktop && npx vitest run src/phone` · `npm run typecheck` · `cargo clippy -p
psm-integrations -p psm-infra -p psm-testkit --all-targets -- -D warnings`

## Unit 2 — No help texts over the live preview (D22 (2); NH1)

**Unit id:** `CR5·U2` · **Rows:** CR5·C8–C9 · **Changes app files:** yes (TypeScript phone, CSS, guide)

### Goal
The live screen shows no hint line in any state; `hintText` goes. The camera notice (`cameraNotice`, unchanged rule)
shows in its own overlay element only while it lasts and never changes the picture's size. The photo drawer loses its
hold hint. Gesture feedback stays (NH1).

### Read first
`apps/desktop/src/phone/{components/Stage.tsx, state.ts (cameraNotice, hintText, TEXT), components/PhotoDrawer.tsx,
components/Preview.tsx (swipe hint), phone.css (.ph-hint-row, .ph-hint, .ph-photo-hint)}` · tests
`__tests__/{lv3_shell.test.tsx (C7 rows), lv3_preview.test.tsx (C21), lv9_preview.test.tsx (C12), lv8_swipe.test.tsx}`.

### Files
New: `apps/desktop/src/phone/__tests__/cr5_no_help_texts.test.tsx`. Edited: `apps/desktop/src/phone/{components/Stage.tsx,
state.ts, components/PhotoDrawer.tsx, phone.css}`. **Earlier tests expected to change:** `lv3_preview.test.tsx`
`lv3_c21a` (its drawer `HOLD_HINT` assertion goes; the hold behaviour asserted stays), `lv9_preview.test.tsx` `lv9_c12a`
(the drawer's text list loses `HOLD_HINT`); the `HOLD_HINT` constants of both files go with it. Guide: `01_product.md`
(§Phone: no hint lines on the live screen; the photo drawer without the hold line, the Preview paragraph at
`01_product.md:290–294`), `02_architecture.md` (§Phone app: `Stage` without the hint row, the camera notice element;
`PhotoDrawer` without the hold hint).

### Core mechanisms
None.

### Ordered tasks
1. `Stage.tsx`: remove the hint row; render the camera notice (`cameraNotice(state)`) in an absolutely placed element
   `data-testid="camera-notice"` inside the viewport only when it is non-null; `state.ts`: remove `hintText`.
2. `PhotoDrawer.tsx`: remove `HOLD_HINT` and its line (the ratio chip, Retake and Reframe stay).
3. `phone.css`: remove the unused hint classes; style the notice (the old `.ph-hint` look).
4. Tests; changed tests; guide.

### Criteria (2 criteria, 4 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR5·C8(a) | the live screen (Vitest, `startPhone`, camera connected and live) | five states: templated session on the template (no touch); holding; locked; Free shot in a templated session; an untemplated session | in each, no element `data-testid="hint"` and none of the texts "Hold for live · slide up to lock · slide sideways for overlay", "Tap to focus · double-tap to unlock", "No template · each capture adds a condition image", "No template · each capture adds an extra image" in the document | NH1, D22 (2) ("the standing hint lines … go") |
| CR5·C8(b) | same | holding with the camera `busy`; then a camera message `connected`/`live`; then (fresh phone) holding with the camera `disconnected`, then the hold released | `camera-notice` reads "Camera busy", then is absent; "Camera not connected" while held, absent once released | NH1 ("a camera problem … is still said, only while it lasts"), 10J §Status |
| CR5·C8(c) | same (the helpers' stage layout) | the viewport while holding with the camera `connected`/`live`, then with it `busy` | the viewport's `style.width` and `style.height` are the same in both | NH1 (the notice takes none of the picture's space) |
| CR5·C9(a) | the photo drawer (Vitest) | the drawer of a template shot's photo | no "Hold to view template · slide sideways for overlay"; the ratio chip "1:1" and the Retake button are present | NH1, D22 (2) ("and photo drawer") |

### Delegated choices
The notice element's placement within the viewport (top or bottom, the old pill look) · whether `TEXT` keeps a constant
only the removed hint used (removed if unused).

### Notes
- Kept on purpose (NH1): the swipe feedback while a finger moves (`swipe-hint`), the TEMPLATE pill and overlay readout
  during a hold, the mode pill, the AF LOCKED chip, the exposure readout, the split pills. The existing tests of them
  (`lv8_swipe`, `lv10_zoom`, `lv3_preview` C21) stay unchanged.

### Unit test commands
`cd apps/desktop && npx vitest run src/phone` · `npm run typecheck`

## Guide files (flow §7A)
Named per unit above. In short: `05_working.md` (every new or changed live line in the log table; "How to read a drop";
the phone paragraph and LV1 checks), `02_architecture.md` (sidecar stats window, link line, WebSocket window, close and
`client_stats`, `stats.ts`, no hint row), `03_rules_and_principles.md` (live logs: summaries every 10 s, nothing per
frame, no address/SSID/token), `04_change_impact.md` (live log line or `client_stats` change → table, recipe, parser
limits, phone), `01_product.md` (§Phone: no hint lines; drawer without the hold line).

## Closing gate (once, after the last unit)
`cd apps/desktop && npm run build` (first) · `cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D
warnings` · `cargo fmt --all -- --check` · `tools/sidecar/build.sh --stub --test` · `cd apps/desktop && npm run
typecheck` · `npm test`. One command at a time.

## Review mode
The reviewer reads the units in order and runs, once: `tools/sidecar/build.sh --stub --test` · `cargo test -p
psm-integrations --lib -- phone::client_stats:: phone::link::` · `cargo test -p psm-testkit --test suite --
cr5_live_measurements::` · `cd apps/desktop && npx vitest run src/phone` · `npm run typecheck`. Only B1–B4 block. Also
check, by reading: `LivePacer::on_pull`, `FrameRecord`, the hub and `PhoneTimings::default()` (ping 5 s, idle 15 s, stall
15 s, report 10 s) are unchanged and `reconnectDelay` is unchanged (Invariant LM); no SDK call was added to
`live_runner.cpp` / `live_view.cpp` beyond the clock reads; no line is written per frame; no new line holds an IP
address, SSID, BSSID, token or path, and CoreWLAN's `ssid`/`bssid`/`hardwareAddress` are never called; the `final` line
precedes `liveview.stopped` on every stop of a streaming epoch; a text that is neither a demand nor a valid
`client_stats` is counted, never logged verbatim; the guide's log table has a row per LM line and the recipe; the
changed tests are exactly those listed. Notes go to `docs/implementation/backlog_corrections/CR5_live_measurements.md`.

## Manual try-out (the narrative is built from this)
The real work session on the work Mac, with the app built from this branch **with the camera helper built for the real
camera** (`tools/sidecar/build.sh --sdk …`; the orchestrator makes this build — the test build's helper has no live view).
1. Before starting: open the phone app. The live screen has no text line over the picture, on the template, while
   holding and when locked; the photo drawer (⋯ in a photo's preview) has no "Hold to view template" line. With the
   camera off, hold the picture: "Camera not connected" shows while you hold and goes when you let go.
2. Work normally with the phone(s) for at least half an hour, as on 29 November. Each time the picture lags, freezes or
   goes missing, note the clock time and what you saw (e.g. "10:42 frozen ~20 s, iPhone").
3. If you can, a stretch of about 15 minutes with **one phone only** (close the app on the other).
(Orchestrator 2026-11-29: no cable stretches — owner: "wireless is the way to go"; camera, Mac and phones stay on
Wi-Fi. The `wired=` and `camera=usb` values stay in the log lines; they only report what is plugged in.)
4. Bring back the day's log file, `~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log`
   (one file per day), and your notes with the times of each stretch and each problem.

## Review log

### 2026-11-29 — implement r1 (Claude Opus 5.5, `PSM_IMPLEMENTER=claude`)
**Built.** U1 (`933c3d64`): `LiveStats` (header-only, `liveview.hpp`) fed once per pull after the pacer's decision,
`LiveViewFrame.pull_us` (steady clock around the two SDK calls; no SDK call added), `Fields::dec1`; `liveview.stats`
gains the LM1 window; `LiveRunner::stop` writes the `final: true` window before `liveview.stopped`; `liveview.frame_size`
on a size change. Adapter: `camera_wifi_ip` from `camera.discovered` (Wi-Fi), `live_link` from `liveview.started`,
`via=` on `live.source`. `psm_infra::net::interfaces()`, `psm_infra::wifi::wifi_reading()` (objc2 `msg_send!`, CoreWLAN
linked as a framework; never ssid/bssid/hardwareAddress); `phone/link.rs` (`LinkProbe`, `SystemLink`, `via`,
`link_line`); `server.rs::link_reports` (one task per server, every `PhoneTimings.report`, while Live or a socket is
open); `ws.rs` `ViewerWindow` in `PhoneOutlet` (bytes, send times, numbered pings ≤ 8 outstanding, pongs, rejected
texts), open `via=`, close `heard_ms_ago= life_ms= frames= bytes=`; `phone/client_stats.rs` (R1–R11, `line`). Phone:
`stats.ts` `ClientStatsCollector`, owned by `PhoneSocket` (report timer per open, nothing while closed, no reconnect for
`stop()`/4401), `LiveCanvas.onFrameDrawn` through `Stage` and `PhoneApp`. Desktop setup passes `SystemLink`. Guide:
log rows + "How to read a drop" (05), architecture (02), rule (03), change-impact row (04). U2 (`b66b25ef`): `hintText`
and the hint row gone, `camera-notice` element only while `cameraNotice` holds, `HOLD_HINT` gone from `PhotoDrawer`,
CSS; guide 01/02.
**Task 0.** CoreWLAN on this Mac gave every value (en0, −53 dBm, −93 dBm, 1361 Mb/s, channel 44, 5 GHz, 160 MHz),
returned at once, no prompt.
**Assumptions** (handoff §Assumptions): link tests wait 3 periods + 1 period slack; `final` line under `stop`'s existing
`streaming` condition; pings counted when handed to the socket; phone values past LM6 limits sent at the limit;
unlisted connection types → `null`; draw ms by `performance.now()`.
**Deviations:** `Stage.tsx` in U1 (prop pass-through, rule (a)); `lv3_c21c`, `lv9_c11a`, second `lv9_c12a` name the
removed hint as a literal in their absence assertions (rule (b)); `Cargo.lock` one line (`objc2` in psm-infra, already
locked).

### 2026-11-29: review r1 (Opus 5.5, pipeline-reviewer): CHANGES_REQUESTED
**Verified.**
- **Perimeter.** `933c3d64` = the U1 list (34 paths). `b66b25ef` = the U2 list (9 paths). The deviations are
  declared under §3 (a)/(b).
- **Checks.** Run once on code `b66b25ef`: sidecar stub ctest 31/0, integrations lib 3/0, suite `cr5_live_measurements::`
  14/0, phone Vitest 292/292, typecheck clean. The implementer's full-gate stamp stands.
- **Rows.** C1–C6, C7(a) and (c)–(e), C8 and C9 each have a boundary test that fails on a wrong outcome. The expected
  values were re-derived: C1(a) pull avg 0.6 and max 2.0; C7(e) gap avg 93.3.
- **Invariant LM, by reading.**
  - `crates/core` diff empty.
  - `PhoneTimings::default()` 5/15/15 s plus report 10 s.
  - `reconnectDelay` untouched.
  - No SDK call added. No line written per frame. No address, SSID, BSSID or token logged. CoreWLAN's
    `ssid`/`bssid`/`hardwareAddress` are never called.
  - `final` precedes `liveview.stopped`.
  - A rejected text is counted and never logged.
- **Other.** H1–H8 hold. The guide has an LM row per line and the recipe. No assumption contradicts the book.

**Findings.** **CR5-R1-F1 (B1, route production).**
- **Defect.** `socket.ts` `onclose` calls `ClientStatsCollector.closed` for every close, including a reconnect
  attempt that never opened. `closed` overwrites the pending close, so the reconnect entry carries the last failed
  attempt's code (1006). Its `down_ms` counts from that attempt (≤ ~4.5 s), not from the drop.
- **Probe.** A scratch Vitest file, deleted after the run: drop 4408 at +12 000, failed retry 1006 at +15 500, open at
  +17 000 → `[{"code":1006,"down_ms":1500}]`.
- **Authority.** D22 (1) "the reason of every drop"; §5 LM7 `reconnects`/`down_ms (close → next open)`; LM8 step 5.
- **Correction.** Record only the first close of a socket that had opened, and keep it until the next open. Add a C7(b)
  failure-path test: drop(4408), a retry dropped before accept, then accept → one entry, code 4408, `down_ms` from the
  first close.
- **Files.** `apps/desktop/src/phone/{socket.ts, stats.ts, __tests__/cr5_client_stats.test.tsx}`.

**Notes** (`backlog_corrections/CR5_live_measurements.md`): the Mac does not enforce the phone's report rate; a doubled
stop writes `final` and `stopped` twice (pre-existing). **Lesson:** "each X followed by Y" rows need a fixture with an X
that is not followed by Y.

### 2026-11-29 — fix r2 (Claude Opus 5.5, pipeline-implementer, fix 1)
**CR5-R1-F1.** `PhoneSocket.connect` keeps a per-socket `opened` flag, set in `onopen`; `onclose` calls
`ClientStatsCollector.closed` only when it is set. A retry that never opened (the browser's 1006 on a failed handshake)
therefore neither replaces the pending drop nor adds an entry, and the first attempt failing before any open records
nothing. `stats.ts` unchanged: with the flag, two closes without an open between them cannot reach the collector.
**Test.** Sibling `cr5_c7b_a_retry_that_never_opened_keeps_the_drop_and_adds_no_entry` at the `FakeSocket.sent` boundary:
drop(4408) at +12 000, retry dropped with 1006 at +15 500 before `accept`, third socket accepted at +17 000 → the next
report's `reconnects` = `[{code: 4408, reason: '', down_ms: 5000}]`. Red before the fix (received 1006 / 1500, the
reviewer's probe value), green after.
**Checks.** `npx vitest run src/phone` 293/293 · `npm run typecheck` clean · `npm test` 1330/1330 · `cargo clippy
--workspace --all-targets -- -D warnings` clean · `cargo fmt --all -- --check` clean. Not run: `cargo test --workspace`,
sidecar ctest, `npm run build` — no Rust, C++ or shared file changed; the r1 stamp stands for them.

### 2026-11-29: re-review r2 (Opus 5.5, pipeline-reviewer): APPROVED_WITH_NOTES
**Perimeter.** `git show --stat 353a6211` = `socket.ts`, `cr5_client_stats.test.tsx` and this plan file. All three are
inside the finding's allowed list. `stats.ts` was allowed and not touched. Later commits hold only pipeline prompts and
handoffs.
**Checks.** Run once, one command at a time, on tree `ba42d067` (code = `353a6211`): `npx vitest run src/phone` 24 files,
293/293 · `npm run typecheck` clean · `cargo fmt --all -- --check` clean · `cargo clippy --workspace --all-targets -- -D
warnings` clean. No Rust or C++ file changed, so the r1 Rust and sidecar results stand.
**CR5-R1-F1: resolved as corrected.**
- **The fix.** A per-socket `opened` flag, set in `onopen` only when the socket is still current. `onclose` calls
  `stats.closed` only when the flag is set. A retry that never opened therefore neither replaces the pending drop nor
  adds an entry. The first close of an opened socket stays pending until the next open.
- **Paths checked by reading.**
  - Stop and revoke return before the flag is read, as before.
  - A drop while the screen is hidden is still recorded, and is reported after the reconnect when the screen comes back.
  - A stale socket never sets the flag.
  - A first connect that fails before any open records nothing. This matches the correction ("only a socket that had
    opened").
- **The test.** `cr5_c7b_a_retry_that_never_opened_keeps_the_drop_and_adds_no_entry` sits at the `FakeSocket.sent`
  boundary.
  - Timings: drop at +12 000; retry after 500 ms, dropped with 1006 at +15 500; next retry after 1 000 ms, at +16 500;
    accepted at +17 000.
  - Expected: `[{4408, '', 5000}]`, by exact `toEqual`. A wrong code, a wrong `down_ms` or an extra entry each fails it.
  - Red baseline 1006/1500 (this matches the r1 probe).
**Seen in passing.** Nothing new. **Triage.** No blocking item remains: no MUST, nothing dropped. **Notes.** Unchanged
from r1, in `backlog_corrections/CR5_live_measurements.md`. **Probes.** None. No file was touched outside this entry,
the Tracker line, the narrative and the r2 handoff.
