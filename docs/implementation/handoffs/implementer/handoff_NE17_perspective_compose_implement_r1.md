---
plan: NE17_perspective_compose
role: implement
round: 1
state: DONE
date: 2026-12-21
actor: opus
---

# NE17 perspective in Composition: implement, round 1

## What was built
- **Perspective row in Composition.** It is the section's last row: "Perspective", a **4 points** button, and the key
  hint **K**. On a Capture One photo the button is disabled and its title says "Develop this photo natively to use the
  perspective".
- **Placing the four points.** K, or the button, shows the photo un-warped over the stage with four round handles
  (defaults 20 % in from the corners) and the outline between them. The outline turns to the warning colour when the
  shape is refused (not convex, an angle outside 20–160°, or under 5 % of the picture). A loupe follows the handle being
  dragged. Arrow keys move the focused handle by 1 px, or 10 px with Shift. The panel shows a note, **Aspect** (0.5 to
  2.0, default 1), **Clear** (only when the photo has a perspective) and **Apply** (only when the shape is valid).
  Return applies. Escape or K leaves without saving.
- **Apply / Clear.** Apply sends `perspectiveSet(photoId, points as seen, aspect, revision)` and Clear sends
  `perspectiveClear`. On success the editor takes the Mac's answer: a new frame, the rectified picture, and framing
  proposed from it. A refusal shows the toast "Not saved: …" or "Not cleared: …".
- **The warped picture everywhere.** The editor stage, loupe, grid tile, stage view, page view, Output preview and Split
  previews all draw a photo with a perspective through one CSS `matrix3d` (`PerspectiveLayer`). The phone's photo
  pictures and its re-frame editor draw it the same way. A photo without a perspective keeps exactly the markup it had
  before.
- **Framing stays inside the valid picture.** Moving, zooming, pinching, trimming and the straighten control keep the
  framing rectangle inside the region the warp fills, on both the Mac and the phone. Control changes and Paste shrink
  the rectangle into that region. The phone has no point control.
- **Re-frame notice.** On a native photo the notice no longer names Capture One. It now reads "The photo's geometry
  changed — check the framing and press Return".
- **Shared arithmetic.** `perspective.ts` is the TypeScript twin of `perspective.rs`. It is proven against
  `crates/core/src/mechanisms/perspective_cases.json`.
- **Guide.** `docs/guide/02_architecture.md` gained a paragraph, "Perspective in the editors (NE17)".

## Tests → criterion rows
| Row | Test file · test |
|---|---|
| C1(a) | `compose/__tests__/ne17_perspective_math.test.ts`: case-file accept/refuse, surface aspect vs Rust (1e-9), side-ratio fallback, frame sizes, region containment (5 tests) |
| C1(b) | same file: rectangle corners land within 0.01 px at 2560 px |
| C2(a) | `ne17_perspective_row.test.tsx`: row order, Perspective last, "4 points", K |
| C2(b) | same file: Capture One photo (`]` to photo 2): button disabled with its title |
| C3(a)–(e) | `ne17_handles.test.tsx`: K opens four handles; drag and arrows move points; invalid shape warns and disables Apply; Apply sends the ordered points + aspect + revision and shows the answer; Escape/K leave without sending |
| C4(a) | `ne17_handles.test.tsx`: Clear sends `perspectiveClear` and the photo shows un-warped |
| C5(a) | `ne17_composed.test.tsx`: the layer matrix lands rectangle corners (with a turn and a flip) within 0.5 px; the markup without a perspective is byte-equal to HEAD's |
| C5(b) | `ne17_handles.test.tsx`: a drag far past the edge is held at the Mac's valid-region edge |
| C6(a) | `phone/__tests__/ne17_phone_perspective.test.tsx`: phone `PhotoImage` and `ReframeEditor` matrices equal the Mac's; no point control; pan held at the region edge; Done result inside the region |
| C7(a) | `ne17_handles.test.tsx`: needs_review(geometry) banner shown; Return saves the proposal |

That is 19 tests in 5 new files.

## Assumptions
1. The editors draw the warp without the focal length or the source size. In fractions of the frame, the map from source to perspective frame depends only on the four points. The stored frame size already holds the aspect. `drawnPerspective` differs from the Mac's ceiled frame by at most about 1.5 px of the frame, measured on the case file. For that reason the framing is held `REGION_INSET_PX = 2` px inside the region, so the Mac accepts every rect the editor sends.
2. The source frame for placing is the composition's frame when the photo has no perspective. When it has one, the source frame is the loaded preview's natural size.
3. "1 px of the picture" for the arrow keys means one screen pixel of the picture as drawn, the same unit as the framing nudge.
4. Validity is judged on the points ordered as seen, and the outline is drawn in that order.
5. Nothing is dimmed outside the quadrilateral. The handles are round, 16 px. The loupe shows at the handle being dragged, or at the last one touched while Z is held or the loupe is pinned.
6. Return applies while placing.
7. The Perspective row is last. Plan task 2 says "after the existing rows; nothing else moves". The design board puts it above Centre / Reset / Done, and the plan wins.
8. `perspectiveSet` and `perspectiveClear` are sent directly, not through the framing save lane, at the stored revision. There is a small risk of a revision conflict if a framing save is in flight, and that case shows the "Not saved" toast.
9. The phone holds the rect on every move, not only at the end of a pan.
10. Step 8 of the try-out (Cmd+Z undoes the perspective as one step) depends on the Mac's history from NE16. Nothing on the front end changes it, and this session did not verify it.

