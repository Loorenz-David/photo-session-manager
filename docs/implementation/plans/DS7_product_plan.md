---
phase: DS7_product_plan
title: One plan per product: drawings delivered on the sheet, recomposed together exactly when something they depend on changes, without a model call
difficulty: high
projection: done (r0 2026-12-25 AMENDMENTS_REQUIRED, no owner cards; L1–L19 folded in Amendments v2 by the orchestrator; no new round)
depends_on: [DS4_sheet_lines, DS6_waiting_for_sizes]
---
# DS7 — The product's plan (book `08D` MC-DI11; MC-DI7…MC-DI10 applied)

**Tracker:** APPROVED | 2026-12-25 | opus | review r1 APPROVED_WITH_NOTES: perimeter = the 32 committed paths (`ada49b35`); research 365 + 832 + 1, illustrate 19 + 192, suite `sheet:: illustrator:: cr28_kept_views:: tape::` 412/412, the 15 camera/settings-log modules 196/196 on their own; clippy, fmt, typecheck ok; six notes in `backlog.md`; handoff `handoff_DS7_product_plan_review_r1.md`.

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

- **2026-12-25 implement r1 (Claude Opus, `pipeline-implementer`; the prompt named `codex`).** Built as amended (A1–A19).
  Assumptions: the same scale by formula and by search gives different keys (PC-5's texts differ; harmless, a search only
  answers below `s0`); an action or run that cannot compose at its moment is stored with `''` and composed when the open run
  or the publish ends; the view with the most lines is asked first in the scale search (same answer, A9); a drawing file
  that cannot be read leaves that view as it is while the others go on (as CR35 C9b). Deviations: `fit.rs` changed for the
  A18 rim, which a straightened recorded drawing showed; `place::layout_outdated`, left without a caller, is removed.
  Older tests re-derived: listed with their book sentence in the handoff. No red baseline was captured.

- **2026-12-25 review r1 (Claude Opus, `pipeline-reviewer`): APPROVED_WITH_NOTES.** Verified by reading and by the runs in the
  Tracker line: one compose path (`recompose`) for the scan, hand actions and run results; files first, then one transaction guarded
  by `total_changes()`; the key holds every input MC-DI11 and PC-5 name; a published session moves only for a value, point, framing
  or drawing; open runs and a publish under way hold the session. C1–C8 each have a test at the row's boundary that fails on a wrong
  outcome. Re-derived older tests match the book sentences cited. H1–H8 hold. No blocking finding. Notes (backlog): re-keying of
  `size:` entries; a published session with a view still asked for follows the guide; a queued run that waits holds the session; a
  drawing asked for can be published with its old file until DS9; §7's known-module list lacks `p42`, `p43`; a stale comment.

## Amendments v2 (projection r0, 2026-12-25; orchestrator; these win over the text above where they differ)
Source: `handoffs/reviewer/handoff_DS7_product_plan_projection_r0.md`. Each entry takes the projection's recommended routing.

**Perimeter added:** `crates/integrations/src/lib.rs` (A3, A5), `crates/research/src/illustrator/sizes.rs` (A10, A11),
`crates/testkit/tests/suite/sheet/{mod.rs, ds7_after_publish.rs (new)}`, `crates/illustrate/src/sheet/fit.rs` (A18, rim fix
only), and any older test that asserts a delivered file (e.g. `crates/testkit/tests/suite/{tape/ucf_drawings.rs,
sheet/ds5_files.rs, cr28_kept_views.rs}`), each listed in the handoff.

- **A1 (L1) Value change vs guide change on a published session.** The scan first asks "did a value change since the last
  compose?", comparing only fields in that compose's lines snapshot or its Drawn at. Only a yes leads to `recompose_session`. The
  Drawn at values and counts are stored in `values_snapshot` under the reserved prefix `size:<key>`. For rows from before DS7 the
  first scan writes this baseline without touching the file.
- **A2 (L2) `sheet_key = ''` means "asked for, not composed yet"** (no new column). A hand action or run result that cannot
  compose now stores its inputs, keeps the old file and sets `''`. The scan treats `''` as the session's own change, published or
  not. NULL stays "never on the sheet".
- **A3 (L3) Asked again when a publish ends.** `ResearchObserver` notes the session on `PublishProgress` with step Done, Failed or
  Cancelled. C8(c) tests it in `crates/testkit/tests/suite/sheet/ds7_after_publish.rs`.
- **A4 (L4) Geometry in the key** is the geometry **as stored on the row**. After a recomposition, the new geometry and the key
  computed from it are written together; the inputs check (A6) compares the geometry that was read. C3's second scan includes a
  framed (straightened) view.
- **A5 (L5) Too many lines.** Stored as `sheet_key = 'too_many:' + key` (with the scale text of the `s0` tried), so it is tried
  again only when an input changes. `webp_sha` stays: NULL for a new view, the old file for a delivered one. Card state
  `too_many_lines` (master plan §4.5). `PublishDrawings::waiting` includes it. Hand actions stay allowed. C6 asserts the state.
