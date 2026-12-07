---
plan: CR9_rule_editor_and_session_fields
role: implement
round: 1
state: DONE
date: 2026-11-30
actor: claude-opus-5.5 (pipeline-implementer, PSM_IMPLEMENTER=claude)
---
# Handoff — CR9 implement r1

## What was built
- **Rules under the type's cards (U1).** Settings → Shooting templates → a type: a "Rules" heading with its hint under
  the cards. "+ Rule" adds a rule and selects it (one empty condition row at once). Each rule row has a name box (the
  name written from the conditions as placeholder; Enter or leaving saves, Escape restores, blank goes back to the
  written name), the read-back sentence ("Table where Extensions is 2"), which is also the button that selects the
  rule, a drag handle (reorders the rules) and × with "Delete the rule “…”?" Keep / Delete. The selected rule shows its
  conditions as three pickers in a row: property (only the type's comparable shop fields) → condition ("is any of";
  "is yes"/"is no"; "is"/"at least"/"at most"/"between") → value (option checkboxes, with a stale option ticked as
  "(no longer an option)"; typed texts as chips; nothing for yes/no; a number field with the unit's short name, two
  "From"/"To" for between). "+ condition" and × per row. Every complete pick saves the whole condition list; the rules
  the service returns replace the list. "Pick a value" for an incomplete condition, "No longer in the <type> form" for
  an unavailable one; a failed rules read shows "Rules could not be read." quietly; a failed write shows the alert and
  re-reads the rules.
- **The rule's shots on the same cards (U2).** With a rule selected the cards are its shots, in final or shooting order:
  "Changed" / "Added" / "Left out" marks; a type shot keeps split, shape, zoom and the crop drag (saved as the rule's
  change) but no name box, description or Replace, and its × leaves it out at once; a left-out shot shows "Bring back";
  an added shot is a full card (name, description, photo, presets, × with the usual confirmation) and the only card that
  drags; the add tile reads "Add shot" / "Add without a photo"; "Back to the template" (or pressing the rule again)
  shows the type's own cards. With no rule selected the editor is CR7's.
- **Properties at session creation (U3).** New session: after the session is created (existing or new item), if the
  item type's rules use properties, the dialog shows "Properties for the shots", the item's title, the hint and only
  those fields with the item form's own inputs, prefilled; choices save on change, typed values on leaving the box;
  "Open session" (or Enter) opens it. No rules, or a failed read, opens the session at once as before.
- **Backend.** `TemplateRulesService::rule_keys`; fifteen thin Tauri commands over `TemplateRulesService` with their DTOs
  (`RuleDto`, `RuleConditionDto`, `RuleShotDto`, `RuleFieldDto`, `RuleUnitDto`, `ConditionInputDto`,
  `ShotChangeInputDto`); `bindings.ts` regenerated; `services/templateRules.ts` wrappers.

## Tests → criterion rows
| Row | Test |
|---|---|
| CR9·C1(a) | `crates/testkit/tests/suite/cr9_rule_fields.rs::cr9_c1a_rule_keys_distinct_in_rule_then_condition_order` |
| CR9·C2(a) | `cr9_rules_editor.test.tsx::cr9_c2a_plus_rule_adds_and_selects_a_rule_with_an_empty_condition_row` |
| CR9·C2(b) | `…::cr9_c2b_a_row_shows_the_written_name_as_placeholder_and_the_sentence` |
| CR9·C2(c) | `…::cr9_c2c_a_failed_rules_read_shows_quietly_and_the_cards_stay` |
| CR9·C3(a) | `…::cr9_c3a_choosing_a_property_saves_the_condition_with_the_kinds_first_test` |
| CR9·C3(b) | `…::cr9_c3b_ticking_options_of_a_choice_saves_each_and_offers_only_is_any_of` |
| CR9·C3(c) | `…::cr9_c3c_a_yes_no_property_saves_is_yes_then_is_no_with_no_value_field` |
| CR9·C4(a) | `…::cr9_c4a_a_number_between_saves_once_both_bounds_parse` |
| CR9·C4(b) | `…::cr9_c4b_a_dimension_saves_with_the_fields_first_unit_shown_beside_the_number` |
| CR9·C4(c) | `…::cr9_c4c_removing_a_condition_saves_the_list_without_it` |
| CR9·C5(a) | `…::cr9_c5a_renaming_saves_the_name_and_blank_goes_back_to_the_written_name` |
| CR9·C6(a) | `…::cr9_c6a_dragging_a_rule_reorders_the_list_at_once` |
| CR9·C6(b) | `…::cr9_c6b_deleting_a_rule_asks_first` |
| CR9·C7(a) | `…::cr9_c7a_an_unavailable_condition_says_it_is_no_longer_in_the_form` |
| CR9·C7(b) | `…::cr9_c7b_a_stale_option_is_ticked_and_once_unticked_not_offered` |
| CR9·C7(c) | `…::cr9_c7c_an_incomplete_condition_asks_for_a_value` |
| CR9·C7(d) | `…::cr9_c7d_a_failed_save_is_shown_and_the_stored_rules_are_read_again` |
| CR9·C7(e) | `…::cr9_c7e_the_read_back_follows_the_saved_rule` |
| CR9·C8(a) | `cr9_rule_shots.test.tsx::cr9_c8a_a_selected_rule_shows_its_shots_marked_in_final_order` |
| CR9·C8(b) | `…::cr9_c8b_shooting_order_then_back_to_the_types_cards` |
| CR9·C9(a) | `…::cr9_c9a_framing_a_type_card_in_a_rule_saves_the_rules_change` |
| CR9·C9(b) | `…::cr9_c9b_leaving_out_a_type_card_and_bringing_it_back` |
| CR9·C9(c) | `…::cr9_c9c_a_type_card_in_a_rule_cannot_rename_replace_or_remove_the_types_shot` |
| CR9·C10(a) | `…::cr9_c10a_the_add_tile_adds_a_rule_shot` |
| CR9·C10(b) | `…::cr9_c10b_an_added_card_is_a_full_card_over_the_rule_shot_commands` |
| CR9·C11(a) | `…::cr9_c11a_dragging_an_added_card_in_final_order` |
| CR9·C11(b) | `…::cr9_c11b_dragging_in_shooting_order_moves_only_added_cards` |
| CR9·C12(a) | `cr9_new_session_properties.test.tsx::cr9_c12a_a_new_table_shows_only_the_rule_fields_before_the_session_opens` |
| CR9·C12(b) | `…::cr9_c12b_an_existing_item_is_prefilled_and_a_choice_saves_on_change` |
| CR9·C13(a) | `…::cr9_c13a_a_type_without_rule_keys_opens_at_once` |
| CR9·C13(b) | `…::cr9_c13b_a_failed_rule_keys_read_opens_at_once` |
| CR9·C13(c) | `…::cr9_c13c_a_save_failure_is_shown_and_open_session_still_opens` |

