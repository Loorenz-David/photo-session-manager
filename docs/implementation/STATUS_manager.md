# STATUS, Manager integration — read first (updated by the orchestrator at every stop)

Branch `feature/manager-integration`, worktree `~/Desktop/Developer/Photo-Session-Manager-manager`. Never work in the
sibling checkout `~/Desktop/Developer/Photo-Session-Manager`; never edit `STATUS.md`.
Authority: book `09D_manager_items_and_time.md` (RATIFIED 2026-12-11, E31; inventory §10A, E32–E33, R48). External
contract: `docs/integration-manager-application/` (contract v2 and the wake addendum; never edited). Evidence:
`docs/intention/evidence/manager_api.md`. Process: `docs/process/flow.md` §10 (milestones of units), with the deltas of
`master_plan_manager.md` §3. Run order: `phases_manager.txt`. Implementers: `fable` on MG2, MG5, MG8; the runner default
on the others; reviewer Opus.
Manager's repository (`~/Desktop/Developer/BeyoApps_2025/ManagerBeyo-app/backend`) is read-only for this track;
production Manager is never written; live checks run against `tools/manager_local/` (built in MG1).

| Milestone | Tracker | Narrative |
|---|---|---|
| `MG1_connection` | NOT_STARTED | — |
| `MG2_settings_page` | NOT_STARTED | — |
| `MG3_activity_tracker` | NOT_STARTED | — |
| `MG4_wake_flow` | NOT_STARTED | — |
| `MG5_time_indicator` | NOT_STARTED | — |
| `MG6_manager_search` | NOT_STARTED | — |
| `MG7_completion_outbox` | NOT_STARTED | — |
| `MG8_search_and_correction_screens` | NOT_STARTED | — |
| `MG9_live_check` | NOT_STARTED | — |

- **2026-12-11: plans written** (planner Claude Opus 5.5; handoff `handoffs/reviewer/handoff_manager_plan_r1.md`).
  9 milestones, 24 units, 123 criteria, 312 rows (`master_plan_manager.md` §7). No owner card.

- 2026-12-11 (orchestrator): baseline green on `feature/manager-integration` at fb582b21 — web build ok, `cargo test --workspace` 0 failed; frontend packages installed in the worktree. Overnight run of MG1…MG9 started.
