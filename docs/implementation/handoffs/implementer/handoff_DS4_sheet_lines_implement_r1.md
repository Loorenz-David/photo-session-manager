---
plan: DS4_sheet_lines
role: implement
round: 1
state: DONE
date: 2026-12-25
actor: claude opus 5.5 (pipeline-implementer)
---
# DS4_sheet_lines — implement r1

## What was built
On the 1600 × 1600 drawing sheet, every drawing's lines and numbers now have one size whatever the piece: numbers 68 px in
Inter Medium (the SVG asks for weight 500; before, Regular was drawn), lines 4 px, ticks 12 px, halo 6 px. Lines outside the
piece stand in fixed rows: 80 px above and below the box, 60 px left and right, aligned lines 80 px along their normal, and
90 px for each further row. The guide's per-line `distance` is ignored on the sheet (still stored). A standing view keeps
one line under the piece; any further bottom line goes above the piece, after the top's own lines.

Numbers never touch the piece or each other. Each number's box is the real extent of the shaped text with its halo, turned
with its line. A number starts at its line's middle and slides 1 px at a time (+ before −) to the first place where its box,
grown by 8 px, is clear. If an outside number finds no clear place along its line, it moves out 90 px at a time. An across
number goes past the end nearer the sheet's edge, or past the other end when the first place would leave the safe area. A
line keeps a gap only around a number that stands in it. Where lines cross, the guide-line cut is computed on the final
number positions.

A group of views gets one scale. It is `s0`, or else the first whole hundredth below it, going down one by one to a quarter of
`s0`, at which every drawn view keeps all its pixels from 100 to 1499. A view that never fits is reported as having too many
lines, and the rest of the group is searched again without it.

Engine only, in `crates/illustrate/src/sheet/`:
- `lines.rs`: `SheetMetrics`, `sheet_rows`, `lines_on_sheet`, `lay_out` → `SheetLayout { fit, position, lines: Vec<SheetLine> }`
  (per line: sheet row and side, whole dimension line, drawn segments, extension pieces, ticks, number `{label, centre,
  angle, on_line, extent}`), `sheet_svg`, `draw_sheet` (snapped as `compose` snaps).
- `text.rs`: `number_box` → `OrientedBox { centre, half, angle }`.
- `scale.rs`: `ScaleView`, `ScalePiece`, `GroupScale`, `find_scale`, `draw_view`, `fits`.

Nothing in the app calls these functions yet (DS7 will).

## Tests → criterion rows
| Row | Test (`crates/illustrate/tests/engine/`) | Boundary |
|---|---|---|
| DS4·C1 | `ds4_lines::ds4_c1_numbers_and_lines_one_size_on_every_piece` | SVG attributes (68, 500, Inter, stroke 4); usvg's shaped glyphs' face = `Inter-Medium`, weight 500; drawn digit height equal on the 1020 px and 287 px pieces (50 = 50) |
| DS4·C2 | `ds4_lines::ds4_c2_rows_at_fixed_distances_distance_ignored` | `sheet_rows` + `lay_out`: right rows 0 and 3 with own distance at +60 / +150 px; top straight at 80; aligned at 170 along its normal (A4 input) |
| DS4·C3 | `ds4_lines::ds4_c3_standing_bottom_one_row_from_above_more` | standing: bottom 80, top 80, second bottom at top 170; from above: bottom 80 and 170, top 80 |
| DS4·C4 | `ds4_lines::ds4_c4_number_box_holds_the_drawn_number_tightly` | "180" at 0°, −90° (vertical), 30°: every number/halo pixel inside the box; slack ≤ 2 px per side in the box's axes (measured 0.05–0.9) |
| DS4·C5(a) | `ds4_lines::ds4_c5a_parts_number_slides_to_the_first_clear_place` | number 1 at its middle; number 2 at middle + k, k = 58 computed by the test from the boxes |
| DS4·C5(b) | `ds4_lines::ds4_c5b_parts_too_short_number_moves_out_one_row` | top side: number 2 at its middle 90 px further out, inside the sheet, its line without gap |
| DS4·C6(a)–(d) | `ds4_lines::ds4_c6a_…`, `ds4_c6b_…`, `ds4_c6c_…`, `ds4_c6d_…` | own silhouette each; exact centre re-derived by the test; "never on the silhouette" in every case |
| DS4·C7 | `ds4_lines::ds4_c7_crossings_cut_on_the_final_number_positions` | no extension piece enters another line's number box grown by 8 px; the right line's guide line restarts exactly at the moved number's grown edge |
| DS4·C8(a) | `ds4_scale::ds4_c8a_one_scale_for_the_group_when_only_the_second_needs_it` | s = 6.31 (≤ s0 − 0.02), whole hundredths; both drawn files' pixels within 100…1499 (scanned by the test); at 6.32 one does not fit |
| DS4·C8(b) | `ds4_scale::ds4_c8b_too_many_lines_named_and_the_other_scaled_alone` | `too_many = [10]` (twelve rows, the widest view); `scale` = the other's scale alone (6.375, not the 5.1 of the pair) |

Core mechanism unit tests (inline): `sheet::lines::tests::sheet_rows_orders_sides_without_holes`,
`sheet::scale::tests::find_scale_counts_views_without_a_drawing_in_s0_only`.

## Assumptions
1. A number's centre is the centre of its measured box: the text anchor is offset by the measured ink centre so that the line
   passes through the box's middle (the old composition placed the baseline at `+0.35 × font`).
