---
phase: MT2_mac_measuring
title: Measuring on the Mac — the tape button, the measuring popup built to the owner's design (Properties, then Dimensions with the drawing, the list, the current card, typing, the count question, notices, Done), the ⋯ tape menu, the development press button, Settings › Tape, the count field in Settings › Dimensions, the Health name
difficulty: normal
projection: no
depends_on: [MT1A_activity_signal]
blocked_on: none
implementer: opus
---
# MT2 — Measuring on the Mac (book `10I` §What the photographer gets, §The design, MC-MT5, MC-MT7, MC-MT8, MC-MT9, MC-MT11, MC-MT12, MC-MT14; screens)

**Tracker:** APPROVED 2026-12-12 (opus, review r2) — B1-1 resolved as corrected (list fields editable per entry on Properties, as the phone's start step); perimeter = the 4 allowed paths; C3(e) test + typecheck green; r1 notes N1–N5 carried (backlog_tape)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of `plans/MT1A_activity_signal.md` (inserted 2026-12-12; MT1 before it).)

## Goal
The Mac screens on MT1's commands: `master_plan_tape.md` §4.7 (screens), §4.9 (texts), §6 (delegated choices decided
once). After this milestone the owner measures an item on the Mac by typing, and in the development app with the
development tape. **The owner's design `docs/intention/evidence/design/10I_measuring_mac.dc.html` is the authority**
for layout, sizes, colours, states and words; read it as text before starting.
**Not built from the design:** the "Demo · press tape" button (a debug-only "Press tape" stands in, C10); the card's
status line ("Taken. Press again…" — owner: no explanation line under the reading); any Save, Skip, Retake, Confirm or
Cancel button. **Not here:** the phone (MT4); the real tape (MT5); any Rust change (a needed one is a declared
deviation and switches the closing gate to the full gate).

## How to work this plan (flow.md §10, master_plan_tape.md §3)
One runner phase of 3 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `MT2·C<n>(<row>)`. Tests are named after their row (`it('mt2_c5a …')`).
- **Open details:** the design file; book `10I` §The design, MC-MT5, MC-MT7, MC-MT8, MC-MT11, MC-MT12; `08E` (Settings
  kit); `master_plan_tape.md` §4.7, §4.9, §6; then the smallest option. Record each under **Assumptions**.
- **Test homes:** `apps/desktop/src/features/measuring/__tests__/{mt2_button, mt2_popup, mt2_properties,
  mt2_dimensions, mt2_drawing}.test.tsx`; `apps/desktop/src/lib/measuring/__tests__/mt2_helpers.test.ts`;
  `apps/desktop/src/features/settings/__tests__/{mt2_count_field, mt2_tape_page}.test.tsx`;
  `apps/desktop/src/features/health/__tests__/mt2_health.test.tsx`. Services mocked with
  `vi.mock('@/services/measuring')` (and `@/services/illustrations`, `@/services/dimensionGuide`); snapshots built
  by a helper `snapshotOf({...})` in `features/measuring/__tests__/fixtures.ts` (new) that fills MC-MT11's shape; the
  `measuring_changed` event driven through the mocked `onMeasuringChanged` as `bridge.ts` tests do.
- **Layout is not a criterion** (§3). The reviewer reads the CSS against the design; the owner sees it in the try-out.
  Sizes to keep: popup about 1000 × 620 over a dim; header 56 px; the drawing 520 × 520; list rows 44 px; the card
  value 36 px monospace with " cm"; the Done button 40 px dark; typing 60 ms a digit; the auto-advance animation
  500 ms; the list re-centres the current row only after 1 s without user scrolling; a notice shows about 1.6 s where
  the value would appear.
- **Settings pages** use `apps/desktop/src/components/settings-kit/` (`PageHeader`, `ItemList`, `FieldSelect`,
  `QuietSelect`, `buttons`); a missing part is added to the kit, generic, with its own test in
  `components/settings-kit/__tests__/`.
