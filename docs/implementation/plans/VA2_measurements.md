---
phase: VA2_measurements
title: Dimensions in the new shell and the Measurements page — Dimensions opens its Level 2 (item type, Measurements with its count, the Views group); the Measurements page lists the type's measurements in the kit, adds from the shop's fields, renames, hints, required, order, field change and remove, always saved with ⌘Z; sets on the same page; the old dimensions list is removed
difficulty: high
projection: no
depends_on: [VA1_kit_and_shell]
blocked_on: none
implementer: fable
---
# VA2 — Measurements (book `08E` VA-D3, VA-D5, VA-D6, MC-VA6; §5 step 2)

**Tracker:** APPROVED (2026-12-09, opus: review r1 APPROVED_WITH_NOTES; perimeter = the 27 declared paths over `85884e06..fd1609f4`; review mode `npx vitest run src/features/settings src/components/settings-kit src/lib/query` 62 files / 410 tests green, typecheck clean, implementer's full stamp stands; all 27 rows have a boundary test that fails on a wrong outcome; retired tests = the declared ones; H1–H8 hold; 7 notes in `backlog_settings/VA2_measurements.md`)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
`master_plan_settings.md` §5 **SH** (Dimensions' Level 2, SH.3, SH.6), **UD** (the first page on autosave and undo:
UD.3–UD.6 for measurements), **KT**: (U1) Dimensions' Level 2 and the Measurements page reading the guide; (U2) its
writes, always saved, with undo; (U3) sets on Measurements, the old list removed, the re-derived tests, the guide.
**Not here:** the Views page (VA3b; until then the Views rows open the old views editor, §6); an assistant registration
on Measurements (VA-D6); a Rust change (every write uses today's commands, `services/dimensionGuide.ts`).

## How to work this plan (flow.md §10, master_plan_settings.md §3)
One runner phase of 3 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `VA2·C<n>(<row>)`. Tests are named after their row (`va2_c1a_<slug>`).
- **Open details:** book `08E` VA-D3, VA-D5, VA-D6, VA-D18, MC-VA6; `08D` §5.1, §19 (decimal fields), IC2 (sets: GS.2,
  GS.3, GS.9); `master_plan_settings.md` §4.2, §4.9, §5 SH, UD, KT, §6; `master_plan_corrections.md` §5 LC (LC4 field
  change, LC8 field choices); the design README "Kit components" 1, 5 and `View Setup.dc.html` (`isMeas` markup); then
  the smallest option. Record each under **Assumptions** in the Review log.
- §3's Perimeter rule applies. Existing suites stay green unchanged, except these **declared retirements and
  re-derivations** (each listed in the handoff with the row that now covers it):
  - **retired** (the dimensions list moves to Measurements; the rows below cover each):
    `id3_dimensions_section.test.tsx` `id3_c1a`, `id3_c1b`, `id3_c1c`, `id3_c2a`, `id3_c2b`, `id3_c2c`, `id3_c2d`,
    `id3_c3a`, `id3_c3b`; `cr34_guide_fields.test.tsx` `cr34_c12a`, `cr34_c12b`, `cr34_c12c` (the file goes);
    `ic2_guide_sets.test.tsx` `ic2_c11a`, `ic2_c11b`, `ic2_c11c` where they assert a measurement row (a line or view
    part of them is kept and re-derived as below);
  - **re-derived, render only** (the item type comes from the shell: `render(<OldViewsPage itemType="…" />)` replaces
    `render(<DimensionsSection />)` and the item-type pick; assertions unchanged): `id3_dimensions_section.test.tsx`
    `id3_c4a`–`id3_c6c`; `ic2_guide_sets.test.tsx` `ic2_c10a`, `ic2_c10b`, `ic2_c10c` (its measurement marks move to
    `VA2·C10(a)`), `ic2_c12a`–`ic2_c12d`; `id3_line_editor.test.tsx`, `cr34_parts_editor.test.tsx`,
    `cr36_line_editor.test.tsx` (their render helper only);
  - **re-derived**: `cr30_settings_templates_health.test.tsx` `cr30_c10a` renders `<SettingsPage />` opened on
    Dimensions instead of `<DimensionsSection />` (same assertion: one templates read);
    `id3_illustrator_section.test.tsx` (~21) and `id4_drawings_field.test.tsx` (~26) mock `../DimensionsSection` by its
    old export: the mock names the new export (`OldViewsPage`) and mocks `./dimensions/MeasurementsPage` the same way.
- **Test boundary:** `<SettingsPage />` opened on Dimensions (services mocked as `id3_dimensions_section.test.tsx` mocks
  `@/services/dimensionGuide` and the templates service) or `<MeasurementsPage itemType="Tables" setId={null} />` with
  the same mocks; the guide fixture: Tables with Width (id 1, `width`, required), Height (id 2, `height`), Extensions
  (id 3, `extensions`, a `decimal_list` field); eligible fields Width, Height, Depth, Extensions, Floor clearance.
- **Layout (924 × 640)** is not a row (master plan §3).
- **Reviewer notes** go to `docs/implementation/backlog_settings/VA2_measurements.md`.
- **Implementer:** Claude Fable (`implementer: fable`).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Dimensions' Level 2 (item type, Measurements n, the Views group); the Measurements page reading the guide; "+ Add from the shop"; the selected measurement's form (SH.3, SH.6, VA-D5, VA-D6) | 4 | 9 | yes (settings) |
| U2 | Writes: name, hint, required, field, order, add, remove (asks when lines use it); always saved; ⌘Z (UD.1–UD.6) | 5 | 13 | yes (settings) |
| U3 | Sets on Measurements (GS.3, GS.9); the old list and item type picker removed from the old section; re-derived tests; the guide | 3 | 5 | yes (settings, tests, guide) |
| **Total** | | **12** | **27** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §7A, §10); `master_plan_settings.md` §3, §4.2, §4.9, §5 SH, UD, KT, §6.
- Book `08E` VA-D3, VA-D5, VA-D6, MC-VA6; `08D` §5.1, §19.
- Design: README "Kit components" (`SettingsNav`, `ItemList`), "The Views page" › Data, `View Setup.dc.html` lines with
  `isMeas`, `measCount`, `shopRows`, `shopEmpty` (the Measurements page and its add menu).
- Code: `apps/desktop/src/features/settings/DimensionsSection.tsx` (`dimensionName` ~37, `fieldChoices` ~45,
  `SetDimensionRow` ~85, `DimensionRow` ~107, the guide reads ~194–241, `change` / `setChange` ~269–298, `askRemove`
  ~310, `dragEnd` ~319, the item type picker ~362, the set bar ~369), `GuideSetBar.tsx`, `ItemTypePicker` (its module,
  imported there); `apps/desktop/src/services/dimensionGuide.ts`; `apps/desktop/src/lib/query/{reads.ts, keys.ts}`
  (`dimensionGuide`, `dimensionFields`, `dimensionUsage`, `dimensionSet`, `templates`, `template`, `rules`).
- Tests to copy from: `id3_dimensions_section.test.tsx` (its mocks and fixture), `ic2_guide_sets.test.tsx` (sets).

## What planning found (verified in code, 2026-12-09)
- **Every measurement write already exists** and answers the whole guide: `dimensionGuideDimensionAdd(type, key)`,
  `…DimensionUpdate(id, label, hint, required)`, `…DimensionField(id, key)`, `…DimensionUsage(id)` (the views whose
  lines use it), `…DimensionRemove(id)`, `…DimensionsReorder(type, ids)`; in a set `…SetDimensionAdd(set, key)`,
  `…SetDimensionField(set, id, key)`, `…SetLeaveOut(set, 'dimension', id)`, `…SetRestore(set, 'dimension', id)`. A
  set has no label, hint, required or order of its own (`SetDimensionRow` ~85: "edited in the Original").
- **There is no "restore the guide as it was"**: an undo is the inverse command(s) (UD.3–UD.4). An undone removal
  re-adds the dimension with a **new id**, so later entries address it by `attribute_key` (UD.3).
- **An empty label means "use the field's label"** (`DimensionRow` ~114: `text()` → `null`), kept (UD.6).
- **The old section picks the item type itself** (`ItemTypePicker`, shop types and template types) and refuses a type
  without a template ("Make a shooting template first."); the shell's scope picker lists only types with a template
  (SH.6) and keeps the refusal text when there is none.

## Unit 1 — Dimensions' Level 2 and the Measurements page

**Unit id:** `VA2·U1` · **Rows:** VA2·C1–C4 · **Changes app files:** yes

### Goal
Dimensions in the shell (SH.3, SH.6, VA-D5): Level 2 with the item type scope, "Measurements n", the Views group (rich
rows, "+ New view") and the page slot on Measurements; the Measurements page lists the type's guide dimensions in the
kit (VA-D6), adds from the shop's eligible fields, and shows the selected one's form.

### Files
New: `apps/desktop/src/features/settings/dimensions/{MeasurementsPage.tsx, useDimensionsNav.ts}`,
`apps/desktop/src/features/settings/__tests__/va2_measurements.test.tsx`. Edited: `apps/desktop/src/features/settings/
{categories.tsx (levelTwo('dimensions')), SettingsPage.tsx (the Dimensions category renders its sub-page, not a
legacy section), LegacyPages.tsx (the dimensions section removed), DimensionsSection.tsx (→ `OldViewsPage`, see U3)}`.

### Core mechanisms
None (rows at the rendered page).

### Ordered tasks
1. `useDimensionsNav({itemType, subPage, viewId}, enabled)`: `reads.templates()` (types with a template, that list's
   order), `reads.dimensionGuide(type)` for the count and the views, `reads.dimensionShots(type)` / the template's
   containers for "Shot n · name"; returns the `Level2` of SH.6 (title `Dimensions`; scope `Item type`; `link`
   Measurements with the count; `group` Views; one `rich` row per view; `add` `+ New view`). The first type is chosen
   when none is.
2. `SettingsPage`: the Dimensions category's state `{itemType, subPage: 'measurements'|'views', viewId}`; its page slot
   renders `MeasurementsPage` or `OldViewsPage` (U3); no legacy `data-section="dimensions"`.
3. `MeasurementsPage({itemType, setId})`: `PageHeader` (title `Measurements`, not renamable; `UndoButton`, `SaveStatus`
   at its right), the sub-line `What <type> are measured for, in measuring order.`, an `ItemList` titled
   `Measurements` with the count; rows: title = `dimensionName`, sub = `<field label> · <Dimension | Decimal | List of
   decimals>` (`core_type`), or `This field is not in the shop` when `field_missing`; per row ↑/↓; the list's add =
   a `Menu` `+ Add from the shop` of the eligible fields not in the guide (`All shop fields are added.` when none).
4. Under the list, the selected measurement's `FormGrid`: Name (input, placeholder the field's label), Field
   (`FieldSelect` with `fieldChoices`), Hint (input, placeholder `How to measure it`), Required (`Switch`); then
   `DangerTextButton` `Remove measurement`. No Save button.
