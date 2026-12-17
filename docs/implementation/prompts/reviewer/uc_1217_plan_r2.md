---
plan: uc_1217
role: plan
round: 2
date: 2026-12-17
---
# Plan Usage corrections 2026-12-17, round 2 — a missing line is always placeable; the size check ignores the canvas (book 08D §31; changelog E46)

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-uc2-plan` (a planning worktree, detached at
the lane `uc_1217`'s branch `feature/uc-2026-12-17`; the build of UCn runs meanwhile in `../Photo-Session-Manager-uc2`: do
not touch that worktree). Write documents only. Your files are copied into the lane afterwards.

## What to plan
One more milestone, **`UCo_check_and_points`** (rows UC27–UC28 of `docs/implementation/corrections_2026-12-17.md`), run
after `UCm_use_another_shot` (`depends_on: UCm_use_another_shot`). Round 1 planned UC21–UC26 into UCn, UCk, UCl, UCm: do not
change those plans; read them so UCo fits (names, test homes, re-derivations; UCm's card actions and UCl's card states
change the same files — plan UCo on top of them, citing their new names as "new in UCl/UCm").

## Gate and read order
Gate: book `08D_dimension_illustrator.md` §31 (and §28.4, §25, §29, DI3.7 it amends), changelog E46; evidence
`docs/intention/evidence/usage_2026-12-17.md` §5 (the T7-101226 case: six drawings flagged by the fill comparison; the
floor clearance line `spot_not_found`; numbers from the log lines `illustrator.drawing` of runs 1494–1503). Then
`master_plan_uc_1217.md` (whole), `plans/UCl_views_never_wait.md`, `plans/UCm_use_another_shot.md`,
`master_plan_uc_illustrator.md` §6 CS (CS.2 the fill/position check), `plans/UCc_illustrator_accuracy.md`.
Process: `docs/process/flow.md` (§4, §4A, §10), guide `03`, `04`, `05`. Code: `crates/illustrate/src/{backstop.rs, mask.rs}`,
`crates/research/src/illustrator/{run.rs (check unit ~375–420), place.rs (view_outcome ~1963, first_unplaced_reason),
actions.rs (illustrations_list_of)}`, `apps/desktop/src/features/workspace/DimensionCard.tsx`, `features/form/ReviewDrawings.tsx`,
the publish confirmation's drawings wording (08D §25; find it under `apps/desktop/src/features/`).

Owner decisions already taken (do not reopen): Place points is offered whenever a line is unplaced, whatever the check
says; both the check's reason and the missing lines are shown; approving stays possible and the publish confirmation
counts drawings approved with lines missing; the fill comparison must not depend on the AI canvas's shape or margins
and must let thin open pieces through; the position check and IoU-by-box stay; drawings already flagged are not redrawn
by themselves (their warning is re-evaluated at their next check). Calibrate the new tolerance on fixture shapes that
reproduce §5 (an X-legged side view drawn with slightly thicker legs and a canvas of another shape must pass; a drawing
whose piece is half the size or shifted must still be flagged) and keep every existing CS.2 test's intent (declare any
re-derivation with old → new outcome).

## Owner constraints
Same as round 1 (`prompts/reviewer/uc_1217_plan_r1.md` §Owner constraints): units of at most 8 criteria, CHECKPOINT commits,
one review and one fix budget, one narrative; no questions during the build; behaviour tests at boundaries; fast data;
no new colour, texts in the registries; guide rows; a Manual try-out in plain steps. UCo carries no implementer line
(runner default), `difficulty: normal`, `projection: no`.

## Write
- `docs/implementation/plans/UCo_check_and_points.md` in the format of `plans/UCk_cutout_second_look.md`.
- Append to `docs/implementation/master_plan_uc_1217.md`: §4 names (a new §4.6 UCo), §6 a contract **CP** (check and
  points), §7/§8 additions, §9 rows UC27–UC28, §10 sequencing (UCo after UCm), §12 tracker row, §13 log line "r2".
- Append `UCo_check_and_points` to `docs/implementation/phases_uc_1217.txt` (and its header comment).
- `docs/implementation/narratives/UCo_check_and_points.md` (draft).
- `docs/implementation/STATUS_uc_1217.md`: the UCo row (NOT_STARTED).
- Handoff `docs/implementation/handoffs/reviewer/handoff_uc_1217_plan_r2.md` (frontmatter `plan`, `role`, `round: 2`,
  `state`, `date`, `actor`).

Every path or symbol you cite must exist or be marked new (or "new in UCl/UCm"). Commit nothing. Change no code. Do not
edit the book.

Final message, first line exactly:
`HANDOFF: docs/implementation/handoffs/reviewer/handoff_uc_1217_plan_r2.md | STATE: <DONE|OWNER_DECISIONS_PENDING|BLOCKED> | OWNER_CARDS: <n>`
