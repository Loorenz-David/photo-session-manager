# STATUS — dimension illustrator (book 08D)

Running log of the illustrator track on branch `feature/illustrator`, worktree
`~/Desktop/Developer/Photo-Session-Manager-illustrator`. The main tracker `STATUS.md` and other tracks' files are not
edited by this track. Wake prompt: `docs/process/prompts/wake_orchestrator_illustrator.md`.

## Where things stand
- **2026-12-06:** 08D RATIFIED (E8). The shaper session acts as orchestrator overnight (owner asleep).
  - Owner for the build: Codex implements; **if Codex runs out, continue on Claude Opus** (runner does it by itself);
    **Fable implements ID3** (the screens); answer blocked sessions from the intention and its direction.
  - Prepared for unattended sessions: fixtures and recorded answers in `crates/illustrate/fixtures/`, Inter font (OFL)
    in `crates/illustrate/assets/fonts/`, needed crates in the local cargo cache, spike code in
    `tools/spikes/dimension_illustrator/`, screens in `docs/intention/evidence/design/08D_dimension_illustrator.html`.
  - Test metafields in the owner's store (remove after the feature is proven): `custom.test_illustration_drawings`,
    `custom.test_illustration_leg_clearance`, `custom.test_illustration_seat_height`, `custom.test_illustration_seat_depth`.
  - Planning prompt: `docs/implementation/prompts/reviewer/illustrator_plan_r1.md` (no inventory session; contracts in
    the master plan; four sequential milestones ID1 engine, ID2 guide + runs + simple strip, ID3 screens (Fable),
    ID4 publish).

  - **Plan written** (planner handoff `handoffs/reviewer/handoff_illustrator_plan_r1.md`, DONE, 0 cards): ID1 engine,
    ID2 guide/runs/strip, ID3 screens (Fable), ID4 publish; 15 units, 87 criteria; estimate 11–13 h. Planner choices:
    lines on the drawing's edge-connected outline (all-white clearing opened the legs: 14/15 gap misses), delivered file
    transparent wherever pure white; cost ≈ $0.08 per drawing (style + check). ID4 starts with a live WebP probe (SV-8)
    on test fields only.
  - **Orchestrator amendment (2026-12-07):** ID4 SV-8 reads the existing `custom.test_illustration_drawings` definition and
    never creates or deletes a definition (the planner's cleanup would have deleted the owner's test field).

## Run in flight
- `tools/pipeline/run_phase.sh phase ID1_engine` started 2026-12-07 00:35 (background)

## Needs the owner
- nothing

## Next command
- planner: `claude -p --agent pipeline-planner --model opus < docs/implementation/prompts/reviewer/illustrator_plan_r1.md`
- then each milestone in order: `tools/pipeline/run_phase.sh phase <ID>` (ids in `phases_illustrator.txt`)
