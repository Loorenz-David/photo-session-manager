---
plan: VA4a_setup_agent
role: fix
round: 2
state: DONE
date: 2026-12-10
actor: codex
---

# VA4a setup agent — fix r2

All three production findings are corrected. The setup request now describes the same frame the model sees; both expected-schema regressions are fixed; and confirmation logging is tested through stored drafts and IPC. The phase tracker is IMPLEMENTED. The workspace closing run remains red on environment-dependent Vision and process tests; see Stamp.

## ⚠ OWNER DECISIONS REQUIRED (0)

None.

## Finding → what changed → files

- **F1 (B1).** `setup_finish` now renders confirmed lines and the draft highlight through the illustration engine. `drawn` and answer `ends` use the composed image frame; the answer ends are converted to the example frame before answer checks and snapping. The guide documents the frame. C3(a) checks that the sent highlight lies along the mapped segment, and C6(b) supplies a sent-frame point that snaps to the example edge. Files: `crates/research/src/illustrator/setup.rs`, `crates/research/tests/engine/va4a_setup_call.rs`, `docs/guide/02_architecture.md`.
- **F2 (B4).** Added the `setup` entry to the expected default models and `last_proposal` to the expected draft columns. Files: `crates/research/tests/engine/id2_calls.rs`, `crates/testkit/tests/suite/p01_storage_identity.rs`.
- **F3 (B2).** C11(a) now creates persisted drafts and calls `view_draft_update` / `view_draft_confirm` over IPC. It asserts the three captured confirmation lines. The fake illustrator returns a gap rule. The test runs in an isolated child because testkit installs a process-wide tracing subscriber. File: `apps/desktop/src-tauri/src/lib.rs` (tests only).

## Divergences

None. The confirmation test uses the project's process-isolation helper so its log subscriber can capture the IPC command's emitted lines without interfering with the rest of the test process.

## Files changed

- `apps/desktop/src-tauri/src/lib.rs` (tests only)
- `crates/research/src/illustrator/setup.rs`
- `crates/research/tests/engine/id2_calls.rs`
- `crates/research/tests/engine/va4a_setup_call.rs`
- `crates/testkit/tests/suite/p01_storage_identity.rs`
- `docs/guide/02_architecture.md`
- `docs/implementation/plans/VA4a_setup_agent.md`
- `docs/implementation/handoffs/implementer/handoff_VA4a_setup_agent_fix_r2.md`

## Checkpoint SHA

This handoff is included in the fix r2 checkpoint commit (the commit at `HEAD` when this handoff is closed).

## Stamp

| Command | Result |
|---|---|
| `cargo test -p psm-research --test engine -- va4a_` | 21 passed |
| `cargo test -p psm-research --test engine id2_calls::id2_c7a_defaults_field_by_field` | 1 passed |
| `cargo test -p psm-testkit --test suite p01_storage_identity::` | 20 passed |
| `cargo test -p psm-desktop --lib va4a_c11a_` | 1 passed |
| `cargo test -p psm-desktop --lib` | 146 passed |
| `cd apps/desktop && npm run build` | passed |
| `cargo test --workspace --no-fail-fast` | **failed:** 3 `psm-illustrate` Vision ANE model loads; 5 `psm-testkit` process tests (`/bin/ps` returned `operation not permitted`, and fixture processes did not terminate). The first desktop lib run also caught the confirmation test's shared global-subscriber conflict; after isolating that test, `cargo test -p psm-desktop --lib` passed 146/146. All workspace targets ran because `--no-fail-fast` was used. |
| `cargo clippy --workspace --all-targets -- -D warnings` | passed |
| `cargo fmt --all -- --check` | passed |
| `cd apps/desktop && npm run typecheck` | passed |
| `cd apps/desktop && npm test` | 285 files, 2,048 tests passed |

