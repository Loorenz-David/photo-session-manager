---
plan: CR34_lengths_in_cm
role: implement
round: 1
state: DONE
date: 2026-12-09
actor: codex runner (session run by Claude Opus 5.5)
---
# Handoff — CR34_lengths_in_cm, implement r1

Gate: intention RATIFIED; the plan's `depends_on` was APPROVED; CR34 was NOT_STARTED. Passed.

## What was built
- **Extensions can be edited.** The shop's `list.number_decimal` fields (Extensions) are now the editable core type
  `decimal_list`, not a read-only reference. Values are canonical decimal texts in order, and duplicates are kept. The
  `min` / `max` bounds apply to each entry. They publish back to the shop as the same list, and an unchanged list
  written differently is not re-sent. Template conditions on a list hold when any entry passes; `any_of` compares
  numbers. A list takes no default and no saved value.
- **Lengths are decimals in centimetres.** A `decimal` or `decimal_list` field in any Dimensions guide (Original or a
  set) is a *guide length*.
  - The drawing labels it in cm without looking up a unit.
  - The form shows `cm` beside its box.
  - Research treats a guide length as measured. It asks for a measurement (mm, cm, m, in) and converts the answer to
    cm in tenths, rounding half-even (47 in → 119.4).
  - The writer states it with `cm` (`120 cm`, `50 cm, 50 cm`).
  - AI never fills a list, and the search window never offers one.
- **A dimension's field can be changed** in Settings → Dimensions with a new "Field" picker (Original and set rows).
  The lines and drawings stay. The stored values snapshot is re-keyed, so nothing redraws until a value changes. The
  label follows only when it was the old field's own name. "Add dimension" offers Dimension, decimal and list fields.
