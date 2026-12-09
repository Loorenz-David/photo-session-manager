---
plan: VA3a_views_backend
role: review
round: 2
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-10
actor: opus
---
# VA3a — The Views backend — re-review r2 (after fix 1)

**Verdict: APPROVED_WITH_NOTES.** Review r1's four blocking findings (F1–F4, all route `production`) are resolved as their
corrections said. There are no divergences. The perimeter is exact and every check is green. No blocking item remains,
so nothing needed triage. The milestone carries r1's 12 notes (backlog) and adds no new note. Tracker → `APPROVED`.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. The fix's one judgment call (the name for an unknown unit in As published) is reported in the narrative's
"Choices made for you".

## Review history
r1 settled the whole milestone except F1–F4: perimeter, checks, reading checks, LX/engine, SR/EX, reads, DR,
commands/window, guide pages and H1–H8 (see the r1 handoff's "Verified correct"). This round re-verifies only the fix's
seam.

## Gate
The Tracker line read `IMPLEMENTED` with a fix-1 note. Checkpoint `004bb321` (`CHECKPOINT (not approved): VA3a fix 1 …`)
exists. Gate passed.

## Perimeter check
- `git show --stat 004bb321`: 6 paths, the fix handoff's exact list:
  - `crates/core/src/services/dimension_guide.rs` (F1)
  - `crates/research/src/illustrator/setup.rs` (F2, F3)
  - `crates/research/tests/engine/va3a_example.rs` (F3, F4)
  - `crates/research/tests/engine/va3a_setup_reads.rs` (F2)
  - `crates/testkit/tests/suite/illustrator/va3a_drafts.rs` (F1)
  - `docs/implementation/plans/VA3a_views_backend.md` (Tracker line, Review log)

  Each code path is among the files r1 allowed for its finding.
- `git diff --stat 004bb321 HEAD`: only the fix handoff and the r2 prompt (runner commits). No `crates/` or `apps/` path.
- Tree `013929e4` (code = `004bb321`). `git status --porcelain` was empty at review start.

## Checks (one cargo command at a time, tree above)
| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite -- illustrator::va3a_` | 9 passed |
| `cargo test -p psm-research --test engine -- va3a_` | 31 passed |
| `cargo test -p psm-core` | 292 passed |
| `cargo test -p psm-research` | 311 + 571 + 1 passed |
| `cargo fmt --all -- --check` | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cd apps/desktop && npm run typecheck` | clean |

The re-review prompt directed these runs. Only `va3a_drafts.rs` and the `view_setup` command call `draft_confirm` (grep
of `*.rs`/`*.ts`), so no wider testkit run was needed. The fix's workspace stamp (1 666 + 2 313 passed) is on the same
code tree, so it stands.

## Findings resolved
- **F1 (B1, DR.4): resolved.** `draft_confirm` sets an Outside line's `row` before the `LinePlaceTaken` guard:
  - A new line takes `next_free_row` of its side among the view's effective lines.
  - A revision keeps its line's row when the line was Outside on the same side.
  - Otherwise the revision takes the next free row, with itself excluded.

  Seams checked:
  - Set-line ids start at `GUIDE_SET_ID_BASE` (`infra/sqlite/ensure.rs` seeds `sqlite_sequence`), so the
    `Some(l.id) != draft.line_id` exclusion cannot hit an Original line inside a set.
  - A sum revision (new slot) inserts and deletes the old line, or marks it left out, inside `draft_commit`'s one
    transaction. A kept row is therefore never held twice.

  Test: C18(a) confirms Width on the bottom, then a drawn sum (exact spec, row 1), a drawn Depth (exact spec, row 2) and a
  Depth revision with moved ends (row 2 kept, same line id). On the r1 code the sum confirm returned `LinePlaceTaken`
  (r1 probe), so the test discriminates.
- **F2 (B1, SV.2): resolved.** `published` now labels through research's piece path, the same calls `drawn_lines` makes:
  - a single line: `place::label_for`;
  - a parts line: `cm_text` per `entries_cm` entry;
  - a sum: `place::sum_value` + `cm_text`.

  Lengths come from `place::unit_lengths` over the guide's fields, and values from `values_now` (the piece's snapshot).
  A list on a non-parts line now shows its total (LC5(c)), through `label_for`. Test: C16(b) asserts exactly `47.6 cm`
  for 30.7 + 16.9 (the old formatter gave `47.599999999999994 cm`) and `16.9 cm` for the part.
- **F3 (B1, EX.4): resolved.** `style_refusal` is `run.rs` `refused`'s mapping without `resume_running`, compared arm by
  arm, including the same `style failed: ` prefix from `Stage::Style.as_str()`. `reason_text` stores an
  `InvalidData`/`InvalidValue` message without its `invalid_*: ` code. Test: C7(d) asserts `reason == Some("rate
  limited")`.
- **F4 (B2, C7(b)): resolved.** The test builds a 2048 × 1536 photo at run time and asserts the sent image is exactly
  1536 × 1152 and grey. A full-size send now fails it.

## Triage
| Item | Class | Why |
|---|---|---|
| (none) | — | No blocking item remains after fix 1. |

## Remaining findings
None blocking. Seen in passing, not a finding:
- **As published, unknown unit.** The fix shows the measurement's name where a piece draws the line without a number.
  SV.2 names only the no-sample and sum-member fallbacks; the case is rare (a field whose unit has no declared length)
  and the choice is declared. It goes to the owner in the narrative, with a sentence to change it.

No new backlog note. r1's 12 notes stay in `docs/implementation/backlog_settings/VA3a_views_backend.md`.

**Carry-forward:** those 12 notes are routed to VA3b/VA4a/VA5a, as written in that file (r1). This round does not
re-route them.

## Lessons for the plans
None new beyond r1's (DR.4 should say who picks the row; SV.2 rows need an awkward value; a size bound needs an input
above it).

## Probe declaration
No probes. No file was edited temporarily. There were no database or app-state side effects beyond the tests' own
temporary harnesses.

## Write perimeter (this session)
- `docs/implementation/plans/VA3a_views_backend.md` (Tracker line → APPROVED; Review log entry "re-review r2")
- `docs/implementation/narratives/VA3a_views_backend.md` (replaces the planning draft, as that draft's header says;
  its choices are kept and the fix's are added)
- this handoff

Nothing was committed; the runner commits these files.
