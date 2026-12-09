---
plan: VA1_kit_and_shell
role: implement
round: 1
state: DONE
date: 2026-12-09
actor: claude-fable
---
# VA1 — The Settings kit and shell — implement r1

All three units built in order, each with its checkpoint commit; the closing gate ran once and is green. Tracker:
`IMPLEMENTED` (actor written as `codex`, as the prompt asks; the session ran on Claude Fable, `implementer: fable`).
**Nothing was looked at in a real window by this session**: the tests run in jsdom, which has no layout, and the app
was not started. How it looks (the 924 × 640 budget, the slide, the dark values) is checked by the try-out below.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## What was built
- **Settings opens in the new frame (U3).** The app's header as before, then a left column listing every category in
  today's order (Capture One … Illustrator; Research, Writer, AI spending and Illustrator only when research is set up)
  and the chosen category's page beside it, using the rest of the window. Every page is the old one, unchanged:
  Capture One, Camera, Export and previews and Shopify still share one form with the Save button at the bottom and the
  "unsaved changes" question; the others save by themselves as today. Links that open Settings on a category (Labels,
  the conversations panel → Pricing) work as before. The column can slide to a second level for a category with
  sub-pages (back row, title, item-type picker, rows with counts, a group label, rows with a sub line, "+ New …"); no
  category uses it yet (Dimensions is the first, next milestone).
- **The shared kit (U1, U2).** One set of parts for every later Settings page, in `components/settings-kit/`: quiet,
  primary and red text buttons; the two selects (they can show a picture per option, for shot pickers); the segmented
  control; the switch; the popover menu with a footnote; the disclosure for advanced settings; the 560 px dialog; the
  label/value form grid; the page header with a title you rename in place; the undo button and the save status; the
  side-panel list with state dots; the chequered canvas stage with its generating / failed / empty / ready states.
- **Always saved, ⌘Z (U2).** The two helpers redesigned pages will use: the save status (Saving… / Saved / Undone /
  Not saved with Retry) and the undo stack (one change at a time, up to 40, ⌘Z outside text fields). No page uses them
  yet.
- **The app-wide Assistant (U3).** Mounted once for the window, bottom right. It shows nothing until a page registers
  with it, so no round button appears anywhere yet. When a page does: a round button with a count of what waits and a
  small pill naming the newest waiting item; a card that opens when you select something on the page or click the pill
  or the button, and stays open until you minimise it. It never opens by itself because something waits.
- **Toasts** now sit a little higher (80 px from the bottom) on every screen, so they will not cover the Assistant.
- **The guide** (`docs/guide/02`, `03`, `04`) describes the kit, the shell, the Assistant and what must change together.

## Tests → criterion rows
42 rows, 42 tests, one per row, at the rendered component (Testing Library). All in
`apps/desktop/src/components/settings-kit/__tests__/`.