2. "Clear" and box pixels are read on pixel centres: a pixel belongs to a box when its centre lies inside (edges included).
   C5(a) and C6 state their expected positions by the same reading.
3. A standing view's bottom line moved to the top swaps `number_side` Above ↔ Below, as research's `land` does for a line that
   changes side. Its `extent` ends (placed by rule) become the top edge.
4. Every placed Outside line takes a row, also one without a label (unknown unit), because it is still drawn. The old
   `stacked_rows` skips unlabelled lines.
5. Across "past the end" keeps the `number_side` shift, steps 1 px along the axis, and stops at the sheet's edge. With no clear
   place at either end, the number stays at its start and the scale search decides.
6. `fits` also requires every stroke and number box to lie on the sheet, because a line drawn wholly off the canvas has no
   pixel to show it.
7. A group made only of views without a size (detail views keeping their proportions) gets `scale: None`. A view there that
   does not fit is listed in `too_many`, so no file breaks the margin.
8. `ScaleView.lines` carry their ends normalised on the unframed drawing (the stored geometry). `lines_on_sheet` maps them
   through `to_sheet`, and a line with an end the crop removed becomes unplaced.
9. C6(b) uses a detail view (box bottom at y = 1100). On a standing view, a vertical "N cm" number below the floor can never fit
   the safe area (240 px of room against a box ≈ 160 px + 8 px), so that case would be C6(d), not (b).
10. C7 checks the numbers of other lines only: §24 cuts "another line's" number, and segments of one parts line never cut each
    other (old rule, same id).
11. Delegated search shortcut (A14): a try is skipped without drawing only when a straight Outside dimension line, by itself,
    paints a full pixel outside 100…1499 or lies off the sheet. `fits` refuses that try too, so the result equals the
    hundredth-by-hundredth search.

## Deviations
- `crates/illustrate/src/sheet/fit.rs` (not in the plan's file list): only `CONTAINER` made `pub(crate)` so that `find_scale`
  takes `s0` from it (A11), with no second copy.
- `layer.rs` and the old `lines.rs` were not changed (not needed). In `cross.rs` the body of `strokes` moved into
  `cross::cut(ids, dimensions, strokes, lw, tick, number_stretch)`. `strokes` calls it with the old axis-aligned boxes, so its
  output is identical. `cr36_lines`, `cr39_rows`, `cr40_crossings` and `ic1_c3b_stacked_rows` are unchanged and green.
- Tracker actor written as `opus (implementer)`, not `codex`: this session ran on Claude Opus.
- The closing gate's `cargo test --workspace --no-fail-fast` ran as three foreground commands, because one command passes
  the 10-minute foreground limit. Together they cover every test once: `--workspace --exclude psm-testkit`; `-p psm-testkit --
  p0 … p6`; `-p psm-testkit -- --skip p0 … --skip p6`. Beforehand, `cargo test --workspace --no-run` built every program once.
- No older test changed its expected result, so there is no declared re-derivation.

## Files changed
New: `crates/illustrate/src/sheet/lines.rs`, `crates/illustrate/src/sheet/text.rs`, `crates/illustrate/src/sheet/scale.rs`,
`crates/illustrate/tests/engine/ds4_lines.rs`, `crates/illustrate/tests/engine/ds4_scale.rs`.
Changed: `crates/illustrate/src/sheet/mod.rs`, `crates/illustrate/src/sheet/fit.rs` (visibility), `crates/illustrate/src/cross.rs`,
`crates/illustrate/tests/engine/main.rs`, `docs/guide/02_architecture.md`, `docs/guide/03_rules_and_principles.md`,
`docs/implementation/plans/DS4_sheet_lines.md` (Tracker line, Review log).
This handoff (uncommitted; the runner commits it). No archgraph delta, no bindings, no storage.

## Checkpoint SHA
`7d084ed5` — CHECKPOINT (not approved): DS4_sheet_lines — sheet lines, rows, number boxes, scale search.

## Stamp
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | built (chunk-size warning only, as before) |
| `cargo test --workspace --exclude psm-testkit --no-fail-fast` | 25 programs ok (illustrate 18 + 191, research 360 + 803, core 460, …); 5 min 59 s |
| `cargo test -p psm-testkit --no-fail-fast -- p0 p1 p2 p3 p4 p5 p6` | 826 passed, 0 failed (camera modules p45–p63 included) |
| `cargo test -p psm-testkit --no-fail-fast -- --skip p0 … --skip p6` | 2 310 passed, 0 failed (3 136 in all) |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | exit 0 |
| `cd apps/desktop && npm run typecheck` | no errors |
| `cd apps/desktop && npm test` | 389 files, 2 676 tests passed |

The known camera/`ucn_settings_log` failures of master plan sheet §7 did not occur in this run.

## Manual try-out
Nothing appears on screen yet (plan: "Nothing on screen"); DS7 delivers drawings on the sheet. To see the engine work:
1. `cargo test -p psm-illustrate --test engine ds4_` runs the 13 DS4 behaviour tests (about 10 s).
2. To look at a sheet, add `std::fs::write("/tmp/sheet.png", psm_illustrate::sheet::png::sheet_png(&draw_sheet(&piece, &layout)))`
   to any `ds4_lines` test, run it, and open `/tmp/sheet.png`. Leave the line out of the commit.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
