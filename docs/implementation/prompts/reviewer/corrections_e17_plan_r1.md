---
plan: corrections_e17
role: plan
round: 1
date: 2026-12-09
---
# Plan CR34: lengths are decimal fields in centimetres; extensions are a list (changelog E17)

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager` (branch `feature/corrections-e13`; CR33
is approved, nothing is being built in this tree). The build runs unattended after you.

## Authority
Book `docs/intention/book/08D_dimension_illustrator.md` **§19 rules 1–5** (and the E17 notes in §5.1, MC-DI1, the
owner-decisions note); `05A_mechanism_contracts.md` MC-9 (new row `decimal_list`); `07A_publish_contracts.md` type map
(new row `list.number_decimal`) and M20; `10G_shooting_templates.md` (condition tests per type, ~lines 200–240 and
~290); `08B_research_contracts.md` (field class "measured", MC-A2 conversions); `16_changelog.md` E17.

## What the orchestrator found (verify, do not trust)
- **Shop, read 2026-12-09 (read-only Admin API):** `measurements.*` are `number_decimal` with validation `min 0.0`;
  `measurements.extensions` is `list.number_decimal`, `min 0.0`, value e.g. `["25.0","25.0","25.0"]` (a JSON array of
  decimal **strings**, trailing `.0`); 1 294 products, entries per product 1:169, 2:1050, 3:39, 4:35, 6:1.
  `custom.extensions_quantity` `number_integer`; `custom.extension_type` choice "Inside Extension"/"Outside Extension".
  Old `custom.width_dimension` etc. are `dimension`, "(deprecated)". Use the shapes above in fixtures.
- **Type map:** `crates/integrations/src/commerce/shopify/type_map.rs` `to_core` (~90: `list.number_decimal` falls to
  `_ => Reference`), `value_core_type`, `from_platform_string` (~170), `to_platform_string` (~246), `units_for`; the
  adapter's `core_definition` (`shopify/adapter.rs` ~638) builds validations (`min` must reach the form for a list).
- **Core type:** `CoreType` + `ALL` in `crates/core/src/domain/attribute.rs`; canonical form in
  `crates/core/src/mechanisms/values.rs` (`canon` ~311, decimal canonical "no trailing zeros"); sameness
  `mechanisms/sameness.rs`; writable check `mechanisms/attribute_write.rs`; condition tests
  `mechanisms/property_rules.rs` (`numeric`, `measured`, the per-kind test table ~855, `matches` for `MultiChoice|Tags`
  ~270) and `services/template_rules.rs` / `services/property_rules.rs`. Adding a `CoreType` variant touches every
  exhaustive match: list them (`grep -rn "CoreType::" crates`), and the TS bindings (`cargo test -p psm-desktop
  export_bindings`, `apps/desktop/src/services/bindings.ts`).
- **Illustrator value → label:** `crates/research/src/illustrator/place.rs` `unit_lengths` (~281) reads
  `validations.unit_lengths_dmm`; `label_for` (~315) expects `{value, unit}`; `drawn_lines` (~346) maps a line to its
  dimension's key via `line_key` and draws `values.get(key)`; `crates/illustrate/src/label.rs` `cm_label`. A decimal
  has no unit → today `NoValue`, the line is never drawn. Value redraws: `illustrator/actions.rs` `redraw_values` (~289)
  and whatever decides which value changes concern a guide (trigger.rs).
- **Guide model & storage:** `crates/core/src/domain/dimension_guide.rs` (`GuideDimension` with `attribute_key`,
  `GuideLine {id, view_id, dimension_id, position, spec}`, `GuideLineSpec`), `crates/core/src/mechanisms/dimension_guide.rs`
  (sets: `effective`, `marked`, `starting_lines`, `next_free_row`), storage `crates/infra/src/sqlite/guide.rs`, tables
  `dimension_guide_dimensions(id,item_type,position,attribute_key,label,hint,required)` and `dimension_guide_lines`.
  The "one dimension per view" rule lives somewhere in the line editor and/or the store: find it. Migrations: next is
  `024_*` in `crates/infra/src/sqlite/migrations/`; `ensure.rs` and the CR32 plan check (`cr32_query_plans.rs`) apply to
  any new query.
- **Settings UI:** `apps/desktop/src/features/settings/DimensionsSection.tsx` (field picker filters to Dimension
  fields: find the filter), `DimensionLineEditor.tsx`, `GuideSetBar.tsx`. Form: `apps/desktop/src/features/form/
  MetafieldInput.tsx`, `CustomizeMode.tsx` (kinds without defaults). Search window `features/search/SearchWindow.tsx`
  `NOT_FILLABLE`; `ResearchSection.tsx` / `WriterSection.tsx` type filters. Dimensions strip (08D §7.1) and Place
  points list (IC4). Phone: `apps/desktop/src/phone/` (does it show or edit field values? follow what it does for
  tags/decimals).
- **Research:** `crates/research/src/rules/confidence.rs` `FieldClass::Measured` (~61, Dimension|Weight only),
  `rules/value_map.rs` `factor` (~102: Dimension mm/cm/m/in). A guide length is a decimal: research needs to know a
  key is a guide length (any item type's guide, or the item's type's guide: decide and record).
- **Writer:** `crates/research/src/writer/run.rs` builds the fields given as facts; find how a value is rendered to
  text there (a list and `cm` for guide lengths, §19 rule 3).

## What the plan must settle (delegated choices, record them in §8)
- **One milestone `CR34_lengths_in_cm`**, `depends_on: [CR33_published_not_drawn]`, difficulty high, units in this
  order, ≤ 8 criteria each:
  - **U1 — the `decimal_list` type** end to end in the core and the shop: type map both ways, canonical form (decimal
    strings each canonical, order kept, duplicates kept, `[]` = no value; how a cleared list is published: follow
    tags), writable when access permits, per-entry `min` from the definition, any-entry number tests in conditions (and
    no `AnyOf`-as-text any more for it), sameness, every exhaustive match, bindings. Round-trip identity (M20) on the
    shop's real shape `["25.0","25.0"]` read → canonical `["25","25"]` → sent → read back equal.
  - **U2 — lengths in cm and the guide:** a decimal / decimal-list dimension's line label = value as cm per §5.4 (no
    unit lookup, never "unknown unit"); the guide's field picker offers Dimension, decimal, decimal list; **change a
    dimension's field** keeping id, lines (all views and sets), hint, required, order; label follows only when it equals
    the old field's label; no redraw by itself (assert no run queued and no illustration changed). The **`parts` rule** (§19 rule 4): a new
    `LineRule` variant for list dimensions only, set up once per view: part name (text), side, total on/off (straight
    always); ends = for each part a start and an end along the side's axis, ordered left→right / top→bottom, all
    segments on one row, total on the next row (sum of entries, §5.4 format). The spots call (MC-DI4,
    `illustrator/run.rs` and the spots prompt/schema) is asked for the parts' ends; count found ≠ entries → the view
    waits for points (as an unplaced line), card text "found n extensions, the field has m" (exact text in §6, the
    part name pluralised how? decide: e.g. the owner types singular and the app adds "s", or the card says "parts");
    stored points per part end (how Place points' stored points key them: decide); human > model > rule precedence;
    an entry count change drops the found ends and asks again; a value-only change redraws without a call. Line
    editor: the rule choice, the part-name field, the total switch, the preview as segments on the example picture.
    Decide whether U2 splits into U2a (cm + field change) and U2b (`parts`). Value redraws fire on any entry change.
  - **U3 — the screens and the AI edges:** form list editor (add at end, remove any, comma or dot, per-entry min, `cm`
    beside a guide length's input, decimal and decimal list), CustomizeMode/defaults exclude the list, search window
    and research/writer filters exclude it from filling, writer facts with `cm` for guide lengths and the list joined,
    research class "measured" + cm conversion for guide lengths, the Dimensions strip lists the entries in
    order and Place points lists each part's two ends by name, the phone shows the entries where it shows values (edits them only if it edits decimals today).
    Say whether U3 is one unit or two; keep each ≤ 8 criteria.
- **Tests:** behaviour tests at the boundaries: the type map and round trip on the real shapes; a condition "any
  entry > 45" true/false/empty; the guide field change keeps lines in the Original and in a set and queues nothing; a
  view with a decimal width and a two-entry list draws `120 cm` on Width and `50 cm`, `50 cm` as the two segments of the Extensions `parts` line
  (stub style/spots calls as the illustrator suites do); a `parts` line with a two-entry list and a stubbed spots answer of two parts draws two segments on one row (and a
  total when on); a stubbed answer of three parts for two entries leaves the view waiting with the card text; Place
  points stores a part's end and it wins;
  research converts "47 in" for a guide length to `119.4` cm; the form test for the list editor. Existing suites stay
  green (Dimension fields unchanged).
- **Guide docs:** `docs/guide/04_change_impact.md` (a new core type touches: type map, canonical form, conditions,
  form, defaults, search/research/writer filters, bindings, phone; a guide length = decimal in cm), `03` if a rule line
  fits ("a decimal field in a Dimensions guide is centimetres").
- Narrative try-out steps for the owner (work Mac): refresh the shop's fields; change Width/Height/Depth/Seat height of
  each guide to `measurements.*`; add an Extensions `parts` line (part "extension", top) to a Tables view made from the new extended shot; type a list on a
  session; check the drawing and the publish (one test product).

## Write
- `docs/implementation/plans/CR34_lengths_in_cm.md` (Tracker NOT_STARTED, empty Review log, layout of
  `plans/CR33_published_not_drawn.md`).
- `master_plan_corrections.md` → **v20** (header line citing E17; a §5 family **LC** for the rules; §4 names; §6 texts;
  §8 points; §10 sequencing and totals). Build on v19.
- `docs/implementation/phases_corrections.txt`: an E17 comment line in the style of the E16 line and the line
  `CR34_lengths_in_cm` after `CR33_published_not_drawn`.
- `docs/implementation/narratives/CR34_lengths_in_cm.md` in the style of `narratives/CR33_published_not_drawn.md`.
- Handoff `docs/implementation/handoffs/reviewer/handoff_corrections_e17_plan_r1.md`: files written, CR34 in five plain
  lines, size, `⚠ OWNER DECISIONS REQUIRED (n)` (expected 0; anything genuinely the owner's goes there with a default).
Commit nothing. Change no code. Do not edit the book.

Final message, first line exactly:
`HANDOFF: docs/implementation/handoffs/reviewer/handoff_corrections_e17_plan_r1.md | STATE: <DONE|OWNER_DECISIONS_PENDING|BLOCKED> | OWNER_CARDS: <n>`
