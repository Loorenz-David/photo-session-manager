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

  - **ID1 engine APPROVED by the orchestrator** (01:35): implement 00:36–00:53, review r1 CHANGES_REQUESTED (3: colour
    reduction erased lines, Vision fallback guessed, offsets from the wrong box), fix r2 BLOCKED only by the Codex sandbox
    (git index lock, Apple Vision ANE) → orchestrator committed and ran the crate on the host (54/54); re-review r2 MUST
    R2-1 (copper highlight in every drawing) → FIX2_AUTHORISED → fix r3 (host 55/55) → re-review r3 MUST R3-1 (lines
    pale on 5/15 after reduction) with a card; **card answered: defer to ID2** (two-fix limit kept); R3-1 is ID2·U0.
    Plans ID2–ID4 now say sandbox-only failures are not blocks. Branch pushed.

  - **ID2 implemented** (01:29–03:30; Codex ran out at 02:04 → Claude Opus for the rest of the run, as the owner allowed).
    All units U0–U5 checkpointed. Implementer BLOCKED on plan defect C12(d) (building the image adapter read the
    Keychain at app open, breaking P50 C5(e) and hanging a desktop test). Orchestrator accepted the proposed wording,
    applied the one-line fix and test (host: testkit 1696/1696, research `id2_` 65/65), handoff DONE (cd595064).

## Run in flight
- `RESUME=1 tools/pipeline/run_phase.sh phase ID2_guide_runs_strip` (review) started 2026-12-07 ~03:45 (background)

## Needs the owner
- nothing

## Next command
- planner: `claude -p --agent pipeline-planner --model opus < docs/implementation/prompts/reviewer/illustrator_plan_r1.md`
- then each milestone in order: `tools/pipeline/run_phase.sh phase <ID>` (ids in `phases_illustrator.txt`)
