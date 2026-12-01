---
plan: corrections
role: plan
round: 5
state: DONE
date: 2026-11-29
actor: pipeline-planner (Claude Opus 5.5)
---
# Handoff — corrections track, plan round 5: milestone CR7 (changelog D24, D25 first part)

**Summary.**
- **Gate.** Passed. The intention map reads **RATIFIED** (2026-10-24). D24 and D25 are recorded in `16_changelog.md`,
  and 10J LV-D22 and 10G §3 "Frame position" in the book (owner 2026-11-29).
- **Milestone.** One milestone, `CR7_simple_view_and_frame_position`: 3 units, 11 criteria, 30 rows. Counted with
  `grep` on `^| CR7·C<k>(<row>)`.

  | Unit | What | Criteria | Rows |
  |---|---|---|---|
  | U1 | simplified view | 3 | 10 |
  | U2 | double-tap back to basic | 2 | 6 |
  | U3 | frame position | 6 | 14 |
- **Settings.** `depends_on: [CR6_right_shot_and_smooth_live]` (CR6's Tracker line reads APPROVED). `difficulty:
  medium`. `projection: no`. Implementer Claude (`PSM_IMPLEMENTER=claude`, no `implementer:` key).
- **Not touched.** Code and book are untouched. Nothing is committed. 10G §11 property rules are not planned; FP is a
  `Presets` field, so a rule can override it per shot.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner. D24 and D25 decide all three points. The open details are planning choices, stated below and
in master plan §8; the narrative tells the owner how to change them.

## Files written (full write perimeter)
| File | Change |
|---|---|
| `docs/implementation/plans/CR7_simple_view_and_frame_position.md` | New: the milestone plan in CR6's format. Frontmatter; Tracker `NOT_STARTED`; units table; Read first; what planning found; shared fixtures. Per unit: goal, read first, files, construction-only edits, core mechanisms, tasks, criteria with trace cells, delegated choices, notes, unit test commands. Then guide files, closing gate, review mode, manual try-out in owner words, and an empty Review log. |
| `docs/implementation/master_plan_corrections.md` | v5. **Header and goal:** the v5 note; §1 goal and the "Not in this track" exceptions for CR7. **Process:** §2 rows (D24/D25 and the stale anchors; contracts list; plan list); §3 CR7 delta (unit order, gate, implementer, projection off and why, perimeter expectation). **Names:** §4.4 test stems; new §4.8. **Contracts (§5):** **SV** (SV1–SV5, Invariant SV), **DT** (DT1–DT2), **FP** (FP1–FP6, Invariant FP). **Rest:** §6 texts (v5); §7 tracker (v5); §8 six v5 points (incl. other tracks' stale rows); §10 CR7 row, totals and sequencing. |
| `docs/implementation/phases_corrections.txt` | A header comment (the CR7 line), and `CR7_simple_view_and_frame_position` appended. |
| `docs/implementation/handoffs/reviewer/handoff_corrections_plan_r5.md` | This file. |

Nothing else was touched:
- no code;
- no book chapter or evidence file;
- no other track's file;
- no tracker row of another phase;
- no `STATUS*.md`;
- no archgraph state (there is none in this repo);
- no scratch files.

## The milestone in plain words
**U1: simplified view.** The phone's ⋯ drawer gets a "Simplified view" row (Off / On). The phone remembers it, and it
is off by default.
- **What goes.** With it on, the live screen shows no text on the picture: no TEMPLATE / LIVE · LOCKED / FREE SHOT
  label, no exposure, no Left/Right labels, no AF LOCKED.
- **What stays:**
  - the picture, the guides you chose and the split's middle line;
  - the opacity percentage, only while you slide;
  - "Camera busy" / "not connected", only while it lasts;
  - the focus circle, only until the camera has focused.
- **The Preview.** Its hold over the template loses its TEMPLATE label and the word in the opacity bar.
- **Off.** Everything is as before.

**U2: double-tap back to basic.** On the live screen a double-tap, locked or not, puts the template opacity back to 35 %
and returns to the template, with live only while holding. When locked it also unlocks, as today. A single tap changes
nothing new. The Preview's double-tap still zooms.

**U3: moving a shot's crop.** In Settings → Shooting templates, a zoomed shot's crop can be dragged over its example,
and the drag is saved when you let go. The photo that fills that shot gets the moved crop in every case:
- on arrival, also when its frame is measured later;
- after Back to template;
- after undo/redo.

The phone shows the same crop on its template and live pictures, and a tap to focus lands where you tapped. Templates
made before keep centred crops, and older data opens unchanged.

## What planning found beyond the prompt (verified in code)
1. **The Preview's hold shows the template, not live** (`Preview.tsx:310–329`: the photo's opacity drops so the
   black-and-white example shows through, with the "TEMPLATE" pill and a "PHOTO <n>%" bar). Nothing in the Preview
   draws live frames. LV-D22's "holding live in the Preview" is planned as this hold (SV4), with a Book-pending row
   for the orchestrator to fold. If the owner meant something else, the change is one prop.
2. **The AF LOCKED chip shows whenever focus is confirmed, even after unlocking** (`Stage.tsx:241`). The reticle shows
   only while live is wanted. Simplified view drops the chip in every state.
3. **A double-tap is only detected while locked today** (`Stage.tsx:191`: `if (now.mode || !state.locked) return`).
   DT1 makes every slide-free release a tap. A slide forgets the previous tap, so a slide's release followed by a tap
   is not basic (row C5(d)). `isDoubleTap` itself is unchanged; rows C4(b) / C5(b), C5(c) pin its edges unlocked
   (299 / 300 ms, 49 / 50 px).
4. **The pending crop has three sites, not two:**
   - placement's `template_frame_unknown`;
   - `adopt_frame_tx`;
   - undo/redo's `restore_composition` (`history.rs:1244–1276`), which re-applies a recorded `pending_zoom` when the
     frame has become known since.

   Each must carry the position, or a redo after a frame arrival gives a centred crop. Row C7(c) holds that path.
   The frame-by-hand clear (`store.rs:1026–1029`) clears it too.
5. **The phone's crop is pure CSS**, so the moved crop is `transform-origin`. Scaling by `s` about the point at
   p·viewport shows exactly the crop at p of the room. The derivation is in the plan's "What planning found". It needs
   no new geometry on the Mac. `tapToFrame` undoes the zoom about the same point (C10(b): exact 0.43359375 for a centre
   tap at zoom 20, position (0, 100)).
6. **The editor card's preview sits inside the "Replace photo" button** (`TemplatesSection.tsx:111–114`). A crop drag
   must never open the file dialog (C11(a) asserts `pickExampleFiles` is not called), while a plain click still does.
7. **An older build reopening newer data** ignores the new columns. It can leave a stale pending position, so FP3 reads
   the pending position only while `pending_zoom` is set.
8. **The Mac's session view shows no crop** (its empty containers show the example only), so nothing changes there.
9. **Construction-only edits, named in advance:**
   - Rust: 15 lines matching `Presets {` in 7 suite files, the inline `t2_c2b` `zoomed` calls, and the
     `p01_storage_identity` column lists.
   - TypeScript: the template fixtures in `t1_templates_editor`, `t3_template_warning` and `t4_template_shift`, and
     the phone `helpers.ts` and `lv3_main.test.tsx:348` shots.
   - No earlier test is expected to change behaviour: centred equals today's numbers, simplified view is off by
     default, and basic needs two close taps.

## Choices made (the narrative states them)
- **Clearing focus in simplified view.** No new control. A new tap replaces the point, and a change of shot or Retake
  clears it, as today. The owner can ask for a "Clear focus" button in the ⋯ drawer.
- **What stays the same.**
  - The overlay bar keeps its percentage and loses the word.
  - Toasts stay: they are short messages under the top edge, not text on the picture.
  - The swipe hint in the Preview stays.
- **What basic touches.** It is the live screen's double-tap only. It keeps the focus point, the guides and the setting.
  A hold released and tapped again within 0.3 s also counts (harmless).
- **The position's form.** It is two whole numbers, 0–100 % of the room the zoom leaves (centred 50/50). It is saved
  when the drag ends, and kept when the zoom changes. At zoom 0 there is nothing to drag.

## For the orchestrator
- **Launch:** `PSM_IMPLEMENTER=claude tools/pipeline/run_phase.sh phase CR7_simple_view_and_frame_position`. CR6 is
  APPROVED (verified on its Tracker line).
- **Stale rows in other documents, to fold** (master plan §8):
  - `master_plan_live.md` §5 PH6 (`PhoneShot.frame_position`) and HB6 (`tapToFrame` about the crop's origin).
  - `master_plan_templates.md` §5 P8 (`zoomed` with the position, and the pending position).
  - Book 10J LV-D22's "holding live in the Preview" (the Book-pending row CR7 adds).
- **Counts.**
  - CR7 has 11 criteria and 30 rows.
  - Track totals are 7 milestones, 21 units, 76 criteria and 260 rows, from `grep` over the seven plan files:
    37 + 53 + 59 + 22 + 29 + 30 + 30.
