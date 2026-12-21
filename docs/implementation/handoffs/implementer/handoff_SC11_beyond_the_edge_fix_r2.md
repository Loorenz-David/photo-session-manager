---
plan: SC11_beyond_the_edge
role: fix
round: 2
state: DONE
date: 2026-12-22
actor: opus (pipeline-implementer, fix)
---

# SC11 fix r2 (fix 1): beyond the edge

Gate: the plan's Tracker line read `CHANGES_REQUESTED` (review r1). Passed.

## Finding → what changed → files

**F1: the app start silently clamps a framing that reaches past the edge (B1).**
- `SqliteStore::repair_compositions` keeps its zero-allowance check first, so a clean start reads nothing more. For an
  `ok` framing that fails it, the repair now reads the photo's current allowance (`allowance_in`, through a `SqliteTx`
  over the repair's own transaction) and then:
  - if the framing is valid with that allowance, it is left alone;
  - if it reaches past 0…1 beyond the allowance, it is marked `needs_review` (reason `frame`) through
    `mark_frame_review`, with the rect untouched. It is not counted in `composition.repaired`;
  - otherwise (inside the frame but off its ratio, the CR20·C5 case) it is refitted exactly as before.
- `services::composition::fit_made_on`, the editor's `made_on` path into `fitted`, keeps the values as sent when they
  validate with the photo's allowance or when they reach past the frame. The save's own validation, which already uses
  the allowance, then accepts or refuses them. It is never a silent clamp.
- New shared predicate `services::composition::reaches_past_frame(rect)` (an edge outside 0…1, with `validate`'s 1e-9
  tolerance). Both paths use it.
- Test: `native::sc11_beyond_edge::sc11_f1_a_framing_past_the_edge_survives_the_app_start_unchanged`. This is the
  reviewer's probe set-up (`app(0.3)`, `wide_plate`, `outside(-0.2)`, `restart_with_startup()`). The rect stays
  `{x: -0.2, y: 0.2, w: 0.5, h: 0.5}` and the state stays `ok` with no reason.
- Files: `crates/infra/src/sqlite/store.rs`, `crates/core/src/services/composition.rs`,
  `crates/testkit/tests/suite/native/sc11_beyond_edge.rs`.

**F2: undo and redo refuse a framing that reaches past the edge (B1).**
- `History::apply` validates the restored framing with `allowance_in(tx, change.photo_id)` instead of zero.
- Test: `native::sc11_beyond_edge::sc11_f2_undo_restores_a_framing_past_the_edge`. It frames at −0.2, re-frames at 0.1,
  then runs `history().undo(session)`. The undo succeeds, the rect is back at x = −0.2, and the state is `ok`.
- Files: `crates/core/src/services/history.rs`, `crates/testkit/tests/suite/native/sc11_beyond_edge.rs`.

## Divergences
- **F1, `fitted`:** the correction says a framing past 0…1 that exceeds its allowance "becomes `needs_review(frame)`
  with its rect untouched". That fits `repair_compositions`, which is a stored framing, and it is implemented there as
  written. In `fit_made_on` the values are an incoming edit, so there is no stored framing to mark. The sound
  alternative is to leave them unrefit. `set_unrecorded`'s validation with the allowance then refuses them visibly
  (`CompositionInvalid`, logged as `composition.refused`) instead of clamping them.
- `fitted`'s signature is unchanged. Its other callers are the frame adoption of Capture One frames in `store.rs` and
  `quick_framing.rs`, which is outside this fix's perimeter. Those callers keep zero allowance, and the reviewer judged
  that correct (Capture One photos get no allowance, and a held quick framing has no photo yet). The allowance check
  wraps `fitted` at the `fit_made_on` call site.
- Observation for SC12, not a change: a beyond-edge framing made on a preview of another aspect is no longer
  ratio-fitted. If it is off its locked ratio by more than a pixel, it is refused, not fitted. `refit_rect` only fits
  inside 0…1, and the mechanism file is outside this perimeter.

## Files changed
This session's perimeter only:
- `crates/core/src/services/composition.rs`: `reaches_past_frame`, `fit_made_on` with the allowance
- `crates/core/src/services/history.rs`: `apply` validates with the allowance
- `crates/infra/src/sqlite/store.rs`: `repair_compositions`
- `crates/testkit/tests/suite/native/sc11_beyond_edge.rs`: the two tests above, appended
- `docs/implementation/plans/SC11_beyond_the_edge.md`: Tracker line and the Review log entry
- `docs/implementation/handoffs/implementer/handoff_SC11_beyond_the_edge_fix_r2.md`: this file

No mutation probes and no temporary edits. No guide change, because the findings did not change a flow, table or rule
in the guide.

## Checkpoint SHA
The commit `CHECKPOINT (not approved): SC11 fix 1 — allowance at app start, made_on fit and undo` contains this
handoff. Find it with `git log -1 -- docs/implementation/handoffs/implementer/handoff_SC11_beyond_the_edge_fix_r2.md`.

## Stamp
Tree: the checkpoint above (working tree = the four code files and the plan, as listed).

| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite native::sc11_beyond_edge::` | 13 passed (11 earlier + the 2 new) |
| `cargo test -p psm-core --lib` | 448 passed |
| `cargo test -p psm-infra --lib` | 34 passed |
| `cargo test -p psm-integrations -p psm-desktop --lib` | 202 + 204 passed |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test -p psm-testkit --test suite -- native:: research::` (full suite, part 1: store and history are shared code) | 432 passed, 3 min 24 s |
| `cargo test -p psm-testkit --test suite -- --skip native:: --skip research::` (part 2) | 2682 passed, 3 failed, 6 min 6 s |
| the 3 failures (`ucn_settings_log::ucn_c4a/b/c`) re-run alone, with `cr32 cr20 cr25 p01` | 132 passed |
| `cd apps/desktop && npm run typecheck` | exit 0 |

The 3 failures were "start the isolated test process: Bad file descriptor" in `testkit/src/isolation.rs`, which spawns
a child process under full parallel load. The r1 stamp recorded the same module failing the same way. The tests pass
alone, and they are not related to this fix. The suite was split in two to fit the 10-minute command limit. Together the
two parts cover all 3117 tests.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
