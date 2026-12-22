---
plan: SC12_beyond_the_edge_editors
role: implement
round: 1
state: DONE
date: 2026-12-22
actor: codex (Claude Opus 5.5, `implementer: opus`)
---
# SC12 — Beyond the edge in the editors: implement r1

Gate: intention RATIFIED; `SC10_plates_on_phone` and `SC11_beyond_the_edge` Tracker lines read APPROVED; SC12 was
NOT_STARTED. Passed.

## What was built
- **Framing past the photo's edge, on the Mac and on the phone.** On a photo whose shot allows it (the allowance SC11
  computes and sends), dragging, wheel-panning, zooming, pinching, resizing with the handles and straightening in the
  Mac's Compose editor, and one- and two-finger moves, zoom and twist in the phone's Reframe editor, may take the
  framing past the photo's edge by that side's allowance; at the allowance's end the move stops. The editors never send
  a framing the Mac would refuse.
- **The allowed region is drawn.** Beside each side that has room, a hatched light band moves with the photo, sized as
  that side's fraction of the picture; the widest band carries the caption "Continued from the set". The part of a band
  inside the frame shows as any framed area (under the frame's outline, not dimmed). At zero allowance nothing is drawn
  and the stage markup is unchanged.
- **Snapping.** The photo's own edge stays a snap line: a slow drag across it snaps to the edge, and leaves it only once
  the usual snap distance (6 px) is exceeded.
- **A framing that lost its room** (`needs_review`, reason `frame`) opens with the stored framing re-fitted inside the
  current allowance (inside the photo when there is none), with the existing review notice; Return (Mac) or Done
  (phone) saves it.
- **Composed pictures** (grid tile, stage picture) show a rect's outside part as a band in the neutral set colour; the
  Split and output previews and the phone's composed photo show it through a neutral background. The real continuation
  is only in the rendered output and its cleaned preview (SC11).
- Zero allowance: every function takes exactly the old path; all existing compose, workspace and phone tests pass
  unchanged.

## Tests → criterion rows
| Row | Test (file › name) | Assertion shape |
|---|---|---|
| SC12·C1(a) | `features/compose/__tests__/sc12_geometry_allowance.test.ts` › "SC12·C1(a) …" (one case per validate row, 20 rows: 13 without and 7 with an allowance, plus "the file has rows with an allowance and rows without" and "refit inside a smaller allowance") | per row: `validate` = the file's answer; `clampRect` (the drag/pan clamp) leaves an accepted rect exactly as it is and moves a position-refused one so that no position answer remains; `refit` (reframe) with the allowance gives an accepted framing for accepted and position-refused rows; a smaller allowance re-fits −0.2 to −0.1 exactly, none to 0 |
| SC12·C1(b) | `phone/__tests__/sc12_phone_allowance.test.tsx` › "SC12·C1(b) …" (one case per validate row, plus "the rows with an allowance were reached or held as the file says") | per row: a phone pan (`reframe.ts` `panWithin`) from a valid start to the row's rect ends on it exactly when the file accepts and stops short on an accepted framing when it refuses; the named allowance rows land in the expected list |
| SC12·C2(a) | `sc12_outside_region.test.tsx` › "SC12·C2(a) …" | exactly one band, `data-side=left`, child of `.compose-image`, `width: 30%`, `right: 100%`, `height: 100%`; caption text "Continued from the set" once; one image |
| SC12·C2(b) | `sc12_outside_region.test.tsx` › "SC12·C2(b) …" | no band; the stage's markup with explicit zero allowance equals the markup with no allowance field (React `useId` ids normalised) |
| SC12·C3(a) | `sc12_geometry_allowance.test.ts` › "SC12·C3(a) …" | machine through PointerDown/Move/Up: one Save at x −0.2 (y, w, h unchanged); the drag to −0.4 sends one Save at x −0.3 that `validate` accepts with the allowance |
| SC12·C3(b) | `sc12_geometry_allowance.test.ts` › "SC12·C3(b) …" | live x = 0 with guide `start` at +0.6 and −0.6 snap distances; at −1.5 snap distances live x = that value, guide null; the release saves it |
| SC12·C3(c) | `sc12_geometry_allowance.test.ts` › "SC12·C3(c) …" | a trim of the `e` handle 1 000 px right with right allowance 0: saved x + w = 1.0, x 0.2; equal to the same trim with no allowance |
| SC12·C4(a) | `sc12_outside_region.test.tsx` › "SC12·C4(a) …" | through Compose: the frame review notice; the proposal = `refit(stored, reframe, frame)` = (0, 0.2, 0.5, 0.5); no save on entry; Return sends exactly one save with that rect, accepted by `validate` |
| SC12·C5(a) | `sc12_phone_allowance.test.tsx` › "SC12·C5(a) … saved at −0.2" and "SC12·C5(a) … held at −0.3" | band drawn (left, 30 %, caption); Done posts one `/photos/201/composition` with x −0.2 (9 decimals), y/w/h unchanged; the −0.4 pan posts x −0.3 (within 1e-12) |
| SC12·C5(b) | `sc12_phone_allowance.test.tsx` › "SC12·C5(b) …" plus the existing phone reframe suites (`lv10_*`, `cr25_reframe_made_on`, `ne17_phone_perspective`) green unchanged | no band; a pan to −0.2 posts x 0 exactly |
| SC12·C6(a) | `sc12_outside_region.test.tsx` › "SC12·C6(a) …" | `ComposedPicture` with rect (−0.2, 0, 1, 1): `.composed-frame` `left: 20%`; exactly one `.composed-outside`, left, child of the frame, `right: 100%`, `width: 20%`, `height: 100%` |

Every test in the three new files maps to a row above. The neutral colour itself is CSS (master plan §3 "layout is not a
criterion"): C6(a) asserts the band's place and size, not its paint.

## Assumptions
1. **"Phone `geometry.ts`" = `phone/reframe.ts`.** The phone's composition maths (the bounded moves) lives in
   `reframe.ts`, which uses the Mac's `validate`; `phone/geometry.ts` holds only viewport/tap maths. C1(b) is proven on
   `panWithin`; `phone/geometry.ts` is unchanged.
2. **The allowance belongs to the stored turn and flip** (the backend computes it that way; backlog SC11 r2 note 1). In
   both editors a framing turned or flipped away from the stored one gets zero allowance until the save's answer
   carries its own (`allowanceForValues`), and a turn or flip re-fits inside the photo. So the editors never send a
   framing the backend would refuse because of that Rust-side behaviour.
3. **Hatch and neutral colour:** local tokens `--compose-set-neutral` / `--ph-set-neutral` = `#f1f0ed` (the white set)
   and a 135° hairline hatch; captions on left/right bands run vertically.
4. **No frame-meter readout** of the reach (the smaller delegated option).
5. **"Widest band"** = the band with the largest fraction (its area is that fraction of the picture on any side); the
   first of left, right, top, bottom on a tie.
6. **Snapping needed no code change:** the photo's edges were already snap lines; the clamp no longer stopping at them is
   what makes C3(b) hold.
7. **Composed previews outside the editor's own files** (Split/output previews, the phone's composed photo) get the
   neutral colour as their box background (CSS only), not explicit bands: their components are not in the Files list.

## Deviations
- **Outside the Files list, one argument each** (Task 1 "straighten" and the controls' re-fit must use the allowance):
  `features/compose/CompositionSection.tsx`, `useComposeKeys.ts`, `ComposeMode.tsx` now call
  `refit(…, allowanceFor(state))`. Without them the straighten slider, the keys and Normal/Split would pull a framing
  past the edge back inside the photo.
- **Listed but unchanged:** `snapping.ts` (assumption 6), `phone/geometry.ts` (assumption 1).
- Still re-fitting with zero allowance (inside the photo), outside this phase's files: copy/paste of a framing
  (`useClipboardComposition`), Apply framing and the grid's Normal/Split toggle (`WorkspacePage`), the drawing's frame
  editor paste (`DrawingFrameEditor`). They never produce a refused save; they only do not reach past the edge.

## Files changed
Production: `apps/desktop/src/features/compose/{geometry.ts, refit.ts, machine.ts, ComposeStage.tsx, ComposedPicture.tsx,
composed.ts, compose.css, OutsideRegion.tsx (new), CompositionSection.tsx*, useComposeKeys.ts*, ComposeMode.tsx*}`,
`apps/desktop/src/phone/{reframe.ts, components/ReframeEditor.tsx, phone.css}` (* = deviation, one argument).
Tests (new): `apps/desktop/src/features/compose/__tests__/{sc12_geometry_allowance.test.ts, sc12_outside_region.test.tsx}`,
`apps/desktop/src/phone/__tests__/sc12_phone_allowance.test.tsx`.
Docs: `docs/guide/02_architecture.md` (§Studio clean-up: "The editors and the allowance (SC12)"),
`docs/implementation/plans/SC12_beyond_the_edge_editors.md` (Tracker line, Review log).
No Rust file, no binding, no other phase's file. No probe edits were made (no mutation regime, flow §4).

## Checkpoint SHA
`a244822b` — `CHECKPOINT (not approved): SC12 beyond the edge in both editors` (all files above; this handoff is left
for the runner to commit).

## Stamp
Closing gate for a screen phase that changes no Rust (master plan native §3), run once at the end, one after the other,
on the tree that became `a244822b`:
| Command (in `apps/desktop`) | Result |
|---|---|
| `npm run build` | ok (`tsc` clean, `vite build` built; the usual chunk-size warning) |
| `npm run typecheck` | clean |
| `npm test` | **386 files, 2 660 tests passed**, 0 failed |
While working: `npx vitest run src/features/compose src/phone src/features/workspace` (148 files / 1 142 tests green
before the new tests), and the three new files (25 + 4 + 24 = 53 tests). No cargo command was run (no Rust changed).

## Manual try-out
1. Settings › Shooting templates → a shot for big pieces → Clean-up → **Frame beyond the edge**: left and right 30 %.
2. Shoot a big piece on that shot in a native session (or use one already shot on it). Select it and press C (Compose).
3. Left and right of the picture a light hatched band shows how far the framing may go; the wider one says
   "Continued from the set". Drag the photo so the frame passes its left edge: near the edge the frame sticks to it for a
   moment (the snap), then goes on; it stops where the band ends. Handles and zoom stop there too.
4. Close the editor: the grid tile shows the outside part in a light neutral colour. Export: the file continues the white
   set past the photo's edge (SC11's render); the original picture is untouched.
5. Classify that photo as Condition: its tile asks to be re-framed. Open Compose: the framing comes back inside the photo
   with the review notice; Return saves it.
6. On the phone, open the same kind of photo → Photo details → Reframe: the same band, the same stop; Done saves.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
