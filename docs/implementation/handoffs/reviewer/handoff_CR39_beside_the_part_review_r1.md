---
plan: CR39_beside_the_part
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-10
actor: opus
---
# Handoff — CR39 A line can stand beside the part it measures (review r1)

Verdict **APPROVED_WITH_NOTES**. Nothing blocks under flow.md §5 (B1–B4). Four notes are in the backlog.

**Gate.** The plan's tracker read `IMPLEMENTED`. The checkpoints `c5dc7588` (U1), `7f45c220` (U2), `98ba5e6e` (U3) and
`460523a9` (closing) are in `git log` on `feature/settings-kit`.

## Verified correct
- **Perimeter.** `git show --stat` of each checkpoint matches the handoff's declared files per unit: U1 16 paths, U2 5,
  U3 22, closing 5. The closing commit's `setup.rs` change is only rustfmt layout of the setup call around
  `SETUP_INSTRUCTION`. The disclosed deviations are in the perimeter: `guide.rs` instead of `store.rs`, and the
  `pub(crate)` helpers in `va4a_setup_call.rs`.
- **Checks (Review mode, once each, in the foreground):**
  - `cargo test -p psm-core --lib domain::dimension_guide`: 11 ok. With the `cr39` filter, the three C1 tests ran: 3 ok.
  - `cargo test -p psm-illustrate --test engine -- cr39_`: 5 ok.
  - `cargo test -p psm-research --lib illustrator::place`: 11 ok, 6 of them cr39.
  - `cargo test -p psm-research --test engine -- cr39_ cr37_ va4a_`: 75 ok.
  - `npx vitest run src/features/settings/__tests__/cr39_beside_the_part.test.tsx`: 8 ok.
  - The implementer's full-suite stamp stands: workspace 4,122 passed, and clippy, fmt and typecheck exit 0. In
    `npm test`, the one failure is the known load-dependent `p33_split_grid` C4(d), in a file this phase does not
    touch.
- **BE1.** `beside` uses `skip_serializing_if = is_false` and the deserializer reads it with a default, so C1(a)'s old
  texts round-trip with no `beside` key. The refusal texts match §6 v25. `trimmed` keeps `beside`.
  `is_beside` = `beside && Outside && Straight`. The engine's `LineSpec` gains `beside` and `moved`, both with serde
  defaults.
- **BE2.** `reach`:
  - an up-down line uses rows `y0..=y0+round(0.02·(y1−y0))`, mean x;
  - a left-right line uses the rows with span ≥ `maxspan − max(1, round(0.02·(x1−x0)))`, mean y.

  `landed_side`:
  - compares `10·d` with `4·w` and `6·w` (exact);
  - an extent line with origin `rule` goes by reach, a parts line by its first `a` and last `b`, every other placed
    line by the midpoint of its ends;
  - an unplaced line, an empty mask or `w = 0` gives the fallback.
- **BE3.** `place_lines` re-places an extent line without human points on the landed side, and every other line keeps
  its ends. `land` sets `side` and `moved` only on the same axis. BE3 (d) holds: `parts_questions`,
  `spots_input_text` (`run.rs`) and `example::lines_for` read `place::line_spec` of the guide line, never a landed
  spec. Every caller of `place_lines` gets the landed spec: the run, `redraw_lines`, Place points, Try on,
  `settled_placements` and `lines_on_example`.
- **BE4.**
  - `geometry_json` writes `"side"` only when `spec.beside`, so fixed-side geometry is byte-identical (C4(c)).
  - `placements_from` lands a stored side through `land` and ignores it for a line that is not Beside.
  - `settled_placements` decides a Beside entry stored without a side: an extent rule line is placed fresh, any
    other line is landed from its kept ends.
- **BE5.** In `stacked_rows`, pass `moved = false` is the old walk unchanged (`continue` keeps the spec row, as the
  old `return` did). Pass `moved = true` starts at row 0. Groups and totals keep today's handling inside each pass.
