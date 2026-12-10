---
phase: VA3b_views_by_hand
title: The Views page by hand — views in the nav, the New view dialog with shot photos and a free reuse offer, the page header (name, shot with photos, set), the canvas with the example drawing (making, failed, ready, Redraw, Drawing / Shot), drawing lines with snapping, the line list, the line card in the Assistant (measures, ends, Across / Outside, kind, fine placement, delete), As published, sets, always saved with ⌘Z; the old Dimensions section and line editor removed
difficulty: high
projection: no
depends_on: [VA3a_views_backend]
blocked_on: none
implementer: fable
---
# VA3b — Views by hand (book `08E` VA-D5, VA-D7–VA-D10, VA-D12, VA-D14, VA-D16, VA-D18, VA-D19, MC-VA1, MC-VA4, MC-VA6; §5 step 3, screens)

**Tracker:** APPROVED (2026-12-10, opus, review r1: APPROVED_WITH_NOTES — perimeter = the 63 declared paths (`e5ac0c4e^..2d5e0873`); review checks green (vitest settings + settings-kit + lib/query 65 files / 424 tests, typecheck), implementer's full gate stands; all 46 rows have a boundary test that fails on a wrong outcome; EX.6, UD.4/UD.5, LY, KT, H1–H8 read; 7 notes in `backlog_settings/VA3b_views_by_hand.md`; not yet tried in the real app)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
The Views page on the kit over VA3a's backend, by hand (the setup agent is VA4): (U1) the Views group and New view;
(U2) the header and the canvas's example states; (U3) drawing, snapping (SN, `snapEnd`), the line list; (U4) the line
card, registered in the Assistant (AS), and its edits; (U5) As published (SV), sets (GS), undo over all of it (UD), the
old section, editor and their tests removed (VA-D19), the guide.
**Without the agent:** a drawn line is a draft `unplaced` ("pick a measurement", VA-D17's by-hand path) until a
measurement is picked; an armed line is confirmed at once. VA4b adds `thinking`, proposals and questions.
**Not here:** the setup call, `?` badges, the pill's pending items (VA4a/b); Try on (VA5); a Rust change.

## How to work this plan (flow.md §10, master_plan_settings.md §3)
One runner phase of 5 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `VA3b·C<n>(<row>)`. Tests are named after their row (`va3b_c1a_<slug>`).
- **Open details:** book `08E` VA-D5, VA-D7–VA-D12, VA-D14, VA-D16–VA-D19, MC-VA1, MC-VA4, MC-VA5, MC-VA6;
  `master_plan_settings.md` §4.2, §4.6, §4.9, §5 KT, LY, AS, UD, EX, OE, RC, SN, SV, DR, §6; the design README "The
  Views page" (data, line model, interactions 1–13, state colours) and `View Setup.dc.html` (`propose()`, `dimEl()`,
  `eff()`, `snap()`, the outside offset rule); CR36's line editor for the meaning of Across, the height in the opening
  and sums (`DimensionLineEditor.tsx`, read before deleting it); then the smallest option. Record each under
  **Assumptions** in the Review log.
- §3's Perimeter rule applies. Existing suites stay green unchanged, except these **declared retirements** (VA-D19: the
  old section and editor go; each covered by the rows named, listed in the handoff):
  - `id3_dimensions_section.test.tsx` (the file: `id3_c4a`–`id3_c6c` → C1, C2, C3, C4(c));
  - `id3_line_editor.test.tsx` (the file: `id3_c7a`–`id3_c11d` → C12–C15, VA3a·C14);
  - `ic1_line_editor.test.tsx` (`ic1_c9a`, `ic1_c9b` → C8, C15);
  - `ic2_guide_sets.test.tsx` (the file: `ic2_c10a`–`ic2_c10c`, `ic2_c12a`–`ic2_c12d` → C18, C3(a)–(b));
  - `cr34_parts_editor.test.tsx` (the file: `cr34_c19a`–`cr34_c19c` → C14(a), VA3a·C14(d));
  - `cr36_line_editor.test.tsx` (the file: `cr36_c14a`–`cr36_c17c` → C14, C15);
  - `id3_illustrator_section.test.tsx` and `id4_drawings_field.test.tsx`: their `../DimensionsSection` mock is removed
    (the module is gone; they mock `./dimensions/ViewsPage` if they need to).
