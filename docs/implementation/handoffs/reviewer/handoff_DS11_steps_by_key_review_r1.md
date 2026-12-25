---
plan: DS11_steps_by_key
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-25
actor: claude-opus (pipeline-reviewer)
---
# Review: DS11_steps_by_key, round 1

**Gate.** Tracker read `IMPLEMENTED`; checkpoint `35d93c2b` exists. Passed. After it: `7d7567f6` (test counts in the handoff and the
Tracker line) and this review's prompt. No code changed after the checkpoint.

## ⚠ OWNER DECISIONS REQUIRED (0)
none

## Verified correct
- **Perimeter.** 57 committed paths, as declared. Paths outside the plan and its amendments (`sheet/ds6_start.rs`, `tape/ucf_opens.rs`,
  `tape/ucf_drawings.rs`) are test address changes, declared under Deviations.
- **Checks** (reviewer run, tree clean). The plan has no Review mode, so the prompt's default applies:

| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite tape::` | 189 passed (all `ds11_steps`, `mt1`, `mt3`, `mtc`, `ucf` rows) |
| `cargo test -p psm-core` | 466 passed |
| `… --test suite -- sheet::ds6_start manager::mt1a_activity cr32 cr34 kept` | 133 passed |
| `cargo test -p psm-desktop mt_tests` | 6 passed |
| `cargo clippy --workspace --all-targets -- -D warnings`; `cargo fmt --all -- --check`; `npm run typecheck` | ok |
| `npx vitest run src/features/measuring src/lib/measuring src/phone` | 636 passed |

  Not run: `cargo test --workspace`, `npm run build`, the full UI suite and the manual try-out. The implementer's workspace run was
  before the boxed event and one added test. The boxed event is a type change that clippy's workspace build covers, and the measuring
  tests above ran on the final tree.

- **Rows** (production code and test read for each):

| Row | Judgment |
|---|---|
| C1 | Exact keys; Width has the Original's dimension id though another set adds it first; Depth available, without a drawing. |
| C2 | Exact order, and the run stands on the first. |
| C3 | Phone routes over HTTP and the runtime the Mac commands call. The phone's answers equal the runtime's snapshot; the count is still 2 after Leaves was hidden. (b) covers both outcomes of a count that chooses the set. |
| C4 | Three actions on the runtime, five phone bodies (three with only a number): code and 409, same snapshot, no value, same undo label. |
| C5 | One message carries list, rule, `drawings_rev` + 1 and position. (b) goes through the Properties page. |
| C6 | Written by the product form's own path, nothing emitted by the test. Joined step last, skipped one not; still-ahead case; current step gone. |
| C7 | 300 ms, then 600 ms; also 499 and exactly 500 ms; the unchanged target is written at 300 ms. |
| C8 | Listed ones cleared, hidden one kept, one "Start over" step, undo restores both, raises `drawings_rev` once and does not move the run. |

- **One resolver.** The set comes from `template_of` in one private `build`; the run keeps the last result only to compare and show.
- **Other writers.** By search: product form, conflict decisions, item type, shop read and the search window call `item_changed`; undo
  sends `SessionChanged`; the research sends `ResearchChanged`. The observer only queues, so the run lock is not taken in a callback.
- **Changed outcomes of older tests.** `mt1_c7d` follows the E50 note on MC-MT7. `mt1_c10e` was not in the plan's list: only the row's
  reason changed, to the correct one; position, notice and "nothing written" are asserted as before. Accepted.
- **Assumptions 1–7.** None contradicts the book. Those the owner can notice are in the narrative.
- **Hard constraints H1–H8.** No shop write, RAW file, UI automation or platform concept in core is added; commands and routes stay thin.

## Findings
No blocking finding.

## Notes written to backlog
1. The guide's sentence on what comes first includes count fields; the code and the book do not.
2. The notice says "The list changed" also when only a value changed what is next.

## Perimeter of this session
The plan (Tracker line, Review log), `backlog.md`, the narrative and this handoff. No production or test file was edited, no mutation
probes, no other tool state.
