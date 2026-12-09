---
phase: CR34_lengths_in_cm
title: Lengths are decimal fields in centimetres; extensions are a list — the shop's list.number_decimal becomes the editable core type decimal_list (type map both ways, canonical form, per-entry minimum, any-entry number conditions, publish round trip); a decimal or decimal-list field in a Dimensions guide is a length in cm (drawn without a unit lookup, cm beside its input); a guide dimension's field can be changed keeping its lines without a redraw; a list dimension is drawn by one repeated-parts line (part name, side, one segment per entry on one row, optional total, ends from the spots call, Place points per part); the form and the phone edit the list; research converts a guide length to cm; the writer states lengths with cm; AI never fills a list
difficulty: high
projection: no
depends_on: [CR33_published_not_drawn]
blocked_on: none
---
# CR34 — Lengths in centimetres; extensions are a list (changelog E17; book `08D` §19 rules 1–5)

**Tracker:** APPROVED (2026-12-09, opus: review r1, APPROVED_WITH_NOTES; U1–U6 d98fc80c…205b3c6d + close 447b2d3e match the declared files; Review mode green (engine cr34_ 32, suite 20, core mechanisms 275, type_map 11, vitest 165 files / 1199); LC1–LC9 verified by reading, all 94 rows' tests can fail; CR33 `may_queue` holds; no blocking item; notes in `backlog_corrections/CR34_lengths_in_cm.md`; handoff `handoffs/reviewer/handoff_CR34_lengths_in_cm_review_r1.md`)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
`master_plan_corrections.md` §5 **LC** (LC1–LC9): (U1) the core type `decimal_list` end to end in the core and the shop
(LC1, LC2); (U2) a decimal or decimal-list field in a guide is a length in cm: the guide's fields, the guide length mark,
the number on a line, and changing a dimension's field without a redraw (LC3, LC4, LC5); (U3) the `parts` rule in the
engine and the illustrator: spec, spots question, placement, card texts, points, redraws (LC6, LC7); (U4) the parts
screens: line editor, Place points, the strip's captions (LC7 (e), LC8 (b)–(c)); (U5) the form, the phone and the AI
filters (LC8 (d)–(i)); (U6) research and the writer, and the guide (LC9).
**Not here:** other list number types (`list.number_integer`, `list.dimension` stay `reference`); a minimum on single
decimals (`number_decimal` keeps `validations {}`); inches on the drawing; a measuring-tape reading (10I, parked); a new
shooting-template shot (the owner adds the extended-table shot in Settings, book §19 rule 4 last paragraph); the old
`custom.*_dimension` values (the owner moved them in the shop); any change to what Dimension fields do today; a numbered
migration (none is needed: §8 v20).

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 6 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR34·C<n>(<row>)`. Tests are named after their row (`cr34_c1a_<slug>`, Rust and TypeScript alike).
- **Open details:** book `08D` §19 (rules 1–5 and its last paragraph), §5.1, §5.3, §5.4, §6 step 5, §7.1, §7.2, MC-DI1,
  MC-DI2, MC-DI4; `05A` MC-9 (row `decimal_list`); `07A` type map (row `list.number_decimal`) and M20; `10G` §11, §14
  (conditions); `08B` MC-A2, MC-A4; `master_plan_corrections.md` §5 **LC**, §4.29, §6 v20, §8 v20; `master_plan_illustrator.md`
  §5 DI1, DI2, DI4, DI5.7, GS, PP (as amended by the v20 notes); then the smallest option. Record each under
  **Assumptions** in the Review log.
- §3's Perimeter rule applies. Existing suites stay green unchanged, except these declared re-derivations:
  `cr11_c1b_the_tests_each_kind_offers` (`crates/core/src/mechanisms/property_rules.rs`: its exhaustive table gains the
  `DecimalList` row, LC2 (a)); the `DrawnLine { … }` literals of the engine tests (`crates/illustrate/tests/engine/
  id1_render.rs`, `ic1_look.rs`) and of `crates/research/src/illustrator/place.rs` gain `group: None, total: false`
  (LC6 (g), mechanical); the `illustration_points_set` / `illustration_points_reset` callers in tests gain the `part`
  argument `None` (LC7 (a), mechanical); the IC4 Place points vitest mock of `illustrationPointsSet` gains the part
  argument. Any other re-derived test is named in the handoff.
- **CR32's plan check judges every new statement** (`cr32_query_plans`): `guide_length_keys` reads
  `dimension_guide_dimensions`, `dimension_guide_set_dimensions` and `attribute_definitions` (all `SETTLED`); LC4 (e)'s
  snapshot rewrite reads `illustrations` by `view_id` (index `illustrations_view`) and `attribute_values` by `(item_id,
  key)`. A finding is fixed by §4.27's naming rule, never by allowing it.
- **CR33 holds:** every new automatic `queue_illustrate` path (LC7 (c)) passes `may_queue` (auto **and** not published);
  `grep -rn "queue_illustrate" crates/research/src` must still show only person actions, `scan_session`, `redraw_lines`
  and the new `redraw_values` path.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR34_lengths_in_cm.md`.
- **Implementer:** the runner default (Codex; Claude Opus when Codex is out). The plan sets no `implementer:` key.
- **Never in the suite:** the network, Capture One, the shop, a real model. The fakes of the research harness
  (`crates/research/tests/engine/harness.rs`, `id2_runs.rs`'s `Ill`, the stubbed style / check / spots answers as
  `seat_answer` stubs them), `TestApp::with_research`, and the fake HTTP of `p12_shopify_adapter.rs`.
- **The shop's shapes (rule 17), grounded:** read from the owner's shop on 2026-12-09 by the orchestrator (read-only
  Admin API; the planning prompt): `measurements.extensions` type `list.number_decimal`, validations
  `[{"name":"min","value":"0.0"}]`, access `{"admin":"PUBLIC_READ_WRITE"}`, a value `["25.0","25.0","25.0"]` (a JSON array
  of decimal strings with a trailing `.0`); `measurements.width` etc. type `number_decimal`, the same `min`. Fixtures use
  exactly these. What the shop stores after a write of `["25","25"]` was not observed; LC1 (g) makes the comparison
  independent of it, and the try-out's step 7 publishes one test product (a refusal is loud: `metafieldsSet` userErrors
  fail the step naming the key).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | `decimal_list`: core type, type map, canonical form, writability, publish compare, conditions, no defaults (LC1, LC2) | 6 | 24 | yes (Rust: core, integrations; bindings) |
| U2 | Lengths in cm: the guide's fields, the guide length mark, the decimal's number, changing a dimension's field (LC3–LC5) | 6 | 17 | yes (Rust: core, infra, research; desktop commands; Settings) |
| U3 | The `parts` rule: spec, spots question, placement, card texts, points, redraws (LC6, LC7 (a)–(d)) | 6 | 22 | yes (Rust: core, engine, research; desktop commands) |
| U4 | The parts screens: line editor, Place points, the strip's captions (LC7 (b), (e), LC8 (b)–(c)) | 3 | 7 | yes (Rust research API, desktop; vitest) |
| U5 | The form, the phone and the AI filters (LC8 (d)–(i)) | 4 | 14 | yes (desktop, phone, one Rust mapping) |
| U6 | Research and the writer (LC9); the guide | 3 | 10 | yes (Rust research; guide files) |
| **Total** | | **28** | **94** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §5 **LC**, §4.29, §6 v20, §8 v20, the v20 notes; §5 **PD** (CR33: `may_queue`); §3
  (Perimeter rule, Row ids, Data).
- `master_plan_illustrator.md` §5 DI1, DI2, DI4, DI5.7, GS.7, LS.7, PP; §4.3, §4.6.
- Book `08D` §19, §5.1, §5.3, §5.4, §7.1, §7.2, MC-DI1, MC-DI2, MC-DI4; `05A` MC-9; `07A` type map, M20; `08B` MC-A2,
  MC-A4; `10G` §11, §14.
- Code (U1): `crates/core/src/domain/attribute.rs` (`CoreType`, `ALL`), `crates/core/src/mechanisms/{values.rs,
  sameness.rs, attribute_write.rs, property_rules.rs}`, `crates/core/src/services/{attributes.rs (takes_no_default),
  template_rules.rs, property_rules.rs}`, `crates/integrations/src/commerce/shopify/{type_map.rs, adapter.rs
  (core_definition ~638)}`, `crates/research/src/rules/value_map.rs` (`map_output`), and every other match
  `grep -rn "CoreType::" crates apps` finds.
