---
plan: MT2_mac_measuring
role: implement
round: 1
state: DONE
date: 2026-12-12
actor: opus
---
# MT2_mac_measuring — implement r1

## What was built
- **Measure on the Mac.** A **Measure** button (ruler icon; aria `Measure with the tape`) in the product form's header and
  in the Dimensions strip's heading opens the **measuring popup** for the session's item (about 1000 × 620 over a dim).
  Its tooltip says `No dimensions set for <type>` when the type has no guide; the button still opens. A refusal
  (`session_changed`, `nothing_to_measure`) is a toast and no popup.
- **The popup** shows while the backend holds the Mac's view of the run and hides on any close (×, Escape, Done, a
  session switch, the phone's Done) without a toast. Header: back arrow (Dimensions only), item type with its id line
  below, the **⋯ tape menu** (TAPE, the tape's name, its status line with "· also open on the phone", battery, Reconnect
  tape; the ⋯ button carries a mark while the tape needs action), ×.
- **Properties** first (when the run starts there): the set's fields in two columns — dropdowns for choice and yes/no,
  whole numbers with − / + (never below 0), decimals with `cm` for guide lengths; each change saved at once; with no
  item type only an item type choice; **Continue to measure**.
- **Dimensions**: the square drawing (the session's drawing of the step's view with the line highlighted, zoomed to it,
  the view name in its corner; else the view's reference drawing; else a plain square) beside the list. The list: every
  step in guide order, list steps as one row per entry ("Extensions 1…n", extra entries marked "beyond the count"),
  unavailable steps dimmed with their reason. The current step is a card: "n of N", name, value large in cm, hint, and
  a **Type** field (Enter sends; the field clears when the write comes back; a refused text says "Type a number of 0 or
  more" for 1.6 s and stays). A write types itself in at 60 ms a digit on the card and on the drawing's line; notices
  show 1.6 s where the value would be; the next card arrives with a 0.5 s move; the list re-centres only after 1 s
  without scrolling. A list step of unknown count asks **How many …?** (sent on Enter, on leaving the field after a
  change, or 800 ms after the last − / +). **Done** with "n not measured" beside it; at Done it has the focus. No Save,
  Skip, Retake, Confirm or Cancel; no line under the reading.
- **Development tape on screen:** in debug builds a dashed **Press tape** button on the drawing presses 1 203 500,
  455 000, 760 000, 600 000 µm in turn (⇧: a stored reading). The release bundle contains none of it.
- **Settings › Tape** (after Dimensions): the chosen tape first (name, model, status, battery, **Forget**), then the tapes
  nearby (**Use this tape**; a keyboard-mode tape says "In keyboard mode — switch it to APP" and cannot be chosen); empty:
  "No tape found nearby. Wake the tape with a press." It scans only while shown.
- **Settings › Dimensions › Measurements:** a list measurement has a **Count field** (None, then the type's whole-number
  fields); saved at once, undoable; in a set it is the set's change, marked "Changed in this set"; a key no longer in the
  form shows "<key> (not in the form)".
- **Health** names the `tape` entry "Measuring tape". Guide updated (02, 04, 05).

## Tests → criterion rows
| Row | Test | Boundary · assertion shape |
|---|---|---|
| C1(a) | `mt2_button` › `mt2_c1a_the_forms_header_button_opens_measuring_for_its_session` | `FormDialog sessionId=7`; button name/text; `measuringOpen` called once with 7 — exact |
| C1(b) | `mt2_c1b_the_dimensions_strips_heading_holds_the_same_button` | `DimensionsStrip` heading contains the button; `measuringOpen(9)` — exact |
| C1(c) | `mt2_c1c_a_type_without_a_guide_says_so_and_still_opens` | focus → tooltip text `No dimensions set for table`; click opens — exact |
| C1(d) | `mt2_c1d_a_refused_open_is_a_toast_and_no_popup` | both codes: `toast.error(message)`, no dialog — exact |
| C2(a) | `mt2_popup` › `mt2_c2a_the_popup_follows_the_macs_view_of_the_run` | dialog named item type; hides on `mac=false`; stays hidden on `run=null` — exact |
| C2(b) | `mt2_c2b_the_header_names_the_item_and_goes_back_and_closes` | id line; Back → `measuringBack(3)`, absent on Properties; Close → `measuringClose(3)` — exact |
| C2(c) | `mt2_c2c_the_app_tells_the_backend_once_per_window_load` | `App` in StrictMode, mounted twice → `measuringWindowLoaded` once — exact |
| C2(d) | `mt2_c2d_done_closes_the_popup_without_a_toast` | closed `done` → no dialog, no toast of any kind — exact |
| C3(a) | `mt2_properties` › `mt2_c3a_each_field_is_drawn_by_its_kind` | title, sub text, select options, Yes/No, number 2 with both aria buttons, `cm` — exact |
| C3(b) | `mt2_c3b_changes_are_written_at_once_and_minus_stops_at_zero` | `(3,"shape","round")`, `(3,"extensions",3)`; at 0 − disabled and no call — exact |
| C3(c) | `mt2_c3c_an_item_without_a_type_chooses_one` | only one select, the `item_types`; `measuringItemTypeSet(3,"table")` — exact |
| C3(d) | `mt2_c3d_continue_to_measure` | `measuringContinue(3)` — exact |
| C4(a) | `mt2_c4a_the_menu_shows_the_tape_its_status_and_battery` | Tape (caps class), T1M, `Connected · also open on the phone`, 82%, Reconnect; without phones `Connected`; battery null → no % — exact |
| C4(b) | `mt2_c4b_reconnect_and_the_needs_action_mark` | `tapeReconnect` once; mark absent / `data-needs-action="true"`; keyboard text — exact |
| C5(a) | `mt2_dimensions` › `mt2_c5a_one_row_per_step_in_order_and_the_unavailable_one_dimmed` | caps header, `2 of 4 measured`, exact row texts in order, dimmed + reason title — exact |
| C5(b) | `mt2_c5b_a_list_step_has_a_row_per_entry_and_marks_entries_beyond_its_count` | exact row texts incl. `beyond the count` — exact |
| C5(c) | `mt2_c5c_choosing_a_row_or_an_entry_makes_it_current` | `(3,2,null)`, `(3,3,2)`; unavailable disabled, no call — exact |
| C6(a) | `mt2_c6a_the_card_names_the_step_and_has_the_type_field` | `2 of 4`, name class, hint, `— cm`, Type aria + placeholder — exact |
| C6(b) | `mt2_c6b_a_typed_value_is_sent_and_the_field_clears_on_its_write` | `measuringType(3,1,null,"45,5")`; text kept until a snapshot with `last_write` for step 1; then empty — exact |
| C6(c) | `mt2_c6c_no_save_skip_retake_confirm_or_cancel_and_no_line_under_the_reading` | four phases, none of the five buttons, no status line; card text exactly `2 of 4Depth— cmAcross the top, front to back.Type` |
| C7(a) | `mt2_c7a_a_write_types_in_60_ms_a_digit_once_per_rev` | 60/120/180 ms → `1`, `12`, `121`; same rev later does not restart — exact |
| C7(b) | `mt2_c7b_a_notice_shows_once_for_1_6_s_where_the_value_is` | text in the value slot; still at 1 599 ms, gone at 1 600; id 4 again → not shown — exact |
| C7(c) | `mt2_c7c_the_card_moves_with_its_transition_and_the_list_waits_for_scrolling` | new card has `mt-card-enter` (first had not); after a wheel no scroll at 999 ms, smooth scroll at 1 000 — exact |
| C8(a) | `mt2_c8a_the_card_asks_how_many` | `How many extensions?`, field `2`, − / + — exact |
| C8(b) | `mt2_c8b_plus_twice_is_sent_once_800_ms_after_the_last_click` | none at 799 ms; `measuringCount(3,0,4)` once at 800; still once later — exact |
| C8(c) | `mt2_c8c_a_typed_count_is_sent_on_enter` | `measuringCount(3,0,3)` once, at once — exact |
| C9(a) | `mt2_c9a_done_says_how_many_are_empty_and_ends_the_run` | dark class, `Done2 not measured`, `measuringDone(3)` — exact |
| C9(b) | `mt2_c9b_at_done_done_has_the_focus_and_no_card_is_current` | Done focused, `data-focus="true"`, no card — exact |
| C9(c) | `mt2_drawing` › `mt2_c9c_the_sessions_drawing_of_the_view_zoomed_to_the_line` | `illustrationRender(21,9,false)`, img src, `Front` corner, transform = `zoomTransform(zoomTo(line 9))` and not identity — exact |
| C9(d) | `mt2_c9d_the_reference_drawing_else_a_plain_square_with_the_view_name` | `illustrationReferenceRender(5,9)`, img src; then no img, square + `Front` — exact |
| C9(e) | `mt2_c9e_the_value_types_at_the_lines_middle_in_step_with_the_card` | label `1` / `12` with the card's `1 cm` / `12 cm`; left/top = midpoint × 520 — exact |
| C10(a) | `mt2_c10a_in_development_a_dashed_press_tape_button_presses_the_development_tape` | `tapeDevPress(1203500,false)`, ⇧ → `(455000,true)` — exact |
| C10(b) | `mt2_c10b_a_release_build_has_no_press_tape_button` | `DEV=false` → no button — exact |
| C11(a) | `mt2_count_field` › `mt2_c11a_a_list_measurement_counts_by_a_whole_number_field_of_the_type` | options exactly `None, Extension count, Legs`; absent on a decimal — exact |
| C11(b) | `mt2_c11b_choosing_a_count_field_saves_it_at_once` | `dimensionGuideCountFieldSet(3,"extensions")`, status `Saved` — exact |
| C11(c) | `mt2_c11c_in_a_set_none_is_the_sets_change_and_is_marked` | `dimensionGuideSetCountFieldSet(7,3,null)`, shows None + `Changed in this set`; Original command not called — exact |
| C11(d) | `mt2_c11d_a_count_field_no_longer_in_the_form_is_shown_missing` | `gone (not in the form)` — exact |
| C12(a) | `mt2_tape_page` › `mt2_c12a_tape_is_listed_after_dimensions_and_scans_while_shown` | Tape right after Dimensions; `tapeScan(true)` once on open, `(false)` on leaving — exact |
| C12(b) | `mt2_c12b_the_chosen_tape_first_then_the_candidates` | chosen row `T1M` / `T1M 16 ft · Connected · 82%` / Forget; Nearby exactly 2 rows; keyboard row without button; empty text — exact |
| C12(c) | `mt2_c12c_use_this_tape_and_forget` | `tapeChoose("1111111111111111","Shop tape")`; `tapeForget` once — exact |
| C13(a) | `mt2_health` › `mt2_c13a_the_tape_entry_reads_measuring_tape_with_the_backends_sentence` | label exactly `Measuring tape`; detail = backend sentence — exact |
| C13(b) | — | not applicable: no settings-kit part was added |

Core mechanisms (unit tests, `lib/measuring/__tests__/mt2_helpers.test.ts`): `statusLine`, `doneNote`, `noGuide`;
`useTyping` (60 ms a digit, once per rev, a new rev restarts); `zoomTo` (fit + centre, never below 1, frame covered).
Every test in the phase's files maps to a row above or to a named core mechanism; no orphan tests.

## Assumptions
1. Caps words (`TAPE`, `DIMENSIONS`, `FRONT`) are DOM text `Tape` / `Dimensions` / the view name with CSS uppercase, as the design file writes them; the tests check the text and the caps class.
2. The popup's accessible name is the item type (`Measure` when the item has none).
3. No close reason shows a toast (the plan asks it only for `done`; the smallest option is none for all).
4. A notice shows in the card's value slot; on Properties beside Continue to measure; at Done beside Done (no card then).
5. "n of N" on the card and the row numbers count available steps only; unavailable rows carry no number.
6. A list step shows one row per entry, the step number on its first; entries beyond the count are shown but not clickable; a list step with no entries is one row.
7. The Done note is empty when nothing is missing.
8. Count question: prefilled with the step's count, else the stored list's length when above 0; Enter sends what the field shows (even unchanged); leaving the field sends only after a change; 0…99; − disabled at 0.
9. Properties whole numbers: − disabled when empty or 0; + from empty sends 1; a typed number is sent on Enter or when the field is left; a non-whole typed number is discarded.
10. Properties: a decimal shows `cm` when its key is one of the type's guide dimension fields (read of the type's guide); `choices` are toggle buttons; `text` a text box; `decimal_list` / `other` shown read-only with "change this in the product form".
11. With no item type the choice is a select labelled "Item type".
12. Reconnect tape leaves the menu open (its status line follows the tape live).
13. The popup does not move the focus into it at opening (no first button grabbed); Tab enters it; Escape closes as ×.
14. The Type field clears when a snapshot's `last_write` names its step (entry) with a higher `rev` than before the send, or when the card changes.
15. The development button's sequence restarts when the popup opens again.
16. The drawing: the window's kept illustration list (else it is asked); a failed render falls back to the reference drawing; zoom and the value label need the session illustration's points (a reference drawing shows unzoomed, highlighted by its render); zoom margin 60 px; the label shows the typing value, else the current step's stored value.
17. Settings › Tape: the chosen tape's model is the one seen from it as a candidate this app run; the chosen device is never listed under Nearby; with no tape chosen there is no "Chosen tape" list; the page renders nothing while another category is open.
18. Count field in a set: "Changed in this set" shows beside the select when the measurement is marked changed (an Original measurement changes in a set only by its count); its change is undoable from the page's undo button.
19. "No dimensions set for <type>" on an empty Dimensions page has a link "Open Settings › Dimensions" that closes the popup, then opens that page.
20. IBM Plex Mono (already a dependency, used by the phone) is loaded by the popup module; the window had no monospace font.
21. Tracker actor written as `opus` (the plan's `implementer: opus`; the prompt's template said `codex`).

## Deviations
- `features/measuring/MeasuringPopup.tsx` (a U1 file) edited in U2 to mount `DimensionsStep`.
- Extra files inside the delegated component split: `features/measuring/runAction.ts`, `useNotice.ts`,
  `__tests__/serviceMock.ts` (the shared `vi.mock` factory for `@/services/measuring`).
- Declared additions: `components/settings-kit/__tests__/va1_shell.test.tsx` and
  `features/settings/__tests__/t1_settings_drawer.test.tsx` gain `Tape` in their exact lists; `va1_c13b`'s counts of
  mounted old-page sections go 12 → 13 and 11 → 12 (the same addition: one more one-page category in the slot).
- The strip button's style is in `measuring.css` (`.section-caps .dimensions-measure`), not `workspace.css`; the Count
  field row's layout is an inline style (no settings CSS file in the perimeter).
- The FormDialog header test the plan anticipated did not exist; no FormDialog test changed.
- No Rust file changed (closing gate = the screen gate).

## Files changed
U1 `20270b63`: `apps/desktop/src/lib/measuring/words.ts`, `apps/desktop/src/lib/measuring/__tests__/mt2_helpers.test.ts`,
`apps/desktop/src/features/measuring/{MeasuringHost.tsx, MeasuringPopup.tsx, PropertiesStep.tsx, TapeMenu.tsx,
TapeButton.tsx, measuring.css, runAction.ts, useNotice.ts}`, `apps/desktop/src/features/measuring/__tests__/{fixtures.ts,
serviceMock.ts, mt2_button.test.tsx, mt2_popup.test.tsx, mt2_properties.test.tsx}`,
`apps/desktop/src/features/form/FormDialog.tsx`, `apps/desktop/src/features/workspace/DimensionsStrip.tsx`,
`apps/desktop/src/App.tsx`.
U2 `9b990d60`: `apps/desktop/src/lib/measuring/{typing.ts, zoom.ts}`, `mt2_helpers.test.ts`,
`apps/desktop/src/features/measuring/{DimensionsStep.tsx, StepCard.tsx, CountQuestion.tsx, StepDrawing.tsx,
MeasuringPopup.tsx, measuring.css}`, `apps/desktop/src/features/measuring/__tests__/{mt2_dimensions.test.tsx,
mt2_drawing.test.tsx}`.
U3 `7d85c41c`: `apps/desktop/src/features/settings/{TapePage.tsx, categories.tsx, SettingsNav.tsx, LegacyPages.tsx}`,
`apps/desktop/src/features/settings/dimensions/MeasurementsPage.tsx`, `apps/desktop/src/features/health/HealthPage.tsx`,
`apps/desktop/src/features/settings/__tests__/{mt2_count_field.test.tsx, mt2_tape_page.test.tsx,
t1_settings_drawer.test.tsx}`, `apps/desktop/src/features/health/__tests__/mt2_health.test.tsx`,
`apps/desktop/src/components/settings-kit/__tests__/va1_shell.test.tsx`, `docs/guide/{02_architecture.md,
04_change_impact.md, 05_working.md}`.
Close `5909e8f0`: `docs/implementation/plans/MT2_mac_measuring.md` (Tracker line, Review log).
This handoff: `docs/implementation/handoffs/implementer/handoff_MT2_mac_measuring_implement_r1.md` (left for the runner to commit).
No mutation probes; no file touched and reverted.

## Checkpoint SHA
U1 `20270b63` · U2 `9b990d60` · U3 `7d85c41c` · close `5909e8f0` (tree clean after it apart from this handoff).

## Stamp
| Command (from `apps/desktop`) | Result |
|---|---|
| U1 unit: `npx vitest run src/features/measuring src/lib/measuring` | 4 files, 17 tests passed (plus `src/features/form src/features/workspace src/features/shell`: 83 files, 517 passed) |
| U2 unit: same | 6 files, 39 tests passed |
| U3 unit: `npx vitest run src/features/settings src/features/health src/components/settings-kit` | 73 files, 469 passed (after the declared list/count updates) |
| `npm run build` | green (the usual >500 kB chunk warning); `grep "Press tape" dist/assets/*.js` → none |
| `npm run typecheck` | green |
| `npm test` | 317 files, 2254 tests passed, 34.8 s |
No Rust changed, so no cargo command was run. Pre-existing failures: none seen.

## Manual try-out
1. In Terminal: `cd ~/Desktop/Developer/Photo-Session-Manager-tape/apps/desktop` then
   `PSM_DEV_TAPE=1 PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev` (a scratch library; the first build takes a few minutes).
2. Settings › Dimensions: give a type (e.g. `table`) a few measurements; on a list measurement set **Count field** to a whole-number field.
3. Settings › Tape (just after Dimensions): **Development tape** is listed; press **Use this tape** → Connected, 100%.
4. Open a session of an item of that type, open its product form, press **Measure** in the form's header.
5. The popup opens on **Properties** (or on Dimensions if the type has none). Change a value, then **Continue to measure**.
6. Type `45,5` in the card's **Type** field, Enter: it types itself in; half a second later the next measurement is the card.
7. Press the dashed **Press tape** on the drawing: the value appears rounded up to whole cm; twice quickly fills the next one.
8. Click an earlier row and press again: that row is replaced. ⌘Z undoes one reading at a time.
9. The ⋯ menu shows the tape, its status and battery, and Reconnect tape.
10. Press **Done**: the popup closes; the form shows the values.
11. Settings › Tape › **Forget**, open the popup again: typing still works; ⋯ says "No tape chosen — pick one in Settings › Tape".

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
