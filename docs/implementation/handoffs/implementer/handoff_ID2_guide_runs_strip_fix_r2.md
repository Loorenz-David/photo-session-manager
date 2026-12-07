---
plan: ID2_guide_runs_strip
role: fix
round: 2
state: DONE
date: 2026-12-07
actor: claude opus 5.5 (pipeline-implementer, fix 1)
---

# ID2 guide, runs and a simple strip — fix 1 (round 2)

**Gate.** The plan's Tracker line read `CHANGES_REQUESTED` (review r1). Passed.

## Finding → what changed → files

### R1-1 (B1, production): a run that delivers nothing is queued again on every runner turn
- **What changed.**
  - `illustrator/trigger.rs::scan_session` used to skip a photo only when it had a drawing or an open run for it.
  - It now also skips a photo that already had **any** `illustrate` run for (item, photo), whatever its state: queued,
    running, finished, failed or cancelled.
  - The scan's old "open runs in this session" check is replaced by "every `illustrate` run of the item". That check
    covers the open runs too.
  - Draw, Redraw, Send back and Use other attempt still queue through `queue_illustrate`, which is unchanged. Only
    those actions queue that photo again.
  - A new photo in the container has no run yet, so it still triggers as before (C22(a) still passes).
  - The module doc says the trigger queues a photo only once.
- **Test.** `crates/research/tests/engine/id2_runs.rs::id2_r1_1_an_ended_run_is_not_queued_again_by_the_trigger`,
  at the trigger boundary (`Harness::tick`, runs read from the store).
  - **Failed run.** Cut-out failing and no key. The first run ends `failed`. Then 8 turns, each one noting the
    session (as the wiring does with every `ResearchChanged`) and ticking 1.1 s. Result: still exactly one run, and
    Front stays `failed`.
  - **Cancelled run.** Redraw, then Cancel while queued, then 8 noted turns. Result: runs are exactly
    [`failed`, `cancelled`].
  - **Redraw still works.** Redraw again: a third run is queued for the same photo.
  - Before the change this test failed with 9 runs instead of 1, which reproduces the reviewer's probe.
- **Files.** `crates/research/src/illustrator/trigger.rs`, `crates/research/tests/engine/id2_runs.rs`.

## Divergences
- None. The correction was applied as written.
- The skip is keyed on (item, photo) across all of the item's runs, the same key as `queue_illustrate`'s
  one-open-run check. It is not limited to the scanned session.

## Files changed
- `crates/research/src/illustrator/trigger.rs`: the fix.
- `crates/research/tests/engine/id2_runs.rs`: the new test.
- `docs/implementation/plans/ID2_guide_runs_strip.md`: the Tracker line only, plus a Review log entry.
- `docs/implementation/handoffs/implementer/handoff_ID2_guide_runs_strip_fix_r2.md`: this handoff. It is not in the
  checkpoint because it names the checkpoint's SHA. The runner commits handoffs.

## Checkpoint SHA
`3a009e4f`: `CHECKPOINT (not approved): ID2 fix 1 — R1-1 trigger never re-queues a photo that had an illustrate run`.
It contains the first three paths above.

## Stamp
Run on the host, one command after the other, on the fixed tree:

| Command | Result |
|---|---|
| `cargo test -p psm-research --test engine id2_runs::id2_r1_1` (before the fix) | FAILED: 9 runs, expected 1 |
| `cargo test -p psm-research --test engine id2_` | 66 pass |
| `cargo test -p psm-research` | lib 276, engine 406, doc 1: all pass |
| `cargo test -p psm-testkit --test suite illustrator::` | 24 pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | clean |
| `cd apps/desktop && npm run typecheck` | clean |

No full suite was run. The fix changed only the research crate's trigger: no store, migration or shared service
changed (flow.md §4A, §10).

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
