---
plan: MTC1_corrections_backend
role: implement
round: 1
state: BLOCKED
date: 2026-12-12
actor: codex
---

# What was built

The production T1M now reports Connected immediately after subscribing. It accepts a live press without a sync wait. The explicit memory-request mode still emits SyncRequested. A list without a valid count field now reads its stored list length when nonempty and otherwise the answer held for that step in the open run; a valid count field wins.

The unit is **incomplete**. The tracker remains NOT_STARTED. The full closing gate was not run because three plan defects prevent completing the criterion rows within the declared perimeter.

## ⚠ OWNER DECISIONS REQUIRED (0)

None. The coordinator must amend the plan and resolve the book/criterion contradiction before implementation resumes; these are specification and perimeter defects, not owner choices.

## Tests → criterion rows

| Row | Test and outcome | Limit |
|---|---|---|
| C2(a) | `mtc1_c2a_stored_list_length_is_the_count` passes: count 2 and empty total 3 | Cannot assert `measured` until the snapshot type changes. |
| C2(c) | `mtc1_c2c_count_field_wins_over_stored_list` passes: count 3, empty total 4 | Cannot assert `measured` until the snapshot type changes. |
| C4(a) | `mtc1_c4a_production_connects_without_a_sync_window` passes: Connecting, battery 82, Connected; no sync | In the existing MT5 test file because its old D45 expectation was superseded. |
| C4(b) | `mtc1_c4b_live_press_immediately_after_subscribe_writes_step_one` passes: Width 121, Connected | Scripted adapter and production runtime. |
| C4(c) | Existing `mt5_c5a_connect_sequence` passes: manual still emits sync | Existing MT5 boundary test. |

MT1 C14(a)/(b) in `mt1_writes.rs` changed because D46 superseded their old assumption that a nonempty stored list still asks for a count. No tests were written for C1, C2(b), or C3 because their contracts cannot be completed as written.

## Assumptions

- The run's per-step answer map is in memory and keyed by the step index, since a run fixes its guide steps until it closes. It is not persisted or sent as a separate snapshot field; the resulting `count` is sent.
- The current step continues to freeze its count for one visit, as MC-MT8 requires.

## Deviations

1. **Contradiction, C2(b):** Book 10I §Corrections 4 explicitly orders count-field value → nonempty stored-list length → run answer. After answering 2 and storing one entry, returning to the step must therefore read 1 from the stored list. C2(b) requires 2 and entry 2 current. Both cannot hold. The code follows the ratified book; the plan row needs a semantic decision or amendment. This also affects whether the total calls that partial list measured.
2. **Perimeter, C3 and C2(a)/(c):** `StepView` is defined in `crates/core/src/domain/measuring.rs`; adding `measured: bool` requires editing that file. U1 Files does not include it. Adding it only to the Tauri DTO would leave the phone socket without the field.
3. **Perimeter, C1(a)/(b)/(d):** a new Tauri command in the allowed `commands/measuring.rs` must be registered in `apps/desktop/src-tauri/src/lib.rs`, which U1 Files excludes. The drawing read also needs a typed response shared at the core boundary. No partial drawing route or dead command was added.
4. The requested one-read drawing API, phone drawing route, measured mark, and matching UI bindings/guide updates for drawings are not built. The existing per-step drawing routes remain.

## Files changed

Checkpoint: `crates/core/src/services/measuring.rs`; `crates/integrations/src/measuring/reekon/adapter.rs`; `crates/testkit/tests/suite/tape/{mod.rs,mt1_writes.rs,mt5_reekon.rs,mtc1_corrections.rs}`; `docs/guide/{02_architecture.md,04_change_impact.md}`; `docs/implementation/plans/MTC1_corrections_backend.md`. This handoff is an additional uncommitted runner-owned file. No other paths or tool-recorded state changed.

## Checkpoint SHA

`1d2502f5` — partial checkpoint, not an implemented unit.

## Stamp

| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite tape::mtc1_corrections::` | First run: 1 pass, 1 fixture setup failure (count field opens Properties); fixed setup. |
| `cargo test -p psm-testkit --test suite tape::mtc1_` | 2 passed. |
| `cargo test -p psm-testkit --test suite tape::mt5_reekon::mtc1_` | 2 passed. |
| `cargo test -p psm-testkit --test suite tape::` | 127 passed, 2 prior C14 expectations failed; both updated under D46. |
| `cargo test -p psm-testkit --test suite tape::mt1_writes::mt1_c14` | 4 passed after update. |
| `cargo test -p psm-integrations --lib measuring` | 18 passed. |
| `cargo check --workspace` | Passed. |
| `cargo fmt --all -- --check` | Found formatting of new code; `cargo fmt --all` applied it. |
| U1 illustrator tests and §7.3 full closing gate | Not run: the unit is blocked by the plan defects above. |

## Manual try-out

With the real T1M chosen and an open Dimensions step, connect the tape and press once within two seconds. The current step should receive the value immediately and the tape should say Connected without “Tape memory still loading.” For a list with no count field, a previously stored two-entry list now shows count 2 while another step is current. The drawing and not-measured mark changes are not available in this checkpoint.
