---
plan: CR11_all_fields_and_comparison
role: implement
round: 1
state: DONE
date: 2026-11-30
actor: codex (implementer Claude Opus 5.5, PSM_IMPLEMENTER=claude)
---
# CR11 — All fields and the side-by-side comparison: implement r1

## What was built
- **Every field in a set's conditions.** A set can now test every field of the item type's form: the built-in fields
  (Title, Description, Tags, Search title and description, Restoration done) and every shop field except photo lists.
  Every field offers **is any of**. Numbers, measurements and weights also keep is / at least / at most / between, and
  "is" stays first. The title is read from the item itself. A choice field shows its options as ticks and also takes
  typed values: a made-up option is stored, and it matches only items that really hold it. A yes/no field shows **Yes**
  and **No** ticks. Conditions stored earlier as "is yes" / "is no" show as the matching tick and keep working. A comma
  is a decimal sign ("1,5" is saved as 1.5). A typed value that is not a number says **Not a number**. If the shop's
  fields cannot be read, the conditions say **Fields could not be read** and "+ condition" is off.
- **Comparison rules per kind (core).** `mechanisms/property_rules.rs` has one `any_of` rule per kind:
  - texts, choices, URLs, colours and dates: compared by the name rule (`name_key`);
  - lists (multi-choice, tags): match when one element matches;
  - references: compared by their text;
  - yes/no: compared as yes/no;
  - numbers: each value compared as "is", with the unit rule for measurements;
  - money: compared by amount only.
- **Compare on a card.** Every card that is not left out has **Compare**. A dialog walks through three steps: an item type
  with a template, then the Original or one of its sets, then a shot (thumbnails). The chosen shot shows beside the
  card's own shot, the same size, each with its own crop and presets. It has a caption ("Dining chair · Original ·
  Corner") and a × to remove it.
  - It is stored per card per set and shows only while that set is open. It survives a restart.
  - It reads the compared shot live, so later edits of that shot show.
  - It goes away quietly when the compared template, set or shot, or the card itself, is deleted. This happens in the
    same transaction, so a reused container id never brings it back.
  - It is never read by sessions, placement or the phone.

## Tests → criterion rows
| Rows | Test |
|---|---|
| C1(a)–(b), C2(a)–(g), C3(a)–(d), C4(a)–(d), C8(a) | inline `crates/core/src/mechanisms/property_rules.rs` `cr11_c1a…`–`cr11_c8a…` (one test per row) |
| C5(a)–(c), C6(a), C7(a)–(d) | `crates/testkit/tests/suite/cr11_all_fields.rs` `cr11_c5a…`–`cr11_c7d…` |
| C9(a)–(b), C10(a)–(c), C11(a)–(b), C12(a)–(c), C13(a) | `apps/desktop/src/features/settings/__tests__/cr11_picker.test.tsx` |
| C14(a)–(d), C15(a)–(b), C16(a)–(d), C17(a) | `crates/testkit/tests/suite/cr11_comparisons.rs` |
| C18(a)–(c), C19(a)–(d) | `apps/desktop/src/features/settings/__tests__/cr11_compare.test.tsx` |

Earlier tests changed as the plan lists them:
- inline `cr8_c5d`: its third case was dropped.
- suite `cr8_c11a`: four cases were dropped; "not a number" and FEET stay.
- `cr8_c15c` was deleted.
- `cr9_c3c` and `cr9_c7b` were deleted.
- `cr9_c4a`'s options gained "is any of".

## Assumptions
1. `number_text` lives in `property_rules.rs`. The editor's `numberText` in `RuleConditions.tsx` does the same thing (a dot or one comma, sent with a dot).
2. A comparison's `other_set_name` is the set's `name`, else its stored `auto_name`, read as "New set" when empty or "New
   rule". The reason: the §4.12 constructor `new(store, clock, folder)` has no integration, so the service does not
   re-check whether the conditions are complete. If the compared set's conditions are no longer complete, it shows its
   last written name rather than "New set".
3. `other_shot.final_no` is the shot's number in its set (0 when left out). The picker labels a set's shots with it.
4. Picker details:
   - A typed value equal to an option (ignoring case) ticks that option instead of adding a chip.
   - "Not a number" clears at the next valid chip, or when the box is emptied.
   - The typed box sits after the ticks, with the placeholder "Type a value".
   - The ticks' group is labelled "Options of condition k". The typed box is "Value of condition k".
5. A card with a comparison spans two grid columns. Its two previews sit side by side, each half the card.
6. A failed comparison *write* shows the section's alert, like every other write. Only the *read* fails quietly (CP5).
7. Stored "is yes" / "is no" conditions are kept as they are until the next tick, which saves them as `any_of` (RE3 v7).

## Deviations
- `crates/testkit/tests/suite/p01_storage_identity.rs`: the exact table list gained `template_comparisons` and its
  columns. This is a construction-only edit that §3 and the plan name.
- No other file outside the declared perimeter.

