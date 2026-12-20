---
phase: SC10_plates_on_phone
title: The wide plate on the phone — the set's wide plate in the session's menu (the item drawer), Take wide plate and Retake wide plate, "Next shot is the wide plate…" and Cancel (amended N14; was per-shot plates)
difficulty: normal
projection: no
implementer: fable
depends_on: [SC9_cleanup_in_editor_and_shooting]
---
# SC10 — Plates on the phone (book `10L` §What the photographer gets 1, §Design "Shooting view (Mac and phone)", SR17; `10M` MC-SR7 §1, §5, MC-SR8 §4; amended N14)

**Tracker:** NOT_STARTED

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of
`plans/SC9_cleanup_in_editor_and_shooting.md` reads APPROVED.)

## Goal
The phone's session menu shows the set's wide plate and arms it, with the same words as the Mac.
**Amended by N14 (owner, 2026-12-20; 10L SR17, R53):** this phase was "plates on the phone" per template shot (a chip per
shot, "Camera moved since the plate" in the dock). There is no plate per shot in the first build, so the phase shrinks
to the wide plate on the phone. The file name and the phase id stay (`SC10_plates_on_phone`), so `phases_native.txt`,
the tracker and SC12's `depends_on` are unchanged.
**Not here:** any other clean-up control on the phone (the editor's controls are the Mac's); the outside region in the
phone's reframe editor (SC12); anything per template shot.

## Read first
`docs/process/flow.md` §4, §6 · `master_plan_native.md` §3 (read guard: `PHONE_CLASSES`), §4.8, §6 · book `10L` SR17,
§Design · book `10M` MC-SR7 §1, §5, MC-SR8 §4 · book `11` E14 rule 7 (one query client per phone) ·
`apps/desktop/src/phone/{api.ts, query.ts, socket.ts, sync.ts, state.ts, phone.css}`,
`apps/desktop/src/phone/components/{ItemDrawer.tsx, TemplateLayer.tsx}` (the item drawer behind the menu button is the
session's menu on the phone), `crates/integrations/src/phone/studio.rs` (SC1's routes),
`apps/desktop/src/features/workspace/WidePlateLine.tsx` (SC9, the Mac's words).

## Files expected to change
`apps/desktop/src/phone/components/{WidePlateRow.tsx (new), ItemDrawer.tsx}`,
`apps/desktop/src/phone/{api.ts, query.ts, sync.ts, state.ts, phone.css}`, tests
`apps/desktop/src/phone/__tests__/{sc10_wide_plate_row.test.tsx, sc10_wide_plate_arm.test.tsx}` (new),
`docs/guide/02_architecture.md`.

## Core mechanisms (the only functions that may have unit tests)
None.

## Tasks (in order)
1. The feed carries `wide_plate: {state, taken_at, armed}` (SC1); the phone's types and its kept data read it. A phone
   talking to a Mac whose `hello.features` lacks `"plates"` shows nothing of this.
2. `WidePlateRow` in the item drawer (the session's menu on the phone), for a native session: `present` → "Wide plate ·
   <time>" with **Retake wide plate**; `missing` → "No wide plate yet" with **Take wide plate**.
3. Arming: the button calls `plateArm(sessionId)`; while armed the row reads "Next shot is the wide plate…" and the
   button is **Cancel** (`plateCancel`); the state arrives through the feed (the socket's change notice re-reads the
   feed), never by guessing locally.
4. No chip, line or button per template shot, and none in the dock (N14).
5. A non-native session shows no wide-plate row.
6. Guide.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| SC10·C1 | `WidePlateRow` (DOM), one test per state | `present` (09:12), `missing` | "Wide plate · 09:12" with Retake wide plate; "No wide plate yet" with Take wide plate | MC-SR7 §5, MC-SR8 §4 (N14), 10L SR17 |
| SC10·C2(a) | the item drawer (DOM) + the mocked `api.ts` | Retake wide plate tapped | one `plateArm(sessionId)`; no local change until the feed says `armed` | MC-SR7 §1 |
| SC10·C2(b) | same | the feed then reports `wide_plate.armed = true` | the row reads "Next shot is the wide plate…" and the button is Cancel; tapping it calls `plateCancel()` once | MC-SR7 §1, 10L SR17 |
| SC10·C2(c) | same | the feed reports the arm ended and the wide plate `present` with a new time | the row reads "Wide plate · <new time>"; the shot count and current shot shown by the phone are unchanged by the plate exposure | MC-SR7 §3, M-SR8 |
| SC10·C3(a) | the shot list and the dock (DOM) | a native session with template shots, the wide plate missing, present and armed | no plate chip, plate line or plate button on any shot or in the dock | 10L SR9 (withdrawn N14), SR17 |
| SC10·C4(a) | the item drawer | `hello.features` without `"plates"`; a Capture One session | no wide-plate row in either case; no plate call is made | master plan §4.8, MC-SR11 §1 |
| SC10·C5(a) | the phone's read guard test (unchanged) | `plateArm`, `plateCancel` | pass as ACTION | E14 rule 7 |
| SC10·C5(b) | `sync.ts` (the socket's change notice) | a studio change notice from the Mac | the feed is re-read once (the row follows the Mac's Retake wide plate too) | E14 rule 7 |

## Delegated choices (decide the smallest option; record under Assumptions)
- Where the row sits in the item drawer (after the session actions, before Guides, unless the layout says otherwise)
  and its colours (tokens of `phone.css`).

## Manual try-out (owner; about 3 minutes; the phone paired as usual)
1. Open the native session on the phone and open its menu (the item drawer). It shows the wide plate line.
2. Tap **Retake wide plate**: it reads "Next shot is the wide plate…". The Mac shows the same.
3. Zoom out, empty the set, shoot once: the line becomes "Wide plate · <time>"; the shot counter did not move.
4. Tap **Retake wide plate**, then **Cancel**: nothing is armed; the next shot is a normal photo.
5. The shot list shows no plate chips.

## Guide files
`docs/guide/02_architecture.md` (§Studio clean-up: the phone's wide plate row comes from the feed).

## Notes
- Phone wording follows the Mac's (SC9: "Take wide plate", "Retake wide plate", "Next shot is the wide plate…").
- N14 (2026-12-20): before N14 this phase had 5 criteria (8 rows) for per-shot chips, arming per shot and the dock's
  "Camera moved since the plate". Now 5 criteria (8 rows) for the wide plate. That the item drawer is the phone's
  "session three-dot menu" is a planning reading of 10L SR17 (the phone has no other session menu).
- Per-shot chips are anticipated with per-shot plates (10L SR17), not built.

## Review log
