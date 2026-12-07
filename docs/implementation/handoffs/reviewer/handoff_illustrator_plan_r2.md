---
plan: illustrator
role: plan
round: 2
state: DONE
date: 2026-12-07
actor: opus (Claude Opus 5.5, pipeline-planner)
---
# Handoff — plan the illustrator corrections after first use (08D §16, E9) as two milestones

**Summary.** Gate passed: `08D_dimension_illustrator.md` reads **RATIFIED** (E8), amended by the owner's own decisions
in §16 (E9, 4dc75d6d); `intention.md` RATIFIED. I wrote two sequential milestone plans and amended the illustrator
master plan with five new contracts (HL house look, LS line style and stacking, SL starting lines and the line
editor, MIG saved settings, GS guide sets) plus dated amendments of DI2.6, DI2.8, IS1, IS6, PB.1, §4.5, §4.6, §6:
- **IC1_look_and_defects**: 4 units, 11 criteria, 41 rows (14, 8, 13, 6); `difficulty: normal`.
- **IC2_guide_sets**: 3 units, 12 criteria, 42 rows (17, 13, 12); `difficulty: high`.
Both default implementer (Codex; Opus if Codex is out), projection off. The outline numbers in IC1's rows come from a
probe on the six full-colour fixtures. No code changed, nothing committed, the book not edited.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. Everything 08D §16 leaves open is a delegated choice or a "Points recorded by planning" line in each plan.

## Write perimeter (complete)
| File | Change |
|---|---|
| `docs/implementation/plans/IC1_look_and_defects.md` | new (Tracker `NOT_STARTED`, empty Review log) |
| `docs/implementation/plans/IC2_guide_sets.md` | new (same) |
| `docs/implementation/master_plan_illustrator.md` | amended (dated 2026-12-07, citing E9): §2 IC rows, §3 bullet, §4.5, §4.6, §4.8 notes, new §4.9, §5 DI2.6/DI2.8/IS1/IS6/PB.1 notes and new HL, LS, SL, MIG, GS, §6, §7, §9, §10 v2 |
| `docs/implementation/phases_illustrator.txt` | appended `IC1_look_and_defects`, `IC2_guide_sets` (one comment line) |
| `docs/implementation/handoffs/reviewer/handoff_illustrator_plan_r2.md` | this file |

