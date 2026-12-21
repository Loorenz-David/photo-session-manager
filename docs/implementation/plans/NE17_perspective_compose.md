---
phase: NE17_perspective_compose
title: Perspective in Compose — the "4 points" row and key K, four handles on the stage, Aspect, Clear and Apply, and every picture of a photo with a perspective drawn warped on the Mac and the phone
difficulty: high
projection: no
implementer: opus
depends_on: [NE15_source_screens, NE16_perspective_core]
---
# NE17 — Perspective in Compose (book `10K` §What the photographer gets 3, §Design 1, ND10; `10M` MC-ND13 §1, §4–§5)

**Tracker:** APPROVED (2026-12-21, opus: re-review r2 — F1 resolved: the phone feed carries the stored perspective, absent without one; C6(b) test bites; core lib 367, phone modules 212, clippy, fmt, typecheck green; no remaining findings)

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker lines of
`plans/NE15_source_screens.md` and `plans/NE16_perspective_core.md` read APPROVED.)

## Goal
The owner squares up a top-down surface in the editor: Composition's Perspective row, four handles, an Aspect
fine-tune, Clear / Apply; afterwards straighten, crop and Split work on the rectified picture, and every place that
draws the photo (editor, grid, stage, phone) draws it warped.
**Not here:** the chart dialog (NE19 re-uses the four-point handles built here); beyond-the-edge framing (SC12).

