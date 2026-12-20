---
plan: NE1_recipes
role: implement
round: 1
state: DONE
date: 2026-12-20
actor: codex
---
# NE1 recipes — implement r1

## What was built

The recipe foundation now holds a photographer's adjustments in a look, a session trim, and a
photo layer. Each control resolves to one value; an explicit default wins over an earlier layer.
Resolved recipes have sorted, compact JSON and a full SHA-256 hash. Camera keys select only the
matching baseline. Looks, baselines, and session trims are saved as numbered revisions that do
not rewrite earlier rows. This phase adds no screen and leaves Capture One's current path in use.

## Tests → criterion rows

All tests below are in `crates/testkit/tests/suite/native/ne1_recipes.rs` and pass at the named
mechanism, service, stored-row, or restart boundary.

| Criterion row | Test |
|---|---|
| NE1·C1(a) | `ne1_c1a_unheld_is_default` |
| NE1·C1(b) | `ne1_c1b_look_value` |
| NE1·C1(c) | `ne1_c1c_later_layers_win` |
| NE1·C1(d) | `ne1_c1d_explicit_default_is_held` |
| NE1·C1(e) | `ne1_c1e_curve_replaced_whole` |
| NE1·C2(a) | `ne1_c2a_canonical_key_order_and_whitespace` |
| NE1·C2(b) | `ne1_c2b_negative_zero_and_shortest_float` |
| NE1·C2(c) | `ne1_c2c_nonfinite_baseline_refused_without_row` |
| NE1·C3(a) | `ne1_c3a_equal_effective_values_equal_hash` |
| NE1·C3(b) | `ne1_c3b_every_control_changes_hash_distinctly` |
| NE1·C3(c) | `ne1_c3c_rename_does_not_change_hash_or_revision` |
| NE1·C3(d) | `ne1_c3d_full_sha_and_hash12` |
| NE1·C4(a) | `ne1_c4a_out_of_range_save_is_atomic` |
| NE1·C4(b) | `ne1_c4b_boundaries_stored_exactly` |
| NE1·C4(c) | `ne1_c4c_invalid_curves_store_nothing` |
| NE1·C5(a) | `ne1_c5a_look_revisions_append_without_rewrite` |
| NE1·C5(b) | `ne1_c5b_baseline_and_session_append` |
| NE1·C5(c) | `ne1_c5c_revisions_survive_restart` |
| NE1·C6(a) | `ne1_c6a_camera_key_trims_nul_and_space` |
| NE1·C6(b) | `ne1_c6b_camera_key_collapses_spaces` |
| NE1·C6(c) | `ne1_c6c_camera_key_missing_parts` |
| NE1·C7(a) | `ne1_c7a_other_camera_baseline_not_borrowed` |
| NE1·C7(b) | `ne1_c7b_newest_matching_baseline` |
| NE1·C7(c) | `ne1_c7c_unknown_never_matches_baseline` |

## Assumptions

- Held controls use JSON values in sorted maps. Look revisions store only held controls, separately
  for global, Subject, and Background.
- Subject and Background can hold exposure, white balance, basic tonal sliders, saturation, and
  curves. This is the smallest reading of the contract's “same tonal controls.”
- A colour-balance wheel is three RGB triples, each channel a whole step −100…100. A colour-editor
  list entry has hue in whole degrees 0…359 and saturation/lightness in whole steps −100…100.
  Both composite controls replace as a whole.
- The matched-transform slot stores optional coefficients; fitting them belongs to NE10.

## Deviations

`crates/testkit/tests/suite/cr32_query_plans.rs` was added to the perimeter. Its existing table
classification guard failed when the four new recipe tables appeared; all four are classified as
growing. No other phase's behavior was changed.

## Files changed

- Core: `crates/core/src/domain/develop.rs`, `domain/mod.rs`, `error.rs`,
  `mechanisms/develop.rs`, `mechanisms/mod.rs`, `ports/develop.rs`, `ports/mod.rs`,
  `services/looks.rs`, `services/mod.rs`.
- SQLite: `crates/infra/src/sqlite/develop.rs`, `ensure.rs`, `mod.rs`, `store.rs`.
- Tests: `crates/testkit/tests/suite/native/mod.rs`, `native/ne1_recipes.rs`, `main.rs`,
  `cr32_query_plans.rs`.
- Guide and plan: `docs/guide/02_architecture.md`, `docs/guide/04_change_impact.md`,
  `docs/implementation/plans/NE1_recipes.md`.
- This handoff is left for the runner to commit separately from the checkpoint.

## Checkpoint SHA

`449921ab269adaa1546fb2fcebafd8d4285ad9e8` — `CHECKPOINT (not approved): implement NE1 recipe revisions and canonical hash`.

## Stamp

| Command | Result |
|---|---|
| `cargo check -p psm-infra` | Passed after the initial compile fixes. |
| `cargo test -p psm-testkit --test suite native::ne1_recipes::` | 24 passed, 0 failed on the final code. |
| `cargo test -p psm-testkit --test suite cr32_query_plans::` | 22 passed, 0 failed after classifying the new tables. |
| `cd apps/desktop && npm run build` | Passed. |
| `cargo test --workspace --no-fail-fast` | Two failed targets, both documented sandbox-only classes; no NE1 failure. The later `ControlDefault` registry correction was checked with the focused NE1 run and clippy. |
| `cargo test -p psm-testkit --test suite cr18_smooth_updates::` | SANDBOX-ONLY: 14 passed; `cr18_c6a_helpers_of_an_earlier_run_are_ended_before_the_first_start`, `cr18_c6b_a_leftover_that_ignores_the_ask_is_killed`, `cr18_c7b_a_running_app_is_asked_to_quit_first`, `cr18_c7c_an_app_that_does_not_quit_is_ended`, `cr18_c7f_our_helper_is_ended_and_nothing_else` failed because `/bin/ps` is not permitted. |
| `cargo test -p psm-illustrate --test engine -- --quiet` | SANDBOX-ONLY: 166 passed; `ic4_c4c_vision_scaled_mask`, `ic4_c4d_vision_empty_corner`, `id1_c2b_vision_cutout` failed loading the Apple Vision ANE model. |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed on the final code. |
| `cargo fmt --all -- --check` | Passed. |
| `cd apps/desktop && npm run typecheck` | Passed. |
| `cd apps/desktop && npm test` | 351 files, 2,457 tests passed. |
| `git diff --check` | Passed before checkpoint. |

## Manual try-out

1. In the repository folder run `cargo test -p psm-testkit --test suite -- native::ne1_recipes::`.
2. All 24 recipe tests should end `ok`. There is no new screen in this phase.

## ⚠ OWNER DECISIONS REQUIRED (0)

None.
