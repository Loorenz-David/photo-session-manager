---
phase: UCe_drawing_framing
title: Usage corrections, framing a drawing — the picture framing tool (turn, flip, straighten, crop) on a drawing, stored per drawing, applied before lines at every composition, cleared by a new drawing, shown framed everywhere, counted as changed after publishing
difficulty: high
projection: done (r0 2026-12-16; L1–L15 folded in v2; L13 re-read on the merged tree)
depends_on: [UCd_drawings_in_review]
blocked_on: none
implementer: opus
---
# UCe — Framing a drawing (book `08D` §28.5, amends §20.2; changelog E40; correction UC11)

**Tracker:** APPROVED (2026-12-16, opus; review r1 APPROVED_WITH_NOTES: perimeter = the declared paths of U1 `3cdf6d60`, U2 `f8e2a6cb`, closing `b7b99890`; all 25 rows have a boundary test that fails on a wrong outcome; phase tests, illustrator suite, clippy, fmt, typecheck and the touched UI folders green (reviewer run); no assumption contradicts 08D §28.5; H1–H8 hold; 4 backlog notes)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of `plans/UCd_drawings_in_review.md`.)

**Before the implementer starts** (master plan §3 Join, §9): the orchestrator merges `origin/main` (with lane R) into
`feature/uc-illustrator` and regenerates `bindings.ts`. This plan's projection (round 0) runs on the merged tree.

## Goal
The large view of a drawing gets **Frame**: the same picture framing tool as photos (turn, flip, straighten, crop, the
same controls and gestures) on the drawing layer without its lines. **Done** stores the framing on that drawing's row
and recomposes once with no AI call; **Cancel** stores nothing. Outline lines are placed on the framed drawing, stored
points move with it, strokes and numbers stay sharp and level. Every output shows the framed drawing; a new drawing
clears the framing; a framing on a published session's drawing counts as "Dimension drawing redrawn".

## How to work this plan (flow.md §10; master_plan_uc_illustrator.md §3)
One runner phase of 2 units, **in order**; a `CHECKPOINT (not approved):` commit after each.
- **Row ids** `UCe·C<n>(<row>)`; tests named after their row.
- **Open details:** book `08D` §28.5, §18, §20.2 (amended), §7.3; book `10D` MC-27 (values, validation, the pixel
  rule) and MC-28 (the order: turns and flip, straighten about the centre, crop); `master_plan_uc_illustrator.md` §4.3
  (UCe), §4.4 (UCe), §4.5, §4.6, §6 FR, §7 D15, D17; then the smallest option. Record under **Assumptions**.
- **The engine crate** (`crates/illustrate`) gets `frame.rs` and depends on no `psm-*` crate (HD7): it takes its own
  `DrawingFrame`; the app converts `CompositionValues` into it (`crates/research/src/illustrator/place.rs`).
- **Declared re-derivation:** `crates/testkit/tests/suite/p01_storage_identity.rs` (`illustrations` column list ~377):
  old list → the same plus `"framing"`. Nothing else: a drawing without framing composes byte for byte as before (C4(d)
  proves it).