**Not touched:** code, the book, `docs/guide/`, `STATUS.md` and `STATUS_illustrator.md` (its working-tree change is the
orchestrator's), other tracks' files, the `main` checkout, other roles' prompts and handoffs.
**Outside the repo:** `/tmp/psm_plan_probe_r2/` (`rprobe/` scratch crate depending on `crates/illustrate` by path;
`probe.py` unused, Python needed an approval this session cannot get).
**Build side effect:** the probe compiled into `apps/desktop/src-tauri/target/release/` (the repo's `.cargo/config.toml`
target dir applied; git-ignored). No archgraph in this repo. No commit.

## Counts (derived with `grep -cE '^\| IC<n>·C[0-9]+\([a-z]\)'` and the distinct `IC<n>·C<k>`)
| Milestone | Units | Criteria | Rows (per unit) | Max criteria per unit |
|---|---|---|---|---|
| IC1_look_and_defects | 4 | 11 | 41 (14, 8, 13, 6) | 4 |
| IC2_guide_sets | 3 | 12 | 42 (17, 13, 12) | 4 |
| **Total** | **7** | **23** | **83** | |

Coverage: 08D §16 items 1–5 → IC1 (C1–C2, C4–C5 item 1/2/3; C3, C6–C9 item 4; C10–C11 item 5); item 6 → IC2 (all rows);
each new contract HL, LS, SL, MIG, GS is cited by at least one row's trace cell.

## Phase map
- **IC1 — look and defects.**
  1. Every drawing is snapped to the house colours, so its outlines can no longer vanish.
  2. Dimension lines are drawn in the catalogue style: light lines, slash ticks, the number in a gap, about 3 % of the
     image, vertical numbers bottom to top; lines that share a side and row are pushed outward.
  3. The new style text (no ground shadow) and `low` quality by default; saved settings that still hold the old text
     or the old `medium` follow the new defaults, edited ones stay.
  4. New views start with width at the bottom and height on the right by name; Add line uses the next free row; line
     edits save (they were refused before); two lines on one side and row are refused.
  5. The large drawing view closes when a photo is chosen and its buttons always show.
- **IC2 — guide sets.**
  1. A set of the shooting template stores only its guide differences: dimensions, views, a view's shot and lines
     added, changed or left out.
  2. A session's drawings use the guide of the set the template chose for the item; a set's own shots can be a view's
     source.
  3. When the set in use changes: a different shot makes the drawing out of date and redraws it; different lines only
     redraw the lines (no cost, approval kept).
  4. Publishing sends the drawings of the set's views in the set's order (a set's added view would have been dropped).
  5. Settings → Dimensions: set bar, Changed/Added marks, Leave out / Bring back, the shot picker by picture grouped by
     set.

## Estimated size
From the ID precedents per row, this project's implementer, including review and at most one fix.

| Milestone | New code | Time |
|---|---|---|
| IC1 | ~1 500 lines Rust and TS (engine, service, two UI files) | ~2.5–3.5 h |
| IC2 | ~3 000 lines Rust and TS (storage, mechanism, service, illustrator reads, publish, settings UI) | ~4–5 h |

## Findings for the orchestrator (technical; none needs the owner)
- **F1 — The outline loss is total, not partial** (probe, scratch crate above, on `drawings_full/*.v2|v3.webp`).
  - Today's `compose` keeps 0.000–0.001 of the source's dark pixels on all six answers, v3 included.
  - Resize then snap to the house palette keeps 0.748–0.860 with no colour outside the palette. Cream is 0.847 of
    `sideboard_front.v3`'s opaque pixels.
  - IC1·C1(a) asserts ≥ 0.60.
- **F2 — `line_set` refuses every edit of an existing line** (`services/dimension_guide.rs` ~:267; ID2·C5(b) asserts the
  refusal).
  - The line editor saves every side, row and rule change of an existing line through `line_set`. No line could ever
    be moved; this explains the owner's Height and Depth "on top of each other" as much as the starting rule.
  - SL.4 makes `line_set` update the line. ID2·C5(b)'s last case is re-derived: `dimension_already_in_view` moves to
    `line_add` and the import. Not a semantic change: 08D §5.1 already says lines are moved in the editor.
- **F3 — Publishing would drop a set's added views.**
  - `publish_illustrations` (`infra/sqlite/store.rs` ~:4935) joins `dimension_guide_views`.
  - GS.6 and the PB.1 amendment make publishing read the session's effective guide. IC2·C8(a) proves it.
- **F4 — `TemplateView` carries only `rule_name`.** GS.5 adds `rule_id` so the guide takes the template's set choice
  instead of choosing again (prompt: do not re-implement "narrowest wins").
- **F5 — "Equal to the old default" for `medium` cannot be told apart from a deliberate choice.**
  - Before E9, `medium` was the only default, and "Save models" saved it with every model edit.
  - MIG therefore uses a `defaults_version` marker: every pre-E9 `medium` reads as `low`, and the first save writes the
    marker. After that, `medium` stays if chosen.
  - Recorded as a "Choices made for you" line, not a card (the owner used the build for one day; choosing `medium` again
    takes one click).
- **F6 — The style text needs more than dropping the shadow sentence.** 08D asks for "no ground shadow", so HL.4 also
  writes "No ground shadow" into the list.
- **F7 — The v3 fixtures carry the prompt_v3 ground shadow.** It snaps to cream and joins the silhouette, so v3 is used
  only for outline and palette rows, never geometry.
- **F8 — The phone follow is a photo arrival.** The workspace makes a newly arrived photo active (`photo_added`), and
  IC1·C10(c) uses that path. The undo hook (`registerActivePhoto`) belongs to history.
- **F9 — Re-derived rows of ID1/ID2** are listed in the IC1 plan ("How to work this plan"). Implementers re-derive them
  and do not delete them; each re-derivation is one handoff line.

## Environment
Unchanged from master plan §8. The probe confirmed `cargo build --offline` of `psm-illustrate` from the cache (20 s
release, cold scratch target).