| Row | Test | File | Asserts the row's shape? |
|---|---|---|---|
| VA1·C1(a) | `va1_c1a_segmented_shows_its_value` | va1_controls | yes |
| VA1·C1(b) | `va1_c1b_segmented_changes_once_and_not_for_its_own_value` | va1_controls | yes |
| VA1·C2(a) | `va1_c2a_switch_is_named_by_its_label_and_answers_the_new_state` | va1_controls | yes |
| VA1·C3(a) | `va1_c3a_menu_opens_and_picks` | va1_controls | yes |
| VA1·C3(b) | `va1_c3b_menu_closes_on_escape` | va1_controls | yes |
| VA1·C3(c) | `va1_c3c_a_disabled_item_answers_nothing` | va1_controls | yes |
| VA1·C4(a) | `va1_c4a_disclosure_reveals_its_body` | va1_controls | yes ("not visible" = absent or hidden) |
| VA1·C5(a) | `va1_c5a_quiet_select_shows_each_options_image` | va1_controls | yes |
| VA1·C5(b) | `va1_c5b_quiet_and_field_selects_answer_the_chosen_value` | va1_controls | yes |
| VA1·C6(a) | `va1_c6a_dialog_is_named_by_its_title_and_closes_on_escape` | va1_controls | yes |
| VA1·C6(b) | `va1_c6b_the_three_buttons` | va1_controls | yes |
| VA1·C7(a) | `va1_c7a_form_grid_labels_its_controls` | va1_controls | yes |
| VA1·C7(b) | `va1_c7b_the_kit_exports_every_control` | va1_controls | yes |
| VA1·C8(a) | `va1_c8a_the_title_renames_on_enter` | va1_containers | yes |
| VA1·C8(b) | `va1_c8b_escape_and_an_empty_name_put_the_saved_one_back` | va1_containers | yes |
| VA1·C8(c) | `va1_c8c_a_pause_in_typing_saves_once` | va1_containers | yes (nothing at 599 ms, once at 600 ms, not again on blur) |
| VA1·C9(a) | `va1_c9a_saving_then_saved` | va1_containers | yes |
| VA1·C9(b) | `va1_c9b_two_saves_that_overlap` | va1_containers | yes |
| VA1·C9(c) | `va1_c9c_a_failed_save_and_its_retry` | va1_containers | yes |
| VA1·C10(a) | `va1_c10a_undo_the_last_change` | va1_containers | yes |
| VA1·C10(b) | `va1_c10b_at_most_forty_changes` | va1_containers | yes (order 41 → 2, entry 1 never) |
| VA1·C10(c) | `va1_c10c_command_z_outside_a_field` | va1_containers | yes |
| VA1·C10(d) | `va1_c10d_a_failed_undo_is_not_put_back` | va1_containers | yes |
| VA1·C10(e) | `va1_c10e_clear_empties_the_stack` | va1_containers | yes |
| VA1·C11(a) | `va1_c11a_item_list` | va1_containers | yes |
| VA1·C12(a) | `va1_c12a_canvas_stage_states` | va1_containers | yes |
| VA1·C12(b) | `va1_c12b_the_kit_exports_the_containers_and_hooks` | va1_containers | yes |
| VA1·C13(a) | `va1_c13a_level_one_lists_every_category` | va1_shell | yes (13 with research, 9 without) |
| VA1·C13(b) | `va1_c13b_an_old_page_in_the_slot` | va1_shell | yes |
| VA1·C13(c) | `va1_c13c_opened_on_a_section` | va1_shell | yes |
| VA1·C14(a) | `va1_c14a_level_two_drill_down` | va1_shell | yes |
| VA1·C14(b) | `va1_c14b_level_two_actions` | va1_shell | yes |
| VA1·C14(c) | `va1_c14c_the_scope_picker` | va1_shell | yes |
| VA1·C14(d) | `va1_c14d_back_to_level_one` | va1_shell | yes |
| VA1·C15(a) | `va1_c15a_no_registration_no_assistant` | va1_assistant | yes |
| VA1·C15(b) | `va1_c15b_mounted_once_for_two_pages` | va1_assistant | yes |
| VA1·C16(a) | `va1_c16a_badge_and_pill` | va1_assistant | yes |
| VA1·C16(b) | `va1_c16b_the_pill_selects_on_its_page` | va1_assistant | yes |
| VA1·C16(c) | `va1_c16c_never_forced_open` | va1_assistant | yes |
| VA1·C16(d) | `va1_c16d_opens_on_selection_and_folds` | va1_assistant | yes |
| VA1·C16(e) | `va1_c16e_unavailable_and_nothing_selected` | va1_assistant | yes |
| VA1·C17(a) | `va1_c17a_a_page_that_leaves_unregisters` | va1_assistant | yes |