5. No type with a template: the page shows `Make a shooting template first.` and a `QuietButton` `Shooting templates`
   (switches category).
6. Tests (C1–C4).

### Criteria (4 criteria, 9 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| VA2·C1(a) | Dimensions opens its Level 2 | `<SettingsPage />`; click `Dimensions` (templates: Tables, Chests; the Tables guide has 3 measurements and views Front (shot 1 `Front`), Side (shot 2 `Side`)) | the nav `data-level="2"`; `combobox` `Item type` shows `Tables`; `Measurements` with `3`; group `Views`; buttons holding `Front` + `Shot 1 · Front` and `Side` + `Shot 2 · Side`; `+ New view`; the slot shows the heading `Measurements` | SH.3, SH.6, VA-D5 |
| VA2·C1(b) | another item type | choose `Chests` in `Item type` | `dimensionGuideGet` called with `'Chests'`; the count and the Views rows are Chests' | SH.6, VA-D5 |
| VA2·C1(c) | no template yet | templates `[]` | the slot reads `Make a shooting template first.`; clicking `Shooting templates` makes `Shooting templates` the current Level 1 category | VA-D6, SH.3 |
| VA2·C2(a) | the list | the Tables guide | `ItemList` header `Measurements · 3`; rows in order `Width` (`Width · Dimension`), `Height` (`Height · Decimal`), `Extensions` (`Extensions · List of decimals`); a measurement with `field_missing` shows `This field is not in the shop` | VA-D6, 08D §19 |
| VA2·C2(b) | nothing to save by hand, no assistant | the page shown | no button named `/save/i`; no button `Assistant` | VA-D3, VA-D6, AS.3 |
| VA2·C3(a) | add from the shop | open `+ Add from the shop`; choose `Depth` | the menu lists `Depth`, `Floor clearance` only (fields' order); `dimensionGuideDimensionAdd` called once with `('Tables', 'depth')`; the answered guide's new row is selected (its Name field shown) | VA-D6, LC8 (a) |
| VA2·C3(b) | nothing left to add | every eligible field in the guide | the menu shows `All shop fields are added.` and no `menuitem` | VA-D6, [design] |
| VA2·C4(a) | the selected measurement's form | click `Height` | `textbox` `Name` (empty, placeholder `Height`), `combobox` `Field` showing `Height` with `Width` not offered and `Depth` offered, `textbox` `Hint`, `switch` `Required` `aria-checked="false"`, button `Remove measurement` | VA-D6, LC8 (a), KT.4 |
| VA2·C4(b) | order controls | rows | `Width`'s ↑ and `Extensions`' ↓ are `disabled`; the others enabled | VA-D6 |

### Unit test commands
`cd apps/desktop && npx vitest run src/features/settings` · `npm run typecheck`

## Unit 2 — Always saved, with undo

**Unit id:** `VA2·U2` · **Rows:** VA2·C5–C9 · **Changes app files:** yes

### Goal
UD.1–UD.6 on Measurements: every change is one existing command tracked by `useSaveStatus`; each pushes its inverse
(UD.4's dimension rows) on the page's `useUndoStack`; removal of a used measurement asks first and clears the stack
(UD.5); a failed save leaves the edit on screen with Retry.

### Files
New: `apps/desktop/src/features/settings/dimensions/guideUndo.ts`. Edited: `MeasurementsPage.tsx`,
`__tests__/va2_measurements.test.tsx`.

### Core mechanisms
- `guideUndo.ts` `inverseOf` for the measurement changes of UD.4 (the key-addressed inverse; ids resolved from the
  page's current guide when the undo runs) — C8, at the page with the commands mocked.

### Ordered tasks
1. A `run(command, inverse)` helper in the page: `track` the command (UD.1), write the answered guide to the window
   client (`writeAnswer(qk.dimensionGuide(type), next)`, as the old `change` does), push `{label, undo: inverse}`.
2. Name and hint (UD.6: Enter, blur, 600 ms; unchanged → nothing; empty → `null`); Required; Field (`…DimensionField`;
   the order and lines stay, LC4).
3. ↑/↓ (`…DimensionsReorder` with the new order; the list shows the new order at once).
4. Add (inverse: remove the new id); remove: `…DimensionUsage` first; no views → remove at once (inverse: add by key,
   update label/hint/required, reorder to the previous order); views → `Dialog` `Remove <name>?` with the text `Its
   lines on <view>, <view> go too.` and `DangerTextButton` `Remove`; confirmed → remove and `clear()` the stack.
5. A change of item type clears the stack (UD.5).
6. Kit fix (VA1 reviewer note 5, master plan v2): `useUndoStack`'s ⌘Z does nothing while a `[role="dialog"]` is open
   (the removal `Dialog` of task 4), as the Assistant's Esc already does; one test in the kit's `va1_shell` /
   `va1_assistant` suite or `va2_*`: ⌘Z with the dialog open calls no inverse.
7. Tests (C5–C9).

### Criteria (5 criteria, 13 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| VA2·C5(a) | a name saves by itself | select `Width`; type `Top width` in `Name`; Enter | `dimensionGuideDimensionUpdate` called once with `(1, 'Top width', null, true)`; `SaveStatus` reads `Saved`; the row's title `Top width` | UD.1, UD.6, VA-D3 |
| VA2·C5(b) | unchanged and empty | focus `Name` and blur with no change; then clear `Name` of a measurement labelled `Top width` and blur | no call the first time; then one call `(1, null, null, true)` and the row's title `Width` | UD.6 |
| VA2·C5(c) | required and field | click `Required` on `Width`; choose `Depth` in `Field` of `Height` | `…DimensionUpdate(1, null, null, false)`; `…DimensionField(2, 'depth')`, each once | VA-D6, LC4 |
| VA2·C6(a) | order | click `Height`'s ↑ | `…DimensionsReorder` called once with `('Tables', [2, 1, 3])`; the rows read `Height`, `Width`, `Extensions` | VA-D6 |
| VA2·C7(a) | remove an unused one | `…DimensionUsage(3)` answers `[]`; `Remove measurement` on `Extensions` | no dialog; `…DimensionRemove(3)` once; `UndoButton` enabled | VA-D6, UD.4 |
| VA2·C7(b) | remove a used one | `…DimensionUsage(1)` answers `['Front', 'Side']`; `Remove measurement` on `Width`; first `Cancel`, then again and `Remove` | `dialog` `Remove Width?` with the text `Its lines on Front, Side go too.`; after Cancel no remove; after Remove `…DimensionRemove(1)` once and `UndoButton` `disabled` | VA-D6, UD.5 |
| VA2·C8(a) | undo a rename | C5(a), then ⌘Z on the page | `…DimensionUpdate` called with `(1, null, null, true)` (the values before); `SaveStatus` `Undone` | UD.2, UD.4, MC-VA6 |
| VA2·C8(b) | undo the order | C6(a), then click `UndoButton` | `…DimensionsReorder('Tables', [1, 2, 3])` | UD.4 |
| VA2·C8(c) | undo a field change | `…DimensionField(2, 'depth')`, then undo | `…DimensionField(2, 'height')` | UD.4 |
| VA2·C8(d) | undo an add | C3(a) (answer gives Depth id 9), then undo | `…DimensionRemove(9)` | UD.4 |
| VA2·C8(e) | undo a removal | C7(a) on `Extensions` labelled `Leaves` with hint `Each leaf` (answers: add → Extensions id 12), then undo | in order: `…DimensionAdd('Tables', 'extensions')`, `…DimensionUpdate(12, 'Leaves', 'Each leaf', false)`, `…DimensionsReorder('Tables', [1, 2, 12])` | UD.3, UD.4 |
| VA2·C9(a) | a failed save | `…DimensionUpdate` rejects `'database is locked'`; rename `Width` to `Top` | `SaveStatus` `Not saved` with `Retry`; the `Name` field still reads `Top`; `Retry` calls `…DimensionUpdate(1, 'Top', null, true)` again | UD.1, MC-VA6 |
| VA2·C9(b) | another item type clears undo | C6(a), then choose `Chests` | `UndoButton` `disabled`; ⌘Z calls nothing | UD.5 |

### Unit test commands
`cd apps/desktop && npx vitest run src/features/settings` · `npm run typecheck`

## Unit 3 — Sets on Measurements; the old list removed; the guide

**Unit id:** `VA2·U3` · **Rows:** VA2·C10–C12 · **Changes app files:** yes

### Goal
GS.3, GS.9 on Measurements: a `Set` select in the page header (only when the type's template has sets); a set's rows
marked, left-out rows ghosted with `Restore`; in a set only the set's commands. The old section keeps only its views
part as `OldViewsPage` (the item type from the shell; its set bar stays until VA3b). Re-derived tests; the guide.

### Files
New: `apps/desktop/src/features/settings/__tests__/va2_measurements_sets.test.tsx`. Edited: `MeasurementsPage.tsx`,
`DimensionsSection.tsx` (dimension rows, `DimensionRow`, `SetDimensionRow`, the add select, `askRemove`, `dragEnd`, the
item type picker and its template check removed; prop `itemType`; export `OldViewsPage`), `SettingsPage.tsx`; the
declared test files; `docs/guide/{02_architecture.md, 04_change_impact.md}`.

### Core mechanisms
None.

### Ordered tasks
1. `Set` `QuietSelect` in `PageHeader` (`Original` + the template's sets, `reads.rules(template.id)`); a set →
   `reads.dimensionSet(type, set)`; rows from the set's guide and `left_out.dimensions`; marks §4.9 from `marks`.
2. In a set: Name, Hint, Required `disabled` with the title `A measurement's name is changed in the Original`; ↑/↓
   hidden; Field enabled only for a row marked `added` (`…SetDimensionField`); add → `…SetDimensionAdd`; `Remove
   measurement` reads `Leave out of this set` (`…SetLeaveOut`, no dialog; inverse `…SetRestore`); a ghost's `Restore`
   → `…SetRestore` (inverse `…SetLeaveOut`). A change of set clears the stack.
3. `OldViewsPage` (U1 task 2's slot for Views): the views part of the old section, unchanged in behaviour.
4. Re-derive and retire the declared tests; guide; tests (C10–C12).

### Criteria (3 criteria, 5 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| VA2·C10(a) | a set's measurements | the template has the set `2 ext` (id 7); its guide adds Floor clearance (mark `added`) and leaves out Height; choose `2 ext` in `Set` | `combobox` `Set` lists `Original`, `2 ext`; rows `Width`, `Extensions`, `Floor clearance` (with `Added in this set`), and a ghost `Height` (`Left out of this set`) with `Restore`; without sets no `Set` select | GS.9, VA-D16 |
| VA2·C10(b) | what a set may change | in `2 ext`: select `Width`; then `Floor clearance`, choose `Depth` in `Field` | `Width`'s Name, Hint, Required `disabled` with the title above, its `Field` disabled; `…SetDimensionField(7, <Floor clearance id>, 'depth')` once; no ↑/↓ shown | GS.3, GS.9 |
| VA2·C10(c) | leave out, restore, undo | in `2 ext`: `Leave out of this set` on `Width`; ⌘Z; then `Restore` on `Height` | `…SetLeaveOut(7, 'dimension', 1)` (no dialog); then `…SetRestore(7, 'dimension', 1)`; then `…SetRestore(7, 'dimension', 2)` | GS.3, UD.4 |
| VA2·C11(a) | the old list is gone | Dimensions › `Front` (the views editor) | no `combobox` `Add dimension`, no element with a `data-testid` starting `guide-dimension-`; the views segment names `Front · shot 1` and `Side · shot 2` | VA-D19 (the old list removed in the milestone that replaces it) |
| VA2·C12(a) | the shell has no old Dimensions section | `<SettingsPage />` | no `[data-section="dimensions"]`; clicking `Dimensions` shows the Measurements page | VA-D2, SH.4 |

### Unit test commands
`cd apps/desktop && npx vitest run src/features/settings` · `npm run typecheck`

## Closing gate (once, after the last unit; master_plan_settings.md §3)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`npm run typecheck` · `npm test`.

## Guide files (flow §7A)
- `docs/guide/02_architecture.md` §Frontend structure: the Dimensions category — `useDimensionsNav` (Level 2),
  `MeasurementsPage` (kit, autosave, undo through `guideUndo.ts` `inverseOf`), `OldViewsPage` (until VA3b).
- `docs/guide/04_change_impact.md` §Backend ↔ frontend contract: **A guide command ↔ the undo of Settings pages** — a
  new or changed guide command needs its inverse in `guideUndo.ts` (UD.4) or the change pushes nothing; tests
  `npx vitest run src/features/settings`.

## Review mode
The reviewer runs, once: `cd apps/desktop && npx vitest run src/features/settings src/components/settings-kit src/lib/query`
· `npm run typecheck`. The implementer's full-suite stamp stands. Only B1–B4 block. Also check, by reading:
- every write on `MeasurementsPage` goes through `track` and pushes an inverse, except the dialog-confirmed removal
  and a set's change (stack cleared) (UD.4, UD.5);
- reads go through `reads.*` and `qk` (the read guard is green);
- the retired tests are only those declared, each with its covering row in the handoff;
- LY: the page column is `max-width: 560px` in a `min-width: 0` column; nothing fixed wider.

## Manual try-out (the narrative is built from this)
On the work Mac, with its real data (no cost).
1. Settings → Dimensions: the nav slides to Dimensions; the item type is one of your types with a template; Measurements
   shows its count; the views are listed under Views.
2. Measurements: rename a measurement, press Enter: "Saved" shows; press ⌘Z: the old name is back and "Undone" shows.
3. Add Floor clearance from "+ Add from the shop"; move it up; remove it (no question: no lines use it); ⌘Z three times:
   the list is as before.
4. Remove a measurement that a view draws: the app asks first and names the views; Cancel.
5. On a type with sets (Shooting templates), choose a set in "Set": rows say "Added in this set" / "Left out of this
   set"; leave one out and restore it.
6. Click a view under Views: the old views editor opens on that type, as before (its line editor unchanged).
7. Smallest window: nothing cut off at the right.

## Review log

### 2026-12-09 — implement r1 (Claude Fable, `implementer: fable`; the tracker actor is written `fable`, as the plan's frontmatter names it, where the prompt's template says `codex`)
- **Built.** U1 (`0d86bd45`): `features/settings/dimensions/useDimensionsNav.ts` (Dimensions' Level 2: the `Item type`
  scope, `Measurements` with its count, the `Views` group, `+ New view`), `categories.tsx` `levelTwo(category, ctx)`,
  `SettingsPage` holding Dimensions' `{itemType, subPage, viewId}` (SH.1) and showing `MeasurementsPage` or the old
  views editor in the slot, `LegacyPages` without its dimensions section, `MeasurementsPage.tsx` reading the guide (the
  list, "+ Add from the shop", the selected measurement's form). U2 (`1c0cdf94`): the page's writes, always saved
  (`useSaveStatus`), with undo (`useUndoStack`; `dimensions/guideUndo.ts` `inverseOf`), the removal dialog, and ⌘Z
  held back while a dialog is open (`useUndoStack.ts`, task 6). U3 (`517797cf`): the header's `Set` select and a set's
  page (marks, left-out rows with `Restore`, the set's commands, `inverseOfSet`), `setId` in `SettingsPage`,
  `DimensionsSection.tsx` reduced to `OldViewsPage` (its helpers `dimensionName`, `fieldChoices`, `keptOn` kept), the
  declared tests retired and re-derived, the guide (`02_architecture.md`, `04_change_impact.md`).
- **Tests.** 27 rows → 27 tests, one per row, at `<SettingsPage />` opened on Dimensions or `<MeasurementsPage />`,
  commands mocked at `services/dimensionGuide.ts`: `va2_measurements.test.tsx` (C1–C9: 22 rows) and
  `va2_measurements_sets.test.tsx` (C10–C12: 5 rows). Three more tests, named below. Red baselines before the
  production code: U1 the file did not import (no page yet); U2 15 failed / 9 passed; U3 5 failed / 1 passed
  (`va2_c12a` already held: U1 removed the old section). Unit command after U3 (`npx vitest run src/features/settings
  src/components/settings-kit`): 60 files, 387 tests green; `npm run typecheck` clean. Closing gate, once:
  `npm run build` ok · `npm run typecheck` ok · `npm test` 282 files / 2034 tests, all passed. No Rust file changed.
  **Nothing was looked at in a real window** (jsdom has no layout; the app was not started).
- **Candidate criteria (tests written, rows not in the plan; the coordinator decides whether they become rows).**
  1. `va2_c5d_candidate_a_name_saves_after_a_pause_in_typing` (UD.6's 600 ms: nothing at 599 ms, one save at
     600 ms). No VA2 row asserts the pause.
  2. `va2_c10d_candidate_add_in_a_set_uses_the_sets_command` (in a set, "+ Add from the shop" lists the fields the set
     does not show, a left-out Original one included, and calls `…SetDimensionAdd(7, 'depth')`, never
     `…DimensionAdd`). The measurement part of the retired `ic2_c11c` had no VA2 row.
  3. `va2_task6_command_z_does_nothing_while_a_dialog_is_open` (task 6 of U2 has no row).
- **Retired and re-derived tests (each with the row that covers it).** Retired: `id3_dimensions_section.test.tsx`
  `id3_c1a` → C1(a), C12(a); `id3_c1b` → C1(c); `id3_c1c` → C2(a), C1(a); `id3_c2a`, `id3_c2b` → C3(a); `id3_c2c` →
  C5(a), C5(c); `id3_c2d` → C6(a); `id3_c3a` → C7(b); `id3_c3b` → C2(a). `cr34_guide_fields.test.tsx` (file deleted)
  `cr34_c12a` → C3(a), C2(a); `cr34_c12b` → C5(c); `cr34_c12c` → C4(a). `ic2_guide_sets.test.tsx` `ic2_c11a` → C10(c);
  `ic2_c11b` → C7(b); the measurement part of `ic2_c11c` → C10(b) and candidate C10(d) (its line parts stay, starting
  from a set that already has the added measurement); the measurement marks of `ic2_c10c` → C10(a). Re-derived, render
  only (`render(<OldViewsPage itemType="…" />)`, waiting on the `Views` region): `id3_c4a`–`id3_c6c`, `ic2_c10a`,
  `ic2_c10b`, `ic2_c10c`, `ic2_c12a`–`ic2_c12d`, the helpers of `id3_line_editor`, `cr34_parts_editor`,
  `cr36_line_editor`. Re-derived: `cr30_c10a` (renders `<SettingsPage />`, opens Dimensions; still one templates
  read); `id3_illustrator_section`, `id4_drawings_field` and `va1_shell` mock `OldViewsPage` and
  `dimensions/MeasurementsPage`.
- **Assumptions (each the smallest option; say the word to change one).**
  1. *Where Dimensions' state lives.* `SettingsPage` holds `{itemType, subPage, viewId, setId}` (SH.1); the hook gets
     its two callbacks (`go`, `onBack`) in its params. With no type chosen, the first type of the template list is
     shown. Another item type starts at the Original (the set is reset).
  2. *No row is selected when the page opens* (the form shows after a click); an added measurement is selected.
  3. *The drawer's count and Views rows are the Original's*, also while Measurements shows a set.
  4. *`+ New view` opens the old views editor with its New view form* (a counter prop); a Views row opens it on that
     view. Both until VA3b.
  5. *Reads.* The guide, the shop's fields, the shots and a set's guide are read again at each open and each choice
     (`staleTime: 0`, as the old section's fresh reads); the template list and a template's sets stay kept. The page
     finds the template's id in the kept template list (no extra template read) for `reads.rules`.
  6. *Changes run one after the other*, each built from the guide the Mac last answered, so two quick changes never
     send each other's old label, hint or required. A change answered after another item type or set was chosen
     pushes nothing on the new stack.
  7. *What shows while a save is pending or failed.* Only the order (↑/↓) and typed text show at once; a switch, a
     field choice, an add and a removal show when the Mac answers. A failed save shows `Not saved` with `Retry`, the
     reason in an alert line under the lead, and the typed text stays in its field (C9(a)).
  8. *A set whose own measurement is taken out* (below, "Upstream"): undo adds it again; when lines of the set draw
     it, they go with it and the undo stack is cleared, without a question (the plan: no dialog in a set).
  9. *A set deleted in Shooting templates while it is open on Measurements:* the page goes back to the Original.
  10. *A left-out row is not selectable;* its only action is `Restore`. In a set the list's count is the set's
      measurements (left-out ones not counted).
  11. *The old views editor's intro sentence* now reads "Where each line goes on a view's drawing. What a kind of
      piece is measured for is on Measurements." (the old one described the list that moved); its `Dimensions`
      heading, set bar and everything else are unchanged. It no longer says "Make a shooting template first": the
      drawer offers only types that have a template, and Measurements says it when there is none.
  12. *Texts not in §4.9:* the lead "What <type> are measured for, in measuring order."; the undo labels; the menu's
      "All shop fields are added." comes from the design.
- **Deviations.**
  1. *Kit files outside the units' Files lists* (KT.1: a page never defines a variant; the need extends the kit):
     `ItemList.tsx` (`order` ↑/↓ per row; the list is named by its title), `kit.css` (the ↑/↓ buttons, the one-column
     page `.sk-page*`, `.sk-legacy-slot`), `Switch.tsx` (`title`).
  2. *`ic2_c10b` lost one assertion* (the drag grip of a dimension row; the list is gone; VA2·C6(a) covers the
     order). The plan lists it as render only.
  3. *`va1_shell.test.tsx`* (`va1_c13b`: 12 old sections instead of 13; `va1_c13c` switches to Storage instead of
     Dimensions): the old Dimensions section no longer exists. Not in the plan's declared list.
  4. *The tracker actor* is `fable` (the plan's `implementer`), not the prompt template's `codex`.
- **Upstream (for the coordinator; nothing here needs the owner).**
  - **UD.4, set rows.** `master_plan_settings.md` §5 UD.4 gives "leave out → `…SetRestore`". For a measurement the
    **set added**, `set_leave_out` deletes it (and the set's lines on it) and `set_restore` then does nothing
    (`crates/core/src/services/dimension_guide.rs` ~283–339): the listed inverse would show "Undone" while nothing
    came back. Built instead: inverse `…SetDimensionAdd(set, key)` when no line of the set draws it, else the stack is
    cleared. UD.4 should name this case. No row covers it (a candidate for a row `VA2·C10(e)`).
  - **Review mode's sentence** "every write … pushes an inverse, except the dialog-confirmed removal and a set's
    change" has one more exception: the case above with lines.
  - **Baseline for the reviewer.** This plan's review-mode command (`src/features/settings src/components/settings-kit
    src/lib/query`) gave 61 files / 394 tests, all green, at `85884e06` (before VA2). After VA2 it was not run as one
    command by this session: the first two folders give 60 files / 387 tests, and `src/lib/query` is unchanged and
    green in the full suite.
- **Observations.**
  - An undone removal re-adds the measurement under a new id; its lines do not come back (that is why a removal with
    lines asks first and clears the stack). An undone removal in a set restores the measurement at the end of the
    set's own ones.
  - A set cannot be reordered and has no name, hint or required of its own (no command for them); the disabled
    controls carry the title `A measurement's name is changed in the Original`.
  - `DimensionsSection.tsx`, `GuideSetBar.tsx`, `ShotPicker.tsx` and `DimensionLineEditor.tsx` stay until VA3b; old
    CSS rules only the removed rows used (`.guide-row-label`, `.guide-row-hint`, `.guide-no-template` in
    `workspace.css`) are now unused and were left in place for VA3b's deletion.

### 2026-12-09 — review r1 (opus) — APPROVED_WITH_NOTES
- **Gate.** Tracker IMPLEMENTED; checkpoints `0d86bd45`, `1c0cdf94`, `517797cf` and the close `fd1609f4` in `git log`.
- **Perimeter.** `git diff --name-status 0d86bd45^ fd1609f4` = 27 paths, equal to the handoff's Files changed (new 5 +
  handoff; edited 4 settings, 4 kit, 9 tests, 2 guide, the plan; deleted `cr34_guide_fields.test.tsx`). No Rust file.
- **Checks (Review mode, once).** `cd apps/desktop && npx vitest run src/features/settings src/components/settings-kit
  src/lib/query`: 62 files / 410 tests, all passed · `npm run typecheck`: clean. Implementer's closing gate (build,
  typecheck, `npm test` 282 / 2034) stands; tree unchanged since (`fd1609f4` only adds docs).
- **Verified correct.** All 27 rows read against `MeasurementsPage.tsx`, `useDimensionsNav.ts`, `guideUndo.ts`,
  `SettingsPage.tsx`, `categories.tsx` and their tests: each test observes the row's outcome at `<SettingsPage />` or
  `<MeasurementsPage />` with the commands mocked at `services/dimensionGuide.ts`, asserts exact call arguments (and,
  C8(e), their order) and the rendered text, and would fail on a wrong outcome (C2(b) mounts the real `Assistant`, so a
  registration would show its button; C7(b) and C9(b) push a reorder first, so the disabled `UndoButton` is
  discriminating; C9(a) asserts both the failed and the retried call). Review-mode reading checks: every write goes
  through `perform` → `save.track` and pushes `inverseOf`/`inverseOfSet`, except the dialog-confirmed removal
  (`'clear'`), a change of type or set (effect on `[itemType, setId]` → `clear()`), and a set's own measurement drawn
  by the set's lines (`'clear'`; see notes); reads are `reads.*` through `useWindowQuery`/`freshRead` (read guard
  green in `src/lib/query`); retired tests are exactly the declared ones (`id3_c1a`–`id3_c3b`, `cr34_c12a`–`c` with
  the file, `ic2_c11a`, `ic2_c11b`, the measurement parts of `ic2_c10c`/`ic2_c11c`), each mapped to a covering row;
  LY: `.sk-page`, `.sk-page-body` `min-width: 0`, `.sk-page-column` `max-width: 560px; min-width: 0`, nothing fixed
  wider, no `overflow-x: scroll`. KT.1: no `<button` or `role="switch"` in `features/settings/dimensions/`. UD.4
  inverses match the table (rename, field, order, add, removal without lines as add → update → reorder, ids resolved
  by key at undo time). The implementer's upstream claim on `set_leave_out` / `set_restore` confirmed in
  `crates/core/src/services/dimension_guide.rs` ~283–339.
- **Assumptions.** None contradicts 08E (VA-D3, VA-D5, VA-D6, MC-VA6) or the plan; all twelve go to the narrative.
  Assumption 8 (a set's own measurement drawn by its lines goes, with them, without a question) keeps IC2's behaviour
  and the plan's "no dialog in a set"; surfaced to the owner as a choice.
- **H1–H8.** Hold: frontend only, existing guide commands, no external write, no file or pixel work, no Tauri in logic.
- **Findings.** None blocking.
- **Notes** (`backlog_settings/VA2_measurements.md`, 7): UD.4's set row for a set-added measurement and the Review-mode
  sentence need folding (candidate `VA2·C10(e)`); a set's own measurement with lines goes without a question; a queued
  change dropped by a scope switch still reports "Saved"; the add menu is blank with no shop field; three candidate
  tests to fold or refuse; `va1_shell` / `ic2_c10b` edits outside the declared list (disclosed, Perimeter rule); old
  CSS left for VA3b.
