---
phase: CR9_rule_editor_and_session_fields
title: The property-rule editor and the properties at session creation — in Settings → Shooting templates a Rules list under the type's cards (+ Rule, each condition three pickers in a row, property → condition → value, the rule named from its conditions until renamed and read back as one sentence, drag to order, delete with a confirmation, every change saved at once), the rule's shots edited on the same cards (changed and added shots marked, a left-out shot shown and brought back, shots added and dragged into the final and shooting order), and the New session dialog showing the properties the type's rules use, prefilled from the item, before the session opens
difficulty: medium
projection: no
depends_on: [CR8_property_rules]
blocked_on: none
---
# CR9 — The rule editor and the properties at session creation (book 10G §11 rules 4 and 6, changelog D25)

**Tracker:** APPROVED (2026-11-30, opus; re-review r2) — R1-1 resolved as corrected (an emptied "is any of" condition saves); perimeter clean; settings Vitest 172 green, typecheck, clippy, fmt green. Two r1 notes stay in the backlog.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
Book **10G §11 rule 6** (with its picker paragraph) and the session-creation half of **rule 4**, on top of CR8's
mechanism, storage and service:
(U1) **the Rules list and the conditions** (§5 **RE2**, **RE3**): the commands over `TemplateRulesService`; under the
type's cards a Rules list (+ Rule, name, the read-back sentence, drag to order, delete with a confirmation); a selected
rule shows its conditions as rows of three pickers (property → condition → value), "+ condition", ×.
(U2) **the rule's shots on the same cards** (§5 **RE4**): a selected rule turns the cards into the rule's shots — changed
and added shots marked, a left-out shot shown and brought back, shots added, an added shot dragged into the final or the
shooting order; every change saved at once.
(U3) **the properties at session creation** (§5 **NS**): the New session dialog shows, after the item is chosen, the
fields the type's rules use (only those), prefilled from the item, with the item form's own inputs, saved to the item as
the form saves them; "Open session" opens it.
**Not here:** a design prototype (owner: built from the description, the simple style); new screens beyond §11; rules
shared between types; the phone editing rules or properties (its "Fill item properties" is unchanged).

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 3 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR9·C<n>(<row>)`. Tests are named after their row (`cr9_c1a_<slug>`, Rust and TypeScript alike).
- **Open details:** read 10G §11 rule 6 first, then `master_plan_corrections.md` §5 RE, NS, §6 (v6), then pick the
  smallest option with the existing components and tokens (design handoff; no new design). Record each under
  **Assumptions**.
- §3's Perimeter rule applies. It names the construction-only edits this plan expects.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR9_rule_editor_and_session_fields.md`.
- **Implementer: Claude** (the orchestrator launches with `PSM_IMPLEMENTER=claude`). The plan sets no `implementer:` key.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Commands; the Rules list; conditions as three pickers; name and read-back; order; delete (RE2, RE3) | 7 | 18 | yes (Rust desktop commands, core service read; TypeScript Mac; testkit; guide) |
| U2 | The rule's shots on the same cards: marks, leave out / bring back, add, drag into order (RE4) | 4 | 9 | yes (TypeScript Mac; guide) |
| U3 | The New session dialog's properties step (NS) | 2 | 5 | yes (TypeScript Mac; guide) |
| **Total** | | **13** | **32** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §3, **§4.9, §4.10, §5 PR, ET, RE, NS**, §6 (v6), §8 (v6), §9.
- Book `10G` §3 (editor layout), **§11 whole**; changelog D25.
- `docs/intention/evidence/design_handoff.md` (existing components and tokens only).
- `plans/CR8_property_rules.md` §What planning found, and its Review log (CR8's assumptions are binding here).
- Guide: `02_architecture.md` §Shooting templates (the CR8 rows), `04_change_impact.md` §Shooting templates.

## What planning found (verified in code)
- **The editor** is `features/settings/TemplatesSection.tsx`: `TemplateCard` takes callbacks (`onPresets`, `onLabel`,
  `onReplace`, `onRemove`) and the card's number from `order`, so a rule's shot can reuse the card with rule callbacks.
  Its `RemoveButton` is the confirmation popover ("Remove <title> and its example photo?" / Keep / Remove). Drag is
  dnd-kit `SortableContext` over container ids with `moved(ids, active, over)`; the order switch "Final order" /
  "Shooting order"; `change(op)` sets the returned template and clears the error; a failure re-reads (`failure`).
  `PresetPreview` draws the crop and takes the CR7 drag (`onPosition`). The zoom draft saves after `ZOOM_SAVE_MS`.
- **Its tests mock the whole module** `@/services/templates` with an exact export list
  (`t1_templates_editor.test.tsx:25–29`, also `cr7_frame_position.test.tsx`). New wrappers therefore go in a **new
  module** `services/templateRules.ts`; an existing test that renders `TemplatesSection` and does not mock it gets the
  rules read rejected (no Tauri in jsdom), which RE3 shows quietly inside the Rules area. Adding a `vi.mock` of the new
  module to an existing test is a construction-only edit (§3 rule (b)).
- **Pickers.** `ChoiceSelect` (`components/ui/select`, used for Shape) and `Checkbox` exist; `chooseValue`
  (`@/test/select`) drives `ChoiceSelect` in tests. The form's field inputs are `INPUTS[kindOf(definition)]`
  (`features/form/MetafieldInput.tsx:53`, `kinds.ts`) with `FieldInputProps {id, label, kind, definition, value,
  onChange, onBlur}`.
- **New session** (`features/sessions/NewSessionDialog.tsx`): an existing item → `adoptItem`/`refreshItem` →
  `createSession(item.id)` → `onOpened(id)`; a new item → `createItem` → `createSession` → `onOpened`. Session creation
  prefills the type's preset defaults (`prefill_defaults`, in `createSession`'s transaction). The form reads values with
  `getForm(itemId)` and writes with `setAttributeValue(itemId, key, value)` (`services/attributes.ts`). Its tests
  (`p18_item_search`, `p59_item_type_picker`, `h2_search_pictures`, `p13_publish_runs`) mock `@/services/items` and
  `@/services/sessions`, not templates.
