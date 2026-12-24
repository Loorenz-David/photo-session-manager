---
phase: DS4_sheet_lines
title: The sheet's engine, part 2: lines in fixed rows, numbers of one size that never overlap, one scale per group inside the safe area
difficulty: high
projection: done (r0 2026-12-24 AMENDMENTS_REQUIRED, no owner cards; L1–L14 folded in Amendments v2 by the orchestrator; no new round)
depends_on: [DS3_sheet_fit]
---
# DS4 — Lines, numbers and the safe area (book `08D` MC-DI9, MC-DI10; §32 points 8–10)

**Tracker:** APPROVED | 2026-12-25 | opus | re-review r2: F1 resolved as corrected (shortcut rows taken on `lines_on_sheet`'s output, same input as `lay_out`); perimeter = 3 allowed paths; illustrate 18 + 192, clippy, fmt, typecheck green; no blocking left; r1 notes stay in backlog.

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of `plans/DS3_sheet_fit.md` reads APPROVED.)

## Goal
Lines and numbers get one size and fixed rows on the sheet, numbers never touch the piece or each other, and a group's scale
is lowered until everything keeps 100 px from the edge.
**Not here:** which views form a group (DS1) or are drawn (DS6, DS7); the old layout (PC-6).

## Read first
`master_plan_sheet.md` §4.2, §5 (PC-6) · book `08D` MC-DI9, MC-DI10, §16, §21, §23, §24, §32 points 8–10 ·
`crates/illustrate/src/{layer.rs (line_svg, stacked_rows, Metrics), lines.rs (LineSpec, layout, place_parts), cross.rs}`,
`crates/illustrate/src/sheet/` (DS3), `crates/illustrate/tests/engine/{cr36_lines.rs, cr39_rows.rs, cr40_crossings.rs}`.

## Files expected to change
`crates/illustrate/src/sheet/{lines.rs, text.rs, scale.rs}` (new), `crates/illustrate/src/sheet/mod.rs`,
`crates/illustrate/src/{layer.rs, cross.rs, lines.rs}` (helpers made shareable, no change of output),
`crates/illustrate/tests/engine/main.rs`, `crates/illustrate/tests/engine/{ds4_lines.rs, ds4_scale.rs}` (new),
`docs/guide/{02_architecture.md, 03_rules_and_principles.md}`.

## Core mechanisms (the only functions that may have unit tests)
`sheet/lines.rs`: `sheet_rows`; `sheet/scale.rs`: `find_scale`.

## Tasks (in order)
1. `SheetMetrics`: 68 px, weight 500 written in the SVG so that Inter Medium is used, line 4, tick reach 12, rows 80 or 60 + 90.
2. `sheet_rows`: `beside` settled first, then rows 0, 1, 2… per side without holes; `distance` ignored; the parts of a line
   share a row; one bottom row on a standing view.
3. `number_box`: the real extent of the shaped text with its halo, turned with its line.
4. Placing, in the order and with the steps of MC-DI9; then the crossings are cut on the final positions.
5. `find_scale` per group (MC-DI10). A highlighted line (the large view) uses the same layout.
6. Guide.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| DS4·C1 | the sheet's SVG and pixels | one width line on a piece 1020 px wide and one on a piece 287 px wide | number font size 68, weight 500, stroke 4 in both; the drawn digits have the same height; the glyphs are Inter Medium's, not Regular's | MC-DI9, M-DI11 |
| DS4·C2 | `sheet_rows` | right lines in guide rows 0 and 3 with their own `distance`; an aligned line in row 1 | at 60 and 150 px from the box; the aligned line at 170 px along its normal | MC-DI9 |
| DS4·C3 | `sheet_rows` | two bottom lines and one top line, standing; the same seen from above | bottom 80, top 80, the second bottom line at top 170; from above: bottom 80 and 170, top 80 | MC-DI9 |
| DS4·C4 | the layout and the pixels | the number "180" at 0° and turned | the box holds every pixel of the number and its halo, and is at most 2 px larger on each side | MC-DI9, M-DI12 |
| DS4·C5(a) | the layout | four parts of 45 px in one row | no two number boxes, grown by 8 px, touch; the first number is at its middle | MC-DI9, M-DI12 |
| DS4·C5(b) | same | no free place along the row | the number moves outwards by 90 px, still clear | MC-DI9 |
| DS4·C6 | the layout with a silhouette | an Across line with room beside its middle; a floor clearance too low for its number; an opening narrower than its number | the nearest clear place, + before −; past the end nearer the edge; the other end when the first is outside the safe area; never on the silhouette | MC-DI9, M-DI12 |
| DS4·C7 | the drawn sheet | two lines crossing, one with its number moved | the cut is on the final positions; no line passes through a number box | MC-DI9, §24 |
| DS4·C8(a) | `find_scale` with a real layout | a group of two where only the second does not fit at 6.375 | one scale in whole hundredths; every pixel of both within 100…1499; at the next hundredth up one does not fit | MC-DI10, M-DI10 |
| DS4·C8(b) | same | a view with twelve rows, and a normal view | `TooManyLines` names the first; the other gets the scale it has alone | MC-DI10 |

