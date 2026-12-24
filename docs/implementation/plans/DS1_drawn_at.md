---
phase: DS1_drawn_at
title: Drawn at — each view's size fields stored, confirmed and suggested; one size function for Settings, the illustrator and measuring; scale groups and views seen from above
difficulty: high
projection: done (r0 2026-12-24 AMENDMENTS_REQUIRED, no owner cards; L1–L16 folded in Amendments v2 by the orchestrator; no new round)
depends_on: []
---
# DS1 — Drawn at (book `08D` §32B, MC-DI6 as amended, MC-DI7)

**Tracker:** APPROVED | 2026-12-24 | opus | re-review r2: B4-1 resolved (three test files only, no production change); named modules 89/89, clippy, fmt, typecheck green.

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

## Amendments v2 (projection r0, 2026-12-24; orchestrator; these win over the text above where they differ)
Source: `handoffs/reviewer/handoff_DS1_drawn_at_projection_r0.md` (L1–L16; no owner cards). Every proposed routing is
accepted; the binding wording:

- **L1.** PC-2 and Task 3: renaming an **Original** dimension's field changes the key, in the same transaction, in
  `dimension_guide_views` of the type **and** in `dimension_guide_set_changes` and `dimension_guide_set_views` of the
  type's sets. Renaming a set's own dimension changes that set's rows only. C8 gains the set case.
- **L2.** Task 4: a side whose total is 0 or less is `Missing` with that side's keys. C3 gains: horizontal
  `["extensions"]`, count 0 → `Missing([extensions])`. (Note for DS12: `size_filled` is per field; its gate uses
  `view_size` for this case.)
- **L3.** Task 4: a side's sum adds the **unrounded** centimetres and rounds once, half away from zero, to tenths.
  `field_tenths` is never added up. C3 gains: width 180.25, extensions `[45.25]` → 2255.
- **L4.** A valid count of 0 counts as 0 cm and wins over any stored entries. C3 gains: width 180, extensions
  `[45, 45]`, count 0, height 75 → 1800 × 750.
- **L5.** `ScaleGroup.view_ids` holds sized views only; a group with no sized view is not returned; an unsized detail view
  has no group (its caller keeps its proportions). Order: main, extended, then details in guide order. C5's exact
  outcomes are the projection's table (sideboard main 1600/710; extending table main 1800/900 and extended 2700/750;
  round table main 1200/1200).
- **L6 + L7 + L8 (new PC-5, the suggestion).** Per axis, first match:
  1. that axis's `extent` lines; with several, the largest value in the current item; without values a sum line before a
     plain one, then line order. A sum line suggests all its members;
  2. the outside, straight, non-`parts` lines on that axis: the largest value in the current item; no value anywhere →
     as with no item: line order (`position`, `id`); equal values → line order;
  3. vertical axis only: other views in guide order; the vertical side of their confirmed, measurable Drawn at, else what
     steps 1–2 give that view; the first whose keys all pass `mechanisms::dimension_guide::is_height`.
  In the suggestion "guide order" is line order; in `Missing` it is dimension order.
- **L9.** `drawn_at_view` answers: `drawn_at` = the stored value even when stale; `sizable` = `drawn_at` present and every
  key in the effective guide; `reason` = `null`, `not_confirmed` or `field_not_in_guide`; `follows_original` = true only
  for an Original view read in a set without its own Drawn at. New row **C7(b)** (service `drawn_at_view`): the active
  session's item is of the type shown, two example lines, the second in line order the larger → the second is suggested;
  the active item is of another type → the first; a confirmed view → sizable, no reason; the same view in a set that
  leaves its field out → not sizable, `field_not_in_guide`, stored sides still shown.
