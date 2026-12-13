---
plan: MT1_tape_and_run
role: fix
round: 2
state: DONE
date: 2026-12-12
actor: opus (claude-opus-5.5, pipeline-implementer, fix 1)
---

# MT1 tape and run: fix 1 (round 2)

Gate: the tracker read `CHANGES_REQUESTED` (review r1). Task list = the review's two blocking findings, both routed
`production`.

## Finding → what changed → files

### B1-1 · A typed value on a list step writes the wrong entry
- **What changed.** `MeasuringService::type_value` still calls `choose` first. It now writes to the position the run
  holds after that call (`run.position`). The requested `Position { step, entry }` is used only as a fallback when the
  run has no position, which a successful `choose` on Dimensions never leaves. `choose` already settles a list entry
  on the first missing one (MC-MT7 Choosing, MC-MT8 no gaps), so a typed value now goes there.
- **Test.** `mt1_b1_1_a_typed_list_value_fills_the_first_missing_entry` (`tape::mt1_writes`) uses the review's two
  inputs: count field `extensions = 3` and stored `extension_lengths = ["60"]`.
  - `type_value(run, 3, None, "70")` → `["60","70"]`
  - `type_value(run, 3, Some(3), "71")` → `["60","71"]`
  - Before the fix these gave `["70"]` and `Err(invalid_value)`, as the review's probe showed.
- **Files.** `crates/core/src/services/measuring.rs`, `crates/testkit/tests/suite/tape/mt1_writes.rs`.

### B2-1 · U1's tape-state rows read the harness's copy of the tape service
- **What changed.**
  - `TestTape::state()` returns `self.runtime.tape_state()`: the state `tape_get` answers and `tape_changed` carries.
  - `TestTape::wake()` only calls `runtime.wake()` and no longer advances the copy.
  - The copy (`service`) stays as the source of `readings()`, as the correction allows. Its doc comment now says so.
  - The `clock` field and its import were removed, because nothing used them any more (clippy `-D warnings`).
- **Effect.** C2(a)/(b)/(c)/(e), C3(b)/(c), C4(a)/(f) and every other `t.state()` read now assert the runtime's
  tape state. All of them pass unchanged, so the runtime's own `TapeService` already matched.
- **Files.** `crates/testkit/src/tape.rs`, `crates/testkit/tests/suite/tape/mt1_tape.rs` (one assertion, see
  Divergences).

## Divergences
- **B2-1, C4(e).** `mt1_c4e_candidate_updates_by_device_identity` asserted `t.service.candidates()`, which is the
  copy's list. It is the same defect as B2-1, but the finding's row list leaves this row out. The plan's row C4(e)
  names `t.runtime.candidates()`, so the assertion now reads that. This is the "assertion has to follow" case the
  finding allows in `mt1_tape.rs`. No other change was made to that file.
- No other divergence. N2 (an emit lost on a command error) was not taken: it is a backlog note, and the prompt says
  notes are not this session's task. N3 (typing during `asking_count`) was not touched either. One side effect: with
  `entry = Some(e)` during `asking_count`, `type_value` now writes to the run's position `{step, entry: None}`, which
  is entry 1. That is the same thing the `None` case already did. What typing should do there is still N3's question.

## Files changed
- `crates/core/src/services/measuring.rs` (B1-1)
- `crates/testkit/tests/suite/tape/mt1_writes.rs` (B1-1 test)
- `crates/testkit/src/tape.rs` (B2-1)
- `crates/testkit/tests/suite/tape/mt1_tape.rs` (B2-1, C4(e) assertion)
- `docs/implementation/plans/MT1_tape_and_run.md` (the Tracker line and one Review log entry)
- this handoff

No archgraph, no bindings and no other role's files. No probe files.

## Checkpoint SHA
This handoff is part of the single `CHECKPOINT (not approved): MT1 fix 1 …` commit, so it cannot contain that
commit's own SHA. The SHA is given in the session's final message and in `git log`.

## Stamp
This is the closing gate of the plan's §7.3, run once, one command after the other. `cargo test` was split per crate,
as §7.3 allows when a command runs over 10 minutes.

| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite -- tape::` (during the fix) | 90 passed |
| `cargo test -p psm-core` | 303 passed |
| `cd apps/desktop && npm run build` | exit 0 (the usual chunk-size warning) |
| `cargo test -p psm-testkit --no-fail-fast` | suite 2419 passed (2418 + the B1-1 test) |
| `cargo test --workspace --no-fail-fast --exclude psm-testkit` | all green except `psm-research-tool --test tool`: `u3_report_and_replay::a22_c3a…` and `a22_c4b…` failed once in this parallel run |
| `cargo test -p psm-research-tool --test tool -- …a22_c3a …a22_c4b` | 2 passed |
| `cargo test -p psm-research-tool --no-fail-fast` | 34 passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `cd apps/desktop && npm run typecheck` | exit 0 |
| `npm test` | 296 files, 2126 tests passed |

The two research-tool failures are in code this fix did not touch. The crate depends on `psm-core` and
`psm-testkit`, but none of its files uses `MeasuringService`, `type_value` or `TestTape` (checked with grep). Both tests passed on two reruns, so they are flaky under the load of the parallel workspace run.
This is recorded for the orchestrator. It is not a finding of this phase.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
