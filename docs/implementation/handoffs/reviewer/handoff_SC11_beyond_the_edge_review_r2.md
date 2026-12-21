---
plan: SC11_beyond_the_edge
role: review
round: 2
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-22
actor: opus (pipeline-reviewer)
---

# Re-review r2: SC11 beyond the edge (APPROVED_WITH_NOTES)

Gate: the tracker read `IMPLEMENTED` with the fix 1 note. The fix checkpoint `d854e780` exists. Passed.

Review history: r1 settled C1–C7, H1–H8 and the assumptions. It raised F1 (the app-start repair and the `made_on` fit
clamp a framing past the edge) and F2 (undo/redo refuses it). This round covers only the fix delta and its dependents.

## Perimeter check
`git show --stat d854e780` lists 6 paths. Four are code paths: `crates/core/src/services/composition.rs`,
`crates/core/src/services/history.rs`, `crates/infra/src/sqlite/store.rs` and
`crates/testkit/tests/suite/native/sc11_beyond_edge.rs`. All four are inside the files F1 and F2 allowed. The other two
are the plan's Tracker line and Review log, and the fix handoff. Nothing is outside the perimeter.

Checks, run by the reviewer on tree `d854e780`, one cargo command at a time:

| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite -- native::sc11_beyond_edge:: cr20_ cr25_ p39_ p40_ cr16_` (the named file plus the repair, `made_on`, undo and quick-framing dependents) | 119 passed, 0 failed |
| `cargo test -p psm-core --lib` | 448 passed |
| `cargo test -p psm-infra --lib` | 34 passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | exit 0 |
| `npm run typecheck` (apps/desktop) | exit 0 |

The fixer's full-suite stamp stands: 3 isolation-spawn failures under load in `ucn_settings_log`, all of which pass when
run alone. These are unrelated to this fix.

## Findings resolved
- **F1: resolved.** `repair_compositions` keeps the zero-allowance fast path, so a normal start reads nothing extra. It
  then reads `allowance_in` inside the repair's own transaction (via a `SqliteTx` wrapper). There are three outcomes:
  - The framing is valid with its allowance: it is left alone.
  - The framing reaches past 0…1 beyond its allowance: `mark_frame_review` runs. I checked that this only updates the
    row and queues no after-commit closure, so dropping `after_commit` is safe. The rect is untouched.
  - Otherwise (in-frame but off its ratio): it is refit as before. The CR20 suites are green.

  The new test asserts the exact rect `{-0.2, 0.2, 0.5, 0.5}`, `ok` and no reason after `restart_with_startup()`.
  The **`fit_made_on` divergence** is sound. Nothing is stored at that point, so "needs review" cannot apply. Values
  that reach past the frame are left unrefit, and the save's validation, which uses the allowance, then accepts or
  refuses them visibly. That is exactly what MC-SR13 §4 asks: never a silent clamp. In-frame off-ratio edits are still
  fitted, and the CR25 suites are green. `fitted`'s other callers keep zero allowance, as r1 judged correct.
- **F2: resolved.** `History::apply` validates with `allowance_in(tx, change.photo_id)`. The new test frames at −0.2,
  re-frames at 0.1, undoes, and asserts x = −0.2 and `ok`. The p39/p40 undo suites are green.

## Triage (flow.md §5)
| Item | What | Class | Why |
|---|---|---|---|
| R1 | `allowance_in` turns the allowance by the **stored** composition's `quarter_turns`/`flip`, not by the values being validated. The `set` path and history `apply` share this. Reviewer probe: frame at −0.2 on left allowance 0.3, save `quarter_turns = 1` with an in-frame rect, undo → `StepCannotApply "the framing no longer fits this photo"`. | **DROP** | No user can make a framing past the edge today: no editor draws past the edge before SC12. The refusal is visible and the current framing is kept, so nothing is corrupted. Carried to SC12 in the backlog. |
| R2 | The repair's "past the edge beyond the allowance → needs review" branch has no test. | **DROP** | More tests. The branch is correct by reading, and no criterion row names it. |

No MUST item remains, so the verdict is `APPROVED_WITH_NOTES`. The notes were appended to `docs/implementation/backlog.md`
(SC11 re-review r2 entry: R1, R2, and the fixer's `made_on` ratio observation).

## Remaining findings
None blocking.

## Carry-forward dispositions
| Note | Destination |
|---|---|
| R1: allowance for the target turn and flip (set, apply, history apply) | SC12 |
| R2: test for the repair's needs-review branch | SC12, if it touches the repair |
| A beyond-edge `made_on` edit of another aspect is not ratio-fitted (fixer's observation) | SC12 (the editors send `made_on`) |
| r1 notes 1–4 (allowance query cost, loose C2(b) rows, C3(a) floor reference, plan lesson) | already in the backlog from r1 |

## Probe declaration
I appended one temporary test, `sc11_probe_r2_undo_across_a_turn`, to
`crates/testkit/tests/suite/native/sc11_beyond_edge.rs` and ran it once. I then reverted it with `git checkout` and
checked that the file's shasum (`6b87ca2f…`) matches the checkpoint. No production code was touched, and no database
was used outside the tests' temporary apps.

## Lessons for the plans
- A plan that makes validation depend on orientation (sides in the turned frame) must say **which orientation** the
  allowance is computed for when the check runs on new values: the stored ones or the incoming ones. SC12's plan should
  name that explicitly for `set`, `apply` and undo/redo.

## Write perimeter
- `docs/implementation/plans/SC11_beyond_the_edge.md`: the Tracker line (→ APPROVED) and a Review log entry.
- `docs/implementation/backlog.md`: appended.
- `docs/implementation/narratives/SC11_beyond_the_edge.md`: new.
- This handoff.

No commits.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