## Deviations
- **Edited outside the Files list.** The tasks needed these: `compose/OutputPreview.tsx` (exported `Perspective` wrapper), `compose/SplitPreviews.tsx`, `compose/Loupe.tsx`, `workspace/StageImage.tsx`, `workspace/PhotoTile.tsx`, `workspace/PageView.tsx` (one prop each, for task 5), `phone/api.ts` (optional `PhoneComposition.perspective`), `phone/state.ts` (`composedOf` carries it), and `compose/__tests__/harness.tsx` (mocks of `perspectiveSet` / `perspectiveClear`).
- **Listed but unchanged.** `geometry.ts`, `composed.ts`, `useCompositionSaves.ts` and phone `geometry.ts` needed no edits.
- **No Rust changed.** No cargo command was run.
- **Plan defect: blocks C6 in the real app.** `crates/core/src/services/phone_view.rs` `PhoneComposition` has no `perspective` field, so the Mac never sends the perspective to the phone. That file is outside this plan's perimeter, so I stopped there and did not change it. The phone front end is ready and is tested with fixtures at its boundary. On a real phone, a photo with a perspective is still drawn un-warped with a rect meant for the warped frame, so try-out step 7 fails. **Fix (one field):** add `perspective: Option<Perspective>` to `PhoneComposition`, serialized only when present, filled from the stored composition's `perspective` in both builders (around lines 204 and 256), `None` for quick framing. Then add a Rust boundary test that a photo with a perspective sends it.
- **Not done (outside the perimeter).** The NE16 backlog note on `history.rs` (undo labelling) and the `04_change_impact.md` row are still open.

## Files changed
Production: `apps/desktop/src/features/compose/{perspective.ts (new), FourPointHandles.tsx (new), PerspectiveRow.tsx (new),
ComposeMode.tsx, ComposeStage.tsx, ComposedPicture.tsx, CompositionSection.tsx, Loupe.tsx, OutputPreview.tsx,
SplitPreviews.tsx, compose.css, machine.ts, useComposeKeys.ts}`, `apps/desktop/src/features/workspace/{PageView.tsx,
PhotoTile.tsx, StageImage.tsx}`, `apps/desktop/src/phone/{api.ts, reframe.ts, state.ts, components/PhotoImage.tsx,
components/ReframeEditor.tsx}`.
Tests: `apps/desktop/src/features/compose/__tests__/{ne17_perspective_math.test.ts, ne17_perspective_row.test.tsx,
ne17_handles.test.tsx, ne17_composed.test.tsx, harness.tsx}` (all new except the harness), `apps/desktop/src/phone/__tests__/ne17_phone_perspective.test.tsx`.
Docs: `docs/guide/02_architecture.md`, `docs/implementation/plans/NE17_perspective_compose.md` (Tracker line + Review log only).
This handoff file is not in the checkpoint.

## Checkpoint SHA
`0139c049`: CHECKPOINT (not approved): NE17_perspective_compose implement r1

## Stamp
`cd apps/desktop && npm run build && npm run typecheck && npm test`, run once at close:
- `npm run build`: exit 0 (only the chunk-size warning)
- `npm run typecheck`: exit 0
- `npm test`: 369 files, 2 533 tests passed, no unhandled errors

`p33_split_grid` C4(d) failed once during a parallel run of several folders, which looks like a 1 s `waitFor` timing out under load. It passed alone twice and in the closing run.

## Manual try-out
From the plan, about 6 minutes:
1. Pick a native top-down photo of a table top.
2. Press C, then **K**. Four handles appear.
3. Drag them onto the table top's corners, using the loupe for precision.
4. Press **Apply**. The top becomes a rectangle. Press K again and move **Aspect** if it looks too wide or too tall.
5. Straighten, crop and Split as usual. They work on the squared picture.
6. Close the editor. The grid tile shows the squared, framed photo. Export it and open the file.
7. Open the same photo on the phone. **This step fails until the phone-feed fix above is made.**
8. Press Cmd+Z. It should undo the perspective as one step (this depends on NE16's history).

## ⚠ OWNER DECISIONS REQUIRED (0)
None. The plan defect above is for the orchestrator to route; it does not need an owner decision.

## Orchestrator note (2026-12-21)
The block is a perimeter gap, not a defect of this session's work. The plan now has Amendments v2 (phone_view.rs in
Files, row C6(b)). State set to DONE so the review runs; the reviewer routes the missing `PhoneComposition.perspective`
field and the C6(b) test to the fix round.
