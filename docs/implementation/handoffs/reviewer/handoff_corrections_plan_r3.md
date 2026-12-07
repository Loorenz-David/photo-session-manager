---
plan: corrections
role: plan
round: 3
state: DONE
date: 2026-11-29
actor: pipeline-planner (Claude Opus 5.5)
---
# Handoff — corrections track, plan round 3: milestone CR5 (changelog D22)

**Summary.** Gate passed: the intention map reads **RATIFIED** (2026-10-24); D22 is recorded in `16_changelog.md`
(owner 2026-11-29). Planned one milestone, `CR5_live_measurements`: 2 units, 9 criteria, 29 rows (U1 7 criteria / 25
rows; U2 2 / 4; counted with `grep` on `^| CR5·C<k>(<row>)`). `depends_on: [CR4_photo_numbers_and_paid_cost]` (CR4's
Tracker line reads APPROVED), `difficulty: medium`, `projection: no`, implementer Claude (`PSM_IMPLEMENTER=claude`, no
`implementer:` key). Code and book untouched; nothing committed.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner. D22 settles both points; the rest are planning choices, listed under "Choices made" below and
in master plan §8.

## Files written (full write perimeter)
| File | Change |
|---|---|
| `docs/implementation/plans/CR5_live_measurements.md` | new: the milestone plan (format of CR4: frontmatter, Tracker line `NOT_STARTED`, units table, Read first, what planning found, shared fixtures, criteria tables with trace cells, core mechanisms, delegated choices, notes, unit test commands, guide files, closing gate, review mode, manual try-out = the real work session, empty Review log) |
| `docs/implementation/master_plan_corrections.md` | v3: header note; §1 goal + the "Not in this track" exception for CR5; §2 rows (D22, LM/NH, the plan); §3 CR5 delta (implementer Claude; projection off and why, with the grounded external shapes; own-process log capture; sidecar stub vs `--sdk`); §4.4 CR5 test stems; new §4.6 CR5 names (sidecar `LiveStats`, `link.rs`, `client_stats.rs`, infra `Interface`/`interfaces`/`wifi_reading`, testkit `FakeLink`, phone `stats.ts`, removed hint names, every log line); §5 new **LM0–LM8 + Invariant LM** and **NH1**; §6 CR5 texts; §7 tracker; §8 four v3 points (incl. other tracks' stale rows); §9 three environment rows; §10 CR5 row, totals (5 milestones, 15 units, 53 criteria, 200 rows), sequencing |
| `docs/implementation/phases_corrections.txt` | header comment (CR5 line) + `CR5_live_measurements` appended |
| `docs/implementation/handoffs/reviewer/handoff_corrections_plan_r3.md` | this file |

No code, no book chapter or evidence file, no other track's file, no tracker row of another phase, no archgraph state
(none in this repo). The owner's log was read in place (`~/Downloads/logs 2/psm.2026-11-29.log`), never copied. One
scratch file outside the repo: `/tmp/cr5probe/wlan.swift` (a CoreWLAN probe I could not run here; not part of any
artifact).

## The milestone in plain words
**U1 — the measurements.** Every 10 seconds, while live view runs or a phone is connected, the Mac's log gets one short
line per hop: (1) the camera helper's pulls: how many, how many new frames, repeats, "not updated", empty and failed
pulls with their SDK codes, pull time average and max, JPEG size average and max, gaps in the camera's frame numbers;
plus one last line for the partial window whenever live view stops, so the seconds before a drop are kept; and a line
when the picture size changes; (2) `live.source` says which Mac interface reaches the camera (`usb`, `en0`…); (3) the
Mac's own link: Wi-Fi interface, signal, noise, transmit rate, channel, band and width (from CoreWLAN, no admin, no
prompt; whatever macOS refuses shows as `-`) and which cable link is up; (4) per phone: frames sent and skipped, bytes,
send time, ping round trip (the existing pings now carry a number), rejected messages; opening says which interface
reaches the phone; every close says the reason, how long the Mac had heard nothing, and the socket's lifetime totals;
(5) the phone itself sends a small `client_stats` text every 10 s (frames received and drawn, gap between drawn
frames, decode and draw time, time hidden, each reconnect with its close code and time disconnected, connection type
when the browser offers it). The Mac validates it strictly (11 rules, ≤ 2 048 bytes), logs it as one line, and counts
anything else without logging it. The guide gets a row per line and a recipe, "How to read a drop". Nothing in the
live picture's behaviour changes.
**U2 — no help texts.** The phone's live screen loses its hint line in every state, and the photo drawer loses
"Hold to view template…". "Camera busy / not connected / Live unavailable" still shows, only while it lasts, in an
overlay that takes none of the picture's space. Swipe feedback and other gesture or state labels stay.
**The owner can try:** the plan's Manual try-out: a real work session on the work Mac (at least half an hour; if
possible 15 min with one phone only and 15 min with the Mac on Ethernet), noting the times of each problem, then
bringing back that day's log file.

