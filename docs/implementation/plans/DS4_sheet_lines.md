---
phase: DS4_sheet_lines
title: The sheet's engine, part 2: lines in fixed rows, numbers of one size that never overlap, one scale per group inside the safe area
difficulty: high
projection: yes
depends_on: [DS3_sheet_fit]
---
# DS4 — Lines, numbers and the safe area (book `08D` MC-DI9, MC-DI10; §32 points 8–10)

**Tracker:** NOT_STARTED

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