- **Commands** are thin wrappers over a service in `spawn_blocking` (`commands/templates.rs` `run`), registered in
  `specta_builder()` (`src-tauri/src/lib.rs:3399–3413`); the configured integration comes from
  `commands/attributes.rs::integration(app)`.

## Shared for all units
- **Suite (U1 Rust rows):** CR8's `shop(a)`, `table(a)`, `rules(a)` fixtures, copied into `cr9_rule_fields.rs`.
- **Vitest (U1, U2):** mocks as `t1_templates_editor.test.tsx:13–31` plus `vi.mock('@/services/templateRules', …)` with
  every wrapper of §4.10 as `vi.fn()`. `getTemplate` → `t()` (8, "Table", containers A=1 "Front", B=2 "Side", C=3
  "Detail", final 1–3, shooting 1–3). The rule fixture `rule2` (a `RuleDto`): id 41, `display_name` "Extensions is 2",
  `sentence` "Table where Extensions is 2", one condition `{key: custom.extensions, label: Extensions, kind: integer,
  test: is, values: ["2"], unit: null, state: ready, stale_values: []}`, shots in final order A (`template`), T id
  1099511627777 "Top view" (`added`), B (`changed`, zoom 10), C (`template`), indexes as CR8·C9(a). `fields` →
  `[Extensions integer, Shape choice [Round, Square, Oval], Width dimension units [CENTIMETERS, MILLIMETERS] unit_names
  {cm, mm}, Folding boolean]`.
- **Vitest (U3):** `NewSessionDialog` with `@/services/items`, `@/services/sessions` mocked as `p18_item_search.test.tsx`,
  plus `@/services/templateRules` (`templateRuleKeys`) and `@/services/attributes` (`getForm`, `setAttributeValue`).
- **Core mechanisms:** none (CR8's are used).

## Unit 1 — Commands, the Rules list and the conditions (10G §11 rule 6; RE2, RE3)

**Unit id:** `CR9·U1` · **Rows:** CR9·C1–C7 · **Changes app files:** yes

### Goal
The commands of §4.10 over `TemplateRulesService` (with `rule_keys`); the TS wrappers; under the cards a Rules list:
"+ Rule" adds and selects a rule; each row shows the name (editable) and the read-back sentence, a drag handle and ×
(with a confirmation); the selected rule shows its conditions, each three pickers in a row, "+ condition" and ×; every
change is saved at once and the returned rules replace the list.

### Read first
- `apps/desktop/src-tauri/src/commands/{templates.rs (run, DTOs, PresetsInput), attributes.rs (integration)}`;
  `src-tauri/src/lib.rs` (`specta_builder`).
- `crates/core/src/services/template_rules.rs` (CR8), `services/property_rules.rs` (`rule_fields`).
- `apps/desktop/src/features/settings/{TemplatesSection.tsx, PresetPreview.tsx}`, `components/ui/{select.tsx,
  checkbox.tsx, input.tsx, popover.tsx, dialog.tsx}`.
- Tests `features/settings/__tests__/{t1_templates_editor.test.tsx, cr7_frame_position.test.tsx}`, `@/test/select`.

### Files
- **New:**
  - `apps/desktop/src/services/templateRules.ts` (wrappers and types, §4.10).
  - `apps/desktop/src/features/settings/RulesList.tsx` (the list) and `apps/desktop/src/features/settings/RuleConditions.tsx`
    (the condition rows).
  - `crates/testkit/tests/suite/cr9_rule_fields.rs` (C1) and its `mod` line.
  - `apps/desktop/src/features/settings/__tests__/cr9_rules_editor.test.tsx` (C2–C7).
- **Edited:**
  - `crates/core/src/services/template_rules.rs`: `rule_keys(item_type)` (RE2).
  - `apps/desktop/src-tauri/src/commands/templates.rs`: the DTOs and commands of §4.10 (a `rules_run` helper like `run`,
    building `TemplateRulesService` with `integration(app)`); `src-tauri/src/lib.rs`: their registration;
    `apps/desktop/src/services/bindings.ts` (regenerated).
  - `apps/desktop/src/features/settings/TemplatesSection.tsx`: renders `RulesList` under the cards and holds the
    selected rule (U2 uses it).
- **Construction-only edits expected:** a `vi.mock('@/services/templateRules', …)` in `t1_templates_editor.test.tsx`
  and `cr7_frame_position.test.tsx` only if their assertions are disturbed by the rules read (listed in the handoff).
- **Earlier tests expected to change in behaviour:** none.

Guide:
- `02_architecture.md` §Shooting templates: the commands, `services/templateRules.ts`, `RulesList`, `RuleConditions`.
- `01_product.md`: the Shooting template row (the editor's Rules list).

### Core mechanisms
None.

### Ordered tasks
1. **`rule_keys(item_type)`** (RE2): the keys the type's rules' conditions use, distinct, in rule order then condition
   order; `[]` without a template or rules.
2. **Commands and DTOs** (§4.10), each returning the template's whole `Vec<RuleDto>` (except `template_rule_fields`,
   `template_rule_keys`); registered; bindings regenerated (`npm run build` once, then `cargo test -p psm-desktop
   export_bindings`).
3. **Wrappers** `services/templateRules.ts` (§4.10).
4. **`RulesList`** (RE3): under `.template-cards`, heading "Rules", hint, the rows, "+ Rule"; a row is a button that
   selects the rule (`aria-pressed`), the name `Input` (saves on blur/Enter; Escape restores), the sentence, a drag handle
   (dnd-kit sortable over rule ids, its own `DndContext`), × with the confirmation of §6. Selected: the conditions under
   its row and the cards above show its shots (U2). A failed rules read shows the §6 text inside the Rules area (not
   `role="alert"`); every other failure as today's `failure` (alert, then re-read).
5. **`RuleConditions`** (RE3): one row per condition, three pickers (property `ChoiceSelect` from `templateRuleFields`;
   condition `ChoiceSelect` by kind; value by kind: option checkboxes, typed values as chips, yes/no needs none, number
   fields with the unit shown, two for "between"), "+ condition" (a local row until its property is chosen), × (saves
   without it). Choosing a property saves the condition with the kind's first test and no values; ticking, typing (on
   blur/Enter) or choosing saves the whole list (`templateRuleConditionsSet`). States: `incomplete` → "Pick a value";
   `unavailable` → "No longer in the <type> form"; stale values ticked with "(no longer an option)".
