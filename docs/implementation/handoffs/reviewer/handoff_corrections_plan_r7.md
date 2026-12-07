---
plan: corrections
role: plan
round: 7
state: DONE
date: 2026-11-30
actor: pipeline-planner (Claude Opus 5.5)
---
# Handoff — corrections track, plan round 7: milestones CR10 and CR11 (changelog D26, book 10G §12 rule sets)

**Summary.**
- **Gate.** Passed. The intention map reads **RATIFIED** (2026-10-24); 10G is ratified (2026-11-16); §12 records the
  owner's decisions of 2026-11-30 as changelog **D26** (it amends §11 rules 1, 2, 6; rules 3, 4, 5, 7 unchanged). CR9's
  Tracker line reads APPROVED (2026-11-30). Worktree clean at `1eb2f3e9` before this session.
- **Milestones.** Two, split where the contract is stable (CR10 closes green with sets usable and their own orders in every
  session reader; CR11 widens the conditions and adds a separate, view-only comparison). Counted with `grep` on
  `^| CR<n>·C<k>(<row>)`:

  | Milestone | Unit | What | Criteria | Rows |
  |---|---|---|---|---|
  | `CR10_rule_sets_and_order_per_set` | U1 | order per set (storage, effective template, service, older data), reset command, `template.rule` after commit, "New set" (ET6, ET4, RE1, RU5, PR6) | 7 | 21 |
  | | U2 | the set bar, the set frame and line, × wording (RE5, RE4) | 6 | 15 |
  | | U3 | dragging in a set and Own order (RE6); "set" on the Mac, phone and New session (RU7); zoom-then-drag fix (ZD) | 3 | 9 |
  | `CR11_all_fields_and_comparison` | U1 | every kind but photo lists, "is any of" per kind, built-in values, `rule_fields`, validation, text (PR v7, RE1) | 8 | 26 |
  | | U2 | the picker: every field, tests per kind, ticks + typed values, Yes/No, comma, "Fields could not be read" (RE3) | 5 | 11 |
  | | U3 | comparison storage, service, quiet removal, commands (CP1–CP4) | 4 | 11 |
  | | U4 | Compare on the card: picker and view (CP5) | 2 | 7 |
  | **Total** | | | **35** | **100** |
- **Settings.** CR10 `depends_on: [CR9_rule_editor_and_session_fields]`, `difficulty: high`; CR11 `depends_on:
  [CR10_rule_sets_and_order_per_set]`, `difficulty: medium`. `projection: no` for both (reason in master plan §3 v7).
  Implementer Claude (`PSM_IMPLEMENTER=claude`, no `implementer:` key).
- **Not touched.** Code and book are untouched. Nothing is committed.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner. 10G §12 and D26 decide the behaviour; the details §12 leaves to planning are recorded as points in
master plan §8 (v7), each with what the narrative should offer. One reading goes beyond the book's words ("once dragged
in a set" = once the Original's shots are reordered in it, so placing an added shot keeps the set following the
Original); it reconciles §12 rule 4's two sentences with §11 rule 2 and is recorded as a Book-pending row (finding 2).

## Files written (full write perimeter)
| File | Change |
|---|---|
| `docs/implementation/plans/CR10_rule_sets_and_order_per_set.md` | New: the milestone plan in CR9's format. Frontmatter; Tracker `NOT_STARTED`; units table; Read first; what planning found (verified in code, incl. fixtures counted by type and every component that renders "rule"); shared fixtures (suite `own(a, r, t)`, Vitest sets `sets`, `round`, `newSet`, `five`, `ordered`); per unit: goal, read first, files, construction-only edits, earlier tests expected to change (each with its clause), core mechanisms, tasks, criteria with trace cells, delegated choices, notes, unit test commands; guide files; closing gate; review mode; manual try-out (A17–A20 from the owner's "Sets" on Armchairs); empty Review log. |
| `docs/implementation/plans/CR11_all_fields_and_comparison.md` | New: the same format; try-out A21–A22. |
| `docs/implementation/master_plan_corrections.md` | v7. **Header and goal:** the v7 note; §1 goal and "Not in this track". **Process:** §2 rows (D26 / 10G §12; contracts list; plan list); §3 CR10/CR11 delta (units, split reason, gates, implementer, projection off and why, perimeter). **Names:** §4.4 test stems; new §4.11 (CR10) and §4.12 (CR11); a v7 note on §4.10's accessible names. **Contracts (§5), dated v7, citing 10G §12:** PR1–PR4, PR6 amended (all kinds but `media_list`; `any_of` per kind; built-in values; "New set"); ET4 amended (own lists and comparisons on removal); new **ET6** (order per set, Invariant ET6); RU5 amended (after commit); RU7 amended ("Set in use", phone row "Set"); RE1 amended (order writes, the name, values, the message table) placed before the editor rows; RE3 amended (picker per kind); RE4 amended (× wording, drag in a set); new **RE5** (set bar), **RE6** (order in a set), **ZD** (zoom draft); NS amended (hint); new **CP** (CP1–CP5, Invariant CP, the comparison). **Rest:** §6 texts (v7); §7 tracker (v7); §8 points (v7, incl. other tracks' stale rows); §10 rows, totals (11 milestones, 34 units, 147 criteria, 462 rows) and sequencing. |
| `docs/implementation/phases_corrections.txt` | Two header comments (CR10, CR11) and `CR10_rule_sets_and_order_per_set`, `CR11_all_fields_and_comparison` appended. |
| `docs/implementation/handoffs/reviewer/handoff_corrections_plan_r7.md` | This file. |

