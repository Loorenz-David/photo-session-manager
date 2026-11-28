---
plan: CR1_quick_fixes
role: implement
round: 1
state: BLOCKED
date: 2026-11-28
actor: codex
---

# What was built

- A session header now reads one session row and keeps its right-side controls in fixed slots from the first frame. The publish label uses the same row.
- Selecting several sessions opens the publish confirmation directly, with each product and its preview details. Cancel keeps the selection; confirm starts publishing.
- Research call costs are retained in a separate ledger. Settings → AI spending shows today, this month, and all-time totals, sources, stages, earlier runs, and the costliest sessions.
- The researched run's cost line is **not built**. Adding `RunView.cost_micro_usd` requires a constructor edit outside Unit 3's file perimeter. The milestone is incomplete.

# Tests → criterion rows

| Rows | Evidence |
|---|---|
| CR1·C1(a–d) | `cr1_session_row.rs`: 4 passed; final targeted rerun passed. |
| CR1·C2(a–f), C3(a–b) | `cr1_header_steady.test.tsx`: 8 passed with the touched shell and publish files (83 passed). |
| CR1·C4(a–d) | `cr1_batch_publish.test.tsx`: 4 passed; touched UI files 39 passed after fixture fixes. |
| CR1·C5(a–b) | `cr1_batch_preview.rs`: 2 passed with `p13_publish_runs` (38 passed). |
| CR1·C6(a–d), C7(a–d) | `cr1_spending.rs`: 8 passed; gateway tests 18 passed. |
| CR1·C7(e–f) | `spending::` pure tests: 2 passed. |
| CR1·C8(a–e) | `cr1_spending.test.tsx`: 5 passed; Settings/Form test run 241 passed. |
| CR1·C9(a–d) | Not implemented or tested because of the file-perimeter blocker below. |

# Assumptions

- AI spending uses the existing Settings section layout and reads its report when the section opens.
- A session without item type or title uses its SKU as the spending report name.
- The existing `money()` display format is shared by the spending section and the future run cost line.

# Deviations

- **Blocking plan perimeter:** Unit 3 lists `crates/research/src/api.rs` but not `crates/research/src/writer/api.rs`. Adding `RunView.cost_micro_usd` caused `cargo check -p psm-research` to fail with `error[E0063]: missing field cost_micro_usd in initializer of RunView` at `crates/research/src/writer/api.rs:334`. The field was reverted to keep the partial implementation compiling. Add that constructor file to the plan perimeter before completing C9(a–d).
- **Blocking test perimeter:** `cargo test --workspace` passed 1,676 app behavior tests and failed `p01_storage_identity::c1a_open_creates_all_domain_columns`: its exact table set omits the required `research_call_costs` table. `crates/testkit/tests/suite/p01_storage_identity.rs` is outside the plan perimeter.
- **Blocking test perimeter:** desktop `npm test` passed 1,250 tests and failed both tests in `src/features/workspace/__tests__/p09_export_action.test.tsx`: its sessions mock has no `sessionRow` export. That test file is outside the plan perimeter.
- **Open HD1 requirement:** `SessionsService::row` uses the shared per-row builder but still reads remote pictures and cleared sessions through whole-list inputs. The ordered task requires session-only reads; the required remote service change is outside Unit 1's file list. This needs a plan perimeter correction and targeted implementation.
- Updated existing UI fixtures and tests as needed for the new DTO and header command, including files beyond the two named U1 header tests; no behavior expectations were loosened. The U1/U2 checkpoint diffs show those exact files.
- The plan's bare `npm test` was first attempted at the repository root and failed with `ENOENT` for `package.json`; the desktop test command was then run from `apps/desktop`.

# Files changed

- U1: core session store/service, SQLite store, desktop session command/bindings, header and publish hook/CSS, session/header tests, guide.
- U2: publish preview DTO and service, batch publish page, desktop bindings, batch preview/UI tests, queue removal, guide.
- U3: research store/schema/gateway/report/API, desktop spending command/bindings/UI/tests, money helper, guide, and this plan's Review log. `docs/implementation/STATUS_corrections.md` was modified by the runner and was **not staged**.

# Checkpoint SHA

1. U1 — `f0d3395e` — stable session header.
2. U2 — `b6230099` — batch publish confirmation.
3. U3 partial plus closing fixes — `d68047a1` — spending ledger and Settings, with blockers recorded.

# Stamp

| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | Pass. |
| `cargo test --workspace` | Fail: one exact-schema expectation in `p01_storage_identity`; 1,676 app behavior tests passed. |
| `cargo clippy --workspace --all-targets -- -D warnings` | Fail: three `needless_borrow` warnings in new SQLite helper; corrected; `cargo clippy -p psm-infra --all-targets -- -D warnings` passed. Whole workspace was not rerun. |
| `cargo fmt --all -- --check` | Fail: two test module declarations out of order; corrected; `rustfmt --edition 2024 --check --config skip_children=true crates/testkit/tests/suite/main.rs` passed. Whole workspace was not rerun. |
| `tools/sidecar/build.sh --stub --test` | Pass. |
| `cd apps/desktop && npm run typecheck` | Pass. |
| `npm test` (repository root) | Fail: no root `package.json`. |
| `cd apps/desktop && npm test` | Fail: two `p09_export_action` mock failures; 1,250 tests passed. |
| `cargo test -p psm-testkit --test suite cr1_session_row::` | Pass after final SQLite correction. |

# Manual try-out

1. Open a session and immediately click **Details**; watch the fixed header controls while its label loads. Repeat with an archived session.
2. Select three sessions and choose **Review & publish 3**. Inspect the product previews, cancel to see the selection persist, then reopen and confirm only if ready to publish.
3. Open **Settings → AI spending**. Inspect today, this month, total, the source and stage breakdowns, and click a costliest session.
4. The research panel run cost is unavailable until C9 is completed.

# ⚠ OWNER DECISIONS REQUIRED (0)

none. The plan perimeter and test fixture corrections can be resolved by the coordinator from the existing contracts.
