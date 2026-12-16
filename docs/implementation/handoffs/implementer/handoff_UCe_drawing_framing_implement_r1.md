---
plan: UCe_drawing_framing
role: implement
round: 1
state: DONE
date: 2026-12-16
actor: claude-opus-5.5 (pipeline-implementer)
---
# Handoff — UCe_drawing_framing, implement r1

## What was built
- **A drawing can be framed like a photo.** The drawing's large view (in the photo panel's Dimensions strip and in
  the form's AI review → Drawings) has **Frame** while the drawing is to check, needs check or needs points. It opens
  the photo framing tool in place of the drawing: the drawing alone (no lines, no numbers) on a stage the size of the
  large view, with the photo tool's panel (Revert, Loupe, Snapping, Copy/Paste framing; Shape, Turn frame, Rotate and
  flip, straighten, Nudge, Overlay; Centre, **Reset framing**, Done), the crop handles and the same drag, pinch and
  wheel gestures.
- **Done** stores the framing and recomposes the drawing at once, without any AI call and without "Drawing…": outline
  lines (extent, gap) are placed again on the framed drawing; spots, example and hand-placed points move through the
  same turn, flip, straighten and crop, so lines and numbers stay sharp and level. A model point the crop cuts away
  leaves its line for Place points (needs points). **Cancel** (or Esc) changes nothing; Done with nothing changed sends
  nothing. **Reset framing** removes a stored framing at once (the drawing comes back as drawn) and closes the tool.
- **Framed everywhere.** Place points works on the framed drawing as shown (points sent in framed fractions, stored
  unframed); the large view, the card, the measuring page, Keep as guide, the rendered previews, the exported WebP
  and Shopify all show the framed drawing. A new drawing (Redraw, a new run, Use other attempt) arrives unframed; a
  value change (place run) keeps the framing. Framing a drawing of a published session shows "Dimension drawing
  redrawn" among the changes after publishing, and the next publish sends the framed WebP.
- Code (U1): `crates/illustrate/src/frame.rs` (`DrawingFrame`, `frame_drawing`, `framed_size`, `map_point`,
  `unmap_point`); `illustrations.framing TEXT` (ensure + fresh); `place::framed_drawing` → `FramedDrawing` (both
  layers, frame, map/unmap of points, spots, parts, human points, stored geometry), `place_framed`, `compose_framed`,
  `settled_framed`, `restored_placements`, `parse_framing`, `store_framing`; every session-drawing reader in
  `actions.rs` and the run's compose in `run.rs` go through it; `IllustratorApi::{frame_get, frame_set, frame_clear}`;
  Tauri `illustration_frame_get/_set/_clear` + `DrawingFrameDto`; bindings regenerated; framing cleared in
  `put_illustration` (new `drawing_id`) and `swap_attempts` (Use other); log `illustrator.framed illustration=<id>
  calls=0`. (U2): `illustrationFrameGet` (READ, `qk.drawingFrame`, `reads.drawingFrame`), `illustrationFrameSet` /
  `illustrationFrameClear` (ACTION), filed in `readGuard.ts`; `useComposeGesture` takes `ComposeSubject = { id,
  composition }`; `CompositionSection` `photo` optional (no Normal | Split, no output preview without it) and an
  optional `resetLabel`; `ComposeStage` exports `drawnBox`; new `DrawingFrameEditor.tsx`; **Frame** in
  `DimensionStage.tsx`; `FRAME_WORDS` in `drawingWords.ts`; one CSS block in `workspace.css`.

