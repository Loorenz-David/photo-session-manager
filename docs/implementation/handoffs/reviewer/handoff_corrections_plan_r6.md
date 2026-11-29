---
plan: corrections
role: plan
round: 6
state: DONE
date: 2026-11-30
actor: pipeline-planner (Claude Opus 5.5)
---
# Handoff — corrections track, plan round 6: milestones CR8 and CR9 (changelog D25, book 10G §11 property rules)

**Summary.**
- **Gate.** Passed. The intention map reads **RATIFIED** (2026-10-24); 10G is ratified (2026-11-16) and its §11 and §3
  amendment are the owner's decisions of 2026-11-29 recorded as changelog **D25**. The owner's 2026-11-29 answer (rule
  editor built from the description, no design prototype) is in §11 rule 6.
- **Milestones.** Two, split where the contract is stable (CR8 closes green with rules usable through its service and
  every session reading the effective template; CR9 adds only callers). Counted with `grep` on `^| CR<n>·C<k>(<row>)`:

  | Milestone | Unit | What | Criteria | Rows |
  |---|---|---|---|---|
  | `CR8_property_rules` | U1 | the shared mechanism (PR) | 7 | 26 |
  | | U2 | rules as differences, the effective template, the rules service, older data (ET, RE1) | 8 | 22 |
  | | U3 | applying it: the rule in use per session, remap, log line, the rule named (RU) | 8 | 22 |
  | `CR9_rule_editor_and_session_fields` | U1 | commands, Rules list, conditions as three pickers (RE2, RE3) | 7 | 18 |
  | | U2 | the rule's shots on the same cards (RE4) | 4 | 9 |
  | | U3 | the New session properties step (NS) | 2 | 5 |
  | **Total** | | | **36** | **102** |
