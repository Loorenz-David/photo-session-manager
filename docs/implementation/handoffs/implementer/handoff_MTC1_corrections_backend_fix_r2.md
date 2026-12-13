---
plan: MTC1_corrections_backend
role: fix
round: 2
state: DONE
date: 2026-12-12
actor: opus
---
# Fix r2: MTC1_corrections_backend (fix 1)

**Gate.** The plan's Tracker line read `CHANGES_REQUESTED 2026-12-12 (opus)`, so the gate passed. The review handoff r1 has one
blocking finding, B1-1 (route: production). There were no owner decisions.

## Finding → what changed → files
- **B1-1: a list step being asked its count reported `measured = true`.**
  - **What changed.** In `MeasuringService::step_views`, the current step's count is now `run.current_count` alone. The
    `(phase == AskingCount).then_some(list.len())` fallback is gone, so while the step asks "How many?" its count is
    `None`. `has_value` then gives `measured = false`, and `empty_count` includes the step. This follows MC-MT7 and
    10I §Corrections 4.
  - **Other paths.** Steps that are not current keep the order field → answer → non-empty stored length. A current
    step in `Ready` keeps the count that `read_count` set on entering.
  - **Test.** `mtc1_c2b_answer_survives_step_changes_and_partial_list` now asserts the asking state on the `table()`
    fixture with nothing stored: after `choose(3)` → `AskingCount`, `steps[3].count == None`, `steps[3].measured == false`
    and `empty_count == 4`. Before the fix these were `Some(0)`, `true` and `3`, as in the reviewer's probe.
  - **Files.**
    - `crates/core/src/services/measuring.rs`
    - `crates/testkit/tests/suite/tape/mtc1_corrections.rs`

## Divergences
None. I left the optional guide note (N1, `docs/guide/02_architecture.md`) unchanged: it is a backlog note, and the
prompt says notes are not this fix's task.

## Files changed
- `crates/core/src/services/measuring.rs`
- `crates/testkit/tests/suite/tape/mtc1_corrections.rs`
- `docs/implementation/plans/MTC1_corrections_backend.md`: the Tracker line and the Review log entry
- `docs/implementation/handoffs/implementer/handoff_MTC1_corrections_backend_fix_r2.md` (this file; the runner commits it)

There are no mutation-probe files, and no database or state side effects.

## Checkpoint SHA
`0ddb23a3`: `CHECKPOINT (not approved): MTC1 fix 1 — asked list step has unknown count`. It contains the first three
paths above.

## Stamp
I ran these one at a time on the fixed tree. All were green:

| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite tape::` | 131 passed |
| `cargo test -p psm-core --lib measuring` | 6 passed |
| `cargo test -p psm-testkit --test suite phone` | 188 passed |
| `cargo test -p psm-core --lib` | 321 passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | clean |
| `npm run typecheck` (apps/desktop) | clean |

I did not run the full suite. The change is local to the measuring service's step view, which only the tape and phone
measuring flows use. It is not shared store, migration or cross-phase service code.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