## Tests → criterion rows
| Row | Test |
|---|---|
| UCe·C1(a) | `crates/illustrate/tests/engine/uce_frame.rs` `uce_c1a_quarter_turn_clockwise` |
| UCe·C1(b) | same file `uce_c1b_crop_by_the_pixel_rule` (fixture corrected, see Deviations) |
| UCe·C1(c) | same file `uce_c1c_map_and_unmap_are_inverse` (20 framed points unmapped and back within 1e-6; (0.02, 0.02) → `None`) |
| UCe·C2(a) | `crates/testkit/tests/suite/illustrator/uce_frame.rs` `uce_c2a_frame_set_recomposes_once_without_a_call` (framing stored, parsed equal; new `webp_sha`; portrait WebP after a 1-turn framing of a landscape layer (L4); `to_check`, approved; zero gateway calls; one `illustrator.framed … calls=0`; one `illustrations_changed`) |
| UCe·C2(b) | same file `uce_c2b_invalid_framings_and_unknown_ids_are_refused` (tiny rect and `split` → `invalid_value`, nothing stored; unknown id → not found) |
| UCe·C2(c) | `apps/desktop/src-tauri/src/lib.rs` `id2_c29c_illustrator_commands_without_the_engine_answer_research_unavailable` (the three frame commands added to its list) |
| UCe·C3(a) | `crates/research/tests/engine/uce_framing.rs` `uce_c3a_extent_line_placed_again_on_the_framed_silhouette` |
| UCe·C3(b) | same file `uce_c3b_stored_points_move_with_the_framing` |
| UCe·C3(c) | same file `uce_c3c_a_model_end_cropped_away_leaves_the_line_unplaced` |
| UCe·C4(a) | same file `uce_c4a_place_points_on_the_framed_drawing` |
| UCe·C4(b) | same file `uce_c4b_render_is_framed` |
| UCe·C4(c) | same file `uce_c4c_keep_as_guide_keeps_the_framed_drawing` |
| UCe·C4(d) | same file `uce_c4d_clearing_gives_the_same_bytes_as_before` |
| UCe·C4(e) | testkit `uce_frame.rs` `uce_c4e_measuring_drawings_are_framed` |
| UCe·C5(a) | research `uce_framing.rs` `uce_c5a_a_place_run_keeps_the_framing` |
| UCe·C5(b) | same file `uce_c5b_a_new_drawing_clears_the_framing` |
| UCe·C5(c) | same file `uce_c5c_use_other_attempt_clears_the_framing` |
| UCe·C6 | research `uce_c6_framing_a_published_drawing_is_a_redraw` (changes = `drawing_redrawn`) and testkit `uce_c6_published_framing_is_a_redraw_and_publishes_the_framed_webp` (staged file `VF-2310-dim-01-<framed sha12>.webp`) |
| UCe·C7 | testkit `uce_c7_framing_column_in_fresh_and_older_databases`; `p01_storage_identity` lists `framing` |
| UCe·C8 | `apps/desktop/src/features/workspace/__tests__/uce_frame.test.tsx` `uce_c8_frame_shows_on_a_drawing_that_can_be_framed_and_opens_the_photo_tool_on_the_drawing_layer` |
| UCe·C9(a) | same file `uce_c9a_turn_crop_and_done_sends_one_framing` |
| UCe·C9(b) | same file `uce_c9b_cancel_sends_nothing_and_the_drawing_shows_as_before` |
| UCe·C9(c) | same file `uce_c9c_reset_framing_clears_a_stored_framing_once_and_closes` |
| UCe·C10 | same file `uce_c10_place_points_shows_the_framed_layer_and_sends_framed_fractions` |
| UCe·C11 | same file `uce_c11_the_ai_reviews_large_view_offers_frame_and_opens_the_tool_in_the_form` |

No-regression: `features/compose/__tests__/` (27 test files) green unchanged after the gesture/section narrowing.

## Assumptions
- **Which drawings can be framed:** to check, needs check, needs points, with a WebP (engine `frameable`, UI
  `FRAMEABLE`). This is a subset of the plan's "not drawing/queued/removed": out-of-date and failed drawings are not
  offered Frame (their recomposition would move their state).
- **Placing on Done:** `frame_set` places from the latest answers (spots, example, model parts), so a model end the
  crop cut away comes back when the crop is widened or cleared; value changes and render (`settled_framed`) map the
  stored geometry. Approval is cleared only when the framing makes the view newly need points.
- A parts line whose any part end leaves the crop drops its model parts (human parts, then the rule, take over); a
  hand-placed point outside the crop is dropped for that composition (the line falls back); an unmappable stored line
  shows unplaced (`no_outline` / `parts_not_found`).
- Straighten fill transparent; resampling bilinear on premultiplied RGBA; framing has no revision (it is not a 10D
  composition row); no Re-frame notice.
- Editor: the machine's saves are held and Done sends the last values (`straighten ?? 0`); Return = Done; Esc =
  Cancel (the large view owns Esc); the tool's single-key shortcuts are not bound (the large view holds the workspace
  keys back and the gesture ignores keys while a dialog is open); Loupe, Snapping, Copy/Paste framing behave as in the
  photo tool (a pasted Split arrives as Normal); Reset framing with nothing stored just closes. After Done or Reset
  the frame and points keys are marked stale and the card reloads (`handlers.reload()` plus the bridge's
  `illustrations_changed`).

## Deviations
- **C1(b) fixture defect (plan):** rect (0.25, 0, 0.5, 1) keeps columns 100–299 of the 400 × 200 layer, so the pixel
  at (300, 50) is cut away and cannot land at (200, 50). The test plants (299, 50) and asserts it at (199, 50), opaque
  only there. Same rule, consistent fixture.
