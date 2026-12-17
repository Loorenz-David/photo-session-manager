---
plan: uc_1217
role: plan
round: 2
state: DONE
date: 2026-12-17
actor: Claude Opus 5.5 (pipeline-planner, implementation-planner doctrine; orchestrated)
---
# Usage corrections 2026-12-17 (lane `uc_1217`), round 2 — plan for UC27–UC28 (`UCo_check_and_points`)

**Summary.** One more milestone, `UCo_check_and_points` (depends on `UCm_use_another_shot`), in the units format of
`plans/UCk_cutout_second_look.md`: U1 the size check (UC28, 5 criteria, 17 rows, engine and research crates only), U2
Place points on a flagged card and the publish window's count (UC27, 5 criteria, 17 rows, app files). Master plan
`master_plan_uc_1217.md` gains §4.6 (names, test homes), §5A (what planning found), §6 **CP** (CP.1–CP.6), §7 D15–D21,
§8 UCo re-derivations, §9 rows UC27–UC28, §10 sequencing, §12 tracker row, §13 log r2. Gate: intention map RATIFIED;
`book/08D_dimension_illustrator.md` (RATIFIED) carries §31 (E46), mirrored in `16_changelog.md` E46; the corrections
list carries UC27–UC28 for milestone UCo. UCk, UCl, UCm plans are unchanged; UCo is written on top of their new names
(`SHOT_WORDS`, `preparing`/`ready` — new in UCl; `use_another_shot`, `back_to_shot`, "Shot chosen by you",
`ucm_use_another_shot.test.tsx` — new in UCm).

Counts (computed from the plan file): 1 milestone, 2 units, 10 criteria (5 + 5), 34 rows (17 + 17); frontmatter
`difficulty: normal`, `projection: no`, no implementer line, `depends_on: UCm_use_another_shot`. Above 8 criteria per
milestone for the lane's recorded reason (master plan §3); every unit ≤ 8.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner. Every point below sits inside the owner's decisions of E46 (listed in the r2 prompt) as a
mechanism contract or a delegated choice (D15–D21, each one sentence in the narrative's "Choices made for you").

## Findings for the coordinator (technical)
- **UC28 has a second cause the evidence did not name (master plan §5A; CP.1–CP.3; D15).** `clear_white` counts white
  enclosed by the drawing as silhouette (an X table's triangle between top and crossing, `clear.rs` ~49–52); the cut-out
  mask holds what the camera saw through it. If Vision leaves that space open, then once the fill check stops returning
  first, the IoU-by-box would flag the same right drawing ("shape differs"): planner simulation on the T7 shape gives an
  IoU of ≈ 0.42 against the open mask (`IOU_MIN` 0.5). CP therefore fills enclosed spaces on **both** sides for the fill
  and the IoU (`Mask::filled`). This keeps "the position check and IoU-by-box stay" (both run, same thresholds, same
  outcomes) while changing what the IoU compares; the reviewer should read CP.3 against that owner decision. Whether
  Vision fills such spaces itself is not known (no T7 mask on this machine); CP makes the answer irrelevant (filling a
  filled mask changes nothing). External-shape grounding (rule 17): the AI canvas is one of the provider's fixed sizes
  (`size: "auto"`, `crates/research/src/adapters/openai/images.rs` ~90, ~99); UCo's rows fake canvases of two other
  shapes (3 : 2 and square) and never depend on which.
- **"Half the size" read as other proportions (§5A; D16).** A uniformly smaller piece on the same canvas is the same
  piece with wider margins; the owner's decision that margins must not count makes it unflaggable, and it is harmless
  (CS.3 crops every delivered drawing to its silhouette). UCo flags a piece half as tall (UCo·C1(d), ratio ≈ 1.93) and
  passes the half-scale piece (UCo·C1(c), ≈ 1.02). If the orchestrator meant the uniform case, that conflicts with the
  margins decision and is a book question, not a plan one.
- **Calibration** (planner simulation, pure Python, the `x_table` definition in the plan; outcomes only are asserted):
  T7-like drawings with legs ≈ 1.5× thicker on a 3 : 2 or square canvas → 1.04 / 1.09 (old rule: flagged `fill`); thin
  legs 0.6× → 1.13; legs up to ≈ 3× → 1.34; half as tall → 1.93; open spaces drawn filled in → 2.61; moved 12.5 % →
  `Position`. `FILL_RATIO_MAX = 1.5`. The old CS.2 blocks: `ucc_c7a` Position (kept), `ucc_c7c` 1.2 → None (kept),
  `ucc_c7b` 1.125 → None (re-derived, §8). The 12-17 log's box shapes (runs 1494–1496: drawing vs cut-out aspect within
  4 %) support the photo box's shape as the common shape.
- **UC27 needs no engine change.** `view_outcome` keeps its precedence; the card already carries `unplaced` in every
  state; approving a `needs_check` drawing and placing points on it already work. The fix is the card (window) and the
  publish count, which reaches core through the existing `PublishDrawings` port (new required method `lines_missing`,
  one implementation, read at preview only, outside any store transaction).
- **Re-derivations** (master plan §8, UCo): `ucc_c7b` (old input → `None`, re-derived input keeps `Fill`), `ucc_c12a`
  (re-derived answer reaches `position`, assertions unchanged), compile-only `PublishPreviewItem` literals; listed to
  stay green: `id2_c17a`, `ucc_c12b`, `view_outcome_precedence`, `id4_publish_line`, `cr42_publish_approves`, window
  tests with `needs_check` cards (their fixtures have `unplaced: []`).
- **No row for D20** (the illustrator's list failing at preview → count 0, a warn, the preview answers): no boundary test
  can make the list fail without faking an internal collaborator; the plan names it as a delegated choice to record.
- **Master plan edits outside the listed sections** (small, additive, for consistency): the header (v2, r2 line), §2
  (book §31/E46; the UCo plan), §3 (the chain and UCo's frontmatter line). `master_plan_uc_illustrator.md` §6 CS.2 is not
  edited; CP states that it replaces CS.2's fill clause.
- **Projection:** not planned (the prompt fixes `projection: no`). If the coordinator wants one anyway, the risk is
  CP.3 (the IoU input) and C4(a)'s run-level fixture.

## Files written (write perimeter: documents only; no code, no book, no commit; no archgraph in this repo)
- `docs/implementation/plans/UCo_check_and_points.md` (new)
- `docs/implementation/narratives/UCo_check_and_points.md` (new, draft)
- `docs/implementation/master_plan_uc_1217.md` (edited: header, §2, §3, new §4.6, new §5A, §6 CP, §7 D15–D21, §8 UCo,
  §9 two rows, §10, §12 one row, §13 one line)
- `docs/implementation/phases_uc_1217.txt` (edited: one header comment line, `UCo_check_and_points` appended)
- `docs/implementation/STATUS_uc_1217.md` (edited: one "Where things stand" entry, the UCo row)
- `docs/implementation/handoffs/reviewer/handoff_uc_1217_plan_r2.md` (this file)
Scratch outside the repo (not part of the lane): `/tmp/uco_calib/{sim.py, sim2.py, run_level.py, engine_rows.py}` (the
calibration simulations). Read only, outside the repo: the owner's `~/Downloads/psm.2026-12-17*.log` and
`~/Downloads/session_manager-20261217-140931.db` (log lines and `illustration_drawings.iou` distribution).
Not touched: the build worktree `../Photo-Session-Manager-uc2`, the UCk/UCl/UCm/UCn plans, other roles' prompts and
handoffs, `docs/implementation/corrections_2026-12-17.md` (its uncommitted edit predates this session).
