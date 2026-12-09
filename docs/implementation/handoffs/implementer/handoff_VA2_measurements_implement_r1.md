---
plan: VA2_measurements
role: implement
round: 1
state: DONE
date: 2026-12-09
actor: claude-fable
---
# VA2 — Measurements — implement r1

All three units built in order, each with its checkpoint commit; the closing gate ran once and is green. Tracker:
`IMPLEMENTED`, actor written `fable` (the plan's `implementer`; the prompt's template says `codex`, and the session ran
on Claude Fable). **Nothing was looked at in a real window by this session**: the tests run in jsdom, which has no
layout, and the app was not started. How the page looks and fits the smallest window is checked by the try-out below.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. Three points for the coordinator are under **Upstream** (one contract line to amend, three candidate rows).

## What was built
- **Dimensions opens inside the new Settings frame (U1).** Clicking Dimensions slides the left column to its second
  level: the item type (only types that have a shooting template; the first one to start with), "Measurements" with how
  many the type has, then "Views" with one row per view ("Shot 1 · Front", or "No shot") and "+ New view". The old
  Dimensions page is gone from the list of old pages.
- **The Measurements page (U1).** A narrow column with the type's measurements in measuring order, each with the shop
  field it shows and that field's kind (Dimension, Decimal, List of decimals), or "This field is not in the shop".
  "+ Add from the shop" lists only the shop fields not added yet ("All shop fields are added." when none is left).
  Clicking a measurement shows its details under the list: Name, Field, Hint, Required, and "Remove measurement".
  With no template at all the page says "Make a shooting template first." with a button to Shooting templates.
- **Always saved, with undo (U2).** There is no Save button. A name or hint saves on Enter, on leaving the field, or
  0.6 s after you stop typing; an unchanged text saves nothing and an empty name goes back to the field's own name.
  Required, the field, ↑/↓ and add save at once. The header shows Saving… / Saved / Undone, or "Not saved" with Retry
  (what you typed stays in the field, and the reason shows above the list). ⌘Z or the Undo button takes back the last
  change, one at a time: a rename, a hint, Required, a field change, the order, an add, and a removal of a measurement
  no view draws (it comes back with its name, hint, Required and place).
- **Removing a measurement that views draw asks first (U2)** and names the views ("Its lines on Front, Side go too.").
  After that removal the undo history is emptied, because the lines cannot be brought back. Choosing another item type
  also empties it. ⌘Z does nothing while a dialog is open.
- **Sets on the same page (U3).** When the type's template has sets, the header has a "Set" choice (Original first).
  In a set the rows say "Added in this set" / "Changed in this set", and the measurements the set leaves out are listed
  faded at the end with "Left out of this set" and a Restore button. In a set you can add a measurement, change the
  field of one the set added, leave one out ("Leave out of this set", no question) and restore one; name, hint,
  Required and the order belong to the Original and are greyed out with a note saying so. Undo works there too;
  changing set empties the undo history.
- **The old views editor stays for now (U3)**, opened from the Views rows and "+ New view", for the type chosen in the
  left column: its views, lines, reference drawing and set bar work as before. Its list of dimensions and its own item
  type picker are removed (they are the Measurements page now).
- **The guide** (`docs/guide/02_architecture.md`, `04_change_impact.md`) describes the Dimensions category and the new
  coupling: a guide command a Settings page calls needs its inverse for undo.

## Tests → criterion rows
27 rows, 27 tests, one per row, at `<SettingsPage />` opened on Dimensions or `<MeasurementsPage />` (Testing Library);
the commands are mocked at `services/dimensionGuide.ts` and the calls asserted with their arguments. Files in
`apps/desktop/src/features/settings/__tests__/`: `va2_measurements.test.tsx` (M) and `va2_measurements_sets.test.tsx`
(S).

