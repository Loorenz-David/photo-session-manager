---
plan: DS2_drawn_at_settings
role: implement
round: 1
state: DONE
date: 2026-12-24
actor: opus
---
# Handoff — DS2 Drawn at in Settings, implement round 1

Gate: intention RATIFIED (2026-10-24); `plans/DS1_drawn_at.md` Tracker APPROVED (2026-12-24); DS2 was NOT_STARTED.

## What was built
- **A view's size on its page.** Settings › Dimensions › Views, under the view's header: **Drawn at: [horizontal] ×
  [vertical]**. Each side opens a menu: "One measurement" (Width, Height, Depth, …) or "A sum" ("+ Extensions" adds a
  measurement to the side, or takes it out). The side reads "Width + Extensions" for a sum, "Choose…" when empty.
- **Not confirmed yet:** the sides are already filled with the app's suggestion, the row says **"Confirm this view's
  size"**, and **Confirm** saves it in one press. A side with no suggestion is empty and Confirm stays off until a
  measurement is chosen. Nothing is saved before Confirm.
- **Confirmed:** any change of a side saves by itself, like the rest of the page (no Save button). A side always keeps
  at least one measurement.
- **In a set:** "Same as the Original" while the set uses the Original's size; changing a side gives the set its own
  ("Changed in this set") with **"Use the Original's size"** to go back.
- **Undo (⌘Z / Undo):** a confirm goes back to not confirmed; a change goes back to the sides before; in a set, a
  change made from the Original's size goes back to following the Original.
- **The view list (drawer)** adds "Size to confirm" to an exported view (on a shot, not a detail) whose size is not
  confirmed. Detail views and views without a shot are never marked.
- The size fields are never drawn: confirming changes no line.

## Tests → criterion rows
| Row | Test (file) |
|---|---|
| DS2·C1(a) | `ds2_c1a_unconfirmed_front_view_shows_the_suggestion_and_asks_to_confirm` (`apps/desktop/src/features/settings/__tests__/ds2_drawn_at.test.tsx`) |
| DS2·C1(b) | `ds2_c1b_confirm_saves_width_and_height_and_the_sentence_goes_with_the_answer` (same) |
| DS2·C2 | `ds2_c2_horizontal_side_made_width_plus_extensions_is_one_save_and_reads_as_the_sum` (same) |
| DS2·C3 | `ds2_c3_side_without_suggestion_is_empty_and_confirm_waits_until_height_is_chosen` (same) |
| DS2·C4 | `ds2_c4_set_follows_the_original_then_has_its_own_vertical_side_then_goes_back` (`ds2_drawn_at_sets.test.tsx`) |
| DS2·C5 | `ds2_c5a_confirm_then_command_z_is_back_to_not_confirmed`, `ds2_c5b_change_then_command_z_is_back_to_the_earlier_sides` (`ds2_drawn_at.test.tsx`) |
| DS2·C6 | `ds2_c6_only_the_unconfirmed_exported_view_is_marked_in_the_list` (same; `<SettingsPage />` drawer) |
| DS2·C7 | `ds2_c7_confirming_a_size_leaves_the_views_lines_as_they_were` (same) |
| Core mechanism `guideUndo.ts` | `ds2_c5_confirmed_size_is_undone_to_not_confirmed`, `ds2_c5_changed_size_is_undone_to_the_sides_before`, `ds2_c5_in_a_set_a_view_that_followed_the_original_follows_it_again` (`dimensions/__tests__/guideUndo.test.ts`) |

## Assumptions
1. **The sum control** (delegated): each side is a kit `Menu` with two groups, "One measurement" (replaces the side)
   and "A sum" ("+ <name>", adds or removes a member). Toggling alone would have saved an unwanted sum midway when the
   owner only swaps one field on a confirmed view.
2. **The list mark** (delegated): text added to the drawer row's sub line, "Shot 2 · Side · Size to confirm". The kit's
   rich row has no mark slot and the kit (`SettingsNav.tsx`) is outside the perimeter.
3. **"Exported" for the mark** is read in TypeScript as "the view is on a shot and is not a detail" (as
   `drawing_size.rs` `exported_views`), because `dimension_guide_drawn_at` answers `sizable` but not "exported", and Rust
   was outside the perimeter. This is not one of the four questions PC-1 reserves for `drawing_size.rs` (size, filled,
   scale group, seen from above); if the reviewer reads it as one, the fix is an `exported` field on the read.
4. **Detail views** show the same row and the same sentence (§32B point 5: they may have a Drawn at); only the list
   never marks them.
5. **PC-3:** a view whose stored Drawn at names a measurement the guide no longer has counts as not confirmed: the row
   shows the suggestion with Confirm (the stored value is kept until Confirm).
6. **Words not in the book:** "Same as the Original" (the plan's), "Changed in this set" (the page's set mark),
   "Use the Original's size" (after "Use the Original's shot"), "Size to confirm", "One measurement", "A sum",
   "Choose…".
