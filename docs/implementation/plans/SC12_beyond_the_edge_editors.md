---
phase: SC12_beyond_the_edge_editors
title: Framing beyond the edge in both editors — the outside region drawn, handles and pans that stop at the allowance, and the needs-review state when the allowance is lost
difficulty: normal
projection: no
implementer: fable
depends_on: [SC10_plates_on_phone, SC11_beyond_the_edge]
---
# SC12 — Beyond the edge in the editors (book `10L` §What the photographer gets 5, MC-SR6b, §Owed 2; `10M` MC-SR13 §2, §4)

**Tracker:** NOT_STARTED

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker lines of
`plans/SC10_plates_on_phone.md` and `plans/SC11_beyond_the_edge.md` read APPROVED.)

## Goal
On shots that allow it, the Mac's editor and the phone's reframe editor let the framing reach past the photo's edge by
the photo's allowance and draw the outside region, so the owner sees what will be continued.
**Not here:** any change to the allowance's rules or the fill (SC11).

## Read first
`docs/process/flow.md` §4, §6 · `master_plan_native.md` §3 · book `10M` MC-SR13 §1–§2, §4 · book `10L` §What the
photographer gets 5, §Owed 2 ("the beyond-the-edge region in Compose (Mac and phone)") · book `10D` §What the
photographer sees, MC-27 · `crates/core/src/mechanisms/composition_cases.json` (SC11's rows) ·
`apps/desktop/src/features/compose/{geometry.ts, machine.ts, ComposeStage.tsx, ComposeFrame.tsx, Handles.tsx,
snapping.ts, refit.ts, FrameMeter.tsx, composed.ts, compose.css}`, `apps/desktop/src/phone/{geometry.ts, reframe.ts,
pinch.ts, components/ReframeEditor.tsx}`.

## Files expected to change
`apps/desktop/src/features/compose/{geometry.ts, machine.ts, ComposeStage.tsx, ComposeFrame.tsx, snapping.ts, refit.ts,
composed.ts, ComposedPicture.tsx, compose.css}`, `apps/desktop/src/features/compose/OutsideRegion.tsx` (new),
`apps/desktop/src/phone/{geometry.ts, reframe.ts, components/ReframeEditor.tsx, phone.css}`, tests
`apps/desktop/src/features/compose/__tests__/{sc12_geometry_allowance.test.ts, sc12_outside_region.test.tsx}`,
`apps/desktop/src/phone/__tests__/sc12_phone_allowance.test.tsx` (new), `docs/guide/02_architecture.md`.

## Core mechanisms (the only functions that may have unit tests)
`geometry.ts` and the phone's `geometry.ts`: `validate`, the clamp of a drag and of a pan, and `refit` with an
allowance — on `composition_cases.json`'s rows.

## Tasks (in order)
1. `geometry.ts` (Mac) and `geometry.ts` (phone): the allowance in validation and in every clamp (move, resize, zoom,
   straighten, Split halves), matching `composition_cases.json`; zero allowance behaves exactly as today.
2. `OutsideRegion`: when the photo's allowance is above zero on a side, the stage draws that band outside the picture
   (a hatched light area with the caption "Continued from the set" once, on the widest band); the picture itself is
   unchanged. Where the rect covers part of the band, that part is inside the frame outline as any framed area.
3. Snapping: the photo's own edge stays a snap line, so a framing does not slip outside by accident (it passes the edge
   only after the usual snap distance is exceeded).
4. Composed pictures (grid tile, stage, Split previews, the phone's photo): a rect that reaches outside shows the
   outside part in the neutral set colour (the real fill is in the rendered output and preview; master plan §3 "layout
   is not a criterion" applies to its look).
5. `needs_review` (`frame`) after a lost allowance shows the existing review state with the proposal = the rect refitted
   inside the current allowance; accepting saves it.
6. The phone's `ReframeEditor`: the same band, clamp and review state.
7. Guide.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| SC12·C1(a) | Mac `geometry.ts` (unit, `composition_cases.json`) | every row, with and without an allowance | the file's accept / refuse answers | MC-SR13 §2, M-SR14 |
| SC12·C1(b) | phone `geometry.ts` (unit, the same file) | every row | the same answers | MC-SR13 §2, M-SR14 |
| SC12·C2(a) | `ComposeStage` (DOM) | a photo with allowance left 0.3, others 0 | one outside band on the left whose width is 30 % of the picture's; none on the other sides; the caption "Continued from the set" | 10L §Owed 2 |
| SC12·C2(b) | same | a photo with zero allowance | no band; the stage markup equals today's | MC-SR13 §2 |
| SC12·C3(a) | `machine.ts` through a drag | the rect moved left past the edge with allowance 0.3: to −0.2; to −0.4 | saved at −0.2; held at −0.3 (the save the service would refuse is never sent) | MC-SR13 §2 |
| SC12·C3(b) | same | a slow drag across the photo's left edge within the snap distance | the rect snaps to 0 (the photo's edge), then leaves it once the distance is exceeded | the editor's existing snapping (`snapping.ts`), 10L §What the photographer gets 5 |
| SC12·C3(c) | same | a resize of the right edge with right allowance 0 | held at 1.0 as today | MC-SR13 §2 |
| SC12·C4(a) | `ComposeMode` | a composition in `needs_review` (`frame`) whose rect lies at −0.2 with allowance now 0 | the review state is shown with the proposal inside 0…1 (the same rect `refit` gives); accepting sends one save with it | MC-SR13 §4, 10D MC-27 |
| SC12·C5(a) | phone `ReframeEditor` (DOM) | allowance left 0.3; a pan to −0.2; a pan to −0.4 | the band is drawn; saved at −0.2; held at −0.3 | MC-SR13 §2, 10L §Owed 2 |
| SC12·C5(b) | same | zero allowance | exactly today's behaviour (the existing reframe tests stay green unchanged) | MC-SR13 §2 |
| SC12·C6(a) | `ComposedPicture` (DOM) | a rect at −0.2 | the outside fifth of the tile is the neutral set colour and the picture is positioned so its own left edge sits at 20 % of the tile's width | MC-SR13 §3 |

## Delegated choices (decide the smallest option; record under Assumptions)
- The band's hatch and the neutral colour (tokens).
- Whether the frame meter shows how far the rect reaches outside (a small "+20 % left" is enough).

## Manual try-out (owner; about 6 minutes; needs a wide plate for the best result)
1. Settings › Shooting templates → a shot for big pieces → Clean-up → **Frame beyond the edge**: left and right 30 %.
2. Shoot a big piece on that shot in a native session. Press C.
3. At the left and right of the picture a light band shows how far the framing may go. Drag the frame past the edge:
   it stops at the band's end.
4. Close the editor, export: the file continues the white set past the photo's edge; the piece and the original picture
   are untouched.
5. Classify that photo as Condition: it asks to be re-framed (it cannot keep a framing that needs the continuation).
6. On the phone, re-frame the same kind of photo: the band and the stop are the same.

## Guide files
`docs/guide/02_architecture.md` (§Studio clean-up: the editors and the allowance).

## Notes
- The editors' tiles show a neutral colour outside; the true continuation is visible in the cleaned preview once the
  framing is saved (it is part of the render).

## Review log
