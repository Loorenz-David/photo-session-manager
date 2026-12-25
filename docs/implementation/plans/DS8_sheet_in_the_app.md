---
phase: DS8_sheet_in_the_app
title: Place points, the large view and As published use the sheet; the Exported shape setting ends; a second overall line is suggested on the free side
difficulty: normal
projection: no
depends_on: [DS7_product_plan]
---
# DS8 — The sheet in the app (book `08D` MC-DI8 "Points", MC-DI13, §32 points 1, 8)

**Tracker:** APPROVED | 2026-12-25 | opus | review r1 APPROVED_WITH_NOTES: perimeter = the 37 committed paths (`7895d2fb`); research 361 + 830 + 1, core, infra, integrations and desktop green, suite `illustrator:: tape:: sheet:: p01_storage_identity::` 417/417; clippy, fmt, typecheck ok; four notes in `backlog.md`; handoff `handoff_DS8_sheet_in_the_app_review_r1.md`.

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of `plans/DS7_product_plan.md` reads APPROVED.)

## Goal
Whatever the owner sees of a delivered drawing is the sheet: large view, highlight, Place points and As published. The
Exported shape setting stops having any effect and leaves the settings file.
**Not here:** removing the setting from the screen (DS10); publish (DS9); examples, reference drawings and the measuring
page (they keep the old composition).

## Read first
`master_plan_sheet.md` §5 (PC-6), §6 · book `08D` MC-DI8 "Points", MC-DI13 last points, §7.2, §20.5, §28.5, §32 point 8 ·
`crates/research/src/illustrator/{actions.rs (illustration_points_get, replace_points, illustration_render,
reference_render, reframe), setup.rs, example.rs, config.rs, api.rs (PlaceView)}`, `crates/integrations/src/lib.rs`
(`measuring_drawings`), `crates/core/src/services/dimension_guide.rs` (`line_add`), `crates/core/src/mechanisms/dimension_guide.rs`
(`starting_lines`, `next_free_row`), `apps/desktop/src/features/workspace/PlacePoints.tsx` (read only),
`crates/research/tests/engine/{cr35_shape.rs, uce_framing.rs, cr43_place_points_parts.rs}`.

## Files expected to change
`crates/research/src/illustrator/{actions.rs, setup.rs, config.rs, place.rs, run.rs, trigger.rs, sheet_plan.rs}`,
`crates/core/src/services/dimension_guide.rs`, `crates/core/src/mechanisms/dimension_guide.rs`,
`crates/research/tests/engine/{main.rs, cr35_shape.rs}`, `crates/research/tests/engine/{ds8_points.rs, ds8_shape.rs}` (new),
`docs/guide/{02_architecture.md, 03_rules_and_principles.md, 04_change_impact.md}`.

## Core mechanisms (the only functions that may have unit tests)
`mechanisms/dimension_guide.rs`: `starting_lines`, `next_free_row` or the function that replaces their choice of side.

## Tasks (in order)
1. `illustration_points_get` answers the sheet without lines (1600 × 1600) and ends normalised on it; `illustration_points_set`
   takes them back through `from_sheet`. What is stored keeps its present form.
2. `illustration_render` and "As published" compose with the sheet, highlight included.
3. `export.shape`: ignored whatever it holds, never refused, dropped at the next save. `ExportShape`, `redraw_shape` and
   `IllustratorLive.shape_seen` go.
4. A second overall line of one axis is suggested on top (width) or on the right (height) when a line is added to a view, and in
   the view assistant's proposal.
5. Guide.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| DS8·C1 | points get → set → get (service) | a drawing with a crop and 3° straighten; a point moved to a drawn mark | the point comes back within 1 px of where it was put; the delivered line ends on the mark within 1 px; zero calls | MC-DI8 |
| DS8·C2 | same | a line whose point the crop removed; points placed before this build | the first is listed without a place; the others lie on the same spot of the piece as before | MC-DI8 |
| DS8·C3 | `illustration_render` with one line highlighted; "As published" | the sideboard front | both 1600 × 1600 with the piece and numbers where the delivered file has them; the highlight changes colour only | §32 1, MC-DI13 |
| DS8·C4 | reference drawing, view example, measuring drawing | the bytes made before this phase (recorded by the test from the old functions) | the same bytes | MC-DI13, §20.5 |
| DS8·C5 | the settings slot | `export.shape` = `"16:9"`, `"4:5"`, a number; then a save of another field | read without an error and without effect; after the save the file has no `export`; the other fields are kept | MC-DI13, §32 1 |
| DS8·C6 | adding a line to a view (service) | a second width line; a second height line; the first of each | top; right, row 1; today's side for the first | §32 8 |

## Delegated choices
- Where the sheet without lines is kept (as `illustration_render`'s pictures are).

## Manual try-out (3 minutes)
1. Open a drawing's large view: it is square, the piece on its floor line.
2. **Place points**: drag an end to a corner and save. The line ends there.
3. Settings › Dimensions › Views, a type with drawings: "As published" shows the same sheet.

## Guide files
`02_architecture.md`, `03_rules_and_principles.md`, `04_change_impact.md` (remove the row "The exported shape").

## Notes
- **Re-derivations:** `cr35_shape.rs` rows on the shape's effect go, with §32 point 1 as the reason; its rows C5a and C5b
  (reference, highlight) are answered by C4 and C3 here. `config.rs` rows `cr35_c3a`–`c3d` become C5.
- `PlacePoints.tsx` should need no change. If it does, stop and say why: it is a screen, and DS10's.

## Review log

- **2026-12-25 implement r1 (Claude Opus, `pipeline-implementer`; the prompt named `codex`).** C1–C6 built, one test per row in
  `ds8_points.rs` and `ds8_shape.rs`, plus the mechanism's unit test and one for the assistant's proposal. Assumptions: Place
  points shows the piece at the group's `s0`, so it stands still while several lines are saved; Try on's "As published" is the
  sheet too; a line drawn by hand in Settings keeps the side it was drawn with; sums keep their side. Deviations: the measuring
  page has its own read (`IllustratorApi::drawing_get`), which touches `api.rs`, `api_impl.rs`, `integrations/src/lib.rs` and the
  desktop fake; `run.rs` needed no change. Older tests re-derived: listed with their book sentence in the handoff. No red
  baseline was captured.
- **2026-12-25 review r1 (Claude Opus, `pipeline-reviewer`): APPROVED_WITH_NOTES.** Verified by reading and by the runs in the Tracker
  line: Place points, the render, As published and Try on use the plan and engine calls of the delivered file; a point goes back
  through `from_sheet` and is stored in its present form; `export` is read past, not refused, and removed at the one place that merges
  a save; the old composition's files are untouched, and the measuring page has its own read; the second width goes above in
  `line_add`, `set_line_add` and the assistant's first proposal. All six rows have a test at their boundary that fails on a wrong
  outcome; the re-derived older tests each name their book sentence. No assumption contradicts the book. Notes: `backlog.md`.
