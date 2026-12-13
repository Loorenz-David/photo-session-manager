---
plan: MTC1_corrections_backend
role: review
round: 2
verdict: APPROVED
state: DONE
date: 2026-12-12
actor: opus
---
# Re-review: MTC1_corrections_backend, round 2 (after fix 1)

**Verdict: APPROVED.**
- B1-1 is resolved exactly as its correction said.
- The fix stayed inside its allowed files.
- The checks are green, and no blocking item remains.
- Notes N1–N4 from round 1 stay in `docs/implementation/backlog_tape/MTC1_corrections_backend.md`. This round adds no
  new note.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Review history
Round 1 settled C1(a)–(d), C2(a)–(c), C3, C4(a)–(c), H1–H8 and the assumptions, so they are not re-verified here.
There was one blocking finding, B1-1: a list step that is being asked its count reported `measured = true`. This
round is scoped to that delta.

## Gate
- The Tracker read `IMPLEMENTED 2026-12-12 (opus) — fix 1: …`.
- Fix checkpoint `0ddb23a3` exists.
- HEAD `9dee96dc`, and `git status --porcelain` was clean at entry.

## Perimeter check
- `git show --stat 0ddb23a3` lists three files:
  - `crates/core/src/services/measuring.rs` (allowed by B1-1);
  - `crates/testkit/tests/suite/tape/mtc1_corrections.rs` (allowed by B1-1);
  - `docs/implementation/plans/MTC1_corrections_backend.md` (the Tracker line and the Review log entry).
- `0ddb23a3..9dee96dc` adds only runner files: the fix handoff and the re-review prompt.
- There is no undeclared path.

## Findings resolved
### B1-1: resolved as the correction said
- **The change.** In `MeasuringService::step_views`, the current step's count is now `run.current_count` alone. The
  `(phase == AskingCount).then_some(list.len())` fallback is gone.
- **Effect while asking.** A list step in `asking_count` has `count = None`, so `has_value` returns false
  (`mechanisms/measuring.rs`, DecimalList branch). The step reports `measured = false`, and `empty_count` includes it.
  This matches 10I §Corrections 4 and MC-MT7.
- **Test.** `mtc1_c2b_answer_survives_step_changes_and_partial_list` now asserts, while asked: `count == None`,
  `measured == false` and `empty_count == 4`. Before the fix these values were `Some(0)`, `true` and `3`, as observed
  by the round-1 probe. The assertions can therefore fail on the defect. They check outcomes on the run snapshot, so
  they pass the over-engineering test.

### Changed seam, read adversarially
- **Steps that are not current.** Unchanged: field, then the answer, then a non-empty stored length.
- **The current step in `Ready`.** `set_position` sets `AskingCount` only for a DecimalList whose `current_count` is
  `None`. A current list step in `Ready` therefore always has `Some(count)` from `read_count`, so the removed fallback
  never applied to it.
- **Entries while asked.** `shown = max(count.unwrap_or(0), list.len()) = 0`, as before the fix.
- **`next_empty`.** With `count None`, it skips the own-list branch and searches strictly forward from the next step.
  That gives the same target as before the fix, because the old `Some(0)` list had no entries.
- **Screens.** `CountQuestion` and `PhoneCard` prefill `step.count ?? (stored > 0 ? stored : null)`. While asked, that
  is no prefill instead of 0, which also settles MT2's earlier "prefills 0" note.
- Nothing wrong was seen in passing.

### Checks
I ran these on the clean tree `9dee96dc`, one cargo command at a time, as the prompt directs. All were green:

| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite tape::` | 131 passed |
| `cargo test -p psm-core --lib` | 321 passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | clean |
| `npm run typecheck` (apps/desktop) | clean |

The fix's `cargo test -p psm-testkit --test suite phone` result (188 passed) is cited, not re-run: the production
tree is the same, since `0ddb23a3` and `9dee96dc` differ only in docs.

## Triage
No blocking item remains, so there is nothing to classify as MUST or DROP.

## Remaining findings
- None blocking.
- The open notes from round 1 carry forward:

| Note | Destination |
|---|---|
| N1: the guide states the old count order | MTC2 (guide files in its perimeter) |
| N2: C1(a) is tested below the Mac command | MTC2 |
| N3: one bad example PNG fails the whole drawings read | MTC2 or a tidy-up |
| N4: `measured` is false for unavailable steps | MTC2 / MTC3 |

## Lessons for the plans
None new. Round 1's lesson stands: count and mark rows should list the step's states (not current, current and
ready, current and asking).

## Write perimeter (this session)
- `docs/implementation/plans/MTC1_corrections_backend.md`: the Tracker line (→ APPROVED) and the Review log entry
- `docs/implementation/narratives/MTC1_corrections_backend.md`: replaces the orchestrator's draft
- `docs/implementation/handoffs/reviewer/handoff_MTC1_corrections_backend_review_r2.md` (this file)
- There were no probes, no production or test edits, and no database or state side effects. Nothing was committed.