| Row | Test | File |
|---|---|---|
| VA2·C1(a) | `va2_c1a_dimensions_opens_its_level_two` | M |
| VA2·C1(b) | `va2_c1b_another_item_type` | M |
| VA2·C1(c) | `va2_c1c_no_template_yet` | M |
| VA2·C2(a) | `va2_c2a_the_list` | M |
| VA2·C2(b) | `va2_c2b_nothing_to_save_by_hand_and_no_assistant` | M |
| VA2·C3(a) | `va2_c3a_add_from_the_shop` | M |
| VA2·C3(b) | `va2_c3b_nothing_left_to_add` | M |
| VA2·C4(a) | `va2_c4a_the_selected_measurements_form` | M |
| VA2·C4(b) | `va2_c4b_order_controls` | M |
| VA2·C5(a) | `va2_c5a_a_name_saves_by_itself` | M |
| VA2·C5(b) | `va2_c5b_unchanged_and_empty` | M |
| VA2·C5(c) | `va2_c5c_required_and_field` | M |
| VA2·C6(a) | `va2_c6a_order` | M |
| VA2·C7(a) | `va2_c7a_remove_an_unused_one` | M |
| VA2·C7(b) | `va2_c7b_remove_a_used_one` | M |
| VA2·C8(a) | `va2_c8a_undo_a_rename` | M |
| VA2·C8(b) | `va2_c8b_undo_the_order` | M |
| VA2·C8(c) | `va2_c8c_undo_a_field_change` | M |
| VA2·C8(d) | `va2_c8d_undo_an_add` | M |
| VA2·C8(e) | `va2_c8e_undo_a_removal` | M |
| VA2·C9(a) | `va2_c9a_a_failed_save` | M |
| VA2·C9(b) | `va2_c9b_another_item_type_clears_undo` | M |
| VA2·C10(a) | `va2_c10a_a_sets_measurements` | S |
| VA2·C10(b) | `va2_c10b_what_a_set_may_change` | S |
| VA2·C10(c) | `va2_c10c_leave_out_restore_and_undo` | S |
| VA2·C11(a) | `va2_c11a_the_old_list_is_gone` | S |
| VA2·C12(a) | `va2_c12a_the_shell_has_no_old_dimensions_section` | S |

**Three more tests, not rows of the plan** (candidates; see Upstream):
`va2_c5d_candidate_a_name_saves_after_a_pause_in_typing` (M), `va2_c10d_candidate_add_in_a_set_uses_the_sets_command`
(S), `va2_task6_command_z_does_nothing_while_a_dialog_is_open` (M).

**Core mechanisms.** The inverse commands (`guideUndo.ts`) are covered by rows C8(a)–(e) and C10(c) at the page, as
the plan says; no separate unit test.