Vitest files live in `apps/desktop/src/features/settings/__tests__/` (C2–C11) and
`apps/desktop/src/features/sessions/__tests__/` (C12–C13). Core mechanisms: none (as the plan says).

## Assumptions
1. **A test change whose values are not complete is held on the row** (e.g. "is 2" → "between": From keeps 2, To empty)
   and saved once every number parses; a change that stays complete (is ↔ at least ↔ at most, yes ↔ no) saves at once.
   This is how C4(a)'s "after the From blur no save … after the To blur one save" reads; RE3 "a number (on blur or Enter,
   when it parses)".
2. **The rules are re-read whenever the type's template changes** (any type-card write), since a rule's shots follow
   the type's template (ET4); C2(a)'s "`templateRulesList(8)` called once" holds on open.
3. **The rule row's select button is its sentence** (`aria-pressed`); the name box sits beside it (an input cannot be
   inside a button).
4. **Rules drag** in their own `DndContext` with `id="template-rules"` (delegated choice: keeps the two sorts apart). The
   tests tell the two contexts apart by that id.
5. **"+ Rule" selects** the rule in the returned list that was not there before (else the last).
6. **Typed text values become chips** on Enter and on leaving the box (delegated: both save).
7. **Condition pickers** sit in a flex row (Tailwind utilities, existing tokens).
8. **Left-out card** is dimmed (opacity .5, dashed border), keeps its name and mark, shows only "Bring back"; the
   "Bring back" button's accessible name is "Bring back <title>" (§4.10's list), its text "Bring back".
9. **The mark word** sits beside the name in the card heading.
10. **Closing the dialog at the properties step just closes it** (delegated: the session exists and is in the list).
11. **A failed `getForm`, or rule keys none of which is a field of the form, opens the session at once** (NS's "never
    blocks a session"; a key without a form field is skipped).
12. **An emptied field is cleared** (`clearAttribute`), as the item form does; typed values not yet left are saved when
    "Open session" is pressed (so a stepper click or a typed value is never lost).
13. **Typed kinds** in the step (save on blur): text, textarea, int, decimal, money, dimension, weight, url, date,
    color, tags; every other kind saves on change.
14. **The step uses the dialog's `sku-entry` form layout** with the form's field layout per field (delegated).
15. **`RuleUnitDto.short`** = the `unit_names` key whose value is the code, else the code (a DTO mapping, no rule logic).
16. **An unknown test name** from the editor is refused with "the condition does not fit the property" (the command
    parses it before the service).

## Deviations
- U2's checkpoint also edits `RulesList.tsx` and `RuleConditions.tsx` (Tailwind layout utilities for the
  three-pickers-in-a-row layout and the rules list); the plan named `globals.css` "only for the mark", so I used
  utilities instead of new CSS rules for the layout.
- `commands/templates.rs`: the existing `TemplateDto` container mapping and `template_container_presets_set`'s presets
  parsing were factored into `ContainerDto::from(Container)` and `presets_of` (reused by the rule commands); output
  unchanged (existing tests green).
