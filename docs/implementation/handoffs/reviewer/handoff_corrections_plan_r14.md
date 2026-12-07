---
plan: corrections
role: plan
round: 14
state: DONE
date: 2026-12-06
actor: pipeline-planner (Claude Opus 5.5)
---
# Handoff — corrections track, plan round 14: milestone CR25 (changelog D33; book 10G §16 "Split reframe and units in set conditions")

**Summary.**
- **Gate.** Passed. The intention map reads **RATIFIED** (2026-10-24). CR24's Tracker line reads APPROVED; every CR1–CR24
  Tracker line reads APPROVED. HEAD `04de5c08`.
- **Verified in code** (the plan's "What planning found" gives `file:line`):
  - **Why the split was still refused after CR20. There are two parts.**
    - (1) When the full photo arrives (a master prepared in advance, or one made for an export), `adopt_frame_tx` stores
      the master's size as the frame and fits the rect. It bumps no revision and sends no event. So neither app reads
      again, and both keep the preview's frame (2560×1707).
    - (2) The Mac's compose machine takes its frame only on entry or a photo switch. A frame change keeps the revision,
      so the editor never learns of it.
    - The result: every later save (drag, zoom, S, the grid's Split, the phone's Reframe) sends a rect made on
      2560×1707. `set_unrecorded` then validates it on 9504×6336 and refuses it as `composition_invalid`. The work Mac's
      log shows exactly this order.
  - **Every photo framing save path** reaches `CompositionService::set_unrecorded`: the Mac's set, its apply, and the
    phone's route. So that is **the one place to fit**. The paths are listed in the plan, with the frame each one uses.
  - **The refusal line** today is IA9's `action.done … refused:composition_invalid`. It has no photo, no reason and no
    frame.
  - **Why conditions start in mm.** Shopify lists MILLIMETERS first, and the rule editor takes `units[0]`. The item form
    preselects a value's own unit, else `units[0]`.
  - **The condition text** (the neutral unit name) is written in Rust, and every reader reads that text. Only
    `RuleConditions.tsx` shows a unit in TypeScript. Holding already converts with MC-A1's factors.
  - **The owner's Sideboards case is correct today.** 76 cm is not under 700 mm.
  - **External shapes (rule 17)** come from the adapter's own `pub` functions: `type_map::from_platform_string` for a
    `{"value":190.0,"unit":"CENTIMETERS"}` value, and `DIMENSION_UNITS` / `unit_names()` for the definition.
- **Design** (master plan §5 v14, written before the rows):
  - **FM1–FM7: a framing made on one frame, saved on another.**
    - Saves carry `made_on`. This is an additive field, optional on the Mac's `composition_set` / `composition_apply`
      items and on the phone's composition body.
    - `set_unrecorded` fits the rect with `refit_rect` before it validates. A save without `made_on` behaves as before.
    - The 1 px tolerance stays.
    - A refusal logs `composition.refused photo=<id> reason=<reason> frame=<w>x<h> made_on=<w>x<h>|-`.
    - The two master sites announce the photos whose frame changed (`FrameCommit.changed` → `PhotoChanged`). That gives
      a revision → the session view reads again → the phone's `session` message.
    - The Mac's editor takes the stored view's new frame. Every save path names the frame it used.
  - **CU1–CU5: units in set conditions.**
    - A unit picker on a measured condition.
    - **The default unit** is the type's preset default's unit, else the unit most of the type's items use, else the
      first.
    - One core function, `convert_measure`, converts the typed numbers with MC-A1's factors and rounds them to 4
      decimals. Units with no factor keep the numbers.
    - The command is `template_rule_condition_unit_set`. The title and every text reader follow the Rust text.
  - **v14 notes:** QF4, QF8, IA12, FR1/FR3, PH4b, RE1/RE3, PR6/NC3/NC7.
- **Milestone.** Counted with `grep` on `^| CR25·C`:

  | Milestone | Unit | What | Criteria | Rows |
  |---|---|---|---|---|
  | `CR25_split_frame_and_rule_units` | U1 | the core fits a framing made on another frame; the refusal line; the master sites announce the change (FM1–FM5) | 5 | 13 |
  | | U2 | the Mac's editor, the grid's Split, Apply framing and the phone's Reframe send `made_on`; the editor follows a new frame (FM6–FM7) | 3 | 5 |
  | | U3 | the unit picker, the default unit, the conversion in core, the title, the Sideboards case end to end (CU1–CU5) | 5 | 17 |
  | **Total** | | | **13** | **35** |
- **Settings.**
  - Gate: CR25 needs CR24. `difficulty: high`, `projection: no`. Master plan §3 v14 says why projection is off: every
    observable is ours, and the external shapes come from the adapter's own functions.
  - Implementer: Claude (`PSM_IMPLEMENTER=claude`).
  - Schema: none. The wire gains one optional request field.
  - The suite needs no camera, phone, Capture One, Shopify, OpenAI or network.
- **Guide updates (flow §7A)**, named in the plan:
  - `04` change impact: the FR row gains `made_on` / the fit and the master sites' announcement; a new row for the unit ↔
    `convert_measure` ↔ MC-A1; the phone's composition routes row gains `made_on`.
  - `05` working: the `composition.refused` line and how to read it.
  - `02` architecture: the unit picker and the default unit.
- **Choices made where the prompt or book left room** (master plan §8 v14; none needs the owner):
  - The tolerance stays.
  - The refusal is a separate line, not more fields on `action.done`.
  - The default unit is read as the type's values. For an empty field the item form would literally preselect mm, which
    is the thing the owner reported. This is recorded as a book row the code leads, so the orchestrator can fold it into
    10G §16.
  - Conversions round to 4 decimals.
  - The phone's set-fields step still shows "190 CENTIMETERS". That is a backlog candidate; the prompt allows no new UI.
- **Totals after v14** (recounted over all 25 plan files): 25 milestones, 84 units, 339 criteria, 981 rows. Every unit has
  at most 8 criteria.
- **Not touched.** No code was changed. No book chapter was edited. Nothing is committed.
- **Limits of this session.**
  - No test was run. This was a planning session.
  - C5's master size and how the test drives it (prepared in advance or export) use the existing `p69` helpers. The exact
    call is left to the implementer.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner. D33 and 10G §16 settle every behaviour the rows check. The one reading (the default unit, CU2)
is recorded in §8 v14 and as a book row the code leads.

## Files written (full write perimeter)
| File | Change |
|---|---|
| `docs/implementation/plans/CR25_split_frame_and_rule_units.md` | New. The milestone plan in CR24's format: frontmatter; Tracker `NOT_STARTED`; the units table; read first; what planning found, with `file:line`, external shapes and fixtures by type; shared frames. For each unit: goal, files, ordered tasks, criteria with trace cells, delegated choices and unit test commands. Then guide files, the closing gate, review mode, the manual try-out in the owner's words, and an empty Review log. |
| `docs/implementation/master_plan_corrections.md` | v14, dated 2026-12-06, citing D33 / 10G §16. **Header:** the v14 note. **§1** goal. **§2** a D33 row; contracts and plans lists. **§3** the CR25 delta (gate, why projection is off, schema none, additive wire, perimeter). New **§4.23** names. **§5**: **FM1–FM7**, **CU1–CU5**, and the v14 notes. **§6** v14 texts. **§7** tracker (v14). **§8** points (v14). **§10** the row, totals (25 / 84 / 339 / 981), sequencing and runner lines. |
| `docs/implementation/phases_corrections.txt` | One header comment (CR25) and the id appended. |
| `docs/implementation/handoffs/reviewer/handoff_corrections_plan_r14.md` | This file. |

Nothing else was touched:
- no code;
- no book chapter;
- no guide file (the plan orders `04`, `05` and `02`);
- no other track's file;
- no tracker row of another phase;
- no `STATUS*.md`;
- no prompt or other role's handoff;
- no archgraph state (there is none in this repo);
- no commits.

**Other tracks' documents made stale** (for the orchestrator to fold; master plan §8 v14): `master_plan_live.md` PH4b
(the optional `made_on`) and §4.6 (the `composition.refused` line).

## The milestone in plain words
**CR25 — Split reframing right after the full photo, and units in set conditions.**
- **Split works after the full photo arrives.** Today, when the full-size photo lands, the app quietly switches to its
  bigger size but neither the Mac nor the phone notices. The next split or drag is measured against the old size and
  refused as "invalid split framing". Now:
  - each save says which picture size it was made on, and the app fits it to the stored size instead of refusing;
  - the app announces the new size, so the Mac's editor and the phone update straight away;
  - if a framing is still refused, the log says which photo, why, and both sizes.
- **Units in set conditions.** A condition on a measurement (height, width, depth) gets a small unit picker.
  - It starts in the unit your items of that type use. For your Sideboards that is cm.
  - Switching the unit converts the number (1800 mm becomes 180 cm).
  - The set's title shows the unit ("Width Dimension is greater than 180 cm").
- **Your Sideboards case is tested.** A 190 cm sideboard matches "width greater than 180 cm" (or 1800 mm). Adding "height
  less than 700 mm" makes it not match, because 76 cm is taller. That is why your set did not apply.