Nothing else was touched: no code; no book chapter or evidence file; no guide file (the plans order the guide updates);
no other track's file; no tracker row of another phase; no `STATUS*.md`; no archgraph state (there is none in this repo);
no scratch files.

## The milestones in plain words
**CR10 — sets, and a set's own order.**
- **Sets.** What CR9 called a rule is a **set**; the template's own shots are the **Original**, always first. Above the
  cards a set bar shows the set being edited (its name, its condition sentence, how many shots it changes), arrows to the
  previous and next set, a list to jump to any set and to drag their priority, and "+ Set". The open set's name,
  conditions and delete are edited right there; the Rules list under the cards goes.
- **Always clear what is being edited.** In a set the cards are framed in a set colour and a line says "Editing set Sets:
  changes apply only to Armchairs where Quantity is 1–5 · Original" (Original is a button back). × on the Original says
  **Delete shot** and asks first; in a set it says **Leave out in this set** and acts at once (Bring back undoes it).
- **Own order.** In a set any card can be dragged in the final or the shooting order; once the Original's shots are
  reordered there, the set keeps its own order ("Own order", with "Use the Original's order" to go back). Sessions of
  items matching the set ask for the shots, place them, and publish in that order, on the Mac and the phone; the Original
  and the other sets are untouched. A shot added to the Original later goes last in a set's own order.
- **Words and fixes.** The Template window says "Set in use: …", the phone's drawer row is "Set", the New session hint
  says "set". The `template.rule` log line is written only once the change is saved; a crop dragged right after moving
  the zoom slider is no longer lost.

**CR11 — every field, and comparing shots.**
- **Every field.** A set's conditions can use every field of the item type's form (built-in ones such as Title, Tags or
  "Restoration done", and every shop field), except photo lists. Every field offers "is any of": its own values as ticks
  (options, Yes/No) and typed made-up values; numbers also keep is / at least / at most / between. "1,5" means 1.5. When
  the fields cannot be read the conditions say so.
- **Compare.** On any card, Compare → another item type → one of its sets → one of its shots: that shot shows beside the
  card's own shot, the same size, each with its own crop, so the framing can be matched. It is remembered per card and
  set until removed, changes nothing, is never shown in sessions or on the phone, and disappears quietly when what it
  points at is deleted.

## What planning found beyond the prompt (verified in code)
1. **One order code serves every reader.** Placement, Next, Main renumbering (the publish order), the Mac's views and the
   phone all read `effective` through `current_shot::template_of` → `settle` (CR8 RU1), and the editor's view uses the same
   `sequences`. ET6 changes only `sequences`; no reader needs its own change.
2. **"Once dragged" needs a reading.** CR9 already drags added shots in a rule (§11 rule 2), and §12 rule 4 says that
   until dragged a set follows the Original "with its added shots where the person placed them". RE1 (v7) reads "dragged"
   as "the Original's shots reordered in the set": placing an added shot keeps following the Original (later Original
   reorders still reach the set); reordering the Original's shots makes the order own until reset. Book-pending row for
   the orchestrator (CR10 adds it to `01_product.md`).
3. **Container ids are reused.** `template_containers.id` has no `AUTOINCREMENT`; removing the container with the largest
   id and adding one reuses the id. Without cleanup, a set's own order (and a comparison) would treat the new container
   as the removed one. ET4 (v7) removes the id from own lists and CP3 deletes the comparisons, in the removing
   transaction; CR10·C5(a) and CR11·C16(c) assert the reuse as a precondition and then our outcome.