- Code (U2): `crates/core/src/domain/dimension_guide.rs`, `crates/core/src/services/dimension_guide.rs`,
  `crates/infra/src/sqlite/guide.rs` (`fields`, `replace`), `crates/research/src/illustrator/place.rs` (`values_now`,
  `label_for`, `drawn_lines`), `crates/illustrate/src/label.rs` (`cm_label`), `apps/desktop/src-tauri/src/commands/
  dimension_guide.rs`, `apps/desktop/src/features/settings/DimensionsSection.tsx`.
- Code (U3–U4): `crates/illustrate/src/{lines.rs, spots.rs, layer.rs, ports.rs}`, `crates/research/src/illustrator/
  {place.rs, run.rs (spots ~483, result ~725), actions.rs (redraw_lines, redraw_values, replace_points,
  illustration_points_set), trigger.rs (scan_session), api.rs (PlaceLine, PlaceView)}`, `apps/desktop/src/features/
  settings/DimensionLineEditor.tsx`, `apps/desktop/src/features/workspace/{PlacePoints.tsx, DimensionCard.tsx}`.
- Code (U5): `apps/desktop/src/features/form/{kinds.ts, MetafieldInput.tsx, CustomizeMode.tsx, inputs/}`,
  `features/search/SearchWindow.tsx` (`NOT_FILLABLE`), `features/settings/{ResearchSection.tsx, WriterSection.tsx,
  RuleConditions.tsx}`, `features/sessions/SessionProperties.tsx`, `apps/desktop/src/phone/components/StartStep.tsx`,
  `crates/integrations/src/session_actions.rs` (`kind_of`).
- Code (U6): `crates/research/src/rules/{confidence.rs (field_class), value_map.rs (measurement, factor)}`,
  `crates/research/src/adapters/openai/schema.rs` (`value_schema`), `crates/research/src/stages.rs` (`descriptor`,
  `display`), `crates/research/src/writer/input.rs` (`writer_input`).
- Tests to copy from: `crates/integrations/src/commerce/shopify/type_map.rs` tests (`mc13_*`, `cr2_c9*`);
  `crates/core/src/mechanisms/values.rs` tests (`mc9_*`); `property_rules.rs` tests (`cr11_*`, NC); `crates/testkit/
  tests/suite/p12_shopify_adapter.rs` (the schema refresh through fake HTTP); `illustrator/id2_guide.rs` (`id2_c2b`),
  `illustrator/ic2_sets.rs` (`fx()`, `guide()`, `spots_line_on_side`); `crates/research/tests/engine/{id2_runs.rs (Ill,
  seat_answer), id2_after.rs (put, value_event, snapshot, lengths), cr33_published.rs (published fixture, logged)}`;
  `apps/desktop/src/features/workspace/__tests__` (IC4 Place points), `features/settings/__tests__` (guide section),
  `features/form/__tests__`, `apps/desktop/src/phone/__tests__/helpers.ts`.

## What planning found (verified in code on this branch, 2026-12-09)
- **The core type is free text.** `attribute_definitions.core_type TEXT NOT NULL` (`002_domain.sql:81`), read with
  `CoreType::parse` (`crates/infra/src/sqlite/store.rs` ~2386): a new variant needs no schema change. `CoreType::ALL` is
  `[CoreType; 18]`; the desktop's definition DTO doc says "one of the 18 core types" (`bindings.ts` ~1338), so the
  bindings are regenerated in U1. TS reads `core_type: string`: no TS type changes in U1.
- **Today `list.number_decimal` → `Reference`** (`type_map.rs` ~110 `_ => CoreType::Reference`), so the extensions are
  shown, never edited or sent; `from_platform_string` / `to_platform_string` already treat `Tags | MultiChoice |
  MediaList` as JSON arrays (~231, ~285): `DecimalList` joins that arm on the way out and gets its own on the way in
  (numbers → text, LC1 (d)). `core_definition` (~661) gives `number_decimal` `validations {}`; Shopify's `min` never
  reaches the core today.
- **Clearing a list today** (`useFormState.ts` ~14: "Emptying a field clears it instead of storing ''") clears the local
  value; `write_set` (`attribute_write.rs`) skips a key with no local value, so the shop keeps its list (M20). LC1 (h)
  keeps exactly that.
- **Conditions:** `fits` (~56) gives non-numeric kinds `any_of` only; `holds_any_of`'s `T::Reference` arm compared the
  list's canonical JSON as text. `number()` (~205) is per scalar: LC2 applies it per entry.
- **The guide takes Dimension fields only:** `guide::fields` (`crates/infra/src/sqlite/guide.rs` ~106: `WHERE
  core_type='dimension'` and `unit_lengths_dmm` present). Every add path checks `self.fields()` (`dimension_add` ~510,
  `set_dimension_add` ~231, `replace` ~847). `id2_c2b_only_declared_dimension_fields_are_eligible` keeps `custom.width`
  (dimension), `custom.volume` (dimension without unit lengths), `custom.designer` (text): it stays green.
- **The "one dimension per view" rule** lives in `line_add` (`DimensionAlreadyInView`), `line_set` (updates the existing
  line of that dimension), `replace` (`seen_lines`) and the table `dimension_guide_lines UNIQUE(view_id, dimension_id)`
  (`ensure.rs` ~108). Lines, set lines (`dimension_guide_set_lines.dimension_id`) and set changes (`target_id`) all key by
  the dimension's **id**, never its field: a field change that keeps the id keeps every line. There is no command to
  change `attribute_key` today (`dimension_update` sets label, hint, required only); `guide::replace` re-inserts the
  dimension rows with their ids, so an Original change is a `mutate` that edits `attribute_key`.
- **A decimal draws no line today:** `place::values_now` (~258) keeps only `{value, unit}` objects; `label_for` (~315)
  needs `value` and `unit`. `drawn_lines` skips `NoValue`.
- **Why a field change would redraw without LC4 (e):** `redraw_values` (`actions.rs` ~289) compares the view's shown
  values (keyed by **field key**) with the stored `values_snapshot`; after a key change they differ, and `scan_session`
  runs it for every session on a service's first turn (CR33 "What planning found"), so every delivered drawing would be
  recomposed at the next start-up and every published one would gain "Dimension drawing redrawn". LC4 (e) rewrites the
  snapshots' key in the field change's transaction instead.
- **The engine places one segment per line:** `lines::place` → `Placement::Placed(Ends {a, b})`; `layer::stacked_rows`
  moves any two drawn lines sharing a side and row apart (LS.7), so segments drawn as separate lines would stack outward:
  LC6 (g)'s `group` keeps them on one row.
- **The spots call** (`run.rs` ~483 `spots(png, names)`; one call per drawing; no names → no call, committed `{"answers":
  []}`; the answer is read as `output["answers"]`); schema and prompt in `crates/illustrate/src/ports.rs`
  (`SPOTS_INSTRUCTION`, `spots_input_text`, `spots_schema`). The OpenAI adapter checks a real answer against the schema
  (`adapters/openai/adapter.rs` ~208); the harness's fake model does not, so recorded answers without `parts` keep
  working when the parse defaults it (LC6 (d)). `id2_c9b_spots_request_one_drawing_and_schema` compares the sent schema
  with `spots_schema()` itself (follows the change).
- **Human points** are `HashMap<String, NormEnds>` keyed by the line id as text (`place::human_points`); Place points'
  `PlaceLine` has one entry per line (`api.rs` ~70); the command is `illustration_points_set(id, line_id, a, b)`.
- **The phone edits decimals today** (`StartStep.tsx`: `TYPED = ['integer','decimal','text']`, kinds from
  `session_actions::kind_of`, others read-only with "Change this on the Mac"): LC8 (i) gives it a list editor.
- **Research:** `field_class` → `Measured` for `Dimension | Weight` only (`confidence.rs` ~61); `value_schema` gives
  `decimal` a bare number (`schema.rs` ~65); `map_output`'s `T::Decimal` takes a bare number (`value_map.rs` ~255) and
  `measurement` converts by MC-A2's factors in tenths, half-even (~150). The form snapshot is `form_get`'s definitions
  (`service.rs` ~85), so LC3 (c)'s mark reaches research and the writer without a new read.
- **The writer's facts** are `display(&value)` (`stages.rs` ~432: arrays joined ", ").

## Unit 1 — The `decimal_list` type

**Unit id:** `CR34·U1` · **Rows:** CR34·C1–C6 · **Changes app files:** yes

### Goal
LC1 and LC2: `CoreType::DecimalList` (`decimal_list`) end to end: the type map both ways, the definition's `min`/`max`,
the canonical form, writability, `write_set`'s comparison, the condition tests, no default or saved value, every
exhaustive match, the bindings.

