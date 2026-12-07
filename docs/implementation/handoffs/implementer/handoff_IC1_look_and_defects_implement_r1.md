---
plan: IC1_look_and_defects
role: implement
round: 1
state: DONE
date: 2026-12-07
actor: codex
---
# Handoff — IC1 look and defects, implement r1

Gate passed: intention RATIFIED, ID4 APPROVED, IC1 not APPROVED. Four units were implemented and checkpointed in order. The phase is blocked at the plan's C8(d) test perimeter: its required boundary is `psm_research_tool::run_with`, while the Unit 3 Files list does not permit the research-tool test file or crate. The existing in-perimeter test checks the guide service and unchanged store, but does not exercise that boundary. The owner need not answer a product question; the coordinator can correct the plan perimeter and run that test.

## What was built

- Redraws use the owner's cream, warm outline, grey and white palette. Catalogue lines have light strokes, slash ticks, a number in a line gap, bottom-to-top height text, and outward stacking when older lines share a place.
- The shipped style asks for no ground shadow and low quality. Saved untouched old defaults migrate on read and patch; custom choices stay.
- New guide views choose width below and height on the right by meaning. Add line uses the next free row; edits update the same line. A second line at a taken side and row is refused, including during import, with `line_place_taken` code and data.
- Choosing a photo, including the already active tile, closes the large drawing and Place points. Arrow keys move the workspace photo; review and delete keys stay held by the drawing. The action row does not shrink inside the large view.
- Updated the architecture, rules and change-impact guide for these behaviors.

## Tests → criterion rows

| Rows | Behavioral test or boundary |
|---|---|
| C1(a–d) | `crates/illustrate/tests/engine/ic1_look.rs::ic1_c1a` through `ic1_c1d` (decoded compose output) |
| C1(e) | `palette.rs::ic1_c1e_palette_snap` (core mechanism) |
| C2(a–e) | `ic1_look.rs::ic1_c2a` through `ic1_c2e` (composed output and SVG) |
| C3(a,c,d) | `ic1_look.rs::ic1_c3a`, `ic1_c3c`, `ic1_c3d`; C3(b) `layer.rs::ic1_c3b_stacked_rows` (core mechanism) |
| C4(a) | `id1_render.rs::ic1_c4a_shipped_style_matches_house_text`; C4(b,c) `crates/research/tests/engine/ic1_style.rs::ic1_c4b`, `ic1_c4c` |
| C5(a,b) | `ic1_style.rs::ic1_c5a`, `ic1_c5b`; C5(c–e) `crates/testkit/tests/suite/illustrator/ic1_settings.rs::ic1_c5c` through `ic1_c5e` |
| C6(a–c), C7(a–c), C8(a–d) | `crates/testkit/tests/suite/illustrator/ic1_guide.rs`, one `ic1_c*` test per row; C8(d) is at `DimensionGuideService::replace`, not its required `run_with` boundary |
| C6(d) | `mechanisms/dimension_guide.rs::ic1_c6d_height_words` (core mechanism) |
| C8(b) desktop answer | `apps/desktop/src-tauri/src/lib.rs::ic1_c8b_taken_place_command_error_code_and_data` |
| C9(a,b) | `apps/desktop/src/features/settings/__tests__/ic1_line_editor.test.tsx`, one test per row |
| C10(a–d), C11(a,b) | `apps/desktop/src/features/workspace/__tests__/ic1_large_view.test.tsx`, one test per row; jsdom reports computed zero lengths as `0` rather than `0px` |

Earlier rows were re-derived in `id1_lines`, `id1_render`, `id2_calls`, `id2_guide`, `id2_settings`, and `id3_line_editor`: prior intent is preserved with the new palette, line metrics, vertical label, default quality, and update semantics.

## Assumptions

- A counter passed from workspace state records each photo choice, including the same tile. Place points closes without a prompt because points are saved only on Done.
- The import uses a distinct `LinePlaceTakenInView` error so its message can name the view while `code_and_data` reports the same `line_place_taken` code and lower-case side as line edits.
- `medium` in old saved settings is treated as the old default and migrates to `low`; a later explicit `medium` remains. This follows the plan's resolved choice.

## Deviations

- C8(d)'s exact `psm_research_tool::run_with` test cannot be added within Unit 3's listed file perimeter. `ic1_c8d_duplicate_import_content_refused_before_store` instead proves refusal before a store write at the guide service. This is a B2 gap until the plan permits a research-tool boundary test.
- Re-derived `apps/desktop/src/features/settings/__tests__/id3_line_editor.test.tsx` to preserve its old intent, although that existing test file was omitted from Unit 3's Files list.
- After the one-time closing gate, the import refusal was upgraded from `invalid_value` to coded `line_place_taken`; only the affected guide module, research-tool tests, core check and focused clippy were rerun. The full gate was not repeated.
- The full Rust suite failed only at the existing Apple Vision model-load test, an environmental failure specifically anticipated by the plan.

