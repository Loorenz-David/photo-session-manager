---
plan: CR1_quick_fixes
role: implement
round: 1
state: DONE
date: 2026-11-28
actor: codex
---

# What was built

- The session header keeps its right-side controls in fixed places and reads the open session's row, remote picture, and cleared state by session id.
- Selecting several sessions opens one publish confirmation with all products named. Cancel keeps the selection; confirm publishes the selected set.
- Settings shows retained AI spending by period, source, stage and session. The research panel shows the latest run's cost. The cost reaches both research and writer status DTOs.

# ⚠ OWNER DECISIONS REQUIRED (0)

None.

# Tests → criterion rows

| Rows | Boundary evidence |
|---|---|
| CR1·C1(a–d) | `cr1_session_row.rs`: four service tests; rerun after the session-keyed SQLite predicate passed. |
| CR1·C2(a–f), C3(a–b) | `cr1_header_steady.test.tsx`: eight rendered-header tests; earlier U1 checkpoint evidence stands. |
| CR1·C4(a–d) | `cr1_batch_publish.test.tsx`: four rendered-page/dialog tests; earlier U2 checkpoint evidence stands. |
| CR1·C5(a–b) | `cr1_batch_preview.rs`: two publish-service tests; earlier U2 checkpoint evidence stands. |
| CR1·C6(a–d), C7(a–d) | `cr1_spending.rs`: eight ledger/API tests; continuation run passed these and C9(a). |
| CR1·C7(e–f) | `spending.rs` inline tests: local midnight and costliest-session ordering; earlier U3 checkpoint evidence stands. |
| CR1·C8(a–e) | `cr1_spending.test.tsx`: five Settings tests; earlier U3 checkpoint evidence stands. |
| CR1·C9(a) | `cr1_spending::cr1_c9a_status_reports_the_latest_runs_cost`: `ResearchApi::status` returned 120,000 micro-USD. |
| CR1·C9(b–d) | `cr1_run_cost.test.tsx`: rendered panel showed $0.12, < $0.01, and no cost element without a run. |

# Assumptions

- The existing Settings section layout is used. Spending refreshes when the section opens.
- A session without item type or title uses its SKU as the spending report name.
- The same `money()` formatter serves Settings, Writer and Research.

# Deviations

- Compiler-required propagation of the new `RunView` field reached `crates/research/src/writer/api.rs` and both desktop research/writer DTO constructors, under corrections master plan §3.
- The exact-schema test `p01_storage_identity.rs` gained the ledger table and `p09_export_action.test.tsx` gained the new `sessionRow` mock export. Existing assertions were unchanged.
- Nine older UI test fixture files gained `cost_micro_usd: 0` for the generated required DTO field; their assertions were unchanged.
- The first clippy pass found a type-complexity warning in `spending::read`; a return-type alias resolved it. The first format check found one line wrap; formatting resolved it.
- The full workspace suite ran before the final SQLite predicate refinement. The four affected one-session row tests, infra clippy and format check passed afterward; the full suite was not repeated, per flow §4A.

# Files changed

- U1 checkpoint: core store/session service, SQLite store, desktop command/bindings/header/publish hook/CSS, header and service tests, guide.
- U2 checkpoint: publish preview domain/service/DTO, Sessions page/popover/form, removal of BatchQueue, publish tests, guide.
- U3 checkpoint: research ledger/schema/gateway/report/API, desktop spending command/UI and tests, money helper, guide.
- Continuation checkpoint: `crates/core/src/ports/store.rs`, `crates/core/src/services/{remote,retention,sessions}.rs`, `crates/infra/src/sqlite/store.rs`, `crates/research/src/{api,runs,spending}.rs`, `crates/research/src/writer/api.rs`, `crates/research/tests/engine/cr1_spending.rs`, `crates/testkit/tests/suite/p01_storage_identity.rs`, `apps/desktop/src-tauri/src/commands/{research,writer}.rs`, `apps/desktop/src/features/form/ResearchPanel.tsx`, `apps/desktop/src/features/form/__tests__/{cr1_run_cost,a11_ai_review_tab,a24_writer_visibility,a6_research_ui,r11_panel_hint,r6_research_panel,w3_writer_panel,w3_writer_review,w5_carried}.test.tsx`, `apps/desktop/src/features/sessions/__tests__/w3_writer_triggers.test.tsx`, `apps/desktop/src/features/workspace/__tests__/p09_export_action.test.tsx`, `apps/desktop/src/services/bindings.ts`, and `docs/implementation/plans/CR1_quick_fixes.md`.
- This handoff is left for the runner to commit, as flow §8 assigns handoffs to the runner. No mutation probes touched files.

# Checkpoint SHA

1. U1 `f0d3395e`.
2. U2 `b6230099`.
3. U3 partial `d68047a1`.
4. Continuation `6e991530`.

# Stamp

| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | Pass. |
| `cargo test --workspace` | Pass, all Rust test programs and doc tests. |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass after the `SpendingInputs` alias fix. |
| `cargo fmt --all -- --check` | Pass after formatting; pass again after the SQLite refinement. |
| `tools/sidecar/build.sh --stub --test` | Pass, 31 transport and 27 live-view cases. |
| `cd apps/desktop && npm run typecheck` | Pass. |
| `cd apps/desktop && npm test` | Pass, 166 files and 1,255 tests. |
| `cargo test -p psm-research --test engine cr1_spending::` | Pass, nine tests including C9(a). |
| `cargo test -p psm-testkit --test suite cr1_session_row::` | Pass, four tests after the final query change. |
| `cd apps/desktop && npx vitest run <11 touched UI test files>` | Pass, 55 tests. |
| `cargo clippy -p psm-infra --all-targets -- -D warnings` | Pass after the final query change. |

# Manual try-out

1. Open a session and immediately click **Details**. Watch the right header controls while its status loads. Repeat with an archived session.
2. Select three sessions and choose **Review & publish 3**. Check all three previews. Cancel and confirm the selection remains; reopen and publish only when ready.
3. Open **Settings → AI spending** and inspect today, month, total, source and stage splits; click a costliest session.
4. Open a researched session's form and its Research panel. The latest run shows **Cost $…** beneath its state.
