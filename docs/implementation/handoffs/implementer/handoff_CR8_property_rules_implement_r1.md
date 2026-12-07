---
plan: CR8_property_rules
role: implement
round: 1
state: DONE
date: 2026-11-30
actor: claude (Opus 5.5, PSM_IMPLEMENTER=claude)
---
# CR8 property rules — implement r1

## What was built
**In product terms.** A shooting template can now carry **property rules** that work end to end, without their editor
(that is CR9): a rule says "for items whose properties are like this, change these shots". Its conditions read the
item's own properties (a choice, yes/no or text "is any of"; a number, dimension, weight or rating "is / at least / at
most / between", units converted exactly). The **narrowest matching rule** applies (most conditions; a tie goes to the
rule higher in the list); an item that matches no rule, has the property empty, or whose field is no longer in its
type's form gets the type's template exactly as before. A rule stores only its differences: a type shot's framing
(split, shape, zoom, frame position) changed, a shot left out, shots added in both orders. Every place that reads a
session's template — the Mac's containers and Template window, placement on arrival, the current shot and Next,
presets, warnings, Back to template, Shift the rest back, the phone's shots and dock — now reads the **effective
template** (the type's template with the rule in use). The rule is chosen again at every read, so a property changed
while the session is open makes the next shots follow the new rule while photos already placed keep their shot and
framing (a photo whose shot the new rule leaves out stays in Main after the shots, marked as differing, until Back to
template). One log line names each change of rule. The Template window says "Rule in use: <name>" or "<type> template
(no rule applies)"; the phone's Item drawer has a "Template" row.

**Units and checkpoints.**
- **U1 `4ec68618`** — `crates/core/src/domain/property_rule.rs`, `crates/core/src/mechanisms/property_rules.rs`
  (`comparable`, `fits`, `state`, `holds`, `matches`, `choose`, `condition_text`, `rule_text`; i128 rationals,
  `checked_mul`, no floating point); `sameness.rs` `decimal`/`factor` → `pub(crate)`.
- **U2 `b36c7dca`** — rule types in `domain/template.rs`; `RULE_SHOT_ID_BASE` and `effective` in
  `mechanisms/template.rs`; `ensure_template_rule_tables` (five tables, AUTOINCREMENT seeded at 2^40); StoreTx rule
  methods + SQLite; ET4 cleanup on container remove / template delete; `session_delete.rs`; `services/property_rules.rs`
  (`properties`, `rule_fields`); `attributes::form_fields`; `services/template_rules.rs` `TemplateRulesService` (RE1).
- **U3 `b64c85c9`** — `template_rules::settle` (RU1–RU5) behind `current_shot::template_of(&mut tx, …)`;
  `TemplateView.rule_name/item_type`, DTO + `bindings.ts`; `PhoneSession.rule`, `PhoneItem.item_type`; RU6 announce in
  `AttributesService::act`; `TemplateInfoDialog` line; phone `itemRows` "Template" row; guide 01–05.
- **Close** — two RU6 test updates (Deviations), the dedupe of RU6's announce, tracker, Review log, this handoff.

## Tests → criterion rows
Rust unit rows (core mechanisms) in `crates/core/src/mechanisms/property_rules.rs` and `mechanisms/template.rs`; suite
rows in `crates/testkit/tests/suite/cr8_template_rules.rs` (U2) and `cr8_rules_in_session.rs` (U3); Vitest in
`features/workspace/__tests__/cr8_rule_in_use.test.tsx` and `phone/__tests__/cr8_rule_in_use.test.tsx`. Every
assertion is the row's exact outcome.

| Row | Test | Shape |
|---|---|---|
| C1(a) | `cr8_c1a_choice_is_any_of_holds` | exact `true` |
| C1(b) | `cr8_c1b_choice_other_option_does_not_hold` | exact `false` |
| C1(c) | `cr8_c1c_several_values_are_or` | `true`, `false` |
| C1(d) | `cr8_c1d_multi_choice_holds_on_any_element` | `true`, `false` |
| C1(e) | `cr8_c1e_text_compares_by_name_key` | `true`, `false` |
| C2(a) | `cr8_c2a_yes` | `true`, `false` |
| C2(b) | `cr8_c2b_no` | `true`, `false` |
| C3(a) | `cr8_c3a_number_is` | `true`, `false`, `false` |
| C3(b) | `cr8_c3b_at_least_inclusive` | `true`, `false` |
| C3(c) | `cr8_c3c_at_most_inclusive` | `true`, `false` |
| C3(d) | `cr8_c3d_between_inclusive` | `[false, true, true, false]` |
| C3(e) | `cr8_c3e_between_bounds_in_either_order` | `true` |
| C3(f) | `cr8_c3f_exact_decimals_and_rating_value` | `true`, `false`; `true` |
| C4(a) | `cr8_c4a_unit_converted_by_unit_names` | `true`, `false` |
| C4(b) | `cr8_c4b_unit_without_factor_holds_nothing` | `false` |
| C4(c) | `cr8_c4c_weight_exact_factors` | `true`, `false` |
| C5(a) | `cr8_c5a_key_not_in_the_form_is_unavailable` | `false`, `Unavailable` |
| C5(b) | `cr8_c5b_empty_value_holds_nothing` | `false`, `Ready` |
| C5(c) | `cr8_c5c_kind_changed_is_unavailable` | `false`, `Unavailable` |
| C5(d) | `cr8_c5d_incomplete_or_not_fitting_is_incomplete` | `false` + `Incomplete` ×3 |
| C6(a) | `cr8_c6a_all_conditions_must_hold` | `true`, `false` |
| C6(b) | `cr8_c6b_no_condition_matches_nothing` | `false` |
| C7(a) | `cr8_c7a_most_conditions_wins` | `Some(1)` |
| C7(b) | `cr8_c7b_tie_goes_to_the_higher` | `Some(0)`, `Some(0)` = `[ext is 2]` |
| C7(c) | `cr8_c7c_no_match_is_none` | `None` |
| C7(d) | `cr8_c7d_rule_text_from_conditions` | the exact sentence; `"New rule"` |
| C8(a) | `cr8_c8a_no_rule_is_the_base` | equal to the base, `rule` `None` |
| C8(b) | `cr8_c8b_changes_and_added_shots` | ids/numbers, B and T presets, `rule` |
| C8(c) | `cr8_c8c_left_out_and_one_field_changed` | `[A 1/1, B 2/2]`, A split/zoom the type's, position `{0,100}` (also checked with non-default A presets) |
| C8(d) | `cr8_c8d_anchor_none_and_ranks` | final `[V,U,A,B,C]`, shooting `[A,B,V,U,C]` |
| C8(e) | `cr8_c8e_unknown_anchor_last_and_missing_change_ignored` | last, numbers 1–4, no 98 |
| C9(a) | `cr8_c9a_a_rule_reads_back_as_the_editor_shows_it` | display name, sentence, name, marks, indexes, T ≥ 2^40 |
| C9(b) | `cr8_c9b_a_rule_survives_a_reopen` | whole `RuleView` equal after `kill_and_restart` |
| C10(a) | `cr8_c10a_a_change_equal_to_the_type_is_not_stored` | mark `Template`; `effective` of the stored rule: B zoom 30 |
| C10(b) | `cr8_c10b_left_out_is_shown_and_restorable` | `LeftOut`, `final_no` 0, others 1–3; then `Changed`, zoom 20 |
| C11(a) | `cr8_c11a_conditions_are_validated` | each exact message; `rules(t)` unchanged |
| C11(b) | `cr8_c11b_a_rule_cannot_reorder_the_type_shots` | exact error; unchanged |
| C12(a) | `cr8_c12a_unchanged_fields_follow_later_type_edits` | A Template zoom 20 "Front, low"; B Changed zoom 10 split true |
| C12(b) | `cr8_c12b_a_removed_type_shot_leaves_its_rules` | `[T, B, C]`, B Changed |
| C12(c) | `cr8_c12c_a_removed_shot_is_gone_and_a_new_one_appears` | no B; D last in both orders, Template; 0 change rows for B |
| C13(a) | `cr8_c13a_rules_are_ordered_and_deleted` | `[(r3,1),(r2,2)]`; r1's rows 0 in each table |
| C13(b) | `cr8_c13b_added_shot_ids_are_never_reused_nor_a_type_id` | s1 ≥ 2^40, s2 > s1, not in `template_containers` |
| C13(c) | `cr8_c13c_a_rule_is_named_from_its_conditions_until_renamed` | "2 ext"/Some; then auto name/None |
| C14(a) | `cr8_c14a_an_older_database_opens_with_the_tables` | five tables listed; containers unchanged; `[]` |
| C14(b) | `cr8_c14b_delete_session_removes_its_rule_row` | 0 rows |
| C15(a) | `cr8_c15a_a_field_removed_from_the_form_is_unavailable` | `Unavailable`, `usable` false, sentence suffix |
| C15(b) | `cr8_c15b_an_option_the_shop_removed_stays_visible_as_stale` | `Ready`, values, stale `["Oval"]` |
| C15(c) | `cr8_c15c_rule_fields_are_the_comparable_shop_fields_of_the_form` | exact key list |
| C16(a) | `cr8_c16a_a_matching_item_gets_the_rule_shots` | containers (ids, numbers, presets), rule name, item type, next 1 |
| C16(b) | `cr8_c16b_other_or_empty_values_get_the_type_template` | type shots, `None` (both items) |
| C16(c) | `cr8_c16c_the_phone_shows_the_rule_shots` | `rule`, `item_type`, shot order, T ≥ 2^40, B zoom 10, T split |
| C17(a) | `cr8_c17a_the_narrower_rule_wins` | both names |
| C17(b) | `cr8_c17b_a_tie_goes_to_the_higher_rule` | "Shape is Round", then "Extensions is 2" |
| C17(c) | `cr8_c17c_a_quantity_range_applies_at_12_not_at_6` | name + K1 zoom 20; `None` + 0 |
| C18(a) | `cr8_c18a_placement_follows_the_rule` | places, rects, kind, Main order, next `None` |
| C18(b) | `cr8_c18b_back_to_template_uses_the_rule` | (Main, 3), rect |
| C18(c) | `cr8_c18c_shift_the_rest_back_in_the_rule_shooting_order` | f3 (Main, 3); no slot 4 |
| C19(a) | `cr8_c19a_a_property_set_mid_session_moves_no_placed_photo` | places, f2 rect unchanged, name, differs 0; f3/f4 places, Split, Main order |
| C19(b) | `cr8_c19b_the_rule_changes_back` | `None`, slots 1/2/3, differs 0 |
| C20(a) | `cr8_c20a_a_shot_the_new_rule_leaves_out_keeps_its_photo` | f3 Main slot None by hand differs; view differs 1; `[A,B]`; f4 Condition |
| C20(b) | `cr8_c20b_back_to_template_moves_it` | f3 Condition |
| C21(a) | `cr8_c21a_an_unaccepted_suggestion_is_not_a_property` | `None`, then the name |
| C21(b) | `cr8_c21b_an_invalid_value_is_empty` | `None` |
| C21(c) | `cr8_c21c_a_property_change_announces_the_session` | `SessionChanged {s}` present |
| C22(a) | `cr8_c22a_one_log_line_per_change_of_rule` | exactly `[first line]`, `[]`, `[none changed line]` |
| C22(b) | `cr8_c22b_a_rule_deleted_while_in_use` | `None`, slots 1/2/3, differs 0 |
| C22(c) | `cr8_c22c_the_current_shot_after_a_switch` | `Shot(B)` before and after the change; then `Shot(C)` |
| C23(a) | `cr8_c23a_the_template_window_names_the_rule_in_use` | exact text both ways |
| C23(b) | `cr8_c23b_the_item_drawer_names_the_rule_or_the_type_template` | `[['Template','Quantity 7–12']]`, then `'Chair template'` |
| C23(c) | `cr8_c23c_an_untemplated_session_has_no_template_row` | no Template row |

No test discharges no row (both directions checked: 26 + 22 + 22 = 70 tests, 70 rows).

## Assumptions
1. A condition whose field belongs to another integration than the condition's is `Unavailable` (PR1: the property is
   the definition `key` **of** `integration`).