4. **The remap already works with differing orders.** `remap` maps slots by container identity through the stored
   `(final_no, container_id)` pairs; CR10·C4 proves a change of set mid-session with an own final and shooting order keeps
   every photo in its own shot and that the held current shot stays (CS1).
5. **After commit reaches every caller.** `SqliteStore::transaction` is the only `Store` transaction and `SqliteTx` the only
   `StoreTx`; an `after_commit` queue there fixes the CR8 note for every caller of `settle`. `drop_on_container` with an
   unknown number is a public action that rolls back after `settle` (CR10·C7(a)).
6. **"New set" needs no data rewrite.** The view shows "New set" for a set with no ready condition, whatever `auto_name`
   holds, so older rows stored as "New rule" read right.
7. **Built-in fields mostly settle already.** Conditions keep their definition's `integration` (`core` for built-ins) and
   `form_fields(…, Some("core"))` returns the built-in fields of the layout; only the title needs the item's own column
   (`items.title`), since it is never an attribute row.
8. **A made-up value for a choice matches only valid stored values.** `values.rs` stores a value outside the options as
   invalid, and PR2 reads valid rows only; so a made-up option matches items once the shop adds that option (or a value
   the shop removed). Recorded in §8 (v7) so the narrative can say it.
9. **The comparison needs no new reads of other templates.** `listTemplates`, `getTemplate` and `templateRulesList` already
   give the picker every type, set and shot with example paths and effective presets; only storing and reading back the
   comparison is new.
10. **Every place a person reads "rule"** is listed in CR10's findings (the Rules list, the toolbar button, the Template
    window, the phone's row, the New session hint, the auto name); no other component renders it.

## Choices made (master plan §8 v7; the narratives state them)
- An order is own per order (final or shooting); the reset button resets the order on screen.
- A left-out shot does not drag and keeps its place in an own order.
- Reordering a set while one of its sessions is open moves no placed photo by number (as for the Original today); a change
  of set keeps every photo in its shot.
- "Rule" stays in code, storage and the log line; every text the person reads says "set".
- Choice values compare by the name rule (case and punctuation folded), like text; money by amount only; dates, colours,
  links and references as text by the name rule.
- A yes/no field shows two ticks and no typed box; stored "is yes"/"is no" conditions keep working and show as ticks.
- Numbers keep "is" as the first test; "is any of" is offered last.
- One comparison per card per set, read live; removed without a message when what it names is deleted.

## Earlier tests the implementers will change (each listed per unit in the plans)
- CR10: `t1_c6j` (× wording); `cr9_rules_editor.test.tsx` (navigation through the set bar; C2, C5, C6 replaced by
  CR10·C8–C11); `cr9_rule_shots.test.tsx` (navigation, × wording; C11(b)'s second half replaced by CR10·C14(c));
  `cr8_c11b` (a type reorder is now an own order); inline `cr8_c7d` ("New set"); the CR8·C23(a)/(b) wording tests
  (rewritten as CR10·C15(a)/(b)); `lv3_drawers.test.tsx` (row "Set").
- CR11: inline `cr8_c5d` (its `any_of` on a number case); suite `cr8_c11a` (four cases now accepted), `cr8_c15c` (replaced by
  CR11·C6(a)); `cr9_c3c` (yes/no, replaced by CR11·C11(a)), `cr9_c4a` (five options), `cr9_c7b` (stale option, replaced by
  CR11·C10(c)).

## For the orchestrator
- **Launch:** `PSM_IMPLEMENTER=claude tools/pipeline/run_phase.sh phase CR10_rule_sets_and_order_per_set`, then, once CR10
  is APPROVED, the same for `CR11_all_fields_and_comparison`. CR9 is APPROVED (verified on its Tracker line).
- **Stale rows in other documents, to fold** (master plan §8, v7): `master_plan_live.md` §5 PH (the phone drawer's row
  "Template" → "Set"); book 10G §2 vocabulary (a set, the Original) and §11 rule 5 "names the rule in use" (now "Set in
  use"); the Book-pending row CR10 adds (finding 2).
- **Counts.** CR10: 16 criteria, 45 rows; CR11: 19 criteria, 55 rows. Track totals: 11 milestones, 34 units, 147 criteria,
  462 rows, from `grep` over the eleven plan files (37 + 53 + 59 + 22 + 29 + 30 + 30 + 70 + 32 + 45 + 55).