## Read first
`docs/process/flow.md` §4, §6 · `master_plan_native.md` §3, §4.8 · book `10K` §Design 1, §What the photographer gets 3 ·
book `10M` **MC-ND13 §1–§6, §8** · `docs/intention/evidence/design/10K_editor.dc.html` (Composition: "Perspective … 4
points K", Aspect, Clear / Apply) · book `10D` §What the photographer sees (handles, keys) ·
`crates/core/src/mechanisms/perspective_cases.json` (NE16) ·
`apps/desktop/src/features/compose/{CompositionSection.tsx, ComposeStage.tsx, Handles.tsx, machine.ts, geometry.ts,
composed.ts, ComposedPicture.tsx, useComposeKeys.ts, useComposeGesture.ts, Loupe.tsx, compose.css}`,
`apps/desktop/src/phone/{geometry.ts, reframe.ts, components/ReframeEditor.tsx, components/PhotoImage.tsx}`.

## Files expected to change
`apps/desktop/src/features/compose/{perspective.ts, FourPointHandles.tsx, PerspectiveRow.tsx}` (new),
`apps/desktop/src/features/compose/{CompositionSection.tsx, ComposeStage.tsx, ComposeMode.tsx, machine.ts, geometry.ts,
composed.ts, ComposedPicture.tsx, useComposeKeys.ts, useCompositionSaves.ts, compose.css}`,
`apps/desktop/src/phone/{geometry.ts, reframe.ts, components/ReframeEditor.tsx, components/PhotoImage.tsx}`, tests
`apps/desktop/src/features/compose/__tests__/{ne17_perspective_math.test.ts, ne17_perspective_row.test.tsx,
ne17_handles.test.tsx, ne17_composed.test.tsx}`, `apps/desktop/src/phone/__tests__/ne17_phone_perspective.test.tsx`
(new), `docs/guide/02_architecture.md`.

## Core mechanisms (the only functions that may have unit tests)
`perspective.ts`: `validatePoints`, `surfaceAspect`, `homography`, `perspectiveFrame`, `validRegion`,
`rectInValidRegion`, `matrix3d(H, from, to)` (the CSS transform that draws a source-frame picture in the perspective
frame) — the TS twins of NE16's mechanisms, proven on the same `perspective_cases.json`.

## Tasks (in order)
1. `perspective.ts` and its case-file test (every row of `perspective_cases.json`).
2. `PerspectiveRow` in `CompositionSection` (after the existing rows; nothing else moves): the label "Perspective" and
   the button "4 points" with the key hint K; for a Capture One photo the button is disabled with the title "Develop
   this photo natively to use the perspective".
3. Placing mode (`machine.ts`): entering it shows the un-warped source picture with four handles (the existing ones
   when the photo has a perspective; else a default inset quadrilateral at 20 % from each edge), lines between them, an
   **Aspect** slider (0.5…2.0, default 1), **Clear** and **Apply**. Handles drag with the pointer and move with the
   arrow keys (the focused handle, 1 px; Shift 10 px), each with a loupe as the framing handles have. A point set that
   `validatePoints` refuses shows the lines in the warning colour and disables Apply.
4. Apply → `perspectiveSet(photoId, points, aspect, revision)`; Clear → `perspectiveClear`; Escape leaves the mode
   without saving; K toggles the mode. After a save the editor shows the rectified picture (the preview drawn through
   `matrix3d`, clipped to the perspective frame) and the framing handles work in that frame; a `needs_review` result
   shows the proposal as 10D does today.
5. `composed.ts` / `ComposedPicture.tsx`: a photo with a perspective is drawn through the same `matrix3d` before turns,
   flip, straighten and rect (MC-ND13 §5), so grid tiles, the stage, Split previews and the output preview show it.
6. Phone: `PhotoImage` and `ReframeEditor` draw the photo the same way and keep the rect inside the valid region; the
   phone offers no way to place points.
7. Guide.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| NE17·C1(a) | `perspective.ts` (unit, `perspective_cases.json`) | every row of the file | the same accept / refuse, aspect (≤ 1e-9 relative), frame size and containment answers as the file states | MC-ND13 §2–§4, §6, M-ND13 |
| NE17·C1(b) | `matrix3d` | `H` of a known quadrilateral; its four corners transformed by the matrix | they land on the perspective frame's rectangle corners (≤ 0.01 px at 2560 px) | MC-ND13 §4–§5 |
| NE17·C2(a) | `CompositionSection` (DOM) | a native photo | the existing rows unchanged and in their order, then a row "Perspective" with the button "4 points" and the hint "K" | 10K §Design 1 |
| NE17·C2(b) | same | a Capture One photo | the button is disabled with its title | MC-ND13 §7, NE16·C5(d) |
| NE17·C3(a) | `ComposeMode` (DOM) | K pressed on a photo without a perspective | four handles at the 20 % inset, the Aspect slider at 1, Clear disabled, Apply enabled; the framing handles are hidden | 10K §Design 1 |
| NE17·C3(b) | same | a handle dragged so the set becomes concave | Apply is disabled and the outline has the warning class; dragging back enables it | MC-ND13 §2 |
| NE17·C3(c) | same | Apply | one `perspectiveSet(id, points, aspect, revision)` with the points as fractions of the source frame in the order top-left, top-right, bottom-right, bottom-left **as seen** (the test places them in another order) | MC-ND13 §2 |
| NE17·C3(d) | same | Escape; K again while placing | the mode closes with no service call, in both cases | 10K §Design 1 |
| NE17·C3(e) | same | Clear on a photo with a perspective | one `perspectiveClear(id, revision)` | MC-ND13 §7 |
| NE17·C4(a) | same | the focused handle moved with ArrowRight, then Shift+ArrowRight | it moves 1 px, then 10 px of the picture; the framing does not move | 10D §What the photographer sees (the editor's keys) |
| NE17·C5(a) | `ComposedPicture` (DOM) | a photo with a perspective and a rect | the image element carries the `matrix3d` of C1(b) inside the composed transform; a photo without one carries none (its markup is byte-equal to today's) | MC-ND13 §5 |
| NE17·C5(b) | `ComposeMode` after a save | a framing drag that would leave the valid region | the rect is held at the region's edge (the save the service would refuse is never sent) | MC-ND13 §4 |
| NE17·C6(a) | phone `ReframeEditor` and `PhotoImage` (DOM) | a photo with a perspective | drawn with the same `matrix3d`; a pan that would leave the valid region is held; no control for points exists | MC-ND13 §5, 10K ND10 |
| NE17·C7(a) | `ComposeMode` | a save answered `needs_review` (`geometry`) | the proposal is shown with the existing review affordance; accepting it saves the proposed rect | MC-ND13 §7, 10D MC-27 |

## Delegated choices (decide the smallest option; record under Assumptions)
- The default inset, handle size and line style (tokens; the existing handle classes).
- Whether the picture behind the handles dims outside the quadrilateral.
- How the phone holds the rect at the region's edge (clamp on pan end is enough).

## Manual try-out (owner; about 6 minutes)
1. Shoot or pick a native top-down photo of a table top (a native session, NE15).
2. Press C, then **K** (or click **4 points** in Composition). Four handles appear.
3. Drag them onto the four corners of the table top. Use the loupe for precision.
4. **Apply**: the top becomes a true rectangle. If it looks too wide or too tall, press K again and move **Aspect**.
5. Straighten, crop and Split as usual: they work on the squared picture.
6. Close the editor: the grid tile shows the squared, framed photo. Export it and open the file.
7. Open the same photo on the phone: it shows squared; re-framing works.
8. Cmd+Z undoes the perspective as one step.

## Guide files
`docs/guide/02_architecture.md` (§Native development: the editors draw the perspective themselves from the shared
case-file arithmetic).

## Notes
- `FourPointHandles` is a reusable component (points in, points out, optional validity): NE19's chart dialog and SC8's
  outline editor use it.
- The preview stays in the source frame (MC-ND13 §1): no new preview file exists for a perspective.

## Amendments v2 (implement r1 BLOCKED, 2026-12-21; orchestrator; these win over the text above where they differ)
- **Perimeter widened.** Files adds `crates/core/src/services/phone_view.rs`: `PhoneComposition` gains
  `perspective: Option<Perspective>`, serialized only when present, filled from the stored composition's perspective in
  both builders, `None` for quick framing (then regenerate the bindings if the type is exported).
- **New row NE17·C6(b).** Boundary: the phone view service (Rust, `TestApp`). Input: a native photo with a saved
  perspective, and one without. Outcome: the first photo's `PhoneComposition.perspective` equals the stored one; the
  second's field is absent from the serialized JSON. Trace MC-ND13 §5, 10K ND10.
- The front-end edits outside the Files list named in the implement handoff (one prop each, the phone types, the test
  harness) are accepted as required by the tasks.

## Review log

### Implement r1 (2026-12-21, opus; `implementer: opus`)
- **Built.** `perspective.ts` (TS twin of `perspective.rs` on `perspective_cases.json`: `validatePoints`, `surfaceAspect`,
  `homography`, `perspectiveFrame`, `validRegion`, `rectInValidRegion`, `matrix3d`; plus `drawnPerspective`,
  `layerTransform`, `orderAsSeen`, `holdInRegion`, `shrinkIntoRegion`); `PerspectiveLayer` in `ComposedPicture.tsx` (the
  turned picture wrapped in a layer whose `matrix3d` = turn · warp · turn⁻¹ is written from the layer's measured size,
  `ResizeObserver` for zooms) used by the stage, loupe, tiles, stage view, page view, output and Split previews and both
  phone pictures; `PerspectiveRow` (last row of Composition; "4 points", K; disabled with its title on a Capture One
  photo; while placing the note, Aspect 0.5…2.0, Clear, Apply); `FourPointHandles` (reusable: points in / out, optional
  validity) and `PerspectivePlace` (the un-warped source picture over the stage, handles, loupe); placing state, Apply
  (`perspectiveSet` with the points ordered as seen), Clear, Escape / K in `ComposeMode` + `useComposeKeys` (`placing`
  route, arrows move the focused handle 1 / 10 px of the picture as drawn); `machine.ts` keeps the valid region (moves,
  wheel, pinch, trims held at its edge; control changes and Paste shrink into it — backlog NE16 r1 note 1; an answer
  with another perspective is adopted like a new frame); the Re-frame notice of a native photo no longer names Capture
  One; phone `reframe.ts` / `ReframeEditor` / `PhotoImage` hold and draw the same way.
- **Judgment calls.** (1) The editors do **not** need the focal length or the source size to draw: in fractions of the
  frame §4's map depends only on the four points (the frame's size, which the composition carries, holds the aspect);
  `drawnPerspective` is the Mac's map to within the frame's ceiling (≤ 1.5 px of the frame measured on the case file),
  so framing is held 2 px inside the region (`REGION_INSET_PX`). (2) The source frame for placing: the composition's
  frame when the photo has no perspective (it is the source frame then), else the loaded preview's natural size (the
  source frame scaled, MC-ND13 §1). (3) "1 px of the picture" = one screen pixel of the picture as drawn (as the framing
  nudge). (4) Validity is judged on the points ordered as seen, and the lines are drawn in that order (so handles placed
  in any order give one quadrilateral). (5) No dimming outside the quadrilateral; round 16 px handles; the loupe shows at
  the handle being dragged (and at the last one touched while Z is held or the loupe pinned). (6) Return applies while
  placing. (7) The Perspective row is the section's last row (plan task 2 "after the existing rows; nothing else moves",
  over the design board, which puts it above Centre / Reset / Done). (8) `perspectiveSet` / `perspectiveClear` are sent
  directly (not on the framing lane), at the stored revision.