- **A6 (L6) Inputs-unchanged check.** Read SQLite `total_changes()` on the app's connection before reading the inputs, and again
  first inside the write transaction. Equal → write. Different → leave the transaction and read the inputs again; the same → retry
  the write, else plan again. Files of a thrown-away plan are removed. Never call `for_session` inside `research_transaction`.
- **A7 (L7) Open runs.** While a run is open for the photo of **any** view that has a drawing, or one was just queued, the whole
  session waits; when the run ends (delivered, failed or cancelled) the session is asked again. A first run for a photo without a
  drawing does not hold the others. The `place`-queueing rules of `redraw_lines` and `redraw_values` stay; only their comparisons
  for composition go.
- **A8 (L8) A run's result.** The run always stores its drawing, points and ends. Normal case: drawing, rows and recomposed
  siblings in the run's one transaction; the run's own views `DrawingChange::Delivered`, siblings `Redrawn`. When it cannot
  compose: its rows are stored as DS6 stores a waiting view (drawing, no file) with `sheet_key = ''`; a delivered file is kept
  until the scan composes.
- **A9 (L9) Cost.** A scan draws nothing when nothing changed. Shortcut: if every drawn view's stored key equals its key at `s0`,
  the group is up to date. A shrunk group's search result is cached in memory by a hash of the group's inputs. Never accept "all
  keys match at some smaller `s`". Report in the handoff the measured time for one session and for a start-up scan.
- **A10 (L10) Published, old layout, value changed, nothing sizable.** The change sets `''` on rows that cannot be composed;
  `old_layout` becomes false; those views show their wait and count as not ready; files are kept. C8(d) tests it.
- **A11 (L11) DS6 notes.** (1) The MC-DI12 exception covers only files a publish has sent (in `frozen_illustrations` of a
  finished publish). (2) Points, marks and framing on a waiting view are stored with `''` and the old file kept.
- **A12 (L12) Rows that take part:** only `ToCheck`, `NeedsCheck` and `NeedsPoints` rows of views in the effective guide, with a
  drawing, are recomposed or count as "has a drawing" in the search. Other sized views still count in `s0` (MC-DI7).
- **A13 (L13) Views outside `scale_groups`:** (a) an unsized detail view and (b) a view without a container drawn from a chosen
  shot each form a group of their own; (a) keeps its proportions; (b) uses its own size and stands on the floor line. (c)
  `list_keys` = keys whose field definition is a list type.
- **A14 (L14) PC-5 extended:** scale text `none`, with W and H written `-`, for a view that keeps its proportions. Widest and
  tallest are taken after views with too many lines are set aside.
- **A15 (L15) Units of the ends.** Unmap the framing, then divide by the unframed drawing's size, before `lines_on_sheet`. C3 or
  C6 gains a placed (non-`extent`) line whose end lies on a known mark.
- **A16 (L16) Line spec in the key:** the spec without `distance`, in guide order, plus the printed numbers and the applied (not
  raw) marks.
- **A17 (L17) Exported shape.** DS7 removes `redraw_shape` and its call; DS8 removes the setting, `shape_seen` and the column
  writes. CR35 rows C4a–C4d, C7a–C7c, C8a, C8b, C9a and C9b are checked one by one and listed as re-derived.
- **A18 (L18) DS3/DS4 notes:** a detail view that does not fit gets `too_many_lines`; blank labels are filtered in research; the
  `surely_outside` shortcut stays. The 1 px dark rim is looked at once on a real sheet and reported; `sheet/fit.rs` may change
  for that fix only.
- **A19 (L19) Log lines:** `illustrator.sheet.fit` once per file stored; `illustrator.sheet.shrink` once per group stored below
  `s0`; both after the write.
- **Re-derivations added:** published sessions no longer follow a guide change (MC-DI11 wins over §18 point 1). Likely affected:
  `cr36_lines.rs` C21b, `cr39_beside_the_part.rs` C7a–C7c, testkit `cr41_lines_reach_drawings.rs` C1c, `ic2_sets.rs` `cr33_c2b`,
  and `cr40_cut_at_crossings.rs:142` (pins `LAYOUT_VERSION` 3). `compose_view` stays for As published until DS8.
- **Criteria restated.** C1: these views have no lines; trace adds M-DI11. C3: a test-database trigger makes the last row's update
  fail, so all three rows keep their old sha and key; without the trigger all three change, and a second scan writes nothing.
  C4: add "no scale" and "the same `s` by formula and by search". C5: the hook is a log line written after composing, outside the
  lock and before the write; the test's log writer changes the height there (hook only, not asserted). C6 split: (a) the second
  view forces a smaller scale, `s` read from both boxes, one `shrink` line; (b) one crowded view: `too_many_lines`, no file, the
  other at its own `s0`. C7: "untouched" = same sha, NULL key, same `change_seq`. C8 split: (a) the shown value; (b) a value used
  only by Drawn at; (c) under way, then ended, through the observer (testkit); (d) no view can be sized.
