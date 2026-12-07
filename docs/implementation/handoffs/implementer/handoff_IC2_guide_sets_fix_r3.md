---
plan: IC2_guide_sets
role: fix
round: 3
state: DONE
date: 2026-12-07
actor: opus
---
# Handoff: IC2 guide sets, fix 2 (round 3)

Gate passed: the Tracker line read `CHANGES_REQUESTED`, and the Review log holds the orchestrator's
`FIX2_AUTHORISED` ruling for R2-1 only. The only blocking finding was R2-1 (route `production`). I resolved it as
the correction says and changed nothing else.

## Finding → what changed → files

**R2-1 (MUST, B1): with `auto` off, the skipped view stopped following value changes.**
- **What changed.** In `redraw_lines`, the `auto`-off branch used `continue`. It now falls through to GS.7 (b)'s
  no-call path: `place_lines` → `recomposed` → `store_redrawn(.., "lines")`. The condition is now
  `if unanswered && auto { write snapshot; queue place; continue }`. Otherwise the code goes on to the recompose.
  - The unanswered named spot stays `Unplaced(SpotNotFound)`.
  - `view_outcome` gives `needs_points` with the reason `Show where "top of the back" is`, which is 08D §7.1's
    state with **Place points**.
  - `store_redrawn` writes `lines_snapshot`, so `lines_differ` is false from then on. `redraw_values` therefore
    recomposes later value changes (DI5.7). No run is queued and no call is made.
  - I adjusted the doc comment of `redraw_lines` and the inline comment.
  - The `docs/guide/02_architecture.md` GS.7 clause now says that with `auto` off the view is recomposed with no
    call, the spot is left unplaced (`needs_points` "Show where …", Place points on the card), and the snapshot is
    written so value redraws go on.
- **Test.** `ic2_c7c_auto_off_new_named_spot_queues_nothing` uses the same fixture: `auto` off, then Width
  120 → 190, where "Wide" adds a spots line on Side. It now asserts:
  - the runs are exactly `[draw]`, so no `place` run;
  - 0 `spots` calls;
  - Side is `needs_points` with the reason `Show where "top of the back" is`;
  - `lines_snapshot` equals the view's effective lines;
  - then Depth 42 → 60: `values_snapshot[depth].value` is "60", the WebP sha is new, the state is still
    `needs_points`, the runs are still `[draw]` and there are still 0 spots calls.

  Before this fix, the test fails on the state (`to_check`) and on the Depth value ("42").
- **Files:** `crates/research/src/illustrator/actions.rs`, `crates/testkit/tests/suite/illustrator/ic2_sets.rs`,
  `docs/guide/02_architecture.md`.

## Divergences

- One assertion I first drafted was dropped: "Side's WebP changes at the set change". The only line the set change
  adds is the unplaced spots line, and an unplaced line is not drawn, so the recomposed WebP is byte-identical. The
  sha is the same, and that is correct behaviour. The correction does not ask for this assertion. The later value
  change does assert a new WebP.
- Otherwise none. Every file is one the ruling names.

## Assumptions

- With `auto` off, approval is kept on the recompose (`recomposed` clones the row), exactly as on GS.7 (b)'s
  no-call path and as with C7(c)'s failed spots answer. The card is `needs_points`, so it is not "checked" until
  the points are placed.

## Files changed

- `crates/research/src/illustrator/actions.rs`
- `crates/testkit/tests/suite/illustrator/ic2_sets.rs`
- `docs/guide/02_architecture.md`
- `docs/implementation/plans/IC2_guide_sets.md` (Tracker line and one Review log entry only)
- `docs/implementation/handoffs/implementer/handoff_IC2_guide_sets_fix_r3.md` (this handoff)

No archgraph or other tool-recorded state. No mutation-probe files.

## Checkpoint SHA

See the `CHECKPOINT (not approved): IC2_guide_sets fix 2 (R2-1)` commit. Its SHA is given in the final message to
the orchestrator, because a commit cannot contain its own SHA.

## Stamp

Each command was run once, in the foreground, one after the other:

| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite illustrator::ic2_sets::` | 26 passed |
| `cargo test -p psm-testkit --test suite illustrator::` | 88 passed |
| `cargo test -p psm-research` | lib 306, engine 460 and doc 1 passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `cd apps/desktop && npm run -s typecheck` | exit 0 |

No full workspace suite was run. The only production edit is inside `redraw_lines`, an illustrator path, and no
shared code changed (flow.md §4A, fix).

## ⚠ OWNER DECISIONS REQUIRED (0)

None. Review r1's card 1 was answered (a) by the orchestrator, and this fix does not touch it.
