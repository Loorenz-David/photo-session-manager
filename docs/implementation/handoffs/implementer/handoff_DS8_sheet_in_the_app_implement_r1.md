---
plan: DS8_sheet_in_the_app
role: implement
round: 1
state: DONE
date: 2026-12-25
actor: opus
---

# DS8 implementer handoff

The prompt names the actor `codex`; this session was Claude Opus.

## What was built

- **Large view.** `illustration_render` draws the delivered sheet, with or without a highlighted line or numbers. Without a
  highlight it is pixel for pixel the delivered file.
- **Place points.** The owner sees the sheet without its lines and puts points on it. They are stored as before, as shares of
  the uncropped drawing; points placed before this build stay on the same spot of the piece.
- **As published.** The example in Settings › Views is drawn on the sheet with the sample values. The other views' examples
  take part in the scale, as a product's drawings do. Try on's "As published" is each piece's own sheet.
- **Exported shape.** Whatever `illustrator.export` holds is read past and never refused, and no save of the settings keeps it.
  `ExportShape`, `IllustratorLive.shape_seen` and the reads and writes of `illustrations.export_shape` are gone; the column stays.
- **Second overall line.** `suggested_place`: a second width across the whole piece goes above it, a second height stays on the
  right, one row out. Used by `line_add`, `set_line_add` and the assistant's first proposal.

Code: `sheet_plan.rs` (`sheet_image`, `bare_sheet`, `BareSheet`, `GroupKeys`, `found_scale`), `actions.rs`, `setup.rs`.

## Tests → criterion rows

| Row | Test |
|---|---|
| C1 | `ds8_points::ds8_c1_a_point_put_on_the_sheet_comes_back_and_the_line_ends_on_it` |
| C2 | `ds8_points::ds8_c2_a_cropped_point_is_unplaced_and_older_points_stay_on_the_piece` |
| C3 | `ds8_points::ds8_c3_the_large_view_and_as_published_are_the_delivered_sheet` |
| C4 | `ds8_points::ds8_c4_reference_example_and_measuring_drawing_keep_their_bytes` |
| C5 | `ds8_shape::ds8_c5_the_exported_shape_is_ignored_and_dropped_at_the_next_save` |
| C6 | `ds8_points::ds8_c6_a_second_overall_line_is_added_on_the_free_side`; the assistant: `ds8_c6_the_assistant_proposes_a_second_width_above`; mechanism unit test `ds8_c6_second_overall_line_takes_the_free_side` (`mechanisms/dimension_guide.rs`) |

Limits of these tests:

- **C4** makes the expected bytes at test time with the old functions (`frame_drawing`, `webp_lossless`, `place::webp`), which
  this phase did not change. No bytes were recorded from the earlier build.
- **C3**'s highlight recolours, besides the line itself, a few soft-edge pixels (26 seen) of the other line's end ticks. It comes
  from the sheet engine's colour snapping and was not changed. No pixel is added or removed.
- **Try on**'s new picture has no pixel test of its own; `va5a_try_on` checks that the file exists.

### Older tests re-derived

| Tests | Reason |
|---|---|
| `cr35_shape.rs`: C4a, C4c, C4d, C5a, C5b, C7a–c, C8a removed; C4b, C8b, C9a, C9b kept without the shape | §32 point 1; C5a and C5b are answered by C4 and C3 |
| `config.rs` `cr35_c3a`–`c3d` removed; `id2_calls.rs` (one setting fewer) | MC-DI13 "Exported shape"; now C5 |
| `cr34_c17b`, `cr43_c1a`, `c1b`, `c1c`, `c1d`, `ucc_c9c`, `id3_c23`, `uce_c4a` | MC-DI8 "Points": points are places on the sheet |
| `cr34_c17a`, `ucc_c8c`, `c9a`, `c10a`, `va5a_c3a`, `uce_c3b`, `uce_c5a`–`c5c`; testkit `uce_frame.rs`, `ucf_drawings.rs` | they read the drawing layer, now `drawing_get` |
| `uce_c4b` | MC-DI13: the picture is the delivered sheet, always square |
| `ic1_c7a`, `ic1_c7b`, `ic2_c3e`, `cr41_c1d` | §32 point 8 |

## Assumptions

- **Place points uses the group's largest scale (`s0`)**, not the scale the lines may have pushed the drawings down to. The
  screen saves its lines one after another; if the piece shrank after the first, the next would land wrong. With many lines the
  piece can therefore look larger in Place points than in the delivered file. A "Drawn at" value changed while Place points is
  open still moves the piece under it.
- **A point put beside the cropped drawing** goes to the drawing's nearest edge, as the screen did before.
- **A view that cannot be sized now** is shown at its drawing's own proportions; one with too many lines at `s0`.
- **Try on's "As published"** is on the sheet too. MC-DI13 names As published without exception, and the guide's row said
  DS8 ends its use of the shape.
