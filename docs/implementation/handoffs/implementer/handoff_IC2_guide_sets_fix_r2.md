---
plan: IC2_guide_sets
role: fix
round: 2
state: DONE
date: 2026-12-07
actor: opus
---
# Handoff: IC2 guide sets, fix 1 (round 2)

Gate passed: the plan's Tracker line read `CHANGES_REQUESTED` (opus review r1). I resolved the three blocking
findings of `handoffs/reviewer/handoff_IC2_guide_sets_review_r1.md`, all routed `production`, and nothing else. The
review's owner card 1 (Original guide edits redraw existing drawings) is the reviewer's card. This fix does not touch
it, and it is still pending with the orchestrator. Backlog notes were not part of this task.

## Finding → what changed → files

| Finding | What changed | Files |
|---|---|---|
| **B1-1:** the GS.7 `place` run was queued with `auto` off | In `redraw_lines`, when a view's effective lines changed and a new named spot has no answer, the illustration is now skipped if `illustrator.auto` is off. In that case no run is queued and no snapshot is written, and the illustration stays as it is until Draw or Redraw composes it with the effective lines (08D §5.2, as DI5.2 does). The doc comment says so. The implement-r1 assumption "queued whatever the `auto` setting" is withdrawn. New App-boundary test `u2::ic2_c7c_auto_off_new_named_spot_queues_nothing`: with auto turned off after delivery, Width goes to 190 cm. The test checks that the runs are still only the first `draw` with zero `spots` calls, that Side keeps its state and WebP, and that its `lines_snapshot` is not the effective one. The C7(c) helper `spots_line_on_side` gained an `auto: bool` parameter. The two existing C7(c) tests pass `true`, which leaves their behaviour unchanged, so they double as the auto-on counterpart. | `crates/research/src/illustrator/actions.rs`, `crates/testkit/tests/suite/illustrator/ic2_sets.rs` |
| **B2-1:** `ic2_c4a` could not see the cascade | Before the three Original removals the test now asserts by SQL that "Wide" holds 3 `dimension_guide_set_changes` rows on Depth, Side and Front's Width line. After the removals it asserts 0 such rows and 0 `dimension_guide_set_lines` rows on the removed view or dimension. The existing `set_get` assertions are kept. Production is unchanged. | `crates/testkit/tests/suite/illustrator/ic2_sets.rs` |
| **B4-1:** the workspace was red on `id2_after::id2_c27c` | "Ink" now means pixels within ±8 per channel (`u8::abs_diff`) of TEXT `#5C5550`, not every channel below 80. The assertion `numbered > plain` is kept. | `crates/research/tests/engine/id2_after.rs` |

## Divergences

- **Guide row updated (`docs/guide/02_architecture.md`, one clause).** No finding names this file. Without the edit,
  B1-1 would leave the GS.7 row stale: it says a `place` run "is queued" with no `auto` condition. flow.md §7A, the
  project's process authority, requires the guide row to be updated in the same change. I added only the `auto` clause.
- **B2-1, `dimension_guide_set_lines` half.** The plan's C4(a) input gives "Wide" change rows on each removed entry
  but no set-added lines on them. The set-lines count therefore asserts the required outcome (0) without a non-zero
  "before". The change-rows half has the before/after (3 → 0) that makes the test fail when the cascade is missing.
  I kept the plan's input rather than extending the fixture.
- None otherwise. Each correction was applied as written.

## Test runs (flow.md §4A, one cargo command at a time, foreground)

| Command | Result |
|---|---|
| `cargo test -p psm-research --test engine id2_after::id2_c27c` | 1 passed (also re-run after the clippy edit) |
| `cargo test -p psm-testkit --test suite illustrator::ic2_sets::` | 26 passed (25 existing + 1 new) |
| `cargo test -p psm-research` | lib 306, engine 460, doc/other 1 passed; 0 failed |
| `cargo test -p psm-testkit --test suite illustrator::` | 88 passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0. The first run flagged `useless_conversion` in my B4-1 edit; I fixed it (`abs_diff`) and re-ran |
| `cargo fmt --all -- --check` | exit 0 |
| `cd apps/desktop && npm run -s typecheck` | exit 0 |

No full `cargo test --workspace`: no shared code changed (store, migrations or services used by every phase). The
only production edit is in the illustrator's `actions.rs`. The previous stamp's single red test (`id2_c27c`) is now
green.

## Files changed

This fix cycle only:
- `crates/research/src/illustrator/actions.rs` (B1-1)
- `crates/testkit/tests/suite/illustrator/ic2_sets.rs` (B1-1 test, B2-1)
- `crates/research/tests/engine/id2_after.rs` (B4-1)
- `docs/guide/02_architecture.md` (GS.7 row, §7A)
- `docs/implementation/plans/IC2_guide_sets.md` (Tracker line and one Review log entry)
- `docs/implementation/handoffs/implementer/handoff_IC2_guide_sets_fix_r2.md` (this file)

Probe files (applied and reverted): none. No archgraph or other tool-recorded state.

## Checkpoint SHA

See the `CHECKPOINT (not approved): IC2_guide_sets fix 1` commit. A commit cannot contain its own SHA; the runner's
log and `git log` give it.

## Stamp

Tree: the checkpoint commit above, on top of `3c504e87`. Every Rust crate this fix touched, the illustrator suite,
clippy, fmt and typecheck are green. Failure-ID delta against implement r1's stamp: −1
(`id2_after::id2_c27c_render_highlight_without_numbers` now passes); +0 new failures.

## ⚠ OWNER DECISIONS REQUIRED (0)

None from this fix. Review r1's card 1 is still open with the orchestrator, unchanged.
