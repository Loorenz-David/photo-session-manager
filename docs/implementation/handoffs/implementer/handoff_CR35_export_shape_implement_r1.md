---
plan: CR35_export_shape
role: implement
round: 1
state: DONE
date: 2026-12-09
actor: codex
---
# CR35 export shape — implement r1

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## What was built
The exported dimension drawing is square by default. Settings → Illustrator now offers seven exported shapes. The whole drawing, lines, numbers and border fit inside the selected frame, centred over transparency. A new drawing and a later redraw use the live setting and record the selected shape with the WebP. Changing the setting recomposes settled drawings of unpublished sessions without a model call and keeps their approval. Published sessions and sessions with a confirmed publish in progress are left alone. The card and large view show the exported frame. Reference drawings and the two non-export renders stay as drawn.

## Tests → criterion rows
All 31 rows have one boundary case named for that row:

| Rows | Test file and test IDs (`cr35_` prefix) |
|---|---|
| C1(a–g), C2(a–b) | `crates/illustrate/tests/engine/cr35_frame.rs`: `c1a_square`, `c1b_four_five`, `c1c_two_three`, `c1d_three_four`, `c1e_four_three`, `c1f_three_two`, `c1g_as_drawn`, `c2a_width_fit_whole`, `c2b_height_fit_whole` |
| C3(a–d) | `crates/research/src/illustrator/config.rs` unit tests: `c3a_default_shape`, `c3b_all_shapes_round_trip`, `c3c_invalid_shape_refused`, `c3d_damaged_shape_keeps_other_field` |
| C4(a–d), C5(a–b) | `crates/research/tests/engine/cr35_shape.rs`: `c4a_published_draw_uses_live_shape`, `c4b_value_redraw_uses_live_shape`, `c4c_points_use_live_shape`, `c4d_as_drawn_reaches_app`, `c5a_reference_render_as_drawn`, `c5b_highlight_render_as_drawn` |
| C6(a–c) | `apps/desktop/src/features/settings/__tests__/cr35_exported_shape.test.tsx`: `c6a_shows_shapes_in_order`, `c6b_saves_selected_shape`, `c6c_refusal_restores_shape` |
| C7(a–c), C8(a–b), C9(a–b) | `crates/research/tests/engine/cr35_shape.rs`: `c7a_unpublished_change_recomposes_and_keeps_approval`, `c7b_recompose_once_across_restart`, `c7c_published_unchanged`, `c8a_missing_slot_uses_square`, `c8b_out_of_date_not_reshaped`, `c9a_publish_under_way_waits`, `c9b_unreadable_drawing_skipped_other_recomposed` |
| C10(a–b) | `apps/desktop/src/features/workspace/__tests__/cr35_frame_shown.test.tsx`: `c10a_card_image_owns_checker`, `c10b_large_image_owns_checker` |

## Assumptions
- A malformed saved `export.shape` falls back independently to square, preserving other fields, as the book's tolerant-read rule requires.
- An empty old `lines_snapshot` retains the established GS.7 compatibility reading; a pre-CR35 WebP's default `export_shape` is `as_drawn`.
- An unreadable drawing leaves its previous WebP and shape for a later scan or a manual Redraw. The scan continues to the next drawing.

## Deviations
- The two unit perimeters share `actions.rs` and the research test file. `redraw_shape` and the initial C7–C9 tests were committed with U1 while wiring that shared file; U2's checkpoint contains the scan trigger, UI, guide and tightened U2 assertions.
- The inherited whole-slot default test in `id2_calls.rs` gained the new `export` field and updated field count; the plan explicitly permits whole-slot test updates. The declared engine literals and exact schema column lists gained their new fields.
- The full Rust suite stopped at three existing macOS Vision tests because Vision could not load Apple's ANE subject-lifting model. No Vision path was changed. The error is environmental, and the same three tests failed in the unit engine run; the other 87 engine tests passed.
- The required shape argument makes `compose_view` cross clippy's argument-count threshold. A single-function allow documents that boundary; no contract argument was made optional.

## Files changed
- Engine: `crates/illustrate/src/{compose.rs,cli.rs}`; `crates/illustrate/tests/engine/{main.rs,id1_render.rs,cr35_frame.rs}`.
- Research and schema: `crates/research/src/illustrator/{config.rs,place.rs,actions.rs,run.rs,trigger.rs}`; `crates/infra/src/sqlite/ensure.rs`; `crates/research/tests/engine/{main.rs,id2_calls.rs,cr35_shape.rs}`; `crates/testkit/tests/suite/{p01_storage_identity.rs,illustrator/id2_guide.rs}`.
- Window: `apps/desktop/src/features/settings/{IllustratorSection.tsx,__tests__/id3_illustrator_section.test.tsx,__tests__/cr35_exported_shape.test.tsx}`; `apps/desktop/src/features/workspace/{DimensionCard.tsx,DimensionStage.tsx,workspace.css,__tests__/cr35_frame_shown.test.tsx}`.
- Guide: `docs/guide/{01_product.md,02_architecture.md,03_rules_and_principles.md,04_change_impact.md,05_working.md}`; this plan's Tracker and Review log; this handoff.

## Checkpoint SHA
1. U1: `86944d18` — frame, live setting, recorded composition (with shared action code).
2. U2: `25db51cf` — change scan, card and large view, guide and U2 test tightening.
3. Closing correction and documents: the `CHECKPOINT (not approved):` commit that contains this handoff (see HEAD).

## Stamp
- `cargo test -p psm-illustrate --test engine`: 87 passed, 3 failed (`ic4_c4c`, `ic4_c4d`, `id1_c2b`), Apple's ANE model file could not load. All nine CR35 frame tests passed.
- `cargo test -p psm-research --lib illustrator::config`: 5 passed.
- `cargo test -p psm-research --test engine -- cr35_ id2_ ic1_style ic3_style cr33_ cr34_`: 132 passed, 1 inherited whole-slot count failed; corrected and its single failing case rerun green. U2's `cr35_ cr33_ id2_` run: 93 passed.
- `cargo test -p psm-testkit --test suite -- illustrator:: p01_storage_identity:: cr32_query_plans::`: 146 passed. U2's illustrator and query-plan run: 126 passed.
- Settings Vitest: 54 files / 318 tests passed. Workspace Vitest: 37 files / 248 tests passed. `npm run typecheck`: passed for each unit.
- Closing gate, in order: `npm run build` passed; `cargo test --workspace` stopped at the same three Vision model-load failures (other 87 engine tests passed); `cargo clippy --workspace --all-targets -- -D warnings` initially found the new required argument count, then passed after the narrow allow; `cargo fmt --all -- --check` passed; `npm run typecheck` passed; `npm test` passed (276 files / 1965 tests).
- After the closing gate, the C4(b) publish-history assertion was tightened and its single research test passed. `cargo fmt --all` applied formatting. No full-suite rerun.

## Manual try-out
1. On the work Mac, open Settings → Illustrator. Exported shape should read Square (1:1).
2. Open an unpublished session with a wide dimension drawing. After a few seconds the card should be square and retain its approval; the transparency checker should end at the drawing's frame. AI spending should not increase.
3. Open a published session with a drawing. It should keep its old shape and show no new Changed after publishing mark.
4. Change Exported shape to Portrait (4:5), then back to Square (1:1). Unpublished drawings should change shape without a new model call; published ones should stay as they were.
5. Change a dimension value on a published item. Its drawing should use the current shape, and that session should show Dimension drawing redrawn.
6. Publish an unpublished session with a drawing and inspect the square drawing in the shop.
