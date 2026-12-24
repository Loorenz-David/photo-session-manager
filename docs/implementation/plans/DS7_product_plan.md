---
phase: DS7_product_plan
title: One plan per product: drawings delivered on the sheet, recomposed together exactly when something they depend on changes, without a model call
difficulty: high
projection: yes
depends_on: [DS4_sheet_lines, DS6_waiting_for_sizes]
---
# DS7 — The product's plan (book `08D` MC-DI11; MC-DI7…MC-DI10 applied)

**Tracker:** NOT_STARTED

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker lines of `plans/DS4_sheet_lines.md` and `plans/DS6_waiting_for_sizes.md` read APPROVED.)

## Goal
The drawings of a session are planned together, delivered as PNG sheets, and recomposed exactly when their sheet key changes:
all in one transaction, with no model call and approval kept.
**Not here:** Place points, the large view, As published and the Exported shape setting (DS8); publish and Redo (DS9).

## Read first
`master_plan_sheet.md` §4.3, §5 (PC-5, PC-7, PC-8) · book `08D` MC-DI10, MC-DI11, MC-DI12, §6, §18, §20 rule 4, §28 ·
`crates/research/src/illustrator/{place.rs (compose_view, compose_framed, LAYOUT_VERSION, layout_outdated, lines_snapshot),
actions.rs (recomposed, store_redrawn, lines_differ, redraw_lines, redraw_values, redraw_shape, reframe, replace_points,
mark_out_of_date), run.rs (result), trigger.rs (session_published, publish_under_way), sizes.rs}`,
`crates/illustrate/src/sheet/`, `crates/research/tests/engine/{cr33_published.rs, cr36_lines.rs, id2_after.rs, uce_framing.rs}`.

## Files expected to change
`crates/research/src/illustrator/{sheet_plan.rs, place.rs, actions.rs, run.rs, trigger.rs, api.rs}`,
`crates/research/src/store.rs`, `crates/research/tests/engine/main.rs`, `crates/research/tests/engine/ds7_plan.rs` (new),
the older suites that pin a delivered file's bytes, size or layout version (`crates/research/tests/engine/`,
`crates/testkit/tests/suite/illustrator/`: declared re-derivations), `docs/guide/{02_architecture.md,
03_rules_and_principles.md, 04_change_impact.md}`.

## Core mechanisms (the only functions that may have unit tests)
`sheet_plan.rs`: `sheet_key` and the pure part that builds `SheetPlan`.

## Tasks (in order)
1. `SheetPlan` from guide, `FieldValues`, and each view's drawing, geometry, framing and marks: groups (DS1), scale (DS4),
   position, layout. `TooManyLines` becomes that view's wait.
2. `sheet_key` with PC-5's scale text. `LAYOUT_VERSION = 4`, and `layout_outdated` compares with the constant.
3. `recompose_session`: plan; compose every view whose key differs; files first; then, in one transaction, check that the
   inputs are unchanged and write all rows (`webp_sha`, `file_format = png`, `sheet_key`). Inputs changed → throw away
   and plan again.
4. Every caller asks that one question: value, guide, set, framing, points, marks, a new drawing, start-up. The three
   `redraw_*` comparisons go for composition; what marks a drawing out of date for a new run stays.
5. A run's result goes through the same function, siblings included.
6. Published sessions as MC-DI11 says; one with a publish under way is left until it ends, then asked again.
7. The two log lines `illustrator.sheet.fit` (warning past 1.15) and `illustrator.sheet.shrink`. Guide.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| DS7·C1 | runs with fakes; the files' pixels | sideboard front, side and top; the extending table | each file 1600 × 1600 PNG; boxes of master plan §4.6 ± 1 px; feet at y 1360 ± 1, top views centred at (800, 800) ± 1 | M-DI8, M-DI9, MC-DI7 |
| DS7·C2 | a value write | depth 45 → 50 on the sideboard, all three delivered and approved | side and top recomposed, the front (its key has no depth) untouched; zero calls; approval kept | MC-DI11, M-DI13 |
| DS7·C3 | same, with a reader between the writes | width 160 → 200 | all three change in one transaction: no read sees two scales; a second scan changes nothing | MC-DI11, M-DI13 |
| DS7·C4 | `sheet_key` (table) | the same input twice; then one change each of: position kind, scale, width, height, drawing, framing, a line's side, a number, a point, a mark, the version; a line's `distance`; a field no view uses | equal; different for each; equal; equal | MC-DI11, MC-DI9, PC-5, M-DI13 |
| DS7·C5 | recomposition with a value written while it composes | height changed between compose and store | the first result is not stored; the stored files show the new height | MC-DI11, M-DI13 |
| DS7·C6 | a run that brings the second view of a group | the new view forces a smaller scale; a view with too many lines | the first view recomposed at the same scale in the same transaction and one `illustrator.sheet.shrink` line; "Too many lines to fit the sheet" on that card, no file, the others computed without it | MC-DI10, MC-DI11, M-DI10 |
| DS7·C7 | start-up scan | an unpublished and a published session, both on layout 3 | the first is recomposed with zero calls and approval kept; the second untouched, also after a guide change | MC-DI11, M-DI13 |
| DS7·C8 | a value write on a published session | one of three drawings shows the value; the same with a publish under way | all three go onto the sheet and the session is "changed after publishing"; under way: nothing until it ends, then the same | MC-DI11, MC-DI12, M-DI13 |

## Delegated choices
- How often a changed input is planned again before it is left to the next scan (at least 3 times).

## Manual try-out (5 minutes; dev app; a session whose drawings exist, so nothing is paid)
1. Open a sideboard with a front and a side drawing whose sizes are confirmed.
2. The two cards show the same height and stand on the same line.
3. Change the width in the product form: both drawings change together; the approval mark stays.

## Guide files
`02_architecture.md` (plan, key, one transaction), `03_rules_and_principles.md` (a delivered drawing changes exactly when its key
does), `04_change_impact.md` (rows "Line placement and sum lines", "A guide line cut where lines cross", the exported shape).

## Notes
- **Compute C2 from the key, not from habit:** with width 160 the scale stays 6.375, so the front's key is unchanged.
- **Re-derivations expected:** CR33, CR35, CR36, ID2 and UCe rows that pin a WebP, its size, or the per-view recomposition.
  CR35's exported-shape rows are changed here only where a delivered file is asserted; the setting ends in DS8.
- `export_shape` is no longer read for a delivered file from here on.

## Review log