- **Deviations (perimeter).** Edited outside the Files list because the tasks need them: `OutputPreview.tsx`,
  `SplitPreviews.tsx`, `Loupe.tsx`, `workspace/{StageImage, PhotoTile, PageView}.tsx` (one prop or one wrapper each, so
  the output preview, Split previews, loupe and grid show the warp — task 5), `phone/{api.ts, state.ts}` (the optional
  `PhoneComposition.perspective` and `composedOf` carrying it — task 6), `compose/__tests__/harness.tsx` (mocks of
  `perspectiveSet` / `perspectiveClear`). Not changed though listed: `geometry.ts`, `composed.ts`, `useCompositionSaves.ts`,
  phone `geometry.ts` (nothing needed there).
- **Plan defect (open, for the orchestrator).** The Mac's phone feed does not send the perspective:
  `crates/core/src/services/phone_view.rs` `PhoneComposition` has no `perspective` field, and that file is outside this
  plan's perimeter (and NE16's). The phone code is ready for it (`PhoneComposition.perspective`, optional) and C6(a) is
  proven at its DOM boundary, but on a real phone a photo with a perspective is still drawn un-warped with its rect in
  perspective-frame fractions (Manual try-out step 7 fails) until the feed adds
  `perspective: Option<Perspective>` (serialized only when present) filled from the stored composition.