### Files
New: `crates/testkit/tests/suite/cr34_decimal_list.rs` (and its `mod` line in `crates/testkit/tests/suite/main.rs`).
Edited: `crates/core/src/domain/attribute.rs`, `crates/core/src/mechanisms/{values.rs, sameness.rs, attribute_write.rs
(tests), property_rules.rs}`, `crates/core/src/services/{attributes.rs, template_rules.rs, property_rules.rs}` (where a
match needs the variant), `crates/integrations/src/commerce/shopify/{type_map.rs, adapter.rs}`,
`crates/research/src/rules/value_map.rs` (the fail arm), every other file whose exhaustive `match` on `CoreType` needs
the arm, `apps/desktop/src-tauri/src/commands/*.rs` (the "18 core types" doc → 19), `apps/desktop/src/services/
bindings.ts` (regenerated).

### Core mechanisms
`type_map::{to_core, from_platform_string, to_platform_string}` (C1), `values::canonicalize` (C2),
`attribute_write::write_set` (C4), `property_rules::{fits, holds}` (C5): input → output on the real functions, in each
module's test block.

### Ordered tasks
1. Core: `CoreType::DecimalList`, `as_str` `"decimal_list"`, appended to `ALL` (19). `canonicalize`'s arm (LC1 (e)) with
   the `min`/`max` reads from `definition.validations` (canonical decimal strings); `sameness` (LC1 (j));
   `takes_no_default` (LC1 (i)); `property_rules` (LC2 (a), (b)); `template_rules.rs` treats it as a number kind without
   a unit (LC2 (c)); every other exhaustive match (`grep -rn "CoreType::" crates apps`), each arm the smallest LC-consistent
   behaviour (research: fail, LC1 (k); writer layout: visible; publish partition: an attribute).
2. Shopify: `to_core` row; `from_platform_string` (LC1 (d)); `to_platform_string` (LC1 (f)); `core_definition` gives
   `list.number_decimal` `validations` `{"min", "max"}` (LC1 (c)).
3. Desktop: the doc comments; `cd apps/desktop && npm run build` once, then `cargo test -p psm-desktop export_bindings`.
4. Tests (C1–C6); `cr11_c1b` re-derived.