- **Repeated parts.** A list dimension is drawn by one line of the new rule `parts`: a part name (default from the
  field's name), a side, and an optional total.
  - **Drawing:** the drawing has one segment per entry on one row, plus the total on the next row. The spots call (the
    same call) asks where each part starts and ends.
  - **Count mismatch:** when the model's count differs from the entries, the card says "Found 3 extensions, the field
    has 2". When nothing is found, it says "Show where each extension starts and ends".
  - **Place points:** lists each part (`Extension 1 · start` / `end`). Done or Reset touches that part only.
  - **Changes:** a value-only change redraws without a call. A changed count drops the model's parts and asks again,
    only when `may_queue` (auto on and not published). Otherwise it waits for points.
  - **Card caption:** the strip's card shows the caption "Extensions: 50 cm, 50 cm".
- **The form and the phone edit the list:** one box per entry, Add and remove, a comma read as a dot. On the form,
  entries outside the bounds are shown and not written; removing the last entry clears the field. On the phone, the
  set-fields step edits it the same way and sends the array, or `null` when no entry is left.
- Guides 01–04 updated (plan "Guide files").

## Tests → criterion rows
| Row | Test |
|---|---|
| C1(a)–(e) | `crates/integrations/src/commerce/shopify/type_map.rs` `cr34_c1a…c1e` |
| C2(a)–(e) | `crates/core/src/mechanisms/values.rs` `cr34_c2a…c2e` |
| C3(a)–(b) | `crates/testkit/tests/suite/cr34_decimal_list.rs` `cr34_c3a`, `cr34_c3b` |
| C4(a)–(c) | `crates/core/src/mechanisms/attribute_write.rs` `cr34_c4a…c4c` |
| C5(a)–(e) | `crates/core/src/mechanisms/property_rules.rs` `cr34_c5a…c5e` |
| C5(f), C6(a)–(c) | `crates/testkit/tests/suite/cr34_decimal_list.rs` |
| C7(a)–(b), C9(a)–(c), C10(a)–(e), C13(a)–(c) | `crates/testkit/tests/suite/cr34_guide_fields.rs` |
| C8(a)–(b), C11(a)–(b) | `crates/research/tests/engine/cr34_lengths.rs` |
| C12(a)–(c) | `apps/desktop/src/features/settings/__tests__/cr34_guide_fields.test.tsx` |
| C14(a)–C18(d), C21(a) | `crates/research/tests/engine/cr34_parts.rs` |
| C19(a)–(c) | `apps/desktop/src/features/settings/__tests__/cr34_parts_editor.test.tsx` |
| C20(a)–(b), C21(b) | `apps/desktop/src/features/workspace/__tests__/cr34_parts_points.test.tsx` |
| C22(a)–(e), C23(a), C24(a) | `apps/desktop/src/features/form/__tests__/cr34_decimal_list.test.tsx` |
| C24(b) | `apps/desktop/src/features/search/__tests__/cr34_put_fields.test.tsx` |
| C24(c)–(e) | `apps/desktop/src/features/settings/__tests__/cr34_ai_filters.test.tsx` |
| C25(a) | `crates/testkit/tests/suite/cr34_decimal_list.rs` `cr34_c25a…` |
| C25(b)–(c) | `apps/desktop/src/phone/__tests__/cr34_list_step.test.tsx` |
| C26(a), C27(a)–(d), C28(a)–(c) | `crates/research/tests/engine/cr34_research.rs` |
| C26(b)–(c) | `crates/research/src/stages.rs` `tests::cr34_c26bc_a_guide_length_is_asked_as_a_measurement` |

One test name per row (letter in the name); `grep -rn "cr34_c" crates apps/desktop/src` lists them.

## Assumptions
Each is the smallest option where the plan or LC left the choice open.
1. A list's `any_of` takes any decimal value. Label sums use f64 Display and then `cm_label`.
2. `values_now` reads an unknown core type as Dimension, the old behaviour.
3. The field change's label rule lives in the store (`guide_dimension_field` / `guide_set_dimension_field`).
   `set_dimension_field` returns the `GuideSetView`.
4. The Field select in a set shows only on the set's own (added) rows. Original rows change in the Original.
5. `never_written` and `askable` exclude `DecimalList`.
6. `LineRule::Parts`: `trimmed()` stores the trimmed part name. `new_line_spec` takes the lower-cased field name with
   one trailing `s` dropped, capped at 40 characters, side Top.
7. A view's starting lines skip list dimensions. `rule_allowed` lets an unchanged existing spec through, so old
   guides still save.
8. `SPOTS_INSTRUCTION` keeps the literal `<part>`. The spots unit identity adds `parts` only when non-empty, so
   earlier identities are unchanged.
9. `drawn_view` takes `&[GuideLine]`, and a segment's `spec.id` is the line id. On a recompose, model parts come from
   the stored geometry first, then the latest spots answer.
10. `redraw_values` skips a photo with an open run. It does not queue when people's points cover every part.
11. `PlaceLine.part` and the command's `part` argument arrived in U3, because C17 needs them.
12. `IllustrationCard.captions` is optional in the DTO (`skip_serializing_if` empty), and TS reads `captions ?? []`.
    The caption name is the dimension's label, else the field's label, else the key, using current values.
13. TS `illustrationPointsSet` has two overloads: with a part, and without one (the old call).
14. C15(d)'s other line is an extent line on top, forced to row 0 in SQL. The research boundary uses the harness's
    Dining chairs type shaped like the plan's Tables.
15. `DecimalListInput` shows "Not a number" for an entry that does not parse. The plan names only the
    min and max texts.
16. C24(b) is tested on `putFields` itself, in a search-folder test file.
17. C25(b)–(c) render `StartStep` directly with an `onField` spy. The row's outcome is stated as `onField(…)`, so the
    lane wire was not driven through `helpers.ts`. The phone list sends a value only when every non-blank entry is a
    number.
18. LC9 (c): for a guide length, a missing or unknown unit, or a bare number, fails with `expected a measurement`. A
    bad value inside a measurement keeps the Dimension's text. `tenths_in` is shared by the Dimension conversion and
    the length conversion; its output is unchanged.
19. C26(b)–(c) are a crate-internal test in `stages.rs`, because `descriptor` is `pub(crate)`. It drives the real
    `descriptor` → `schema_for` chain.
20. Guide file placement:
    - "A new core type" is a row of 04's Backend ↔ frontend table.
    - "A guide length" and "A new line rule" are new rows after the illustration-state row. They are not folded into
      an existing row.

## Deviations
These are perimeter edits forced by additions (constructors, registrations, existing fixtures) and re-derived
expectations. Production follows LC1–LC9.
1. `crates/testkit/tests/suite/illustrator/id2_guide.rs`: the fixture `custom.volume` is now a Dimension without unit
   lengths (a decimal is now eligible).
2. `core_type: 'dimension'` was added to fixtures in `ic2_guide_sets.test.tsx`, `id3_dimensions_section.test.tsx` and
   `id3_line_editor.test.tsx` (`DimensionFieldDto.core_type`).
3. `crates/illustrate/tests/engine/id1_render.rs` `id1_c13c`: the expected spots schema, the instruction and the
   `spots_input_text` arguments were re-derived from LC6 (d)–(e).
4. `DrawnLine` gained `group` and `total`: literals in `id1_render.rs`, `ic1_look.rs`, `cli.rs` and the layer tests.
5. `spots_input_text(.., &[])` in `id2_calls.rs` and `id2_runs.rs`. The part argument is `None` in `cr33_published.rs`
   and `id2_after.rs`.
6. `part: null` was added to TS `PlaceLine` fixtures (`ic1_large_view`, `ic4_place_points`, `id3_place_send_keep`).
7. Registration: `dimensionGuideDimensionField` and `dimensionGuideSetDimensionField` (U2's new guide writes) were added
   to the ACTION class in `apps/desktop/src/lib/query/readGuard.ts`, beside the guide's other writes. The closing gate's
   `cr30_read_guard` found them; they are committed with the close.

## Files changed
- **U1 (`d98fc80c`):**
  - Core: `crates/core/src/domain/attribute.rs`, `crates/core/src/mechanisms/{attribute_write, property_rules,
    sameness, values}.rs`, `crates/core/src/services/{attributes, property_rules, template_rules}.rs`.
  - Shopify: `crates/integrations/src/commerce/shopify/{adapter, type_map}.rs`.
  - Research: `crates/research/src/{browse.rs, rules/value_map.rs, rules/write_table.rs}`.
  - Desktop: `apps/desktop/src-tauri/src/commands/attributes.rs`, `bindings.ts`.
  - Tests: `crates/testkit/tests/suite/{cr34_decimal_list.rs (new), main.rs}`.
- **U2 (`7d93ace9`):**
  - Core: `crates/core/src/domain/{attribute, dimension_guide}.rs`, `crates/core/src/mechanisms/{lengths, mod}.rs`,
    `crates/core/src/ports/store.rs`, `crates/core/src/services/{attributes, dimension_guide}.rs`.
  - Infra and research: `crates/infra/src/sqlite/{guide, store}.rs`, `crates/research/src/illustrator/place.rs`.
  - Desktop: `apps/desktop/src-tauri/src/{commands/dimension_guide.rs, lib.rs}`, `DimensionsSection.tsx`,
    `services/dimensionGuide.ts`, `bindings.ts`.
  - Tests:
    - Rust: `crates/research/tests/engine/{cr34_lengths.rs (new), main.rs}`,
      `crates/testkit/tests/suite/{cr34_guide_fields.rs (new), main.rs, illustrator/id2_guide.rs}`.
    - Desktop: `cr34_guide_fields.test.tsx` (new), plus the 3 fixture tests named in the Deviations.
- **U3 (`35a80651`):**
  - Core: `crates/core/src/{domain, services}/dimension_guide.rs`.
  - Illustrate engine: `crates/illustrate/src/{cli, layer, lines, ports, spots}.rs`.
  - Research: `crates/research/src/{api_impl.rs, illustrator/{actions, api, place, run, trigger}.rs}`.
  - Desktop: `apps/desktop/src-tauri/src/commands/illustrations.rs`, `services/illustrations.ts`, `bindings.ts`.
  - Tests:
    - Illustrate: `crates/illustrate/tests/engine/{ic1_look, id1_render}.rs`.
    - Research: `crates/research/tests/engine/{cr34_parts.rs (new), cr33_published, id2_after, id2_calls, id2_runs,
      main}.rs`.
    - Suite: `crates/testkit/tests/suite/cr34_guide_fields.rs`.
    - Desktop: 3 workspace fixture tests.
- **U4 (`b0d273d5`):**
  - Rust: `crates/research/src/illustrator/{actions, api}.rs`, the illustrations command.
  - Desktop: `DimensionLineEditor.tsx`, `DimensionsSection.tsx`, `DimensionCard.tsx`, `PlacePoints.tsx`,
    `workspace.css`, `services/illustrations.ts`, `bindings.ts`.
  - Tests: `cr34_parts_editor.test.tsx` (new), `cr34_parts_points.test.tsx` (new), `cr34_parts.rs`.
- **U5 (`6d9c4470`):**
  - Form: `features/form/{CustomizeMode.tsx, MetafieldInput.tsx, kinds.ts, inputs/DecimalInput.tsx,
    inputs/DecimalListInput.tsx (new)}`.
  - Other screens: `features/search/SearchWindow.tsx`, `features/sessions/SessionProperties.tsx`,
    `features/settings/{ResearchSection, RuleConditions}.tsx`.
  - Phone: `phone/components/StartStep.tsx`, `phone/phone.css`, `crates/integrations/src/session_actions.rs`.
  - Tests (new): `cr34_decimal_list.test.tsx`, `cr34_put_fields.test.tsx`, `cr34_ai_filters.test.tsx`,
    `cr34_list_step.test.tsx`; plus `cr34_decimal_list.rs` (C25(a)).
- **U6 (`205b3c6d`):**
  - Research: `crates/research/src/{adapters/openai/schema.rs, rules/confidence.rs, rules/value_map.rs, stages.rs,
    writer/input.rs}`.
  - Tests: `crates/research/tests/engine/{cr34_research.rs (new), main.rs}`.
  - Guide: `docs/guide/{01_product, 02_architecture, 03_rules_and_principles, 04_change_impact}.md`.
- **Close:** `apps/desktop/src/lib/query/readGuard.ts` (Deviation 7),
  `docs/implementation/plans/CR34_lengths_in_cm.md` (Tracker line, Review log), this handoff.

No schema change, no new table, no migration. One rewritten SQL statement (`length_keys`, using IN subqueries)
passes CR32's plan check. No archgraph.

## Checkpoint SHA
- U1: `d98fc80c`
- U2: `7d93ace9`
- U3: `35a80651`
- U4: `b0d273d5`
- U5: `6d9c4470`
- U6: `205b3c6d`
- Close (tracker, review log, handoff): the `CHECKPOINT (not approved): CR34 close` commit after these.

## Stamp
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ok |
| `cargo test --workspace` | all green: suite 2288, research engine 508, illustrate engine 81, core lib 307, research lib 285 and the rest; 0 failed |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | clean |
| `tools/sidecar/build.sh --stub --test` | 5/5 passed |
| `cd apps/desktop && npm run typecheck` | clean |
| `npm test` | first run: 3 failed in `cr30_read_guard` (the two new guide services were unclassified); after classifying them, the file was re-run on its own: 15 passed. The rest: 273 files, 1957 tests passed |

No pre-existing failures.

## Manual try-out
On the work Mac, with its real data and the shop connected (the plan's "Manual try-out"):
1. Settings → Shop → refresh the shop's fields. A table's Extensions field is now editable (Details): one box per
   entry, Add and ×.
2. Settings → Dimensions: on each guide, use each row's "Field" picker to move Width, Height, Depth and Seat height to
   the `measurements` fields. Open a drawn session: its drawing is unchanged.
3. On a session, change a width by 1 cm. The drawing redraws at once with the new number in cm.
4. Settings → Shooting templates → Tables: add the extended-table shot. Then Settings → Dimensions → Tables: add a view
   from it and add Extensions. A "Repeated parts" line appears; set the part name `extension`, side Top, and the total
   if wanted.
5. On a table session with two extensions, type `50` and `50` in Extensions and take the extended shot.
6. The drawing shows two 50 cm segments along the top (and the total), and the card's caption reads
   "Extensions: 50 cm, 50 cm". If it says "Found 3 extensions, the field has 2", open Place points and place each
   extension's start and end.
7. Publish one test product. Its Extensions in the shop read 50, 50.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
