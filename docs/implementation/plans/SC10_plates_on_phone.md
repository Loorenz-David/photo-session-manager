---
phase: SC10_plates_on_phone
title: Plates on the phone — each shot's plate state, Take clean plate and Retake plate, "Next shot is the plate…", and "Camera moved since the plate"
difficulty: normal
projection: no
implementer: fable
depends_on: [SC9_cleanup_in_editor_and_shooting]
---
# SC10 — Plates on the phone (book `10L` §What the photographer gets 1, §Design "Shooting view (Mac and phone)"; `10M` MC-SR7 §1, MC-SR8 §4)

**Tracker:** NOT_STARTED

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of
`plans/SC9_cleanup_in_editor_and_shooting.md` reads APPROVED.)

## Goal
The phone's shooting view shows each shot's plate state and arms a plate, with the same words as the Mac.
**Not here:** any other clean-up control on the phone (the editor's controls are the Mac's); the outside region in the
phone's reframe editor (SC12).

## Read first
`docs/process/flow.md` §4, §6 · `master_plan_native.md` §3 (read guard: `PHONE_CLASSES`), §4.8 · book `10L` §Design ·
**`docs/intention/evidence/design/10L_plates.dc.html`** (the phone column) · book `10M` MC-SR7 §1, MC-SR8 §4 · book `11`
E14 rule 7 (one query client per phone) · `apps/desktop/src/phone/{api.ts, query.ts, socket.ts, sync.ts, state.ts,
phone.css}`, `apps/desktop/src/phone/components/{TemplateLayer.tsx, Dock.tsx, Toast.tsx}`,
`crates/integrations/src/phone/studio.rs` (SC1's routes).

## Files expected to change
`apps/desktop/src/phone/components/{PlateChip.tsx (new), TemplateLayer.tsx, Dock.tsx}`,
`apps/desktop/src/phone/{api.ts, query.ts, sync.ts, state.ts, phone.css}`, tests
`apps/desktop/src/phone/__tests__/{sc10_plate_chip.test.tsx, sc10_plate_arm.test.tsx}` (new),
`docs/guide/02_architecture.md`.

## Core mechanisms (the only functions that may have unit tests)
None.

## Tasks (in order)
1. The feed's shots carry `plate: {state, taken_at, armed}` (SC1, SC2); the phone's types and its kept data read it.
   A phone talking to a Mac whose `hello.features` lacks `"plates"` shows nothing of this.
2. `PlateChip` on each shot of the phone's shot list: `present` → "Plate · <time>"; `missing` → "No plate yet";
   `stale` → "Camera moved since the plate"; `unchecked` → "Plate not checked"; with the button **Take clean plate**
   (missing, stale) or **Retake plate** (present, unchecked).
3. Arming: the button calls `plateArm(sessionId, shotKey)`; while the shot is armed its chip reads "Next shot is the
   plate…" and the button is **Cancel** (`plateCancel`); the state arrives through the feed (the socket's change
   notice re-reads the feed), never by guessing locally.
4. When the current shot's plate is `stale`, the dock shows one line "Camera moved since the plate" with **Take clean
   plate** (the design's phone board).
5. A non-native session shows no plate chips.
6. Guide.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| SC10·C1 | `PlateChip` (DOM), one test per state | `present` (09:12), `missing`, `stale`, `unchecked` | the four texts of task 2 with their buttons | MC-SR8 §4, 10L §Design |
| SC10·C2(a) | the shot list (DOM) + the mocked `api.ts` | Take clean plate tapped on Front | one `plateArm(sessionId, shotKey)`; no local change until the feed says `armed` | MC-SR7 §1 |
| SC10·C2(b) | same | the feed then reports Front `armed = true` | the chip reads "Next shot is the plate…" and the button is Cancel; tapping it calls `plateCancel()` once | MC-SR7 §1, 10L §Design |
| SC10·C2(c) | same | the feed reports the arm ended and the plate `present` | the chip reads "Plate · <time>"; the shot count and current shot shown by the phone are unchanged by the plate exposure | MC-SR7 §3, M-SR8 |
| SC10·C3(a) | `Dock` (DOM) | the current shot's plate `stale` | the line "Camera moved since the plate" with Take clean plate; with `present` the line is absent | 10L §Design, 10L SR9 |
| SC10·C4(a) | the shot list | `hello.features` without `"plates"`; a Capture One session | no chip in either case; no plate call is made | master plan §4.8, MC-SR11 §1 |
| SC10·C5(a) | the phone's read guard test (unchanged) | `plateArm`, `plateCancel` | pass as ACTION | E14 rule 7 |
| SC10·C5(b) | `sync.ts` (the socket's change notice) | a studio change notice from the Mac | the feed is re-read once (the chips follow the Mac's Take clean plate too) | E14 rule 7 |

## Delegated choices (decide the smallest option; record under Assumptions)
- Where the chip sits in a shot's row and its colours (tokens of `phone.css`).
- Whether the wide plate can be armed from the phone (no: the Mac's row is enough; record it).

## Manual try-out (owner; about 5 minutes; the phone paired as usual)
1. Open the native session on the phone. Each shot shows its plate line.
2. On a shot without a plate tap **Take clean plate**: it reads "Next shot is the plate…". The Mac shows the same.
3. Shoot once with the set empty: the line becomes "Plate · <time>"; the shot counter did not move.
4. Tap **Retake plate**, then **Cancel**: nothing is armed; the next shot is a normal photo.
5. Move the tripod a little and shoot a piece: the dock reads "Camera moved since the plate" with **Take clean plate**.

## Guide files
`docs/guide/02_architecture.md` (§Studio clean-up: the phone's plate chips come from the feed).

## Notes
- Phone wording follows the design board's phone column; the Mac's stale row reads "Camera moved: take a new plate"
  (SC9).

## Review log