## Files changed

- Engine: `crates/illustrate/src/{palette,compose,encode,layer,lines,lib,ports}.rs`; `crates/illustrate/tests/engine/{ic1_look,id1_lines,id1_render,main}.rs`.
- Settings and research: `crates/research/src/illustrator/config.rs`, `crates/research/tests/engine/{ic1_style,id2_calls,main}.rs`, `crates/integrations/src/lib.rs`, testkit `illustrator/{ic1_settings,id2_settings,mod}.rs`.
- Guide: `crates/core/src/{error,mechanisms/dimension_guide,mechanisms/mod,services/dimension_guide}.rs`; testkit `illustrator/{ic1_guide,id2_guide}.rs`; desktop commands and bindings; settings line editor and its `ic1_line_editor` and `id3_line_editor` tests.
- Large view: `apps/desktop/src/features/workspace/{DimensionStage,DimensionsStrip,PhotoPanel,WorkspacePage,useWorkspaceState}.tsx`, `workspace.css`, and `__tests__/ic1_large_view.test.tsx`.
- Guide and process: `docs/guide/{02_architecture,03_rules_and_principles,04_change_impact}.md`, this plan's tracker and review log, this handoff.

## Checkpoint SHA

1. U1 `b53194a6`
2. U2 `99d402d6`
3. U3 `79f14e36`
4. U4 `b1ecb3c1`

## Stamp

| Command | Result |
|---|---|
| Unit 1 focused tests/check/lint | All focused tests green after re-derived prior tests; the existing Vision cutout test failed when run with the full illustrate crate |
| Unit 2 focused Rust tests and clippy | Green |
| Unit 3 core, testkit illustrator, research-tool, desktop, settings UI, typecheck, clippy | Green |
| Unit 4 `cd apps/desktop && npx vitest run src/features/workspace` | 26 files, 191 tests passed |
| Unit 4 `npm run typecheck` | Passed |
| Closing `cd apps/desktop && npm run build` | Passed |
| Closing `cargo test --workspace` | Failed at `id1_clearing::id1_c2b_vision_cutout`: ANECF could not load `/System/Library/Frameworks/Vision.framework/Resources/subject_lifting_gen1_rev5_gv8dsz6vxu_multihead_int8.espresso.net`; 70 other illustrate engine tests passed before Cargo stopped |
| Closing `cargo clippy --workspace --all-targets -- -D warnings` | Passed |
| Closing `cargo fmt --all -- --check` | Passed before the import correction; `cargo fmt --all` applied formatting to that correction |
| Closing `cd apps/desktop && npm run typecheck` | Passed |
| Closing `cd apps/desktop && npm test` | 242 files, 1,775 tests passed |
| After import correction: `cargo test -p psm-testkit --test suite illustrator::ic1_guide::` | 10 passed |
| After import correction: `cargo test -p psm-research-tool` | 33 passed |
| After import correction: `cargo check -p psm-core`; `cargo clippy -p psm-core -p psm-testkit --all-targets -- -D warnings` | Passed |

## Manual try-out

1. Open a sideboard session with a drawing and press Redraw. The furniture has warm dark outlines, cream wood and grey handles without a ground shadow. The light dimension lines have slash ticks, larger numbers in gaps, and a height number reading bottom to top.
2. Settings → Dimensions → Sideboards: make a new view. Width starts below and Height on the right. Remove a side-view line; Add line for Height, then Depth. Move a line onto a taken side and row to see the refusal.
3. In a session, open a drawing large. Click a different photo tile, click the same tile, and press an arrow key on separate openings: each closes the drawing and shows the chosen photo. Shorten the window to confirm the drawing's buttons stay visible.
4. Settings → Illustrator shows the new style and low quality unless those settings were customized.

## ⚠ OWNER DECISIONS REQUIRED (0)

None. The coordinator can amend the test perimeter for C8(d); there is no product decision to make.

## Orchestrator note (2026-12-07)

State changed BLOCKED → DONE. The C8(d) perimeter was amended in the plan's Review log, and the boundary test
`crates/research-tool/tests/tool/id2_guide.rs::ic1_c8d_guide_set_refuses_two_lines_on_one_place` was added. It passes,
and the Vision test passes on the host (71/71 illustrate engine tests). Reviewers: map C8(d) to that test.