- No earlier test changed and no construction-only `vi.mock` was needed: `t1_templates_editor`, `cr7_frame_position`
  and the sessions tests pass unchanged (the unmocked rules read rejects in jsdom; the Rules area shows its quiet text,
  the dialog opens at once).

## Files changed
Declared write perimeter (all committed):
- U1 `bc53a984`: `crates/core/src/services/template_rules.rs`, `crates/testkit/tests/suite/main.rs`,
  `crates/testkit/tests/suite/cr9_rule_fields.rs` (new), `apps/desktop/src-tauri/src/commands/templates.rs`,
  `apps/desktop/src-tauri/src/lib.rs`, `apps/desktop/src/services/bindings.ts`,
  `apps/desktop/src/services/templateRules.ts` (new), `apps/desktop/src/features/settings/RulesList.tsx` (new),
  `apps/desktop/src/features/settings/RuleConditions.tsx` (new), `apps/desktop/src/features/settings/TemplatesSection.tsx`,
  `apps/desktop/src/features/settings/__tests__/cr9_rules_editor.test.tsx` (new), `docs/guide/01_product.md`,
  `docs/guide/02_architecture.md`.
- U2 `6354c42b`: `apps/desktop/src/features/settings/TemplatesSection.tsx`, `apps/desktop/src/features/settings/RulesList.tsx`,
  `apps/desktop/src/features/settings/RuleConditions.tsx`, `apps/desktop/src/styles/globals.css`,
  `apps/desktop/src/features/settings/__tests__/cr9_rule_shots.test.tsx` (new), `docs/guide/01_product.md`,
  `docs/guide/02_architecture.md`.
- U3 `20c43821`: `apps/desktop/src/features/sessions/SessionProperties.tsx` (new),
  `apps/desktop/src/features/sessions/NewSessionDialog.tsx`,
  `apps/desktop/src/features/sessions/__tests__/cr9_new_session_properties.test.tsx` (new), `docs/guide/01_product.md`,
  `docs/guide/02_architecture.md`, `docs/guide/04_change_impact.md`.
- Close: `docs/implementation/plans/CR9_rule_editor_and_session_fields.md` (Tracker line, Review log), this handoff.
No database schema, no archgraph, no other role's files. Mutation-probe files: none (flow.md §4: no mutation regime).

## Checkpoint SHA
U1 `bc53a984` · U2 `6354c42b` · U3 `20c43821` · close: the `CHECKPOINT (not approved): CR9 close` commit after this file.

## Stamp
Per-unit commands (each green): `cargo test -p psm-testkit --test suite -- cr9_rule_fields:: cr8_template_rules::` (18
passed); `npm run build` + `cargo test -p psm-desktop export_bindings`; `npx vitest run src/features/settings` (162);
`npx vitest run src/features/sessions` (76); `npm run typecheck`; `cargo clippy -p psm-core -p psm-testkit -p psm-desktop
--all-targets -- -D warnings`.

Closing gate, once, one command at a time:
1. `cd apps/desktop && npm run build` — ok.
2. `cargo test --workspace` — run as `cargo test --workspace --exclude psm-testkit` (all ok; 0 failed) then
   `cargo test -p psm-testkit` (suite 1760 passed, 0 failed), so that each foreground command stays under the tool's
   10-minute limit; together they are the whole workspace.
3. `cargo clippy --workspace --all-targets -- -D warnings` — ok.
4. `cargo fmt --all -- --check` — ok.
5. `tools/sidecar/build.sh --stub --test` — ok.
6. `cd apps/desktop && npm run typecheck` — ok.
7. `npm test` — 191 files, 1400 tests passed.
Pre-existing failures: none.

## Manual try-out
1. Build the app from this branch; in the shop have a table type with an "Extensions" number field (and, for step 6, a
   "Shape" choice field).
2. Settings → Shooting templates → Table. Under the cards press **+ Rule**. In the empty row pick **Extensions**, then
   **is**, type **2**, press Enter. The row reads "Table where Extensions is 2" and the name box shows "Extensions is 2"
   in grey.
3. The rule is selected (its sentence is highlighted): the cards are now the rule's. Zoom shot 2 a little: it says
   **Changed**. Press **Add without a photo**: a new card says **Added**; name it "Top view" and drag it after shot 1.
   Switch to **Shooting order** and drag it to the end. Press × on shot 3: it shows **Left out**; press **Bring back**.
4. Press **Back to the template** (or the rule's sentence again): the table's own cards are as before.
5. Type a name in the rule's name box ("2 ext"), press Enter; clear it and click away: it goes back to "Extensions is 2".
6. Add a second rule (Shape is Round); drag the rules to swap them; delete one (× → Delete).
7. New session → create a new table: before the session opens the dialog shows **Properties for the shots** with
   **Extensions**. Type 2, press **Open session**: the session's Template window says "Rule in use: Extensions is 2".
   A chair (no rules) opens at once as before.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
