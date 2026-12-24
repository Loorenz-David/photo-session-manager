---
plan: DS4_sheet_lines
role: review
round: 2
verdict: APPROVED
state: DONE
date: 2026-12-25
actor: claude opus 5.5 (pipeline-reviewer)
---
# DS4_sheet_lines — re-review r2 (after fix 1)

**Review history.** r1 settled C1–C8(b), MC-DI9 placing order, gap/snapping rules, the `cross::cut` split, the MC-DI10 search
bounds and H1–H8; it raised one blocking finding, F1 (the search shortcut took its rows from the stored lines, before the crop).
This round re-checks only F1's seam.

**Gate.** Tracker read `IMPLEMENTED` with the fix-1 note; checkpoint `345ecd20` is in `git log`. Passed.

## Perimeter check
`git show --stat 345ecd20`: `crates/illustrate/src/sheet/scale.rs` (+5/−6), `crates/illustrate/tests/engine/ds4_scale.rs`
(+32), `docs/implementation/plans/DS4_sheet_lines.md` (Tracker line + one Review log entry). Exactly the files F1 allowed. Nothing
else changed; working tree was clean before the checks.

**Checks run (reviewer, tree `00f0293b`, one at a time, foreground):**
| Command | Result |
|---|---|
| `cargo test -p psm-illustrate` | lib 18 passed; engine 192 passed (`ds4_c8a`, `ds4_c8b`, `ds4_c8c` ok) |
| `cargo clippy -p psm-illustrate --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | exit 0 |
| `npm run typecheck` (apps/desktop) | exit 0 |
(The prompt's `psm-testkit --test suite` form does not apply: DS4's tests live in `psm-illustrate`'s `engine` test program. Only
`psm-illustrate` changed; no full suite, per §4A.)

## Findings resolved
**F1 — resolved as its correction said.** `Prepared` now holds only `source_box`; `surely_outside` computes
`sheet_rows(&lines, view.position)` on the `lines_on_sheet` output at the scale being tried. `draw_view` builds its lines with the
same call and arguments (`view.lines`, `piece.framing`, `piece.drawing.dimensions()`, the placed fit) and `lay_out` calls
`sheet_rows(lines, position)` on them, so the shortcut and the drawing now see the same rows; a crop-removed line is unplaced in
both and gives up its row. The new test `ds4_c8c_a_line_the_crop_removed_gives_up_its_row_in_the_search` is the r1 probe at the
`find_scale` boundary: it asserts the exact `GroupScale { scale: Some(s0), too_many: [] }` and that the view drawn at `s0` fits.
r1 measured 5.72 on the old code with this input, so the test fails on the defect. No divergence declared; none found.

**Changed seam read adversarially.** Rows are now recomputed per tried scale (cheap, and correct even if a future crop rule
depended on scale). `lines.iter().zip(&rows)` zips equal-length vectors (`sheet_rows` returns one entry per input line). The
remaining shortcut inputs (`fit(source_box, …)` placement, row offsets) were settled in r1. Nothing wrong seen in passing.

## Triage
| Item | Class | Why |
|---|---|---|
| — | — | No blocking item remains. |

## Remaining findings
None blocking. The r1 backlog notes (sizeless detail view in `too_many`; blank label gets a number; shortcut duplicates the row
offsets) stand in `docs/implementation/backlog.md`; note 3's row drift is removed by this fix, the offset copy remains. Carry-forward:
all three to DS7 (the switch-over phase), as already written there.

## Probe declaration
No probe files, no production edit, no state touched. Files written by this review: this handoff; the plan's Tracker line and
one Review log entry; `docs/implementation/narratives/DS4_sheet_lines.md`. Nothing committed.

## Lessons for the plans
- None new. r1's lesson (a delegated shortcut that must equal a reference search should name the reference's inputs) held: the fix
  was a one-line input change.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
