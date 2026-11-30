---
phase: CR11_all_fields_and_comparison
title: All fields and the side-by-side comparison — a set's conditions may test every field of the item type's form (built-in and shop fields, all kinds except photo lists), every field offers "is any of" with its own values as ticks and made-up values typed in (numbers, measurements and weights keep is / at least / at most / between), a comma is a decimal sign, "Fields could not be read" instead of an empty picker; and on any card "Compare" places a shot of another item type's template (any set) beside the card's own shot, same size, each with its own crop and presets, remembered per card per set until ×, a view only
difficulty: medium
projection: no
depends_on: [CR10_rule_sets_and_order_per_set]
blocked_on: none
---
# CR11 — All fields and the side-by-side comparison (book 10G §12 rules 5–6, changelog D26)

**Tracker:** APPROVED (2026-11-30, opus) — review r1 APPROVED_WITH_NOTES: perimeter = the declared files of U1–U4 (`1d6cdc84^..4d8d13ba`); review-mode checks green (core 44, suite cr11 19, Vitest settings 35 files / 203, typecheck); all 55 rows have a boundary test that fails on a wrong outcome; H1–H8 hold; 5 notes in `backlog_corrections/CR11_all_fields_and_comparison.md`.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
Book **10G §12 rule 5** (all fields, "is any of" for everything) and **rule 6** (side-by-side comparison), on top of CR10:
(U1) **all fields in the mechanism and the service** (§5 **PR1–PR4, PR6** amended, **RE1** amended): every kind but
`media_list` is comparable; `any_of` fits every comparable kind with one comparison rule per kind; built-in fields'
values are read where the item holds them (the title from the item itself); `rule_fields` offers every form field but
photo lists; made-up values are stored; a comma is a decimal sign.
(U2) **the picker** (§5 **RE3** amended): the property picker lists every field; the condition picker per kind; ticks for
the field's own values plus typed values; booleans as Yes/No ticks; comma decimals; "Fields could not be read".
(U3) **comparison storage and service** (§5 **CP1–CP4**): one comparison per card per set, read back with the compared
shot as its set has it; removed quietly with the compared template, set or shot (and with its own card); never read by
sessions or the phone.
(U4) **Compare on the card** (§5 **CP5**): the picker (item type → set → shot thumbnails), the comparison beside the own
shot, × to remove.
**Not here:** comparing with a photo from a real session, comparisons on the phone, editing the compared template from
the comparison (10G §12 non-goals); conditions on anything but the item's properties (10G §11 non-goals).

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 4 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR11·C<n>(<row>)`. Tests are named after their row (`cr11_c1a_<slug>`, Rust and TypeScript alike).
- **Open details:** read 10G §12 rules 5–6 first, then `master_plan_corrections.md` §5 PR (amended v7), RE1, RE3
  (amended v7), CP, §6 (v7), §8 (v7); then pick the smallest option with the existing components and tokens. Record each
  under **Assumptions**.
- §3's Perimeter rule applies. It names the construction-only edits this plan expects.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR11_all_fields_and_comparison.md`.
- **Implementer: Claude** (the orchestrator launches with `PSM_IMPLEMENTER=claude`). The plan sets no `implementer:` key.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | All fields and "is any of" for every kind: mechanism, properties of built-in fields, `rule_fields`, validation, text (PR1–PR4, PR6, RE1) | 8 | 26 | yes (Rust core; testkit; guide) |
| U2 | The picker: every field, tests per kind, ticks + typed values, Yes/No, comma, "Fields could not be read" (RE3) | 5 | 11 | yes (TypeScript Mac; guide) |
| U3 | Comparison storage, service, quiet removal, commands (CP1–CP4) | 4 | 11 | yes (Rust core, infra, desktop commands; bindings; testkit; guide) |
| U4 | Compare on the card: the picker and the view (CP5) | 2 | 7 | yes (TypeScript Mac; CSS; guide) |
| **Total** | | **19** | **55** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §3, **§4.9–§4.12, §5 PR (amended v7), ET, RE (RE1, RE3 amended v7, RE5), CP**, §6 (v7),
  §8 (v7), §9.
- Book `10G` **§12 whole**, §11 rules 1 and 6, §3; changelog D26.
- `plans/CR10_rule_sets_and_order_per_set.md` (the set bar this milestone's picker and Compare live in) and its Review log.
- `docs/implementation/backlog_corrections/CR9_rule_editor_and_session_fields.md` (comma decimals; the empty picker).
- Guide: `02_architecture.md` §Shooting templates, `04_change_impact.md` §Shooting templates.

## What planning found (verified in code)
- **Which fields there are.** `services/attributes.rs::builtin_definitions` (:88): `product.title` (text),
  `product.description` (rich text), `product.tags` (tags), `product.seo_title` (text), `product.seo_description`
  (textarea), all `integration "core"`, group Product; `local.restoration` "Restoration done" (multi-choice, 14 choices,
  group Condition). `active_definitions` (:132) = the built-in Product fields, the integration's definitions in import
  order, then `local.restoration`; `form_fields` (:276) filters them by the type's layout. `CoreType` has 18 kinds
  (`domain/attribute.rs:9`); `media_list` is the photo list.
- **Where the built-in values live.** The title has one home, `items.title` (`attributes.rs:288` `title_value`; an accepted
  AI title becomes `items.title`, `title_follows` :326); description, tags, the two search texts and restoration are
  `attribute_values` rows (Shopify reads write `product.tags`/`product.description` rows, :1375). `property_rules::properties`
  (`services/property_rules.rs:17`) reads only rows, so the title needs the item's own column (PR2 amended).
- **Built-in conditions settle already.** A condition keeps its definition's `integration`; `settle` passes the integrations
  its conditions name to `properties`, and `form_fields(tx, item_type, Some("core"))` returns the built-in fields of the
  type's layout (`active_definitions` always includes them). No reader needs settings.
- **Choices are validated at write.** `values.rs::canonicalize` (:238) stores a choice value outside the choices as
  invalid (`valid = false`), and PR2 reads only valid rows; so a made-up value on a choice condition holds only for an
  item whose stored value is valid (an option the shop adds later). Recorded in §8 (v7).
- **Canonical forms per kind** (`values.rs:167`): text/textarea/url trimmed NFC strings, rich text paragraphs, colour
  `#rrggbb` lower case, date `YYYY-MM-DD`, money `{amount, currency}`, rating `{value, min, max}`, dimension/weight
  `{value, unit}`, tags and multi-choice lists of strings, reference raw JSON. PR3 (amended) compares each by the rule of
  its kind; `name_key` (`mechanisms/name_key.rs`) folds case, NFKC and turns punctuation, symbols and whitespace into
  single spaces.
- **The picker today** (`RuleConditions.tsx`): `testsOf` gives choice/text → `any_of`, boolean → `yes`/`no`, numbers → four
  tests; `isNumber` is `/^-?\d+(\.\d+)?$/` (no comma); choice values are checkboxes with stale values labelled "(no longer
  an option)"; a failed `templateRuleFields` becomes `[]` silently (CR10 moved this read into `SetBar.tsx`).