- §3's Perimeter rule applies. **Declared additions:** a test that asserts the exact `CATEGORIES` / `SettingsSection`
  list gains `tape`; a test that asserts the exact FormDialog header buttons gains the Measure button.
- **Reviewer notes** go to `docs/implementation/backlog_tape/MT2_mac_measuring.md`.
- **Implementer:** `implementer: opus` (owner 2026-12-12: Opus, not Fable).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Tape button, the popup host and shell (header, back, ×, ⋯ menu), Properties | 4 | 14 | yes (window) |
| U2 | Dimensions: list, current card, typing, Type field, count question, notices, Done, the drawing and its zoom, the development press | 6 | 19 | yes (window) |
| U3 | Settings › Tape, the count field in Settings › Dimensions › Measurements, the Health name; guide | 3 | 9 | yes (window, guide) |
| **Total** | | **13** | **42** | |

---

## U1 — The button, the popup and Properties

**Files:** `apps/desktop/src/features/measuring/{MeasuringHost.tsx, MeasuringPopup.tsx, PropertiesStep.tsx,
TapeMenu.tsx, TapeButton.tsx, measuring.css}` (new), `apps/desktop/src/lib/measuring/words.ts` (new),
`apps/desktop/src/features/form/FormDialog.tsx`, `apps/desktop/src/features/workspace/DimensionsStrip.tsx`,
`apps/desktop/src/App.tsx`, tests.

**Core mechanisms:** `words.ts` (`statusLine(tape, views)`, `doneNote(n)`, `noGuide(itemType)`) unit-tested in
`mt2_helpers.test.ts`.

**Criteria**
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MT2·C1(a) | `FormDialog` with `sessionId = 7` | render; click the header button `Measure` (aria-label `Measure with the tape`) | `measuringOpen(7)` called once | 10I §What the photographer gets, MC-MT6 |
| MT2·C1(b) | `DimensionsStrip` with cards | render | the heading holds the same button; click → `measuringOpen(sessionId)` | §6 |
| MT2·C1(c) | the item type `table` has no guide (`reads.dimensionGuide("table")` → `dimensionGuideGet` returns no dimensions) | hover/focus the button | tooltip `No dimensions set for table`; the button still opens | §6, MC-MT12 |
| MT2·C1(d) | `measuringOpen` rejects `session_changed` / `nothing_to_measure` | click | a toast with the error's text; no popup | MC-MT6 |
| MT2·C2(a) | `MeasuringHost` | kept snapshot with `run.views.mac = true`; then one with `views.mac = false`; then `run = null` | the popup (role `dialog`, name = the item type) shows; then hides; then stays hidden | MC-MT6, MC-MT11 |
| MT2·C2(b) | the popup on Dimensions | render | header shows item type and `id_line`; `Back to properties` button present (absent on Properties); click → `measuringBack(run_id)`; × (aria `Close`) → `measuringClose(run_id)` | design, MC-MT6 |
| MT2·C2(c) | `App` | mount twice (StrictMode) | `measuringWindowLoaded()` called once per window load | MC-MT6 |
| MT2·C2(d) | snapshot `{run: null, closed: {why: "done"}}` after an open run | event | the popup closes; no toast | MC-MT6 |
| MT2·C3(a) | `PropertiesStep` with fields `shape` (choice), `glass` (boolean), `extensions` (integer, value 2), `top_width` (decimal, a guide length) | render | `Properties` title; sub `These choose how this table is shot and measured.`; `shape` a select of its choices; `glass` a select Yes / No; `extensions` a number with `One fewer extensions` / `One more extensions` buttons; `top_width` a number with `cm` | MC-MT12, design |
| MT2·C3(b) | same | choose `shape = round`; click `One more extensions`; set `extensions` to 0 then click `One fewer extensions` | `measuringFieldSet(run, "shape", "round")`, then `(…, "extensions", 3)`; at 0 the − button is disabled and sends nothing | MC-MT12 |
| MT2·C3(c) | `measuringProperties` answers `item_type = ""`, `fields = []` | render | only an item type select (the `item_types` list); choosing `table` → `measuringItemTypeSet(run, "table")` | MC-MT12 |
| MT2·C3(d) | Properties | click `Continue to measure` | `measuringContinue(run)` | MC-MT7 |
| MT2·C4(a) | ⋯ (aria `More options`) | open with tape `{status: connected, name: "T1M", battery: 82}` and `views.phones = [3]` | menu shows `TAPE`, `T1M`, `Connected · also open on the phone`, `82%`, `Reconnect tape`; without phones `Connected`; with `battery: null` no battery line | MC-MT5, design |
| MT2·C4(b) | ⋯ | click `Reconnect tape`; tape `needs_action · keyboard_mode` | `tapeReconnect()`; the ⋯ button carries a mark (`data-needs-action`) only for `needs_action`, and the menu shows `Switch the tape to APP in its Bluetooth menu` | MC-MT5 |

