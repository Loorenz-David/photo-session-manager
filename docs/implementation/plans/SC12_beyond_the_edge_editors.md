---
phase: SC12_beyond_the_edge_editors
title: Framing beyond the edge in both editors — the outside region drawn, handles and pans that stop at the allowance, and the needs-review state when the allowance is lost
difficulty: normal
projection: no
implementer: opus
depends_on: [SC10_plates_on_phone, SC11_beyond_the_edge]
---
# SC12 — Beyond the edge in the editors (book `10L` §What the photographer gets 5, MC-SR6b, §Owed 2; `10M` MC-SR13 §2, §4)

**Tracker:** APPROVED (2026-12-22, re-review r2, opus: F1 resolved as corrected — Centre and `shrinkInside`'s centred fallback clamp into the allowance; perimeter `e938195f` = the 3 declared paths; compose/phone/workspace 151 files / 1 196 tests and typecheck green; APPROVED_WITH_NOTES, notes → backlog)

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

- 2026-12-22 implement r1 (codex actor; Claude Opus 5.5 per `implementer: opus`), **IMPLEMENTED**. Built: the allowance in
  every bound of both editors — Mac `geometry.ts` (`allowanceOf`, `hasAllowance`, `allowanceForValues`, `clampRect` and
  `zoomAbout` with an optional allowance), `refit.ts` (`refit` 4th argument; `trim` via `TrimContext.allowance`),
  `machine.ts` (`ComposeState.allowance`/`allowanceOf`, exported `allowanceFor(state)`, used by settle, trims, zooms;
  `Saved` refreshes it; `needs_review` entry re-fits inside it); phone `reframe.ts` (`panWithin`, `zoomWithin`,
  `rotateWithin` take it) and `ReframeEditor` (band, bounds, review entry). `OutsideRegion.tsx` draws the hatched band
  (child of the moving picture box) with the caption "Continued from the set" on the widest band; `ComposedPicture`
  draws the rect's outside part as `composed-outside` bands (`composed.ts` `outsideReach`); Split/output previews and
  the phone's `.ph-composed-box` get the neutral set colour as background (CSS). Zero allowance: every function takes
  exactly the old path (`0 − a` bounds keep +0), stage markup unchanged (C2(b)), all existing compose/phone tests green
  unchanged. **Assumptions:** (1) the plan's "phone `geometry.ts`" is the phone's composition maths, which lives in
  `phone/reframe.ts` (the phone's `geometry.ts` holds only viewport maths and imports nothing of the composition);
  C1(b) is proven on `reframe.ts` `panWithin`, and `phone/geometry.ts` is unchanged. (2) The allowance the Mac sends
  belongs to the stored turn and flip (as the backend computes it, backlog SC11 r2 note 1); in the editors a framing
  turned or flipped away from the stored one gets zero allowance until the save's answer carries its own, and a turn or
  flip re-fits inside the photo — never a save the backend would refuse. (3) Hatch and neutral colour: a local token
  `--compose-set-neutral` / `--ph-set-neutral` `#f1f0ed` (the white set) and a 135° hairline hatch; band captions turn
  vertical on left/right bands. (4) No frame-meter reach readout (the smaller delegated option). (5) "Widest band" =
  the largest fraction (a band's area is its fraction of the picture on any side; first on a tie). (6) Snapping needed
  no code change: the photo's edges were already snap lines and the clamp no longer stops at them, so C3(b) holds with
  `snapping.ts` unchanged. **Deviations:** three one-argument pass-throughs outside the Files list so the slider, keys
  and Normal/Split controls straighten/re-fit within the allowance (Task 1 "straighten"): `CompositionSection.tsx`,
  `useComposeKeys.ts`, `ComposeMode.tsx` (`refit(…, allowanceFor(state))`). Not changed though listed: `snapping.ts`,
  `phone/geometry.ts`. **Observations:** `refit` of row `v_i` (rect_too_small, no allowance) still yields a rect that
  `validate` calls too small by a float hair — pre-existing, unrelated; C1(a)'s refit claim covers accepted and
  position-refused rows. Copy/paste framing, Apply-to-selection and the grid's Normal/Split toggle (outside the
  editor) still re-fit with zero allowance (inside the photo). Backlog SC11 r2 notes 1–3 are Rust-side and outside this
  perimeter; the editors avoid them by assumption (2) and by sending `made_on` = the frame edited on.

- 2026-12-22 review r1 (opus, pipeline-reviewer), **CHANGES_REQUESTED**. Perimeter: `a244822b` = the handoff's declared
  list (plan Files minus `snapping.ts`, `phone/geometry.ts`, plus the three disclosed one-argument pass-throughs). Checks
  (reviewer run, code tree `a244822b`): `npx vitest run src/features/compose src/phone src/features/workspace` 151 files /
  1 195 tests green, `npm run typecheck` clean; the implementer's build + `npm test` stamp stands. Verified: C1(a)/(b)
  (every validate row of the shared file, the clamp and the phone pan), C2(a)/(b), C3(a)–(c) through the machine, C4(a)
  through Compose, C5(a)/(b) through the phone editor, C6(a) — each test observes the row's outcome and fails on the old
  clamp; zero-allowance paths are the old arithmetic; band geometry is in turned-frame coordinates in both the stage and
  `ComposedPicture`; H1–H8 hold; no assumption contradicts 10L/10M. **F1 (B1, route: production):** `refit.ts` `centre`
  places the rect at `(1 − w) / 2` without the allowance's clamp; a framing zoomed out to w 1.3 on left allowance 0.3 /
  right 0 is centred to x −0.15, x + w 1.15 → `validate` `rect_outside`, and the machine sends that save (reviewer probe
  on a scratch test, deleted). Fix: clamp the centred rect into the extended frame (`clampRect(centred, allowance)`),
  also in `shrinkInside`'s centred fallback; files `refit.ts`, `__tests__/sc12_geometry_allowance.test.ts`. Notes →
  backlog (SC12 r1).

- 2026-12-22 fix 1 (opus, pipeline-implementer), **IMPLEMENTED**. F1: `refit.ts` `centre` places the rect at
  `clampRect({ x: (1 − w) / 2, y: (1 − h) / 2 }, allowance)` before the straighten shrink, and `shrinkInside`'s centred
  fallback does the same, so Centre centres as far as the allowance permits (zero allowance: a rect no wider than the
  photo is already inside, so the old result). New case in `__tests__/sc12_geometry_allowance.test.ts`: allowance left
  0.3 / right 0, rect (−0.3, 0.15, 1.3, 0.7), Centre → x −0.3, right edge 1.0, `validate` accepts (the old split gave
  x −0.15 → `rect_outside`). Checks: the new file 26/26; `npx vitest run src/features/compose src/phone
  src/features/workspace` 151 files / 1 196 tests green; `npm run typecheck` clean. No Rust changed. Divergences: none.

- 2026-12-22 re-review r2 (opus, pipeline-reviewer), **APPROVED_WITH_NOTES**. Perimeter: `git show --stat e938195f` =
  `refit.ts`, `__tests__/sc12_geometry_allowance.test.ts`, this plan (Tracker + log): exactly F1's allowed files plus the
  plan's own line; after it only runner prompt/handoff files. F1 resolved as corrected: `centre` and `shrinkInside`'s
  centred fallback now pass the centred rect through `clampRect(…, allowance)` before the straighten shrink; `clampRect`
  pulls x into `[−left, 1 + right − w]`, so w 1.3 on left 0.3 / right 0 stays at x −0.3; zero allowance with w ≤ 1 is
  the old result; the fallback's stop check still terminates (the clamp is deterministic). The new case observes
  `validate` on Centre's output and its x −0.3 / right edge 1.0, so the old even split (x −0.15) fails it. Flip keeps
  `clampRect(flipped)` with no allowance (Assumption 2, settled r1). Phone `reframe.ts` has no centre path. Checks
  (reviewer, code tree `e938195f`): `npx vitest run src/features/compose src/phone src/features/workspace` 151 / 1 196
  green on the third run; the first two runs each failed only `p33_split_grid.test.tsx` C4(d) (1 s `waitFor`, stage bar
  "Main 6 of 6"), the known pre-existing load flake (backlog P35 → P33, P37, P41, P45 rows), passing 3/3 alone; the fix
  touches no workspace code. `npm run typecheck` clean. No Rust changed (no clippy/fmt/cargo). Triage: no blocking
  item remains. Notes → backlog (SC12 r2).