- **Perimeter beyond the plan's file list (small):** `CompositionSection` gains an optional `resetLabel` (the plan's
  "Reset framing" words need a place; photos still read "Reset"); `ComposeStage.tsx` exports `drawnBox` (reused rather
  than copied); `workspace.css` gets one 3-line block for the tool's layout.
- **Declared re-derivations of older tests:** `p01_storage_identity` and `illustrator::id2_guide::id2_c1a` (column
  lists + `framing`); `id3_strip::id3_c20c` (the large view's actions now include Frame, 08D §29).
- **Closing fix:** `swap_attempts`' framing clear first read `WHERE drawing_id=?1` (a scan the query-plan check
  `cr32_query_plans` flagged); it now goes through the session key.
- The prompt asked for actor `codex`; the session ran on Claude Opus, so the tracker and this handoff name it.

## Files changed
Write perimeter (all committed):
- U1 (`3cdf6d60`): `crates/illustrate/src/{frame.rs (new), lib.rs}`, `crates/illustrate/tests/engine/{main.rs,
  uce_frame.rs (new)}`, `crates/infra/src/sqlite/ensure.rs`, `crates/research/src/{store.rs, api_impl.rs}`,
  `crates/research/src/illustrator/{place.rs, actions.rs, run.rs, api.rs}`, `crates/research/tests/engine/{main.rs,
  uce_framing.rs (new)}`, `crates/testkit/tests/suite/illustrator/{mod.rs, uce_frame.rs (new)}`,
  `crates/testkit/tests/suite/p01_storage_identity.rs`, `apps/desktop/src-tauri/src/{commands/illustrations.rs,
  lib.rs}`, `apps/desktop/src/services/bindings.ts` (generated), `docs/guide/{02_architecture.md, 04_change_impact.md,
  05_working.md}`.
- U2 (`f8e2a6cb`): `apps/desktop/src/features/workspace/{DrawingFrameEditor.tsx (new), DimensionStage.tsx,
  drawingWords.ts, workspace.css}`, `apps/desktop/src/features/workspace/__tests__/{uce_frame.test.tsx (new),
  id3_strip.test.tsx}`, `apps/desktop/src/features/compose/{useComposeGesture.ts, CompositionSection.tsx,
  ComposeStage.tsx}`, `apps/desktop/src/services/illustrations.ts`, `apps/desktop/src/lib/query/{keys.ts, reads.ts,
  readGuard.ts}`, `docs/guide/{01_product.md, 04_change_impact.md}`.
- Closing commit: `crates/research/src/store.rs`, `crates/testkit/tests/suite/illustrator/id2_guide.rs`,
  `docs/implementation/plans/UCe_drawing_framing.md` (Tracker line + Review log only), this handoff.
- Tool-recorded state: none (no archgraph in this project). Mutation-probe files: none (no mutation regime).

## Checkpoint SHA
1. U1 — `3cdf6d60` CHECKPOINT (not approved): UCe U1 — framing a drawing, backend
2. U2 — `f8e2a6cb` CHECKPOINT (not approved): UCe U2 — framing a drawing, screens
3. Closing — the commit "CHECKPOINT (not approved): UCe closing gate — …" that adds this handoff (its SHA is the
   branch head after it).

## Stamp
| Command | Result |
|---|---|
| `cargo test --workspace` | every binary green except `psm-testkit` suite: 8 failures, both from this phase — `cr32_query_plans` (the scan above) and `id2_guide::id2_c1a` (column list). Fixed; re-ran `cr32_query_plans` (22 ok), `illustrator::` (152 ok), research `uce_framing::` (11 ok), then the whole suite: 2801 ok, 1 failed `p29_master_and_output_render::c8b_…` (`NotFound("job-2")`, a render-job timing flake under load: passed in the first full run and 3/3 alone; no drawing code involved). `cargo test --workspace --doc` ok. |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | clean |
| `npm run typecheck` | clean |
| `npm test` | 342 files / 2418 tests ok, 1 failed `p33_split_grid … C4(d)` (stage bar text under load); 2/2 green alone; untouched by this phase |

## Manual try-out
On this Mac with dev data (`PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev`), no AI key needed:
1. Open a session with a drawing, open the drawing large and press **Frame**.
2. Turn it, straighten it a little, crop it tighter, press **Done**: the drawing comes back framed with its lines and
   numbers sharp and level, at once, without "Drawing…".
3. Press **Frame** again and **Cancel**: nothing changes. Press **Place points**: you place on the framed drawing.
4. Press **Frame**, then **Reset framing**: the drawing comes back as drawn.
5. **Redraw** it: the new drawing comes back unframed.
6. On a published session, frame a drawing: the session shows "Dimension drawing redrawn" among the changes.
7. Open the form's AI review → Drawings, open a drawing that needs check: **Frame** is there and opens over the form's
   photo column.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
