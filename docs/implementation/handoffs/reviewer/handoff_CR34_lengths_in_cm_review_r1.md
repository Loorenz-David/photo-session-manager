---
plan: CR34_lengths_in_cm
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-09
actor: opus
---
# Review handoff: CR34_lengths_in_cm, round 1

**Gate.** The tracker showed `IMPLEMENTED`. The checkpoints d98fc80c, 7d93ace9, 35a80651, b0d273d5, 6d9c4470, 205b3c6d
(U1–U6) and the close 447b2d3e are all in `git log` on `feature/corrections-e13`. Passed.

**Verdict: APPROVED_WITH_NOTES.** No B1–B4 item was found.

## Verified correct
- **Perimeter.** `git show --stat` of each unit commit and of the close equals the handoff's declared files. The plan's
  file lists name fewer paths; each extra path is declared in the handoff: `api_impl.rs`, `browse.rs`, `write_table.rs`,
  the two css files, `cr34_put_fields.test.tsx`, the fixture edits (Deviations 1–6) and `readGuard.ts` (Deviation 7).
  No schema or migration file changed.
- **Checks (Review mode, run once each, one cargo command at a time).**

  | Command | Result |
  |---|---|
  | `cargo test -p psm-research --test engine -- cr34_` | 32 passed |
  | `cargo test -p psm-testkit --test suite -- cr34_decimal_list:: cr34_guide_fields::` | 20 passed |
  | `cargo test -p psm-core --lib mechanisms::` | 275 passed |
  | `npx vitest run src/features/form src/features/settings src/features/workspace src/phone` | 165 files / 1199 passed |
  | `cargo test -p psm-integrations --lib commerce::shopify::type_map::` | 11 passed (holds C1, C2(e)) |
  | `npx vitest run src/features/search/__tests__/cr34_put_fields.test.tsx` | 1 passed (holds C24(b)) |

  The implementer's full closing gate stands (workspace suite, clippy, fmt, sidecar stub, typecheck, `npm test`).
- **LC1 (U1).**
  - The type map: `list.number_decimal` → `DecimalList`. Writable through the shared `access_permits_write`. Other
    `list.*` stay `Reference`.
  - `from_platform_string`: strings kept, numbers as text, otherwise verbatim.
  - `canonicalize`: only arrays of decimal strings. Inclusive per-entry `min`/`max`, compared exactly; an overflow counts
    as out of bounds.
  - The rest: `core_definition` writes only the shop's bounds, canonical. `sameness` and `write_set` compare canonical
    entries. `takes_no_default` covers saved values and defaults. Research `map_output` fails the type.
  - Every `CoreType` match either has a deliberate arm or a wildcard whose behaviour LC names (`source_link`, the writer's
    text and visible filters, the search `value_from_text` → `map_output`).
- **LC2.** `fits` and `holds` work per entry, and `any_of` compares numbers. `template_rules` and `numeric_keys` treat
  the list as a number kind without a unit. TS `NUMBER_KINDS` matches.
- **LC3.**
  - `guide::fields` adds the `decimal` and `decimal_list` fields.
  - `length_keys` (IN subqueries over both guide tables) passed `cr32_query_plans` in the implementer's suite.
  - `form_get` marks only decimal and list fields and never stores the mark.
  - The search window's "Put in" reads stored definitions, so a bare number still works there (no regression).
- **LC4.**
  - The refusals: `NotADimensionField`, then `duplicate dimension <key>`. The same key is a no-op.
  - The store changes only `attribute_key` and `label` (the label rule as LC4 (c) says) and re-keys `values_snapshot`,
    all in one transaction.
  - It writes no `session_changes` row and no `change_seq`, and queues nothing.
- **LC5.** The `snapshot_value` shapes are right. `label_for` treats a string or an array as cm (a sum on a non-parts
  line) and never reads unit lengths for it.
