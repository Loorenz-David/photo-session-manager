---
plan: corrections_e17
role: plan
round: 1
state: DONE
date: 2026-12-09
actor: opus (Claude Opus 5.5, pipeline-planner)
---
# Handoff — plan CR34: lengths are decimal fields in centimetres; extensions are a list (changelog E17)

**Summary.**
- **Gate.** The gate passed: `intention.md` reads **RATIFIED** (2026-10-24). Book `08D` §19 (rules 1–5), the amended MC-DI1, and the `05A` / `07A` rows for `decimal_list` are in the book, as is changelog E17 (HEAD 1db0721f on `feature/corrections-e13`).
- **Contracts.** `master_plan_corrections.md` §5 stands in for the mechanism inventory on this track. v20 adds the contracts before any row uses them (§5 **LC1–LC9**).
- **The milestone.** One milestone, `CR34_lengths_in_cm`:
  - `depends_on: [CR33_published_not_drawn]` (APPROVED);
  - `difficulty: high`, projection off;
  - the runner's default implementer (no `implementer:` key);
  - 6 units, 28 criteria, 94 rows (24/17/22/7/14/10).
- **Track totals**, counted with `grep` in the plan files: 34 milestones, 112 units, 443 criteria, 1,339 rows.
- **What I did not do.** I changed no code, committed nothing, and did not edit the book.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. Every choice the prompt delegated is recorded in `master_plan_corrections.md` §8 (v20) and stated in the narrative's "Choices made for you". The ones the owner is most likely to notice:
- the strip's caption "Extensions: 50 cm, 50 cm";
- humans placing every part settle a count mismatch;
- a list dimension's existing lines show the sum of the entries until their rule is changed.

## Files written (full write perimeter)
- **New:** `docs/implementation/plans/CR34_lengths_in_cm.md` (Tracker NOT_STARTED, empty Review log, the CR33 layout).
- **Edited:** `docs/implementation/master_plan_corrections.md` → v20:
  - the header paragraph;
  - §1 v20;
  - §2: the E17 row, the §5 list and the plan list;
  - §3: the CR34 bullet, with the rule-17 paragraph;
  - §4.29;
  - §5 **LC** (LC1–LC9) and the v20 notes;
  - §6 v20 texts;
  - §7 v20 line;
  - §8 v20 points;
  - §10: the row, totals, per-unit list, sequencing and try-out paragraph.
- **Edited:** `docs/implementation/phases_corrections.txt` (the E17 comment line, then `CR34_lengths_in_cm` after `CR33_published_not_drawn`).
- **New:** `docs/implementation/narratives/CR34_lengths_in_cm.md`.
- **New:** this handoff.
- **Not touched:** code, the book, the guide, other tracks' documents and archgraph state. No commit.

## CR34 in five plain lines
1. The shop's Extensions (`list.number_decimal`) becomes the editable type `decimal_list`:
   - it is read, checked per entry against the shop's minimum, compared in canonical form, and published back;
   - it is never cleared in the shop;
   - it has no defaults;
   - conditions hold when any entry passes.
2. A decimal or decimal-list field used by any Dimensions guide is a length in cm. It is drawn "120 cm" with no unit lookup, shows `cm` in the form, is converted to cm by research, and is written with cm by the writer.
3. A guide dimension's field can be changed. The change keeps the dimension's id, hint, position and every line (Original and sets). It rewrites the drawings' value snapshots in the same transaction, so the change alone never redraws a drawing.
4. A list dimension is drawn by one "Repeated parts" line:
   - one segment per entry, left to right, on one row, plus an optional total;
   - the ends are asked in the same spots call;
   - a count mismatch is never guessed ("Found 3 extensions, the field has 2");
   - Place points lists each part.
5. A value change redraws without a call. A count change asks again, only when automatic drawing is on and the session is unpublished (CR33).

## Size
| Unit | Builds | Criteria | Rows |
|---|---|---|---|
| U1 | the type | 6 | 24 |
| U2 | cm and the field change | 6 | 17 |
| U3 | the parts rule in Rust | 6 | 22 |
| U4 | the parts screens | 3 | 7 |
| U5 | form, phone, filters | 4 | 14 |
| U6 | research, writer, guide | 3 | 10 |

The prompt allowed U2 and U3 to split. Each of the six units closes green on its own (§3 CR34, "Why six units").

