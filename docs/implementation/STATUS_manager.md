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
| `MG1_connection` | APPROVED 2026-12-11 (`6526ff3f`, with notes) | `narratives/MG1_connection.md` |
| `MG2_settings_page` | APPROVED 2026-12-11 (`cb59c8bd`, with notes) | `narratives/MG2_settings_page.md` |
| `MG3_activity_tracker` | APPROVED 2026-12-12 (`87b89a2a`, with notes) | `narratives/MG3_activity_tracker.md` |
| `MG4_wake_flow` | APPROVED 2026-12-12 (`eed98a71`, with notes) | `narratives/MG4_wake_flow.md` |
| `MG5_time_indicator` | APPROVED 2026-12-12 (`7838f36c`, with notes) | `narratives/MG5_time_indicator.md` |
| `MG6_manager_search` | APPROVED 2026-12-12 (`c940153a`, with notes) | `narratives/MG6_manager_search.md` |
| `MG7_completion_outbox` | APPROVED 2026-12-12 (`9b92e34b`, with notes) | `narratives/MG7_completion_outbox.md` |
| `MG8_search_and_correction_screens` | APPROVED 2026-12-12 (`708ad55d`, with notes) | `narratives/MG8_search_and_correction_screens.md` |
| `MG9_live_check` | APPROVED 2026-12-12 (`ff06db4d`, with notes) | `narratives/MG9_live_check.md` |
| `MGCa_header_avatar_and_cards` | APPROVED 2026-12-12 (`79c1fbeb`, with notes) | `narratives/MGCa_header_avatar_and_cards.md` |
| `MGCb_relaunch_and_hit_shape` | APPROVED 2026-12-12 (`680f352a`, with notes) | `narratives/MGCb_relaunch_and_hit_shape.md` |
| `MGCc_house_sku` | APPROVED 2026-12-14 (APPROVED_WITH_NOTES, `88374563`; live check 32/32 run by the orchestrator) | `narratives/MGCc_house_sku.md` |
| `MGCd_sku_box_follows_type` | APPROVED 2026-12-14 (APPROVED_WITH_NOTES, `1b8a8ba7`) | `narratives/MGCd_sku_box_follows_type.md` |

- **2026-12-11: plans written** (planner Claude Opus 5.5; handoff `handoffs/reviewer/handoff_manager_plan_r1.md`).
  9 milestones, 24 units, 123 criteria, 312 rows (`master_plan_manager.md` §7). No owner card.

- 2026-12-11 (orchestrator): baseline green on `feature/manager-integration` at fb582b21 — web build ok, `cargo test --workspace` 0 failed; frontend packages installed in the worktree. Overnight run of MG1…MG9 started.
- 2026-12-12 (orchestrator): **all nine milestones APPROVED.** Two usage-limit cut-offs (MG3, MG9) resumed with a resume
  note in the plan. MG9's live run could not run inside the Codex sandbox (the launcher writes its throwaway key under
  `~/.psm-local-manager/`); the orchestrator ran `tools/manager_local/run.sh live` unchanged: 29 passed, 0 failed
  (`docs/intention/evidence/manager_live_check.md`); closing gate green (4412 Rust, 2206 web tests). Reviewer notes per
  milestone: `backlog_manager/`. MG3's owner card answered (b) 2026-12-12 (E36).
- **Corrections MGC1–MGC4** (`corrections_manager.md`, E36–E37): started 2026-12-12 at the owner's "let's fix this".
- 2026-12-12: merged to `main` for the owner's try-out; the branch and worktree stay for debugging.
- **2026-12-12: corrections planned** (planner Claude Opus 5.5; handoff
  `handoffs/reviewer/handoff_manager_corrections_plan_r1.md`). MGC1–MGC4 as 2 milestones, 5 units, 20 criteria,
  76 rows (`master_plan_manager.md` §12); run order `phases_manager_corrections.txt`. No owner card.
- 2026-12-12 18:07 (orchestrator): **MGCa and MGCb APPROVED** (live check 31/31 with the crash relaunch rows). Merged to main for the try-out after the gate.