7. In a set, whether the view followed the Original before a change is read fresh in the change's turn
   (`freshRead(reads.dimensionDrawnAt)`), so its undo is right even after quick successive changes.

## Deviations
- Tracker actor written as `opus` (the session ran on Claude Opus per the plan's `implementer: opus`), not `codex` as
  the prompt template says.
- No change to `lib/query` was needed: DS1 had already added `reads.dimensionDrawnAt` / `qk.dimensionDrawnAt` and the
  read-guard classes.
- `va3b_fixture.tsx` answers `dimensionGuideDrawnAt` with `[]` by default, so the older Views and drawer tests render no
  Drawn at row and no mark; DS2's tests opt in with `installDrawnAt`. **No older test's expected outcome changed**
  (no declared re-derivation).

## Files changed
Write perimeter (all inside the plan's list):
- `apps/desktop/src/features/settings/dimensions/DrawnAtRow.tsx` (new)
- `apps/desktop/src/features/settings/dimensions/ViewsPage.tsx`
- `apps/desktop/src/features/settings/dimensions/guideUndo.ts`
- `apps/desktop/src/features/settings/dimensions/words.ts`
- `apps/desktop/src/features/settings/dimensions/useDimensionsNav.ts`
- `apps/desktop/src/features/settings/__tests__/ds2_drawn_at.test.tsx` (new)
- `apps/desktop/src/features/settings/__tests__/ds2_drawn_at_sets.test.tsx` (new)
- `apps/desktop/src/features/settings/__tests__/va3b_fixture.tsx`
- `apps/desktop/src/features/settings/__tests__/va3b_mocks.ts`
- `apps/desktop/src/features/settings/dimensions/__tests__/guideUndo.test.ts`
- `docs/guide/02_architecture.md`, `docs/guide/04_change_impact.md`
- `docs/implementation/plans/DS2_drawn_at_settings.md` (Tracker line, Review log)
- this handoff

No Rust, no bindings, no stored state, no archgraph. No mutation-probe files (flow.md: regime off).

## Checkpoint SHA
The one commit `CHECKPOINT (not approved): DS2 drawn_at_settings implement r1` on `feature/drawing-sheet`, parent
`85f0c471`. This handoff is inside that commit, so it cannot hold its own SHA; `git log -1 --grep "DS2 drawn_at_settings implement r1"`
finds it, and the session's final message gives it.

## Stamp
Closing gate, once, one command after the other (2026-12-24):
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | built (the usual chunk-size warning only) |
| `cargo test --workspace --no-fail-fast` | every target green except `psm-testkit --test suite`: 3 034 passed, 102 failed, 552.9 s. All 102 in the known modules (master_plan_sheet §7): `p42_camera_runtime` 1, `p45_sidecar_and_protocol` 4, `p46_direct_camera_adapter` 22, `p48_camera_ownership` 30, `p49_capture_one_alongside` 1, `p50_camera_settings_and_support` 15, `p51b_fingerprint_exact_confirm` 4, `p53_camera_upload_and_log` 1, `p54_camera_cable_and_take_back` 6, `p55_camera_setup_polish` 2, `p57_camera_auto_take_back_and_run2_fixes` 6, `p60_take_back_and_self_healing` 5, `p63_final_check_fixes` 2, `ucn_settings_log` 3 |
| the same 14 modules alone, directly after (`cargo test -p psm-testkit --test suite -- <module>:: …`) | 170 passed, 0 failed (27 s), so they count as the known failure. `p42_camera_runtime` is a camera module just outside the named p45–p63 range; it passed alone too |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `cd apps/desktop && npm run typecheck` | exit 0 |
| `npm test` | 389 files, 2 676 tests passed |

While working: `npx vitest run src/features/settings src/features/measuring` 94 files / 547 tests passed;
`guideUndo.test.ts` 9 passed. This phase changed no Rust file, so no cargo module was run before the gate.

## Manual try-out
Dev app on scratch data: `cd apps/desktop && PSM_DATA_DIR=$HOME/psm-sheet-dev npm run tauri -- dev`.
1. Settings › Dimensions; pick a type (e.g. a sideboard). In the drawer, views on a shot whose size is not confirmed
   read "… · Size to confirm".
2. Open the front view: under the header, **Drawn at: Width × Height** with "Confirm this view's size". Press
   **Confirm**: the sentence goes, and the drawer's mark for that view goes.
3. Do the side view (Depth × Height) and the top view (Width × Depth), changing a side from its menu if the suggestion
   is wrong before confirming.
4. Open an extending table's extended view, open the first side's menu and choose **+ Extensions**: it reads
   "Width + Extensions" and is saved by itself (or confirmed, if it was not yet).
5. Press ⌘Z: the last change goes back. The drawing's lines never changed.
6. With a set chosen in the header's "Set" select: the row says "Same as the Original"; change a side → "Changed in
   this set"; **Use the Original's size** goes back.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
