---
plan: DS1_drawn_at
role: fix
round: 2
state: DONE
date: 2026-12-24
actor: codex
---

# DS1_drawn_at fix 1 handoff

## Finding → what changed → files

- **B4-1:** updated the exact schema expectations to include `drawn_at` in its actual appended position. For `dimension_guide_set_changes`, `ensure_drawn_at_columns` places it after `spec` and before the later `count_key` and `count_changed` columns. The `dimension_guide_views` expectation now includes the new column. Files: `crates/testkit/tests/suite/p01_storage_identity.rs`, `crates/testkit/tests/suite/illustrator/id2_guide.rs`.
- **B4-1:** listed both `guide.rs::dimension_field` rename statements in CR32. The three target tables and their scopes are selected from a fixed list. File: `crates/testkit/tests/suite/cr32_query_plans.rs`.

## Divergences

None. Production code did not need a change; the CR32 listed-statements route was used.

## Files changed

- `crates/testkit/tests/suite/p01_storage_identity.rs`
- `crates/testkit/tests/suite/illustrator/id2_guide.rs`
- `crates/testkit/tests/suite/cr32_query_plans.rs`
- `docs/implementation/plans/DS1_drawn_at.md`
- `docs/implementation/handoffs/implementer/handoff_DS1_drawn_at_fix_r2.md`

## Checkpoint SHA

Pending checkpoint commit.

## Stamp

- `cargo test -p psm-testkit --test suite -- p01_storage_identity:: illustrator::id2_guide:: cr32_query_plans:: sheet::` — **62 passed, 0 failed**. The first run exposed wrong expected column positions in the fix; corrected before this passing run.
- `cargo clippy -p psm-testkit --all-targets -- -D warnings` — passed.
- `cargo fmt --all -- --check` — passed.
- `npm run typecheck` (from `apps/desktop`) — passed.
- No shared production code changed; no full workspace suite run.

## ⚠ OWNER DECISIONS REQUIRED (0)

None.
