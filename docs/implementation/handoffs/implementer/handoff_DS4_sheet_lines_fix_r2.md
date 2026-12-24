---
plan: DS4_sheet_lines
role: fix
round: 2
state: DONE
date: 2026-12-25
actor: claude opus 5.5 (pipeline-implementer)
---
# DS4_sheet_lines — fix cycle 1 (round 2)

**Gate.** The plan's Tracker line read `CHANGES_REQUESTED` (review r1, 1 blocking finding). Passed.

## Finding → what changed → files
**F1 (B1, route production): the scale search's shortcut used rows from before the crop.**
- Before: `prepare` stored `sheet_rows(&view.lines, …)` on the stored lines. `lay_out` takes its rows on
  `lines_on_sheet`'s output, where a line whose end the owner's crop removed is unplaced and gives up its row. So
  `surely_outside` put later lines one row (90 px) further out than they are drawn, and `find_scale` could return a smaller
  scale than the hundredth-by-hundredth search.
- Change: `Prepared` keeps only `source_box`. `surely_outside` now calls `sheet_rows(&lines, view.position)` on the lines
  `lines_on_sheet` returns at that scale. That is the input `lay_out` uses, so the shortcut and the drawing see the same rows.
  This is the correction's first option ("call `sheet_rows` on the mapped lines inside `surely_outside`").
- Test: `ds4_c8c_a_line_the_crop_removed_gives_up_its_row_in_the_search` in `ds4_scale.rs` rebuilds the reviewer's probe:
  standing 160 × 71 cm, crop `rect = (0, 0, 0.9, 1)`, right lines in guide rows 0/1 with ends at x = 0.97/0.98, and one in
  guide row 2 at x = 0.8. It checks that the view drawn at `s0` = 6.375 keeps every pixel within 100…1499, and that
  `find_scale` returns `Some(6.375)`, no `too_many`. Before the fix it **failed** with `Some(5.72)`. After the fix it passes.
- Files: `crates/illustrate/src/sheet/scale.rs`, `crates/illustrate/tests/engine/ds4_scale.rs`,
  `docs/implementation/plans/DS4_sheet_lines.md` (Tracker line, Review log).

## Divergences
None. The correction was applied as written.

## Files changed
Declared write perimeter:
- `crates/illustrate/src/sheet/scale.rs`
- `crates/illustrate/tests/engine/ds4_scale.rs`
- `docs/implementation/plans/DS4_sheet_lines.md` (Tracker line and one Review log entry only)
- `docs/implementation/handoffs/implementer/handoff_DS4_sheet_lines_fix_r2.md` (this file, not in the checkpoint)

No probe files. No archgraph or other tool-recorded state.

## Checkpoint SHA
`345ecd20`: `CHECKPOINT (not approved): DS4_sheet_lines fix 1 — scale shortcut reads rows after the crop (F1)` (the 3 code and
plan paths above).

## Stamp
Commands ran one at a time in the foreground:
| Command | Result |
|---|---|
| `cargo test -p psm-illustrate --test engine ds4_scale::` (before the fix) | 2 passed, `ds4_c8c_` failed (5.72 vs 6.375), as expected |
| `cargo test -p psm-illustrate --test engine ds4_scale::` (after the fix) | 3 passed |
| `cargo test -p psm-illustrate` | lib 18 passed; engine 192 passed |
| `cargo clippy -p psm-illustrate --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | exit 0 |
| `npm run typecheck` (apps/desktop) | exit 0 |

No full suite: only `psm-illustrate` changed. That is not shared code (store, migrations, or services every phase uses).

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