- **Observed.** `p33_split_grid` C4(d) failed once under a parallel folder run (1 s `waitFor`) and passes alone; the
  closing `npm test` was green.


### Review r1 (2026-12-21, opus; CHANGES_REQUESTED)
- **Gate.** Tracker IMPLEMENTED; checkpoint `0139c049` exists. Perimeter: the 29 committed paths equal the handoff's
  Files changed (the extra front-end files are accepted by Amendments v2); `phone_view.rs` was not touched.
- **Checks (reviewer run, tree `7a60e772`, UI only, no Rust changed).** `npm run typecheck` exit 0; `vitest run
  src/features/compose src/phone src/features/workspace`: 141 files, 1 096 tests passed. The implementer's full
  `npm test` stamp (369 / 2 533) stands.
- **Verified correct.** C1(a) every case-file row (accept/refuse, aspect to 1e-9 vs the Rust value, fallback, frame
  sizes incl. strong tilt, containment by the file's default-square rule); C1(b) corners within 0.01 px at 2560 px;
  `drawnPerspective` is exact in fractions (anisotropic scale and source-size scaling commute with §4's axis-aligned box,
  so only the ceiling differs — assumption 1 holds, 2 px inset covers it); C2(a)/(b) row order and the Capture One title;
  C3(a)–(e) placing, warning class, Apply with points re-ordered as seen (test places them out of order), Escape/K with no
  call, Clear at the stored revision; C4(a) 1 / 10 px with the framing unchanged; C5(a) turn·warp·turn⁻¹ lands the
  corners under a quarter turn + flip, no-perspective markup byte-equal; C5(b) drag held at the Mac region's edge (5 px
  further fails); C6(a) phone matrices equal the Mac's, pan held, no point control; C7(a) geometry review banner and
  Return saves the proposal. H1–H8 hold (front end only; the Mac service stays the authority on validity). No
  assumption contradicts the book.