- **L10.** One core loader builds `FieldValues` (reads as `values_now`: cleared and invalid rows absent; units from the
  adapter's declared `unit_lengths_dmm`); DS6 and DS12 reuse it (DS6 Task 2 adjusted accordingly). If it needs a store
  method, `crates/core/src/ports/store.rs` and the sqlite store join the file list.
- **L11.** `replace` refuses a key that is not in the guide; `guide-show` leaves out a Drawn at that is not measurable.
- **L12.** C8 splits: **C8(a)** service: rename the Original's height field with a set that has its own Drawn at using it →
  both name the new key. **C8(b)** in `crates/research-tool/tests/tool/id2_guide.rs` (added to the file list): export and
  import → the same; an old file imported over a confirmed view → not confirmed. The guide used has no sum line.
- **L13.** `GuideViewDto` carries `drawn_at` as `Option` with `#[specta(optional)]`, like `count_key`.
- **C3 fixture.** The legacy case uses `{value: "1800", unit: "MILLIMETERS"}` with the adapter's declared lengths.
- **C6.** Replace the "both 80" case: a guide with only a front (width × height) and a top (width × depth) → the top is
  false; add a side (depth × height) → true.
- **Read guard.** Both new writes go in `readGuard.ts`'s write list beside `dimensionGuideViewUpdate`.
- **Delegated (L14–L16):** `None` on a set-added view un-confirms it; `set_restore` of a view also drops the set's Drawn
  at (recorded); signatures, the inner form of `FieldValues`, the query key and the ensure step's place
  (after `ensure_guide_set_tables`).
- **Backlog (not this phase):** a guide import sets every `count_key` to `None`, so after importing a table's guide a
  count of 0 no longer fills the extensions.

## Review log

- 2026-12-24 fix 1 (codex): Resolved review finding B4-1. Re-derived the three exact schema expectations in `p01_storage_identity` and the `dimension_guide_views` expectation in `id2_guide` to include the `drawn_at` column appended by `ensure_drawn_at_columns` (old: lists ended at `detail_of` / `count_changed`; new: `drawn_at` follows those columns). Listed the two generated rename statements in CR32: each table and scope is selected from the fixed three-table list in `guide.rs::dimension_field`, so the statements are bounded by that caller. No production code change; no additional assumptions or deviations.

- 2026-12-24 implement r1 (codex): Added per-view Drawn at to Original and set guides, an idempotent SQLite ensure, atomic key rename, the shared pure size and suggestion module, read/write commands and TypeScript bindings/query entry. All 12 criterion rows have boundary tests (7 suite, 4 core mechanism, 1 guide tool). Assumptions: a missing measurement key is refused with `InvalidValue` naming the key; `dimension_guide_drawn_at` includes the stored value beside its suggestion. The active item's present valid values choose a suggestion only when its item type matches the guide. `scale_groups` takes the caller's known list-field keys; it never infers a list from a current value. Deviation: the inherited `illustrator::ic2_sets::ic2_c1a_schema_and_reopen` expectation needed the new column names/order and is changed in its test file. The full workspace run reported the known camera process interaction and Apple Vision ANE sandbox failures plus that stale assertion; the assertion and all observed camera module files passed on direct rerun, as did targeted lint for changed crates, formatting, typecheck, app build and UI tests. No owner decision.
- 2026-12-24 review r1 (opus): **CHANGES_REQUESTED.**
  - **Perimeter.** It is the 25 declared paths (`3cbd41ef`).
  - **Verified correct.**
    - C1(a) and C1(b): the ensure step is idempotent, and the column is read and written in all four `guide.rs` paths.
    - C2(a) and C2(b): a set's value overrides the Original and can follow it again, and `set_view_update` keeps it.
    - C3: one rounding per side (L3), count 0 wins (L4), a side of 0 or less is Missing (L2), legacy units, and Missing
      in dimension order.
    - C4: PC-3 through `for_session`.
    - C5 and C6: groups follow §32B 4 and L5; seen-from-above compares keys against other exported views.
    - C7 and C7(b): the suggestion follows PC-5 (L6–L8), PC-4 holds, and `drawn_at_view` answers as L9 says.
    - C8(a) and C8(b): the rename covers the Original and the sets (L1) in one transaction; import and export, and L11.
    - Commands go through `guide_save` and `guide`; the read-guard classes are correct; L13 holds.
  - **Checks run.** `sheet::` 7/7, core 24/24, `ic2_sets` 27/27, tool 38/38. Clippy on the touched crates, fmt,
    typecheck and the query UI tests are green.
  - **Assumptions and constraints.** No assumption contradicts the book. H1–H8 hold.
  - **B4-1 (production).** The full suite is red because of DS1:
    - `p01_storage_identity::c1a` and `illustrator::id2_guide::id2_c1a`: their exact column lists lack `drawn_at`.
    - `cr32_query_plans` c1a, c2a, c2d and c2e: the two dynamic rename statements in `guide.rs::dimension_field` are
      neither explained nor listed.

    Fix: update the two column lists (re-derivation lines, master §4.4), and either list the two statements in CR32 or
    make them fixed statements. Files: `p01_storage_identity.rs`, `illustrator/id2_guide.rs`, `cr32_query_plans.rs`,
    and `guide.rs` only for the fixed-statements route.
  - The other full-run failures are the camera-process modules the stamp marks SANDBOX-ONLY, plus the mg7 timing test
    under load. They pass when rerun as modules.
  - **Backlog.** Six notes: the `.expect` on stored JSON, the PC-3 check written three times, a leftover "Changed" mark,
    the C5/C6 fixtures, `set_restore` not recorded, and H7 `"shopify"` in the loader.
- 2026-12-24 re-review r2 (opus): **APPROVED.**
  - **Perimeter.** `0b294d24` touches `p01_storage_identity.rs`, `illustrator/id2_guide.rs`, `cr32_query_plans.rs`, this
    plan's tracker and Review log, and the fix handoff. All are inside B4-1's allowed list. No production file changed.
  - **B4-1 resolved.** The column lists now hold `drawn_at` where `ensure_drawn_at_columns` puts it: after `detail_of` in
    the two view tables, and after `spec` / before `count_key` in set changes. Each has a DS1 comment. The CR32 listing
    is correct: `guide.rs::dimension_field` takes `{table}` from a literal three-table array and `{scope}` from a closed
    `match`, so no caller input reaches the statement.
  - **Checks run.** `suite -- p01_storage_identity:: illustrator::id2_guide:: cr32_query_plans:: sheet:: illustrator::ic2_sets::`
    89/89. `clippy -p psm-testkit --all-targets -D warnings`, `cargo fmt --check` and `npm run typecheck` are green.
  - No new finding. The r1 backlog notes stand.