- **Comparison data the editor can already read:** `listTemplates()` (types with a template), `getTemplate(item_type)` (the
  Original's containers with `example_path`), `templateRulesList(template_id)` (each set's shots with effective presets
  and `example_path`). Only storing and reading back the comparison is new (U3).
- **Ids that can be reused.** `template_containers.id` rowids are reused after a delete; added-shot ids never are (ET3).
  Quiet removal therefore deletes comparison rows in the deleting transaction (CP3), not only at read.
- **Fixtures by type** (counted with `grep`): `p01_storage_identity.rs` exact table list: 1 entry to add
  (`template_comparisons`); TS `Rule` fixtures with `stale_values` choice options: `cr9_rules_editor.test.tsx` C7(b) (1);
  `@/services/templateComparisons` is a new module, so no existing mock lists it (an unmocked read rejects quietly, CP5).

## Shared for all units
- **Inline (U1):** the test module of `mechanisms/property_rules.rs` (CR8's `def`, `props`, `c` helpers), extended with one
  definition per kind used below (keys `title` text, `notes` textarea, `story` rich text, `link` url, `colour` color, `made`
  date, `ref` reference, `tags` tags, `wood` multi-choice [Oak, Teak], `price` money, `rating` rating, `photos` media list).
- **Suite (U1, U3):** `crates/testkit/tests/suite/cr11_all_fields.rs` and `cr11_comparisons.rs` copy CR10's suite fixtures
  (`app`, `templates`, `rules`, `def`, `presets`, `table`, `abc`, `cond`, `keep`, `rule`, `r2`, `session`, `view`, `phone`,
  `db`) and t1's `image(a, name, w, h)` (`t1_templates.rs`). `shop` here imports CR8's six definitions plus
  `custom.photos` "Photos" (media list). `chair(a)` (U3) = template "Dining chair" with D1, D2 (no photo) and D3 (example
  `image(a, "d3.jpg", 3000, 2000)`, zoom 30, frame `{x: 0, y: 50}`), and set `rq` "Quantity 7–12" (quantity between 7
  12) changing D3 to zoom 20.
- **Vitest (U2):** CR10's set-bar mocks; `templateRuleFields` → `[Title (product.title, text), Extensions (integer), Shape
  (choice [Round, Square, Oval]), Width (dimension, units [CENTIMETERS, MILLIMETERS], short {cm, mm}), Folding (boolean),
  Notes (textarea)]`; the open set `sets` (CR10's fixture) with the conditions each row names.
- **Vitest (U4):** CR10's set-bar mocks plus `vi.mock('@/services/templateComparisons', …)` (`templateComparisonsList`,
  `templateComparisonSet`, `templateComparisonRemove`); `listTemplates` → `[{8, Armchairs, 3}, {9, Dining chair, 3},
  {10, Table, 3}]`; `getTemplate('Dining chair')` → `{id: 9, item_type: 'Dining chair', containers: D1 = c(201, 'Front'),
  D2 = c(202, 'Side'), D3 = c(203, 'Corner') with zoom 30, frame {0, 50}}`; `templateRulesList(9)` → `[rq]` (id 51,
  "Quantity 7–12", shots D1, D2 `template`, D3 `changed` zoom 20, D2 `left_out` in the (b) variant).
- **Core mechanisms (unit tests allowed):** `mechanisms/property_rules.rs` `comparable`, `fits`, `holds`, `state`,
  `condition_text` (CR11·C1–C4, C8).

## Unit 1 — All fields and "is any of" for every kind (10G §12 rule 5; PR1–PR4, PR6, RE1)

**Unit id:** `CR11·U1` · **Rows:** CR11·C1–C8 · **Changes app files:** yes

### Goal
The mechanism compares every kind but photo lists; `any_of` fits all of them with one rule per kind; numbers keep the
four number tests too; built-in fields hold their values (the title from the item); `rule_fields` lists every form field
but photo lists; the service stores made-up values, reads a comma as the decimal sign and keeps its refusals for what is
not a number, not yes/no, not a unit or not a field.

### Read first
- `crates/core/src/mechanisms/property_rules.rs` (all), `crates/core/src/services/property_rules.rs`,
  `crates/core/src/services/template_rules.rs` (`condition_of`, `rule_conditions_set`, `rule_view`'s `stale_values`).
- `crates/core/src/services/attributes.rs` (:30–:330), `crates/core/src/mechanisms/{values.rs, name_key.rs}`.
- Tests `crates/testkit/tests/suite/cr8_template_rules.rs` (`c11a`, `c15c`), the CR8 inline rows.

### Files
- **New:** `crates/testkit/tests/suite/cr11_all_fields.rs` (C5–C7) and its `mod` line.
- **Edited:** `crates/core/src/mechanisms/property_rules.rs` (PR1, PR3, PR4, PR6; inline rows `cr11_c1…`–`cr11_c4…`,
  `cr11_c8…`; `pub fn number_text(text: &str) -> Option<String>`); `crates/core/src/services/property_rules.rs` (PR2);
  `crates/core/src/services/template_rules.rs` (RE1).
- **Earlier tests expected to change in behaviour:**
  - inline `cr8_c5d_incomplete_or_not_fitting_is_incomplete`: its third case (`extensions any_of ["2"]`) now fits and is
    `Ready` (it holds for 2); drop that case (CR11·C4(a) covers it).
  - suite `cr8_c11a_conditions_are_validated`: `notes`, `product.title`, `extensions any_of` and `Hexagon` are now
    accepted; those four cases go; "not a number" and the FEET unit stay (CR11·C7(c) adds the new refusals).
  - suite `cr8_c15c_rule_fields_are_the_comparable_shop_fields_of_the_form`: replaced by CR11·C6(a) (delete it).

Guide: `02_architecture.md` §Shooting templates (PR1/PR3 per kind, built-in values); `04_change_impact.md` §Shooting
templates ("a new attribute kind → `property_rules::comparable`/`fits`/`holds`, `RuleConditions.tsx`'s pickers and PR1/PR3
together"; "a field added to or removed from a type's form ↔ the set conditions offered and their state").

### Core mechanisms
`comparable`, `fits`, `holds`, `state`, `condition_text` (PR1–PR4, PR6): CR11·C1–C4, C8.

### Ordered tasks
1. **PR1** `comparable` = every kind but `MediaList`; `fits` per the PR1 table (v7).
2. **PR3/PR4** `holds` for `any_of` per kind; `state` (`Incomplete` for an empty `any_of`, a boolean value other than
   "yes"/"no", a non-canonical number value).
3. **PR6** `condition_text` for `any_of` on every kind (numbers with the unit once at the end; booleans "yes"/"no").
4. **PR2** `properties`: `product.title` → the item's title (trimmed, non-empty, a JSON string), never a row;
   `rule_fields` = every form field but `media_list`.
5. **RE1** `condition_of`: no options check (made-up values stored); text-like and choice values trimmed, empty dropped,
   duplicates by `name_key` dropped; number and money values through `number_text` ("1,5" → "1.5"), else "not a
   number"; boolean `any_of` values only "yes"/"no", else "not yes or no".
6. Tests; guide.

### Criteria (8 criteria, 26 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR11·C1(a) | `comparable` (inline) | each of the 18 `CoreType`s | true for all but `MediaList`; false for `MediaList` | PR1 (amended), 10G §12 rule 5 ("only photo lists are not offered") |
| CR11·C1(b) | `fits` (inline) | each kind × each of the 7 tests | exactly: choice, multi_choice, text, textarea, rich_text, url, color, date, reference, tags, money → {any_of}; boolean → {any_of, yes, no}; integer, decimal, rating, dimension, weight → {is, at_least, at_most, between, any_of}; media_list → {} | PR1 (amended), 10G §12 rule 5 ("every field offers is any of … numbers … keep is / at least / at most / between in addition") |
| CR11·C2(a) | `holds`, `any_of` on a choice (inline) | value "Round"; values `["round"]`; then `["Square"]` | true; false | PR3 (amended: choice by `name_key`) |
| CR11·C2(b) | text | value "Oak  Table"; `["oak table"]`; `["oak"]` | true; false | PR3 (text by `name_key`, as CR8) |
| CR11·C2(c) | textarea and rich text | each value "Line one\nLine two"; `["line one line two"]`; `["line one"]` | true; false (both kinds) | PR3 (long texts by `name_key`) |
| CR11·C2(d) | url | "https://shop.se/a"; `["https://shop.se/a"]`; `["https://shop.se/b"]` | true; false | PR3 |
| CR11·C2(e) | color | "#a1b2c3"; `["#A1B2C3"]`; `["#a1b2c4"]` | true; false | PR3 |
| CR11·C2(f) | date | "2024-02-29"; `["2024-02-29"]`; `["2024-03-01"]` | true; false | PR3 |
| CR11·C2(g) | reference | string value "gid://shopify/Metaobject/7" with `["gid://shopify/Metaobject/7"]`; object value `{"id": 7}` with `["{\"id\":7}"]`; the object with `["8"]` | true; true; false | PR3 (the JSON string, else the canonical JSON text, by `name_key`) |
| CR11·C3(a) | multi-choice | `["Oak", "Teak"]`; `["teak"]`; `["Pine"]` | true; false | PR3 (one element among the values) |
| CR11·C3(b) | tags | `["vintage", "danish"]`; `["Danish"]`; `["swedish"]` | true; false | PR3 (one tag among the values) |
| CR11·C3(c) | boolean | true with `["yes"]`, true with `["no"]`, false with `["no"]`, false with `["yes", "no"]`; and CR8's `yes` test on true | true, false, true, true; true | PR3 (yes/no values; the stored `yes`/`no` tests unchanged) |
| CR11·C3(d) | money | `{"amount": "1500", "currency": "SEK"}`; `["1500"]`; `["1499"]` | true; false | PR3 (the amount by value; currency not compared) |
| CR11·C4(a) | numbers, `any_of` | integer 2 with `["1", "2"]`; with `["3"]` | true; false | PR3 (each value as `is`) |
| CR11·C4(b) | decimal and rating | decimal "1.5" with `["1.5"]`; rating `{"value": "4", "min": "1", "max": "5"}` with `["4", "5"]`; rating with `["3"]` | true; true; false | PR3 |
| CR11·C4(c) | measurement | dimension `{"value": "1200", "unit": "MILLIMETERS"}`, condition unit CENTIMETERS, `["120", "140"]`; the same with a value unit that has no factor | true; false | PR3 (MC-A1 factors, as CR8's unit rule) |
| CR11·C4(d) | `state` | `any_of` with `[]` on Shape; boolean `any_of` `["maybe"]`; integer `any_of` `["1,5"]` | `Incomplete` each, and `holds` false | PR4 (amended) |
| CR11·C5(a) | a built-in field in a session (suite `cr11_all_fields.rs`) | set "Title is Oak table" (`product.title` any_of `["Oak table"]`); an item `create_local("T-1", "oak  table", "Table", None)`; another `create_local("T-2", "Pine table", "Table", None)`; each item's session `view` | the first `rule_name` = "Title is Oak table"; the second `None` | PR2 (amended: the title from the item), 10G §12 rule 5 ("built-in … fields"), A21 |
| CR11·C5(b) | built-in rows | sets "Tags is Vintage" (`product.tags` any_of `["Vintage"]`) and "Restoration done is Oiled" (`local.restoration` any_of `["Oiled"]`); item A with `product.tags` `["vintage"]`, item B with `local.restoration` `["Oiled"]` (`set_value`, Human) | A's `rule_name` "Tags is Vintage"; B's "Restoration done is Oiled" | PR2, PR3 |
| CR11·C5(c) | a shop field of a kind CR8 did not offer | set "Notes is chipped" (`custom.notes` any_of `["chipped"]`); an item with notes "Chipped" | `rule_name` "Notes is chipped" | PR1, PR3 (textarea now comparable) |
| CR11·C6(a) | `rule_fields` (suite) | `shop` (with `custom.photos`); `rule_fields("Table")` keys | exactly `["product.title", "product.description", "product.tags", "product.seo_title", "product.seo_description", "custom.extensions", "custom.table_shape", "custom.quantity", "custom.width", "custom.folding", "custom.notes", "local.restoration"]` | PR2 (amended), 10G §12 rule 5, A21 |
| CR11·C7(a) | a made-up value (suite) | `rule_conditions_set(r, [table_shape any_of ["Round", "Hexagon"]])` | accepted; the view's condition `values` `["Round", "Hexagon"]`, `stale_values` `["Hexagon"]`, state `Ready` | RE1 (amended: made-up values stored), 10G §12 rule 5 ("type made-up values") |
| CR11·C7(b) | a comma | `[width at_least ["120,5"] CENTIMETERS]`; then `[extensions any_of ["1", "2,0"]]` | stored values `["120.5"]`; then `["1", "2"]` | RE1, 10G §12 rule 5 ("1,5" = 1.5), A21 |
| CR11·C7(c) | refusals | each alone: `extensions is ["two"]`; `folding any_of ["maybe"]`; `custom.photos any_of ["x"]`; `table_shape is ["Round"]`; `width at_least ["120"]` unit "FEET" | `InvalidValue` "not a number"; "not yes or no"; "not a property of Table"; "the condition does not fit the property"; "not one of the property's units"; `rules(t)` equal before and after each | RE1 (amended table) |
| CR11·C7(d) | typed text values | `[notes any_of [" Chipped ", "chipped", ""]]` | stored values `["Chipped"]` | RE1 (trimmed, empty dropped, duplicates by `name_key`) |
| CR11·C8(a) | `condition_text` (inline) | Ready conditions: extensions any_of `["1", "2"]`; folding any_of `["yes"]`; width any_of `["120", "140"]` CENTIMETERS (unit_names cm); price any_of `["1500"]`; notes any_of `["chipped"]` | "Extensions is 1 or 2"; "Folding is yes"; "Width is 120 or 140 cm"; "Price is 1500"; "Notes is chipped" | PR6 (amended) |

### Delegated choices
- Whether `number_text` lives in `property_rules.rs` or beside `canonical_decimal` (one function, both callers).
- How the inline test helper builds a definition per kind (one `def` per key).

### Notes
- CR8's stale-option amendment of RE1 is folded in: with made-up values allowed there is nothing to refuse; `stale_values`
  stays in the view (values not among the field's choices) and the editor shows them as typed values (U2).
- The `yes`/`no` tests stay in the mechanism and the service for conditions stored by CR9; the editor no longer offers
  them (U2).

### Unit test commands
- `cargo test -p psm-core --lib mechanisms::property_rules::`
- `cargo test -p psm-testkit --test suite -- cr11_all_fields:: cr8_template_rules:: cr8_rules_in_session::`
- `cargo clippy -p psm-core -p psm-testkit --all-targets -- -D warnings`

## Unit 2 — The picker (10G §12 rule 5; RE3)

**Unit id:** `CR11·U2` · **Rows:** CR11·C9–C13 · **Changes app files:** yes

### Goal
The property picker lists every field the service returns; the condition picker offers "is any of" for every kind and
the four number tests for numbers; the value shows the field's own values as ticks (choices; Yes/No) and, except for
yes/no, a typed box adding chips; a comma decimal is accepted and saved with a dot; a field that cannot be read says so.

### Read first
- `apps/desktop/src/features/settings/{RuleConditions.tsx, SetBar.tsx}`.
- `master_plan_corrections.md` §5 **RE3** (amended v7), §6 (v7).
- Tests `features/settings/__tests__/{cr9_rules_editor.test.tsx, cr10_set_bar.test.tsx}`.

### Files
- **New:** `apps/desktop/src/features/settings/__tests__/cr11_picker.test.tsx` (C9–C13).
- **Edited:** `RuleConditions.tsx`; `SetBar.tsx` (the fields read's failure).
- **Earlier tests expected to change in behaviour:**
  - `cr9_rules_editor.test.tsx` `cr9_c3c…` (yes/no): choosing Folding saves `{folding, any_of, []}` and the value is two
    ticks, no "is yes"/"is no": replaced by CR11·C11(a) (delete it).
  - `cr9_c4a…`: the condition picker's options are "is", "at least", "at most", "between", "is any of" (was four); the rest
    of the row stands.
  - `cr9_c7b…` (stale option): "Hexagon" shows as a typed chip, not a checkbox "(no longer an option)": replaced by
    CR11·C10(c) (delete it).

Guide: `01_product.md` (the set conditions: every field, "is any of" everywhere, typed values); `02_architecture.md`
(`RuleConditions.tsx` per kind).

### Core mechanisms
None.

### Ordered tasks
1. **Tests per kind** (RE3 amended): `testsOf(kind)` = numbers → `['is', 'at_least', 'at_most', 'between', 'any_of']`;
   every other kind → `['any_of']`. A new condition starts with the first.
2. **Values for `any_of`:** ticks for choice/multi-choice (the field's choices) and boolean ("Yes" → `yes`, "No" → `no`);
   a typed box (not for boolean) adds a chip on Enter or blur; chips removable; for choices, a value not among the
   choices is a chip. For number kinds a chip is added only when it parses (dot or comma; saved with a dot), else the row
   shows "Not a number" and nothing is saved; dimension/weight show the unit's short name after the chips.
3. **Number fields** (is / at least / at most / between) accept a comma and save with a dot.
4. **A stored `yes`/`no`** condition shows as "is any of" with Yes / No ticked; the next tick saves `any_of`.
5. **Fields could not be read:** a failed `templateRuleFields` shows "Fields could not be read" in the open set's
   conditions; "+ condition" is disabled; stored rows still show their own property.
6. Tests; guide.

### Criteria (5 criteria, 11 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR11·C9(a) | the property picker (Vitest `cr11_picker.test.tsx`, Sets open) | press "+ condition"; open "Property of condition 2" | options exactly Title, Extensions, Shape, Width, Folding, Notes | RE3 (amended), 10G §12 A21 ("a text field and a built-in field") |
| CR11·C9(b) | the condition picker per kind | rows on Shape, Notes, Folding, Extensions (one stored condition each) | Shape, Notes and Folding: only "is any of"; Extensions: "is", "at least", "at most", "between", "is any of" | RE3, 10G §12 rule 5 |
| CR11·C10(a) | a choice with a typed value | Sets' condition Shape any_of `["Round"]`; in "Value of condition 1" type "Hexagon", Enter | one save `templateRuleConditionsSet(41, [{key: custom.table_shape, test: any_of, values: ["Round", "Hexagon"], unit: null}])`; Round, Square, Oval are checkboxes; the returned rule shows "Hexagon" as a chip with "Remove Hexagon" | RE3 (ticks and typed values), 10G A21 ("a choice field shows its options as ticks and accepts a typed value") |
| CR11·C10(b) | a text field | "+ condition"; choose Notes; type "chipped", Enter | first save `{custom.notes, any_of, [], null}`; second `{…, values: ["chipped"]}` | RE3, 10G §12 rule 5 |
| CR11·C10(c) | a value no longer among the choices | Shape any_of `["Round", "Hexagon"]` with `stale_values: ["Hexagon"]` | "Round" ticked; "Hexagon" a chip (no checkbox "Hexagon (no longer an option)"); "Remove Hexagon" saves `values: ["Round"]` | RE3 (amended: made-up and stale values are typed values) |
| CR11·C11(a) | a yes/no field | "+ condition"; choose Folding; tick "Yes" | first save `{custom.folding, any_of, [], null}`; second `{…, values: ["yes"]}`; no typed box in that row | RE3 (amended), 10G §12 rule 5 ("yes/no … loaded as ticks") |
| CR11·C11(b) | a stored yes/no condition | Folding `{test: yes, values: []}` | the condition picker shows "is any of" with "Yes" ticked; ticking "No" saves `{custom.folding, any_of, ["yes", "no"], null}` | RE3 (amended: older conditions shown as ticks) |
| CR11·C12(a) | a comma in a number field | Extensions `is ["2"]`; type "1,5" in "Value of condition 1", leave | one save `{custom.extensions, is, ["1.5"], null}`; no "Not a number" | RE3, 10G §12 rule 5, A21 ("'1,5' is saved as 1.5"), CR9 backlog |
| CR11·C12(b) | typed numbers for "is any of" | Extensions `any_of ["2"]`; type "abc", Enter; then "1,5", Enter | after "abc" no save and "Not a number" shown; after "1,5" one save `values: ["2", "1.5"]` | RE3 (amended) |
| CR11·C12(c) | between with a comma | Width `between`; "From" "120,5", "To" "140", leaving each | one save `{custom.width, between, ["120.5", "140"], "CENTIMETERS"}` | RE3, PR1 |
| CR11·C13(a) | fields not read | `templateRuleFields` rejects; Sets open with its stored Quantity condition | "Fields could not be read" shown in the conditions; "+ condition" disabled; condition 1's property picker shows "Quantity"; no `role="alert"` | RE3 (amended), 10G §12 rule 5 ("instead of being empty"), CR9 backlog |

### Delegated choices
- Whether the typed box sits after the ticks or under them; its placeholder ("Type a value").
- Whether "Not a number" clears when the box is emptied or at the next valid chip.

### Notes
- The editor sends what the service stores (dots); the service also reads a comma (RE1), so both paths agree.

### Unit test commands
`cd apps/desktop && npx vitest run src/features/settings` · `npm run typecheck`

## Unit 3 — Comparison storage and service (10G §12 rule 6; CP1–CP4)

**Unit id:** `CR11·U3` · **Rows:** CR11·C14–C17 · **Changes app files:** yes

### Goal
A comparison is stored per card per set (template, set or Original, shot) and points at a shot of another item type's
template (set or Original); it reads back with the compared shot as its set has it; it is removed in the same
transaction as anything it names; sessions and the phone never read it. The commands and TS wrappers exist for U4.

### Read first
- `crates/core/src/services/{template_rules.rs (present, rule_view), templates.rs (example paths)}`,
  `crates/core/src/mechanisms/template.rs` (`effective`, `sequences`, `entry_container`), `crates/core/src/ports/store.rs`.
- `crates/infra/src/sqlite/{ensure.rs, store.rs (template_delete :2334, template_container_remove :2386,
  template_rule_rows_delete :347, template_rule_save :1161)}`.
- `apps/desktop/src-tauri/src/commands/templates.rs`, `src-tauri/src/lib.rs`.

### Files
- **New:** `crates/core/src/services/template_comparisons.rs` (`TemplateComparisonsService`), its `mod` line;
  `crates/testkit/tests/suite/cr11_comparisons.rs` (C14–C17) and its `mod` line; `apps/desktop/src/services/templateComparisons.ts`.
- **Edited:** `crates/core/src/domain/template.rs` (`CardRef`, `ComparisonView`); `crates/core/src/ports/store.rs` (the
  comparison reads/writes); `crates/infra/src/sqlite/ensure.rs` (the table); `crates/infra/src/sqlite/store.rs` (reads,
  writes, CP3's deletions); `apps/desktop/src-tauri/src/commands/templates.rs` (three commands, `ComparisonDto`);
  `src-tauri/src/lib.rs`; `apps/desktop/src/services/bindings.ts` (regenerated).
- **Construction-only edits expected:** `p01_storage_identity.rs`'s exact table list gains `template_comparisons` with its
  columns.
- **Earlier tests expected to change in behaviour:** none.

Guide: `02_architecture.md` §Shooting templates (the comparison service, table and commands); `04_change_impact.md`
§Shooting templates ("deleting a template, a set, a type shot or an added shot ↔ the comparisons that name it (CP3)";
"a comparison is read only by the editor").

### Core mechanisms
None.

### Ordered tasks
1. **Table** (CP1) in `ensure_template_rule_tables` (`IF NOT EXISTS`).
2. **Service** (CP2): `comparisons`, `comparison_set` (replaces the card's comparison in that set), `comparison_remove`;
   validation; the view resolves the compared shot (the Original's container, or the set's shot with its effective
   presets, left-out ones included) and its example path; rows that do not resolve are skipped.
3. **Quiet removal** (CP3) in the four store sites, in their transactions.
4. **Commands** `template_comparisons_list`, `template_comparison_set`, `template_comparison_remove`; `ComparisonDto`;
   registration; bindings; TS wrappers.
5. Tests; guide.

### Criteria (4 criteria, 11 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR11·C14(a) | `TemplateComparisonsService` (suite `cr11_comparisons.rs`) | `table`, `r2`, `chair`; `comparison_set({table, None, B}, {chair, None, D3})` | one view: card `{table, None, B}`, other `{chair, None, D3}`, `other_item_type` "Dining chair", `other_set_name` "Original", `other_shot.presets` zoom 30, frame `{0, 50}`, `other_shot.example_path` = D3's `example_path` from `templates.get("Dining chair")` (non-empty) | CP2, 10G §12 rule 6 ("each with its own crop and presets") |
| CR11·C14(b) | one per card per set | then `comparison_set({table, None, B}, {chair, None, D2})` | one view, its other D2 | CP1 |
| CR11·C14(c) | in a set | then `comparison_set({table, r2, B}, {chair, rq, D3})` | two views in `(rule, container)` order: the Original's B → D2; r2's B → D3 with `other_set_name` "Quantity 7–12" and presets zoom 20, frame `{0, 50}` | CP1 ("remembered on that card (in that set)"), CP2 (the compared shot as its set has it) |
| CR11·C14(d) | refusals | `comparison_set({table, None, B}, {table, None, A})`; `comparison_set({table, r2, D3's id}, {chair, None, D1})` | `InvalidValue("compare with a shot of another item type")`; `NotFound("container")`; `comparisons(table)` unchanged by each | CP2 |
| CR11·C15(a) | persisted | after C14(c): `kill_and_restart` | `comparisons(table)` equals the two views before | CP1, 10G §12 A22 ("quit and reopen: still there") |
| CR11·C15(b) | an older database | `DROP TABLE template_comparisons`; `kill_and_restart` | the table exists again; `comparisons(table)` = `[]`; `templates.get("Table")` unchanged | CP1, ET5 (no numbered migration) |
| CR11·C16(a) | the compared template deleted | C14(c)'s two comparisons; `templates.delete(chair)` | `comparisons(table)` = `[]`; the table template unchanged | CP3, 10G §12 rule 6 (stated: removed quietly) |
| CR11·C16(b) | the compared set deleted | C14(c); `rule_delete(rq)` | only the Original's B → D2 remains | CP3 |
| CR11·C16(c) | the compared shot removed, and its id reused | Original's B → D3 (D3 has the chair's largest container id); `container_remove(D3)`; `container_add(chair, None)` → D4 (D4's id = D3's, asserted) | after the removal `comparisons(table)` = `[]`; after the add still `[]` | CP3 (rowid reuse never revives a comparison) |
| CR11·C16(d) | the card itself goes | comparisons on the Original's B, on r2's T (added shot) and on r2's A; `rule_shot_remove(T)`; then `rule_delete(r2)`; then `container_remove(B)` | after each step the comparison of the removed card is gone and the others stay; at the end `[]` | CP3 |
| CR11·C17(a) | a view only | a table item with Extensions 2 and its session; `view` and `phone` taken; then C14(c)'s comparisons set; `view`, `phone`, `templates.get("Dining chair")`, `rules(chair)` read again | each equals its value before the comparisons | CP4, 10G §12 rule 6 ("changes nothing in either template and is not shown in sessions or on the phone") |

### Delegated choices
- The exact port method shapes (CP2 fixes the service; one transaction per call).
- Whether the comparison view carries the compared shot's number (`final_no`) for the caption.

### Notes
- The compared shot is read live, by reference: a later edit of it (zoom, crop) shows in the comparison (§8 v7).

### Unit test commands
- `cargo test -p psm-testkit --test suite -- cr11_comparisons:: cr8_template_rules::`
- `cd apps/desktop && npm run build` (once), then `cargo test -p psm-desktop export_bindings`
- `cargo clippy -p psm-core -p psm-infra -p psm-testkit -p psm-desktop --all-targets -- -D warnings`

## Unit 4 — Compare on the card (10G §12 rule 6; CP5)

**Unit id:** `CR11·U4` · **Rows:** CR11·C18–C19 · **Changes app files:** yes

### Goal
On any shown card (not left out) a "Compare" button opens a dialog: item type (other types with a template) → set
(Original first) → shot (thumbnails). The chosen shot is saved and shown beside the card's own shot, same size, with its
own crop and presets, a caption and × to remove. The card shows the comparison of the open set only.

### Read first
- `apps/desktop/src/features/settings/{TemplatesSection.tsx (TemplateCard, TemplateCardBody), PresetPreview.tsx,
  TemplateExample.tsx, SetBar.tsx}`, `components/ui/dialog.tsx`.
- `master_plan_corrections.md` §5 **CP5**, §6 (v7).

### Files
- **New:** `apps/desktop/src/features/settings/ComparePicker.tsx` (`ComparePicker`);
  `apps/desktop/src/features/settings/__tests__/cr11_compare.test.tsx` (C18–C19).
- **Edited:** `TemplatesSection.tsx` (reads the comparisons with the template; `TemplateCard` + `comparison`,
  `onCompare`, `onUncompare`); `styles/globals.css` (`.template-card[data-comparing]`, two previews side by side, existing
  tokens).
- **Earlier tests expected to change in behaviour:** none (an unmocked comparisons read rejects quietly).

Guide: `01_product.md` (Compare on a card); `02_architecture.md` (`ComparePicker.tsx`, the card's compare area).

### Core mechanisms
None.

### Ordered tasks
1. **Read** `templateComparisonsList(template.id)` with the template; a rejection → no comparisons, no alert.
2. **Compare button** on each shown, non-left-out card ("Compare <title>") → `ComparePicker`: step "Item type" (from
   `listTemplates()`, the open type left out; none → "No other item type has a template yet."), step "Set"
   (`getTemplate(type)` + `templateRulesList(id)`: "Original", then each set by name), step "Shot" (thumbnails with
   `TemplateExample`, the number and the title: the Original's containers by `final_no`, a set's shots without left-out
   ones by `final_index`); "Back" between steps; choosing a shot → `templateComparisonSet(…)`, the returned list replaces
   the comparisons, the dialog closes.
3. **The view:** a card whose `(open set, container)` has a comparison shows `compare-own` (its `PresetPreview`, the crop
   drag unchanged) and `compare-other` (`PresetPreview` with the compared path and presets, no `onPosition`), the caption
   `compare-caption` "<item type> · <set name> · <shot title>" and × "Remove comparison" → `templateComparisonRemove`.
4. Tests; guide.

### Criteria (2 criteria, 7 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR11·C18(a) | the picker (Vitest `cr11_compare.test.tsx`, Armchairs Original) | press "Compare Side" (card B); press "Dining chair"; "Original"; the thumbnail "3 · Corner" | the type step offers "Dining chair" and "Table" only; the set step "Original", "Quantity 7–12"; the shot step three thumbnails in final order; then `templateComparisonSet(8, null, 2, 9, null, 203)` once and the dialog is closed | CP5, 10G §12 rule 6, A22 |
| CR11·C18(b) | a set of the other type | press "Compare Side"; "Dining chair"; "Quantity 7–12" (D2 left out in that set) | the shot step shows D1 and D3 only (by `final_index`); choosing D3 calls `templateComparisonSet(8, null, 2, 9, 51, 203)` | CP5 ("then one of its sets … then one of its shots") |
| CR11·C18(c) | no other type | `listTemplates` → `[{8, Armchairs, 3}]`; press "Compare Side" | "No other item type has a template yet."; no type button | CP5 |
| CR11·C19(a) | the comparison beside the own shot | `templateComparisonsList(8)` → `[{rule_id: null, container_id: 2, other_template_id: 9, other_item_type: "Dining chair", other_rule_id: null, other_set_name: "Original", other_shot: D3 (zoom 30, frame {0, 50}, example_path "/tmp/203.jpg")}]` | card B has `data-comparing`, `compare-own` and `compare-other`; `compare-other`'s `.preset-crop` style has `left` 0 % and `width` 70 % (each read as a number, within 0.01), and it has no `data-movable`; its image `src` "asset:/tmp/203.jpg"; `compare-caption` "Dining chair · Original · Corner"; cards A and C have no `compare-other` | CP5, 10G §12 rule 6 ("beside … the same size, each with its own crop and presets") |
| CR11·C19(b) | × | (a); press "Remove comparison" (`templateComparisonRemove` → `[]`) | `templateComparisonRemove(8, null, 2)` once; card B has no `compare-other` | CP5, 10G A22 ("× removes it") |
| CR11·C19(c) | per set | (a) plus `{rule_id: 41, container_id: 1, …D1}` | on the Original only B shows a comparison; opening Sets shows it only on A | CP1, CP5 ("on that card (in that set)") |
| CR11·C19(d) | a failed read | `templateComparisonsList` rejects | no element with `role="alert"`; the cards show no comparison and each shown card has "Compare <title>" | CP5 (a view aid never blocks the editor) |

### Delegated choices
- The dialog's layout (one dialog with steps, or three panels); thumbnails' size (existing `TemplateExample` style).
- Whether a card with a comparison spans two grid columns or shrinks its two pictures (the same size as each other).

### Notes
- The other preview is a plain `PresetPreview` without `onPosition`, so its crop cannot be dragged (10G §12 non-goal:
  no editing of the compared template).

### Unit test commands
`cd apps/desktop && npx vitest run src/features/settings` · `npm run typecheck`

## Guide files (flow §7A)
- `01_product.md`: the Shooting template row (every field and "is any of" in set conditions; Compare on a card).
- `02_architecture.md` §Shooting templates: PR1/PR3 per kind, built-in values (the title from the item), the comparison
  table, service, commands, `ComparePicker.tsx`.
- `04_change_impact.md` §Shooting templates: a new attribute kind ↔ PR1/PR3 and the picker; form fields ↔ set conditions
  (offered, `unavailable`); deleting a template, set, type shot or added shot ↔ comparisons (CP3).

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
- `cargo test -p psm-core --lib mechanisms::property_rules::`
- `cargo test -p psm-testkit --test suite -- cr11_all_fields:: cr11_comparisons::`
- `cd apps/desktop && npx vitest run src/features/settings` · `npm run typecheck`

Only B1–B4 block. Also check, by reading:
- **One rule per kind.** `holds` for `any_of` follows the PR3 table; no kind falls back to a guess.
- **Built-in values.** The title comes from `items.title`; every other built-in key from its row (PR2).
- **Quiet removal.** Every store site that deletes a template, rule, type container or added shot deletes the comparisons
  naming it in the same transaction; nothing outside the editor reads `template_comparisons`.
- **Tests.** The changed earlier tests are exactly those listed (with their clause), plus construction-only ones.

Notes go to `docs/implementation/backlog_corrections/CR11_all_fields_and_comparison.md`.

## Manual try-out (the narrative is built from this; book 10G A21, A22)
The orchestrator builds the app from this branch for the work Mac (camera helper with `--sdk`). Start from your real
**Armchairs** template and its set **"Sets"**.
1. **A21.** Settings → Shooting templates → Armchairs → open "Sets" in the set bar → **+ condition**. The property list
   now has every field of the Armchairs form, the built-in ones too (Title, Tags, Restoration done …), but no photo
   list. Pick a choice field: its options are ticks, and you can type a value that is not an option (it becomes a chip).
   Pick a number field and type **1,5**: it is saved as 1.5. A yes/no field shows **Yes** and **No** to tick.
2. If the shop's fields cannot be read (no shop connected), the conditions say **Fields could not be read**.
3. **A22.** On the Armchairs Original, shot 2, press **Compare** → **Dining chair** → **Original** → shot 3. The two shots
   show side by side, the same size, each with its own crop. Adjust shot 2's zoom and crop to match. Quit and reopen the
   app: the comparison is still there. Press × on it: it goes. Open Dining chair: its template is unchanged.
4. In "Sets", compare a shot with a dining-chair set's shot: it shows only while "Sets" is open.
5. Delete the dining-chair shot you compared with: the comparison disappears without a message.
6. Note the clock time of anything that looks wrong, and bring back that day's log file:
   `~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log`.

## Review log

### 2026-11-30 — implement r1 (Claude Opus 5.5, launched as `codex` actor per the runner)
**Built.** U1: `property_rules` PR v7 (every kind but `media_list` comparable; `any_of` with one rule per kind; numbers
keep the four tests; `number_text`); `properties` reads `product.title` from `items.title`; `rule_fields` = every form
field but photo lists; `condition_of` RE1 v7 (made-up values stored, texts trimmed/deduplicated by `name_key`, comma
decimals, "not yes or no"). U2: `RuleConditions.tsx` RE3 v7 (tests per kind, ticks + typed chips, Yes/No ticks, stored
`yes`/`no` shown as a tick, comma decimals, "Not a number", "Fields could not be read" from `SetBar.tsx`). U3: table
`template_comparisons`, `TemplateComparisonsService`, CP3's deletions in the four store sites, three commands,
`ComparisonDto`, bindings, `services/templateComparisons.ts`. U4: `ComparePicker.tsx`, the card's Compare button,
`compare-own` / `compare-other` / caption / ×, CSS.
**Assumptions.** (1) `number_text` lives in `property_rules.rs` (one function; the editor's `numberText` mirrors it). (2)
A comparison's `other_set_name` is the set's `name`, else its stored `auto_name` ("New set" for an empty/"New rule" one):
the service's constructor (§4.12) has no integration, so readiness is not re-derived. (3) `ComparisonView.other_shot.final_no`
is the shot's number in its set (0 when left out); the picker labels set shots with it. (4) A typed choice value equal to
an option (case-insensitive) ticks the option; "Not a number" clears at the next valid chip or when the box is emptied;
the typed box sits after the ticks, placeholder "Type a value". (5) A card with a comparison spans two grid columns.
(6) The comparison write's failure shows the section's alert (as other writes); only the read is quiet.
**Deviations.** `p01_storage_identity.rs` gained the `template_comparisons` entry (construction-only, §3 as named).
No other file outside the declared perimeter.


### 2026-11-30 — review r1 (Opus 5.5) — APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED; checkpoints `1d6cdc84`, `b4f059cf`, `096261b5`, `4d8d13ba` (+ close `7db2061a`) exist.
**Perimeter.** `git diff --stat 1d6cdc84^ 7db2061a` = the handoff's declared files per unit plus the close's plan and
handoff, nothing extra or missing. The one file outside the units' named lists, `p01_storage_identity.rs`, is the
construction-only table entry the plan names. HEAD (`4b00c69c`) differs from `7db2061a` only by the review prompt, so
the implementer's closing-gate stamp stands (workspace 3051, clippy, fmt, sidecar stub, typecheck, npm test 196/1433).
**Checks (once each, Review mode):** `cargo test -p psm-core --lib mechanisms::property_rules::` 44 passed;
`cargo test -p psm-testkit --test suite -- cr11_all_fields:: cr11_comparisons::` 19 passed; `npx vitest run
src/features/settings` 35 files / 203 passed; `npm run typecheck` clean.
**Verified correct (by reading).**
- *One rule per kind (PR1/PR3/PR4 v7).* `comparable` = `kind != MediaList`. `fits`: MediaList none, Boolean
  {any_of, yes, no}, numbers the five tests, every other kind {any_of}. `holds_any_of` has one arm per kind as the PR3
  table says: the string kinds by `name_key`, multi-choice/tags one element, reference the JSON string else
  `canonical_json`, boolean yes/no, money the amount by rationals with the currency ignored, numbers through
  `holds_number` as `is` with the unit rule. The fallback `_ => false` is reachable only for MediaList, which never
  passes `fits`. `complete` marks an empty `any_of`, a boolean value other than yes/no, a non-canonical number or
  amount, and a measurement without a unit `Incomplete`. C1(b) checks the full 18 × 7 table.
- *Built-in values (PR2 v7).* `properties` takes `product.title` from `items.title` (trimmed, non-empty, a JSON string)
  and skips its row. Every other key reads its row as before (valid, live, not suggested). An AI title becomes
  `items.title` only on accept (`title_follows`), so an unaccepted one never chooses a set. `rule_fields` drops only
  `!comparable`. C5(a) uses two items whose only difference is the title. C6(a) gives the exact key list.
- *RE1 v7.* `condition_of` no longer checks options. Booleans: `any_of` values must be yes/no ("not yes or no").
  Numbers and money go through `number_text` (one comma = the decimal sign) or are refused "not a number". Every other
  kind is trimmed, empties dropped and repeats removed by `name_key`. The fits/key/unit refusals are unchanged. C7(c)
  checks each refusal leaves `rules(t)` unchanged.
- *Picker (RE3 v7).* `testsOf` puts numbers' five tests first with "is", and every other kind gets `any_of`. A stored
  `yes`/`no` shows as `any_of` with that tick, and the next tick saves `any_of`. Choice options are ticks and other values
  are chips. Typed number chips are added only when `numberText` parses them, otherwise "Not a number" and no save.
  Number fields save with a dot. A failed `templateRuleFields` shows "Fields could not be read" and disables
  "+ condition", while stored rows keep their own property (the `!field` fallback).
- *Quiet removal (CP3).* All four sites delete in their own transaction: `template_delete` (either side),
  `template_rule_rows_delete` (either rule column), `template_rules_forget_container` called from
  `template_container_remove` (container + template, either side), and `template_rule_save` (the dropped added-shot
  ids, either side). Added-shot ids start at 2^40 (ET3), so the id-only match in `template_rule_save` cannot hit a type
  container. C16(c) proves the reused rowid case, because the revived row *would* resolve.
- *A view only (CP4).* `template_comparisons` is read only by the store's three methods, `TemplateComparisonsService`
  and the three commands. Sessions, placement, the phone and the Template window have no path to it. C17(a) compares
  view, phone, the other template and its rules before and after.
- *Service (CP2).* `resolve` checks the card and the compared shot are each a shot of their own set, else
  NotFound("template" | "rule" | "container"). Comparing with the card's own template is refused with InvalidValue.
  The view resolves a set's shot from `effective`, falling back to `entry_container` (left-out included, final_no 0),
  presents `example_path` from the template folder, and skips rows that do not resolve. Writes never touch either
  template.
- *Editor (CP5).* Compare is shown only on non-left-out cards. The picker leaves out the open type, lists the Original
  then the sets, shows the Original's shots by `final_no` and a set's by `final_index` without left-out shots, saves
  through `templateComparisonSet`, and closes. The comparison is found by `(selectedRule, container)`. `compare-other`
  is a `PresetPreview` without `onPosition`. A failed read gives `[]` with no alert. Commands are thin (H8).
- *Earlier tests.* Exactly the listed changes: `cr8_c5d` lost its third case, `cr8_c11a` lost four cases, `cr8_c15c`,
  `cr9_c3c` and `cr9_c7b` were deleted, and `cr9_c4a` gained "is any of". Plus the construction-only
  `p01_storage_identity` entry.
- *H1–H8.* No external write and no RAW, pixel or app-automation path. Comparisons are editor-only and add no
  Shopify concept to core (H7). Commands only map DTOs (H8). No secrets, and no live service in tests.
**Assumptions.** None contradicts 10G §12 or the PR/RE/CP contracts. The set name read from the stored name (not
re-derived) and the double-width card are reported to the owner in the narrative.
**Findings.** None blocking.
**Notes** (`backlog_corrections/CR11_all_fields_and_comparison.md`): money's typed value is not checked in the editor;
the editor and the service remove repeats by different rules; C16(b) is also satisfied by the read-time filter
(harmless, AUTOINCREMENT); "the same size" is about 12 px off by CSS padding (owner try-out); the prompt and the plan
name different backlog files.