- **UI:** no Claude Design; reuse `features/compose/{machine.ts, geometry.ts, ComposeFrame.tsx, Handles.tsx,
  StraightenControl.tsx, EditorToolbar.tsx, useComposeGesture.ts}`; no new colour; button and hint texts live in
  `features/workspace/drawingWords.ts` (UCb's registry).
- **Amendments v2** (projection r0, 2026-12-16): the section **Amendments v2** below replaces the tasks and rows it
  names. Read it before the units.
- **Reviewer notes** go to `docs/implementation/backlog_uc_illustrator/UCe_drawing_framing.md`.

| Unit | What it builds | Criteria | Changes app files |
|---|---|---|---|
| U1 | Backend: the frame engine, storage, set/clear/get, one loading point, every output framed, the published change | 7 | yes |
| U2 | Screens: Frame in the large view (strip and AI review), the framing tool on the drawing, Place points on the framed drawing | 4 | yes |
| **Total** | | **11** | |

## Read first (whole milestone)
- Book `08D` §28.5, §18, §20.2; `10D` MC-27, MC-28.
- `master_plan_uc_illustrator.md` §4.3 (UCe), §4.4 (UCe), §4.5, §4.6, §5 UC11, §6 FR (FR.1–FR.6), §7 D15, D17.
- Code (backend): `crates/core/src/mechanisms/composition.rs` (`turned_frame` ~26, `validate` ~271, `pixel_rect`
  ~346), `crates/core/src/domain/composition.rs` (`CompositionValues`); `crates/infra/src/sqlite/ensure.rs`
  (`ensure_guide_set_tables` ~188, `export_shape` ~225, `not_on_piece` ~238); `crates/research/src/illustrator/
  {place.rs (stored_export_shape ~372, store_export_shape ~390, cleared_drawing ~1176, webp ~1286, compose_view ~1369),
  actions.rs (the drawing loads ~417, ~658, ~802, ~1292, ~1373, ~1473, ~1710, ~1768; points_set ~1423; points_get
  ~1464; render ~1747; store_redrawn), run.rs (result ~841, its load ~857), store.rs (put_illustration, DrawingChange
  ~973), api.rs (IllustratorApi ~209–230)}`; `apps/desktop/src-tauri/src/commands/illustrations.rs`
  (`illustration_points_get` ~351, `illustration_render` ~498).
- Code (window): `apps/desktop/src/features/workspace/{DimensionStage.tsx, PlacePoints.tsx, DimensionCard.tsx,
  drawingWords.ts}`, `features/form/ReviewDrawings.tsx` (UCd), `features/compose/{machine.ts (initialState ~166,
  reduce ~234), geometry.ts, ComposeFrame.tsx, Handles.tsx, StraightenControl.tsx, EditorToolbar.tsx,
  useComposeGesture.ts, ComposeStage.tsx}`, `services/illustrations.ts`, `services/compositions.ts`
  (`CompositionValues`, `Rect`), `lib/query/{keys.ts, reads.ts, readGuard.ts}`.
- Tests to copy from: `crates/research/tests/engine/{id2_after.rs (id3_c23 points), cr35_shape.rs (export shape)}`,
  `crates/testkit/tests/suite/illustrator/id2_commands.rs`, `apps/desktop/src/features/workspace/__tests__/
  cr35_frame_shown.test.tsx`, `features/compose/__tests__/`.

## Unit 1 — Backend

**Unit id:** `UCe·U1` · **Rows:** UCe·C1–C7 · **Changes app files:** yes

### Files
New: `crates/illustrate/src/frame.rs`, `crates/illustrate/tests/engine/uce_frame.rs`,
`crates/research/tests/engine/uce_framing.rs`, `crates/testkit/tests/suite/illustrator/uce_frame.rs`. Edited:
`crates/illustrate/src/lib.rs`, `crates/illustrate/tests/engine/main.rs`, `crates/infra/src/sqlite/ensure.rs`,
`crates/research/src/illustrator/{place.rs, actions.rs, run.rs, store.rs, api.rs}`, `crates/research/src/api_impl.rs`
(if the trait's impl lives there), `crates/research/tests/engine/main.rs`, `crates/testkit/tests/suite/illustrator/
mod.rs`, `crates/testkit/tests/suite/p01_storage_identity.rs`, `apps/desktop/src-tauri/src/commands/illustrations.rs`,
the command registration (`apps/desktop/src-tauri/src/lib.rs`, the `collect_commands!` list ~3368),
`apps/desktop/src/bindings.ts` (regenerated), `docs/guide/{02_architecture.md, 04_change_impact.md, 05_working.md}`.

### Core mechanisms (unit tests allowed; tested here through public functions)
- `frame::{frame_drawing, map_point, unmap_point, framed_size}` (FR.2) — C1.
- `place::framed_drawing` (FR.6), the one loading point — exercised by C3–C5.

### Ordered tasks
1. `frame.rs` (engine): MC-28's order on an RGBA layer; transparent where straighten uncovers the canvas; the crop by
   MC-27's pixel rule (re-implemented on the engine's own types, same rounding).
2. Storage: `illustrations.framing TEXT` in `ensure_guide_set_tables`; `place::{stored_framing, store_framing}` beside
   the export-shape pair; `put_illustration` (or the row type) carries `framing`; a delivered new drawing (`drawing_id`
   changes) writes `NULL`.
3. `place::framed_drawing` and every load site of FR.6 through it. Geometry rule: **`geometry` and `human_points` are
   stored in unframed coordinates**; at compose, model and human ends go through `map_point`; rule (extent, gap) lines
   are placed on the framed silhouette and stored back through `unmap_point`.
4. API and commands `illustration_frame_get/set/clear` (§4.4); set validates (`mechanisms::composition::validate` on
   the drawing's frame), stores, recomposes once (the value-change recomposition path, no queue), logs
   `illustrator.framed illustration=<id> calls=0`; a published session's row → `DrawingChange::Redrawn`.
5. `points_get` returns the framed layer's path and size and framed points; `points_set` unmaps.

### Criteria (7 criteria)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| UCe·C1(a) | `frame::frame_drawing` | a 400 × 200 layer with one opaque pixel at (300, 50); frame `{quarter_turns: 1, flip: false, straighten: 0, rect: (0, 0, 1, 1)}` | a 200 × 400 layer; the opaque pixel at (149, 300) (a quarter turn clockwise, MC-28) | FR.2; MC-28 |
| UCe·C1(b) | `frame_drawing`, `framed_size` | the 400 × 200 layer; rect (0.25, 0, 0.5, 1), no turn | 200 × 200, equal to `framed_size`; the pixel at (200, 50) | FR.2; MC-27 pixel rule |
| UCe·C1(c) | `map_point` / `unmap_point` | frames: turn 1 + flip horizontal + straighten 3° + rect (0.1, 0.1, 0.8, 0.8); 20 points across the crop | `unmap_point(map_point(p)) = p` within 1e-6 for every point; a point outside the crop → `map_point` `None` | FR.2 |
| UCe·C2(a) | app `illustration_frame_set` (testkit, `uce_frame.rs`) | a `to_check` approved drawing; framing JSON with a 90° turn and a crop | `Ok(())`; the row's `framing` stored; the card's WebP changes (new `webp_sha`); its size is the framed layer's plus the lines' frame; state still `to_check`, still approved; zero gateway calls; one `illustrator.framed … calls=0` line | 08D §28.5; FR.1, FR.2; D15 |
| UCe·C2(b) | same | a rect smaller than `MIN_RECT_FRACTION`; and an unknown id | `Err` code `invalid_value`, nothing stored; `Err` not found as the other illustration commands | FR.1 |
| UCe·C2(c) | same, no research engine | any frame command | `Err` code `research_unavailable` | §4.4; HD5 |
| UCe·C3(a) | research engine (`uce_framing.rs`) | a drawing with an `extent` bottom Width line; framing crops the left 20 % | the Width line's ends are on the framed silhouette's outermost columns (placed again, not shifted) | FR.2 outline lines |
| UCe·C3(b) | same | a `spots` line with model points and a human-placed line; framing turn 1 | both lines' composed ends = `map_point` of their stored ends (± 1 px); the stored `geometry`/`human_points` unchanged | FR.2 stored points move |
| UCe·C3(c) | same | a crop that leaves a model line's end outside | that line unplaced; the view `needs_points`; approval cleared as a value change clears it | FR.2; DI3.7 |
| UCe·C4(a) | `illustration_points_get` then `illustration_points_set` | a framed drawing (turn 1, crop) | `points_get` gives the framed layer's path, its width × height, and framed points; a `points_set` at framed (0.5, 0.5)–(0.7, 0.5) stores `unmap_point` of them; the next `points_get` gives (0.5, 0.5)–(0.7, 0.5) back (± 1e-6) | FR.2; FR.4 |
| UCe·C4(b) | `illustration_render` | the framed drawing | the PNG has the framed size (as `points_get`'s) | FR.4 |
| UCe·C4(c) | `illustration_keep_as_guide` | the framed drawing | the kept reference PNG has the framed layer's size; its geometry the framed points | FR.4; D17 |
| UCe·C4(d) | compose without framing | the same drawing before any framing; and after `illustration_frame_clear` | the WebP bytes after clear = the bytes before framing; `framing` NULL | FR.3; no-regression |
| UCe·C5(a) | research engine run | a framed drawing; a `place` run (value change) on the same drawing | `framing` kept; the new WebP framed | FR.3 |
| UCe·C5(b) | same | a `draw` (Redraw) run delivers a new drawing | `framing` NULL; the new WebP unframed | FR.3 |
| UCe·C6 | published session | `illustration_frame_set` on a drawing of a published session | the session's changes after publishing list "Dimension drawing redrawn" for that view (`DrawingChange::Redrawn`); the publish file built after it is the framed WebP | 08D §18, §28.5; FR.5, FR.4 |
| UCe·C7 | storage | a fresh database and one created before UCe (without `framing`) | both have `illustrations.framing`, NULL for existing rows; `p01_storage_identity` lists `"framing"` | §4.5 |

**Unit test commands:** `cargo test -p psm-illustrate --test engine uce_frame::` · `cargo test -p psm-research --test
engine uce_framing::` · `cargo test -p psm-testkit --test suite illustrator::uce_frame::` · `cargo test -p psm-testkit
--test suite p01_storage_identity` · `cargo test -p psm-desktop export_bindings` · `cargo test -p psm-research --test
engine id2_` · `cargo test -p psm-research --test engine cr35_shape::`.

## Unit 2 — Screens

**Unit id:** `UCe·U2` · **Rows:** UCe·C8–C11 · **Changes app files:** yes

### Files
New: `apps/desktop/src/features/workspace/DrawingFrameEditor.tsx`, `apps/desktop/src/features/workspace/__tests__/
uce_frame.test.tsx`. Edited: `apps/desktop/src/features/workspace/{DimensionStage.tsx, PlacePoints.tsx (only if it
needs the framed size from `points_get`), drawingWords.ts}`, `apps/desktop/src/services/illustrations.ts`,
`apps/desktop/src/lib/query/{keys.ts, reads.ts, readGuard.ts}`, `docs/guide/{01_product.md, 04_change_impact.md}`.

### Ordered tasks
1. Services: `illustrationFrameGet` (READ, `qk.drawingFrame(id)`, `reads.drawingFrame`), `illustrationFrameSet`,
   `illustrationFrameClear` (ACTION), filed in `readGuard.ts`.
2. `DrawingFrameEditor`: the drawing layer (`drawing_path`) on a stage sized like the large view, driven by
   `features/compose/machine.ts` (`initialState` from a `Composition`-shaped value built from the stored framing or the
   default, on a frame of the layer's width × height) with `ComposeFrame`, `Handles`, `StraightenControl`,
   `EditorToolbar` and `useComposeGesture` — the photo tool's controls and gestures, no second implementation.
   **Done** → one `illustrationFrameSet`; **Cancel** → nothing; **Reset framing** (toolbar's reset, when a framing is
   stored) → `illustrationFrameClear`.
3. `DimensionStage`: **Frame** beside the stage's actions when the card has a drawing (`illustration_id` and
   `webp_path`) and is not `drawing`/`queued`/`removed`; it opens the editor in place of the drawing; after Done the
   card reloads from the bridge (`illustrations_changed`). The AI review's section (UCd) gets it through the same
   `DimensionStage`.

### Criteria (4 criteria)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| UCe·C8 | rendered large view (strip), services mocked | a `to_check` card with a drawing; a `drawing` card; a `failed` card without a drawing | **Frame** shown on the first only; pressing it shows the framing tool with the photo tool's toolbar (turn, flip, straighten, the shape choices) over the drawing layer (`drawing_path` from `illustrationFrameGet`), no lines | 08D §28.5 "the same controls"; FR.1 |
| UCe·C9(a) | the framing tool | turn once, drag the crop's left handle in, press **Done** | `illustrationFrameSet` called once with JSON whose `quarter_turns` is 1 and `rect.x` > 0; the tool closes; no other illustration command | FR.1; D15 |
| UCe·C9(b) | same | change things, press **Cancel** | no frame command; the large view shows the drawing as before | 08D §28.5 |
| UCe·C9(c) | same | a stored framing; the tool's reset | `illustrationFrameClear` called once | FR.3 |
| UCe·C10 | Place points on a framed drawing | `illustrationPointsGet` mocked with the framed layer (200 × 400) and framed points | Place points shows that layer and size; a placed pair is sent in framed fractions (the backend unmaps, C4(a)) | FR.2, FR.4 |
| UCe·C11 | the AI review's Drawings section (UCd) | a listed `needs_check` drawing, its large view opened from the section | **Frame** shown there; pressing it opens the same tool inside the form's media column container | 08D §29 (Frame among the actions); RV.4 |

**Unit test commands:** `cd apps/desktop && npx vitest run src/features/workspace/__tests__/uce_frame.test.tsx` ·
`npx vitest run src/features/workspace src/features/form src/features/compose` · `npm run typecheck`.

## Amendments v2 (projection r0 L1–L15; these replace what they name)
- **Precondition (L14):** lane R (`feature/uc-review`) is merged into this branch and `bindings.ts` regenerated before
  this phase's implementer starts (the orchestrator does it).
- **U1 task 3 (L1)** is replaced by master plan FR.6 v2: one loader returns both layers; accept on unframed, map, place
  once on framed, store unmapped; every stored-geometry reader maps first.
- **`map_point` units (L2):** master plan §4.3 v2 (pixel-rule normalisation of the framed space; `None` only beyond
  1e-9 outside the crop, else clamped). C1(c) states that tolerance.
- **FR.3 (L3):** framing is cleared when `drawing_id` **or** `drawing_sha` changes. New row **UCe·C5(c)**:
  `illustration_use_other` on a framed `needs_check` drawing → `framing` NULL, its WebP unframed (by L4's observable).
- **Observable for framed vs unframed (L4):** C2(a), C5(a), C5(b), C5(c) set `illustrator.export.shape = as_drawn` and
  use a landscape layer; the outcome is the WebP's orientation: portrait after a 1-turn framing, landscape unframed. C2(a)
  replaces "its size is the framed layer's plus the lines' frame" with that; C5(a) may instead compare bytes with the WebP
  `frame_set` produced for the same framing.
- **C4(b) (L5):** `illustration_render` returns a WebP composed at `Frame::AsDrawn`; the outcome is portrait for a 1-turn
  framing of a landscape layer (landscape before it), its lines drawn from the mapped geometry.
- **C3(b) (L6):** the spots and human lines' stored ends are unchanged within 1e-6 px; `human_points` byte-equal (rule
  lines are placed again and stored again by design).
- **C2(a) (L7):** the stored `framing` is compared **parsed** with the input's values; the outcome also has **one
  `illustrations_changed` for the session** (L15).
- **U2 (L8):** the photo tool's controls live in `features/compose/CompositionSection.tsx`, not `EditorToolbar.tsx`.
  Perimeter adds `CompositionSection.tsx` and `useComposeGesture.ts` with a narrowing change only: the gesture takes
  `{ id, composition }`; the section's `photo` becomes optional and without it the Normal/Split segment and the output
  preview are hidden. C8 reads "the photo tool's controls (Shape, Rotate and flip, straighten)". The tests under
  `features/compose/__tests__/` stay green unchanged (the no-regression check).
- **Editor behaviour (L9, delegated and fixed here):** `CompositionSection`'s **Reset** clears: one
  `illustrationFrameClear` at once (only when a framing is stored), then the tool closes; `EditorToolbar`'s Revert keeps
  its photo meaning (back to the opening values, no call). The machine's `Save` effects are held and **Done** sends the
  last values once; Done with values equal to the opening ones sends nothing. Opening values with no framing stored:
  `{kind: normal, shape: original, orientation: named, quarter_turns: 0, flip: none, straighten: 0, rect: (0,0,1,1)}` on
  the layer's width × height. Words "Cancel" and "Reset framing" in `drawingWords.ts`. C9(c) reads: "a stored framing;
  the section's Reset → `illustrationFrameClear` called once; the tool closes".
- **Split (L10):** FR.1 kind `split` → `invalid_value`, nothing stored; added to C2(b)'s inputs.
- **Delegated (L11):** framed silhouette = `Mask::from_alpha(framed layer)`; bilinear resampling for straighten;
  transparent where straighten uncovers the canvas.
- **C1 fixtures (L12):** C1(a) uses `flip_horizontal: false`. C1(c) uses a 400 × 200 layer; its 20 points are framed
  points unmapped (each inside the crop), plus one point at (0.02, 0.02) of the unframed layer → `None`.
- **Measuring page (L13):** new row **UCe·C4(e)** (testkit): `measuring_drawings` for a session with a framed drawing
  returns the framed layer's size and framed points. C4(c) (Keep as guide) stays as a data row; the narrative must not
  name Keep as guide as how measuring shows framing.
- **Frame cache (L15, delegated):** `illustrationFrameSet`/`Clear` invalidate `qk.drawingFrame(id)` on success, or the
  editor reads it fresh on open.

## Files expected to change
As U1 and U2 **Files**.

## Delegated choices (implementer decides; record under Assumptions)
- How the editor feeds `machine.ts` a `Composition`-shaped value for a drawing (a small adapter in
  `DrawingFrameEditor.tsx`; `ComposeStage` takes a `Photo` and is not reused as is).
- The straighten fill: transparent (the drawing layer is RGBA; the composed WebP's background shows through).
- Whether `store_framing` sets `NULL` itself on a new `drawing_id` or `put_illustration` does it (C5(b) pins the
  outcome).
- Kept framing's revision handling: none (framing is not a 10D composition row; no `revision`, no Re-frame notice).

## Manual try-out (owner; this Mac, dev data; no AI key needed)
1. Open a session with a drawing, open the drawing large and press **Frame**.
2. Turn it, straighten it a little, crop it tighter, press **Done**: the drawing comes back framed with its lines and
   numbers sharp and level, at once, without "Drawing…".
3. Press **Frame** again and **Cancel**: nothing changes. Press **Place points**: you place on the framed drawing.
4. **Redraw** it: the new drawing comes back unframed.
5. On a published session, frame a drawing: the session shows "Dimension drawing redrawn" among the changes.

## Closing gate
Full gate (master plan §3), once.

## Guide files
`docs/guide/01_product.md` (Frame on a drawing), `02_architecture.md` (`frame.rs`, `framed_drawing`, the frame
commands), `04_change_impact.md` (append: every drawing load goes through `framed_drawing`; stored points are unframed),
`05_working.md` (`illustrator.framed`).

## Review log
- **Plan v2 (2026-12-16, orchestrator).** Projection r0 L1–L15 folded in (section Amendments v2); lane R merged first.
- **Merge done (2026-12-16, orchestrator).** `feature/uc-review` merged into this branch (L14); bindings regenerated
  (unchanged); L13 re-read on the merged tree: `measuring_drawings` (`crates/integrations/src/lib.rs` ~447) reads
  `points_get`, so C4(e) holds as written. Projection not repeated: r0 said no new projection is needed for the other rows.
- **2026-12-16 implement r1 (Claude Opus, `pipeline-implementer`).** Built U1: `psm_illustrate::frame` (`DrawingFrame`,
  `frame_drawing` with bilinear premultiplied resampling and transparent fill for straighten, `framed_size`,
  `map_point`/`unmap_point` in normalised units with the 1e-9 tolerance); the `illustrations.framing` column (fresh and
  older databases); `place::framed_drawing` → `FramedDrawing` (both layers, the frame, map/unmap of points, spots,
  parts, human points and stored geometry); every session-drawing reader goes through it (redraw lines/values/shape,
  not on piece, points get/set, keep as guide, render, the run's compose); `illustration_frame_get/_set/_clear`
  (`IllustratorApi::frame_*`, Tauri commands, bindings); framing cleared by `put_illustration` on a new `drawing_id` and
  by `swap_attempts` (Use other); `illustrator.framed illustration=<id> calls=0`. U2: `illustrationFrameGet` (READ,
  `qk.drawingFrame`), `illustrationFrameSet`/`Clear` (ACTION); `useComposeGesture` takes `ComposeSubject {id,
  composition}`; `CompositionSection` `photo` optional (+ `resetLabel`); `DrawingFrameEditor` (the photo tool on the
  unframed layer; Done/Cancel/Reset framing per L9); **Frame** in `DimensionStage` (strip and AI review). Guides 01, 02,
  04, 05. **Assumptions:** Frame offered (UI) and accepted (engine) for `to_check`/`needs_check`/`needs_points` with a
  WebP only (a subset of "not drawing/queued/removed": out of date and failed drawings are not framed); `frame_set`
  places from the latest answers (spots, example, model parts) so a model end cropped away comes back after a clear,
  while `settled_framed` (value changes, render) maps the stored geometry; a parts line whose any part end leaves the
  crop drops its model parts (human parts then rule); human points outside the crop are dropped for that composition;
  an unmappable stored line is unplaced (`no_outline` / `parts_not_found`); no revision for framing; Return in the tool
  = Done, Esc = Cancel; the tool's single-key shortcuts are not bound (the large view holds the workspace keys back);
  Loupe, Snapping, Copy/Paste framing work as in the photo tool (a pasted Split comes as Normal). **Deviations:** C1(b)'s
  fixture is impossible as written (rect (0.25, 0, 0.5, 1) keeps columns 100–299, so (300, 50) cannot land at
  (200, 50)); the test uses pixel (299, 50) → (199, 50). `CompositionSection` gains an optional `resetLabel` (the
  "Reset framing" words; photos unchanged) and `ComposeStage` exports `drawnBox` (reused, not copied); one CSS block in
  `workspace.css`. Declared re-derivations: `p01_storage_identity` and `id2_guide::id2_c1a` list `framing`;
  `id3_strip::id3_c20c` lists Frame among the large view's actions (08D §29). Closing fix: Use other's framing clear
  goes through the session key (the query-plan check flagged a scan). Tracker actor is the model that ran (the prompt
  said `codex`).
- **2026-12-16 review r1 (Opus, `pipeline-reviewer`): APPROVED_WITH_NOTES.** Gate: tracker IMPLEMENTED, checkpoints
  `3cdf6d60`, `f8e2a6cb`, `b7b99890` in `git log`. Perimeter: `git diff --stat 3cdf6d60^ b7b99890` = the handoff's
  declared files (the plan's file lists plus the disclosed `ComposeStage.tsx`, `workspace.css`, `id3_strip.test.tsx`,
  `id2_guide.rs`; `bindings.ts` lives at `src/services/`). Checks run once on that tree: `psm-illustrate uce_frame::`
  3 ok; `psm-research uce_framing::` 11 ok; research `id2_ cr35_shape:: id3_` 83 ok; testkit `illustrator::` 152 ok;
  `p01_storage_identity` 20 ok; desktop `id2_c29c` + `export_bindings` ok (bindings unchanged); clippy `-D warnings`,
  fmt, typecheck clean; vitest workspace + form + compose 101 files / 689 ok. The full-suite stamp stands (one
  `p29 c8b` render-job flake, unrelated). **Verified correct:** `frame.rs` matches MC-28 as `render.rs` does it (turn
  index map `(H0−1−y, x)`, flip after the turns in the turned frame, straighten `s = c + R(−θ)(p − c)`, MC-27 rounding);
  `map_point`/`unmap_point` are exact inverses (continuous turn `(h0−y, x)` agrees with the pixel-centre map; the
  forward straighten is the transpose); the C1(b) deviation is a real plan defect, and the corrected fixture tests the same
  rule. Every session-drawing reader goes through `framed_of`/`framed_drawing`: line changes, value changes, shape
  redraw, not on piece, points get/set, keep as guide, render, the run's compose. The model stages (check, spots,
  example) and accept stay on the unframed layer (FR.6 (1)). Geometry and `human_points` are stored unframed
  (`compose_framed` → `unmap_geometry`; `points_set` unmaps). FR.3: `put_illustration` clears on a new `drawing_id`,
  `swap_attempts` on Use other, and the run keeps the framing only for `delivery.existing` with the same `drawing_id`.
  C6 goes through `store_redrawn` → `DrawingChange::Redrawn`. `frame_set` validates with `mechanisms::composition::
  validate` on the PNG's size and refuses `split`. Tests read per row: each asserts the row's outcome at its boundary
  and would fail on a wrong one (portrait/landscape and byte equality for framed vs unframed; parsed framing; counts of
  the log line and the event; mapped points against `map_point` of the stored ends; the UI rows assert the exact call
  and its JSON). Assumptions: none contradicts 08D §28.5 (Frame on to check / needs check / needs points only is a
  narrowing reported to the owner). H1–H8: no external write, no RAW touched, the pixel work is the illustrator's own
  composition (08D) and adds nothing to photos, commands thin, no `psm-*` dependency in `psm-illustrate` (HD7).
  **Notes** (`backlog_uc_illustrator/UCe_drawing_framing.md`): (1) the photo tool's picture applies an odd turn + flip
  in the opposite order from the MC-28 renderers (pre-existing, now reaches drawings; read, not probed); (2) `frame_set`
  writes framing and the row in two transactions; (3) frameable states listed twice; (4) plan lesson on C1(b).
  Probe files: none (flow.md §4: no mutation probes).