## Delegated choices
- How the search avoids drawing every step (boxes first, pixels to confirm). The answer must equal the step-by-step one.

## Manual try-out
Nothing on screen.

## Guide files
`02_architecture.md` (the sheet's layout), `03_rules_and_principles.md` (§Dimension illustrator rules: positions and sizes are
fixed on the sheet, `distance` is not used there).

## Notes
- **Do not halve the interval** in the search: a smaller scale can move a number and stop fitting (MC-DI10).
- The estimates 0.42, 0.55 and 0.70 stay in the old files and are not used on the sheet.
- The two older engine suites `cr39_rows` and `cr40_crossings` must stay green unchanged.

## Review log
- **2026-12-25 implement r1 (opus, implementer).** Built `sheet/lines.rs` (`SheetMetrics::SHEET`, `sheet_rows`, `lines_on_sheet`,
  `lay_out`, `SheetLayout`/`SheetLine`/`SheetNumber`, `sheet_svg`, `draw_sheet`), `sheet/text.rs` (`number_box` → `OrientedBox`,
  measured once per label from usvg's stroke bbox of the shaped text, Inter weight 500, halo 6) and `sheet/scale.rs` (`ScaleView`,
  `ScalePiece`, `GroupScale`, `find_scale`, `draw_view`, `fits`). `cross::strokes` split into a thin wrapper and `cross::cut`
  (number boxes passed as a function; old output identical, `cr40_crossings` unchanged and green); `slash_ticks`,
  `extension_wholes`, `box_stretch` made `pub(crate)`; `sheet::fit::CONTAINER` made `pub(crate)` (fit.rs not in the file list:
  visibility only). `layer.rs` and `lines.rs` were not changed. Assumptions: numbers centred on their ink box (anchor offset
  from the measurement); "clear" rasterised on pixel centres; a bottom line moved to the top swaps `number_side` Above/Below as
  `land` does; every placed Outside line takes a row (also one without a label); Across "past the end" keeps the
  `number_side` shift and stops at the sheet's edge; `fits` also needs every stroke and box on the sheet; a group of sizeless
  views gets `scale: None` and lists one that does not fit in `too_many`; C6(b) uses a detail view (on a standing view
  a vertical "N cm" can never fit below the floor inside the safe area, so it would be C6(d)); C7 checks other lines' numbers
  only (§24 "another line's"). Shortcut of the search (A14): a try is skipped without drawing only when a straight Outside
  dimension line certainly paints a full pixel outside 100…1499 (or lies off the sheet), which `fits` would refuse too.
  Closing gate: `cargo test --workspace` run as three foreground commands (workspace without testkit; suite `p0`–`p6`;
  suite rest) because one command passes the 10-minute foreground limit; all green.
