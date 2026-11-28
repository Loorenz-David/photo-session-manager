# STATUS — corrections of 28 November (changelog A35)

Running log of the corrections track on branch `feature/corrections`, worktree
`~/Desktop/Developer/Photo-Session-Manager-corrections` (made from `origin/main` at `3428c782`, after PR #33). The main
tracker `STATUS.md` and other tracks' files are not edited by this track. Wake prompt:
`docs/process/prompts/wake_orchestrator_corrections.md`.

## Where things stand
- **2026-11-28:** owner's notes after real use, organised into nine corrections and answered (source link = list or
  single by shop type; asked once per page; no Claude Design). Recorded as changelog **A35** with amendments in 08A,
  08B MC-A4, 07, 07A MC-10, 04 S-H. Planning prompt written:
  `docs/implementation/prompts/reviewer/corrections_plan_r1.md`. Not started: planner, CR1–CR3.

## Milestones (to be planned)
| Id | What it changes | State |
|---|---|---|
| CR1_quick_fixes | header that does not move; publish a selection straight to the photo confirmation; AI spending in Settings | not planned |
| CR2_search_window | trackpad zoom (shared); research links open in the search window; source-link field with Keep link and ask-once | not planned |
| CR3_photos_while_checking | large photo view in the form, right-click Search, photo numbers; AI photo mentions with hover preview; evidence kind per value | not planned |

## Run in flight
planner: `claude -p --agent pipeline-planner --model opus < docs/implementation/prompts/reviewer/corrections_plan_r1.md`, started 2026-11-28 (orchestrator = the session that shaped A35, owner: "you will be acting as the orchestrator, we can start").

## Next
Relay the planner's milestone map; wait for the owner's go; ask about Codex allowance before CR1.