- **The side suggestion** counts lines across the whole piece (`extent`, Outside, not Beside). A line the owner draws by hand in
  Settings starts on the side the screen sends, so without the assistant a second width still starts below. Changing that in
  `draft_add` would also flip a chosen side on Undo. Sum lines keep their side.
- **Lines that cross** (the note in Settings and on Try on) are still found on the drawing's own shape, not on the sheet.

## Deviations

- **The measuring page needed its own read.** It took its picture from `illustration_points_get`, which now answers the sheet, and
  C4 keeps its bytes. New `IllustratorApi::drawing_get`; it touches `api.rs`, `api_impl.rs`, `integrations/src/lib.rs` and the
  test fake in `apps/desktop/src-tauri/src/lib.rs`, none of them in the plan's list.
- `integrations/src/lib.rs` is also where the saved settings are merged, so `export` is dropped there.
- `infra/src/sqlite/ensure.rs`: one comment. `docs/guide/01_product.md` and `05_working.md`: lines that described the setting.
- `run.rs` is in the plan's list and needed no change. `PlacePoints.tsx` is untouched.

## Found, not fixed

**An example taken from a piece is stored on white, not cleared.** `example_use` copies the piece's drawing file as it is, so
Settings › Views takes the whole picture as the piece's outline: end snapping and lines placed by their rule use its edges. It was so
before this phase. `example_render` clears such a drawing before it draws the sheet; the outline and the lines on the canvas do not.

## Files changed

Code: `crates/core/src/mechanisms/dimension_guide.rs`, `crates/core/src/services/dimension_guide.rs`,
`crates/infra/src/sqlite/ensure.rs`, `crates/integrations/src/lib.rs`, `crates/research/src/api_impl.rs`,
`crates/research/src/illustrator/{actions,api,config,place,setup,sheet_plan,trigger}.rs`, `apps/desktop/src-tauri/src/lib.rs`.

Tests: `crates/research/tests/engine/{ds8_points,ds8_shape}.rs` (new), `{main,cr34_parts,cr35_shape,cr43_place_points_parts,
ds7_plan,id2_after,id2_calls,ucc_accuracy,uce_framing,va5a_example_call}.rs` (`ds7_plan.rs`: helpers made visible, no test
changed); `crates/testkit/tests/suite/illustrator/{cr41_lines_reach_drawings,ic1_guide,ic2_sets,uce_frame}.rs`,
`crates/testkit/tests/suite/tape/ucf_drawings.rs`.

Documents: `docs/guide/{01_product,02_architecture,03_rules_and_principles,04_change_impact,05_working}.md`,
`docs/implementation/plans/DS8_sheet_in_the_app.md` (tracker line, review log), this file.

No mutation probes, no archgraph delta.

## Checkpoint SHA

The commit `CHECKPOINT (not approved): DS8_sheet_in_the_app implement r1` that contains this file (a file cannot hold its own
commit's SHA; `git log -1 -- <this file>` gives it).

## Stamp

| Command | Result |
|---|---|
| `npm run build` | passed |
| `cargo test --workspace` in three parts, `--no-fail-fast` | all crates green (`psm-research`: 361 + 830 + 1) except `psm-testkit`'s suite: 3 053 passed, 107 failed |
| the 15 failed modules, each run alone right after | all pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | first run: one naming complaint (`from_*` taking `self`); method renamed; second run passed |
| `cargo fmt --all -- --check` | passed |
| `npm run typecheck` · `npm test` | passed · 390 files, 2 678 tests |

The 15 modules, the known camera and settings-log ones: `p42_camera_runtime`, `p43_ftp_receiver`, `p45_sidecar_and_protocol`,
`p46_direct_camera_adapter`, `p48_camera_ownership`, `p49_capture_one_alongside`, `p50_camera_settings_and_support`,
`p51b_fingerprint_exact_confirm`, `p53_camera_upload_and_log`, `p54_camera_cable_and_take_back`, `p55_camera_setup_polish`,
`p57_camera_auto_take_back_and_run2_fixes`, `p60_take_back_and_self_healing`, `p63_final_check_fixes`, `ucn_settings_log`.

After the rename, `ds8_`, `uce_`, `cr43_` and `id3_c23` were run again: 26 passed. No command or DTO changed, so no bindings.

## Manual try-out

Not done in the running app by this session. The plan's three steps (3 minutes):

1. Open a drawing's large view: it is square, the piece on its floor line.
2. **Place points**: drag an end to a corner and save. The line ends there.
3. Settings › Dimensions › Views, a type with drawings: "As published" shows the same sheet. Try on's "As published" does too.

## ⚠ OWNER DECISIONS REQUIRED (0)

None.