- **BE6.** `lines_on_example` places through `place_lines` (for a line that is not Beside this equals the old
  `lines::place` call, since spots, parts, human points and values are empty) and fills `ExampleLine.side`.
  `published_drawn` is `pub` and draws `land(spec, example.side)`. Try on goes through `place_lines`.
- **BE7.** `side_free` drops `beside`, `side`, `row` and `number_side`. `changed_examples` and `pure_beside_switch`
  both use it. A published view is skipped only when all of these hold: the same line ids in order, the same
  dimensions, equal `side_free` specs and at least one `beside` changed. `trigger.rs` passes `published`.
  `redraw_values` lets a pending pure switch be composed by the next value change. C7(b) needs this, and on an
  unpublished session `redraw_lines` has already handled the switch. No `LAYOUT_VERSION` change.
- **BE8.** `set_line_set` stores the whole spec, and `marked` reports Changed when `beside` differs (C8(a)).
- **BE9.**
  - The schema's `beside` is `{"type":"boolean"}` and listed in `required`. `SETUP_INSTRUCTION` equals §6 v25 byte
    for byte, and the request sends it.
  - `accept_answer` keeps `beside` only for Outside.
  - The ensure step adds the column behind a `has_column` guard, so it is idempotent (H4). `DRAFT_JSON` and the
    upsert carry the column.
  - `draft_update` sets it. `draft_confirm` drops it for Across or Aligned before `validate`. `line_move` copies it.
- **BE10.**
  - The third option appears only for an Outside line that is not aligned, and the hint text matches §6 v25.
  - A fixed side sends `beside: undefined`, `number_side: undefined` and the first free row.
  - A draft sends `{beside: true}` or `{side, beside: false}`, and Across sends `beside: undefined`.
  - The undo `before` carries `beside`, and DTOs and bindings carry it.
- **Rows.** All 46 rows (C1(a)–C12(d)) have a test at the row's boundary that fails on a wrong outcome. For example,
  C6(c) would see a `place` run and an example call if `changed_examples` still compared the whole spec. C7(a) would
  see a new WebP if the published skip were missing. C3(c) would get `[0, 1]` with a one-pass walk.
- **Assumptions.** None contradicts book `08D` §23. (1) and (2) are product choices and keep today's window payloads
  and controls. (3)–(6) are fixture choices.
- **H1–H8.** The shop receives nothing new (H1), and no RAW file is touched (H2). There is no new pixel work beyond the
  illustrator's existing composition (H3). The ensure step is idempotent (H4). Nothing platform-specific enters core
  (H7). The Tauri commands only map DTO fields (H8). The suite uses fakes only.
- **Guide.** `02_architecture.md`, `03_rules_and_principles.md` and `04_change_impact.md` gained the rows the plan
  names.

## Findings
None blocking.

## Notes written to backlog
In `docs/implementation/backlog_corrections/CR39_beside_the_part.md`. The prompt names `backlog.md`; the plan names this
file, and CR37 and CR38 used it too.
1. Suppose a Beside line on a published session is switched off. At the next value redraw it keeps the ends it had
   landed on: it is drawn on the fixed side, but its extension lines start from the old side. BE4 (b)–(c) do not
   cover the switch-off, so this is a contract gap with a suggested fix.
2. C3(a) copies only `ic1_c3b`'s inputs. cr36's input is still guarded by `cr36_c4a`, unchanged.
3. C7(a) does not assert the stored lines snapshot. That outcome is not visible to the user today.
4. `land` mirrors all four number sides, while BE3 (c) names only the cross-axis pair. The line card cannot reach the
   other case.

## Lessons for the plans
- BE4 should state what a kept entry with a stored `"side"` becomes when its line is no longer Beside: the mirror of
  BE4 (c).
- BE7 (c) gives the result ("the next composition … draws the switch") but not the mechanism: `redraw_values` had to
  be opened for a pending pure switch. Name that seam in the plan's tasks.

## Probe declaration
No mutation probes (flow.md §4). No file was edited except this handoff, the plan's Tracker line and Review log, the
backlog file and the narrative. No database or state side effects outside the test harness's temporary stores.

⚠ OWNER DECISIONS REQUIRED (0): none.
