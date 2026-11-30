---
phase: CR8_property_rules
title: Property rules for shooting templates, working end to end without their editor — a shared mechanism that picks, from an item's own properties, the narrowest matching rule (all conditions must hold, an empty property matches nothing, most conditions wins, a tie goes to the rule higher in the list); rules stored on a template as differences only (a shot's framing changed or left out, shots added in final and shooting order); the session's template becomes the type's template with the chosen rule applied, everywhere the session reads it (the Mac's containers and Template window naming the rule, the phone's shots, dock, Next and Item drawer naming the rule, placement, presets, warnings, Back to template, Shift the rest back); chosen again when a property changes while the session is open, so the next shots follow the new rule while photos already placed keep their shot and framing
difficulty: high
projection: no
depends_on: [CR7_simple_view_and_frame_position]
blocked_on: none
---
# CR8 — Property rules: mechanism, storage, effective template, applying it (book 10G §11, changelog D25)

**Tracker:** APPROVED (2026-11-30, opus) — review r1 APPROVED_WITH_NOTES: perimeter = the handoff's declared files (U1 `4ec68618`, U2 `b36c7dca`, U3 `b64c85c9`, close `8919bb2f`); Review mode green (core `property_rules:: template::` 36, suite `cr8_template_rules:: cr8_rules_in_session::` 36, Vitest phone+workspace 435, typecheck); all 70 rows have a boundary test that fails on a wrong outcome; assumptions within 10G §11 and PR/ET/RU/RE1; the two RU6 test changes follow from RU6; H1–H8 hold; 2 backlog notes.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
Book **10G §11** rules 1–5 and 7 (changelog **D25**), without the editor (that is `CR9_rule_editor_and_session_fields`):
(U1) **the shared mechanism** (§11 rule 7, rule 1, rule 3): conditions on an item's properties, all must hold, an empty
property matches nothing, several values are "any of"; among candidate rules the one with the most conditions wins, a
tie goes to the one higher in the list; pure, knows nothing of templates (§5 **PR**).
(U2) **rules on a template, stored as differences** (§11 rule 2) and the **effective template** = the type's template ⊕
the chosen rule, with stable container identities; a service that creates and changes rules (the editor's backend);
older databases open (§5 **ET**, **RE1**).
(U3) **applying it** (§11 rules 3–5): every reader of "the session's template" reads the effective template; the rule is
chosen again from the item's current properties at each read, and a change of rule keeps every placed photo in its shot
with its framing; a log line; the Mac's Template window and the phone's Item drawer name the rule (§5 **RU**).
**Not here:** the editor in Settings, the commands it calls and the session-creation fields (CR9); rules shared between
item types, conditions on anything but the item's properties, several rules at once (§11 non-goals); the measuring tape
(10I) reusing the mechanism; the Mac's session view showing a crop (unchanged since CR7).

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 3 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR8·C<n>(<row>)`. Tests are named after their row (`cr8_c1a_<slug>`, Rust and TypeScript alike).
- **Open details:** read 10G §11 first, then `master_plan_corrections.md` §5 PR, ET, RU, RE1, then pick the smallest
  option. Record each under **Assumptions**.
- §3's Perimeter rule applies. It names the construction-only edits this plan expects.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR8_property_rules.md`.
- **Implementer: Claude** (the orchestrator launches with `PSM_IMPLEMENTER=claude`). The plan sets no `implementer:` key.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The shared mechanism: conditions, holding, matching, choosing (PR) | 7 | 26 | yes (Rust core only) |
| U2 | Rules stored as differences, the effective template, the rules service, older data (ET, RE1) | 8 | 22 | yes (Rust core, infra; testkit; guide) |
| U3 | Applying it: the rule in use per session, the switch, the log line, every reader, the rule named (RU) | 8 | 22 | yes (Rust core, infra, desktop commands; TypeScript Mac and phone; testkit; guide) |
| **Total** | | **23** | **70** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §3, **§4.9, §5 PR, ET, RU, RE1**, §6 (v6), §8 (v6), §9.
- Changelog **D25**. Book `10G`: §2, **§3 (and its amendment note)**, **§4 (as amended by 10J MC-LV3)**, **§5–§7**,
  **§11 whole** (rules 1–7, non-goals, acceptance A10–A16).
- Book `10J` MC-LV3; `master_plan_live.md` §5 CS1–CS8 (the current shot), PH6 (phone session view).
- `master_plan_templates.md` §5 P1–P10 (placement, presets, "placed by hand", Back to template, Shift the rest back).
- Book `05A` MC-9 (canonical values) and `08B` MC-A1 (the unit table `sameness.rs` already implements).
- Guide: `02_architecture.md` §Shooting templates, `04_change_impact.md` §Shooting templates, `01_product.md` (Shooting
  template row, vocabulary row), `05_working.md` (log table).

## What planning found (verified in code)
- **One door for every reader.** Every core reader of a session's template goes through
  `current_shot::template_of(tx, session_id)` (`services/current_shot.rs:84`): 15 call sites in
  `template_placement.rs` (`place_arrival`, `session_view_at`, `shift_back`, `renumber_main`, `retake`,
  `drop_on_container`, `container_final_no`, `move_photo`, `back_to_template`), `current_shot.rs` (`current`, `set`,
  `bind_exposure`, `bind_arrival`) and `phone_view.rs` (`phone_view`, `example_file`). Every one of them already holds a
  `&mut dyn StoreTx` (inside `store.transaction`), so `template_of` can take `&mut` and settle the rule there. It reads
  `StoreTx::template_for_session` (`store.rs:904`: the item's type → `shooting_templates` → `template_read`). The store's
  own `photo_place_mark` (`store.rs:1029`) reads the type template only to know whether the session is templated
  (unchanged). The TypeScript reads the type template only in Settings (`TemplatesSection.tsx`); the Mac session view
  reads `template_session_view` (`commands/templates.rs:161`), the phone reads `phone_view`.
- **A placed photo's place is a final number, not a container.** `photo_places.slot` = the container's `final_no`
  (`place_template_photos` `:163`, `taken` `current_shot.rs:172`, `differs`, `shift_plan`, `phone_view` `:245`,
  `ContainerGrid.tsx` `slotOf(photo) === container.final_no`). A rule that adds a shot before others renumbers them, so
  a switch of rule **must remap slots by container identity** (RU3), or the photo of the type's shot 2 would sit in the
  added shot's container, the current shot would skip the added shot and ask for shot 2 again (A15 would fail). Today a
  type template edit (reorder) also renumbers without remapping (10G §7, "editing a template moves no placed photo");
  RU keeps that behaviour for template edits and remaps only on a **change of rule**.
- **A binding to a container not in the template counts as none** (`current_shot.rs:91` `in_template`, CS3), so a
  template-placed photo whose shot a rule leaves out would go to Condition at the next arrival. RU4 marks such a photo
  "placed by hand" at the switch, so placement never moves it (10G §11 rule 4: "keeps its photo until the person moves
  it").
- **Container ids are rowids without AUTOINCREMENT** (`014_shooting_templates.sql`), and bindings store container ids
  (`photo_places.shot_container_id`, `camera_exposures.shot_container_id`, the held current shot). An added shot needs
  an id that can never equal a type container's: ET3 gives `template_rule_shots` `AUTOINCREMENT` seeded at 2^40
  (SQLite: `sqlite_sequence` may be written with ordinary `INSERT`/`UPDATE`; documented behaviour of AUTOINCREMENT).
  2^40 + n is exact in JavaScript numbers (< 2^53).
- **Older builds must still open the data** (§3 Data). An older build reads `template_containers WHERE template_id=?`,
  so added shots are **not** stored there (it would show them as type shots); they live in their own table, which an
  older build never reads.
- **Values.** `StoreTx::attribute_values(item_id)` gives every row; a row counts only when `valid`, live
  (`ai_status != cleared`) and not an unaccepted suggestion (`ai_status != suggested`). Canonical forms (`values.rs`
  `canonicalize`): integer = JSON integer; decimal = canonical decimal string; dimension/weight = `{"unit", "value"}`
  (value a decimal string, unit the adapter's code); rating = `{"max","min","value"}`; boolean = JSON bool; choice = a
  string among `choices`; multi-choice = a list. `sameness.rs:56` already has the exact unit factors (mm, cm, m, in; g,
  kg, lb) through `validations.unit_names` (`type_map.rs` `UNIT_NAMES`), with i128 rationals (`decimal`).
- **The item type's form fields.** `attributes.rs` `form_keys(tx, item_type, integration)` (`:258`) = the keys
  `form_get` shows for the type (its presets, else every active definition of the step); `active_definitions` (`:132`) =
  the built-in fields plus the integration's. Placement code knows no integration, so a stored condition keeps the
  `integration` of its definition (PR1) and the properties are read per that integration (PR2).
- **Refresh after a property change.** An attribute action records its undo step through `AttributesService::act`
  (`attributes.rs:613`), which emits `HistoryChanged` for the item's session; the Mac's `useTemplateView` reloads on it,
  but the phone listens only to `SessionChanged`/`PhotoAdded`/`PhotoChanged` (`phone/ws.rs:130–140`). RU6 adds
  `History::announce(&[], &[session])` (pub(crate), `history.rs:232`) after a recorded attribute step.
- **Logs in tests.** `lv2_current_shot.rs:217` `logged` (thread-scoped capture); events: `a.events` collects the app's
  events (`h1_remote_record.rs:66`).

## Shared for all units
- **Suite fixtures** (U2, U3; copied into each suite file as T3 copies its helpers):
  - `templates(a)`, `session(a, sku, kind)`, `arrive`, `frame` (6000 × 4000), `place`, `hand`, `rect_eq` as
    `cr7_frame_position.rs`; `rules(a)` = `TemplateRulesService::new(a.store(), a.clock.as_ref(), &ImageOpsImpl,
    a.app.paths.root.join("templates"), Some(SHOP))` with `SHOP = "shopify"`.
  - `shop(a)`: `a.attributes(Some(SHOP)).import_definitions(SHOP, defs)` with (`group` Details, `writable` true,
    `description` None):
    `custom.extensions` "Extensions" `integer`; `custom.table_shape` "Shape" `choice` [Round, Square, Oval];
    `custom.quantity` "Quantity" `integer`; `custom.width` "Width" `dimension` with `validations`
    `{"units": ["CENTIMETERS", "MILLIMETERS"], "unit_names": {"cm": "CENTIMETERS", "mm": "MILLIMETERS"}}`;
    `custom.folding` "Folding" `boolean`; `custom.notes` "Notes" `textarea`. No preset is stored, so every one is a field
    of every type's form (`form_keys` lists every active definition of a step without a preset).
  - `table(a)`: template "Table", containers A "Front", B "Side", C "Detail" (final 1–3, shooting A, B, C); B presets
    `{split: false, shape: Some(Square), zoom: 30, frame_position: CENTRE}`.
  - `r2(a, t)`: rule "2 extensions" = conditions `[extensions is "2"]`; B changed `zoom: Some(10)`; one added shot T
    "Top view", presets `{split: true, shape: None, zoom: 0, CENTRE}`, final order after A, shooting order after C.
    Its effective template: final A1 T2 B3 C4; shooting A1 B2 C3 T4; B zoom 10, everything else B's.
  - `chair(a)`: template "Chair", containers K1, K2 (shooting K1, K2); rule "Quantity 7–12" = `[quantity between "7"
    "12"]`, K1 changed `zoom: Some(20)`.
  - `value(a, item, key, json)` = `a.attributes(Some(SHOP)).set_value(item, key, json, Provenance::Human)`.
  - Expected rects of a 6000 × 4000 photo: B under the type (Square, zoom 30) `{4/15, 0.15, 7/15, 0.7}`; B under r2
    (zoom 10) `{0.2, 0.05, 0.6, 0.9}`; T (split, zoom 0) `{0, 0.125, 1, 0.75}` (CR7's default split rect).
- **Core mechanisms** (the only unit tests, flow §4): `property_rules::{holds, matches, choose, condition_text}` (U1),
  `template::effective` (U2). Their rows build `Definition`s and JSON values by hand; that is the real function's input.
- **UI (Vitest, U3).** Workspace: mocks as `features/workspace/__tests__/t2_template_containers.test.tsx`. Phone:
  `phoneEnv()`, `startPhone()`, `chairSession` (`__tests__/helpers.ts`); the drawer opens with the `Item` button.

## Unit 1 — The shared mechanism (10G §11 rules 1, 3, 7; PR)

**Unit id:** `CR8·U1` · **Rows:** CR8·C1–C7 · **Changes app files:** yes

### Goal
`domain/property_rule.rs` (types) and `mechanisms/property_rules.rs` (pure functions): a condition holds, a rule
matches, the narrowest matching rule is chosen, and a condition reads as text. Nothing here knows templates, sessions or
the store.

### Read first
- `crates/core/src/domain/attribute.rs` (`CoreType`, `Definition`, `units()`).
- `crates/core/src/mechanisms/{values.rs (canonicalize, canonical_decimal), sameness.rs (decimal, factor,
  same_measurement), name_key.rs}`.
- `master_plan_corrections.md` §5 **PR**.

### Files
- **New:** `crates/core/src/domain/property_rule.rs`; `crates/core/src/mechanisms/property_rules.rs` (with its inline
  `#[cfg(test)]` rows C1–C7); the `pub mod` lines in `domain/mod.rs` and `mechanisms/mod.rs`.
- **Edited:** `crates/core/src/mechanisms/sameness.rs`: `decimal` and `factor` become `pub(crate)` (or move to a shared
  `pub(crate)` helper both use); `same_measurement` unchanged in behaviour.
- **Earlier tests expected to change:** none.

### Core mechanisms
`holds`, `matches`, `choose`, `condition_text` (PR3–PR6). These rows are unit rows on the real functions.

### Ordered tasks
1. **Types** (`domain/property_rule.rs`, PR1, PR2): `TestKind {AnyOf, Yes, No, Is, AtLeast, AtMost, Between}` (serde
   `snake_case`), `Condition {integration, key, kind: CoreType, test: TestKind, values: Vec<String>, unit:
   Option<String>}`, `Field {definition: Definition, value: Option<serde_json::Value>}`, `type Properties =
   BTreeMap<String, Field>`, `ConditionState {Ready, Incomplete, Unavailable}`.
2. **Mechanism** (`mechanisms/property_rules.rs`):
   - `comparable(kind) -> bool` and `fits(kind, test) -> bool` (PR1 table);
   - `state(condition, properties) -> ConditionState` (PR4);
   - `holds(condition, properties) -> bool` (PR3, PR4): exact rationals only (no `f64`); the unit rule by `factor`;
   - `matches(conditions, properties) -> bool` and `choose(candidates: &[&[Condition]], properties) -> Option<usize>`
     (PR5);
   - `condition_text(condition, field: Option<&Field>) -> Option<String>` and `rule_text(conditions, properties) ->
     String` (PR6).
3. Inline rows; nothing else.

### Criteria (7 criteria, 26 rows)
Fixture: `Properties` built by hand from the U1 fixture definitions (same keys, labels, kinds, choices and validations as
the suite's `shop(a)`), each `Field.value` the canonical JSON named in the row. "c(key, test, values, unit)" builds a
`Condition` with `integration "shopify"` and `kind` = that definition's.

| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR8·C1(a) | `holds` (core mechanism) | `c(table_shape, any_of, ["Round"])`; value `"Round"` | `true` | PR3 (choice "is any of"), 10G §11 rule 1 |
| CR8·C1(b) | same | same condition; value `"Square"` | `false` | PR3 |
| CR8·C1(c) | same | `c(table_shape, any_of, ["Round", "Oval"])`; values `"Oval"`, then `"Square"` | `true`, then `false` | PR3 ("several values in one condition give 'or'") |
| CR8·C1(d) | same | a `multi_choice` field "Colours" [Black, Oak, White]; `c(colours, any_of, ["Oak"])`; values `["Black","Oak"]`, then `["Black","White"]` | `true`, then `false` | PR3 (a list holds when any element is among the values) |
| CR8·C1(e) | same | a `text` field "Model"; `c(model, any_of, ["Round table"])`; values `"  round TABLE "`, then `"Round tables"` | `true`, then `false` | PR3 (text compares by `name_key`) |
| CR8·C2(a) | same | `c(folding, yes, [])`; values `true`, then `false` | `true`, then `false` | PR3 (yes/no) |
| CR8·C2(b) | same | `c(folding, no, [])`; values `false`, then `true` | `true`, then `false` | PR3 |
| CR8·C3(a) | same | `c(extensions, is, ["2"])`; values `2`, `1`, `3` | `true`, `false`, `false` | PR3 (number "is") |
| CR8·C3(b) | same | `c(quantity, at_least, ["7"])`; values `7`, `6` | `true`, `false` | PR3 (at least, inclusive edge) |
| CR8·C3(c) | same | `c(quantity, at_most, ["12"])`; values `12`, `13` | `true`, `false` | PR3 (at most, inclusive edge) |
| CR8·C3(d) | same | `c(quantity, between, ["7", "12"])`; values `6`, `7`, `12`, `13` | `false`, `true`, `true`, `false` | PR3 (between, inclusive), 10G A13 |
| CR8·C3(e) | same | `c(quantity, between, ["12", "7"])`; value `9` | `true` | PR3 (bounds in either order) |
| CR8·C3(f) | same | a `decimal` field "Depth"; `c(depth, is, ["2.5"])`; values `"2.5"`, then `"2.51"`; and a `rating` field "Grade"; `c(grade, at_least, ["4"])`; value `{"max":"5","min":"1","value":"4.5"}` | `true`, `false`; `true` | PR3 (exact decimals; a rating compares its `value`) |
| CR8·C4(a) | same | `c(width, at_least, ["120"], "CENTIMETERS")`; values `{"unit":"MILLIMETERS","value":"1200"}`, `{"unit":"CENTIMETERS","value":"119.9"}` | `true`, `false` | PR3 (unit rule: converted by `unit_names`, exact) |
| CR8·C4(b) | same | same condition; value `{"unit":"INCHES","value":"60"}` (INCHES not in the field's `unit_names`) | `false` | PR3 (a unit with no known factor holds nothing) |
| CR8·C4(c) | same | a `weight` field "Weight" with `unit_names {"kg":"KILOGRAMS","lb":"POUNDS"}`; `c(weight, at_most, ["0.45359237"], "KILOGRAMS")`; values `{"unit":"POUNDS","value":"1"}`, `{"unit":"POUNDS","value":"1.0001"}` | `true`, `false` | PR3 (exact, MC-A1's factors) |
| CR8·C5(a) | same | `c(extensions, is, ["2"])`; properties without the key `custom.extensions` | `false`; `state` = `Unavailable` | PR4 (not a field of the type's form) |
| CR8·C5(b) | same | same; the field present with `value: None` | `false`; `state` = `Ready` | PR4 ("a property that is empty matches no condition") |
| CR8·C5(c) | same | same condition (`kind integer`); the field's definition is now `decimal`, value `"2"` | `false`; `state` = `Unavailable` | PR4 (kind changed) |
| CR8·C5(d) | same | `c(extensions, is, [])`; `c(quantity, between, ["7"])`; `c(extensions, any_of, ["2"])`; each with value `2` / `9` / `2` | `false` each; `state` = `Incomplete` each | PR4 (incomplete or not fitting the kind) |
| CR8·C6(a) | `matches` | `[c(extensions, is, ["2"]), c(table_shape, any_of, ["Round"])]`; values 2 and `"Round"`, then 2 and `"Square"` | `true`, then `false` | PR5 ("all conditions of a rule must hold") |
| CR8·C6(b) | same | `[]` (no condition), any properties | `false` | PR5 (a rule without a condition matches nothing) |
| CR8·C7(a) | `choose` | candidates in list order `[[ext is 2], [ext is 2, shape any_of Round]]`; values 2, `"Round"` | `Some(1)` | PR5 (most conditions wins over list order), 10G A12 |
| CR8·C7(b) | same | candidates `[[shape any_of Round], [ext is 2]]`; values 2, `"Round"`; then the candidates swapped | `Some(0)`; then `Some(0)` (now `[ext is 2]`) | PR5 (tie → higher in the list), 10G A12 |
| CR8·C7(c) | same | candidates `[[ext is 2, shape any_of Round], [ext is 1]]`; values 2, `"Square"` | `None` | PR5 (no match → none; a narrower non-matching rule is ignored) |
| CR8·C7(d) | `condition_text` / `rule_text` | `[c(extensions, is, ["2"]), c(table_shape, any_of, ["Round","Oval"]), c(quantity, between, ["7","12"]), c(width, at_least, ["120"], "CENTIMETERS"), c(folding, yes, [])]`; then `[c(extensions, is, [])]` | `"Extensions is 2 and Shape is Round or Oval and Quantity 7–12 and Width at least 120 cm and Folding is yes"`; then `"New rule"` | PR6 (the name written from the conditions, 10G §11 rule 6) |

### Delegated choices
- Whether `Properties` is a `BTreeMap` or a small struct around one (the key → `Field` lookup is the contract).
- Whether the rational helpers move to a new private module or stay in `sameness.rs` as `pub(crate)`.

### Notes
- `holds` never uses floating point: a value and a bound are both rationals `(numerator, denominator)` (i128), compared by
  cross-multiplication; an overflow holds nothing.
- Why "most conditions" is "narrowest" (10G §11 rule 3): it is the book's own definition.
- The mechanism is the contract 10I will reuse (PR, Invariant PR); `02_architecture.md` names it.

### Unit test commands
`cargo test -p psm-core --lib property_rules::` · `cargo test -p psm-core --lib sameness::` ·
`cargo clippy -p psm-core --all-targets -- -D warnings`

## Unit 2 — Rules stored as differences, the effective template, the rules service (10G §11 rule 2; ET, RE1)

**Unit id:** `CR8·U2` · **Rows:** CR8·C8–C15 · **Changes app files:** yes

### Goal
Five additive tables (ET1), the pure `effective(base, rule)` (ET2), added-shot ids that never collide (ET3), the type
template's edits reaching its rules (ET4), older data (ET5), and `TemplateRulesService` (RE1): create, name, condition,
change, leave out, add, place, order and delete rules, with the read-back the editor will show. Nothing reads rules for
a session yet (U3).

### Read first
- Core: `crates/core/src/{domain/template.rs, mechanisms/template.rs, services/templates.rs (present, copy_example,
  container_*), services/attributes.rs (active_definitions, form_keys, CORE_INTEGRATION), ports/store.rs (StoreTx,
  Store template_*)}`.
- Infra: `crates/infra/src/sqlite/{ensure.rs, store.rs (:60–61 open, :162–212 template_read, :1925–2120 template_*),
  session_delete.rs}`.
- Tests: `crates/testkit/tests/suite/{t1_templates.rs, cr7_frame_position.rs (helpers, c8a older database),
  p01_storage_identity.rs (:487–627), a17_delete_session.rs (:80–110)}`.
- `master_plan_corrections.md` §5 **ET, RE1**.

### Files
- **New:**
  - `crates/core/src/services/property_rules.rs` (PR2's `properties` and `rule_fields`) and
    `crates/core/src/services/template_rules.rs` (`TemplateRulesService`), with their `pub mod` lines.
  - `crates/testkit/tests/suite/cr8_template_rules.rs` (rows C9–C15) and `mod cr8_template_rules;` in `suite/main.rs`.
- **Edited:**
  - `crates/core/src/domain/template.rs`: `Rule`, `ShotChange`, `AddedShot`, `RuleInUse`, `SessionRule`, `RuleView`,
    `RuleShotView`, `ShotMark`, `ConditionView`, `OrderKind`; `Template` + `#[serde(default)] rule: Option<RuleInUse>`.
  - `crates/core/src/mechanisms/template.rs`: `RULE_SHOT_ID_BASE`, `effective` (+ inline rows C8).
  - `crates/core/src/services/attributes.rs`: `pub(crate) fn form_fields(tx, item_type, integration) ->
    Result<Vec<Definition>>` (the active definitions whose key is in `form_keys`, in `active_definitions` order; `form_keys` is a sorted set), used
    by `rule_fields`.
  - `crates/core/src/services/templates.rs`: `copy_example` (and the removal of a file) reachable by the rules service
    (`pub(crate)`); nothing else changes.
  - `crates/core/src/ports/store.rs`: the StoreTx rule methods of §4.9.
  - `crates/infra/src/sqlite/ensure.rs`: `ensure_template_rule_tables`; `store.rs`: the call on open (after
    `ensure_template_columns`), the StoreTx rule methods, `template_read` gives `rule: None`, `template_container_remove`
    and `template_delete` clean rules (ET4); `session_delete.rs`: deletes the session's `session_template_rules` row.
  - `apps/desktop/src-tauri/src/commands/templates.rs`: the `Template { … }` literal of `From<TemplateView>` gains
    `rule: None` (construction only).
- **Construction-only edits expected** (§3 Perimeter rule; listed in the handoff): `p01_storage_identity.rs`'s exact table
  and column lists gain the five ET1 tables with their columns (a comment naming `ensure_template_rule_tables`). Every
  other `Template { … }` literal gains `rule: None`: two production sites (`store.rs` `template_read`,
  `commands/templates.rs` `From<TemplateView>`), found with `grep -rn -A1 "Template {$"`.
- **Earlier tests expected to change in behaviour:** none.

Guide:
- `02_architecture.md` §Shooting templates: the five tables, `effective`, the added-shot id base, the rules service;
  the `mechanisms/` row (`property_rules`, `effective`); the `services/` row (`property_rules`, `template_rules`).
- `04_change_impact.md` §Shooting templates: new rows (§Guide files below).

### Core mechanisms
`effective(base, rule)` (ET2): rows C8.

### Ordered tasks
1. **Domain** (`domain/template.rs`, ET1–ET3, RE1): the types of §4.9. `Template.rule` is `None` for a type template.
2. **Mechanism** `mechanisms/template.rs`: `pub const RULE_SHOT_ID_BASE: i64 = 1 << 40;` and `pub fn effective(base:
   &Template, rule: Option<&Rule>) -> Template` exactly as ET2.
3. **Storage** (ET1, ET3, ET5): `ensure_template_rule_tables(conn)` creates the five tables `IF NOT EXISTS` and seeds
   `sqlite_sequence` for `template_rule_shots` once; called on every open. The StoreTx methods of §4.9 (reads ordered by
   `position`; a save replaces a rule's conditions and changes and upserts its shots by id).
4. **Type template edits** (ET4): `template_container_remove` deletes the container's `template_rule_changes` rows and
   re-anchors added shots anchored to it, in its transaction; `template_delete` deletes the template's rules with their
   conditions, changes and shots (their example files go with the template folder, as today).
5. **Session delete** (A17 rule): `session_delete.rs` deletes the session's `session_template_rules` row in its
   transaction.
6. **Properties** (`services/property_rules.rs`, PR2): `properties(tx, item_id, integrations)` and `rule_fields(tx,
   item_type, integration)`.
7. **Service** (`services/template_rules.rs`, RE1): `TemplateRulesService` with the methods of §4.9, its validation
   errors (RE1 table), the normalisation of a shot change (ET1), `auto_name` recomputed by `rule_text` at every
   conditions write, and `rules(template_id) -> Vec<RuleView>` (RE1 view rules: marks, indexes, states, display name,
   sentence).
8. Tests; construction-only edits; guide.

### Criteria (8 criteria, 22 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR8·C8(a) | `effective` (core mechanism) | a base of three containers (ids 1, 2, 3; final 1–3; shooting 2, 1, 3) and `None` | equal to the base (ids, numbers, presets), `rule` `None` | ET2 (no rule → the type's template exactly, 10G §11 rule 3) |
| CR8·C8(b) | same | the base of `table` (A=1, B=2, C=3) and `r2` as a `Rule` value (T id `RULE_SHOT_ID_BASE + 1`) | containers in final order `[A 1/1, T 2/4, B 3/2, C 4/3]` (id final/shoot); B's presets `{split false, shape Square, zoom 10, CENTRE}`; T's `{split true, shape None, zoom 0, CENTRE}`; `rule` `Some {id, name: "Extensions is 2"}` | ET2 (changes and added shots; numbers contiguous) |
| CR8·C8(c) | same | the `table` base and a rule leaving out C and changing A `frame_position: Some({0, 100})` | `[A 1/1, B 2/2]`; A's zoom and split the type's, position `{0, 100}` | ET2 (left out; one field changed, the others followed) |
| CR8·C8(d) | same | the `table` base and a rule with added shots U (final after `None`, rank 1; shooting after B, rank 2) and V (final after `None`, rank 0; shooting after B, rank 1) | final `[V, U, A, B, C]`; shooting `[A, B, V, U, C]` | ET2 (anchor `None` = before the first; ranks order shots of one anchor) |
| CR8·C8(e) | same | the `table` base and a rule whose added shot's final anchor is id 99 (not in the base) and with a change for container 98 | the added shot is last in final order; numbers 1–4; no container 98 | ET2 (an unknown anchor goes to the end; a change of a missing shot is ignored) |
| CR8·C9(a) | `TemplateRulesService` and the store (suite `cr8_template_rules.rs`) | `shop`; `table`; `rule_add(t)`; `rule_conditions_set(r, [{key: extensions, test: is, values: ["2"]}])`; `rule_shot_set(r, B, {zoom: 10, the rest B's})`; `rule_shot_add(r, None)`; `rule_shot_presets_set(T, {split: true, …})`; `rule_shot_label_set(T, "Top view", "")`; `rule_shots_order_set(r, Final, [A, T, B, C])`; `rule_shots_order_set(r, Shooting, [A, B, C, T])`; `rules(t)` | one `RuleView`: `display_name` "Extensions is 2", `sentence` "Table where Extensions is 2", `name` `None`; `shots` in final order with marks `[A Template, T Added, B Changed, C Template]`, `final_index` 1–4 and `shoot_index` `[1, 4, 2, 3]`; T's id ≥ `RULE_SHOT_ID_BASE` | ET1, RE1 (the editor's view), 10G §11 rule 2 |
| CR8·C9(b) | same, reopened (`kill_and_restart`) | C9(a), then reopen, then `rules(t)` | the same `RuleView` (every field) | ET1 (stored, survives a reopen) |
| CR8·C10(a) | `rule_shot_set` normalisation | C9(a)'s rule; `rule_shot_set(r, B, {zoom: 30, the rest B's})` (zoom equal to the type's) | B's mark `Template`; `effective` of the stored rule gives B zoom 30 | ET1 (only differences are stored) |
| CR8·C10(b) | same | `rule_shot_set(r, C, {left_out: true, zoom: 20, the rest C's})`; then `rule_shot_set(r, C, {left_out: false, zoom: 20, …})` | after the first: C's mark `LeftOut`, `final_no` 0, the other shots numbered 1–3; after the second: C's mark `Changed`, zoom 20 | ET1, RE1 (left out shown and restorable, the change kept) |
| CR8·C11(a) | `rule_conditions_set` errors | on C9(a)'s rule, each alone: key `custom.notes` (textarea); key `product.title`; `{extensions, any_of, ["2"]}`; `{extensions, is, ["two"]}`; `{table_shape, any_of, ["Hexagon"]}`; `{width, at_least, ["120"], unit: "FEET"}` | each `Err(InvalidValue(…))` with RE1's message: "not a property of Table" ×2, "the condition does not fit the property", "not a number", "not one of the property's options", "not one of the property's units"; `rules(t)` unchanged after each | RE1 (only comparable form fields; tests per kind) |
| CR8·C11(b) | `rule_shots_order_set` error | `rule_shots_order_set(r, Final, [B, A, T, C])` (type shots out of the type's order) | `Err(InvalidValue("a rule cannot reorder the type's shots"))`; order unchanged | RE1, ET1 (a rule places only its added shots) |
| CR8·C12(a) | the type template edited (A14) | C9(a); `templates.container_presets_set(A, {zoom: 20, …})`; `templates.container_label_set(A, "Front, low", "")`; `templates.container_presets_set(B, {split: true, shape: Square, zoom: 40, CENTRE})`; `rules(t)` | A: mark `Template`, zoom 20, name "Front, low"; B: mark `Changed`, zoom 10 (the rule's), split `true` (the type's) | ET2 (a shot the rule does not change follows later edits, per field), 10G A14 |
| CR8·C12(b) | same | C9(a); `templates.container_remove(A)`; `rules(t)` | shots in final order `[T, B, C]` (T keeps its place at the front); B still `Changed` | ET4 (a removed type shot leaves its rules; its added shots keep their place) |
| CR8·C12(c) | same | C9(a); `templates.container_remove(B)`; then `templates.container_add(t, None)` (D); `rules(t)` | no B in the rule; D last in final and shooting order, mark `Template`; the `template_rule_changes` table has no row for B | ET4 ("gone from its rules too"; a shot added later appears in every rule) |
| CR8·C13(a) | rules order and delete | `rule_add` ×3 (r1, r2, r3); `rules_reorder(t, [r3, r1, r2])`; `rule_delete(r1)`; `rules(t)` | ids in order `[r3, r2]`; positions 1, 2; r1's conditions, changes and shots are gone from their tables | RE1 (ordered by dragging; deleted) |
| CR8·C13(b) | added-shot ids | a rule; `rule_shot_add` (s1); `rule_shot_remove(s1)`; `rule_shot_add` (s2) | `s1 ≥ 2^40`; `s2 > s1`; neither equals any `template_containers.id` | ET3 (never reused, never a type shot's id) |
| CR8·C13(c) | `rule_name_set` | C9(a)'s rule; `rule_name_set(r, "2 ext")`; then `rule_name_set(r, "  ")` | `display_name` "2 ext", `name` `Some("2 ext")`; then `display_name` "Extensions is 2", `name` `None` | RE1, PR6 (auto-name until renamed) |
| CR8·C14(a) | an older database (`Connection` on `a.app.paths.db()`, then a reopen with `kill_and_restart`, as CR7's `c8a`) | `table` written by this build; then `DROP TABLE` the five ET1 tables; reopen; `templates.get("Table")`; `rules(t)` | `sqlite_master` lists the five tables again; the template's three containers unchanged; `rules(t)` = `[]` | ET5 (no numbered migration; older data opens), §3 Data |
| CR8·C14(b) | Delete session | a Table session `s` with a `session_template_rules` row (inserted with `rusqlite` for the test); `psm_integrations::session_delete::delete(&a.app.handles(), s)` as `a17_delete_session.rs:251` does | no `session_template_rules` row for `s` | ET1, A17 ("nothing left pointing at a session that no longer exists") |
| CR8·C15(a) | `rules(t)` condition states | C9(a)'s rule + `{table_shape, any_of, ["Round"]}`; then a preset for Table (Details step) without `custom.table_shape` stored with `put_attribute_preset`; `rules(t)` | the shape condition `state` `Unavailable`; `usable` `false`; `sentence` ends with " — not used until every condition is complete" | RE1, PR4 (a field removed from the type's form) |
| CR8·C15(b) | same | C9(a)'s rule + `{table_shape, any_of, ["Round", "Oval"]}`; then the definitions re-imported with `table_shape` choices `[Round, Square]`; `rules(t)` | the condition `state` `Ready`, `values` `["Round", "Oval"]`, `stale_values` `["Oval"]` | RE1 (an option the shop removed stays visible as stale) |
| CR8·C15(c) | `rule_fields` | `shop`; `rule_fields("Table")` | the keys in definition (import) order: `custom.extensions`, `custom.table_shape`, `custom.quantity`, `custom.width`, `custom.folding` (no `custom.notes`; no built-in field: not `product.title`, `product.seo_title` nor `local.restoration`, though their kinds compare) | PR1, RE1 (only comparable fields of the type's form), 10G §11 rule 6 |

### Delegated choices
- The exact shapes of the StoreTx rule methods (a "save whole rule" vs finer writes), as long as each service call is
  one transaction and ET1's tables are the storage.
- Whether `effective` takes the base by value or reference.
- How ranks are renumbered when an added shot moves (any integers that keep the order).

### Notes
- ET4's re-anchoring keeps an added shot where the person put it: an added shot anchored after a removed type shot is
  anchored after that shot's predecessor in the same order, behind the added shots already anchored there.
- A rule with no ready condition is kept (the person is still editing it); it matches nothing (PR5).
- `TemplatesService::get` stays the type's template (the editor's base); only `template_of` gives effective templates
  (U3).
- An older build (a zip fallback) never reads the five tables: it shows and places by the type's template.

### Unit test commands
- `cargo test -p psm-core --lib template::`
- `cargo test -p psm-testkit --test suite -- cr8_template_rules:: t1_templates:: p01_storage_identity:: a17_delete_session::`
- `cargo clippy -p psm-core -p psm-infra -p psm-testkit --all-targets -- -D warnings`

## Unit 3 — Applying it: the rule in use per session (10G §11 rules 3–5; RU)

**Unit id:** `CR8·U3` · **Rows:** CR8·C16–C23 · **Changes app files:** yes

### Goal
`template_of` returns the **effective template** of the session's item, settling the rule in use (RU1–RU4): chosen from
the item's current properties at every read; on a change of rule, every placed photo's slot is remapped by its
container, a photo whose shot left keeps its place as "placed by hand", Main positions follow the new final order, and
one log line is written (RU5). An attribute action refreshes the session's views (RU6). The Mac's Template window and
the phone's Item drawer name the rule (RU7).

### Read first
- Core: `crates/core/src/services/{current_shot.rs (all), template_placement.rs (:35–600, :1290–1349), phone_view.rs
  (:23–296), attributes.rs (:609–661 act), history.rs (:230–245 announce, :500–552 undo/redo announce)}`.
- Desktop: `apps/desktop/src-tauri/src/commands/templates.rs` (`TemplateViewDto`, `template_session_view`).
- Mac TS: `apps/desktop/src/features/workspace/{TemplateInfoDialog.tsx, ContainerGrid.tsx, useTemplateView.ts}`.
- Phone TS: `apps/desktop/src/phone/{api.ts (PhoneSession, PhoneItem), state.ts (itemRows), components/ItemDrawer.tsx}`.
- Tests: `crates/testkit/tests/suite/{lv2_current_shot.rs (logged, next_shot), t2_template_placement.rs,
  t3_template_hand.rs, t4_template_retake_shift.rs, lv2_phone_ops.rs (view)}`;
  `apps/desktop/src/features/workspace/__tests__/t2_template_containers.test.tsx`;
  `apps/desktop/src/phone/__tests__/{lv3_drawers.test.tsx, helpers.ts}`.
- `master_plan_corrections.md` §5 **RU**.

### Files
- **New:**
  - `crates/testkit/tests/suite/cr8_rules_in_session.rs` (rows C16–C22) and its `mod` line.
  - `apps/desktop/src/features/workspace/__tests__/cr8_rule_in_use.test.tsx` and
    `apps/desktop/src/phone/__tests__/cr8_rule_in_use.test.tsx` (C23).
- **Edited:**
  - Core: `services/current_shot.rs` (`template_of(tx: &mut dyn StoreTx, …)` → `template_rules::settle`);
    `services/template_rules.rs` (`settle`, RU1–RU5); `services/template_placement.rs` (`session_view_at` fills
    `rule_name` and `item_type`; `main_positions` `pub(crate)` for `settle`); `services/phone_view.rs`
    (`PhoneSession.rule`, `PhoneItem.item_type`); `services/attributes.rs` (`act` announces the session, RU6);
    `services/history.rs` only if undo/redo of an attribute step does not already announce its session;
    `domain/template.rs` (`TemplateView` + `rule_name`, `item_type`).
  - Infra: `crates/infra/src/sqlite/store.rs` (`session_rule`, `session_rule_put`).
  - Desktop: `apps/desktop/src-tauri/src/commands/templates.rs` (`TemplateViewDto` + `rule_name`, `item_type`);
    `apps/desktop/src/services/bindings.ts` (regenerated).
  - Mac TS: `apps/desktop/src/features/workspace/TemplateInfoDialog.tsx` (the rule line, §6).
  - Phone TS: `apps/desktop/src/phone/api.ts` (`PhoneSession.rule`, `item.item_type`), `apps/desktop/src/phone/state.ts`
    (`itemRows` gains the Template row).
- **Construction-only edits expected** (§3 Perimeter rule; assertions unchanged; listed in the handoff):
  - Rust: callers of `template_of` keep their bodies (each already holds `&mut dyn StoreTx`); a `&tx` passed where
    `&mut` is now needed is a construction edit. The `TemplateView { … }` literal of `session_view_at` gains the two
    fields.
  - TypeScript: the template-view fixtures gain `rule_name: null, item_type: '<the fixture's type>'` in
    `features/workspace/__tests__/{t2_template_containers, t3_template_warning, t4_template_shift}.test.tsx` (2 lines
    each matching `can_shift_back`, counted with `grep -c`); the phone fixtures gain `rule: null` and
    `item_type` in `phone/__tests__/helpers.ts` (1 `article_number` line) and `lv3_drawers.test.tsx` (2 lines). Any
    earlier phone test reading the Item drawer's rows by index lists in the handoff why the new row moved it.
- **Earlier tests expected to change in behaviour:** none (a session whose item type has no rule reads exactly the
  type's template; no rule exists in any earlier test).

Guide:
- `01_product.md`: the Shooting template row (property rules: what they change, which applies, when it is chosen,
  where it shows); the vocabulary row (a rule, the effective template).
- `02_architecture.md` §Shooting templates: `template_of` → `settle`, `session_template_rules`, the remap, the log line;
  §Phone app: `rule` and `item.item_type`.
- `03_rules_and_principles.md`: one rule — "a condition that cannot be evaluated (empty, not in the form, kind changed,
  incomplete) holds for no item; a rule never applies by default".
- `04_change_impact.md`: the rows of §Guide files below.
- `05_working.md`: the log table row for `template.rule`.

### Core mechanisms
None new (U1's and U2's are used).

### Ordered tasks
1. **Settle** (`services/template_rules.rs`, RU1–RU4): `pub(crate) fn settle(tx: &mut dyn StoreTx, session_id: i64) ->
   Result<Option<Template>>`: the type template (`template_for_session`), its rules (`template_rules`), the item's
   properties (`properties`, per the conditions' integrations), `choose`, `effective`; then RU2's comparison with the
   stored `session_template_rules` row, RU3's remap and Main positions, RU4's left-out photos, the row written; RU5's log
   line after the writes.
2. **The door** (`current_shot.rs`): `template_of(tx: &mut dyn StoreTx, session_id)` = `settle(…)` filtered to a
   non-empty template, as today. Every caller keeps its body.
3. **Views** (RU7): `TemplateView.rule_name` (`Template.rule`'s name) and `item_type` (the type template's
   `item_type`, `""` when untemplated); `PhoneSession.rule` and `PhoneItem.item_type` (the item's type, `""` for
   Unassigned); the DTO and bindings follow.
4. **Refresh** (RU6): `AttributesService::act`, after `record_held` with fields, `history.announce(&[], &[session_id])`.
   Check that undo/redo of an `Attribute` step announces its session (`history.rs:538–550` `touched`); add it when absent.
5. **Mac** `TemplateInfoDialog.tsx`: under the description, the line `Rule in use: <rule_name>` or `<item_type> template
   (no rule applies)` (`data-testid="template-rule"`), §6.
6. **Phone** `state.ts` `itemRows`: after "Angle", when `view.templated`, `{label: 'Template', value: view.rule ??
   \`${view.item.item_type} template\`}`.
7. Tests; construction-only edits; guide.

### Criteria (8 criteria, 22 rows)
Session view = `session_view_with_current(a.store(), shots, now, s)` (as `lv2_current_shot.rs` `next_shot`); phone view =
`phone_view(a.store(), shots, default_shape, Some(s), now)` serialised with `serde_json::to_value`. "Shots of r2" =
containers `[A 1/1, T 2/4, B 3/2, C 4/3]`; "the type's shots" = `[A 1/1, B 2/2, C 3/3]`.

| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR8·C16(a) | the Mac's session view (suite `cr8_rules_in_session.rs`) | `shop`; `table` + `r2`; a Table item with `extensions` 2; its session `s` active | `containers` = the shots of r2 (ids, numbers, presets as C8(b)); `rule_name` `Some("Extensions is 2")`; `item_type` "Table"; `next_shot` `Some(1)` | RU1, RU7, 10G A11 ("a table with 2 extensions gets the rule's shots") |
| CR8·C16(b) | same | the same template; items with `extensions` 1, and with no extensions value | each: the type's shots; `rule_name` `None` | RU1, PR4, 10G A11 ("1 or an empty value gets the type's template") |
| CR8·C16(c) | the phone's session view | C16(a)'s session | `session.rule` = `"Extensions is 2"`; `session.item.item_type` = `"Table"`; `shots[].container_id` in shooting order `[A, B, C, T]`, T's ≥ 2^40; B's `zoom` 10; T's `split` `true` | RU7, 10G §11 rule 5 ("the phone shows the shots of the rule in use") |
| CR8·C17(a) | which rule (A12) | rules in list order "2 extensions" `[ext is 2]`, "2 ext round" `[ext is 2, shape any_of Round]`; items (2, Round) and (2, Square) | `rule_name` "Extensions is 2 and Shape is Round", then "Extensions is 2" | RU1, PR5, 10G A12 |
| CR8·C17(b) | same | rules "round" `[shape any_of Round]`, "two" `[ext is 2]`; item (2, Round); then `rules_reorder(t, [two, round])` and the view read again | "Shape is Round"; then "Extensions is 2" | RU1, PR5 (tie → higher), 10G A12 |
| CR8·C17(c) | same (A13) | `chair` + "Quantity 7–12"; Chair items with `quantity` 12 and 6 | 12: `rule_name` "Quantity 7–12", K1 zoom 20; 6: `None`, K1 zoom 0 | RU1, 10G A13 |
| CR8·C18(a) | placement with a rule (arrival → current shot → container → presets) | C16(a)'s session; f1–f4 arrive, each `frame`d after arriving | f1 (Main, 1), f2 (Main, 3), f3 (Main, 4), f4 (Main, 2); f2's rect `{0.2, 0.05, 0.6, 0.9}` (B under r2), f4's kind `Split`, rect `{0, 0.125, 1, 0.75}`; Main order by `position` `[f1, f4, f2, f3]`; `next_shot` `None` | RU1, ET2, 10G §11 rule 5 ("Next … follow the rule"), 10G §4 rule 3 |
| CR8·C18(b) | Back to template with a rule | C18(a); `classify(f2, Condition)`; `back_to_template(hand, s)` | f2 (Main, 3), rect `{0.2, 0.05, 0.6, 0.9}` | RU1 (Back to template uses the effective template), 10G §6 rule 2 |
| CR8·C18(c) | Shift the rest back with a rule | C16(a)'s session; f1–f3 arrive; `review().delete(f2)` (Deny, as `t4_c2a`); `shift_back(hand, s)` | f3 (Main, 3) (B, the rule's shooting rank 2); no photo holds slot 4 (C) | RU1, 10G §6 rule 4 (Shift the rest back in the rule's shooting order) |
| CR8·C19(a) | a property changes mid-session (A15) | `table` + `r2`; a Table item without extensions; `s`; f1, f2 arrive and are `frame`d (A, B under the type: f2's rect `{4/15, 0.15, 7/15, 0.7}`); `value(item, extensions, 2)`; read the session view; f3, f4 arrive and are `frame`d | after the change: f1 (Main, 1), f2 (Main, 3) with its rect unchanged `{4/15, 0.15, 7/15, 0.7}`; `rule_name` "Extensions is 2"; `differs` 0. After f3, f4: f3 (Main, 4) (C), f4 (Main, 2) (T, `Split`); Main order `[f1, f4, f2, f3]` | RU2, RU3 ("shots not yet taken follow the new rule; a photo already placed keeps its place and framing"), 10G A15 |
| CR8·C19(b) | the rule changes back | C19(a) up to f3; `a.attributes(Some(SHOP)).clear(item, "custom.extensions")`; read the session view | `rule_name` `None`; f1 (Main, 1), f2 (Main, 2), f3 (Main, 3); `differs` 0 | RU3 (remapped by container both ways) |
| CR8·C20(a) | a shot the new rule leaves out | `table` + rule "round" `[shape any_of Round]` leaving out C; a Table item without shape; f1–f3 arrive (C filled by f3); `value(item, table_shape, "Round")`; read the session view; then f4 arrives | f3: Main, slot `None`, `by_hand` `true`, `differs` `true`; the view's `differs` 1; containers `[A, B]`; f4: Condition | RU4 ("keeps its photo until the person moves it"; it shows after the shots, marked as differing), 10G §11 rule 4 |
| CR8·C20(b) | same, then Back to template | C20(a) before f4; `back_to_template(hand, s)` | f3: Condition | RU4 (the person's Back to template moves it) |
| CR8·C21(a) | which values count | `table` + `r2`; a Table item; `ai_suggest(item, extensions, 2, AiConfidence::High, None, vec![])` (a suggestion); read the view; `accept(item, extensions)`; read the view | after the suggestion `rule_name` `None`; after accepting "Extensions is 2" | PR2 (an unaccepted suggestion is not the item's property yet) |
| CR8·C21(b) | same | `value(item, extensions, "two")` (stored `valid = false`) | `rule_name` `None` | PR2 (an invalid value is empty) |
| CR8·C21(c) | refresh after a property change | C16(a)'s session; `a.events` cleared; `value(item, extensions, 1)` | `a.events` holds `SessionChanged {session_id: s}` | RU6 (the phone and the Mac re-read and show the new rule's shots) |
| CR8·C22(a) | the log line (thread-scoped capture `logged`) | C19(a): the read after `value(item, extensions, 2)`; then a second read; then the read after `clear` | first read: exactly one line `template.rule session=<s> rule=<r2 id> reason=first`; second read: no `template.rule` line; after `clear`: one line `template.rule session=<s> rule=none reason=changed` | RU5 |
| CR8·C22(b) | a rule deleted while a session uses it | C19(a) up to f3 (r2 in use); `rule_delete(r2)`; read the view | `rule_name` `None`; f1 (Main, 1), f2 (Main, 2), f3 (Main, 3); `differs` 0 | RU2, RU3 (the stored slot map remaps after the rule is gone) |
| CR8·C22(c) | the current shot after a switch | `table` + `r2`; item without extensions; `s`; f1 arrives (A); current shot = B; `value(item, extensions, 2)`; `current(a, s)` | `Some(Current::Shot(B))` (B is still untaken and in the rule); after f2 arrives (B) the current shot is C | RU1, CS1 (the held shot stays when its container is in the rule) |
| CR8·C23(a) | the Mac's Template window (Vitest, `TemplateInfoDialog`) | a view with `rule_name: "Extensions is 2"`, `item_type: "Table"`; then `rule_name: null` | `template-rule` reads "Rule in use: Extensions is 2"; then "Table template (no rule applies)" | RU7, 10G §11 rule 5 ("the session's template info names the rule in use, or says the type's template is in use") |
| CR8·C23(b) | the phone's Item drawer (Vitest, `startPhone`) | `chairSession` with `templated: true`, `rule: "Quantity 7–12"`, `item.item_type: "Chair"`; open the drawer; then a session text with `rule: null` re-read | the row "Template" reads "Quantity 7–12"; then "Chair template" | RU7, 10G §11 rule 5 (the phone's Item drawer) |
| CR8·C23(c) | same | an untemplated session (`templated: false`, `rule: null`) | no "Template" row | RU7 (only a templated session names a template) |

### Delegated choices
- Whether `settle` lives in `template_rules.rs` or a small new module beside `current_shot.rs`.
- The JSON shape of `session_template_rules.slots` (`[[final_no, container_id], …]` or an object), as long as RU2 holds.
- Whether the Template window's rule line sits under the title or under the description.

### Notes
- **Why a stored slot map** (RU2): it remaps correctly even after the old rule was edited or deleted (C22(b)), because
  the numbers the slots were written with are the ones stored, not recomputed.
- **Template edits keep today's behaviour** (10G §7): a reorder of the type's shots, or an edit of the rule in use,
  updates the stored map without moving any photo.
- **A shutter already fired for a shot the new rule leaves out** goes to Condition when its file arrives (CS3: a binding
  outside the template is none). Visible, rare, never a silent misplacement into another shot.
- **Undo across a switch.** A history step recorded before a switch restores its recorded slot number; the next read
  shows it where that number now is. Known limit (master plan §8), the same class as a template edit mid-session today.
- The Mac's container grid shows a photo whose slot is `None` after the shots (`ContainerGrid.tsx` `rest`); the phone
  shows it among `extras`. Nothing new to render for RU4.

### Unit test commands
- `cargo test -p psm-testkit --test suite -- cr8_rules_in_session:: cr8_template_rules:: t2_template_placement::
  t3_template_hand:: t4_template_retake_shift:: lv2_current_shot:: lv2_phone_ops:: lv2_phone_http::`
- `cd apps/desktop && npm run build` (once), then `cargo test -p psm-desktop export_bindings`
- `cd apps/desktop && npx vitest run src/phone src/features/workspace` · `npm run typecheck`
- `cargo clippy -p psm-core -p psm-infra -p psm-testkit -p psm-desktop --all-targets -- -D warnings`

## Guide files (flow §7A)
Each unit above names its files. In one list:
- `01_product.md`: the Shooting template row (property rules), the vocabulary row (rule, effective template), and one
  §Book pending updates row: "10G §11 rule 4 'a photo already placed keeps its place' = it keeps its **shot** (its slot
  is remapped to the same container's number when a change of rule renumbers; CR8 RU3)".
- `02_architecture.md`: §Shooting templates (tables, `effective`, ids, the rules service, `settle`, the remap, the log
  line); the `mechanisms/` row (`property_rules` — the shared mechanism 10I will reuse; `effective`); the `services/`
  row (`property_rules`, `template_rules`); §Phone app (`rule`, `item.item_type`).
- `03_rules_and_principles.md`: "a condition that cannot be evaluated holds for no item".
- `04_change_impact.md` §Shooting templates, new rows:
  - "attribute presets ↔ template rules: removing a field from a type's form (Customize) or from the shop's schema makes
    every condition on it `Unavailable`: the rule stops applying (sessions fall back to the type's template or another
    rule) and the editor shows the condition as no longer in the form; a choice option the shop removes stays in the
    condition as a stale value (an item can still hold it)" — tests `cr8_template_rules::`, `cr8_rules_in_session::`;
  - "a reader of the session's template → always `template_of` (effective, settles the rule); never
    `template_for_session` outside `settle` and `photo_place_mark`";
  - "slots are final numbers: a change of rule remaps them in `settle`; any new way of changing a session's effective
    numbering must do the same or leave photos in the wrong shot".
- `05_working.md`: log table row `template.rule session= rule=<id>|none reason=first|changed` (`psm::templates`): the
  rule in use for a session changed (first = the session had no rule recorded).

## Closing gate (once, after the last unit)
Run one command at a time:
1. `cd apps/desktop && npm run build` (first)
2. `cargo test --workspace`
3. `cargo clippy --workspace --all-targets -- -D warnings`
4. `cargo fmt --all -- --check`
5. `tools/sidecar/build.sh --stub --test` (nothing changes there; part of the standing gate)
6. `cd apps/desktop && npm run typecheck`
7. `npm test`

## Review mode
The reviewer reads the units in order and runs each command below once:
- `cargo test -p psm-core --lib property_rules:: template::`
- `cargo test -p psm-testkit --test suite -- cr8_template_rules:: cr8_rules_in_session::`
- `cd apps/desktop && npx vitest run src/phone src/features/workspace` · `npm run typecheck`

Only B1–B4 block. Also check, by reading:
- **PR.** No floating point in `holds`; every unknown or incomplete case is `false`; `choose` ties by list order.
- **ET.** Added shots never in `template_containers`; ids from the seeded AUTOINCREMENT; `effective` keeps the type's
  relative order; numbers contiguous; no numbered migration.
- **RU.** Every reader goes through `template_of`; a switch remaps every place row with a slot (Main, Condition and
  Deleted rows alike) by the stored map; only a Main photo whose shot left becomes "placed by hand"; no composition is
  written by `settle`; the log line is written once per change.
- **Tests.** The changed earlier tests are exactly the construction-only ones listed, plus any the handoff lists with
  its clause.

Notes go to `docs/implementation/backlog_corrections/CR8_property_rules.md`.

## Manual try-out (the narrative is built from this)
The rules have no editor yet (it comes with the next milestone), so this try-out checks that nothing changed for
templates without rules. The full try-out of rules (A10–A16) is in the next milestone's narrative.
1. Open a session of a type that has a template. The containers, the Template window and the phone's shots are as
   before. The Template window now says "<type> template (no rule applies)", and the phone's ⋯ drawer shows a
   "Template" row with the same words.
2. Shoot a few shots: they fill the containers as before, with the same framing.
3. Change a field of the item in its form while the session is open: nothing moves, and the phone stays on the same
   shots.
4. Note the clock time of anything that looks wrong, and bring back that day's log file:
   `~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log`.

## Review log

### 2026-11-30 — implement r1 (Claude Opus 5.5, `PSM_IMPLEMENTER=claude`)
**Built.** U1 (`4ec68618`): `domain/property_rule.rs` (`TestKind`, `Condition`, `Field`, `Properties`,
`ConditionState`) and `mechanisms/property_rules.rs` (`comparable`, `fits`, `state`, `holds`, `matches`, `choose`,
`condition_text`, `rule_text`): exact i128 rationals cross-multiplied with `checked_mul` (overflow holds nothing), units
converted only through `unit_names` with `sameness.rs` `factor` (`decimal`, `factor` now `pub(crate)`), 26 inline rows.
U2 (`b36c7dca`): the rule types in `domain/template.rs` (`Template.rule` `#[serde(default)]`); `RULE_SHOT_ID_BASE`,
`effective` (+ `sequences`, `changed_presets`) in `mechanisms/template.rs` (5 rows); `ensure_template_rule_tables` (five
tables, `sqlite_sequence` seeded at 2^40 − 1, called after `ensure_template_columns`); StoreTx rule methods and their
SQLite bodies; ET4 in `template_container_remove` (change rows deleted, anchors moved to the predecessor behind the
shots already there) and `template_delete`; `session_delete.rs` deletes `session_template_rules`;
`services/property_rules.rs` (`properties`, `rule_fields`), `attributes::form_fields`; `TemplateRulesService` (RE1
validation and messages, ET1 normalisation, the `RuleView` read-back); suite `cr8_template_rules.rs` (17 rows); guide 02,
04. U3 (`b64c85c9`): `template_rules::settle` (RU1–RU5: choose from the item's current properties, `effective`, change
of rule → remap every place row with a slot by the stored slots, Main photo whose shot left → by hand with slot `NULL`,
Main renumbered, row written, `template.rule` logged; same rule with other slots → slots rewritten only);
`current_shot::template_of(&mut tx, …)` calls it (every caller already held `&mut`); `TemplateView.rule_name/item_type`,
`PhoneSession.rule`, `PhoneItem.item_type`, `TemplateViewDto`, `bindings.ts`; RU6 announce in `AttributesService::act`
(undo/redo already announce: `apply` pushes the Attribute step's session into `touched`); `TemplateInfoDialog`
`template-rule` line; phone `itemRows` "Template" row; suite `cr8_rules_in_session.rs` (19 rows), Vitest
`cr8_rule_in_use` ×2 (3 rows); guide 01–05.
**Assumptions** (handoff §Assumptions, 20 items; the main ones): a condition whose field belongs to another integration
is `Unavailable`; yes/no conditions ignore values (the service stores none); a choice value already stored in the rule
for that key stays allowed on a re-save (the editor re-saves stale options it shows ticked); a dimension/weight
definition without a `units` list accepts any non-empty unit; the log line is written inside the reading transaction
after its writes; RU6's announce is skipped when a release of the same session already announces it; slots JSON is
`[[final_no, container_id], …]`; `settle` lives in `template_rules.rs`, the rule line sits under the dialog's
description.
**Deviations:** RU6 changes two earlier tests the plan did not list: `apps/desktop/src-tauri/src/lib.rs`
`r6_a20_release_emits_session_changed_and_publish_progress` (after the first conflict resolution the recorded step now
announces `session_changed`; no publish progress, as before) and `p40_undo_history_values::c7a_attribute_undo_announces_session`
(an edit + its undo now give 2 `SessionChanged`, was 1). `lv3_drawers.test.tsx` `lv3_c24a` reads every Item drawer row:
the new "Template" row is in its list. Construction-only edits as the plan lists (p01 table list, two `rule: None`
literals, TS fixtures). Extra StoreTx methods `template_by_id`, `template_rule_owner`, `template_rule_shot_owner`
(Delegated choice "exact shapes"); `template_placement::renumber_main_with` (`pub(crate)`) beside `main_positions`.
**Observations for the reviewer.** `settle` runs at every `template_of` (several per arrival); without rules it costs one
extra query (`template_rules`) and nothing is written. The first full `cargo test --workspace` stopped at `psm-desktop`
(r6_a20); after the fix it was re-run with `--no-fail-fast` (the other crates had not run), then only the p40 file.

### 2026-11-30 — review r1 (Opus 5.5): APPROVED_WITH_NOTES
**Gate.** Tracker `IMPLEMENTED`; checkpoints `4ec68618`, `b36c7dca`, `b64c85c9`, close `8919bb2f` in `git log`. Perimeter:
the four commits' paths equal the handoff's declared files (U1 5, U2 17, U3 25, close 5); `store.rs` `session_rule` /
`session_rule_put` landed in U2 rather than U3 (same file, declared). Working tree clean.
**Checks (Review mode, once each).** `cargo test -p psm-core --lib -- property_rules:: template::` 36 passed;
`cargo test -p psm-testkit --test suite -- cr8_template_rules:: cr8_rules_in_session::` 36 passed (17 + 19);
`npx vitest run src/phone src/features/workspace` 435 passed; `npm run typecheck` clean. The implementer's full-gate stamp
stands (tree unchanged since the close checkpoint).
**Verified correct (by reading).**
- **PR.** `holds` uses i128 rationals with `checked_mul` (`compare`, `scale`); no `f64`. Every unknown case is false:
  missing key / other integration / kind changed → `Unavailable`; test not fitting, wrong count, non-canonical number,
  no unit → `Incomplete`; `None` value → false; unit without a factor (`neutral` → `factor`) → `None` → false. `between`
  accepts bounds in either order. `choose` keeps the first of equal size (`is_none_or(.. len > most)`). `rule_text`
  matches PR6 (en dash, neutral unit name).
- **ET.** Added shots live only in `template_rule_shots` (never `template_containers`); `sqlite_sequence` seeded at
  2^40 − 1 once; `effective` sorts type containers by their own number, inserts added shots by `(rank, id)` per anchor,
  sends unknown anchors last, drops left-out shots after anchoring, numbers 1…n in each order, merges changes field by
  field (`changed_presets`). `template_rules_forget_container` deletes change rows and re-anchors to the predecessor
  behind existing shots; `template_delete` deletes rules and rows; `session_delete` deletes the session row. No
  numbered migration (`ensure_template_rule_tables` on open).
- **RU.** `template_for_session` is read only by `settle` and `photo_place_mark` (grep); all 15 readers go through
  `template_of`. `settle`: change of rule → `remap` over every photo's place row with a slot (Main, Condition, Deleted)
  by the stored slots (type numbering when no row); only a Main photo whose container left gets `place_by_hand` with
  slot `NULL`; Main positions re-derived (`renumber_main_with`); no composition, classification or binding written; row
  written, one `template.rule` line. Same rule with other slots → slots only. No rule and no row → nothing written.
  RU6: `act` announces the session unless the same step's release already announces it; undo announces (p40 c7a now 2).
- **Tests.** Each of the 70 rows has its named test asserting the row's exact outcome at its boundary; C21(c)
  discriminates (before RU6 an edit announced nothing: p40 c7a counted 1 for edit + undo). Earlier tests changed: the
  construction-only list, `lv3_c24a` (new row, disclosed), and `r6_a20` / `p40 c7a` (direct consequence of RU6,
  disclosed with its clause).
- **Assumptions** (20): none contradicts the intention. No. 4 (a stale choice value the rule already holds may be
  re-saved) reconciles RE1's options check with RE3's "stale values ticked, every pick saves the whole list"; no. 5
  follows `Definition::units()` returning `None` for no list.
- **H1–H8.** No external write, no RAW, no pixels; idempotent per transaction; no UI automation; with no commerce
  integration there are no rules and `settle` returns the type template (H6); conditions name generic attribute
  definitions (`integration`, `key`) as attribute presets already do (H7); logic in core services, the DTO thin (H8).
**Findings.** None blocking.
**Notes** (`backlog_corrections/CR8_property_rules.md`): (1) `settle`'s log line can precede a rolled-back
transaction; (2) planner lesson: RE1's table should state Assumption 4 before CR9's editor relies on it.