6. Tests; guide.

### Criteria (7 criteria, 18 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR9·C1(a) | `TemplateRulesService::rule_keys` (suite `cr9_rule_fields.rs`) | `shop`; `table`; rule 1 `[extensions is 2, table_shape any_of Round]`, rule 2 `[quantity between 7 12, extensions is 1]`; `rule_keys("Table")`; `rule_keys("table ")`; `rule_keys("Chair")` (no template) | `["custom.extensions", "custom.table_shape", "custom.quantity"]`; the same (type key); `[]` | RE2 (the properties the type's rules use; NS reads them), 10G §11 rule 4 |
| CR9·C2(a) | the Rules list (Vitest, `TemplatesSection`, type "Table", `templateRulesList` → `[]`) | open; press "+ Rule" (`templateRuleAdd` → `[newRule]`: id 42, `display_name` "New rule", `sentence` "Table: add a condition", no conditions) | `templateRulesList(8)` called once; heading "Rules" under the cards; after the press `templateRuleAdd(8)` called once; the rule's row is pressed (`aria-pressed="true"`), shows "New rule" and "Table: add a condition", and one empty condition row (its "Property of condition 1" picker, nothing chosen) is shown | RE3, 10G §11 rule 6 ("add a rule … set its conditions") |
| CR9·C2(b) | same | `templateRulesList` → `[rule2]` | the row shows the name field with value "" and placeholder "Extensions is 2", and the text "Table where Extensions is 2" | RE3 ("reads back as one sentence"; named from its conditions until renamed) |
| CR9·C2(c) | same | `templateRulesList` rejects | the Rules area shows "Rules could not be read." and no element with `role="alert"`; the cards are shown as before | RE3 (a failed read never blocks the template) |
| CR9·C3(a) | the property picker (rule2 selected) | press "+ condition"; choose "Shape" in "Property of condition 2" | `templateRuleConditionsSet(41, [{key: custom.extensions, test: is, values: ["2"], unit: null}, {key: custom.table_shape, test: any_of, values: [], unit: null}])` called once; the property picker's options are exactly Extensions, Shape, Width, Folding | RE3 ("the property picker lists only the fields of that item type's form … whose kind can be compared"), 10G §11 rule 6 |
| CR9·C3(b) | the value of a choice (the returned rule has the shape condition) | tick "Round", then "Oval" | two saves; the second with the shape condition `values: ["Round", "Oval"]`; the condition picker of row 2 shows only "is any of" | RE3 (choice → "is any of" with the shop's options to tick) |
| CR9·C3(c) | a yes/no property | a new condition row; choose "Folding"; then choose "is no" | first save `{custom.folding, test: yes, values: []}`; second `{…, test: no}`; no value field in that row | RE3 (yes/no → "is yes"/"is no") |
| CR9·C4(a) | a number property (rule2's row 1) | the condition picker's options; choose "between"; type 7 in "From" and 12 in "To", leaving each | options exactly "is", "at least", "at most", "between"; after the From blur no save (incomplete, shown "Pick a value"); after the To blur one save `{custom.extensions, test: between, values: ["7", "12"], unit: null}` | RE3 (number → is / at least / at most / between with number fields) |
| CR9·C4(b) | a dimension property | a new row; choose "Width"; choose "at least"; type 120; leave | the save `{custom.width, test: at_least, values: ["120"], unit: "CENTIMETERS"}` (the field's first unit); the row shows the unit "cm" beside the number field | RE3 ("the unit shown"), PR3 (the unit rule) |
| CR9·C4(c) | removing a condition | rule2 with two conditions; press × "Remove condition 2" | one save with only the extensions condition | RE3 ("+ condition" / × ) |
| CR9·C5(a) | naming | rule2; type "2 ext" in "Name of rule 1", press Enter; then clear it and leave | `templateRuleNameSet(41, "2 ext")`; then `templateRuleNameSet(41, "")` | RE3, RE1 (renamed; blank goes back to the written name) |
| CR9·C6(a) | ordering rules | rules `[rule2, ruleRound]` (id 43); play the rules list's drag end `{active: 43, over: 41}` | `templateRulesReorder(8, [43, 41])` called once; the rows show in the new order at once | RE3 ("rules are ordered by dragging") |
| CR9·C6(b) | deleting a rule | rule2; press × "Delete rule Extensions is 2"; press "Keep"; press × again; press "Delete" | after Keep no call; after Delete `templateRuleDelete(41)` once; the list shows the returned rules | RE3 ("can be deleted (with a confirmation)") |
| CR9·C7(a) | an unavailable condition | a rule whose condition `{key: custom.legs, label: custom.legs, state: unavailable}`; its sentence ends " — not used until every condition is complete" | the row shows "No longer in the Table form"; the sentence is shown as given | RE3, PR4 (a field removed from the form) |
| CR9·C7(b) | a stale option | a rule whose shape condition has `values: ["Round", "Hexagon"]`, `stale_values: ["Hexagon"]` | "Round" and "Hexagon (no longer an option)" are ticked; unticking Hexagon saves `values: ["Round"]`; Hexagon is then not offered | RE3 (an option the shop removed) |
| CR9·C7(c) | an incomplete condition | a rule whose condition `{custom.extensions, test: is, values: [], state: incomplete}` | its row shows "Pick a value" | RE3, PR4 |
| CR9·C7(d) | saving a failure | `templateRuleConditionsSet` rejects with "not a number" | `role="alert"` reads "not a number"; `templateRulesList(8)` is called again (the stored rules replace the edit) | RE3 ("every change saves at once"; a failure is shown and nothing saved is lost, 10G §3) |
| CR9·C7(e) | the read-back after a save | rule2; the save returns the rule with `display_name` "Extensions is 2 and Shape is Round", `sentence` "Table where Extensions is 2 and Shape is Round" | the row shows the new sentence and placeholder | RE2, PR6 |

### Delegated choices
- Whether the condition pickers sit in one CSS grid row or a flex row (existing tokens; the three pickers in a row).
- Whether typed text values become chips on Enter or on blur (both save).
- Whether the rules list's drag uses its own `DndContext` or the cards' (its own keeps the two sorts apart).

### Notes
- Every write returns the template's whole rule list; the list state is replaced by it (no client-side merge).
- The read-back sentence and the written name come from the service (`RuleDto.sentence`, `display_name`), one source
  for the Mac's Template window, the phone and the editor.

### Unit test commands
- `cargo test -p psm-testkit --test suite -- cr9_rule_fields:: cr8_template_rules::`
- `cd apps/desktop && npm run build` (once), then `cargo test -p psm-desktop export_bindings`
- `cd apps/desktop && npx vitest run src/features/settings` · `npm run typecheck`
- `cargo clippy -p psm-core -p psm-testkit -p psm-desktop --all-targets -- -D warnings`

## Unit 2 — The rule's shots on the same cards (10G §11 rule 6; RE4)

**Unit id:** `CR9·U2` · **Rows:** CR9·C8–C11 · **Changes app files:** yes

### Goal
With a rule selected, the cards show `RuleDto.shots` (in final or shooting order by their indexes): a changed card is
marked "Changed", an added card "Added", a left-out card "Left out" with "Bring back"; a type card's × leaves it out (no
confirmation); presets edited on a type card save as the rule's change; the add tile adds a rule shot; an added card has
the full card (name, description, example, presets, × with the confirmation) and is the only draggable kind. "Back to
the template" (the selected row pressed again, or the button of §6) shows the type's cards.

### Read first
- `apps/desktop/src/features/settings/TemplatesSection.tsx` (`TemplateCard`, `useZoomDraft`, `RemoveButton`, `dragEnd`,
  the add tile), `PresetPreview.tsx` (`onPosition`).
- `master_plan_corrections.md` §5 **RE4**, §6 (v6).

### Files
- **New:** `apps/desktop/src/features/settings/__tests__/cr9_rule_shots.test.tsx` (C8–C11).
- **Edited:** `apps/desktop/src/features/settings/TemplatesSection.tsx` (`TemplateCard` gains `mark` and the rule
  actions; the cards and add tile follow the selected rule); `apps/desktop/src/styles/globals.css` only for the mark
  (`.template-card[data-mark]`, existing tokens).
- **Earlier tests expected to change in behaviour:** none (no rule selected = today's editor).

Guide: `02_architecture.md` §Shooting templates (the rule view of the cards); `01_product.md` (the rule's shots).

### Core mechanisms
None.

### Ordered tasks
1. **Cards follow the selection.** `selectedRule ? rule.shots : template.containers`, sorted by `final_index` /
   `shoot_index` (rule) or `final_no` / `shoot_no` (type). A rule card's number is its `final_no` / `shoot_no`, a
   left-out card shows "Left out" instead of a number.
2. **Marks.** `data-mark="changed" | "added" | "left_out"` on the card and the §6 word beside the name.
3. **Type card in a rule** (mark `template` or `changed`): `onPresets(p)` → `templateRuleShotSet(rule, container.id,
   {left_out: false, …p})`; × (aria "Leave out <title>") → `templateRuleShotSet(rule, id, {left_out: true, …the card's
   presets})`; its name, description and photo are the type's (read-only in a rule: no name input, no Replace).
   Left-out card: dimmed, "Bring back" → `{left_out: false, …}`; no other control.
4. **Added card**: today's card with `templateRuleShotPresetsSet`, `templateRuleShotLabelSet`,
   `templateRuleShotExampleSet`, × with today's confirmation → `templateRuleShotRemove`.
5. **Add tile in a rule**: "Add shot" (choose photos: one `templateRuleShotAdd(rule, path)` per photo) and "Add without a
   photo" (`templateRuleShotAdd(rule, null)`).
6. **Drag in a rule**: only added cards have the drag handle; `dragEnd` computes `moved(ids, active, over)` over the
   shown order (every shot id, left-out included) and calls `templateRuleShotsOrderSet(rule, shooting, ids)`; a drop that
   would move a type card is ignored (no call).
7. Tests; guide.

### Criteria (4 criteria, 9 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR9·C8(a) | the cards with rule2 selected (Vitest) | open "Table"; press rule2's row | cards in order A, T, B, C with numbers 1, 2, 3, 4; T `data-mark="added"` with "Added"; B `data-mark="changed"` with "Changed"; A and C no `data-mark`; the zoom output of B reads "10 % · 1.11×" | RE4 ("a changed or added card is marked"), 10G §11 rule 6 |
| CR9·C8(b) | same | press "Shooting order"; then press rule2's row again (deselect) | in shooting order A, B, C, T with numbers 1, 2, 3, 4; after deselecting, the type's cards A, B, C and no `data-mark` | RE4 (the same cards in shooting order; back to the template) |
| CR9·C9(a) | a type card in a rule | on B, choose Shape "1:1" | `templateRuleShotSet(41, 2, {left_out: false, split: false, shape: "1:1", zoom: 10, frame_position: {x: 50, y: 50}})` once; `setPresets` not called | RE4, ET1 (the rule stores the change; the type's template is untouched) |
| CR9·C9(b) | same | on C press × "Leave out Detail"; the returned rule has C `left_out`; then press "Bring back" on C | first `templateRuleShotSet(41, 3, {left_out: true, split: false, shape: null, zoom: 0, frame_position: {x: 50, y: 50}})` with no confirmation; C shows "Left out" and no number; then the same with `left_out: false` | RE4 ("a left-out card shows as left out and can be brought back") |
| CR9·C9(c) | same | A type card in a rule | no name input and no "Replace photo" button on A; `removeContainer` never reachable from it | RE4 (a rule changes framing or leaves out; a type shot's name and photo are the template's) |
| CR9·C10(a) | the add tile in a rule | press "Add without a photo" | `templateRuleShotAdd(41, null)` once; `addContainer` not called | RE4 ("it can add shots"), 10G §11 rule 2 |
| CR9·C10(b) | an added card | on T: type "Top" in its name and leave; press × "Remove Top view", then "Remove" | `templateRuleShotLabelSet(1099511627777, "Top", "")`; `templateRuleShotRemove(1099511627777)` after the confirmation only | RE4 (an added shot is a full card) |
| CR9·C11(a) | dragging an added card | final order; play the drag end `{active: 1099511627777, over: 3}` | `templateRuleShotsOrderSet(41, false, [1, 2, 3, 1099511627777])` once | RE4 ("place them in the final order … among the type's shots") |
| CR9·C11(b) | same | shooting order; drag end `{active: 1099511627777, over: 1}`; then drag end `{active: 2, over: 1}` (a type card) | first `templateRuleShotsOrderSet(41, true, [1099511627777, 1, 2, 3])`; the second makes no call; only T has a drag handle | RE4 (the shooting order; type shots are not reordered by a rule) |

### Delegated choices
- The exact place of the mark word (beside the name or on the badge line).
- Whether a left-out card keeps its example in black and white at reduced opacity or shows only its name.

### Notes
- A type card in a rule sends its full presets; CR8's service stores only the fields that differ from the type's (ET1),
  so the mark can go back to none when every field equals the type's again.
- The CR7 crop drag works on rule cards unchanged (`onPosition` → the rule's `onPresets`).

### Unit test commands
`cd apps/desktop && npx vitest run src/features/settings` · `npm run typecheck`

## Unit 3 — The properties at session creation (10G §11 rule 4; NS)

**Unit id:** `CR9·U3` · **Rows:** CR9·C12–C13 · **Changes app files:** yes

### Goal
In the New session dialog, once the session exists (existing or new item), the dialog reads the type's rule keys; when
there are any, it shows a properties step — the item's title, the hint, the fields of those keys with the form's own
inputs, prefilled from `getForm` — and "Open session"; each field saves to the item as the form saves it. Without keys
(or when reading them fails) the session opens at once, as today.

### Read first
- `apps/desktop/src/features/sessions/NewSessionDialog.tsx` (all), `features/form/{MetafieldInput.tsx (INPUTS,
  FieldInputProps), kinds.ts (kindOf), useFormState.ts (how a field saves)}`, `services/attributes.ts` (`getForm`,
  `setAttributeValue`).
- Tests `features/sessions/__tests__/{p18_item_search.test.tsx, p59_item_type_picker.test.tsx}`.

### Files
- **New:** `apps/desktop/src/features/sessions/SessionProperties.tsx` (the step);
  `apps/desktop/src/features/sessions/__tests__/cr9_new_session_properties.test.tsx` (C12–C13).
- **Edited:** `apps/desktop/src/features/sessions/NewSessionDialog.tsx`.
- **Earlier tests expected to change in behaviour:** none (their rule-keys read rejects → the session opens at once).

Guide: `01_product.md` §New session (the properties step); `02_architecture.md` (the step and its reads).

### Core mechanisms
None.

### Ordered tasks
1. After `createSession` resolves (both paths), `templateRuleKeys(item.item_type)`; `[]` or a rejection → `onOpened(id)`
   at once.
2. Otherwise `getForm(item.id)`; the step shows, in the order of the keys, each form field whose `definition.key` is a
   rule key, with `INPUTS[kindOf(definition)]`, its value the form's (`field.value`, else empty). Keys without a form
   field are skipped.
3. A choice, yes/no or option input saves on change; a typed input saves on blur; each with
   `setAttributeValue(item.id, key, value)` (as the form). A save failure shows its text (`role="alert"`) and keeps the
   step open.
4. "Open session" (also Enter) → `onOpened(id)`. Delegated: what closing the dialog at this step does (the session
   already exists).
5. Tests; guide.

### Criteria (2 criteria, 5 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR9·C12(a) | the New session dialog, a new item (Vitest) | type "Oak table"; Create "Oak table" with SKU and type "Table"; `createItem` → item 7 (type "Table"); `createSession` → session 70; `templateRuleKeys("Table")` → `["custom.extensions"]`; `getForm(7)` → fields Extensions (integer, no value) and Notes (textarea) | `onOpened` not called yet; the step shows one field "Extensions" (an `IntInput`) and no "Notes"; type 2 and leave the field → `setAttributeValue(7, "custom.extensions", 2)` once; press "Open session" → `onOpened(70)` | NS, 10G A16 ("the session-creation step shows the extensions field for a table and the rule follows what is entered") |
| CR9·C12(b) | the dialog, an existing item | choose an existing local item 9 (type "Table"); `createSession` → 90; rule keys `["custom.extensions", "custom.table_shape"]`; `getForm(9)` → Extensions value 1, Shape (choice) value "Round" | the step shows Extensions with 1 and Shape with "Round" selected (prefilled), in that order; choosing "Square" saves `setAttributeValue(9, "custom.table_shape", "Square")` | NS ("prefilled from the item"; choices save on change), 10G §11 rule 4 ("it can be a mix") |
| CR9·C13(a) | no rules | a new item of type "Chair"; `templateRuleKeys("Chair")` → `[]` | `onOpened` called with the session id right after `createSession`; `getForm` not called | NS (only types whose rules use properties get the step) |
| CR9·C13(b) | the rule-keys read fails | an existing item; `templateRuleKeys` rejects | `onOpened` called with the session id; no step | NS (never blocks a session) |
| CR9·C13(c) | a save failure | C12(a); `setAttributeValue` rejects with "not a number" | `role="alert"` reads "not a number"; the step stays; "Open session" still opens | NS |

### Delegated choices
- Closing the dialog at the step: it opens the session or just closes (the session exists either way; the smallest).
- Whether the step reuses the dialog's `sku-entry` styles or the form's field layout.

### Notes
- The session is created before the step so a property saved there is recorded as an undo step of that session and
  announces it (CR8 RU6): the phone and the Mac show the rule's shots at once.
- Preset defaults are written by `createSession`, so the step shows them prefilled; the person can change them there.

### Unit test commands
`cd apps/desktop && npx vitest run src/features/sessions` · `npm run typecheck`

## Guide files (flow §7A)
- `01_product.md`: the Shooting template row (the Rules list, the rule's cards, the sentence); §New session (the
  properties step).
- `02_architecture.md` §Shooting templates: the commands, `services/templateRules.ts`, `RulesList.tsx`,
  `RuleConditions.tsx`, the rule view of the cards; `features/sessions/SessionProperties.tsx`.
- `04_change_impact.md` §Shooting templates: "a new comparable attribute kind → `property_rules::comparable`/`fits`,
  `RuleConditions.tsx`'s pickers and PR3 together"; "the New session dialog reads `templateRuleKeys` after
  `createSession`".

## Closing gate (once, after the last unit)
Run one command at a time:
1. `cd apps/desktop && npm run build` (first)
2. `cargo test --workspace`
3. `cargo clippy --workspace --all-targets -- -D warnings`
4. `cargo fmt --all -- --check`
5. `tools/sidecar/build.sh --stub --test`
6. `cd apps/desktop && npm run typecheck`
7. `npm test`

## Review mode
The reviewer reads the units in order and runs each command below once:
- `cd apps/desktop && npx vitest run src/features/settings src/features/sessions` · `npm run typecheck`
- `cargo test -p psm-testkit --test suite -- cr9_rule_fields::`

Only B1–B4 block. Also check, by reading:
- **Commands** are thin (no rule logic outside `TemplateRulesService`).
- **Editor.** No rule selected = today's editor byte for byte; a rule's type card cannot rename, replace or remove the
  type's shot; only added cards drag; every control saves at once and a failure re-reads.
- **New session.** The session opens at once whenever there are no rule keys or they cannot be read.
- **Tests.** The changed earlier tests are exactly the construction-only ones listed, plus any the handoff lists with
  its clause.

Notes go to `docs/implementation/backlog_corrections/CR9_rule_editor_and_session_fields.md`.

## Manual try-out (the narrative is built from this; book 10G A11–A16)
The orchestrator builds the app from this branch for the work Mac (camera helper with `--sdk`, as for CR7). You need a
table type with an "Extensions" field (a number) and a chair type with a "Quantity" field in the shop.
1. **A table rule.** Settings → Shooting templates → Table. Under the cards press **+ Rule**. In the condition row pick
   **Extensions**, **is**, type **2**. The rule is named "Extensions is 2" and reads "Table where Extensions is 2".
2. **Its shots.** With the rule selected, the cards are the rule's. Zoom shot 2 out a little: its card says
   **Changed**. Press **Add without a photo**: a new card says **Added**; name it "Top view" and drag it after shot 1.
   Switch to **Shooting order** and drag it to the end. Press × on shot 3: it shows **Left out**; press **Bring back**.
   Press the rule's row again: the table's own cards are as before.
3. **A11.** Start a session for a table with 2 extensions: the containers are the rule's (Top view second), the Template
   window says "Rule in use: Extensions is 2", and the phone's ⋯ drawer shows Template "Extensions is 2". A table with 1
   extension, or none filled in, gets the table's own shots and "Table template".
4. **A13.** Make a chair rule: **Quantity**, **between**, 7 and 12 (named "Quantity 7–12"), with shot 1 zoomed. A chair
   with quantity 12 gets it; one with 6 does not.
5. **A12.** Add a second table rule with two conditions (Extensions is 2, and Shape is Round). A round table with 2
   extensions gets that one; a square one gets "Extensions is 2". Make two one-condition rules both match an item: the
   one higher in the list wins; drag to swap them and the other wins.
6. **A14.** Change the table's own shot 1 (zoom or name). Open the rule: its shot 1 shows the change.
7. **A15.** Open a table session with Extensions empty and shoot two shots. Set Extensions to 2 in the item form: the
   two photos stay where they are, with the same framing; the next shots follow the rule (the Top view is asked for).
8. **A16.** New session → create a new table: before the session opens, the dialog shows **Extensions**. Type 2 and
   press **Open session**: the session uses the rule.
9. Note the clock time of anything that looks wrong, and bring back that day's log file:
   `~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log` (the `template.rule` lines show each
   change of rule).

## Review log

### 2026-11-30 — implement r1 (Claude Opus 5.5, `PSM_IMPLEMENTER=claude`)
**Built.** U1 (`bc53a984`): `TemplateRulesService::rule_keys` (distinct condition keys in rule then condition order, `[]`
without a template; type key lookup); fifteen thin commands + DTOs in `commands/templates.rs` (`rules_run` builds the
service with `attributes::integration`; `ContainerDto::from(Container)` and `presets_of` factored out of the existing
mapping, no behaviour change), registered, `bindings.ts` regenerated; `services/templateRules.ts`; `RulesList.tsx` (heading,
hint, rows: name input, sentence as the select button with `aria-pressed`, drag handle in its own `DndContext
id="template-rules"`, delete popover, "+ Rule" adds and selects); `RuleConditions.tsx` (property / condition / value
pickers by kind, "+ condition", ×, states); `TemplatesSection.tsx` holds the rules and `selectedRule`; suite
`cr9_rule_fields.rs` (C1), Vitest `cr9_rules_editor` (C2–C7, 17 tests). U2 (`6354c42b`): the cards follow the selected
rule (`TemplateCard` + `mark`, `typeInRule`, `onBringBack`; the card body split into `TemplateCardBody`, same DOM with no
rule), rule add tile, rule drag (added cards only), "Back to the template"; `.template-card[data-mark]` CSS; Vitest
`cr9_rule_shots` (C8–C11, 9 tests). U3 (`20c43821`): `SessionProperties.tsx`, `NewSessionDialog.tsx` reads
`templateRuleKeys` after `createSession` on both paths; Vitest `cr9_new_session_properties` (C12–C13, 5 tests). Guide
01, 02, 04.
**Assumptions** (handoff §Assumptions): choosing a test whose values are not complete yet (e.g. "between" from "is 2")
is held on the row until the numbers parse, then saved (C4(a)); the rules are re-read whenever the type's template
object changes (a rule's shots follow it); the select button is the sentence; closing the dialog at the properties step
just closes it; a failed `getForm` or no matching form field opens the session at once; an emptied field is cleared
(`clearAttribute`) as the form does; typed kinds also save on "Open session".
**Deviations:** U2's commit also touches `RulesList.tsx` and `RuleConditions.tsx` (Tailwind layout utilities for the
"three pickers in a row"; the plan allowed `globals.css` only for the mark). No earlier test changed; no
construction-only edit was needed (`t1_templates_editor`, `cr7_frame_position` and the sessions tests pass unchanged:
the unmocked rules read rejects quietly).

### 2026-11-30 — review r1 (Opus 5.5) — CHANGES_REQUESTED
**Gate.** Tracker IMPLEMENTED; checkpoints `bc53a984`, `6354c42b`, `20c43821` (+ close `b6a2884f`) exist. **Perimeter:**
the committed paths of each unit are exactly the handoff's declared files (U2's `RulesList.tsx`/`RuleConditions.tsx`
layout utilities are a declared deviation; no earlier test changed). **Checks (Review mode, once each):** `npx vitest run
src/features/settings src/features/sessions` 45 files / 247 tests green; `npm run typecheck` green; `cargo test -p
psm-testkit --test suite -- cr9_rule_fields::` 1 passed. The implementer's closing-gate stamp (workspace, clippy, fmt,
sidecar stub, `npm test`) stands.
**Verified correct.** `rule_keys` (distinct, rule then condition order, type key, `[]` without a template); the fifteen
commands are thin (`rules_run` builds `TemplateRulesService` with `attributes::integration`; only DTO mapping and
`TestKind::parse`; `state`/`mark` serde names are snake_case); `ContainerDto::from`/`presets_of` refactor is
output-identical. Editor with no rule selected renders CR7's DOM (the body split is a fragment, `data-mark` absent, the
sortable not disabled); a type card in a rule has no name input, no description, no Replace, its × calls
`templateRuleShotSet(left_out: true)` with no confirmation and can never reach `removeContainer`; only added cards carry
a drag handle and a drop whose active card is not `added` makes no call; every rule write goes through `ruleChange`
(the returned list replaces the state; a failure sets the alert and re-reads `templateRulesList`). New session: both
paths go through `proceed`; `[]`, an empty type, a failed keys read, a failed `getForm` or no matching form field call
`onOpened` at once. Every row C1–C13 has a test at its boundary that asserts the row's exact outcome and would fail on a
wrong one (read; C3(b), C4(a), C9(b), C11(b), C13(c) traced through the code paths). H1–H8 hold (no external write, no
file or pixel work, commands thin, no platform literal added to core).
**Finding R1-1 (B1, route production).** `RuleConditions.tsx` `ConditionRow.save` saves only when `complete(test,
values)`; for `any_of` that withholds the save when the last option is unticked or the last chip removed. RE3: "every
pick, tick, chip and number (on blur or Enter, when it parses) saves the whole condition list"; RE1: "Conditions may be
stored incomplete … the editor saves each pick". Reproduced (temporary Vitest probe, deleted): rule "Shape is Round",
untick Round → 0 saves, the box shows unticked and "Pick a value", the sentence still reads "Table where Shape is
Round", and the stored rule keeps matching round tables; reopening shows Round ticked again. Correction: save every
`any_of` tick and chip change (values may be empty); keep the parse gate only for number fields (C4(a)). Files:
`RuleConditions.tsx`, `cr9_rules_editor.test.tsx` (the untick case beside C3(b)/C7(b)), `docs/guide/02_architecture.md`
(its "once the values are complete" sentence).
**Notes** (backlog_corrections/CR9_rule_editor_and_session_fields.md): comma or leading-dot decimals in a number
condition are held silently; an empty property picker when `templateRuleFields` fails shows no message.

### 2026-11-30 — fix r2 (Opus 5.5) — IMPLEMENTED (fix 1)
**R1-1.** `RuleConditions.tsx` `ConditionRow.save` now calls `onSave` when the test is `any_of` or the values are
complete; the `complete()` gate therefore still holds number tests (is / at least / at most / between) until they
parse, as C4(a) requires, while every tick and chip change of an `any_of` condition saves, down to `values: []`
(CR8 stores it incomplete; the sentence and matching follow the stored rule). Test
`cr9_c3b_unticking_the_last_option_saves_the_condition_with_no_values` (rule "Shape is Round", untick Round → exactly one save `any_of` with `[]`, box
unticked, "Pick a value"). Guide `02_architecture.md` sentence updated. **Checks:** `npx vitest run
src/features/settings` 30 files / 172 tests green; `npm run typecheck` green. No Rust file changed (no clippy, fmt or
suite run needed). **Divergences:** none.

### 2026-11-30 — re-review r2 (Opus 5.5) — APPROVED
**Gate.** Tracker IMPLEMENTED (fix 1); fix checkpoint `536538de` exists. **Perimeter:** `git show --stat 536538de` =
`RuleConditions.tsx`, `cr9_rules_editor.test.tsx`, `docs/guide/02_architecture.md` (R1-1's allowed files) + this plan
(Tracker, Review log) + the fix handoff; nothing else. HEAD `a7964b8a` differs from the checkpoint only by the r2 prompt.
**Checks (once each):** `npx vitest run src/features/settings` 30 files / 172 tests green (includes
`cr9_rules_editor.test.tsx`, 18 tests); `npm run typecheck` green; `cargo clippy --workspace --all-targets -- -D
warnings` green; `cargo fmt --all -- --check` green. No Rust file changed, so no cargo suite.
**R1-1 resolved as corrected.** `ConditionRow.save` calls `onSave` when `next.test === 'any_of'` or `complete(...)`:
every checkbox tick/untick (stale options included) and chip removal of an `any_of` condition saves the whole list, down
to `values: []`; `addTyped` still saves only a non-empty new chip (an empty blur makes no call); number tests keep the
parse gate (C4(a) unchanged and green); yes/no unaffected. `changeTest` cannot reach `any_of` with a truncating slice:
choice/text kinds offer only `any_of` and the Radix select fires `onValueChange` only on a change. New test
`cr9_c3b_unticking_the_last_option_saves_the_condition_with_no_values` asserts exactly one
`templateRuleConditionsSet(43, [{…, test: 'any_of', values: [], unit: null}])`, the box unticked and "Pick a value"; it
fails on the pre-fix code (r1 probe: 0 calls). Guide sentence updated; no other guide line states the old gate.
**Triage:** no blocking item remains. **Notes:** none new; the two r1 notes stay in
`backlog_corrections/CR9_rule_editor_and_session_fields.md`. Narrative written.