Core mechanisms (`useUndoStack`, `useSaveStatus`, the Assistant's aggregation) are covered by rows C9, C10, C16 at the
rendered parts, as the plan says; no other unit test was written. No red baseline was recorded before the production
code (the tests were written with each unit).

**Declared re-derivations** (same assertions, the kit's nav instead of the deleted component):
`features/settings/__tests__/c1_pricing_settings.test.tsx` (`c1_c20a`), `w4_writer_settings.test.tsx` (`w4_c6a`). No
test read a class name of the old nav.

## Assumptions
Each is the smallest option the book and the plan allow; the full list with reasons is in the plan's Review log.
1. `SettingsShell` is the frame only (`{header, nav, children}`, the plan's task 3); the chosen category stays in
   `SettingsPage`. SH.1's "owns the routing state" waits for the first Level 2 (VA2).
2. `LegacyPages` holds the old form with its state (Save, the camera login, the leave guard and its dialog), moved
   unchanged; `SettingsPage` keeps the category, the "open on a section" listener and the loading state.
3. `useUndoStack(save)` takes the page's save status, so an undo shows `Undone` or `Not saved`. A failed undo has no
   `Retry` (its entry is dropped, UD.2).
4. Saves that overlap are one batch: `Not saved` if any of them failed; the next save starts fresh.
5. `PageHeader` has a `source` slot (the design's left-hand select) besides its right-hand `children`. The title shows a
   new name at once and follows the page's value when that changes.
6. `Switch`'s label is optional (a form row's label names it); selects and `Segmented` accept an `id`.
7. `ItemList`: no reorder arrows or `×` (not in the plan's row shape); a row's action is a separate button.
8. `CanvasStage` shows its content and tools only when ready; the hint when ready or empty.
9. The Assistant's state is one per window; a page can register `null` (no assistant yet).
10. A page that opens with something already selected does not open the card; the round button opens it too.
11. Esc folds the open card first (unless a menu, list or dialog is open); a second Esc goes back as before.
12. The pill shows whenever the Assistant is folded and something waits.
13. Dark theme values for the kit's fills were chosen here (the design is light only).
14. Old pages keep their own widths in the slot, with a 32 px side margin; the old centred column is gone.
15. Toasts sit 80 px from the bottom on every screen, also while no Assistant shows.
16. The second level's title is a heading; the back row is named `Settings`.

## Deviations
None from the plan's file perimeter.
- `QuietSelect.tsx` also exports the shared `KitSelect` that `FieldSelect.tsx` wraps (one select, two looks).
- `globals.css`: `.settings-layout` and the old nav's media query went with the `.settings-nav` rules (same block, dead
  once the old nav is gone); `.settings-panes` stays.
- `features/settings/SettingsNav.tsx` lost its `sections` list (now `CATEGORIES` in `categories.tsx`).
- No Rust file changed, so the closing gate is the plan's three commands.

## Files changed
New:
- `apps/desktop/src/components/settings-kit/`: `index.ts`, `kit.css`, `buttons.tsx`, `QuietSelect.tsx`,
  `FieldSelect.tsx`, `Segmented.tsx`, `Switch.tsx`, `Menu.tsx`, `Disclosure.tsx`, `Dialog.tsx`, `FormGrid.tsx` (U1);
  `PageHeader.tsx`, `SaveStatus.tsx`, `UndoButton.tsx`, `useSaveStatus.ts`, `useUndoStack.ts`, `ItemList.tsx`,
  `CanvasStage.tsx` (U2); `SettingsNav.tsx`, `SettingsShell.tsx`, `Assistant.tsx`, `AssistantProvider.tsx` (U3)
- `apps/desktop/src/components/settings-kit/__tests__/`: `va1_controls.test.tsx`, `va1_containers.test.tsx`,
  `va1_shell.test.tsx`, `va1_assistant.test.tsx`
- `apps/desktop/src/features/settings/categories.tsx`, `apps/desktop/src/features/settings/LegacyPages.tsx`

Edited:
- `apps/desktop/src/features/settings/SettingsPage.tsx` (renders the shell; the form moved to `LegacyPages`)
- `apps/desktop/src/features/settings/SettingsNav.tsx` (component and list removed; helpers and type kept)
- `apps/desktop/src/App.tsx` (`AssistantProvider` + `<Assistant />` in `withConversations`; `TOAST_OFFSET`)
- `apps/desktop/src/styles/globals.css` (old nav rules removed)
- `apps/desktop/src/features/settings/__tests__/c1_pricing_settings.test.tsx`, `w4_writer_settings.test.tsx`
  (declared re-derivations)
- `docs/guide/02_architecture.md`, `docs/guide/03_rules_and_principles.md`, `docs/guide/04_change_impact.md`
- `docs/implementation/plans/VA1_kit_and_shell.md` (Tracker line, Review log)
- this handoff

No mutation probes (the regime is off). No architecture-graph delta (none in this project). No file outside the list.

## Checkpoint SHA
| Unit | Commit |
|---|---|
| U1 — the controls | `b3e388da` |
| U2 — the containers and helpers | `0c7c8484` |
| U3 — the shell, the Assistant, the guide, tracker and Review log | `3c6bf70a` |
| close — this handoff | the commit after `3c6bf70a` (`CHECKPOINT (not approved): VA1 close`) |

## Stamp
Tree: `3c6bf70a` (branch `feature/settings-kit`); the gate ran on that tree's code before the commit, once, one command
after the other, from `apps/desktop`.
| Command | Result |
|---|---|
| `npm run build` | ok (tsc + vite build; the existing chunk-size warning only) |
| `npm run typecheck` | ok |
| `npm test` | 281 files, 2018 tests, all passed, 32 s |
| Unit command (U3): `npx vitest run src/components/settings-kit src/features/settings src/features/labels src/features/conversations` | 81 files, 584 tests, all passed |

No pre-existing failure. The Rust suite, clippy and fmt were not run (no Rust file changed; plan's Closing gate).

## Manual try-out
On the work Mac, with its real data (no cost): `cd apps/desktop && npm run tauri -- dev`.
1. Open Settings. The left column lists every category as before, each with a small `›`; each opens its page as before.
   Capture One, Camera, Export and previews and Shopify keep the Save button at the bottom; the others save by
   themselves.
2. Make the window as small as it goes (about 924 × 640): nothing is cut off at the right; a long page scrolls down,
   not sideways; the left column stays in place while the page scrolls.
3. Labels → a label's "Pricing settings" link (or the conversations panel's) still opens Settings on Pricing.
4. No round Assistant button shows anywhere yet (no page uses it until the Views page).
5. Change a Shopify value, then click Health: the "unsaved changes" question still appears.
6. Trigger any toast (save Settings): it appears a little higher than before, bottom right.
7. Switch to the dark theme and open Settings: the column's hover and selected fills should read well (these dark
   values were chosen in this session, not by the design).

## For the orchestrator
- **Not seen on screen.** Steps 1, 2 and 7 are the first time this layout meets a real window; if something is off it
  is a CSS correction in `kit.css`, not a behaviour change.
- **A select option with a picture** is named by the picture's `alt` plus its label; VA3b's shot pickers should give
  the picture an empty `alt` if the label alone should be read.
- **Fold upstream (names, `master_plan_settings.md` §5):** `useUndoStack(save)` and `track(promise, retry, outcome)`
  (UD.1–UD.2 write them without these arguments); `PageHeader`'s `source` slot; `useAssistantRegistration(page, null)`.
  VA2 and later plans that cite the signatures should use these.