- **LC6 and LC7 (a)–(d).**
  - `rule_allowed` and `new_line_spec`.
  - `place_parts` follows LC6 (f) exactly. When `m` = 0 the line is placed with no segments and the view does not wait.
  - `accept_parts`: a part with a rejected point is dropped, reversed ends are swapped, parts are sorted by start.
  - `stacked_rows`: the group shares one row, and the total goes one row out.
  - The spots input has one `Parts:` line per open line and never sends the count. A committed unit without `parts`
    reads as none.
  - The geometry entry and the reason texts match LC6 (h)–(j).
  - Part keys `<line>:<i>` are refused outside 1..=m.
  - `redraw_values` drops model parts on a recount and queues only under `may_queue`.
- **HD1.** Every segment and total label comes from the field's entries. The model only gives positions.
- **CR33 holds.** `grep -rn queue_illustrate crates/research/src` finds three automatic callers: `scan_session`,
  `redraw_lines` and `redraw_values`. Each is behind `auto && !published`. All other callers are person actions.
- **LC7 (e), LC8, LC9.**
  - The captions. `DecimalListInput` (comma read as a dot, bounds shown and not written, the last removal clears through
    `clearAttribute`). `cm` on `DecimalInput`.
  - The filters: `NO_DEFAULT`, `takesPresets`, `NOT_FILLABLE`, `researchFillable`.
  - The phone: `kind_of` and the `StartStep` list.
  - Research: `field_class` (Measured for a decimal guide length) and `descriptor` (other descriptors byte-identical).
    The measurement schema. `length_cm`, through the shared `tenths_in` (the Dimension output is unchanged).
  - The writer's `fact_text`.
- **Rows.** All 94 rows have a named test (`cr34_c<n><row>_…`) at the row's boundary, asserting the exact outcome. None
  asserts its own fixture or accepts several outcomes.
  - C11(a) compares `changed_at`, the WebP, state, approval, geometry and human points, so a redraw would fail it.
  - C16 asserts the exact reason texts. C18(b) checks the run kind and one more spots call. C18(d) checks the single
    log line.
  - The UI rows check the exact service calls (`toHaveBeenCalledExactlyOnceWith`).
  - C14(c) loops over the calls made. The row itself says "if any", and the loop still fails if a `Parts:` line is sent.
- **H1–H8.** Nothing is written to the shop outside publish's `write_set`. There is no RAW or pixel change. Shop names
  appear in core only in comments and test fixtures (H7). The new Tauri commands are thin (H8). There are no live
  services in the tests.
- **Guide (§7A).** Files 01–04 carry the plan's rows: "A new core type", "A guide length", "A new line rule", the glossary
  and the illustrator paragraph.
- **Assumptions 1–20.** None contradicts LC1–LC9 or the book. The ones that shape behaviour are told to the owner in the
  narrative.

## Findings
None blocking.

## Notes written to backlog
Written to `docs/implementation/backlog_corrections/CR34_lengths_in_cm.md`. The plan names this file for reviewer
notes, as CR33 did, so `backlog.md` was not used.
1. A field change makes `redraw_values` recompose once, with the same picture, for a session whose set leaves that line
   out. LC4 (e) is followed literally; only `changed_at` and a log line move.
2. Lesson for plans: LC4 (d) checks an Original field change against the Original only. A set's own dimension on the same
   field then appears twice in that set's guide.
3. Lesson for plans: the plan's try-out says a Repeated parts line appears when Extensions is added, but the person must
   add the line. The narrative's steps are corrected.
4. The phone list sends `1e3` and below-minimum entries. The Mac stores the list invalid. LC8 (i) did not ask for the
   check.
5. A displaced doc comment in `writer/input.rs` (`build`'s line now sits above `fact_text`).

## Lessons for the plans
- A field-change contract that rewrites stored snapshots should state which sessions' snapshots get the new key: those
  whose set in use shows the line, not every drawing on the view.
- Try-out steps that describe a screen effect ("a line appears") should be checked against the add paths the plan builds.

## Write perimeter
- `docs/implementation/plans/CR34_lengths_in_cm.md`: the Tracker line, and the Review log entry appended.
- `docs/implementation/narratives/CR34_lengths_in_cm.md`: rewritten. It was the planning-time draft; the steps are
  corrected.
- `docs/implementation/backlog_corrections/CR34_lengths_in_cm.md`: new.
- This handoff.
- No production or test file was edited. No probes (flow.md §4). No database or state was touched beyond the test runs'
  temporary stores. Nothing was committed.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