2. Yes/no conditions ignore stored values for their state; the service stores none for them.
3. A text `any_of` is `Ready` only with ≥ 1 non-blank value.
4. On `rule_conditions_set`, a choice value the rule already stores for that key is accepted even when the shop removed
   the option (RE3 shows stale values ticked; the editor re-saves the whole list). New unknown values are refused.
5. A dimension/weight definition without a `units` list accepts any non-empty unit; with a list the unit must be in it.
6. A measured `between`/`is`/`at most` text puts the unit after the number(s): "Width 100–120 cm".
7. Three extra StoreTx methods (`template_by_id`, `template_rule_owner`, `template_rule_shot_owner`) — the plan's
   Delegated choice on exact shapes; `template_rule_save` deletes the rule's added shots that are not in `rule.added`
   (that is how `rule_shot_remove` is stored).
8. `rules_reorder` with a list that is not exactly the template's rules: `InvalidValue("rule order must include every
   rule once")` (RE1 names no message).
9. `rule_delete` renumbers the remaining rules' positions 1…n (C13(a) expects 1, 2).
10. `rule_shot_add` / `rule_shot_example_set` read the rule's template in one transaction, copy the file, then write in a
    second transaction (a file copy cannot be inside); a failed write removes the copied file.
11. `settle` writes the `template.rule` line inside the reading transaction, after its writes. If that transaction later
    fails (e.g. a caller's own error), nothing is stored and the next read logs the change again.
12. RU6's `SessionChanged` is skipped when the same step released a held publish item of the same session
    (`emit_released` already announces it) — no duplicate event.
13. `session_template_rules.slots` = serde of `Vec<(i64, i64)>`: `[[final_no, container_id], …]`.
14. `settle` lives in `template_rules.rs`; the Template window's rule line sits under the description (Delegated).
15. `main_positions` is `pub(crate)`; `settle` calls a new `pub(crate) renumber_main_with` (the body of `renumber_main`
    without its own `template_of`, which would re-enter `settle`).
16. The rules service reads condition states and the sentence against the configured integration's form fields
    (`form_fields`), values empty.
17. C8(c) additionally checks the "follows the type" clause with non-default A presets (the row's own fixture is checked
    first, unchanged).
18. C13(a) gives r1 a condition, a shot change and an added shot before the delete, so "gone from their tables" is
    observable.
19. C15(a)'s Table preset (Details step) lists extensions, quantity, width and folding.
20. C23(c)'s untemplated phone fixture: `templated: false`, `current: null`, `shots: []`, `rule: null`.

## Deviations
- **Earlier tests changed in behaviour by RU6** (not in the plan's list; RU6 = "an attribute action that records an undo
  step announces its session"):
  - `apps/desktop/src-tauri/src/lib.rs` `r6_command_tests::r6_a20_release_emits_session_changed_and_publish_progress`:
    after the first of two conflict resolutions the events were `[]`; now `["session_changed <s>"]` (the recorded step's
    announce). The release assertion after the second resolution is unchanged.
  - `crates/testkit/tests/suite/p40_undo_history_values.rs` `c7a_attribute_undo_announces_session`: an edit plus its undo
    gave 1 `SessionChanged`, now 2 (the edit announces, then the undo).
- **Test reading the Item drawer's rows by index/whole list:** `phone/__tests__/lv3_drawers.test.tsx` `lv3_c24a` lists
  every row; the new "Template" row (templated fixture, no rule → "Chair template") is added after "Angle". `lv3_c24b`
  and `lv3_c24c` read slices before it and are unchanged.
- **Construction-only edits** (plan §Files; assertions unchanged): `p01_storage_identity.rs` exact table list + the five
  ET1 tables; `rule: None` in `store.rs::template_read` and `commands/templates.rs` `From<TemplateView>`;
  `rule_name`/`item_type` in `t2_template_containers` (2 literals), `t3_template_warning` (2), `t4_template_shift` (1:
  its `view()` builder); `item_type` + `rule: null` in `phone/__tests__/helpers.ts` `chairSession`.
- `services/mod.rs`, `domain/mod.rs`, `mechanisms/mod.rs`, `suite/main.rs`: module lines.

## Files changed
U1: `crates/core/src/domain/property_rule.rs` (new), `crates/core/src/mechanisms/property_rules.rs` (new),
`crates/core/src/domain/mod.rs`, `crates/core/src/mechanisms/mod.rs`, `crates/core/src/mechanisms/sameness.rs`.
U2: `crates/core/src/domain/template.rs`, `crates/core/src/mechanisms/template.rs`, `crates/core/src/ports/store.rs`,
`crates/core/src/services/attributes.rs`, `crates/core/src/services/mod.rs`, `crates/core/src/services/templates.rs`,
`crates/core/src/services/property_rules.rs` (new), `crates/core/src/services/template_rules.rs` (new),
`crates/infra/src/sqlite/ensure.rs`, `crates/infra/src/sqlite/session_delete.rs`, `crates/infra/src/sqlite/store.rs`,
`apps/desktop/src-tauri/src/commands/templates.rs`, `crates/testkit/tests/suite/main.rs`,
`crates/testkit/tests/suite/p01_storage_identity.rs`, `crates/testkit/tests/suite/cr8_template_rules.rs` (new),
`docs/guide/02_architecture.md`, `docs/guide/04_change_impact.md`.
U3: `crates/core/src/domain/template.rs`, `crates/core/src/services/{attributes.rs, current_shot.rs, phone_view.rs,
template_placement.rs, template_rules.rs}`, `apps/desktop/src-tauri/src/commands/templates.rs`,
`apps/desktop/src/services/bindings.ts`, `apps/desktop/src/features/workspace/TemplateInfoDialog.tsx`,
`apps/desktop/src/phone/{api.ts, state.ts}`, `apps/desktop/src/features/workspace/__tests__/{cr8_rule_in_use.test.tsx
(new), t2_template_containers.test.tsx, t3_template_warning.test.tsx, t4_template_shift.test.tsx}`,
`apps/desktop/src/phone/__tests__/{cr8_rule_in_use.test.tsx (new), helpers.ts, lv3_drawers.test.tsx}`,
`crates/testkit/tests/suite/{main.rs, cr8_rules_in_session.rs (new)}`, `docs/guide/{01_product.md,
02_architecture.md, 03_rules_and_principles.md, 04_change_impact.md, 05_working.md}`.
Close: `crates/core/src/services/attributes.rs` (RU6 dedupe), `apps/desktop/src-tauri/src/lib.rs`,
`crates/testkit/tests/suite/p40_undo_history_values.rs`, `docs/implementation/plans/CR8_property_rules.md` (Tracker line
and Review log only), this handoff.
No mutation probes (flow §4: regime off). No tool-recorded state (no architecture graph in this repo's flow).

## Checkpoint SHA
U1 `4ec68618` · U2 `b36c7dca` · U3 `b64c85c9` · close: the commit that adds this handoff
(`CHECKPOINT (not approved): CR8 close …`, the next commit after `b64c85c9`).

## Stamp
Closing gate, once, one command after the other (tree = U3 checkpoint + the close edits):
1. `cd apps/desktop && npm run build` — ok.
2. `cargo test --workspace` — first run stopped at `psm-desktop --lib`: `r6_a20` (RU6, see Deviations). Fixed; the
   other crates had not run, so `cargo test --workspace --no-fail-fast` once: all green except
   `p40_undo_history_values::c7a_attribute_undo_announces_session` (RU6); fixed and that file re-run with
   `cr8_rules_in_session::` — 37 passed. Final counts: core lib 223, desktop lib 133, suite 1759 (1758 + c7a), the other
   crates as before; 0 failed.
3. `cargo clippy --workspace --all-targets -- -D warnings` — clean.
4. `cargo fmt --all -- --check` — clean.
5. `tools/sidecar/build.sh --stub --test` — ctest 2/2 passed.
6. `cd apps/desktop && npm run typecheck` — clean.
7. `npm test` — 188 files, 1369 tests passed.
Pre-existing failures: none.

## Manual try-out
Rules have no editor yet (CR9), so this checks that nothing changed for templates without rules.
1. Open a session of a type that has a template. The containers, the Template window and the phone's shots are as
   before. The Template window now says "<type> template (no rule applies)", and the phone's ⋯ drawer shows a
   "Template" row with "<type> template".
2. Shoot a few shots: they fill the containers as before, with the same framing.
3. Change a field of the item in its form while the session is open: nothing moves, and the phone stays on the same
   shots (the Mac and the phone re-read once).
4. Note the clock time of anything that looks wrong, and bring back that day's log file:
   `~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log` (a `template.rule` line appears only
   when a rule exists and starts or stops applying).

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