- **F1 (blocking, B1 + B2, route: production).** Amendments v2 row NE17·C6(b) is not built: `crates/core/src/services/
  phone_view.rs` `PhoneComposition` has no `perspective`, so on a real phone a photo with a perspective is drawn
  un-warped with a rect in perspective-frame fractions (MC-ND13 §5, 10K ND10). Correction: add
  `perspective: Option<Perspective>` (`#[serde(skip_serializing_if = "Option::is_none")]`), filled from the stored
  composition in the photo builder, `None` in the quick-framing builder; add the C6(b) `TestApp` test (saved perspective
  equals the stored one; absent key in the JSON without one). Files: `crates/core/src/services/phone_view.rs`, a new
  `crates/testkit/tests/suite/ne17_*.rs` plus its `mod` line, `apps/desktop/src/phone/api.ts` only if its type must change.
- **Notes → backlog** (4).

### Fix r2 (2026-12-21, opus; fix 1)
- **F1 → resolved.** `crates/core/src/services/phone_view.rs`: `PhoneComposition` gains `perspective: Option<Perspective>`
  (`#[serde(skip_serializing_if = "Option::is_none")]`), filled with the stored composition's perspective in the photo
  builder (`image`), `None` in the quick-framing builder (`quick_ref`). New C6(b) test
  `crates/testkit/tests/suite/ne17_phone_perspective.rs` (+ `mod` line): two native Main photos in one session; the one
  with a saved perspective (aspect 1.25) reaches the phone with `perspective` equal to the stored one (struct and JSON);
  the other's composition JSON has `rect` and no `perspective` key. `api.ts` unchanged (its optional
  `perspective` already matches the wire shape; the type is hand-written, no bindings to regenerate).
- **`full_frame` gate (backlog note 1).** Not hit: in the test both native photos receive a composition, so the gate
  passes for a natively developed photo's served preview.
- **Checks.** `cargo test -p psm-testkit --test suite ne17_phone_perspective::` 1 passed;
  `… --test suite -- phone cr16_ lv10_ ne17_` 212 passed; `cargo clippy -p psm-core -p psm-testkit --all-targets
  -- -D warnings` clean; `cargo fmt --all --check` clean; `npm run typecheck` exit 0. No shared code changed, so no
  full suite.

### Re-review r2 (2026-12-21, opus; APPROVED)
- **Perimeter.** `93e1bc5c` touches 4 files, all within F1's allowed list (`phone_view.rs`, the new
  `ne17_phone_perspective.rs` + `mod` line, this plan's Tracker/Review log); HEAD differs only by runner docs.
- **Checks (reviewer, HEAD `0660d886`).** `ne17_phone_perspective::` 1 passed; `psm-core --lib` 367 passed; suite
  `phone cr16_ lv10_` 212 passed; clippy `-D warnings` clean; `fmt --check` clean; `npm run typecheck` exit 0.
- **F1 → resolved.** The photo builder sends `perspective` in the same arm as `rect` and the fingerprint `frame` (the
  perspective frame after NE16's `set_perspective`), so the phone's rect, frame and warp share one space (MC-ND13 §5);
  quick framing `None`; wire shape matches `api.ts`. The C6(b) test fails if the fill or the `skip_serializing_if` is
  dropped. Only two constructors of `PhoneComposition` exist; both set the field.
- **Backlog r1 note 1 answered** (`full_frame` admits a natively developed photo). Notes 2–4 stay with their r1
  carry-forward. No triage needed.