**Unit test commands:** `cd apps/desktop && npx vitest run src/features/measuring src/lib/measuring`

---

## U2 — Dimensions

**Files:** `apps/desktop/src/features/measuring/{DimensionsStep.tsx, StepCard.tsx, CountQuestion.tsx,
StepDrawing.tsx}` (new), `apps/desktop/src/lib/measuring/{typing.ts, zoom.ts}` (new), `measuring.css`, tests.

**Core mechanisms:** `typing.ts` (`useTyping(lastWrite)`: shows one more character every 60 ms, starts once per
`last_write.rev`); `zoom.ts` (`zoomTo({a, b}, size, margin) -> {scale, x, y}`: the line's box plus margin fitted in the
square, scale never below 1). Unit tests in `mt2_helpers.test.ts` with fake timers.

**Delegated choices (decided here, each in the narrative):** the count question's number is sent on Enter, on leaving
the field after a change, or 800 ms after the last − / + click (no Confirm button); a refused typed value
(`invalid_number`) shows the notice slot's text `Type a number of 0 or more` for 1.6 s and keeps the text in the field;
the development button presses, in turn, 1 203 500, 455 000, 760 000 and 600 000 µm, and with ⇧ held sends a stored
reading.

**Criteria**
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MT2·C5(a) | `DimensionsStep` with 4 available steps (2 with values) and one unavailable | render | header `DIMENSIONS` (caps) and `2 of 4 measured`; one row per step in order with number, name, value and ` cm` (empty: `—`); the unavailable row is dimmed and its reason is its title | design, MC-MT7, MC-MT11 |
| MT2·C5(b) | the list step with `count = 3` and entries `["60"]` plus one `beyond_count` | render | three entry rows `Extensions 1…3` (values `60`, `—`, `—`) and the beyond-count row marked `beyond the count` | MC-MT8 |
| MT2·C5(c) | rows | click the `Height` row; click `Extensions 2` | `measuringChoose(run, 2, null)`; `measuringChoose(run, 3, 2)`; an unavailable row is not clickable | MC-MT7 |
| MT2·C6(a) | the current card at step 2 of 4, `phase = ready` | render | `2 of 4`, the name (22 px), the hint, the value (or `—`) with ` cm`, a `Type` input (aria `Type a value in cm`, placeholder `cm`) | design |
| MT2·C6(b) | the Type input | type `45,5`, Enter | `measuringType(run, step, entry, "45,5")`; the field clears when the next snapshot has `last_write` for that step | MC-MT7 typed values |
| MT2·C6(c) | the popup in every phase | query buttons | no button named Save, Skip, Retake, Confirm or Cancel; no text under the reading besides the hint | owner, §1 |
| MT2·C7(a) | a snapshot with `last_write = {step: 0, value: "121", rev: 10}` | advance fake timers 60, 120, 180 ms | the card shows `1`, `12`, `121`; a later snapshot with the same `rev` does not restart it | MC-MT11, design |
| MT2·C7(b) | a snapshot with `notice = {id: 4, code: "properties", text: "Continue to measure first"}`, then the same notice in the next snapshot | advance 1 600 ms | the text shows where the value is, once, gone after 1.6 s; not shown again for id 4 | MC-MT7, MC-MT11 |
| MT2·C7(c) | `phase = reviewing` at step 0, then a snapshot at step 1 | render both | the current card moves to step 1 with a 500 ms transition class; the list keeps the user's scroll for 1 s after a wheel event, then centres the current row | design |
| MT2·C8(a) | `phase = asking_count` on `Extensions` with `count = 2` | render | the card asks `How many extensions?` with a whole-number field showing 2 and − / + | MC-MT8 |
| MT2·C8(b) | the question | click + twice; wait 800 ms | `measuringCount(run, step, 4)` once | MC-MT8, delegated choice |
| MT2·C8(c) | the question | type `3`, Enter | `measuringCount(run, step, 3)` at once | MC-MT8 |
| MT2·C9(a) | `Done` (40 px dark) with `empty_count = 2` | render; click | the note `2 not measured` beside it; click → `measuringDone(run)` | MC-MT7, design |
| MT2·C9(b) | `phase = at_done` | render | Done has focus (the design's focus ring) and no card is current | design, MC-MT7 |
| MT2·C9(c) | `StepDrawing` with `drawing = {view_id: 5, view_name: "Front", line_id: 9}` and the session's illustration of view 5 listed | render | `illustrationRender(id, 9, false)` called; the image shows; `FRONT` in its top-left corner; the zoom transform equals `zoomTo` of line 9's points (`illustrationPointsGet`) | §6, MC-MT11 addition |
| MT2·C9(d) | no session illustration for view 5; then also no reference | render | `illustrationReferenceRender(5, 9)` used; with neither, a plain square with `FRONT` | §6 |
| MT2·C9(e) | `last_write` on the drawn line | render | the value types at the line's midpoint over the drawing, in step with the card | design |
| MT2·C10(a) | `import.meta.env.DEV = true` | render on Dimensions | a dashed `Press tape` button on the drawing; click → `tapeDevPress(1203500, false)`; ⇧-click → `tapeDevPress(…, true)` | MC-MT14 |
| MT2·C10(b) | `import.meta.env.DEV = false` | render | no `Press tape` button | MC-MT14 |

**Unit test commands:** `cd apps/desktop && npx vitest run src/features/measuring src/lib/measuring`

---

## U3 — Settings › Tape, the count field, Health

**Files:** `apps/desktop/src/features/settings/TapePage.tsx` (new), `apps/desktop/src/features/settings/{categories.tsx,
SettingsNav.tsx, LegacyPages.tsx}` (category `tape`, label `Tape`, after `dimensions`, mounted where one-page
categories render), `apps/desktop/src/features/settings/dimensions/MeasurementsPage.tsx`,
`apps/desktop/src/features/health/HealthPage.tsx`, tests, `docs/guide/{02_architecture.md, 04_change_impact.md,
05_working.md}`.

**Criteria**
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MT2·C11(a) | `MeasurementsPage`, a `decimal_list` dimension; the type's integer fields `extensions`, `legs` | render | a `Count field` quiet select (kit `FieldSelect`) with `None`, `Extension count`, `Legs`; absent on a `decimal` dimension | MC-MT9 |
| MT2·C11(b) | same, Original | choose `Extension count` | `dimensionGuideCountFieldSet(id, "extensions")` at once; the page's saved status shows as for other fields | MC-MT9 |
| MT2·C11(c) | a set chosen in the set switcher | choose `None` | `dimensionGuideSetCountFieldSet(setId, id, null)`; the field shows the set's changed mark | MC-MT9 |
| MT2·C11(d) | `count_key = "gone"` with no definition | render | the select shows `gone (not in the form)` | MC-MT9 |
| MT2·C12(a) | Settings drawer | render | `Tape` listed after `Dimensions`; opening it calls `tapeScan(true)`; leaving it calls `tapeScan(false)` | MC-MT5 |
| MT2·C12(b) | `TapePage` with a chosen tape (`T1M`, `connected`, 82) and candidates `T1M` (`T1M 25 ft`, 70) and a keyboard-mode one | render | the chosen tape first: name, model, `Connected`, `82%`, `Forget`; then the candidate with `Use this tape`; the keyboard-mode one shows `In keyboard mode — switch it to APP` and no button; no candidates: `No tape found nearby. Wake the tape with a press.` | MC-MT5 |
| MT2·C12(c) | `TapePage` | click `Use this tape`; click `Forget` | `tapeChoose(device_id, name)`; `tapeForget()` | MC-MT5, MC-MT9 |
| MT2·C13(a) | `HealthPage` with an entry `tape` | render | its name reads `Measuring tape` and its sentence as the backend gives it | MC-MT5 |
| MT2·C13(b) | the kit (if a part was added) | its own test | the part's behaviour in `components/settings-kit/__tests__/` | §3 Settings pages |

**Unit test commands:** `cd apps/desktop && npx vitest run src/features/settings src/features/health src/components/settings-kit`

---

## Files expected to change
As each unit lists. No Rust file.

## Delegated choices (implementer decides; record under Assumptions)
- Component split inside `features/measuring/` beyond the names of §4.7.
- How the drawing image is loaded (the path the render returns, as `DimensionsStrip` shows its cards).
- Keyboard handling inside the popup beyond Enter in the Type field and the count field (Escape closes, as the
  design's ×).
- The step's part words (the design's grey word after a name) are not shown: `StepView` has no part.

## Manual try-out (owner; on this Mac, about 10 minutes)
1. In Terminal: `cd ~/Desktop/Developer/Photo-Session-Manager-tape/apps/desktop` then
   `PSM_DEV_TAPE=1 PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev` (a separate scratch library; your real one is
   not touched). The first build takes a few minutes.
2. Settings › Dimensions: make sure a type (for example `table`) has a few measurements. On a list measurement, set
   **Count field** to a whole-number field.
3. Settings › Tape: **Development tape** is listed. Press **Use this tape**. It shows Connected, 100%.
4. Make a session for an item of that type and open its product form. Press **Measure** in the form's header.
5. The popup opens on **Properties** (or straight on Dimensions if the type has no properties). Change a value, then
   **Continue to measure**.
6. Type `45,5` in the card's **Type** field and press Enter: the value types itself in, and after half a second the next
   measurement is current.
7. Press the dashed **Press tape** button: the value appears, rounded up to whole cm. Press it twice quickly: the second
   reading lands on the next measurement, never on the one just filled.
8. Click an earlier row and press again: that row is replaced. ⌘Z undoes one reading at a time.
9. Press **Done**: the popup closes; the form shows the values.
10. Without choosing a tape (Settings › Tape › **Forget**), open the popup again: typing still works, and the ⋯ menu
    says "No tape chosen — pick one in Settings › Tape".

## Closing gate
`cd apps/desktop && npm run build` · `npm run typecheck` · `npm test` (§3; the full gate of §7.3 if a Rust file changed).

## Guide files
`docs/guide/02_architecture.md` (the popup host follows the backend's Mac view; screens keep the highest `rev`),
`04_change_impact.md` (changing the snapshot shape → popup and phone page), `05_working.md` (the development tape and
its button).

## Review log
- **2026-12-12 — implement r1 (opus).** Checkpoints: U1 `20270b63`, U2 `9b990d60`, U3 `7d85c41c` (this entry and the
  tracker line in a last checkpoint). **Built:** `features/measuring/` (`MeasuringHost` mounted once in `App` inside every
  route's tree; `MeasuringPopup` on Radix Dialog; `PropertiesStep`, `DimensionsStep`, `StepCard`, `CountQuestion`,
  `StepDrawing`, `TapeMenu`, `TapeButton`, `measuring.css`, plus `runAction.ts` and `useNotice.ts`), `lib/measuring/`
  (`words.ts`, `typing.ts`, `zoom.ts`), `features/settings/TapePage.tsx`, the `tape` category, the Count field on the
  Measurements page, Health's `tape` name, the guide (02, 04, 05). Every run action's answer goes through the bridge's
  `measuringChanged`, so the popup keeps the highest `rev` whichever arrives first. No Rust file changed; no new service
  export (read guard unchanged and green). **Judgment calls** (each in the handoff's Assumptions): caps words are the
  DOM text with CSS uppercase, as the design writes them (`Tape`, `Dimensions`, the view name); the popup's name is the item
  type; no toast for any close; a notice shows in the card's value slot, beside Continue on Properties and beside Done at
  Done; card and row numbers count available steps only; a list step shows one row per entry (number on the first),
  entries beyond the count are not clickable, a list step with no entries is one row; the count question's Enter sends the
  prefilled number too (leaving the field only after a change), 0…99; Properties: a decimal shows `cm` when its key is a
  guide dimension's field, `choices` are toggles, `decimal_list` / `other` are read-only ("change this in the product
  form"); the drawing uses the window's kept illustration list (else asks it), falls back to the reference drawing when
  the render fails, and zooms / labels the line only when the session's illustration gives its points (margin 60 px);
  Settings › Tape remembers a model seen this run for the chosen tape, never lists the chosen device under Nearby, and
  renders nothing while hidden; in a set the Count field shows "Changed in this set" beside it (an Original measurement
  changes in a set only by its count); the Count field's change is undoable from the page's undo stack. **Deviations:**
  `MeasuringPopup.tsx` (U1) edited in U2 to mount Dimensions; `va1_shell.test.tsx` and `t1_settings_drawer.test.tsx`
  gained `Tape` in their exact lists (declared) and `va1_c13b`'s mounted-section counts went 12 → 13 and 11 → 12 (the same
  declared addition: one more one-page category); the strip button's style lives in `measuring.css`
  (`.section-caps .dimensions-measure`), the Count field's row layout is an inline style. C13(b) does not apply (no kit
  part added). The release bundle (`npm run build`) contains no "Press tape".
- **2026-12-12 — review r1 (opus): CHANGES_REQUESTED.** Perimeter: the four checkpoints' paths equal the handoff's
  Files changed (no extra, none missing; no `services/*.ts` export added, read guard untouched). Gate (plan §Closing gate,
  run once on `506aeb66`, app tree = `5909e8f0`): `npm run build` green, `grep "Press tape" dist/assets/*.js` → none;
  `npm run typecheck` green; `npm test` 317 files / 2254 passed. **Verified correct:** C1(a)–(d) (TapeButton in the
  form header and strip heading, tooltip from the guide read, refusals → `toast.error`, no dialog); C2(a)–(d) (host
  follows `views.mac`, header/back/close, `measuringWindowLoadedOnce` under StrictMode, `done` close with no toast);
  C3(a)–(d) for the kinds the rows name (values sent match `values.rs`: booleans as JSON bools, decimals as strings,
  integers as numbers); C4(a)–(b); C5(a)–(c) (entries come from the backend 1…max(n,|L|), beyond-count rows not
  clickable per MC-MT8 "never written by the run"); C6(a)–(c); C7(a)–(c); C8(a)–(c); C9(a)–(e) (zoom from line 9's
  points, not line 8's); C10(a)–(b) (`vi.stubEnv('DEV')`, release bundle clean); C11(a)–(d); C12(a)–(c) (matches MC-MT5
  Settings › Tape); C13(a); C13(b) n/a. CSS read against the design: popup 1000 × 620 over a dim, header 56, drawing
  520 square, rows 44, card value 36 px mono + " cm", Done 40 px dark, card move 500 ms. H1–H8: screen-only diff, none
  touched. Every test maps to a row or a named core mechanism (no orphans).
  **B1-1 (route: production).** Assumption 10 draws a `decimal_list` Properties field read-only ("change this in the
  product form"); book 10I MC-MT12 "Drawn by kind": `text`, `choices`, `decimal_list`, `other` → **as the phone's start
  step draws them**, and the phone's `StartStep` draws `decimal_list` as one number box per entry with Add and × (CR34
  LC8). A set field can be a `decimal_list` (CR34 LC2 lets a rule condition test a list), so the Mac Properties page
  shows such a field but cannot edit it. Correction: draw `decimal_list` in `PropertiesStep` as the phone's start step
  does (one box per stored entry, Add, remove; the list sent on leaving a changed box and at once on remove, comma as
  dot, blanks dropped, none → `null`, a non-number box sends nothing), plus one behaviour test. Files:
  `apps/desktop/src/features/measuring/{PropertiesStep.tsx, measuring.css, __tests__/mt2_properties.test.tsx}`
  (a shared helper in `apps/desktop/src/lib/measuring/` allowed; `phone/` unchanged).
  **Notes** (`backlog_tape/MT2_mac_measuring.md`): N1 the count question shows "0" for an empty list (book: prefill only
  when above 0); N2 reopening the popup on the same run types the last value / shows the last notice again; N3 the
  Health row reads "Measuring tape" above "Measuring tape: …"; N4 MT1's N3 settled for the Mac (no Type field during the
  count question); MT1's N2 and N7 carried to MT3.