## What planning found beyond the prompt (verified in code and evidence)
1. **What a repeat costs (D22 asked; the answer is recorded in the plan and master plan §8).** In the lab's unpaced
   Wi-Fi run (`Camera-Connection-Tests/results/20261125T095612Z_07-A-wifi`), 23 894 repeats and 1 235 frames in 60 s
   all returned in ≤ 1 ms (`pull_ms_avg=0 pull_ms_max=1` each second), with every camera frame still arriving. At
   40 KB that would be ~16 MB/s over the air, more than the camera's Wi-Fi carries (Auto FTP 12–13 MB/s). So the SDK
   buffers the stream and a pull is a local copy: **a repeat costs no air time**, only a ~0.1 ms copy. The app's ~2.5
   repeats per frame do not explain the fps drop. CR5's `pull_ms_*` confirms this in the real session. No pacing change.
2. **The sidecar already measured pull time and dropped it** (`LiveViewFrame.pull_ms`, whole ms, unused). FC2's
   promised pull-error log was never written: the owner's log shows only `errors=2/3`. The window before a stop was
   lost (`liveview.stopped` carries totals only). Hence the `final` line and per-code counts, with pull time in µs.
3. **New sidecar fields need no adapter change.** Every parsed line is logged generically (`client.rs:94–111`), and
   the parser ignores unread fields and logs unknown events. An **older helper** still parses: row C2(c) guards the
   work-Mac risk of a stale sidecar binary.
4. **Ping round trip at zero cost.** Pongs reach our reader in the installed axum 0.8.9 (`ws.rs:829–834`) and are
   ignored today (`phone/ws.rs:394–407`). A tungstenite peer and browsers echo the payload. LM4 numbers the pings.
5. **The phone server logs from its own thread and runtime.** A thread-scoped capture misses those lines, so CR5's log
   rows run in `in_own_process` with a process-wide subscriber (p53 precedent). Stated in the plan and §3, so the
   implementer does not discover it by a red test.
6. **The 10 s report period is hard-coded** (`ws.rs:424`). It becomes `PhoneTimings.report` with default 10 s, so tests
   can shorten it and production stays the same. Four `PhoneTimings` literals in tests gain the field (listed).
7. **Mac Wi-Fi source.** CoreWLAN is the cheapest source that needs no admin rights. Only SSID and BSSID need Location,
   and CR5 never reads them. The `airport` tool was removed in macOS 14.4, `wdutil` needs sudo, and `system_profiler`
   takes 1–2 s. **No new crate**: `objc2` 0.6.5 is already in the lock. **Not probed live:** this session could not run
   a Swift or Rust probe. U1 task 0 checks it on this Mac; an absent value is `-` (rows C3(b), C3(c)).
8. **Interfaces without addresses.** Phones' peer addresses are already available (connect info), and the camera's
   Wi-Fi address is already in the log and on the runtime. CR5 logs only the interface name (`via=`).
9. **Hints.** The live hint is an overlay over the bottom of the picture (`Stage.tsx:249–251`). The drawer hint is at
   `PhotoDrawer.tsx:40`. Two earlier tests assert the drawer hint and change (`lv3_c21a`, `lv9_c12a`). The swipe
   feedback is shown only while a finger moves, so it stays (NH1).

## Choices made (smallest option; the narrative states them)
- The swipe feedback in the Preview stays, as do the TEMPLATE pill and overlay readout during a hold, the mode pill,
  the AF LOCKED chip, the exposure readout and the split pills. They are feedback or state, not standing help.
- `live.link` is written only while live view runs or a phone is connected, so it costs nothing otherwise. It is
  written by the phone server, so with the server off there is no link line.
- `client_stats` counts as "heard" like any message (PH5 as written), so no close rule changes.
- The phone keeps at most the last 8 reconnects per report. It replaces unsafe characters of a close reason with `_`.
- The extended `live.viewer` keeps its `_10s` names and order, so old greps still work. The demand line is unchanged.
- The noisy existing `props.read` line (every second) is left as it is. Out of scope.

## For the orchestrator
- Launch: `PSM_IMPLEMENTER=claude tools/pipeline/run_phase.sh phase CR5_live_measurements` (CR4 APPROVED, verified).
- After approval: the work-Mac build **must** rebuild the camera helper with `tools/sidecar/build.sh --sdk
  …/CrSDK_v2.02.00_Mac` before `npm run tauri -- build` (the worktree's helper is a stub after the closing gate's
  `--stub --test`). Otherwise the owner gets no live view and no camera lines.
- Stale rows in another track's documents, to fold (master plan §8): `master_plan_live.md` §4.6 (log lines), §5 PH5
  (`client_stats`, numbered pings), §6 line 784 (the drawer's hold hint). The book needs no fold: D22 already says it.
- Counts: CR5 has 9 criteria and 29 rows. Track totals: 5 milestones, 15 units, 53 criteria, 200 rows (grep over the
  five plan files: 37 + 53 + 59 + 22 + 29).
