---
plan: corrections
role: plan
round: 3
date: 2026-11-29
---
# Plan one more milestone of the corrections track: CR5 — measure the live picture end to end; no help texts over it (book changelog D22)

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-corrections` (git worktree, branch
`feature/corrections`; never touch the `main` checkout, `STATUS.md` or other tracks' files).

## Context
CR1–CR4 are APPROVED (`docs/implementation/STATUS_corrections.md`). The owner installed this branch on the work Mac
and used the phone in real work. Book changelog **D22** (`docs/intention/book/16_changelog.md`, read it whole) records
what happened and what is decided: **measure every hop of the live picture so the next real session shows where it
is lost; change nothing else in the live picture**; and **remove the standing help texts over the phone's live
preview**. Live preview authority: `docs/intention/book/10J_live_preview.md` and `docs/implementation/master_plan_live.md`
(the phone server, the hub, the latest-frame slot, PH timings). Process: `docs/process/flow.md` §10, §4, §7A; this
track's master plan `docs/implementation/master_plan_corrections.md` (its §3 Perimeter rule applies). Guide:
`docs/guide/02_architecture.md` (live view, phone server), `05_working.md` §Where the logs are (the log table: every new
line gets a row there).

## The owner's log of 29 Nov (evidence; read it)
`/Users/davidloorenz/Downloads/logs 2/psm.2026-11-29.log` (work Mac; outside the repo; never copy it into the repo).
What it shows, and what it cannot answer:
- Camera → Mac: `liveview.stats` every 10 s (`frames`, `repeats`, `errors`, `fps`) and the adapter's `live.source`
  line. ~20 fps at first, 7–12 from 10:00 while phones watched; `repeats` ≈ 2.5 × `frames`. At 09:19:46 and 10:16:57
  `sdk.on_warning name=NetworkErrorOccurred`, then errors, `sdk.on_disconnected 0x8207`, and discovery finds nothing
  (the owner switched the camera off and on around 09:50; after 10:17 it never returned in the log). **Unknown:** how
  long each pull takes, how many bytes each frame is, whether a "repeat" moves image bytes over the air or is the
  SDK's cheap "not updated" answer, what the Mac's Wi-Fi link looked like (signal, noise, rate, band) before each drop.
- Mac → phone (`crates/integrations/src/phone/ws.rs`): `live.viewer … sent_10s skipped_10s` and `phone.viewer opened|
  closed … reason=idle|closed|…`. Up to ~900 frames a minute skipped (a newer frame replaced one still waiting while a
  send was in progress); nine `idle` closes (nothing heard from the phone within `idle_close`); pairings 1 and 3
  watching at once. **Unknown:** bytes per frame and per second to each phone, how long each send took, the round trip
  of a ping, how long the Mac had not heard from a phone when it closed it.
- The phone (`apps/desktop/src/phone/socket.ts`, `LiveCanvas`): nothing is logged. **Unknown:** frames received and
  drawn, gaps between frames, decode/draw time, time hidden or in background, why and how long it was disconnected
  before reconnecting, the connection type where the browser offers it.

## What CR5 builds
**Unit 1 — the measurements** (summaries, never one line per frame; a fixed 10-second cadence while live view runs or
a viewer is open; integer or 1-decimal values; nothing personal, no address beyond what the log has today):
- Camera → Mac (sidecar `native/camera-sidecar/src/live_runner.cpp`, `live_view.cpp`, its pacer; and the adapter's
  `live.source`): per 10 s the pulls made, new frames, "not updated" answers, errors by SDK code, pull time average
  and max (ms), new-frame JPEG bytes average and max, the frame's pixel size when it changes. Every camera warning
  and error keeps its code (already) and the stats line just before a drop is not lost. Find out from the SDK and the
  lab evidence (`docs/intention/evidence/sony_camera_lab.md` §Live view) what a repeat costs and record the answer in
  the plan; no pacing change in CR5.
- The Mac's own network link: per 10 s while live view runs, the interface the camera and the phones are reached on
  and, for Wi-Fi, signal (RSSI), noise, transmit rate, channel and band (CoreWLAN or the cheapest reliable macOS
  source that needs no admin rights and no new permission prompt; a value macOS will not give is logged as absent,
  never guessed). Also whether the Mac has a wired link up.
- Mac → each phone (`ws.rs`): per viewer per 10 s frames sent, skipped, bytes sent, send time average and max, ping
  round trip average and max; on every close the reason plus ms since last heard and the frames/bytes sent in that
  socket's life.
- The phone: every 10 s while its socket is open, a small `client_stats` text message over the existing WebSocket
  (frames received, frames drawn, gap between drawn frames average and max, decode+draw ms average and max, ms hidden,
  reconnects since the last report with each close code/reason and ms disconnected, `navigator.connection` type and
  downlink when the browser offers them, else absent); the Mac validates it (bounded size, known fields, numbers in
  range; anything else is ignored and counted) and logs `phone.client_stats viewer= pairing= …`. A phone page from
  before this version sends nothing and nothing breaks.
- The guide's log table (`05_working.md`) gets a row per new line with what it means and the "how to read a drop"
  recipe (which lines to look at, in what order, to tell camera Wi-Fi from Mac Wi-Fi from phone Wi-Fi from the phone
  itself).
**Unit 2 — no help texts over the live preview** (`apps/desktop/src/phone/components/Stage.tsx` hint row and
`state.ts` `hintText`; `PhotoDrawer.tsx` `HOLD_HINT`): the standing hints go and give their space back to the
picture; a camera notice (`cameraNotice`) still shows, only while it lasts, without taking the picture's space when
there is none; decide whether the transient swipe feedback in `Preview.tsx` (shown only while a finger moves) stays
(D22 removes standing help texts, not gesture feedback: smallest reading = it stays; say so).

## Constraints
- **One milestone**, id `CR5_live_measurements`, `depends_on: [CR4_photo_numbers_and_paid_cost]`, `difficulty: medium`,
  projection off, two units, ≤ 8 criteria each. Implementer: Claude (`PSM_IMPLEMENTER=claude`). No behaviour change
  of the live picture (pacing, frame size, quality, timings, reconnect rules) — that waits for the measured session.
- The measurements must not themselves load the link or the camera: no extra camera calls (time and count the ones
  made), no per-frame log lines, the phone's report ≤ 1 small message per 10 s. Say how cheap each measure is.
- Behaviour tests at boundaries (flow §4) with the existing fakes (fake sidecar scripts, the phone server's test
  client, vitest for the phone); the suite never needs a camera, a phone or a network. The sidecar builds and tests in
  stub mode (`tools/sidecar/build.sh --stub --test`); note that the work-Mac app must be built with `--sdk`.
- Format: as `plans/CR4_photo_numbers_and_paid_cost.md`. Manual try-out in owner words = the real work session: what
  to do (normal work with the phone; if possible, a stretch with the work Mac on an Ethernet cable and a stretch with
  one phone only) and which file to bring back.

## Write
- `docs/implementation/plans/CR5_live_measurements.md`; append it to `docs/implementation/phases_corrections.txt`;
  amend `docs/implementation/master_plan_corrections.md` (names, a short contract **LM** for the measurement lines and
  the `client_stats` message, tracker, sequencing).
- Handoff `docs/implementation/handoffs/reviewer/handoff_corrections_plan_r3.md` (as r2), with the milestone in plain
  words and `⚠ OWNER DECISIONS REQUIRED (n)` only for a real gap.
Commit nothing. Change no code. Do not edit the book.