- **2026-12-12 — fix 1 (opus).** B1-1 resolved in `PropertiesStep.tsx`: `FieldInput` now draws `decimal_list` with
  `ListBoxes` (one box per stored entry, a remove × per entry, Add), following `phone/components/StartStep.tsx` (CR34 LC8):
  the list is sent with `measuringFieldSet(run, key, list)` when a changed box is left and at once on remove; comma → dot,
  blank boxes dropped, an empty list → `null`, nothing sent while a box is not a number; edited boxes are kept while the
  stored value they started from is unchanged. A guide-length list shows `cm` in each box. `other` stays read-only
  (as on the phone). CSS: `.mt-list`, `.mt-list-remove`, `.mt-list-add`. **Candidate criterion MT2·C3(e)** (serves MC-MT12
  "Drawn by kind", `decimal_list`): `mt2_c3e_a_list_field_is_edited_per_entry` in `mt2_properties.test.tsx` — `["60","55"]`,
  entry 2 → `abc` sends nothing, → `50,5` on leaving sends `(3, "leaf_lengths", ["60","50.5"])`; remove entry 1 →
  `["50.5"]`; Add + `45` → `["50.5","45"]`; removing both → `null`. No helper file added (the conversion is local, like the
  phone's). Backlog N1 not taken (the fix prompt: add nothing beyond the findings). Gate: `npm run build` green (no "Press
  tape" in `dist/assets/*.js`), `npm run typecheck` green, `npm test` 317 files / 2255 passed.
- **2026-12-12 — review r2 (opus). APPROVED_WITH_NOTES.** Perimeter: `git show --stat eed12ea2` = `PropertiesStep.tsx`,
  `measuring.css`, `mt2_properties.test.tsx`, this plan file; all inside B1-1's allowed set (no helper file, no `phone/`,
  no Rust, no `services/*.ts`). App tree at HEAD `fff6e6fc` = `eed12ea2` (only pipeline docs since), so the fix's gate
  stamp (build, typecheck, 2255 tests) stands. B1-1 resolved as corrected: `ListBoxes` mirrors
  `phone/components/StartStep.tsx` (`listValue` byte-identical; same draft-keyed-on-stored-value rule; send on leaving a
  changed box, at once on remove); the value shape is an array of decimal strings or `null`, matching
  `crates/core/src/mechanisms/values.rs` `decimal_list` (LC1 (e)). `other` stays read-only, as on the phone. Candidate
  row **MT2·C3(e)** accepted (traces MC-MT12 "Drawn by kind"); its test asserts exact `(run, key, list)` calls, the
  non-number no-send and `null` on empty, so it fails on a read-only field, a missing comma → dot, or a sent invalid
  list. Run here: `npx vitest run …/mt2_properties.test.tsx` 5/5, `npm run typecheck` green. No new findings, no new
  notes; r1 notes N1–N5 stay in `backlog_tape/MT2_mac_measuring.md` with their destinations.