## Files changed
- **U1:**
  - `crates/core/src/mechanisms/property_rules.rs`
  - `crates/core/src/services/property_rules.rs`
  - `crates/core/src/services/template_rules.rs`
  - `crates/testkit/tests/suite/cr11_all_fields.rs` (new)
  - `crates/testkit/tests/suite/cr8_template_rules.rs`
  - `crates/testkit/tests/suite/main.rs`
  - `docs/guide/02_architecture.md`
  - `docs/guide/04_change_impact.md`
- **U2:**
  - `apps/desktop/src/features/settings/RuleConditions.tsx`
  - `apps/desktop/src/features/settings/SetBar.tsx`
  - `apps/desktop/src/features/settings/__tests__/cr11_picker.test.tsx` (new)
  - `apps/desktop/src/features/settings/__tests__/cr9_rules_editor.test.tsx`
  - `docs/guide/01_product.md`
  - `docs/guide/02_architecture.md`
- **U3:**
  - `crates/core/src/domain/template.rs` (`CardRef`, `ComparisonView`)
  - `crates/core/src/ports/store.rs`
  - `crates/core/src/services/mod.rs`
  - `crates/core/src/services/template_comparisons.rs` (new)
  - `crates/infra/src/sqlite/ensure.rs`
  - `crates/infra/src/sqlite/store.rs`
  - `apps/desktop/src-tauri/src/commands/templates.rs`
  - `apps/desktop/src-tauri/src/lib.rs`
  - `apps/desktop/src/services/bindings.ts` (regenerated)
  - `apps/desktop/src/services/templateComparisons.ts` (new)
  - `crates/testkit/tests/suite/cr11_comparisons.rs` (new)
  - `crates/testkit/tests/suite/main.rs`
  - `crates/testkit/tests/suite/p01_storage_identity.rs`
  - `docs/guide/02_architecture.md`
  - `docs/guide/04_change_impact.md`
- **U4:**
  - `apps/desktop/src/features/settings/ComparePicker.tsx` (new)
  - `apps/desktop/src/features/settings/TemplatesSection.tsx`
  - `apps/desktop/src/features/settings/__tests__/cr11_compare.test.tsx` (new)
  - `apps/desktop/src/styles/globals.css`
  - `docs/guide/01_product.md`
  - `docs/guide/02_architecture.md`
- **Close:**
  - `docs/implementation/plans/CR11_all_fields_and_comparison.md` (Tracker line, Review log)
  - this handoff

Write perimeter: the files above only. No archgraph deltas. There are no mutation-probe files (flow.md: no mutation regime).

## Checkpoint SHA
- U1 `1d6cdc84`
- U2 `b4f059cf`
- U3 `096261b5`
- U4 `4d8d13ba`
- close: the `CHECKPOINT (not approved): CR11 implement r1 close` commit that contains this file.

## Stamp
| Command | Result |
|---|---|
| Unit tests: `cargo test -p psm-core --lib mechanisms::property_rules::` | 44 passed |
| Unit tests: `cargo test -p psm-testkit --test suite -- cr11_all_fields:: cr8_template_rules:: cr8_rules_in_session::` | 42 passed |
| Unit tests: `cargo test -p psm-testkit --test suite -- cr11_comparisons:: cr8_template_rules:: p01_storage_identity::` | 46 passed |
| Unit tests: `npx vitest run src/features/settings` (after U4) | 35 files / 203 passed |
| Closing gate: `cd apps/desktop && npm run build` | built |
| Closing gate: `cargo test --workspace` | exit 0; 3051 passed, 0 failed |
| Closing gate: `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| Closing gate: `cargo fmt --all -- --check` | clean |
| Closing gate: `tools/sidecar/build.sh --stub --test` | 2/2 passed |
| Closing gate: `cd apps/desktop && npm run typecheck` | clean |
| Closing gate: `npm test` | 196 files / 1433 passed |

No earlier failures were seen.

## Manual try-out
1. Settings → Shooting templates → **Armchairs** → open **Sets** in the set bar → **+ condition**. The property list
   shows every form field (Title, Tags, Restoration done …) but no photo list.
2. Choose a choice field. Its options are ticks. Type a value that is not an option and press Enter: it becomes a chip
   with ×.
3. Choose a number field and type **1,5**. It is saved as 1.5. Choose "is any of" on it, type "abc" and press Enter:
   the row says "Not a number".
4. Choose a yes/no field: it shows **Yes** and **No** ticks and no typed box.
5. With no shop connected, the conditions say **Fields could not be read**.
6. On the Armchairs Original, shot 2, press **Compare** → **Dining chair** → **Original** → shot 3. The two shots show
   side by side. Change shot 2's zoom and crop to match.
7. Quit and reopen the app: the comparison is still there. Press × on it: it goes. Open Dining chair: its template is
   unchanged.
8. In "Sets", compare a shot with a dining-chair set's shot. It shows only while "Sets" is open.
9. Delete the dining-chair shot you compared with. The comparison disappears without a message.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