**Red baselines** (each unit's tests ran before its production code): U1 the file failed to import (no page yet);
U2 15 failed / 9 passed; U3 5 failed / 1 passed (`va2_c12a` already held, because U1 removed the old section). After
the U3 baseline one fixture line of `va2_c10c` was corrected (the mocked answer lists left-out measurements in the
Original's order); no assertion was changed.

**Not covered by any test:** leaving out a measurement the set itself added (its undo, and the emptied undo history
when the set's lines draw it); a set deleted elsewhere while open here; how anything looks.

### Retired and re-derived tests (declared by the plan unless marked)
| Test | What happened | Covered now by |
|---|---|---|
| `id3_dimensions_section` `id3_c1a` | retired (U1) | VA2·C1(a), C12(a) |
| `id3_c1b` | retired (U1) | VA2·C1(c) |
| `id3_c1c` | retired | VA2·C2(a), C1(a) |
| `id3_c2a`, `id3_c2b` | retired | VA2·C3(a) |
| `id3_c2c` | retired | VA2·C5(a), C5(c) |
| `id3_c2d` | retired | VA2·C6(a) |
| `id3_c3a` | retired | VA2·C7(b) |
| `id3_c3b` | retired | VA2·C2(a) |
| `id3_c4a`–`id3_c6c` | re-derived, render only (`<OldViewsPage itemType="…" />`, waits on the Views region) | unchanged assertions |
| `cr34_guide_fields` `cr34_c12a` | retired (file deleted) | VA2·C3(a), C2(a) |
| `cr34_c12b` | retired | VA2·C5(c) |
| `cr34_c12c` | retired | VA2·C4(a) |
| `ic2_guide_sets` `ic2_c11a` | retired | VA2·C10(c) |
| `ic2_c11b` | retired | VA2·C7(b) |
| `ic2_c11c` | measurement part retired; line parts kept, starting from a set that already has the added measurement | VA2·C10(b), candidate `va2_c10d` |
| `ic2_c10c` | re-derived; its measurement marks removed | VA2·C10(a) |
| `ic2_c10b` | re-derived; **one assertion removed, not declared**: the drag grip of a dimension row | VA2·C6(a) |
| `ic2_c10a`, `ic2_c12a`–`ic2_c12d` | re-derived, render only | unchanged assertions |
| `id3_line_editor`, `cr34_parts_editor`, `cr36_line_editor` | render helper only | unchanged assertions |
| `cr30_settings_templates_health` `cr30_c10a` | re-derived: renders `<SettingsPage />`, opens Dimensions | same assertion (one templates read) |
| `id3_illustrator_section`, `id4_drawings_field` | their mock names `OldViewsPage` and mocks `dimensions/MeasurementsPage` | unchanged assertions |
| `va1_shell` `va1_c13b`, `va1_c13c` | **not declared**: 12 old sections instead of 13; the second switch goes to Storage instead of Dimensions; the mock names `OldViewsPage` | VA2·C12(a) for the removed section |

## Assumptions
Each is the smallest option the book and the plan allow; the plan's Review log has the same list with reasons.
1. The Settings page holds where Dimensions is (item type, sub-page, view, set). With no type chosen the first type
   with a template is shown; another item type starts at the Original.
2. No measurement is selected when the page opens; one just added is selected.
3. The left column's count and Views rows are the Original's, also while Measurements shows a set.
4. "+ New view" opens the old views editor with its New view form; a Views row opens it on that view (until VA3b).
5. The guide, the shop's fields, the shots and a set's guide are read again at each open and choice; the template list
   and a template's sets stay kept.
6. Changes are sent one after the other, each built from what the Mac last answered.
7. Only the order and typed text show before the Mac answers; a switch, a field choice, an add and a removal show when
   it answers. A failed save shows "Not saved" with Retry and the reason in a line above the list.
8. Leaving out a measurement the set itself added: undo adds it again; when lines of the set draw it they go with it
   and the undo history is emptied, without a question.
9. A set deleted in Shooting templates while open on Measurements: the page goes back to the Original.
10. A left-out row cannot be selected; in a set the list's count is the set's measurements.
11. The old views editor's intro sentence was reworded (it described the list that moved), and it no longer says
    "Make a shooting template first" (the left column offers only types with a template).
12. Texts not in the master plan's list: the page's lead sentence and the undo labels.

## Deviations
1. **Kit files outside the units' Files lists** (the kit rule: a page never defines its own variant):
   `ItemList.tsx` (↑/↓ per row; the list is named by its title), `kit.css` (the ↑/↓ buttons, the one-column page,
   the slot wrapper), `Switch.tsx` (`title`).
2. **`ic2_c10b`** lost one assertion (above); the plan lists it as render only.
3. **`va1_shell.test.tsx`** changed (above); not in the plan's declared list.
4. **Tracker actor** `fable`, not the prompt template's `codex`.
5. No Rust file changed, so the closing gate is the plan's three commands.

## Upstream (for the coordinator)
- **Contract line to amend, `master_plan_settings.md` §5 UD.4 (set rows).** It gives "leave out → `…SetRestore`". For
  a measurement the **set added**, the Mac deletes it on leave-out (with the set's lines on it) and a later restore
  does nothing (`crates/core/src/services/dimension_guide.rs`, `set_leave_out` / `set_restore`), so the listed inverse
  would show "Undone" while nothing came back. Built: the inverse adds it again (`…SetDimensionAdd`) when no line of
  the set draws it, otherwise the undo history is emptied. No row covers this.
- **Candidate rows:** the 0.6 s pause (`va2_c5d`), adding in a set (`va2_c10d`), ⌘Z while a dialog is open
  (`va2_task6`), and the case above.
- **Review mode's reading check** "every write pushes an inverse, except the dialog-confirmed removal and a set's
  change" has one more exception: the case above with lines.

## Files changed
New:
- `apps/desktop/src/features/settings/dimensions/useDimensionsNav.ts` (U1)
- `apps/desktop/src/features/settings/dimensions/MeasurementsPage.tsx` (U1, U2, U3)
- `apps/desktop/src/features/settings/dimensions/guideUndo.ts` (U2, U3)
- `apps/desktop/src/features/settings/__tests__/va2_measurements.test.tsx` (U1, U2)
- `apps/desktop/src/features/settings/__tests__/va2_measurements_sets.test.tsx` (U3)
- `docs/implementation/handoffs/implementer/handoff_VA2_measurements_implement_r1.md` (close)

Edited:
- `apps/desktop/src/features/settings/SettingsPage.tsx` (U1, U3), `categories.tsx` (U1), `LegacyPages.tsx` (U1),
  `DimensionsSection.tsx` (U1, U3)
- `apps/desktop/src/components/settings-kit/ItemList.tsx` (U1), `kit.css` (U1), `useUndoStack.ts` (U2),
  `Switch.tsx` (U3)
- Tests: `apps/desktop/src/components/settings-kit/__tests__/va1_shell.test.tsx` (U1);
  `apps/desktop/src/features/settings/__tests__/`: `id3_dimensions_section.test.tsx` (U1, U3),
  `id3_illustrator_section.test.tsx` (U1), `id4_drawings_field.test.tsx` (U1), `ic2_guide_sets.test.tsx` (U3),
  `id3_line_editor.test.tsx` (U3), `cr34_parts_editor.test.tsx` (U3), `cr36_line_editor.test.tsx` (U3),
  `cr30_settings_templates_health.test.tsx` (U3)
- `docs/guide/02_architecture.md`, `docs/guide/04_change_impact.md` (U3)
- `docs/implementation/plans/VA2_measurements.md` (close: the Tracker line and the Review log entry only)

Deleted:
- `apps/desktop/src/features/settings/__tests__/cr34_guide_fields.test.tsx` (U3)

No tool-recorded state (no archgraph delta, no database, no generated bindings). No file outside this list was touched.

## Checkpoint SHA
In order, over `85884e06`:
1. `0d86bd45` — U1, Dimensions' Level 2 and the Measurements page reading the guide
2. `1c0cdf94` — U2, Measurements always saved, with undo
3. `517797cf` — U3, sets on Measurements, the old dimensions list removed, the guide
4. the close commit (this handoff and the plan's Tracker line and Review log); its SHA is in the session's final
   message, since a file cannot name the commit that contains it.

## Stamp
Closing gate, once, after U3 (`517797cf`), in `apps/desktop`, one command after the other:
| Command | Result |
|---|---|
| `npm run build` | ok (exit 0; the usual chunk-size notice) |
| `npm run typecheck` | ok (exit 0) |
| `npm test` | 282 files, 2034 tests, all passed (exit 0) |

Unit commands: after U1 `npx vitest run src/features/settings src/components/settings-kit` 60 files / 378 tests and
typecheck clean; after U2 60 / 393 and typecheck clean; after U3 60 / 387 and typecheck clean. Baseline before VA2
(`85884e06`), the plan's review-mode command (`src/features/settings src/components/settings-kit src/lib/query`):
61 files / 394 tests, all green. No pre-existing failure. No Rust command was run (no Rust file changed).

## Manual try-out
On the work Mac, with its real data (no cost). Not done by this session.
1. Settings → Dimensions: the left column slides to Dimensions; the item type is one of your types with a template;
   Measurements shows its count; the views are listed under Views.
2. Measurements: click a measurement, rename it, press Enter: "Saved" shows; press ⌘Z: the old name is back and
   "Undone" shows. Type a hint and wait a moment without pressing anything: "Saved" shows.
3. Add Floor clearance from "+ Add from the shop"; move it up; remove it (no question: no lines use it); ⌘Z three
   times: the list is as before.
4. Remove a measurement that a view draws: the app asks first and names the views; Cancel.
5. On a type with sets, choose a set in "Set": rows say "Added in this set" / "Left out of this set"; leave one out,
   then Restore it; name, hint and Required are greyed out.
6. Click a view under Views: the old views editor opens on that type, without its dimensions list (its line editor
   unchanged). "+ New view" opens it with the New view form.
7. Smallest window: nothing cut off at the right; the ↑/↓ buttons and the faded left-out rows look right in light and
   dark.