### Criteria (6 criteria, 24 rows)
Fixtures (rule 17, "How to work this plan"): the extensions definition `{namespace: "measurements", key: "extensions",
name: "Extensions", type: {name: "list.number_decimal"}, validations: [{"name":"min","value":"0.0"}], access:
{"admin":"PUBLIC_READ_WRITE"}}`; the width definition the same with `key: "width"`, `name: "Width"`, `type: {name:
"number_decimal"}`. A core `Definition` for C2/C4/C5 = `core_type: DecimalList, validations: {"min": "0"}`.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR34·C1(a) | `to_core` | `("list.number_decimal", [{"name":"min","value":"0.0"}], {"admin":"PUBLIC_READ_WRITE"})` | `(CoreType::DecimalList, true)` | LC1 (b), 07A type map, 08D §19 rule 3 |
| CR34·C1(b) | `to_core`, access | the same with `{"admin":"MERCHANT_READ_WRITE"}` | `(CoreType::DecimalList, false)` | LC1 (b) (writable when access permits) |
| CR34·C1(c) | `to_core`, other lists | `"list.number_integer"` and `"list.dimension"`, `PUBLIC_READ_WRITE` | each `(CoreType::Reference, false)` | LC1 (b), 08D §19 rule 3 ("Other list number types … stay reference") |
| CR34·C1(d) | `from_platform_string(DecimalList, "list.number_decimal", s)` | `s` = `["25.0","25.0","25.0"]`; `[25.5,30]`; `oops` | `["25.0","25.0","25.0"]`; `["25.5","30"]`; `{"verbatim":"oops"}` | LC1 (d) |
| CR34·C1(e) | `to_platform_string(DecimalList, v)` | `v` = `["25","25"]` | the string `["25","25"]` | LC1 (f), 07A ("JSON array of decimal strings, in order, duplicates kept") |
| CR34·C2(a) | `canonicalize` | `["25.0","25.0","50.50"]` | `["25","25","50.5"]` | LC1 (e), 05A MC-9 (order kept, duplicates kept) |
| CR34·C2(b) | `canonicalize`, empty | `[]` | `[]` | LC1 (e), (h) |
| CR34·C2(c) | `canonicalize`, the minimum | `["0"]`; `["-0.5"]`; and with `validations {"min":"0","max":"300"}` `["300.5"]` | `["0"]`; `Invalid`; `Invalid` | LC1 (e) (inclusive bounds), 08D §19 rule 3 ("The shop's minimum is checked per entry") |
| CR34·C2(d) | `canonicalize`, not a decimal string | `["12,5"]`; `[12.5]`; `"25"` | each `Invalid` | LC1 (e) (the form converts the comma, the core never does) |
| CR34·C2(e) | round trip (M20) | `from_platform_string(…, "[\"25.0\",\"25.0\"]")` → `canonicalize` → `to_platform_string` → `from_platform_string` → `canonicalize` | the first canonical form is `["25","25"]`; the string sent is `["25","25"]`; the second canonical form equals the first | LC1 (g), 07A M20 |
| CR34·C3(a) | the schema refresh (Shopify adapter, fake HTTP as `p12_shopify_adapter` drives it) | a definitions page holding the extensions definition | the stored definition `measurements.extensions`: `core_type` `decimal_list`, `writable` true, `validations` `{"min":"0"}`, group `details` | LC1 (b), (c) |
| CR34·C3(b) | the same refresh | the width definition on the same page | `measurements.width`: `core_type` `decimal`, `writable` true, `validations` `{}` (unchanged) | LC1 (c) ("`number_decimal` keeps `{}`") |
| CR34·C4(a) | `write_set` | frozen `{extensions: ["50","50"]}`, remote `[(extensions, ["42.0","42.0"])]` | `[(measurements.extensions, ["50","50"])]` | LC1 (g), M20 |
| CR34·C4(b) | `write_set`, equal but written differently | frozen `["50","50"]`, remote `["50.0","50.0"]` | `[]` | LC1 (g), M20 ("only keys whose confirmed local value differs") |
| CR34·C4(c) | `write_set`, no local value | frozen without the key, remote `["42.0"]` | `[]` (the shop's list is never cleared) | LC1 (h), M20, 08D §19 rule 3 ("the way clearing a tags field does today") |
| CR34·C5(a) | `fits(DecimalList, t)` for every `TestKind` | — | true exactly for `any_of`, `is`, `at_least`, `at_most`, `between`, `greater_than`, `less_than` | LC2 (a), 10G §14 |
| CR34·C5(b) | `holds` | `greater_than ["45"]` on `["42","50"]` | true | LC2 (b) ("any entry") |
| CR34·C5(c) | `holds` | `greater_than ["45"]` on `["42","45"]` | false | LC2 (b) |
| CR34·C5(d) | `holds`, nothing | `greater_than ["0"]` on `[]`; on no value | false; false | LC2 (b), 08D §19 rule 3 ("a field with no entries passes none") |
| CR34·C5(e) | `holds`, `any_of` as numbers | `any_of ["50.0"]` on `["42","50"]`; `any_of ["5"]` on `["42","50"]` | true; false | LC2 (b) ("never compared as text") |
| CR34·C5(f) | a set's condition at the service | a Tables template set whose condition is Extensions `greater_than ["45"]` (saved through the rule service, as `cr8_template_rules` saves one); an item of type Tables with Extensions `["42","50"]`, then `["42"]` | the set is accepted when saved; the session's set in use is that set, then the Original | LC2 (b), (c), 10G §11 rule 3 |
| CR34·C6(a) | `AttributesService` write | `attribute_set(<item>, "measurements.extensions", ["42","42","50"], Human)` | stored value `["42","42","50"]`, `valid` true | LC1 (e) |
| CR34·C6(b) | the same, below the minimum | `["-5"]` | stored `valid` false, verbatim `["-5"]` | LC1 (e), MC-9 (an invalid value is stored verbatim) |
| CR34·C6(c) | no default, no saved value | `saved_value_add("Tables", "measurements.extensions", ["50"])`; `form_get(<item>)` | `Err(InvalidValue(_))`; the extensions field's `default` `None` and `saved` empty | LC1 (i), 08D §19 rule 3 ("never a template default value") |

### Unit test commands
`cargo test -p psm-core --lib mechanisms::` · `cargo test -p psm-integrations --lib commerce::shopify::type_map::` ·
`cargo test -p psm-testkit --test suite -- cr34_decimal_list:: p12_ cr8_ cr11_ cr19_` · `cd apps/desktop && npm run
build` (once) · `cargo test -p psm-desktop export_bindings` · `cargo check --workspace`

## Unit 2 — Lengths in centimetres; changing a dimension's field

**Unit id:** `CR34·U2` · **Rows:** CR34·C7–C12 · **Changes app files:** yes

### Goal
LC3, LC4, LC5 for single values: the guide offers Dimension, decimal and decimal-list fields; a guide length is marked on
the form's definitions; a decimal's line shows its value in cm with no unit lookup; a dimension's field can be changed
keeping everything else, without a redraw; the Settings picker and the Field choice.

### Files
New: `crates/core/src/mechanisms/lengths.rs` (`pub mod lengths;`), `crates/testkit/tests/suite/cr34_guide_fields.rs`
(its `mod` line), `crates/research/tests/engine/cr34_lengths.rs` (its `mod` line in `engine/main.rs`),
`apps/desktop/src/features/settings/__tests__/cr34_guide_fields.test.tsx`. Edited:
`crates/core/src/domain/{dimension_guide.rs (EligibleDimensionField.core_type), attribute.rs (Definition::is_length_cm)}`,
`crates/core/src/ports/store.rs` (`guide_length_keys`, the field change), `crates/core/src/services/{dimension_guide.rs,
attributes.rs (form_get)}`, `crates/infra/src/sqlite/{guide.rs, store.rs}`, `crates/research/src/illustrator/place.rs`
(`values_now`, `label_for`, entries), `crates/illustrate/src/label.rs` only if `cm_label` needs a helper for a sum (it
does not change its output), `apps/desktop/src-tauri/src/commands/dimension_guide.rs` (`DimensionFieldDto.core_type`, two
commands), `apps/desktop/src-tauri/src/lib.rs` (registration), `apps/desktop/src/services/{bindings.ts, dimensionGuide.ts}`,
`apps/desktop/src/features/settings/DimensionsSection.tsx`.

### Core mechanisms
`lengths::{snapshot_value, entries_cm}` and `place::label_for` (C8 through a run; the helpers have no rows of their own).

### Ordered tasks
1. Core (LC3, LC5 (a)–(b)): `EligibleDimensionField { key, label, unit_names, core_type }`; `Store::guide_length_keys()`;
   `Definition::is_length_cm()`; `form_get` marks a guide length (LC3 (c)); `lengths.rs`.
2. Infra: `guide::fields` (LC3 (a)); `guide_length_keys`; the field change in one transaction (`dimension_field` /
   `set_dimension_field` store calls: the row update and LC4 (e)'s snapshot rewrite).
3. Service (LC4 (a)–(d)); research `values_now` and `label_for` (LC5 (a), (c), (d)).
4. Desktop: `dimension_guide_dimension_field`, `dimension_guide_set_dimension_field`; `DimensionFieldDto.core_type`;
   bindings; Settings (LC8 (a)).
5. Tests (C7–C12).

### Criteria (6 criteria, 17 rows)
Boundary for C7, C9, C10: `TestApp` with the shop definitions plus `measurements.width` (`decimal`, label "Width"),
`measurements.depth` (`decimal`, label "Depth"), `measurements.extensions` (`decimal_list`, label "Extensions",
`{"min":"0"}`), `custom.extensions_quantity` (`integer`), and
`custom.width_dimension` (a Dimension field with `unit_lengths_dmm`, label "Width (deprecated)"); the guide service as
`id2_guide.rs` / `ic2_sets.rs` call it. C8, C11: the research harness (`Ill`: Front on shot 1 with an `extent` line at
the bottom whose dimension's field is the run's width key).
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR34·C7(a) | `DimensionGuideService::fields` | the definitions above | contains `custom.width_dimension` (`dimension`), `measurements.depth` (`decimal`), `measurements.extensions` (`decimal_list`), `measurements.width` (`decimal`), each with its `core_type`, ordered by key; not `custom.extensions_quantity`, not a text field | LC3 (a), 08D §19 rule 2 ("only fields a line can show (Dimension, decimal, list of decimals)") |
| CR34·C7(b) | `dimension_add` | `("Chairs", "measurements.width")`; `("Chairs", "custom.extensions_quantity")` | Ok, a dimension with that key; `Err(NotADimensionField("custom.extensions_quantity"))` | LC3 (a) |
| CR34·C8(a) | a `draw` run, Front's width a decimal | Width's field `measurements.width` = `"120"`; the run delivered | Front `to_check`, reason `None`; `label_for(Some(&snapshot["measurements.width"]), &Json::Null)` = `Label("120 cm")`; the width line placed in the geometry | LC5 (a), (c), (d), 08D §19 rule 1, MC-DI1 (E17) |
| CR34·C8(b) | rounding | the same with `"45.55"` | `Label("45.6 cm")` | LC5 (c), 08D §5.4 |
| CR34·C9(a) | `form_get` marks a guide length | `measurements.width` a dimension of the **Chairs** guide; `form_get` of a **Tables** item | the width field's `definition.validations["length_cm"]` = `true` | LC3 (b) ("any guide"), (c) |
| CR34·C9(b) | `form_get`, not marked | a `decimal` field no guide uses; `custom.width_dimension` in a guide | neither definition has `length_cm` | LC3 (b) (decimal or decimal list only), 08D §19 rule 1 ("A decimal field that no guide uses stays an ordinary number") |
| CR34·C9(c) | a set's own dimension counts | `measurements.extensions` added only in a Tables set (`set_dimension_add`) | `form_get` of any item: the extensions field has `length_cm` true | LC3 (b) |
| CR34·C10(a) | `dimension_field` keeps the dimension | Chairs: Width (`custom.width_dimension`, label `None`, hint "across the seat", required false, position 1) with an `extent` line on Front and a `spots` line on Side, and Depth (`measurements.depth`, position 2); `dimension_field(<width id>, "measurements.width")` | the returned guide's Width: same id, position 1, hint, required false, label `None`, key `measurements.width`, `field_missing` false; its two lines unchanged (id, view, spec) | LC4 (a), (b), 08D §19 rule 2 |
| CR34·C10(b) | the lines of a set | the same guide with a set that changed Width's line on Front to row 1 and left out Side; the field change | `set_get(<set>)`'s effective guide: Width's Front line at row 1, Side left out, as before | LC4 (b), 08D §19 rule 2 ("its lines in every view and every set") |
| CR34·C10(c) | the label rule | Width (`custom.width_dimension`) labelled `"Width (deprecated)"` (= the old field's label), changed to `measurements.width`; separately, labelled `"Seat width"`, the same change | label `None` (the row then shows the field's name "Width"); label `"Seat width"` | LC4 (c), 08D §19 rule 2 ("its label follows the new field only when it was the old field's own name") |
| CR34·C10(d) | a set's own dimension | Extensions added only in a set with key `custom.extension_dimension`; `set_dimension_field(<set>, <id>, "measurements.extensions")` | the set's dimension: same id, key `measurements.extensions`; its set lines unchanged | LC4 (a), (b) |
| CR34·C10(e) | refused | `dimension_field(<width id>, "measurements.depth")` (Depth's field); `dimension_field(<width id>, "custom.extensions_quantity")` | `Err(InvalidValue(_))` naming the key; `Err(NotADimensionField(_))`; the guide unchanged | LC4 (d) |
| CR34·C11(a) | no redraw by itself | Front delivered for an item whose Width (`custom.width_dimension`) is `{"value":"120","unit":"CENTIMETERS"}` and `measurements.width` = `"120"`; the session **published** (CR33's fixture); `dimension_field(<width id>, "measurements.width")`; `tick(1_100)` twice; then `relaunch()` and `tick(1_100)` twice | no `illustrate` run; Front's `webp_sha`, `state`, `approved`, `geometry`, `human_points` and `changed_at` as before the change; no `session_changes` row past `published_seq`; `changes` = `None` | LC4 (e), 08D §19 rule 2 ("never redraws a delivered drawing by itself"), PD (CR33) |
| CR34·C11(b) | the next value change redraws | C11(a)'s state, unpublished; then `measurements.width` = `"121"` and a value event; `tick(1_100)` | no new `illustrate` run and no style/check/spots call; Front's WebP changed; `label_for` on its snapshot = `Label("121 cm")` | LC4 (e), LC5, DI5.7, 08D §19 rule 2 ("shows the new field's number the next time it is redrawn") |
| CR34·C12(a) | Settings → Dimensions, Add dimension (vitest, services mocked as the guide section's tests do) | an empty Chairs guide; `dimensionGuideFields` answers the four fields of C7(a) | the "Add dimension" picker lists "Width (deprecated)", "Depth", "Extensions", "Width" | LC8 (a), 08D §19 rule 1 |
| CR34·C12(b) | the Field picker | a dimension row "Width" (key `custom.width_dimension`); choose "Width" (`measurements.width`) in the picker labelled `Field of Width` | `dimensionGuideDimensionField` called once with `(<id>, "measurements.width")`; the row then shows `· Width` | LC8 (a), LC4 (a) |
| CR34·C12(c) | the picker's choices | the guide has Width and Depth | `Field of Width` offers the current field and every eligible field except Depth's | LC8 (a), LC4 (d) |

### Unit test commands
`cargo test -p psm-testkit --test suite -- cr34_guide_fields:: illustrator:: cr32_query_plans::` ·
`cargo test -p psm-research --test engine -- cr34_ id2_ cr33_` · `cd apps/desktop && npm run build` (once) ·
`cargo test -p psm-desktop export_bindings` · `npx vitest run src/features/settings` · `npm run typecheck`

## Unit 3 — The `parts` rule

**Unit id:** `CR34·U3` · **Rows:** CR34·C13–C18 · **Changes app files:** yes

### Goal
LC6 and LC7 (a)–(d): the `parts` spec in the core and the engine; which dimensions take it; the parts question in the
spots call; accepting, sorting and placing parts; one row of segments and the total; the card texts; points per part;
value and count changes.

### Files
New: `crates/research/tests/engine/cr34_parts.rs` (its `mod` line). Edited: `crates/core/src/domain/dimension_guide.rs`
(`LineRule::Parts`, `validate`), `crates/core/src/services/dimension_guide.rs` (`line_set`, `set_line_set`, `line_add`,
`set_line_add`), `crates/illustrate/src/{lines.rs, spots.rs, layer.rs, ports.rs, cli.rs (only if its spec parsing needs
the arm)}`, `crates/illustrate/tests/engine/{id1_render.rs, ic1_look.rs}` (mechanical literals),
`crates/research/src/illustrator/{place.rs, run.rs, actions.rs, trigger.rs, api.rs}`,
`apps/desktop/src-tauri/src/commands/illustrations.rs` (the `part` argument), `apps/desktop/src/services/bindings.ts`,
the IC4 Place points vitest mock (mechanical), `crates/testkit/tests/suite/cr34_guide_fields.rs` (C13).

### Core mechanisms
None beyond the rows (the engine's `place_parts`, `accept_parts`, `stacked_rows` and research's `plural` are proven
through C15–C17).

### Ordered tasks
1. Core: `LineRule::Parts`, validation texts (LC6 (a)); the service rules (LC6 (b)).
2. Engine: `Rule::Parts`; `PartEnds`, `PartsPlacement`, `PartsUnplaced`, `place_parts` (LC6 (f)); `PartAnswer`,
   `PartsAnswer`, `accept_parts` (LC6 (e)); `PartsQuestion`, `spots_input_text(names, parts)`, `spots_schema()`,
   `SPOTS_INSTRUCTION` (LC6 (d), §6 v20); `DrawnLine.group`, `.total`, `stacked_rows` (LC6 (g)). `place()` is never called
   for a parts line (its arm returns `Unplaced(NoOutline)`).
3. Research: the parts question in `spots` (stored as `{"answers": […], "parts": […]}`; a committed unit without
   `parts` reads as none); `place::drawn_view` (§4.29), used by `compose_view` and every recompose; geometry (LC6 (h));
   `view_outcome`'s texts and `plural` (LC6 (i), (j)); human part points (LC7 (a)); `redraw_values(…, may_queue)` (LC7
   (c)) and its caller in `scan_session` (CR33's `may_queue`, its `withheld` joins the skip line).
4. Desktop command: `illustration_points_set(id, line_id, part, a, b)`, `illustration_points_reset(id, line_id, part)`;
   bindings.
5. Tests (C13–C18).

### Criteria (6 criteria, 22 rows)
Boundary for C14–C18: the research harness with a Tables guide: view **Front** on shot 1 with Width (`measurements.width`,
decimal, `"120"`) as an `extent` line at the bottom and Extensions (`measurements.extensions`, decimal list) as a
`parts` line (`part` "extension", side top, row 0, total off); the style and check fakes as `styled` sets them; the
spots fake answers `{"points": [], "parts": [{"name": "extension", "side": "top", "found": F}]}` where `F` lists parts
inside the drawing's silhouette (normalised; built from the fixture drawing's silhouette as `seat_answer` takes a
recorded point: two parts = the left and right halves of the top edge's span, each 0.02 inside the silhouette's x range).
`drawn` = `place::drawn_view(&guide, &view_lines(&guide, front), &row.geometry, &snapshot, &lengths)`.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR34·C13(a) | `line_set` (suite) | Extensions (a `decimal_list` dimension) on Front: `{"rule":"parts","part":"extension","total":false,"side":"top","row":0}` | Ok; the stored spec reads back `{"rule":"parts","part":"extension","total":false,"side":"top","row":0,"direction":"straight","flip":false}` | LC6 (a), 08D §19 rule 4 |
| CR34·C13(b) | refused specs | `parts` on Width (`decimal`); `extent` on Extensions; `parts` with `part` `"  "`; `parts` with `direction` `aligned` | `Err(InvalidValue("repeated parts need a list field"))`; `Err(InvalidValue("a list field is drawn as repeated parts"))`; `Err(InvalidValue("a part needs a name"))`; `Err(InvalidValue("repeated parts are straight"))` | LC6 (a), (b) |
| CR34·C13(c) | `line_add` of a list dimension | Extensions (label `None`, field name "Extensions") on a view with a width line at the bottom | the new line: `parts`, `part` "extension", side top, row 0, total false | LC6 (b) |
| CR34·C14(a) | the spots request (the fake model's received call) | entries `["50","50"]`; a `draw` run | exactly one `spots` call; its input text ends with `Parts: extension — along the top, left to right`; its schema = `spots_schema()`, whose `parts` item requires `name`, `side`, `found` | LC6 (d), MC-DI4 (one call per drawing) |
| CR34·C14(b) | nothing to ask | entries `[]` and no `spots` line | no `spots` call | LC6 (d) ("m ≥ 1"), DI4 ("None → no call") |
| CR34·C14(c) | every part placed by hand | entries `["50","50"]`, human points of parts 1 and 2 stored, then Redraw | the `spots` call (if any) carries no `Parts:` line | LC6 (d) ("some part … has no human points") |
| CR34·C15(a) | two segments on one row | entries `["50","50"]`, `F` = two parts | Front `to_check`; `drawn` holds Width labelled `120 cm`, and two Extensions segments labelled `50 cm`, `50 cm`, both `group` = the line's id, the same `spec.row`, side top, the first left of the second; no total | LC6 (f), (g), 08D §19 rule 4, M-DI1 |
| CR34·C15(b) | the total | the same with `total` true; entries `["42","50"]` | segments `42 cm`, `50 cm`; one more drawn line, `total` true, label `92 cm`, `spec.row` = the segments' row + 1, from the first part's start x to the second part's end x | LC6 (g) |
| CR34·C15(c) | the model's order does not matter | `F` lists the right part first | segment 1 (label of entry 1) is the left part | LC6 (e) ("sorted by start along the side's axis"), 08D §19 rule 4 ("counted left to right") |
| CR34·C15(d) | another line on the same row | a second line on the top side, row 0 (a `spots` line answered) | the Extensions segments share one row; the other line's drawn row differs from theirs | LC6 (g), LS.7 |
| CR34·C16(a) | count differs | entries `["50","50"]`, `F` = three parts | Front `needs_points`, reason `Found 3 extensions, the field has 2`; no Extensions line in `drawn`; Width drawn; geometry `unplaced` `parts_count:3:2` | LC6 (f), (i), 08D §19 rule 4 ("nothing is guessed") |
| CR34·C16(b) | none found, or the call cannot run | `F` = `[]`; and separately no model key | `needs_points`, reason `Show where each extension starts and ends` (both) | LC6 (f), (i), DI4 (the call cannot run → not found) |
| CR34·C16(c) | a part off the drawing | `F` = two parts, the second's end at x 1.5 | `Found 1 extension, the field has 2` | LC6 (e) (tolerance), (j) (n = 1 singular) |
| CR34·C16(d) | the plural rule (`place::plural`) | (`extension`,2), (`drawer`,2), (`shelf`,2), (`box`,3), (`body`,2), (`key`,2), (`knife`,2), (`brush`,2), (`module`,1) | `extensions`, `drawers`, `shelves`, `boxes`, `bodies`, `keys`, `knives`, `brushes`, `module` | LC6 (j) |
| CR34·C17(a) | Place points lists parts | C15(a)'s delivered Front; `illustration_place_view(<id>)` | the Extensions line listed twice: `part` 1 name `Extension 1`, `part` 2 name `Extension 2`, each with its start as `a` and end as `b`, origin `model`; Width listed once with `part` `None` | LC7 (b), 08D §19 rule 4 ("Place points lists each part's two ends by name") |
| CR34·C17(b) | a part's points win | `illustration_points_set(<id>, <ext line>, Some(2), (0.6,0.1), (0.9,0.1))` | human points hold key `"<ext line>:2"`; the geometry's part 2 has origin `human` at those points (× drawing size), part 1 still `model`; the WebP changed; no new run, no call | LC7 (a), DI2.7 (human > model), HD3 |
| CR34·C17(c) | humans settle a mismatch | C16(a)'s state; points set for parts 1 and 2 | Front `to_check`; two segments from the human points | LC6 (f) (humans for every part) |
| CR34·C17(d) | Reset | after C17(b), `illustration_points_reset(<id>, <ext line>, Some(2))` | key `"<ext line>:2"` gone; part 2 origin `model` again | LC7 (a) |
| CR34·C18(a) | a value-only change | C15(a)'s state; Extensions `["50","55"]` and a value event; `tick(1_100)` | no new run, no `spots` call; labels `50 cm`, `55 cm`; the segments' ends as before | LC7 (c), 08D §19 rule 4 ("a change of any entry redraws the numbers without a call") |
| CR34·C18(b) | a count change asks again | C15(a)'s state, `auto` on, unpublished; Extensions `["50","50","50"]`; value event; ticks until the run ends with `F` = three parts | one new `illustrate` run, kind `place`; one more `spots` call; Front `to_check` with three segments `50 cm` | LC7 (c), (d), 08D §19 rule 4 ("a change in the number of entries asks the spots call again") |
| CR34·C18(c) | a count change with `auto` off | the same with `auto` off; human points stored for part 1 | no run, no call; Front `needs_points`, reason `Show where each extension starts and ends`; the geometry's `model_parts` null; key `"<ext line>:1"` still stored | LC7 (a), (c), HD3, 08D §5.2 |
| CR34·C18(d) | published (CR33) | C18(b) with the session published | no run, no call; one line `illustrator.skipped session=<s> reason=published` | LC7 (c), PD1 (c), (f) |

### Unit test commands
`cargo test -p psm-illustrate --test engine` · `cargo test -p psm-research --test engine -- cr34_ id2_ cr33_` ·
`cargo test -p psm-testkit --test suite -- cr34_guide_fields:: illustrator::` · `cd apps/desktop && npm run build`
(once) · `cargo test -p psm-desktop export_bindings` · `npx vitest run src/features/workspace` · `npm run typecheck`

## Unit 4 — The parts screens

**Unit id:** `CR34·U4` · **Rows:** CR34·C19–C21 · **Changes app files:** yes

### Goal
LC8 (b), (c) and LC7 (e): the line editor's "Repeated parts", Place points by part, the Dimensions strip's caption.

### Files
New: `apps/desktop/src/features/settings/__tests__/cr34_parts_editor.test.tsx`, `apps/desktop/src/features/workspace/
__tests__/cr34_parts_points.test.tsx`. Edited: `apps/desktop/src/features/settings/DimensionLineEditor.tsx`,
`apps/desktop/src/features/workspace/{PlacePoints.tsx, DimensionCard.tsx}`, `crates/research/src/illustrator/api.rs`
(`IllustrationCard.captions`), `apps/desktop/src-tauri/src/commands/illustrations.rs` (`captions`, `PlaceLineDto.part`),
`apps/desktop/src/services/bindings.ts`, `crates/research/tests/engine/cr34_parts.rs` (C21(a)).

### Core mechanisms
None.

### Ordered tasks
1. `IllustrationCard.captions` (LC7 (e)); `PlaceLineDto.part`; bindings.
2. Line editor (LC8 (b), §6 v20); Place points (LC8 (c)); the card's captions under the drawing.
3. Tests (C19–C21).

### Criteria (3 criteria, 7 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR34·C19(a) | the line editor (vitest, services mocked) | the Extensions dimension (field `decimal_list`) selected on Front | the rule picker offers only "Repeated parts"; the fields "Part name" (prefilled `extension`), "Side", "Show the total" are shown; no direction or flip control | LC8 (b), 08D §19 rule 4 ("the line editor") |
| CR34·C19(b) | saving | type `drawer` in "Part name", switch "Show the total" on, side Bottom | `dimensionGuideLineSet` called with the spec `{rule: 'parts', part: 'drawer', total: true, side: 'bottom', …, direction: 'straight', flip: false}`; the line's summary reads `Repeated parts · drawer · bottom · row 1 · total` | LC8 (b), §6 v20 |
| CR34·C19(c) | the preview | the parts line, total on | the example picture shows three segments (`data-testid="guide-part-segment"`) on the side and one total line (`data-testid="guide-part-total"`); total off → no total line | LC8 (b), 08D §19 rule 4 ("as a row of segments") |
| CR34·C20(a) | Place points lists the parts (vitest) | a place view with Width and Extensions parts 1–2 (part 2 without ends) | the list shows `Width`, `Extension 1`, `Extension 2 · not placed`; picking `Extension 2` shows handles named `Extension 2 · start` and `Extension 2 · end` | LC8 (c), 08D §19 rule 4, §17 item 3 |
| CR34·C20(b) | Done | place both handles of `Extension 2`, Done | `illustrationPointsSet` called once with `(<id>, <ext line>, 2, a, b)`; no call for the other lines | LC8 (c), LC7 (a) |
| CR34·C21(a) | the card's captions (research engine) | C15(a)'s delivered Front; `illustrations_view(<s>)` | Front's card `captions` = `["Extensions: 50 cm, 50 cm"]`; a view without a parts line: `[]`; entries `[]`: `[]` | LC7 (e), 08D §19 rule 3 ("the Dimensions strip … the entries are shown in order") |
| CR34·C21(b) | the strip shows it (vitest) | a card with `captions: ['Extensions: 50 cm, 50 cm']` | the text `Extensions: 50 cm, 50 cm` is shown on Front's card | LC7 (e) |

### Unit test commands
`cargo test -p psm-research --test engine -- cr34_` · `cd apps/desktop && npm run build` (once) ·
`cargo test -p psm-desktop export_bindings` · `npx vitest run src/features/settings src/features/workspace` ·
`npm run typecheck`

## Unit 5 — The form, the phone and the AI filters

**Unit id:** `CR34·U5` · **Rows:** CR34·C22–C25 · **Changes app files:** yes

### Goal
LC8 (d)–(i): the form's list editor and `cm` for guide lengths; no defaults or saved values for a list; the rule editor's
number kind; never offered for AI filling; the phone's list.

### Files
New: `apps/desktop/src/features/form/inputs/DecimalListInput.tsx`, `apps/desktop/src/features/form/__tests__/
cr34_decimal_list.test.tsx`, `apps/desktop/src/features/settings/__tests__/cr34_ai_filters.test.tsx`,
`apps/desktop/src/phone/__tests__/cr34_list_step.test.tsx`. Edited: `apps/desktop/src/features/form/{kinds.ts,
MetafieldInput.tsx, CustomizeMode.tsx, inputs/DecimalInput.tsx}`, `features/search/SearchWindow.tsx`,
`features/settings/{ResearchSection.tsx, RuleConditions.tsx}`, `features/sessions/SessionProperties.tsx` (the list is a
typed kind), `apps/desktop/src/phone/components/StartStep.tsx`, `crates/integrations/src/session_actions.rs`
(`kind_of`), `crates/testkit/tests/suite/cr34_decimal_list.rs` (C25(a)).

### Core mechanisms
`kindOf` (C22 through the form), `testsOf` (C24(d)): input → output on the real functions.

### Ordered tasks
1. `kindOf` → `'decimal_list'`; `INPUTS.decimal_list = DecimalListInput`; `DecimalInput`'s `cm` (LC8 (d), (e)).
2. `takesPresets`, `NO_DEFAULT`, `NOT_FILLABLE`, `researchFillable`, `NUMBER_KINDS` (LC8 (f)–(h)).
3. Phone: `kind_of` `"decimal_list"`; StartStep's list (LC8 (i)).
4. Tests (C22–C25).

### Criteria (4 criteria, 14 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR34·C22(a) | the form (vitest, services mocked as `features/form/__tests__` do) | the Extensions field (`decimal_list`, `{"min":"0","length_cm":true}`), value `["42","50"]` | two boxes `Extensions entry 1` = `42`, `Extensions entry 2` = `50`, each with `cm` beside it | LC8 (d), 08D §19 rules 1, 3 |
| CR34·C22(b) | add with a comma | click "Add" (`Add an entry to Extensions`), type `45,5`, leave the box | the value written: `["42","50","45.5"]` | LC8 (d) ("a comma or a dot") |
| CR34·C22(c) | remove, duplicates | value `["50","50","42"]`; click `Remove entry 1 of Extensions` | the value written: `["50","42"]` | LC8 (d) ("remove any one"; duplicates kept) |
| CR34·C22(d) | remove the last | value `["42"]`; remove entry 1 | the field is cleared the way a tags field is (the same service call `TagsInput`'s last removal makes) | LC1 (h), LC8 (d) |
| CR34·C22(e) | below the minimum | add an entry `-1` | the box shows `At least 0`; nothing is written | LC8 (d), 08D §19 rule 3 |
| CR34·C23(a) | `cm` on a single decimal | `measurements.width` (`decimal`, `length_cm` true) and `custom.weight_kg` (`decimal`, no mark) | `cm` beside Width's input; none beside the other | LC8 (e), 08D §19 rule 1 |
| CR34·C24(a) | no default, no saved value | the Extensions field in the form and in Customize | no `Save Extensions as default` / `Save Extensions value` buttons; Customize shows no default input for it | LC8 (f), LC1 (i) |
| CR34·C24(b) | never filled from the search window (`features/search/__tests__` style) | a `decimal_list` field and a `decimal` field | the search window does not offer the list as a field to fill; it offers the decimal | LC8 (g), 08D §19 rule 3 ("never filled by research or Lens") |
| CR34·C24(c) | research's fill picker | Settings → Research with the two fields | the list is not among the fields research may fill; the decimal is | LC8 (g) |
| CR34·C24(d) | the rule editor | `testsOf('decimal_list')` | `['is', 'greater_than', 'less_than', 'at_least', 'at_most', 'between', 'any_of']` | LC8 (h), LC2 (c) |
| CR34·C24(e) | the writer's fields | Settings → Writer with the two fields | both are offered as visible to the writer | LC8 (g), 08D §19 rule 3 ("given to the description writer as facts") |
| CR34·C25(a) | the phone's fields (`session_actions::fields`, suite) | a Tables session whose type's set condition names Extensions; the item's Extensions `["42","50"]` | the field view: kind `decimal_list`, value `["42","50"]`, `unit` `None` | LC8 (i) |
| CR34·C25(b) | the phone's step (vitest, `phone/__tests__/helpers.ts`) | that field | two decimal boxes `42`, `50` in order; no "Change this on the Mac" for it | LC8 (i), 08D §19 rule 3 ("the phone's session … the entries are shown in order") |
| CR34·C25(c) | the phone edits | Add, type `45,5`, leave; then remove all three | `onField('measurements.extensions', ['42','50','45.5'])`, then `onField('measurements.extensions', null)` | LC8 (i) |

### Unit test commands
`cargo test -p psm-testkit --test suite -- cr34_decimal_list::` · `cd apps/desktop && npx vitest run src/features/form
src/features/settings src/features/search src/features/sessions src/phone` · `npm run typecheck`

## Unit 6 — Research, the writer, and the guide

**Unit id:** `CR34·U6` · **Rows:** CR34·C26–C28 · **Changes app files:** yes

### Goal
LC9: a guide length is "measured" for research, its answer is converted to cm; a list is never filled; the writer
states lengths with cm. The guide files.

### Files
New: `crates/research/tests/engine/cr34_research.rs` (its `mod` line). Edited: `crates/research/src/rules/{confidence.rs,
value_map.rs}`, `crates/research/src/adapters/openai/schema.rs`, `crates/research/src/stages.rs` (`descriptor`),
`crates/research/src/writer/input.rs`, the guide files below.

### Core mechanisms
`field_class` (C26), `map_output` (C27), `value_schema` through `schema_for` (C26(b)): input → output on the real
functions.

### Ordered tasks
1. `field_class` (LC9 (a)); `descriptor`'s `length_cm` (LC9 (b)); `value_schema`'s measurement for it; `map_output`
   (LC9 (c), (d)).
2. `writer_input`'s values (LC9 (e)).
3. Tests (C26–C28). The guide (below).

### Criteria (3 criteria, 10 rows)
Definitions: `width` = `decimal`, key `measurements.width`, `validations {"length_cm": true}`, in the fill keys;
`plain` = `decimal`, key `custom.fx`, no mark; `ext` = `decimal_list` `measurements.extensions` with `length_cm`.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR34·C26(a) | `field_class` | `width`; `plain` (both in the fill keys, Details) | `Measured`; `Visible` | LC9 (a), 08D §19 rule 5, 08B MC-A4 |
| CR34·C26(b) | the request schema (`schema_for` of a stage-1 request whose fields are `width` and `plain`) | — | `width`'s value schema is the measurement object with unit enum `["mm","cm","m","in"]`; `plain`'s is `{"type":"number"}` | LC9 (b) |
| CR34·C26(c) | the descriptor | `descriptor(&width)`, `descriptor(&plain)` | the first has `"length_cm": true`; the second has no `length_cm` key | LC9 (b) (others' identities unchanged) |
| CR34·C27(a) | `map_output` converts | `width`, `{"value":47,"unit":"in"}` | stored `"119.4"` | LC9 (c), 08D §19 rule 5 ("converted to centimetres … never copied as found") |
| CR34·C27(b) | other units | `width`, `{"value":1.2,"unit":"m"}`; `{"value":455,"unit":"mm"}`; `{"value":"45.5","unit":"cm"}` | `"120"`; `"45.5"`; `"45.5"` | LC9 (c), MC-A2 |
| CR34·C27(c) | not a measurement | `width`, `47`; `width`, `{"value":47,"unit":"ft"}` | each a fail | LC9 (c) |
| CR34·C27(d) | a list is never filled | `ext`, `["50","50"]` | fail `research does not fill this kind of field` | LC9 (d), LC1 (k) |
| CR34·C28(a) | the writer's input (research harness, `w2_writer_run.rs` style) | an item with `measurements.width` `"120"` (a guide length), Extensions `["50","50"]` (a guide length), and a decimal list `custom.slats` `["1","2"]` in no guide | `fields[]` values: `120 cm`; `50 cm, 50 cm`; `1, 2` | LC9 (e), 08D §19 rule 3 ("Extensions: 50 cm, 50 cm") |
| CR34·C28(b) | visible by default | the writer settings without saved visible keys | the three keys are in `visible_of` (Details step) | LC9 (e), WC2 |
| CR34·C28(c) | the label is the field's | the same input | the Extensions fact's `label` is `Extensions` | LC9 (e) |

### Unit test commands
`cargo test -p psm-research --test engine -- cr34_ w2_ stages` · `cargo test -p psm-research --lib rules::` ·
`cargo check --workspace`

## Closing gate (once, after the last unit; master_plan_corrections.md §9)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` ·
`tools/sidecar/build.sh --stub --test` · `cd apps/desktop && npm run typecheck` · `npm test`.

## Guide files (flow §7A)
- `docs/guide/04_change_impact.md`: a new row **"A new core type"**: the type map (`type_map.rs` both ways and
  `core_definition`'s validations), the canonical form (`values.rs`), `sameness`, `write_set`, conditions (`fits`,
  `holds`, `template_rules.rs`, TS `testsOf`), the form (`kindOf`, `INPUTS`), defaults (`takes_no_default`,
  `takesPresets`, `NO_DEFAULT`), the AI filters (`NOT_FILLABLE`, `researchFillable`, `map_output`, `field_class`), the
  writer (`display`, `visible_keys`), the phone (`kind_of`, `StartStep`), the bindings; test line `cargo test -p
  psm-core --lib mechanisms::` and `cargo test -p psm-testkit --test suite -- cr34_decimal_list::`. A row **"A guide
  length"**: `guide_length_keys` ↔ `form_get`'s `length_cm` ↔ the form's `cm`, research's `Measured` and conversion, the
  writer's `cm`, the drawing's label; what breaks: a length drawn or researched without cm. The illustrator row gains
  "a new line rule": core `LineRule`, engine `Rule`, `spots_input_text` / `spots_schema`, `drawn_view`, the geometry
  shape, the line editor, Place points.
- `docs/guide/03_rules_and_principles.md` §Dimension illustrator rules: one line — a decimal or decimal-list field in a
  Dimensions guide is a length in centimetres (no unit is looked up); a list is drawn by one repeated-parts line whose
  part count must match the entries, never guessed.
- `docs/guide/01_product.md` the glossary: **Repeated parts** (a line set up once that draws one segment per entry of a
  list field); **Guide length**.
- `docs/guide/02_architecture.md` the illustrator paragraph: the spots call also asks for parts; the geometry's parts
  entries.

## Review mode
The reviewer runs, once: `cargo test -p psm-research --test engine -- cr34_` · `cargo test -p psm-testkit --test suite
-- cr34_decimal_list:: cr34_guide_fields::` · `cargo test -p psm-core --lib mechanisms::` · `cd apps/desktop && npx
vitest run src/features/form src/features/settings src/features/workspace src/phone`. The implementer's full-suite stamp
stands. Only B1–B4 block. Also check, by reading: every exhaustive `CoreType` match has a deliberate `DecimalList` arm
(no `_ =>` swallowed a new behaviour that LC names); `grep -rn "queue_illustrate" crates/research/src` shows the
automatic callers `scan_session`, `redraw_lines`, `redraw_values` only, each behind `may_queue`; no model output ever
becomes a number on a drawing (HD1); the field change writes no `session_changes` row.

## Manual try-out (the narrative is built from this)
On the work Mac, with its real data and the shop connected.
1. Settings → Shop → refresh the shop's fields. The Extensions field of a table is now editable.
2. Settings → Dimensions: for each guide (Chairs, Tables, Sideboards…), change Width, Height, Depth and Seat height to
   the `measurements` fields with each row's Field picker. The lines stay where they were; open a drawn session: its
   drawing is unchanged.
3. On a session, change a width by one centimetre: the drawing redraws at once with the new number in cm.
4. Settings → Shooting templates → Tables: add the extended-table shot. Settings → Dimensions → Tables: add a view from
   it, add Extensions (a line of "Repeated parts" appears), part name `extension`, side Top; switch "Show the total" on
   if wanted.
5. On a table session with two extensions, type `50` and `50` in Extensions (Details); take the extended shot.
6. The drawing shows two 50 cm segments along the top (and the total). If the card says "Found 3 extensions, the field
   has 2", open Place points and place each extension's start and end.
7. Publish one test product: its Extensions in the shop read 50, 50.

## Review log

### 2026-12-09 — implement r1 (actor: codex runner; session run by Claude Opus)
**Built.**
- **U1 (`d98fc80c`):** `CoreType::DecimalList` (LC1). The shop's `list.number_decimal` maps to it both ways. Its
  canonical form is ordered decimal texts with duplicates kept, bounds apply per entry, and sameness, `write_set` and
  the any-entry number conditions follow.
- **U2 (`7d93ace9`):** guide lengths (LC3–LC5).
  - `guide_length_keys` and the `length_cm` mark in `form_get`; the drawing labels the length in cm.
  - The field change (`dimension_field`, `set_dimension_field`): snapshots are re-keyed and nothing redraws.
  - The Field picker in Settings → Dimensions.
- **U3 (`35a80651`):** the `parts` rule (LC6, LC7 (a)–(d)).
  - Core `LineRule::Parts` and engine `place_parts`.
  - The parts question in the spots call, and the parts geometry entry.
  - `drawn_view` keeps a group on one row, with the total on the next.
  - Human points per part; the redraw on a value or count change, behind `may_queue`.
- **U4 (`b0d273d5`):** the strip's captions, the line editor's Repeated parts, and Place points per part.
- **U5 (`6d9c4470`):** `DecimalListInput`; `cm` beside a guide length; the AI and default filters; the phone's list
  editor and `kind_of`.
- **U6 (`205b3c6d`):** research (`Measured`, `length_cm` descriptor, the measurement schema, conversion to cm, a list
  never filled); the writer's `cm`; guides 01–04.

**Assumptions.** 20, listed in the handoff, each the smallest option. The ones that shape behaviour:
- The fail text `expected a measurement` covers a missing or unknown unit.
- The phone sends a list only when every entry is a number.
- A view's starting lines skip list dimensions.
- An unchanged existing spec passes `rule_allowed`.

**Deviations.** Fixture and expectation edits forced by the additions: `id2_guide`, `id1_c13c`, the `DrawnLine` literals,
the `part` arguments, `core_type` in 3 settings fixtures, `part: null` in 3 workspace fixtures, and the two new guide
services added to `readGuard.ts`'s ACTION class (found by the closing gate). Production follows
LC1–LC9. Handoff: `handoffs/implementer/handoff_CR34_lengths_in_cm_implement_r1.md`.

### 2026-12-09 — review r1 (actor: opus) — APPROVED_WITH_NOTES
**Perimeter.** `git show --stat` of d98fc80c (U1, 17 paths), 7d93ace9 (U2, 24), 35a80651 (U3, 28), b0d273d5 (U4, 13),
6d9c4470 (U5, 17), 205b3c6d (U6, 11) and 447b2d3e (close: `readGuard.ts`, plan, handoff) equal the handoff's declared
files. Extra paths beyond the plan's lists are each declared there: `api_impl.rs`, `browse.rs`, `write_table.rs`,
`workspace.css`, `phone.css`, `cr34_put_fields.test.tsx`, the fixture edits and `readGuard.ts`. No schema file changed.
**Checks (Review mode, once each).** `cargo test -p psm-research --test engine -- cr34_`: 32 passed ·
`cargo test -p psm-testkit --test suite -- cr34_decimal_list:: cr34_guide_fields::`: 20 passed ·
`cargo test -p psm-core --lib mechanisms::`: 275 passed · `npx vitest run src/features/form src/features/settings
src/features/workspace src/phone`: 165 files / 1199 passed. Also `type_map::` (11) and `cr34_put_fields` (1). The
implementer's full closing gate stands.
**Verified correct (by reading).**
- LC1: `to_core` maps `list.number_decimal` to `DecimalList`, writable through the shared access rule; other `list.*`
  stay `Reference`. `from_platform_string` keeps strings, turns numbers into text, and makes anything else verbatim.
  `canonicalize` takes only an array of decimal strings; bounds are inclusive and compared exactly
  (`decimal_order`, with overflow counted as out of bounds). `core_definition` writes only the bounds the shop has,
  canonical. `sameness` compares canonical entries. `takes_no_default` includes `DecimalList`. `map_output` fails it.
  Every `CoreType` match has a deliberate arm or a wildcard whose behaviour LC names (`source_link`, `writer::input`'s
  text and visible filters, `value_from_text` → `map_output`).
- LC2: `fits` / `holds` per entry, `any_of` numeric; `template_rules` and `numeric_keys` treat it as a number without a
  unit; TS `NUMBER_KINDS`.
- LC3: `guide::fields` adds `decimal` and `decimal_list`; `length_keys` reads both guide tables, uses the IN form, and
  passes CR32. `form_get` marks only `decimal`/`decimal_list` and never stores the mark. "Put in" reads stored
  definitions, so a bare number still works there.
- LC4: the service refuses with `NotADimensionField` before the duplicate check, and the same key is a no-op. The store
  updates only `attribute_key`/`label` and re-keys `values_snapshot` in one transaction. It writes no `session_changes`
  row, no `change_seq` and queues nothing.
- LC5: `snapshot_value` shapes; `label_for` treats strings and arrays as cm (sum for a non-parts line) and never reads
  unit lengths for them.
- LC6/LC7: `rule_allowed` and `new_line_spec`. `place_parts`: humans for every part → placed; otherwise the model count
  must equal `m`; humans win per part; `m` = 0 → placed with no segments. `accept_parts` drops a part with a rejected
  point, swaps reversed ends and sorts. `stacked_rows` keeps a group on one row and puts the total one row out. The spots
  input has one `Parts:` line per open line and never sends the count. A spots unit without `parts` reads as none. The
  geometry entry and reasons match. Part keys `<line>:<i>` are refused outside 1..=m. `redraw_values` drops model parts
  on a recount and queues only under `may_queue`. **HD1:** every segment and total label comes from the field's entries;
  the model gives only positions.
- CR33: `grep queue_illustrate crates/research/src`: the automatic callers are `scan_session` (trigger.rs),
  `redraw_lines` and `redraw_values`, each behind `auto && !published`; the rest are person actions.
- LC8/LC9: `DecimalListInput`, `cm` on `DecimalInput`, `NO_DEFAULT`/`takesPresets`/`NOT_FILLABLE`/`researchFillable`,
  phone `kind_of` and `StartStep`; `field_class`, `descriptor` (other descriptors unchanged), `value_schema`, `length_cm`
  conversion through the shared `tenths_in`, the writer's `fact_text`.
- Rows: every one of the 94 rows has a named test at its boundary that asserts the exact outcome. The C11 tests compare
  `changed_at` and the WebP, so a redraw would fail them. The C16 tests assert the exact reason texts. C18(b) checks the
  run kind and one spots call. C18(d) checks the single log line. The UI rows check the exact service calls.
- H1–H8: no external write outside publish's `write_set`, no RAW/pixel change, no shop name in core (comments and test
  fixtures only), Tauri commands stay thin. Guide files 01–04 carry the plan's rows.
- Assumptions 1–20 fit the intention. None contradicts LC or the book; they are told in the narrative.
**Notes** (backlog `backlog_corrections/CR34_lengths_in_cm.md`): a field change recomposes once, with the same picture,
for a session whose set leaves the line out; LC4 (d) does not check a set's own dimensions on an Original change; the
try-out's "a Repeated parts line appears" needs a line added; the phone list sends `1e3` and below-minimum entries; a
displaced doc comment in `writer/input.rs`.