- **2026-12-25 review r1 (opus, pipeline-reviewer): CHANGES_REQUESTED.** Perimeter = the 12 declared paths of `7d084ed5`
  (fit.rs disclosed). Ran `cargo test -p psm-illustrate` (18 + 191 green, `ds4_*`, `cr36`, `cr39`, `cr40`, `ic1_c3b` included),
  `cargo clippy -p psm-illustrate --all-targets -D warnings`, `cargo fmt --check`: green; implementer's workspace stamp stands.
  Verified correct: C1–C7, C8(a), C8(b) each observe their outcome at their boundary and fail on a wrong one; MC-DI9 order of
  placing, + before −, Across end choice (equal → right/lower; other end when outside the safe area; first kept when both),
  outward 90 px steps from the start, gap rule A6, snapping A1, `cross::cut` split with old output identical; MC-DI10 search
  bounds (`s0`, largest hundredth below, smallest ≥ `s0/4`, never halving, `s0` without excluded views). H1–H8 hold.
  **F1 (B1, route production).** `scale.rs` `prepare` takes `sheet_rows(&view.lines)` on the stored lines, but `lay_out` takes
  its rows on `lines_on_sheet`'s output, where a line whose end the owner's crop removed is unplaced and leaves its row. The
  shortcut `surely_outside` then puts later lines one row (90 px) further out than they are drawn and refuses scales that fit.
  Probe (scratch test, removed): standing 160 × 71, crop to 0.9 width, right lines in guide rows 0 and 1 cut off, one in guide
  row 2: drawn at `s0` = 6.375 every pixel is within 100…1499, `find_scale` answers 5.72. Authority: A14 ("must equal the
  hundredth-by-hundredth search"), MC-DI10, §32 point 10 ("the largest value that fits"). Correction: take the shortcut's rows
  from the lines as `lines_on_sheet` leaves them (the crop does not depend on the scale), and add that case to
  `ds4_c8a`/`ds4_c8b` or a `ds4_c8c_` test at `find_scale`. Files: `crates/illustrate/src/sheet/scale.rs`,
  `crates/illustrate/tests/engine/ds4_scale.rs`, the plan's Tracker/Review log.
- **2026-12-25 fix 1 (opus, implementer): IMPLEMENTED.** F1: `Prepared` no longer keeps rows; `surely_outside` calls
  `sheet_rows` on the lines `lines_on_sheet` returns at that scale, the same input `lay_out` uses. New test
  `ds4_c8c_a_line_the_crop_removed_gives_up_its_row_in_the_search` (the reviewer's probe: 160 × 71, crop to 0.9 width, right
  lines in guide rows 0/1 cut off, one in row 2): failed before the fix (5.72), passes after (`Some(6.375)`, drawn pixels
  within 100…1499). Ran `cargo test -p psm-illustrate` (18 + 192), clippy `-D warnings`, `cargo fmt --check`,
  `npm run typecheck`: green. Only `psm-illustrate` changed, so no full suite.
- **2026-12-25 re-review r2 (opus, pipeline-reviewer): APPROVED.** Perimeter: `git show --stat 345ecd20` = `sheet/scale.rs`,
  `tests/engine/ds4_scale.rs`, this plan; exactly the files F1 allowed. F1 resolved as its correction said: `Prepared` keeps only
  `source_box`; `surely_outside` calls `sheet_rows(&lines, view.position)` on the `lines_on_sheet` output at the tried scale, the
  same call `draw_view` → `lay_out` makes (same `view.lines`, framing, drawing dimensions, position), so the shortcut and the
  drawing see the same rows. New `ds4_c8c_` observes at `find_scale` and asserts the exact scale `Some(s0)` with `too_many` empty
  plus `fits_on_sheet` at `s0`; it reproduces the r1 probe (r1 measured 5.72 on the old code), so it fails on the defect.
  Ran (one at a time, foreground): `cargo test -p psm-illustrate` (18 + 192 green, `ds4_c8a/b/c` included), clippy
  `--all-targets -D warnings` clean, `cargo fmt --all --check` exit 0, `npm run typecheck` exit 0. Triage: nothing blocking
  remains. Backlog notes of r1 stand (note 3's drift is now removed for rows; offsets are still a second copy).

## Amendments v2 (projection r0, 2026-12-24; orchestrator; these win over the text above where they differ)
Source: `handoffs/reviewer/handoff_DS4_sheet_lines_projection_r0.md`. Every entry takes the projection's recommended routing.

- **A1 (L1) Drawing functions.** `sheet/lines.rs` adds `sheet_svg(&SheetLayout) -> String` and
  `draw_sheet(piece: &RgbaImage, &SheetLayout) -> RgbaImage` (the placed piece from `place_piece`, lines rasterised over it).
  The line layer is snapped as `compose.rs` does (house look §16): alpha ≤ 127 dropped, nearest house colour, line pixels under
  a number become halo. "Non-transparent" in C8 therefore means alpha > 0 after snapping. DS7/DS8 call `draw_sheet`.
- **A2 (L2) `lay_out` contract.** `lay_out(piece: &RgbaImage /* sheet from place_piece */, fit: &Fit, position: Position,
  lines: &[DrawnLine] /* ends in sheet px via to_sheet; beside already landed */) -> SheetLayout`. Extent ends are set from the
  Fit's box edges inside `lay_out` (MC-DI8). The mask is the sheet piece's alpha > 127. Per line `SheetLayout` holds: sheet row,
  side, dimension segment(s), extension pieces, ticks, number `{centre, angle, box}` or none. Field names are delegated.
- **A3 (L3) Pixel convention.** Box = `Fit { x0, y0, width W', height H' }` measured edge to edge. Right x = `x0 + W' + 60 + 90r`;
  left x = `x0 − 60 − 90r`; bottom y = `y0 + H' + 80 + 90r` (standing: 1440 for r = 0); top y = `y0 − 80 − 90r`.
  Aligned: `80 + 90r` from the measured ends along the normal.
- **A4 (L4) C2 input replaced.** "Right lines in guide rows 0 and 3 with their own `distance` → at 60 and 150 px from the box;
  top: a straight line in guide row 0 and an aligned line in guide row 1 → straight at 80, aligned at 170 px along its normal."
  An aligned line counts in its side's rows.
- **A5 (L5) Order inside a side.** `sheet_rows` takes landed specs. Per side the order is (not moved before moved, guide `row`,
  guide line order), numbered 0, 1, 2… On a standing view the bottom lines after the first go to the top after all the top's
  own lines, in the same order. The parts of a `parts` line share a row.
- **A6 (L6) Gap around a number.** Gap = the number box's length along the line + 0.75 × 68, at most 0.8 × the line's length,
  centred on the number's final centre. No gap when `number_side` is set or the number is not on its line. The 0.42/0.55/0.70
  estimates are not used on the sheet.
- **A7 (L7) `number_box`.** The box is the stroke bbox of `Text::flattened()` (usvg 0.50 `text.rs:680,705`) with the halo
  (stroke 6), measured at 0°, then turned with the line: oriented `{centre, half, angle}`. C4 cases: 0°, 90° and 30°; "at most
  2 px larger" is measured in the box's own axes. "Clear" = no mask pixel and no earlier box inside the grown oriented box
  (rasterised). C1's fixture: `font-family="Inter" font-weight="500"` resolves to `Inter-Medium.ttf` (fontdb prefers typographic
  family); assert the face via usvg's glyph font id.
- **A8 (L8) C5 rewritten.** (a) Two parts long enough that sliding resolves: number 1 at its middle, number 2 at middle + k, with k
  computed and stated by the test from the boxes (smallest whole px that clears, + before −). (b) Top side, parts too short for any
  slide: number 2 at its middle, 90 px further out, inside the sheet. The outward move starts from the starting position (the middle,
  shifted by `number_side`).
- **A9 (L9) C6 split.** C6(a) Across line, room both sides at ±k: + wins. C6(b) floor clearance too low: past the end nearer the
  sheet edge. C6(c) opening narrower than the number: past an end. C6(d) the first end's place outside the safe area: the other end.
  Each case has its own drawn silhouette and an exact centre; "never on the silhouette" is asserted in every case. (Row count stays
  within flow's limit by counting C6 as one row with four cases.)
- **A10 (L10) C7 wording.** "No extension piece enters any number box grown by `CROSSING_CLEARANCE` × 4; the cut follows the moved
  number." Dimension lines, ticks and numbers are never cut (§24). How `cross::strokes` is split to take metrics, rows, layouts and
  boxes as inputs is delegated; `cr40_crossings` stays unchanged and green.
- **A11 (L11) `find_scale`.** `find_scale(views: &[ScaleView { id, size_cm, position, piece, lines }]) -> GroupScale { scale:
  Option<f64>, too_many: Vec<i64> }`. `s0` comes from `CONTAINER` inside it, computed without the excluded views. It tries whole
  hundredths downwards from `floor(s0 × 100) / 100`; the last value tried is the smallest whole hundredth ≥ `s0 / 4`; a view that
  does not fit even there goes to `too_many`, and the rest are searched again alone. C8(b): `too_many = [first]`, `scale` = the
  scale the other view gets alone.
- **A12 (L12) C8(a).** "At `s + 0.01`, or at `s0` when that is smaller, one view does not fit"; the fixture needs `s ≤ s0 − 0.02`.
- **A13 (L13) Old files.** `layer.rs`, `cross.rs`, `lines.rs` change only in visibility and extra parameters. The old callers'
  output stays byte-identical; `cr36_lines`, `cr39_rows`, `cr40_crossings`, `ic1_c3b_stacked_rows` stay unchanged and green.
- **A14 (L14) Search shortcut.** Still delegated; the result must equal the hundredth-by-hundredth search, and C8 checks pixels.