`difficulty: high`. Three failures would be silent:
- the list comparison: a needless write on every publish;
- the field change: every drawing redrawn at the next start-up, and published sessions marked changed;
- a count mismatch: a guessed part.

The spots schema is strict and shared with every drawing. The change crosses five crates and both apps.

## What planning verified, and where it adds to the prompt
- **Confirmed: the type.**
  - `core_type` is free text: no schema change.
  - `list.number_decimal` maps to `Reference` today.
  - `core_definition` gives decimals `validations {}`.
  - Clearing a field removes the local value, and `write_set` skips a key with no local value. So the shop keeps its list (M20), the way tags clear.
- **Confirmed: guide eligibility.** Every add path reads `guide::fields()`, which admits Dimension fields with `unit_lengths_dmm` only.
- **Confirmed: lines key by dimension id.** Lines, set lines and set changes all key by the dimension **id**, so a field change that keeps the id keeps every line. No command changes `attribute_key` today.
- **New: the field change needs a snapshot rewrite (LC4 (e)).**
  - `redraw_values` compares shown values (keyed by field key) with the stored `values_snapshot`.
  - `scan_session` runs it for every session on a service's first turn.
  - So a key change alone would recompose every drawing at the next start-up and mark every published session "Dimension drawing redrawn".
  - The plan rewrites the snapshots' key in the change's transaction instead (rows C11(a), C11(b)).
- **New: segments must be grouped.** The engine's `stacked_rows` would push the segments of one line apart, so `DrawnLine` gains `group` (LC6 (g)).
- **New: the phone edits decimals today** (StartStep `TYPED`), so the list is editable on the phone too (LC8 (i)). Otherwise it would show as read-only "other".
- **New: the form mark is one seam.** `form_get` is the one place that feeds the form, research's snapshot and the writer's input. Marking `validations.length_cm` there (never stored) gives all three the cm rule from one read (LC3 (c)).
- **Rule 17.**
  - **Grounded:** the shop's shapes, from the orchestrator's read-only read of 2026-12-09 (value `["25.0","25.0","25.0"]`, validation `min` `0.0`). The fixtures use exactly these.
  - **Not observed:** what the shop stores after a write of `["25","25"]`. My Shopify docs search was refused permission. LC1 (g) compares canonical forms, so no row depends on it. The try-out's publish checks it, and a refusal is loud: `metafieldsSet` userErrors fail the step and name the key.
- **Re-derived tests, named in the plan:**
  - `cr11_c1b_the_tests_each_kind_offers` (gains the `DecimalList` row);
  - the engine and `place.rs` `DrawnLine` literals (gain `group: None, total: false`);
  - callers of `illustration_points_set` / `_reset` (gain `part: None`);
  - the IC4 Place points vitest mock.
- **Stay green unchanged:** `id2_c2b` and `ic2_c3b`. Their fields are a dimension without unit lengths and a text field, both still ineligible.

## Delegated choices (recorded in master plan §8 v20)
- **Minimum and maximum:** checked per entry on lists only.
- **Commas:** converted by the screens, never by the core.
- **Entry form:** canonical strings, trailing zeros dropped.
- **Conditions:** any entry passes; `any_of` compares numbers.
- **Guide lengths:** a field used by any guide, any item type or set, computed at read time.
- **Field change:** the label follows the new field only when it was the old field's name. The snapshot is re-baselined with the new field's current value.
- **List dimensions:** take parts for new lines; existing lines are kept and show the sum.
- **New parts line defaults:** part name = the shown name without its plural `s`; side top; total off.
- **The spots call:** the model is not told the count. Parts are numbered by their start.
- **Points:** humans win per part, and humans for every part settle a mismatch.
- **Total:** one row further out.
- **Count change:** drops model parts and asks again through `may_queue`.
- **The strip:** shows a caption.
- **Research:** treats a guide length like a Dimension (Measured, measurement answer, cm tenths). Only those fields gain `length_cm` in their descriptor.
- **The writer:** "50 cm, 50 cm"; a non-length list reads "1, 2".

## For the orchestrator (not done by this round)
- **Other tracks' documents made stale:** `master_plan_illustrator.md` §5 DI1, DI2, DI4, DI5.7, GS, PP. The v20 notes of `master_plan_corrections.md` §5 say what each gains.
- **Evidence fold:** the shop's `list.number_decimal` shapes (the read of 2026-12-09) into `docs/intention/evidence/`.
- **Line numbers:** the plan's code line numbers are approximate (`~`). CR33's merged changes moved some of them.
