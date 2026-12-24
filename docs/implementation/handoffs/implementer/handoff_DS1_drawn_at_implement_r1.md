---
plan: DS1_drawn_at
role: implement
round: 1
state: DONE
date: 2026-12-24
actor: codex
---

# DS1_drawn_at implementation handoff

## What was built

Guide views can now confirm the measurement fields used for their drawn width and height. The confirmation survives reopening, guide export and import, field renames, and set changes. A set can override the Original's confirmation or follow it again. The shared sizing mechanism computes view dimensions, scale groups, top-view classification, and suggested fields from valid measurements. Desktop commands and TypeScript bindings expose the stored confirmation and suggestion for the next UI phase. The guide documentation describes these rules.

## Tests → criterion rows

| Criterion | Boundary test |
| --- | --- |
| C1(a), C1(b), C2(a), C2(b), C4, C7(b), C8(a) | `cargo test -p psm-testkit --test suite sheet::` — 7 passed |
| C3, C5, C6, C7 | `cargo test -p psm-core drawing_size::tests::` — 4 passed |
| C8(b) | `cargo test -p psm-research-tool --test tool ds1_c8b` — 1 passed |

The inherited `illustrator::ic2_sets::ic2_c1a_schema_and_reopen` schema expectation was updated for the new columns and passed on direct rerun.

## Assumptions

- An invalid or absent field key is refused with `InvalidValue` naming that key.
- `dimension_guide_drawn_at` returns the stored confirmation alongside the suggestion.
- An active item's measurements influence a suggestion only when its item type matches the guide.
- `scale_groups` receives known list-field keys from its caller; it does not infer a list from a current value.
- Existing unconfirmed guide views stay unconfirmed after migration.

## Deviations

The inherited IC2 schema test required a new exact column expectation. No product-scope deviation.

## Files changed

`apps/desktop/src-tauri/src/commands/dimension_guide.rs`, `apps/desktop/src-tauri/src/lib.rs`, `apps/desktop/src/lib/query/keys.ts`, `apps/desktop/src/lib/query/readGuard.ts`, `apps/desktop/src/lib/query/reads.ts`, `apps/desktop/src/services/bindings.ts`, `apps/desktop/src/services/dimensionGuide.ts`, `crates/core/src/domain/dimension_guide.rs`, `crates/core/src/mechanisms/dimension_guide.rs`, `crates/core/src/mechanisms/drawing_size.rs`, `crates/core/src/mechanisms/mod.rs`, `crates/core/src/services/dimension_guide.rs`, `crates/infra/src/sqlite/ensure.rs`, `crates/infra/src/sqlite/guide.rs`, `crates/infra/src/sqlite/store.rs`, `crates/research-tool/src/guide.rs`, `crates/research-tool/tests/tool/id2_guide.rs`, `crates/testkit/tests/suite/illustrator/ic2_sets.rs`, `crates/testkit/tests/suite/main.rs`, `crates/testkit/tests/suite/sheet/ds1_drawn_at.rs`, `crates/testkit/tests/suite/sheet/mod.rs`, `docs/guide/02_architecture.md`, `docs/guide/03_rules_and_principles.md`, `docs/guide/04_change_impact.md`, `docs/implementation/plans/DS1_drawn_at.md`.

This handoff is a runner artifact written after the checkpoint.

## Checkpoint SHA

`3cbd41ef993b8474b99e2e3ae9b5c93152512e3d` — `CHECKPOINT (not approved): DS1 Drawn at and shared view sizing`.

## Stamp

- `cd apps/desktop && npm run build` — passed.
- `cargo test --workspace --no-fail-fast` — red in the sandbox: 3 Apple Vision ANE model tests in `psm-illustrate`, concurrent camera process tests in `psm-testkit`, and one inherited IC2 schema assertion. The IC2 assertion was corrected and its file rerun passed. The observed camera module files passed when rerun directly. **SANDBOX-ONLY:** Apple Vision ANE tests `ic4_piece::ic4_c4c_vision_scaled_mask`, `ic4_piece::ic4_c4d_vision_empty_corner`, `id1_clearing::id1_c2b_vision_cutout`; concurrent camera process modules `p42`, `p43`, `p44`, `p45`, `p46`, `p48`, `p49`, `p50`, `p53`, `p54`, `p55`, `p56`, `p57`, `p60`, `p63`, and `ucn_settings_log` (direct module reruns passed). The orchestrator runs the full gate outside the sandbox.
- `cargo clippy --workspace --all-targets -- -D warnings` — initially found six `collapsible_if` warnings in changed core code. Fixed; `cargo clippy -p psm-core --all-targets -- -D warnings` and `cargo clippy -p psm-infra -p psm-research-tool -p psm-testkit -p psm-desktop --all-targets -- -D warnings` passed.
- `cargo fmt --all -- --check` — passed.
- `cd apps/desktop && npm run typecheck` — passed.
- `cd apps/desktop && npm test` — passed (387 files, 2664 tests).
- `cargo check -p psm-core`, `cargo check -p psm-infra`, `cargo check -p psm-research-tool`, `cargo check -p psm-desktop`, and `git diff --check` — passed.

## Manual try-out

Open an existing guide database, confirm a front view's Drawn at as width and height through the new `dimension_guide_view_drawn_at_set` command, then call `dimension_guide_drawn_at` to read the stored pair, size, and suggestion. Reopen the database and read it again. For a set, use `dimension_guide_set_view_drawn_at_set` to confirm a different pair and then clear the override; the Original pair should become effective again. The visual control is scheduled for DS2.

## ⚠ OWNER DECISIONS REQUIRED (0)

None.
