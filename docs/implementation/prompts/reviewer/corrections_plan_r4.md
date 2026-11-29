---
plan: corrections
role: plan
round: 4
date: 2026-11-29
---
# Plan one more milestone of the corrections track: CR6 — the right shot, a visible loading sweep, a smoother live picture (book changelog D23)

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-corrections` (git worktree, branch
`feature/corrections`; never touch the `main` checkout, `STATUS.md` or other tracks' files).

## Context
CR1–CR5 are APPROVED (`docs/implementation/STATUS_corrections.md`). The owner ran a measured real work session with the
CR5 build on the work Mac. Book changelog **D23** (`docs/intention/book/16_changelog.md`; read D19–D23) records what
it showed and what is decided. Authorities: `docs/intention/book/10J_live_preview.md` (MC-LV3, M-LV4: an exposure
lands in the shot current when the camera fired), `10E` (exposures, deliveries), `docs/implementation/master_plan_live.md`
(CS5/CS6 current shot, PH timings, LatestSlot, PH6a placeholder), this track's `master_plan_corrections.md` (LM
contract, §3 Perimeter rule). Process: `docs/process/flow.md` §10, §4, §7A. Guide `05_working.md` log table and "How
to read a drop".

Log (UTC; session 12:33:45Z–12:49:08Z, lines 7170–9794): `/Users/davidloorenz/Downloads/psm.2026-11-29.log`
(outside the repo; never copy it in).

## What two investigations found (verify each before writing rows)
**(1) Photo in the wrong shot — root cause.** The shutter is bound right (`current_shot.bound exposure=2303
container=57` at 12:38:08.527, then `set container=58 by=advance`), but `bind_exposure`
(`crates/core/src/services/current_shot.rs:377` untemplated, `:389` templated) calls `tx.match_late_exposure` for
**every** exposure. `match_late_exposure` (`crates/infra/src/sqlite/store.rs:943–981`, same SQL in the non-tx copy
near `:3404`) takes the oldest done, non-duplicate delivery with `exposure_id IS NULL` filed within
`FIFO_WINDOW_MS` (300 s) before `exposed_at`, from **any session**, marks the exposure `received` and overwrites its
`session_id` with the delivery's (NULL here). It claimed DSC07578/79, filed at 12:35:34 while the SDK was
disconnected and no session was open. The shutter's own file DSC07580 then found no `Expecting` exposure
(`camera_ledger.rs:201`, `capture_ledger.rs:117–137`), was not held (`hold_times`, `store.rs:916`, needs
`e.session_id = session`), and `template_placement.rs:59–66` fell to `bind_arrival` (`current_shot.rs:430–468`) = the
shot current at arrival (58). Each later shutter took the previous unmatched file (2304←DSC07579, 2305←DSC07580, …): a
chain where every arrival logged `bound exposure=none`. Predicted by the P57 reviewer (`docs/implementation/backlog.md`,
"late-exposure match runs on every exposure"). Intended: MC-LV3/M-LV4 and CS5/CS6 (the late match only for "the file
came first", e.g. F20: a camera-initiated exposure reported ~12 s after its file). Smallest fix proposed: same session
only (and never overwrite the exposure's session), a short "late report" window (~15 s, from the F16/F20 evidence) instead
of the 300 s FIFO window, and never claim a file filed before the shutter's own capture request when the exposure has a
`capture_id`; log `ledger.late_match exposure= delivery= age_ms=`. Test rows proposed (put beside LV2·C7(b) in
`crates/testkit/tests/suite/lv2_current_shot.rs`): R1 this log's shape (stray from no session 154 s earlier → photo in
A, own delivery matched, stray stays unmatched, one advance, no `exposure=none`); R2 shot changed on the phone before
the file arrives → photo in A; R3 the chain (two strays, three shutters with shot changes); R4 same-session stray 60 s
old not claimed; R5 stray filed 3 s before an SDK capture with a `capture_id` not claimed; R6 F20 kept (existing LV2·C7(b),
P57 C3(a) green); R7 burst of three, files out of order; R8 a file that never comes (not-received notice; where the next
file lands); R9 retake with a stray present. Also mind the remaining FIFO risk (an `Expecting` exposure whose file never
comes is the oldest candidate for the next file).

**(2) Loading sweep.** `apps/desktop/src/phone/components/PhotoImage.tsx`: the placeholder `.ph-photo-wait` (quiet 10 %
band, `phone.css` ~:180–215, LV-D21 (1)) shows only while `image.preview` is null or after a failed load; while the
`<img>` is downloading (often seconds on the shared Wi-Fi) nothing shows. Dock waiting tiles (`state.ts` `isWaiting`,
`Dock.tsx`), the photo drawer and the Preview screen all use it. D23 (2): a clearly visible, modern gradient sweep on
every photo container from the shutter until the picture is drawn (keep it until `onLoad`), the same in every place;
a picture that gave up stays still (as today).

**(3) The live picture.** Measured: camera ≈ 19.3 fps with no FTP upload, ≈ 14.1 during one (lowest 8.8); each RAW
≈ 49.6 MB at 62–100 Mbit/s over the camera's Wi-Fi; Mac Wi-Fi strong (RSSI −46…−57, 5 GHz ch 44, tx ≥ 576 Mbit/s);
Mac → phone sent 11 050 frames, skipped 54; phone rx ≈ drawn, draw 15–18 ms; 84–120 KB per 1024×680 frame (12–21
Mbit/s per phone); in 29 of 63 phone windows the longest gap between drawn frames was ≥ 400 ms (median 265 ms without
an upload, 483 ms with one; e.g. 12:37:17 a 1 558 ms gap with camera 20.7 fps, no skips). One drop: page hidden 12:40:54 →
idle close 12:41:32 → reconnect 12:42:21 (6.6 s down reported). Not measured: frame age (latency). **Helper bug:**
`native/camera-sidecar/src/live_runner.cpp:46` `for (const auto& kv:stats.window(now,final).items())` iterates a
reference into a destroyed temporary (C++17, `CMakeLists.txt:20`; `json_log.hpp:43` `items()` returns a reference), so
every LM1 field and the `final` window (`:165`) are lost; tests only call `LiveStats::window()` directly
(`tests/test_liveview.cpp:125–152`). The refresh of the installed helper copy is sound (`runtime.rs:722–737`,
`sony.rs:205–226`) but silent; `bundled_for → None` skips it silently.
D23 (3) asks for: steady pacing on the phone instead of bursts (a small playout buffer in `LiveCanvas`/`socket.ts`
that shows frames at an even rate; bounded added delay — state the bound, e.g. ≤ 150 ms, and that it never grows; the
latest frame still wins when the phone falls behind; hold/lock/focus taps keep acting on what is shown), an immediate
reconnect when the page becomes visible again (`socket.ts` visibility + PH7 delays), the helper's summary fixed with a
test through `emit_stats`, a log line when the helper copy is refreshed or current (short hash) and a build id in
`sdk.init`, and the frame's age at draw measured (Mac stamps each frame; the phone reports age using the ping clock
offset; one summary field in `client_stats`, LM-style). **Not in CR6** (camera-side; owner's word or a measured gain
first): RAW size/compression, lowering the pull rate during uploads, re-encoding frames for phones.

## Constraints
- **One milestone**, id `CR6_right_shot_and_smooth_live`, `depends_on: [CR5_live_measurements]`, `difficulty: high`,
  projection off, three units in this order: U1 the right shot (correctness first), U2 the loading sweep, U3 the live
  picture; ≤ 8 criteria each. Implementer: Claude (`PSM_IMPLEMENTER=claude`).
- Behaviour tests at boundaries with the existing fakes (testkit suite, fake sidecar, the phone server's test client,
  vitest for the phone, the sidecar's ctest in stub mode); no camera, phone or network in the suite. The work-Mac app is
  built by the orchestrator with `tools/sidecar/build.sh --sdk`.
- Format as `plans/CR5_live_measurements.md`. Manual try-out in owner words: a real work session, wireless, moving to
  the next shot right after each shutter; what to look for; the log to bring back.
- Guide updates (flow §7A): `02_architecture.md` (current shot matching, phone playout), `05_working.md` (new lines,
  the recipe), `04_change_impact.md` if a coupling changes; amend master plan contracts (CS-related note for this
  track, LM additions, a short contract for the playout buffer).

## Write
- `docs/implementation/plans/CR6_right_shot_and_smooth_live.md`; append it to `docs/implementation/phases_corrections.txt`;
  amend `docs/implementation/master_plan_corrections.md` (names, contracts, tracker, sequencing).
- Handoff `docs/implementation/handoffs/reviewer/handoff_corrections_plan_r4.md` (as r3), the milestone in plain words,
  `⚠ OWNER DECISIONS REQUIRED (n)` only for a real gap.
Commit nothing. Change no code. Do not edit the book.
