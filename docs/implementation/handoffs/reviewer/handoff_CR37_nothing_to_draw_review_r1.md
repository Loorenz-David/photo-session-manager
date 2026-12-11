---
plan: CR37_nothing_to_draw
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-10
actor: opus
---
# Handoff — CR37 A line with nothing to draw never blocks a drawing (review r1)

Verdict **APPROVED_WITH_NOTES**. Nothing blocks under flow.md §5 (B1–B4). Four notes are in the backlog.
Gate: the tracker showed `IMPLEMENTED`, and checkpoints `579988f4`, `ac909171` and `ef6d0e88` are in `git log` on
`feature/settings-kit`. Passed.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Verified correct
- **Perimeter.** `git show --stat` of the three checkpoints matches the handoff's declared files:
  - U1: 10 paths.
  - U2: 16 paths.
  - Closing: 5 paths.

  The one path outside the plan is `apps/desktop/src/lib/query/readGuard.ts`. It is a declared deviation, required by
  the CR30 read guard. The declared test additions match "How to work this plan":
  - the `p01` / `id2_guide` column lists;
  - the `cr36_lines` contract assertion, made a `const` assert;
  - `BlockingFinish`;
  - the `id2_c29c` table.

  No vitest mock needed the new functions. Unchanged: `store.rs`, `core/src/mechanisms/illustrations.rs` and
  `services/publish.rs`.
- **Checks.** Run once each, in the Review mode, on the clean tree `dfa97dee`:

  | Check | Result |
  |---|---|
  | `cargo test -p psm-research --lib illustrator::place` | 5 passed |
  | `cargo test -p psm-research --test engine -- cr37_ va5a_ cr36_` | 66 passed |
  | `cargo test -p psm-testkit --test suite -- illustrator::` | 128 passed |
  | `npx vitest run src/features/workspace` | 38 files / 254 passed |

  The implementer's full-suite stamp stands: 4066 Rust tests, clippy, fmt, typecheck, and `npm test` 289 files / 2087.
- **NV1 (lines that count).**
  - `has_value` requires every key of `line_keys` in the snapshot; a sum line needs every member.
  - `counts` means a value and no mark that applies.
  - `compose_view` decides the state, the reason and "unknown unit" from the counted lines only, and draws counted lines
    only. The geometry and the values snapshot still cover every line.
  - `asked_line` picks the first example line, then the first line with a `first_unplaced_reason` text, then the first
    line.
  - The reason is built with `dimension_name`. `recomposed` fills missing labels from the fields, as the run's `go` does.
- **NV2 (no call for a line that does not count).** Every session caller asks counted lines only:
  - `go`: spots names and parts questions over the counted lines. Example lines are kept only when no mark applies and
    the line has a value.
  - `redraw_lines`' `unanswered`: changed examples that count, and `needed_spots` / `parts_questions` over the counted
    lines.

  The `lines_for` calls in `redraw_values` and in Place points place lines; they do not ask. Try on is the one caller
  that passes no marks.
- **Marks on every composition.**
  - Every `compose_view` caller passes the row's marks: the run's result passes the kept marks, `recomposed` the stored
    marks, the two actions the changed object, and Try on an empty set.
  - Every write of a composed WebP writes `kept_not_on_piece` in the same transaction: the run's result beside
    `lines_snapshot`, and `store_redrawn`.
  - `put_illustration`'s column list does not name `not_on_piece`.
- **NV3 (the value comes later).** A newly counted call line follows NV3 (a). With `may_queue`, one `place` run is
  queued and the view is skipped. Otherwise the view is recomposed now, and `withheld` is set when auto is on. Rule lines
  are drawn in the recompose.
- **NV4 (Not on this piece).**
  - The ensure step adds the column.
  - A mark applies only when its entry equals the line now and the measurement is not required (for a sum, no member
    required).
  - The actions refuse a removed row, a row with no WebP or drawing, a required line, and a repeated action.
    `NotFound` covers a line of another view.
  - A mark is kept through Redraw, value changes and a new photo. It is dropped at the first composition after its line
    changed.
- **NV5 (approval asked again).** `approved` becomes false on a transition into `needs_points` in three places:
  `redraw_values`, Show it again, and a `place` run's result. Not on this piece keeps approval.
- **NV6 (drawings from before).** `layout_outdated` is `v < 1 || (v < 2 && needs_points)`. ES4's guards are unchanged.
  Writing version 2 makes the recompose happen once.
- **NV7 (the card and the window).**
  - `unplaced` comes from the counted lines and the stored geometry.
  - `offer_not_on_piece` is set only on `needs_points`, when the asked line is not required.
  - `left_out` lists the marks that apply, in line order.
  - The DTO fields are absent when empty.
  - The commands are thin (H8), and the bindings are generated.
  - `actionsOf` and `LeftOutLines` work on the card and in the large view.
- **Rows.** Rows C1(a)–C11(b) each have a test at the row's boundary that fails on a wrong outcome. I checked them test
  by test against the handoff's map. A few sub-outcomes are asserted only indirectly (see the notes).
- **Hard constraints.** H1–H8 hold:
  - publishing is unchanged (H1);
  - no RAW is touched (H2);
  - composition is the existing illustrator render;
  - the recompose runs once, and a repeated action is refused (H4);
  - no core table is touched (H7);
  - the commands are thin (H8).

  No live service is used in tests.
- **Assumptions 1–5.** None contradicts book §22 or NV. Assumption 1 (answers found earlier are still used for
  placement) is NV1 (e). The narrative reports them in plain words.
- **Guide.** The four guide files were updated as the plan's "Guide files" asks.

## Findings
None blocking.

## Notes written to backlog
Written to `docs/implementation/backlog_corrections/CR37_nothing_to_draw.md`:
1. The run's result reads the marks before its write transaction, and the two actions do not refuse a row whose photo
   has an open run. An action taken while a run is working can be overwritten. Unlikely, because the card shows
   "drawing" during a run.
2. Four row sub-outcomes are not asserted directly: C5(a) geometry kept, C5(d) reason, C7(a) approved, C6(d) origin.
   Each is covered by the same code path elsewhere.
3. `cr37_c9a` checks the generated bindings text exactly. This is the over-engineering test's shape.
4. Lesson for plans: a unit that adds a service export should name `readGuard.ts`.

## Lessons for the plans
- Name `apps/desktop/src/lib/query/readGuard.ts` in any plan that adds a `src/services/*` export (note 4).
- A row that asks for a generated file's text should ask for the command name and arguments, not the exact line.

## Write perimeter (this session)
- `docs/implementation/plans/CR37_nothing_to_draw.md`: the Tracker line, and a new Review log entry "Review r1".
- `docs/implementation/backlog_corrections/CR37_nothing_to_draw.md`: new.
- `docs/implementation/narratives/CR37_nothing_to_draw.md`: written.
- This handoff.

No production or test file was edited. No mutation probes were run (flow.md §4). No database state was changed outside
the test harnesses. No commit was made.
