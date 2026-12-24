---
phase: DS1_drawn_at
title: Drawn at — each view's size fields stored, confirmed and suggested; one size function for Settings, the illustrator and measuring; scale groups and views seen from above
difficulty: high
projection: yes
depends_on: []
---
# DS1 — Drawn at (book `08D` §32B, MC-DI6 as amended, MC-DI7)

**Tracker:** NOT_STARTED

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: none; books 08D and 10I RATIFIED.)

## Goal
A view stores which measurement fields give its width and its height. One pure module answers a view's size in tenths of a
centimetre, what is missing, its scale group, and whether it is seen from above. Settings can read a suggestion and store a
confirmation.
**Not here:** the Settings screen (DS2); any use by the illustrator (DS6, DS7) or by measuring (DS11, DS12); a migration of
present guides (nothing is confirmed without the owner, §32B point 7).

## Read first
`flow.md` §4, §4A · `master_plan_sheet.md` §3–§5 · book `08D` §32A MC-DI6 ("The number", "A list counted as 0", "Missing"),
MC-DI7, §32B, §19 · book `10G` §11 · `crates/core/src/domain/dimension_guide.rs`,
`crates/core/src/mechanisms/{dimension_guide.rs (effective, marked), lengths.rs}`,
`crates/core/src/services/dimension_guide.rs` (`view_update`, `set_view_update`, `dimension_field`, `replace`),
`crates/infra/src/sqlite/{ensure.rs, guide.rs}`, `crates/research/src/illustrator/place.rs` (`sum_value`, `label_for`,
`line_cm`: read only), `crates/research-tool/src/guide.rs`, `apps/desktop/src-tauri/src/commands/dimension_guide.rs`.

## Files expected to change
`crates/core/src/domain/dimension_guide.rs`, `crates/core/src/mechanisms/{mod.rs, dimension_guide.rs}`,
`crates/core/src/mechanisms/drawing_size.rs` (new), `crates/core/src/services/dimension_guide.rs`,
`crates/infra/src/sqlite/{ensure.rs, guide.rs}`, `crates/research-tool/src/guide.rs`,
`apps/desktop/src-tauri/src/commands/dimension_guide.rs`, `apps/desktop/src-tauri/src/lib.rs`,
`apps/desktop/src/services/{bindings.ts, dimensionGuide.ts}`, `apps/desktop/src/lib/query/{keys.ts, reads.ts, readGuard.ts}`,
`crates/testkit/tests/suite/main.rs`, `crates/testkit/tests/suite/p01_storage_identity.rs`,
`crates/testkit/tests/suite/sheet/{mod.rs, fixtures.rs, ds1_drawn_at.rs}` (new), `docs/guide/{02_architecture.md,
03_rules_and_principles.md, 04_change_impact.md}`. Also every test or fixture that writes a `GuideView` literal (Rust or
TypeScript): add the field only.

## Core mechanisms (the only functions that may have unit tests)
`mechanisms/drawing_size.rs`: `field_tenths`, `size_filled`, `view_size`, `exported_views`, `scale_groups`,
`seen_from_above`, `suggest_drawn_at`.

## Tasks (in order)
1. Storage: the three `drawn_at` columns; read and write in `guide.rs`; `effective` takes a set's `drawn_at` when present;
   `marked` marks such a view changed.
2. Service: `view_drawn_at_set`, `set_view_drawn_at_set`. Each key must be a dimension of that scope's guide, no key twice on
   one side, and neither side empty. `None` un-confirms the Original, or makes the set follow it. `set_view_update` must
   keep a stored `drawn_at` (today it drops and rewrites the view's change row).
3. `dimension_field` renames the key in the same scope's Drawn at (PC-2). `replace` checks and carries it. The guide file of
   `research-tool` gains `drawn_at` (absent = not confirmed).
4. `drawing_size.rs`. `view_size` answers `NotSet` for `drawn_at = None` and for a key outside the effective guide (PC-3).
   A scalar field must be above 0; a list is the sum of its entries, or 0 when its count field holds a valid 0. `Missing`
   names keys in guide order, each once.
5. The suggestion of §32B point 2, per axis; the "current item" is PC-4.
6. The three commands (§4.5); the two writes go through `guide_save`. Bindings, read guard (`dimension_guide_drawn_at` =
   READ). Guide.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| DS1·C1(a) | service + SQLite file, reopened | confirm the sideboard front as width × height | the reopened guide has `drawn_at` {`["width"]`, `["height"]`}; other views `None` | §32B 1–2 |
| DS1·C1(b) | open of a database whose three tables lack the column | opened twice | columns there, every view not confirmed, second open changes nothing | §32B 7, master §4.4 |
| DS1·C2(a) | service | a set confirms the top view as width × width | the set's effective guide has it; the Original and other sets are unchanged; `None` makes the set follow the Original again | §32B 1 |
| DS1·C2(b) | service | the set has another shot for that view; change the Drawn at, then the shot | each change keeps the other | §32B 1, 10G §11 |
| DS1·C3 | `view_size` (table) | front 160 × 71; extended (width + extensions) with `[45, 45]`; count 0 and no list; width as legacy `{value: "1800", unit: "mm"}`; extensions empty with count empty; width 0; unknown unit | 1600 × 710; 2700 × 750; 1800 × 750; 1800 × 750; `Missing([extensions])`; `Missing([width])`; `Missing([width])` | MC-DI6 |
| DS1·C4 | `view_size` on `for_session`'s guide | not confirmed; confirmed; a set that leaves `extensions` out | `NotSet`; sized; `NotSet` for that set only, and sized again when it is brought back | §32B 2, PC-3 |
| DS1·C5 | `scale_groups` (table) | the three fixtures; a detail view; an unsized front | groups, widest and tallest as `master_plan_sheet.md` §4.6; the detail view a group of its own; an unsized view does not count | MC-DI7, §32B 4 |
| DS1·C6 | `seen_from_above` (table) | sideboard, table and round table; `depth` and `width` both 80; a top view whose side view a set leaves out | top views true, all others false; equal values with other keys false; false in that set | MC-DI7, §32B 4, M-DI9 |
| DS1·C7 | `suggest_drawn_at` (table) | an `extent` width line; two example lines of 160 and 40; the same with no item; a side view with no height line | that line's field; the 160 field; the first in guide order; the height field another view uses, and the axis is empty if none has one | §32B 2 |
| DS1·C8 | service and the guide file | rename the height dimension's field; export and import; import an old file | the Drawn at names the new key; it comes back the same; views not confirmed | PC-2, §19 |

## Delegated choices (decide the smallest option; record under Assumptions)
- The refusal text for a key that is not a measurement of the type (`InvalidValue`).
- Whether `dimension_guide_drawn_at` returns values beside the suggestion.

## Manual try-out
Nothing on screen. DS2 shows it.

## Guide files
`02_architecture.md` (§Dimension illustrator), `03_rules_and_principles.md` (one size function), `04_change_impact.md` (a
row: Drawn at and `drawing_size.rs` ↔ Settings, illustrator, measuring gate; the row "guide tables").

## Notes
- `line_cm` and `entries_cm` answer nothing for legacy values and are not used here (MC-DI6).
- The rule for "missing" is per field, not per sum: width filled and extensions empty is missing, never the closed table.

## Review log