- **Settings.** CR8 `depends_on: [CR7_simple_view_and_frame_position]` (CR7's Tracker line reads APPROVED),
  `difficulty: high`; CR9 `depends_on: [CR8_property_rules]`, `difficulty: medium`. `projection: no` for both (reason in
  master plan §3). Implementer Claude (`PSM_IMPLEMENTER=claude`, no `implementer:` key).
- **Not touched.** Code and book are untouched. Nothing is committed.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner. 10G §11 and D25 decide the behaviour; the open details are planning choices, each stated in
master plan §8 (v6) with how the owner can change it. The one reading that goes beyond the book's words ("keeps its
place" = keeps its shot) follows from §11's own acceptance A15 and is recorded as a Book-pending row (below, finding 2).

## Files written (full write perimeter)
| File | Change |
|---|---|
| `docs/implementation/plans/CR8_property_rules.md` | New: the milestone plan in CR7's format. Frontmatter; Tracker `NOT_STARTED`; units table; Read first; what planning found; shared fixtures (definitions, Table/Chair templates, rule `r2`, expected rects). Per unit: goal, read first, files, construction-only edits, core mechanisms, tasks, criteria with trace cells, delegated choices, notes, unit test commands. Then guide files, closing gate, review mode, manual try-out, empty Review log. |
| `docs/implementation/plans/CR9_rule_editor_and_session_fields.md` | New: the same format for the editor and the session step; its try-out is A11–A16 in owner words (table rule "Extensions is 2", chair rule "Quantity 7–12"). |
| `docs/implementation/master_plan_corrections.md` | v6. **Header and goal:** the v6 note; §1 goal and "Not in this track". **Process:** §2 rows (D25 §11 and the stale anchors; contracts list; plan list); §3 CR8/CR9 delta (unit order, split reason, gates, implementer, projection off and why, perimeter). **Names:** §4.4 test stems; new §4.9 (CR8) and §4.10 (CR9). **Contracts (§5):** **PR** (PR1–PR6, Invariant PR, the shared mechanism), **ET** (ET1–ET5, Invariant ET, the effective template), **RU** (RU1–RU7, Invariant RU), **RE** (RE1–RE4), **NS**. **Rest:** §6 texts (v6); §7 tracker (v6); §8 thirteen v6 points (incl. other tracks' stale rows); §10 CR8/CR9 rows, totals and sequencing. |
| `docs/implementation/phases_corrections.txt` | Two header comments (CR8, CR9) and `CR8_property_rules`, `CR9_rule_editor_and_session_fields` appended. |
| `docs/implementation/handoffs/reviewer/handoff_corrections_plan_r6.md` | This file. |

Nothing else was touched: no code; no book chapter or evidence file; no other track's file; no tracker row of another
phase; no `STATUS*.md`; no archgraph state (there is none in this repo); no scratch files.

## The milestones in plain words
**CR8 — property rules work end to end, without their editor.**
- **The shared mechanism.** A rule is one or more conditions on the item's own fields: a choice or text field "is any
  of" some values, a yes/no field "is yes"/"is no", a number, measurement or rating "is", "at least", "at most" or
  "between". All conditions must hold; an empty field matches nothing. When several rules match, the one with the most
  conditions wins; on a tie, the one higher in the list. It knows nothing of templates, so the measuring tape can reuse
  it.
- **Rules stored as differences.** Per type shot a rule can change its framing (split, shape, zoom, crop position) or
  leave it out, and it can add shots placed in the final and shooting order. Only the differences are stored, so a shot
  the rule does not change follows the type's template, also when it is edited later; a deleted type shot leaves its
  rules; a type shot added later appears in every rule.
- **Applied everywhere.** Every place that reads "the session's template" now reads the type's template with the
  matching rule applied: the Mac's containers and Template window (which names the rule), placement and framing on
  arrival, the current shot and Next, the warnings, Back to template, Shift the rest back, and the phone's shots, dock,
  live crop and ⋯ drawer (which names the rule).
- **A property changed mid-session.** The rule is chosen again; the next shots follow it; photos already placed stay in
  their shot with their framing; a photo whose shot the new rule leaves out stays in Main after the shots, marked as
  differing, until the person moves it. One log line per change.

**CR9 — the editor and the session step.**
- **Rules list** under the type's cards: + Rule; each condition is three pickers in a row (property → condition →
  value) offering only the comparable fields of that type's form, the shop's own options to tick, units shown; the rule
  is named from its conditions until renamed and reads back as one sentence ("Table where Extensions is 2"); drag to
  order; delete with a confirmation; every change saved at once.
- **The rule's shots on the same cards:** changed and added cards marked, a left-out card shown with "Bring back", shots
  added and dragged into the final or shooting order.
- **New session:** after choosing or creating the item, the dialog shows the fields the type's rules use (only those),
  prefilled from the item, before the session opens.

## What planning found beyond the prompt (verified in code)
1. **One door for every reader.** All 15 core readers of a session's template go through `current_shot::template_of`
   (`current_shot.rs:84`), and each already holds a `&mut dyn StoreTx`. CR8 makes that door return the effective
   template and settle the rule there, so no reader can be missed. The TypeScript reads the type template only in
   Settings.
2. **A placed photo's place is a number, not a shot.** `photo_places.slot` is the container's `final_no` (placement,
   `taken`, `differs`, Shift back, the phone view, the Mac grid). A rule that adds a shot before others renumbers them, so
   without a remap the type's shot-2 photo would sit in the rule's new shot 2, the current shot would skip the new shot
   and ask for shot 2 again — A15 would fail. RU3 remaps slots by container identity on a **change of rule** only, using
   a slot map stored per session (robust when the old rule was edited or deleted, row C22(b)); template edits keep 10G
   §7's behaviour. Book-pending row for the orchestrator: §11 rule 4's "keeps its place" = keeps its shot.
3. **A binding outside the template counts as none** (`current_shot.rs:91`, CS3), so a photo of a shot the new rule
   leaves out would go to Condition at the next arrival. RU4 marks it placed by hand at the switch: it stays, it is
   counted as differing, Back to template moves it.
4. **Added shots need ids that can never equal a type shot's** (bindings store container ids; container rowids are
   reused). ET3: their own `AUTOINCREMENT` table seeded at 2^40. They are not stored in `template_containers`, because an
   older build (the owner's zip fallback) would read them as type shots.
5. **Placement code knows no integration** (the attribute service gets it from settings). A condition keeps its
   definition's `integration`, so `settle` can read the type's form fields without settings (PR1, PR2).
6. **The phone does not refresh on a property change** (it listens to session and photo events only; the Mac reloads on
   history events). RU6 announces the session after every recorded attribute action.
7. **Exact unit conversion already exists** (`sameness.rs`, MC-A1: mm, cm, m, in; g, kg, lb via the shop's
   `unit_names`, i128 rationals). PR3 reuses it; anything else matches nothing.
8. **The template editor's tests mock `@/services/templates` with an exact export list**, so CR9's wrappers go in a new
   module (`services/templateRules.ts`), and a failed rules read never raises an alert.
9. **Construction-only edits, named in advance:** `p01_storage_identity.rs`'s table list (five tables); two production
   `Template { … }` literals (`rule: None`); TS template-view fixtures in `t2_template_containers`, `t3_template_warning`,
   `t4_template_shift` (2 lines each) and phone fixtures in `helpers.ts` (1) and `lv3_drawers.test.tsx` (2). No earlier
   test is expected to change behaviour: no earlier test has a rule.

## Choices made (master plan §8; the narratives state them)
- An unaccepted AI suggestion does not choose a rule until accepted.
- A field removed from the type's form, or a unit without a known factor, makes the condition hold for no item (falls
  back to the type's template, visible in the Template window); a choice option the shop removed stays visible as stale.
- Built-in fields (title, tags, …) are not offered as properties.
- The read-back says "Table where …" (no invented plural).
- The New session step shows whenever the type's rules use properties, prefilled (the owner can ask for "only when
  something is empty").
- A type shot in a rule keeps the type's name and photo; its × leaves it out without a confirmation.
- Known limits recorded: undo across a change of rule; a shutter already fired for a shot the new rule leaves out goes
  to Condition.

## For the orchestrator
- **Launch:** `PSM_IMPLEMENTER=claude tools/pipeline/run_phase.sh phase CR8_property_rules`, then, once CR8 is
  APPROVED, the same for `CR9_rule_editor_and_session_fields`. CR7 is APPROVED (verified on its Tracker line).
- **Stale rows in other documents, to fold** (master plan §8, v6): `master_plan_live.md` §5 CS1–CS8 and PH6 (the
  effective template; `PhoneSession.rule`, `PhoneItem.item_type`); `master_plan_templates.md` §5 P1; book 10G §2
  vocabulary (a rule, the effective template); the Book-pending row CR8 adds (finding 2).
- **Counts.** CR8: 23 criteria, 70 rows; CR9: 13 criteria, 32 rows. Track totals: 9 milestones, 27 units, 112
  criteria, 362 rows, from `grep` over the nine plan files (37 + 53 + 59 + 22 + 29 + 30 + 30 + 70 + 32).