- **Test boundary:** `<SettingsPage />` on Dimensions or `<ViewsPage itemType="Tables" viewId={3} />` with
  `@/services/dimensionGuide` and `@/services/viewSetup` mocked (`vi.mock`), wrapped in `AssistantProvider` with
  `<Assistant />`. jsdom has no layout: the tests stub the canvas's `getBoundingClientRect` to `{left: 0, top: 0,
  width: 800, height: 520}` and mock `dimensions/useStageSize` to `{width: 800, height: 520}`; pointer events use
  `clientX/clientY` in that box. The fixture: Tables › Front (id 3, shot 1 `Front`, example ready 1024 × 666,
  outline 512 × 333 of a table silhouette), measurements Width (1), Height (2), Depth (3), Extensions (4, list); Front's
  lines Width (extent bottom, origin rule) and Height (extent right); eligible field Floor clearance not in the guide.
- **Layout (924 × 640)** is not a row (master plan §3).
- **Reviewer notes** go to `docs/implementation/backlog_settings/VA3b_views_by_hand.md`.
- **Implementer:** Claude Fable (`implementer: fable`).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The Views group in the nav; the New view dialog (shot photos, note, free reuse, Create makes the example) | 2 | 6 | yes (settings) |
| U2 | The page header (name, shot select with photos, ⋯ actions) and the canvas's example states, Redraw, Drawing / Shot, a view without an example | 4 | 9 | yes (settings) |
| U3 | Drawing lines, snapping (`snapEnd`, the shared table), armed lines, handles, the line list | 5 | 11 | yes (settings, shared test table) |
| U4 | The line card in the Assistant: measures (incl. Sum of…, Add from shop), ends, Drawn, Kind, Fine placement, delete, keyboard | 5 | 11 | yes (settings) |
| U5 | As published; sets; undo over the page; the old section and editor removed; the guide | 4 | 9 | yes (settings, tests, guide) |
| **Total** | | **20** | **46** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §7A, §10); `master_plan_settings.md` §3, §4.2, §4.6, §4.9, §5 (KT, LY, AS, UD, EX, OE,
  RC, SN, SV, DR), §6.
- Book `08E` §3 VA-D5, VA-D7–VA-D19, §4 MC-VA1, MC-VA4–MC-VA6.
- Design: README "The Views page" (all), "Kit components" 5–7; `View Setup.dc.html`; the render
  `claude_design/settings_views/prototype_render_1320x771.png`.
- Code: VA3a's `apps/desktop/src/services/viewSetup.ts`, `lib/query/{keys.ts, reads.ts}`; `services/dimensionGuide.ts`;
  `apps/desktop/src/features/settings/{DimensionsSection.tsx (views part), DimensionLineEditor.tsx (rules, Across,
  height, sums: what the card must still offer), GuideSetBar.tsx, ShotPicker.tsx (`previewUrl(example_path)`)}`;
  `services/illustrations.ts` (`illustrationUrl`); VA1's kit; VA2's `useDimensionsNav.ts`, `guideUndo.ts`.
- Tests to copy from: `id3_dimensions_section.test.tsx`, `cr36_line_editor.test.tsx`, `ic2_guide_sets.test.tsx` (mocks
  and fixtures, before retiring them); VA2's `va2_measurements.test.tsx`.

## What planning found (verified in code, 2026-12-09)
- **Example photos are template files shown grey by CSS** (`ShotPicker.tsx` uses `previewUrl(example_path)`, the
  design's black-and-white is `filter: grayscale(1)`); `GuideShotDto` carries `example_path`.
- **A view's shot change today is one command** (`…ViewUpdate(id, name, container)`; in a set `…SetViewUpdate`); the
  example is a separate paid command (VA3a `viewExampleMake`), so a shot change is two steps (EX.6).
- **The old editor's functions** to keep on the new page (VA-D19): views add / rename / shot / order / detail views /
  remove (asks: drawings go too), the kept reference (shown, removable), lines per rule with side, row, direction, flip,
  Across and its height, sums, parts, sets (leave out, restore, marks, the set's shot picker, "Use the Original's").
  `direction` and `flip` (spots / aligned lines) have no place in the design's card: they stay as the spec has them
  (a line drawn on the example is drawn straight, RC).
- **jsdom has no layout**: pointer math needs the stubs named in "How to work this plan".

## Unit 1 — Views in the nav; New view

**Unit id:** `VA3b·U1` · **Rows:** VA3b·C1–C2 · **Changes app files:** yes

### Goal
VA-D5: the Views group lists the views of the guide being edited (Original or the set's), each a rich row opening the
Views page; `+ New view` opens the New view dialog (VA-D8 (a), VA-D9): Name, a grid of shot photos, Detail of, the note,
the free offers, `Create view` making the view and its example.

### Files
New: `apps/desktop/src/features/settings/dimensions/{ViewsPage.tsx, NewViewDialog.tsx}`, `…/__tests__/va3b_new_view.test.tsx`.
Edited: `dimensions/useDimensionsNav.ts` (rows open `ViewsPage`), `SettingsPage.tsx`.

### Core mechanisms
None.

### Ordered tasks
1. `useDimensionsNav`: Views rows from the effective guide of the chosen set (the page's set, shared through the
   Dimensions state); sub `Shot <n> · <name>`, `Detail of <view>` for a detail view, `No shot` without one.
2. `NewViewDialog` (kit `Dialog`): Name; the shot grid (buttons with the shot's photo, `aria-pressed`); `Detail of`
   (`FieldSelect`, `None` + the views); the note (§4.9); when `viewExampleSources(type, null, shot)` has entries, a
   `Segmented` / radio list `Make a new one (about 3¢)` | `Use the drawing of <sku> (free)`; one `PrimaryButton` `Create
   view`.
3. Create: `…ViewAdd` (or `…SetViewAdd`), then `viewExampleUse` (free choice) or `viewExampleMake` (default); the page
   opens on the new view; the undo stack is cleared (a paid action, UD.5) or gets the add's inverse (free reuse).
4. Tests (C1–C2).

### Criteria (2 criteria, 6 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| VA3b·C1(a) | views in the nav | Dimensions open; the guide has Front (shot 1 `Front`), Top (detail of Front, shot 1), Back (no shot) | the Views group's rows read `Front` / `Shot 1 · Front`, `Top` / `Detail of Front`, `Back` / `No shot`, then `+ New view`; clicking `Front` shows the page header title `Front` | VA-D5, VA-D7 |
| VA3b·C1(b) | a set's views | a set `2 ext` (chosen in the page's `Set`) adds the view Extended and leaves out Back | the rows read `Front`, `Top`, `Extended` (no `Back`) | VA-D5, GS.2 |
| VA3b·C2(a) | the dialog | click `+ New view` | `dialog` `New view` with `textbox` `Name`; one button per shot, each holding an `img` named `Shot <n> · <name>`; `combobox` `Detail of`; the text `Creating makes an example drawing in the house style: a few seconds, about 3¢.`; exactly one `PrimaryButton`, `Create view`, `disabled` until a name and a shot are chosen | VA-D8 (a), VA-D9, KT.5 |
| VA3b·C2(b) | a shot already used | pick shot 1 (Front uses it) | the text `A shot can feed several views.` is shown; with shot 3 (unused) it is not | VA-D9 |
| VA3b·C2(c) | create makes the example | Name `Side`, shot 2, `Create view` (no sources) | `…ViewAdd('Tables', 'Side', 2, null)` once, then `viewExampleMake(<new id>, 2)` once; the page shows `Side` with `Making the example drawing…` and `About 3¢`; `UndoButton` `disabled` | VA-D9, EX.4, UD.5 |
| VA3b·C2(d) | the free offer | sources for shot 2: the piece `TB-104`; choose `Use the drawing of TB-104 (free)`; `Create view` | `viewExampleUse(<new id>, 2, <that source>)` once; `viewExampleMake` not called | VA-D9, EX.3 |

### Unit test commands
`cd apps/desktop && npx vitest run src/features/settings` · `npm run typecheck`

## Unit 2 — The header and the canvas

**Unit id:** `VA3b·U2` · **Rows:** VA3b·C3–C6 · **Changes app files:** yes

### Goal
VA-D7: the page header (renamable name; `ShotSelect` with photos, VA-D8 (a); `Set`; ⋯ actions: Move earlier / later,
Remove view, Remove the kept drawing; `UndoButton`, `SaveStatus`); the canvas (`CanvasStage`) in each example state;
`Redraw example · about 3¢`; `Drawing` / `Shot` (VA-D8 (b)); a view with no example (VA-D19).

### Files
New: `dimensions/{ViewCanvas.tsx, ShotSelect.tsx, useStageSize.ts}`, `…/__tests__/va3b_views_page.test.tsx`. Edited:
`ViewsPage.tsx`, `kit.css` only if a kit value is missing (named in the handoff).

### Core mechanisms
None.

### Ordered tasks
1. Header: title → `…ViewUpdate(id, name, container)` (set: `…SetViewUpdate`, title disabled unless the view is the
   set's own, as today); `ShotSelect`; ⋯ `Menu`; in a set ⋯ offers `Leave out of this set` and, for a changed shot,
   `Use the Original's shot`.
