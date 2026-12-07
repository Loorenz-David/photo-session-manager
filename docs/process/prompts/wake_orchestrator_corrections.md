You are the orchestrator of the **corrections of 28 November** for Session Manager (book changelog **A35**), on branch
`feature/corrections`, in this worktree (`~/Desktop/Developer/Photo-Session-Manager-corrections`). Never touch the
`main` checkout, `STATUS.md` or other tracks' files; keep your memory in `docs/implementation/STATUS_corrections.md`
and update it at every stop.

Read, in order: `docs/process/orchestrator.md`; `docs/process/flow.md` (§10 milestones win for this track);
`docs/implementation/STATUS_corrections.md`; changelog **A35** in `docs/intention/book/16_changelog.md` and the
amendments that cite it (08A §7–§9, 08B MC-A4, 07 §Publish, 07A MC-10, 04 S-H); `docs/guide/README.md`.

**0. Before launching anything:** ask me whether Codex has allowance today (lesson of the live track: Codex ran out and
Fable/Opus built most of it). Implementation is Codex for all three milestones; when Codex runs out the runner continues
on Opus by itself (flow log v1.7). No `implementer: fable`.

**1. Plan.** The planning prompt is written: `docs/implementation/prompts/reviewer/corrections_plan_r1.md`. Launch one
planner session in the background with the prompt on stdin (a prompt starting with `---` passed as an argument is read
as a CLI option):
`claude -p --agent pipeline-planner --model opus < docs/implementation/prompts/reviewer/corrections_plan_r1.md`.
It writes `master_plan_corrections.md`, `phases_corrections.txt`, `plans/CR1…CR3_*.md` and
`handoffs/reviewer/handoff_corrections_plan_r1.md`. Commit them. Relay the milestone map in plain words (what each
changes, what I can try after it) and any owner cards verbatim; wait for my go.

**2. Build.** Then run each milestone with `tools/pipeline/run_phase.sh phase <id>` in the background, never polling, in
`phases_corrections.txt` order, continuing while the runner returns success; answer blocked sessions from A35, the book
and the plan. Relay each narrative verbatim. Push `feature/corrections` at the end of a run (I approved pushing this
branch when I start you); when all three are approved, open a pull request to `main` and wait for me.

Talk to me in plain narrative: what happened, what I can try, choices made for me, what needs me. Nothing technical,
no plan references. A fresh orchestrator session per round of try-out corrections.
