---
plan: SC12_beyond_the_edge_editors
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-22
actor: opus (pipeline-reviewer)
---

# Review r1: SC12 beyond the edge in the editors (CHANGES_REQUESTED)

Gate: the plan's Tracker line read IMPLEMENTED, and checkpoint `a244822b` is in `git log`. Passed.

## Verified correct
- **Perimeter** (`git show --stat a244822b`, 19 paths): equals the handoff's declared list. That is the plan's Files
  minus `snapping.ts` and `phone/geometry.ts` (both disclosed as unchanged), plus the three disclosed one-argument
  pass-throughs (`CompositionSection.tsx`, `useComposeKeys.ts`, `ComposeMode.tsx`), the guide and the plan's own
  Tracker/log. Since the checkpoint, only the runner's prompt and handoff files have been added. No Rust file changed.
- **Checks** (reviewer run on code tree `a244822b`): `npx vitest run src/features/compose src/phone
  src/features/workspace` gave 151 files and 1 195 tests, all green, including the three new SC12 files. `npm run typecheck`
  was clean. The project has no lint script for the UI. The implementer's closing-gate stamp (`npm run build`,
  `npm test` 386 files / 2 660 tests) stands, because the code tree is the same.
- **C1(a):** `validate` with the row's allowance gives the file's answer for all 20 validate rows. `clampRect` leaves an
  accepted rect exactly where it is and pulls a position-refused rect back to an accepted position. `refit` with the
  allowance keeps the proposal accepted. The extra case (−0.2 with left 0.1 gives −0.1, and with none gives 0) proves
  that the allowance reaches `refit`.
- **C1(b):** a phone `panWithin` from a valid start to each row's rect lands on it exactly when the file accepts it. When
  the file refuses, it stops short on an accepted framing. The named allowance rows land in the expected lists.
  Assumption 1 is sound: the phone's composition maths is `reframe.ts`, and `phone/geometry.ts` holds viewport maths only.
- **C2(a)/(b):** `OutsideRegion` is a child of `.compose-image`, which is the turned-frame box the editor transforms. So
  the band follows the picture, and its fractions are in turned-frame terms, as MC-SR13 §1 defines them. There is one
  caption, on the widest band. With zero allowance it renders `null`, and the markup comparison against a composition
  with no allowance field holds.
- **C3(a)–(c):** these run through the real machine (`PointerDown/Move/Up`, `Trim*`). A drag to −0.2 saves −0.2. A drag
  to −0.4 sends exactly one save, at −0.3, which `validate` accepts. With the old clamp (`[0, 1 − w]`) both would have
  saved 0, so the test bites. The snap at the photo's edge is unchanged code: the clamp no longer hides the overshoot.
  The right trim is held at 1.0, which equals the trim without any allowance.
- **C4(a):** through Compose, the review notice shows, no save is sent on entry, and Return sends exactly one save with
  `refit`'s proposal (0, 0.2, 0.5, 0.5).
- **C5(a)/(b):** through the phone editor, the band is drawn (left, 30 %, with the caption). Done posts x −0.2, and a pan
  to −0.4 posts x −0.3. With zero allowance there is no band and x is 0. The existing reframe suites pass unchanged.
- **C6(a):** in `ComposedPicture`, the frame sits at `left: 20%` and the `.composed-outside` band is a child of the frame
  (`right: 100%`, `width: 20%`). Bands sit inside the straighten-rotated frame box, in turned-frame coordinates, so they
  are correct for turned photos too.
- **Zero allowance** takes exactly the old arithmetic in `clampRect`, `zoomAbout`, `trim`, `refit`, `panInFrame` and
  `zoomInFrame` (`0 − a` keeps +0).
- **Assumption 2** (the allowance belongs to the stored turn and flip; a turned or flipped framing gets none) avoids the
  Rust-side SC11 r2 note 1. It does not contradict MC-SR13: it only reaches less far than the book allows.
- **H1–H8 hold:** the change is UI only, the editors mirror the Rust `validate` (the service still decides), nothing
  external is written, and there are no secrets or personal paths.
- **Assumptions 1–7:** none contradicts 10L or 10M. They are listed in plain words for the narrative at approval.

## Findings

### F1: Centre sends a framing past a side that has no allowance (B1, route: production)
- **What is wrong:** `refit` `{ kind: 'centre' }` (`apps/desktop/src/features/compose/refit.ts`, case `'centre'`) places
  the rect at `x = (1 − w) / 2` and only runs `shrinkInside`. It never clamps into the frame extended by the allowance.
  Since SC12, zooming out may make the rect wider than the photo (`zoomAbout`'s floor is now `w / (1 + left + right)`).
  With an allowance on only one side, Centre then splits the overhang evenly, which pushes the rect past the side that
  has no allowance.
  **Reviewer probe** (scratch test file, deleted afterwards; no production edit): frame 2560×1707, allowance left 0.3 and
  right 0. The rect (0, 0.25, 0.9, 0.5) zoomed out becomes (−0.3, 0.139, 1.3, 0.722), which `validate` accepts. `refit`
  `centre` gives x −0.15, so x + w = 1.15, and `validate` answers `rect_outside`. `useComposeKeys` (`.`) and the Centre
  button dispatch `SetValues` with cause `set`, so the machine sends this save. The Mac refuses it, and the user gets a
  "Not saved" toast while the editor shows a framing that was never stored.
- **Authority:** book `10M` MC-SR13 §2 (each edge only up to *its side's* allowance). The plan's Goal and Task 1 (the
  allowance in every bound), and SC12·C3(a)'s stated outcome "the save the service would refuse is never sent". The
  same claim is in the implementer's handoff ("The editors never send a framing the Mac would refuse").
- **Correction:** in the `centre` case, clamp the centred rect into the extended frame before the straighten shrink
  (`clampRect(centred, allowance)`, which centres as far as the allowance permits). Do the same for the centred
  fallback inside `shrinkInside`, which uses the same `(1 − w) / 2`. Add one case to the C1(a)/C3 test file: allowance
  left 0.3 / right 0, a rect wider than the photo, Centre, and the result is accepted by `validate`.
- **Files the fix may touch:** `apps/desktop/src/features/compose/refit.ts`,
  `apps/desktop/src/features/compose/__tests__/sc12_geometry_allowance.test.ts`.

## Notes written to backlog
Under "SC12_beyond_the_edge_editors (review r1, 2026-12-22)" in `docs/implementation/backlog.md`:
1. Paste, Apply framing, the grid's Normal/Split toggle and the drawing's paste still fit inside the photo. This was
   disclosed.
2. C4(a)'s input cannot tell an allowance-aware `refit` from the old one. C1(a)'s smaller-allowance case covers that.
3. The band uses raw colour values instead of `tokens.css`.
4. Pre-existing, disclosed: `refit` of row `v_i` stays too small by a float hair.

## Lessons for the plans
- When a phase widens a bound (here, the rect may now be wider than the photo), every control that places the rect
  needs its own case in the criteria table: centre, paste, apply and kind toggle, not only drag, trim and zoom.

## Probe declaration
One scratch file, `apps/desktop/src/features/compose/__tests__/zz_reviewer_probe.test.ts`, was created, run and deleted
(`git status` was clean afterwards). Its output went to `/tmp/sc12probe/out.json`, outside the repo. No production file
was touched, and no database or state was changed.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