2. Shot change: `…ViewUpdate` with the new shot; then `viewExampleGet(view, shot)`: none or failed → `viewExampleMake`
   (stack cleared); ready → nothing more (the inverse pushed).
3. Canvas states from `viewExampleGet`: `generating`, `failed` (`Try again` → `viewExampleMake`), `ready` (the drawing,
   the lines layer, the tools: `Redraw example · about 3¢`, `As published` (U5), `Drawing` / `Shot`); a check note
   (`reason` on `ready`) shown as `The check noted: <reason>` beside Redraw; no row → the shot's photo with `Make the
   example drawing (about 3¢)` and `Use a drawing from a recent piece` (a `Menu` of `viewExampleSources`).
4. Tests (C3–C6).

### Criteria (4 criteria, 9 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| VA3b·C3(a) | rename | click the title `Front`; type `Front view`; Enter | `…ViewUpdate(3, 'Front view', 1)` once; `Saved` | VA-D7, UD.6 |
| VA3b·C3(b) | shot select with photos | the header | `combobox` `Shot` holds an `img` named `Shot 1 · Front` and the text `Shot 1 · Front`; its options each hold their shot's `img` | VA-D8 (a) |
| VA3b·C3(c) | ⋯ actions | ⋯ › `Remove view`, confirm; ⋯ › `Remove the kept drawing` (a reference kept); ⋯ › `Move later` | `dialog` `Remove Front?` with `Its drawings on pieces go too.`; then `…ViewRemove(3)` and `UndoButton` `disabled`; `…ReferenceRemove(3)`; `…ViewsReorder('Tables', [<Front moved one later>])` | VA-D19 (old functions kept), UD.5 |
| VA3b·C4(a) | making | `viewExampleGet` → `generating` | `Making the example drawing…` and `About 3¢`; no line layer | MC-VA1, VA-D9 |
| VA3b·C4(b) | failed and Try again | `failed`, reason `rate limited`; click `Try again` | `The example drawing could not be made: rate limited`; `viewExampleMake(3, 1)` once | MC-VA1 |
| VA3b·C4(c) | ready, Redraw | `ready` with `reason` `the legs are thinner`; click `Redraw example · about 3¢` | the drawing `img`; `The check noted: the legs are thinner`; `viewExampleMake(3, 1)` once; `UndoButton` `disabled` | VA-D9, EX.4, UD.5 |
| VA3b·C4(d) | a view without an example | `viewExampleGet` → `null`; sources: the kept reference | the shot's photo `img`; buttons `Make the example drawing (about 3¢)` and `Use a drawing from a recent piece`; the second's menu lists `Use the kept drawing (free)`; choosing it calls `viewExampleUse(3, 1, <reference>)`; nothing is made by itself (`viewExampleMake` not called on open) | VA-D19, EX.6 |
| VA3b·C5(a) | a shot change | choose `Shot 2 · Side` (no example for 2); then back to `Shot 1 · Front` (ready) | `…ViewUpdate(3, 'Front', 2)` then `viewExampleMake(3, 2)`; back: `…ViewUpdate(3, 'Front', 1)` and no `viewExampleMake` | VA-D9, EX.1, EX.6 |
| VA3b·C6(a) | Drawing / Shot | click `Shot` in the `Segmented` `Show`; then `Drawing` | `Shot`: the shot's photo `img` (alt `Shot 1 · Front example photo`) and no line in the canvas; `Drawing`: the drawing and its lines back | VA-D8 (b) |

### Unit test commands
`cd apps/desktop && npx vitest run src/features/settings` · `npm run typecheck`

## Unit 3 — Drawing, snapping, the line list

**Unit id:** `VA3b·U3` · **Rows:** VA3b·C7–C11 · **Changes app files:** yes

### Goal
VA-D10, MC-VA4: drag across the drawing (crosshair) to add a line; ends snap (`snapEnd`, SN), ⌥ off; `+ Add line` arms a
measurement; the selected line's handles move its ends; the side panel's `ItemList` `Lines · n` with states, ↑/↓ for
Outside lines sharing a side, a line with no place on the example armed for re-placement (OE (4)).

### Files
New: `dimensions/{snap.ts, words.ts}`, `dimensions/__tests__/snap.test.ts`, `crates/illustrate/fixtures/snap_cases.json`
(a shared test table, written from SN's rules on synthetic outlines; VA4a's Rust test reads the same file),
`…/__tests__/va3b_drawing.test.tsx`. Edited: `ViewCanvas.tsx`, `ViewsPage.tsx`.

### Core mechanisms
- `snap.ts` `snapEnd(point, outline, radius, alt)` (SN.2–SN.3) — C7, every case of `snap_cases.json`.

### Ordered tasks
1. `snapEnd` and the case table (≥ 12 cases: each candidate kind of SN.2, x and y independent, outside the radius, a tie,
   ⌥).
2. Drawing: pointer down on the drawing (not a handle) → a live line; up: shorter than 16 display px → nothing; else
   `viewDraftAdd(view, set, {a, b, kind: 'single', placement: 'outside', side})` with snapped normalised ends; `side`
   `bottom` for a horizontal line (|dx| ≥ |dy|), `right` for a vertical one. Without the agent the draft stays
   `unplaced` and is selected.
3. Armed: `+ Add line` `Menu` (the measurements not on the view; footnote §4.9; `Every measurement is on this view.`
   when none); armed → the button `Drawing <name>… (Esc to cancel)`; the next line → `viewDraftAdd` with the dimension,
   then `viewDraftConfirm` (confirmed at once).
4. Handles on the selected line; drag → snapped; a draft → `viewDraftUpdate(id, {a | b})`; a confirmed line →
   `viewLineMove(view, set, dimension, a, b)`.
5. The list: confirmed lines (guide order), then drafts; title = the measurement's (or sum's) name or `Pick
   measurement`; sub = `stateWords`; dot by state; ↑/↓ swap the `row` of two Outside lines on the same side (two
   `…LineSet`s, one undo entry); an `origin: none` line's sub `Place it on the drawing`; selecting it arms its
   re-placement (the next line → `viewLineMove`).
6. Tests (C7–C11).

### Criteria (5 criteria, 11 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| VA3b·C7(a) | snapping | every case of `snap_cases.json` through `snapEnd` | each result equals the case's expected point | SN.2, SN.3, MC-VA4 |
| VA3b·C7(b) | ⌥ never snaps | a case point within the radius with `alt: true` | the point normalised unchanged | SN.3, MC-VA4 |
| VA3b·C8(a) | a drawn line | drag from (102, 400) to (698, 403) (display px; the table's legs' outer edges at x 100 and 700 on that row) | `viewDraftAdd(3, null, {a: {x: 100/800, y: <snapped>}, b: {x: 700/800, …}, kind: 'single', placement: 'outside', side: 'bottom'})` once; the list's new row reads `Pick measurement` · `Could not be placed`; it is selected | VA-D10, SN, DR.2 |
| VA3b·C8(b) | too short | drag 10 px | no call | VA-D10 |
| VA3b·C9(a) | armed | `+ Add line` › `Depth`; draw | the button reads `Drawing Depth… (Esc to cancel)` while armed; `viewDraftAdd` with `dimension_id: 3`, then `viewDraftConfirm(<draft id>)`; the row `Depth` · `Confirmed`; the button reads `+ Add line` again | VA-D10 |
| VA3b·C9(b) | Esc disarms | arm `Depth`; Escape | the button reads `+ Add line`; a drawn line now has no dimension | VA-D10, VA-D18 |
| VA3b·C9(c) | the menu | open `+ Add line` | items `Depth`, `Extensions` (not Width, Height: on the view); the footnote `Or just draw on the example; the assistant works out what it measures.` | VA-D10, [design] |
| VA3b·C10(a) | moving an end | select `Width`; drag its right handle to (720, 560) | `viewLineMove(3, null, 1, <a>, <snapped b>)` once; with ⌥ held, `b` is the unsnapped point | VA-D11 ("Between by dragging ends"), SN.3, DR.5 |
| VA3b·C11(a) | the list | the fixture plus a draft | `ItemList` header `Lines · 3`; rows `Width` · `Confirmed`, `Height` · `Confirmed`, `Pick measurement` · `Could not be placed`, with dots `data-state` `confirmed`, `confirmed`, `unplaced` | VA-D7, VA-D11, [design] |
| VA3b·C11(b) | ↑/↓ on one side | two Outside bottom lines Width (row 0) and Depth (row 1); Depth's ↑ | `…LineSet(3, 3, {…, row: 0})` and `…LineSet(3, 1, {…, row: 1})`; one ⌘Z calls both back | [design] (interaction 9), UD.4 |
| VA3b·C11(c) | a line with no place on the example | Depth a legacy `spots` line (`origin: none`); select it; draw | its row's sub `Place it on the drawing`; the add button reads `Drawing Depth… (Esc to cancel)`; the drawn line calls `viewLineMove(3, null, 3, a, b)` | OE (4), VA-D19 |

### Unit test commands
`cd apps/desktop && npx vitest run src/features/settings` · `npm run typecheck`

## Unit 4 — The line card in the Assistant

**Unit id:** `VA3b·U4` · **Rows:** VA3b·C12–C16 · **Changes app files:** yes

### Goal
AS, VA-D11 (by hand): the Views page registers with the Assistant (`contextLabel` `Dimensions · <view>`, `emptyText`
§4.9, the selection); the card for the selected line: Measures (measurements, `Sum of…`, `Add from shop: <field>`),
Between (`<a> and <b>` + the drag hint), Drawn (Across / Outside), Kind (shown), Fine placement (Side, Distance,
Number, Drawn at for an Across gap), `Delete line`; ⌫ / Delete and Esc (VA-D18).

### Files
New: `dimensions/LineCard.tsx`, `…/__tests__/va3b_line_card.test.tsx`. Edited: `ViewsPage.tsx`, `words.ts`.

### Core mechanisms
None.

### Ordered tasks
1. `useAssistantRegistration('views', {contextLabel, emptyText, unavailable: null, pending: [], selection, select,
   renderSubject, renderBody})` (pending and unavailable become real in VA4b). VA1 reviewer note 1 (master plan v2):
   `useAssistantRegistration` calls `update` after every render and `update` publishes on any new object, so a page
   that registers inline and also reads `useAssistant()` re-renders without end. Fix it in the kit (`update` publishes
   only when a field changed, or the hook keeps the last registration and compares) and test it: a page that registers
   inline and reads `useAssistant()` renders a bounded number of times.
2. `LineCard` for an unplaced draft: the sentence `Pick what this line measures, then drag the dots onto its two ends on
   the piece.`; Measures → `viewDraftUpdate(id, {dimension_id})` then `viewDraftConfirm(id)`; `Add from shop: <field>` →
   `…DimensionAdd(type, key)` (set: `…SetDimensionAdd`) first.
3. `LineCard` for a confirmed line: Measures (another measurement → a revision draft: `viewDraftAdd({line_id, dimension_id,
   a, b, kind, placement, side})` + `viewDraftConfirm`, DR.4); `Sum of…` (a checklist, ≥ 2, `Add sum line`); Between;
   Drawn → `…LineSet` with `placement` (RC is not re-run: the rule stays unless ends move); Kind text (`One line`,
   `One per <part>`, `Sum (<A> + <B>)`); Fine placement `Disclosure`: Side `Segmented` (Top / Bottom or Left / Right by
   orientation), Distance (`<input type="range">` −10…60 in the design's units, `distance = value / 34` to 2 decimals),
   Number `Segmented` (`On line` / `Above` / `Below`, or `On line` / `Left` / `Right`), Drawn at (`range` 5…95, only for
   a gap drawn Across → `across_height = value / 100`); each a `…LineSet`; `Delete line` (set: `Leave out of this set`).
4. Keys: ⌫ / Delete with a line selected and focus outside a field → delete; Esc → the topmost of: an open menu, the
   armed measurement, the selection. VA1 reviewer note 2 (master plan v2): the kit's `Assistant` takes every Esc in the
   capture phase while its card is open, so the page's Esc (armed add, a field's revert, the selection) never arrives.
   Fix it in the kit: the Assistant does not take an Esc whose target is a field, and the registration can say the page
   has a layer above the card (an armed add, a selection); C16(c) must pass with the card open.
5. Tests (C12–C16).

### Criteria (5 criteria, 11 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| VA3b·C12(a) | the card opens on a selection | click the row `Width` | the Assistant's card is open with `✦ Assistant`, `Dimensions · Front`, the subject `Width` · `Confirmed`; before any selection, opening the circle shows `Select a line to edit it. To add one, use + Add line, or just draw on the example.` | AS.2–AS.4, VA-D4, VA-D7 |
| VA3b·C13(a) | picking a measurement | select the unplaced draft; choose `Depth` in `Measures` | the card's sentence as task 2; `viewDraftUpdate(<id>, {dimension_id: 3})` then `viewDraftConfirm(<id>)`; the row `Depth` · `Confirmed` | VA-D11, VA-D17, DR.4 |
| VA3b·C13(b) | add from the shop | the same; choose `Add from shop: Floor clearance` | `…DimensionAdd('Tables', 'floor_clearance')`, then `viewDraftUpdate` with its new id, then `viewDraftConfirm` | VA-D11 ("Add from shop") |
| VA3b·C13(c) | a sum | `Measures` › `Sum of…`; tick `Width`, `Extensions`; `Add sum line` | `Add sum line` disabled before the second tick; `viewDraftUpdate(<id>, {sum_of: [1, 4], kind: 'sum'})` then `viewDraftConfirm`; the card's Kind reads `Sum (Width + Extensions)` | VA-D11, LA3 |
| VA3b·C14(a) | another measurement on a confirmed line | Width selected; choose `Depth` in `Measures` | `viewDraftAdd(3, null, {line_id: <Width's line>, dimension_id: 3, a, b, kind: 'single', placement: 'outside', side: 'bottom'})` then `viewDraftConfirm`; the list shows `Depth` where `Width` was | DR.4 |
| VA3b·C14(b) | Drawn and Kind | a gap line Leg gap (Across); click `Outside` in `Drawn`; Extensions (parts) selected | `…LineSet(3, <Leg gap>, {…, placement: 'outside'})`; Extensions' Kind reads `One per extension` | VA-D11, LA2, LC6 |
| VA3b·C15(a) | fine placement | Width; open `Fine placement`; `Side` › `Top`; Distance to 34; `Number` › `Above` | three `…LineSet` calls with, in turn, `side: 'top'`; `distance: 1`; `number_side: 'above'`; `Drawn at` not shown | VA-D11, VA-D12, LX.2, LX.3 |
| VA3b·C15(b) | drawn at | Leg gap (gap, Across); `Drawn at` to 30 | `…LineSet(3, <Leg gap>, {…, across_height: 0.3})`; for Leg gap `Outside` the `Drawn at` control is absent | VA-D12, LA2 |
| VA3b·C16(a) | delete and undo | Width selected; press Backspace (focus on the canvas); then ⌘Z | `…LineRemove(<Width's line id>)`; then `…LineSet(3, 1, <Width's previous spec>)` | VA-D18, UD.4 |
| VA3b·C16(b) | ⌫ in a field does not delete | focus the Fine placement's Distance; Backspace | no `…LineRemove` | VA-D18 |
| VA3b·C16(c) | Esc order | arm `Depth` with the `+ Add line` menu open; Escape ×3 | first the menu closes; then the button reads `+ Add line`; then no line is selected (the card shows the empty text) | VA-D18 |

### Unit test commands
`cd apps/desktop && npx vitest run src/features/settings src/components/settings-kit` · `npm run typecheck`

## Unit 5 — As published; sets; undo; the old section removed; the guide

**Unit id:** `VA3b·U5` · **Rows:** VA3b·C17–C20 · **Changes app files:** yes

### Goal
VA-D14 (As published through `viewExampleRender`), VA-D16 (Set select, banner, marks, ghosted lines with ↺, delete =
leave out), MC-VA6 over the page (UD.4's line, view and draft rows; UD.5), VA-D19 (the old files and tests removed).

### Files
New: `…/__tests__/va3b_sets_and_preview.test.tsx`. Edited: `ViewsPage.tsx`, `ViewCanvas.tsx`, `guideUndo.ts`,
`useDimensionsNav.ts`, `SettingsPage.tsx`. Deleted: `apps/desktop/src/features/settings/{DimensionsSection.tsx,
DimensionLineEditor.tsx, GuideSetBar.tsx, ShotPicker.tsx}` and the declared test files; `docs/guide/{01_product.md,
02_architecture.md, 03_rules_and_principles.md, 04_change_impact.md}`.

### Core mechanisms
- `guideUndo.ts` `inverseOf` for the line, view and draft changes of UD.4 — C19.

### Ordered tasks
1. `As published` `Switch` in the canvas tools: on → `viewExampleRender(view, set, null)` shown as the canvas image,
   the line layer hidden, editing off; off → back.
2. Sets: `Set` `QuietSelect` in the header (only when the template has sets); the banner (§4.9 with the counts of this
   view's `marks`); row marks; left-out lines (`left_out.lines` of this view) ghosted in the list with `↺` →
   `…SetRestore(set, 'line', id)`; every edit through the set's commands; delete = `…SetLeaveOut(set, 'line', id)`.
3. Undo: every Views page change through `run(command, inverse)` (VA2's helper); UD.5 clears (view removal, paid
   actions, a change of item type, set or view).
4. Delete the old files; remove the declared tests; guide; tests (C17–C20).

### Criteria (4 criteria, 9 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| VA3b·C17(a) | As published | click `As published`; then again | `viewExampleRender(3, null, null)` once; the canvas `img` has that path's URL and no line handles or draft lines are shown; off: the drawing and lines back | VA-D14, SV.2 |
| VA3b·C18(a) | a set on the page | `Set` › `2 ext` (Front's marks: Leg gap `added`, Height `left_out`, Width `changed`) | the banner reads `Editing set "2 ext" · <rule>`, `Only differences from the Original are kept: 1 added · 1 left out · 1 changed on this view`, `Sets are made in Shooting templates`; rows show `Added in this set`, `Changed in this set`; a ghost row `Height` with `Left out of this set` and `↺` | VA-D16, GS.9 |
| VA3b·C18(b) | edits in a set | in `2 ext`: `↺` on Height; `Delete line` on Leg gap (it reads `Leave out of this set`); `Drawn` › `Outside` on Width | `…SetRestore(7, 'line', <Height's line>)`; `…SetLeaveOut(7, 'line', <Leg gap's line>)`; `…SetLineSet(7, 3, 1, {…, placement: 'outside'})`; no Original command called | VA-D16, GS.3 |
| VA3b·C19(a) | undo a spec change | C15(a)'s `Side` › `Top`; ⌘Z | `…LineSet(3, 1, <the spec before>)`; `Undone` | UD.4, MC-VA6 |
| VA3b·C19(b) | undo a confirm | C13(a); then ⌘Z | `…LineRemove(<the new line>)` and `viewDraftAdd(3, null, <the draft's ends, kind, placement, side, no dimension>)` | UD.4 |
| VA3b·C19(c) | undo a rename and a free shot change | C3(a), C5(a)'s second step (to a ready shot); ⌘Z twice | `…ViewUpdate(3, 'Front view', 2)`… then `…ViewUpdate(3, 'Front', <shot>)` in reverse order, each with the values before | UD.4 |
| VA3b·C19(d) | scope clears | a change, then select another view in the nav | `UndoButton` `disabled` | UD.5 |
| VA3b·C20(a) | the old section is gone | `grep`-equivalent: import `@/features/settings/DimensionsSection` | the module does not exist (the test asserts `import.meta.glob('../DimensionsSection.tsx')` is empty); `<SettingsPage />` on Dimensions › `Front` shows `ViewsPage` | VA-D19 |
| VA3b·C20(b) | an existing view opens with its lines | Front with Width (extent, origin rule), Height (extent), Depth (legacy spots, origin none) and a ready example | Width and Height drawn on the example at OE's ends (their `<line>` elements' endpoints at the normalised ends × 800 × 520); Depth listed with `Place it on the drawing`, not drawn | VA-D19, OE |

### Unit test commands
`cd apps/desktop && npx vitest run src/features/settings src/components/settings-kit src/lib/query` · `npm run typecheck`

## Carried from VA2 review (master plan v3; do these in the unit that touches the file)
1. **Dropped queued change reports "Saved"** (VA2 note 3): in `MeasurementsPage.tsx` `perform` and in the Views page's
   same shape, a queued change dropped because the type, set or view changed must not be tracked as a success (reject
   it, or do not track it). Test: a pending save, a blurred name, then another type → `SaveStatus` never reads `Saved`
   for the dropped change.
2. **Empty "+ Add from the shop"** (VA2 note 4): with no eligible shop field the menu shows `No shop fields yet: set up
   Shopify first.` (add to §4.9). Test: no fields → that text.
3. **Perimeter** (VA2 note 6): removing the old views section touches `va1_shell.test.tsx` (the old sections' count)
   and `ic2_*` tests; list them among the declared retirements.
4. **Old CSS** (VA2 note 7): delete `.guide-row-label`, `.guide-row-hint`, `.guide-no-template` from `workspace.css`
   with the old section.
5. **UD.4 set row** (VA2 note 1): lines and views in a set follow the v3 row; add a row: leave out a measurement the set
   added and the set's lines draw → the lines go, `UndoButton` disabled.

## Carried from VA3a review (master plan v4; small backend fixes, each with one test)
1. **Tilted Across ends** (RC.4): `illustrate::lines::across_height_of` (or `setup::rule_for`) uses the mean y of the
   two drawn ends when they differ; test: ends at y 0.50 and 0.52 → `across_height` 0.51.
2. **Refused Redraw** (EX.4): `example_begin` refused (`no_key` / `day_limit` / `offline`) with a `ready` row for the
   key keeps that row; test: ready, then a refused begin → the read still answers `ready`.
3. **Moving a parts line's ends** (`commands/view_setup.rs` `view_line_move`): carry `part`, `direction`, `flip` like
   `row`, and move the rule choice into the service (the reviewer's note: no business logic in the command); test: a
   flipped parts line moved stays flipped with its part's name.
4. **As published, legacy Across gap**: drawn at its across height (rule path), as a piece draws it; test on
   `example_render`.
5. **Rule choice in a set** (VA3a note 3): pass the set to `rule_for`, so a set's shot is used.

## Closing gate (once, after the last unit; master_plan_settings.md §3)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`npm run typecheck` · `npm test`.

## Guide files (flow §7A)
- `docs/guide/02_architecture.md` §Frontend structure: the Views page — `dimensions/{ViewsPage, ViewCanvas, LineCard,
  NewViewDialog, ShotSelect, snap.ts, words.ts, useStageSize.ts}`; the Assistant registration; the old section and editor
  gone.
- `docs/guide/03_rules_and_principles.md` §Dimension illustrator rules: an example drawing is made only from New view,
  a shot change to a shot without one, Redraw, Make, Try again; Settings lines are drawn on the example, never typed.
- `docs/guide/04_change_impact.md`: **Snapping ↔ the setup agent** — `snap.ts` `snapEnd` and research's
  `setup::snap_end` (VA4a) implement SN identically; `crates/illustrate/fixtures/snap_cases.json` is asserted by both;
  change one, change both; tests `npx vitest run src/features/settings/dimensions` (and VA4a's Rust row).
- `docs/guide/01_product.md` the Dimensions guide row: Measurements and Views pages; the example drawing (about 3¢);
  As published.

## Review mode
The reviewer runs, once: `cd apps/desktop && npx vitest run src/features/settings src/components/settings-kit
src/lib/query` · `npm run typecheck`. The implementer's full-suite stamp stands. Only B1–B4 block. Also check, by
reading: LY on the Views page (`kit.css` / page CSS: nav 190, side panel `clamp(290px, 26vw, 340px)`, canvas container
query, header wrap; the ItemList's bottom spacing for the Assistant, design README §5); `viewExampleMake` is called only
from New view's Create, a shot change to a shot without a ready example, Redraw, Make, Try again (EX.6); every write
goes through `run` with an inverse or clears the stack (UD.4, UD.5); no page-local button/select/switch styles (KT.1);
the retired tests are exactly the declared ones.

## Manual try-out (the narrative is built from this)
On the work Mac, with its real data. **Paid:** each example drawing made is about 3¢ (two or three in this try-out: about
10¢ in total).
1. Settings → Dimensions → Tables: the Views are listed in the nav with their shots. Open an existing view: it shows its
   shot's photo with "Make the example drawing (about 3¢)" and "Use a drawing from a recent piece". Use a recent piece's
   drawing (free): its lines appear on it; a line the example cannot place says "Place it on the drawing".
2. "+ New view": the shots show their photos; pick one, name it, Create (about 3¢): "Making the example drawing…", then
   the drawing.
3. Drag across the legs: the ends jump to the legs' edges (hold ⌥ to stop that); the line says "Pick measurement";
   pick Leg gap: it is confirmed. "+ Add line" › Depth, draw it: confirmed at once.
4. Select a line: the round Assistant opens its card on the right; set Drawn Across, move Fine placement's Distance and
   Number; ⌘Z undoes each.
5. Switch "As published": the drawing as it will be published, with the numbers of your latest table (a name where no
   table has the value).
6. Switch "Shot": the black-and-white photo; back to "Drawing".
7. On a type with sets: choose a set; the banner counts the differences; leave a line out and bring it back (↺).
8. Smallest window: the whole drawing stays visible; nothing cut off at the right.

## Review log

### 2026-12-10 — implement r1 (claude fable)
**Built.** Backend first (`e5ac0c4e`): the five fixes carried from the VA3a review (a tilted Across line's height is the
mean of its ends; a refused Redraw keeps a `ready` example; moving a parts line's ends keeps its part, direction and
flip, and the rule choice lives in the service as `IllustratorApi::line_move`; As published draws a legacy Across gap
at its height; `rule_for` takes the set), plus one new seam: `ViewExampleDto.drawing_path` (`IllustratorApi::
example_path`), so the canvas shows the ready drawing without another command. U1 (`f0e6691d`): the drawer's Views
group from the chosen set's guide, `+ New view` and `NewViewDialog`. U2 (`ede191e3`): `ViewsPage` (header: rename, shot
by photo, Set, ⋯, Undo, save status) and `ViewCanvas`'s example states. U3 (`55b286c6`): drawing and moving lines on
the example with `snap.ts`, `lineModel.ts`, the line list with ↑/↓, `crates/illustrate/fixtures/snap_cases.json`.
U4 (`bffc57ff`): `LineCard` in the window's Assistant, the page's keys. U5 (`8a105640`): As published, the set's banner,
marks and left-out lines with ↺, undo over every change (`inverseOfViews`), the old section, editor, set bar and shot
picker deleted with their declared tests and CSS, the carried VA2 items, the guide.

**Assumptions** (open details the plan left; the smallest option each time).
1. New view offers a free drawing as a small choice list ("Make a new one (about 3¢)" / "Use the kept drawing (free)" /
   "Use the drawing of <sku> (free)"), shown only when the chosen shot has one.
2. The canvas draws each line straight between its two ends; the outside offset, extension lines and numbers are seen
   with As published (the engine draws them), not rebuilt in the window.
3. Views order, a draft added and a draft edited push inverses although UD.4 does not list them; removing the kept
   drawing and leaving a view out of a set clear the stack.
4. In a set, the ⋯ menu has "Leave out of this set", "Use the Original's shot" (a view the set changed) and "Bring back
   <view>" per left-out view; only a view the set added can be renamed there (GS.3).
5. "Between" reads the ends' words when they have some, else words by the line's rule. Fine placement is offered for
   confirmed lines only; Drawn is fixed for outer-edge and repeated-parts lines (their rule decides it).
6. A confirmed line the example cannot place must be placed (select it, drag) before its measurement can be changed;
   the page says so.
7. As published is asked again when the view's lines change while it is on, and goes off when the shot is changed.
8. A line that goes Outside keeps its row when free, else takes the first free row on its side; a Side change takes the
   first free row (the Mac refuses a taken side and row).
9. Texts not in §4.9, written plainly: `Every measurement is on this view.`, `No recent piece has a drawing from this
   shot yet.`, `This view has no shot yet. Choose its shot in the header.`, `No view yet. A view is one drawing of the
   piece, made from one shot of the template.`, `Remove <name>?` / `Its drawings on pieces go too.`, `Place this line
   on the drawing first: select it and drag across the drawing.`, the ⋯ items (`Move earlier`, `Move later`, `Remove
   the kept drawing`, `Remove view`), `The shooting template has no shot yet.`, `Example drawing` (the dialog's group).
10. The drawer's Measurements count stays the Original's when a set is chosen.

**Deviations.**
1. **Rust changed** in a milestone whose closing gate lists only the frontend commands: the plan's own "Carried from
   VA3a review" asks for it. So the full gate of master plan §3 was run (below), not the three commands.
2. **C11(b)** ↑/↓: three `…LineSet` calls (the first line parked on a free row, then the two rows written), not two:
   the Mac refuses a line set onto a side and row another line holds. The undo is the same swap.
3. **C10(a)**: the test drags to (698, 463), inside the 800 × 520 stage, not the plan's (720, 560), which lies outside
   it; ends are clamped to the drawing.
4. **C11(a)**: the row's state dot is the kit's `data-dot`, not `data-state`.
5. `viewDraftAdd` always carries `sum_of: []` (the DTO requires the key).
6. A refused Redraw with a ready drawing keeps the drawing and shows the refusal as the page's alert (EX.4, carried 2),
   not the failed state.
7. **Kit parts extended** (KT: a new need extends the kit): `Menu` (`aria-label`, `open` / `onOpenChange`),
   `CanvasStage` (`aspect`), the Assistant (`Registration.layer`; Esc in a field never closes the card; `useAssistant`
   follows only `open`), `kit.css` (the Views page's layout and line layer, following VA2's precedent of page layout in
   `kit.css`).
8. **Files outside the plan's lists:** `dimensions/lineModel.ts`; the test helpers `__tests__/va3b_mocks.ts` and
   `va3b_fixture.tsx`; `settings-kit/__tests__/va3b_assistant.test.tsx`; `dimensions/__tests__/guideUndo.test.ts`
   (the U5 core mechanism); type exports in `services/viewSetup.ts`.
9. **Test edits beyond the declared retirements:** `va2_measurements_sets.test.tsx` (`va2_c11a` now asserts the Views
   page instead of the old list, and gained a `@/services/viewSetup` mock and the carried test 5);
   `va2_measurements.test.tsx` (the carried tests 1 and 2); `va1_shell.test.tsx` (its `DimensionsSection` mock removed).
10. **Old CSS:** besides `.guide-row-label`, `.guide-row-hint` and `.guide-no-template`, every other `.guide-*` and
    `.shot-picker*` rule of `workspace.css` that only the deleted files used is gone (`.guide-field-error` and
    `.guide-number` stay: the Illustrator section uses them).
11. **Carried VA2 item 1:** a dropped change is rejected, so it reads `Not saved`; its Retry cannot succeed from the
    other item type or set (it is refused again). The plan allowed "reject it, or do not track it".
12. One test (`va3b_c14b_a_line_that_goes_outside_never_takes_a_row_another_line_holds`) was added after the closing
    gate ran; its file and the typecheck were run alone afterwards (no production code changed after the gate).

**Not done here.** The page was not opened in the real app: layout (LY), drawing with a real pointer on a real stage
and a real paid example drawing are unchecked by this session. The manual try-out above is still to do.

### 2026-12-10 — review r1 (opus) — APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED; checkpoints `e5ac0c4e`, `f0e6691d`, `ede191e3`, `55b286c6`, `bffc57ff`, `8a105640`,
close `2d5e0873` all in `git log` on `feature/settings-kit`.
**Perimeter.** `git diff --stat e5ac0c4e^ 2d5e0873`: 63 paths, equal to the handoff's Created / Modified / Deleted
lists (extra files disclosed as deviations 7–9; Rust changes are the plan's own "Carried from VA3a review").
**Checks (Review mode, once).** `npx vitest run src/features/settings src/components/settings-kit src/lib/query` →
65 files, 424 passed; `npm run typecheck` → exit 0. The implementer's full gate at `8a105640` stands (3985 Rust, 2047 UI,
build, clippy, fmt); after it only one test file changed (`2d5e0873`), covered by the run above.
**Verified correct.**
- Every row C1(a)–C20(b) read against its production code and test: each test drives the page (`<SettingsPage />` or
  `<ViewsPage />` under `<Assistant />`) over a stateful pretend Mac and asserts the row's exact calls / text / state;
  each fails on a wrong outcome. Snap table re-derived by hand from SN.2–SN.3 (left/right/inner x edges, top, bottom,
  underside, stretcher, floor, the tie to the smaller, exactly-at-radius, ⌥): all 16 expected points correct.
- Deviations accepted: C11(b)'s parking `…LineSet` (the Mac really refuses a taken side and row: `line_place_taken`,
  `crates/core/src/error.rs`), the swap and its undo end in the right rows; C10(a)'s in-stage point; C11(a)'s `data-dot`.
- EX.6: `viewExampleMake` only through `makeExample`, called from New view's Create (no free source), a shot change to a
  shot with no / a failed example, and `ViewCanvas`'s Make, Try again, Redraw. A refused Redraw keeps a ready drawing
  (front and `example_begin`).
- UD: every write of the page goes through `change` (inverse or `'clear'`); `inverseOfViews` matches UD.4's line, view
  and draft rows (keys resolved at undo time, sums by member keys, set → `…SetRestore` / set commands only); clears on
  view removal, paid actions, kept-drawing removal, scope change. Extra inverses (views order, draft add/edit) are
  consistent with VA-D3.
- Kit fixes: `AssistantProvider.update` compares parts (bounded renders, tested); Esc is a field's own and yields to a
  page `layer` (tested; C16(c) passes with the card open).
- LY by reading: side `clamp(290px, 26vw, 340px)`, main `flex: 1; min-width: 0`, the frame `min(100%, (100cqh − 36px)
  × aspect, 960px | 1080px > 1.8:1)` in a `container-type: size` stage, header `flex-wrap: wrap`, list rows end 72 px.
- Carried VA3a 1–5 and VA2 1, 2, 5: each done with its test; `view_line_move` is now a pass-through to
  `IllustratorApi::line_move` (H8 better than before).
- H1–H8 hold; no test calls OpenAI or Shopify; no secret touched. Guide files updated as the plan lists.
- Assumptions 1–10: none contradicts 08E (relayed in the narrative).
**Notes** (7, `backlog_settings/VA3b_views_by_hand.md`): the dialog's own shot button (KT.1); `va2_c11a` re-derived
outside the declared list; C6(a) does not see the lines come back; a dropped change reads "Not saved" on another page;
"↺" named by its glyph; As published still takes card / ⌫ edits; the drawer count stays the Original's in a set.
**Lessons for plans.** A row's input point should lie inside the stubbed stage (C10(a)); a row that writes two lines
onto each other's place must allow for `line_place_taken` (C11(b)); name the kit's attribute (`data-dot`) in rows; list
tests of other milestones that a deletion re-derives.
