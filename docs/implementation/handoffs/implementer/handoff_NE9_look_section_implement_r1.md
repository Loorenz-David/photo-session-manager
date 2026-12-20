---
plan: NE9_look_section
role: implement
round: 1
state: DONE
date: 2026-12-21
actor: claude-opus-5.5 (pipeline-implementer)
---
# NE9_look_section — implement r1

Gate: intention RATIFIED; `plans/NE5_source_tag.md` and `plans/NE8_adjust_actions.md` Tracker lines read APPROVED;
NE9 was NOT_STARTED. Passed.

## What was built
- **A Look section in the editor's Tools panel**, under Composition. It starts folded. Folded, its header shows the
  photo's look name ("Main shot") and an amber dot labelled "This photo has its own changes" when the photo has its
  own changes. The fold is remembered in `tools.sections` as before.
- **Open:** a look picker, with a line saying where the look came from: "From the template's Front shot", "Settings'
  main look", "Settings' condition look" or "Chosen for this photo". Under it is the **Adjust this photo…** disclosure.
  It is closed by default and the window remembers it while open.
- **Adjust this photo…** has three tabs (Global | Subject | Background), two groups (**Light**: Exposure, Contrast,
  Highlights, Shadows; **Colour**: Temperature, Tint, Saturation) and the row Back to look · Copy to N selected ·
  Save as look….
  - Back to look is disabled when the photo has no own changes.
  - Copy is disabled when no other photo is selected.
  - Save as look… opens an inline name field. Enter or Save confirms; Save is disabled while the name is empty.
- **Sliders:**
  - Dragging renders the picture live. At most one interactive render is in flight, and the newest value wins.
  - Releasing saves once, under one gesture id, so a drag is one undo step.
  - Arrow keys step one unit. A key-repeat run is one gesture, saved when the key is let go.
  - A typed value saves on Enter.
  - Double-click, or the reset mark beside a value the photo holds, makes the control stop holding it (`null`).
- **Live picture:**
  - `develop_rendered` for the photo open in the editor replaces the editor picture's `src` with the `psm-img://`
    URL. An image of any other photo is ignored, including one that arrives after the editor has moved on.
  - When the develop view reports a current preview with the same render key, the picture goes back to the file.
  - While a change leaves the native preview stale, the editor stays on Native. It keeps drawing the last native file
    instead of falling back to Capture One's picture.
- **Capture One-sourced photos:** while the tag shows Capture One, the section reads "Adjustments apply to the native
  rendering" and offers **Show Native**, which uses the tag's switch. Once the tag shows Native, the section works on
  the shadow recipe.
- **Guide:** `docs/guide/02_architecture.md` §Native development has a new NE9 paragraph.

## Tests → criterion rows
| Row | Test | Shape matches the row |
|---|---|---|
| NE9·C1(a) | `ne9_look_section.test.tsx` `ne9_c1a_composition_then_look_folded_with_the_look_name_and_no_dot` | yes: order, fold states, header text `^Main shot$`, no dot, Composition open with its fields |
| NE9·C1(b) | `ne9_c1b_own_changes_show_the_dot_with_its_label` | yes |
| NE9·C2(a) | `ne9_c2a_the_origin_line_reads_where_the_look_came_from` | yes (the three named origins; exact strings) |
| NE9·C2(b) | `ne9_c2b_choosing_another_look_is_one_set_look_call` | yes: one `developSetLook([1], 8)`, no other action call (the list is given as a prop; see Deviations) |
| NE9·C3(a) | `ne9_adjust.test.tsx` `ne9_c3a_tabs_and_groups_in_the_design_order` | yes |
| NE9·C3(b) | `ne9_c3b_subject_contrast_typed_15_and_enter_is_one_adjust_on_subject` | yes: exactly one `developAdjust(1,'subject',{contrast:15},<id>)` |
| NE9·C4(a) | `ne9_c4a_drag_is_throttled_newest_wins_and_saves_once_with_one_gesture` | yes: fake timers, 6 moves; calls ≤ 6; max in flight 1; last call carries 31; one adjust with 31; one gesture id |
| NE9·C4(b) | `ne9_c4b_two_separate_drags_have_two_gesture_ids` | yes |
| NE9·C4(c) | `ne9_c4c_double_click_on_a_held_control_stops_holding_it` | yes: `{contrast: null}` |
| NE9·C5(a) | `ne9_live_picture.test.tsx` `ne9_c5a_an_interactive_image_of_the_open_photo_becomes_the_editor_picture` | yes: photo 7, `src` = the event URL |
| NE9·C5(b) | `ne9_c5b_images_of_another_photo_or_arriving_after_the_editor_moved_on_change_nothing` | yes (both cases) |
| NE9·C6(a) | `ne9_look_section.test.tsx` `ne9_c6a_back_to_look_disabled_without_own_changes_and_one_call_with_them` | yes |
| NE9·C6(b) | `ne9_c6b_three_selected_copy_to_the_other_two` | yes: three tiles selected in the real workspace, label "Copy to 2 selected", one `developCopyTo(1,[2,3])` |
| NE9·C6(c) | `ne9_c6c_save_as_look_names_it_and_enter_confirms_an_empty_name_cannot` | yes |
| NE9·C7(a) | `ne9_c7a_on_capture_one_the_section_points_to_native_and_show_native_switches_the_tag` | yes: no sliders, the text, the button switches the tag to Native, then 7 sliders |
| NE9·C8(a) | `ne9_c8a_arrows_r_and_escape_stay_in_the_field_escape_leaves_it_first` | yes: framing transform unchanged, editor stays open, Escape leaves the field |

Core-mechanism unit tests (plan list, `ne9_adjust.test.tsx`): `gestureId never repeats`; `throttleLatest keeps one
in flight and sends only the newest waiting value`; `throttleLatest goes on after a failed flight`. No other test was
added. No red baseline was recorded before the production edits: the tests were written after the components.

## Assumptions
1. Exposure is shown in EV with two decimals and Temperature in K. Every other control is shown as an integer, Tint
   included in its stored 1/10 unit. An unset white balance reads "As shot", with the thumb at 5500 K (temperature) or
   0 (tint).
2. The disclosure's open state is window memory: a module variable, never stored.
3. The picker lists no removed looks. It lists only what it is given, plus the photo's own look.
4. The link "Colour ranges, curves, detail ›" is not rendered until NE11 (plan task 3).
5. Copy to selected copies to the selection minus the open photo.
6. Save as look… asks for the name in an inline field under the row. Enter or Save confirms; Escape or Cancel closes.
7. While a change leaves the native preview stale, the window's tag would fall back to Capture One. Instead, the editor
   stays on Native for that photo (`useNativeShown`) and keeps drawing the last native file (`useEditorPhoto`), so the
   section does not flip to the Capture One note in the middle of an edit.
8. The live picture is dropped when the develop view reports a current preview (`native_preview` set) with the same
   `render12` as the live image.
9. NE8 backlog note 1 (origin derived on read) is accepted: the origin line shows what `develop_get` reports.
10. The section is not offered on a shot still on its way (negative stand-in id): it has no develop row yet. The
    section's body is empty until the develop view is read.

## Deviations
1. **Plan defect: the picker's look list.** Task 2 says the picker is "a select of `looksList`". `looksList` /
   `looks_list` is NE10's command (master plan §4.8 row "looks_list … NE10") and does not exist, and NE9 does not
   depend on NE10. Adding it would mean Rust and binding work outside this perimeter. So `LookSection` takes a `looks`
   prop and always includes the photo's own look, and `ComposeMode` passes `[]`. **Until NE10, the picker in the app
   shows only the current look.** Row C2(b) is proven at its named boundary (`LookSection`) with a two-look list. For
   the orchestrator: wiring `reads.looks()` into `ComposeMode`'s `looks` prop is one line and belongs in NE10 or NE11.
2. Perimeter: nothing outside the plan's Files list changed. `useComposeKeys.ts` needed no change: its `isTyping`
   guard already leaves keys in a field alone, and C8(a) proves it.
3. To keep NE5's test green unchanged, the control registry (`develop_controls`) is read inside `LookSection` only
   when the disclosure is open. NE5's mock has no `developControls`.

## Not addressed (carried notes with no data yet)
- NE8 backlog note 7 / owner N16 (R55): Subject and Background changes are not applied on a photo whose mask is
  untrusted. `DevelopView` has no mask-trust field, so the section cannot say so. This needs a backend field first
  (SC phases).
- NE5 backlog note 1 is resolved by NE8: `develop_adjust` and the other actions emit `develop_changed`, and the live
  picture covers the gap until the new preview is saved.

## Files changed
New: `apps/desktop/src/features/compose/{LookSection.tsx, AdjustPanel.tsx, AdjustSlider.tsx, useDevelop.ts}`,
`apps/desktop/src/features/compose/__tests__/{ne9_look_section.test.tsx, ne9_adjust.test.tsx, ne9_live_picture.test.tsx}`.
Changed: `apps/desktop/src/features/compose/{ToolsPanel.tsx, ComposeMode.tsx, editorPicture.ts, useToolsPanelState.ts,
compose.css}`, `apps/desktop/src/lib/query/bridge.ts`, `docs/guide/02_architecture.md`,
`docs/implementation/plans/NE9_look_section.md` (Tracker line, Review log).
This handoff file is committed by the runner. No probe or mutation touched any file (the mutation regime is off,
flow §4). No Rust file changed. No `services/*.ts` export was added, so the read guard is unchanged.

## Checkpoint SHA
`868fc5ba` — `CHECKPOINT (not approved): NE9_look_section — the Look section in the editor's Tools panel` (on top of
`ad41ccc6`).

## Stamp
Closing gate for a screen phase (master plan §3), run once on the code tree of `868fc5ba`, one command after the other:
- `cd apps/desktop && npm run build`: built (only the usual chunk-size warning).
- `npm run typecheck`: exit 0.
- `npm test`: exit 0, **357 files, 2484 tests passed**, 0 failed. There were no pre-existing failures.
While working: `npx vitest run src/features/compose src/lib/query` gave 38 files and 259 tests green after the fixes
(NE5's test was red once, from the controls read, and was fixed by deviation 3). No cargo command was run (no Rust
changed).

## Manual try-out
1. Open a session, select a photo, and open the editor (C). In the pill's tag choose **Native**.
2. In the left panel a folded **Look** section sits under Composition, with the look's name on its header. Open it.
   You see the look and where it came from. (The picker lists only this look until looks management arrives.)
3. Click **Adjust this photo…** and drag Exposure: the picture follows while you drag. Release.
4. Press Cmd+Z once: the whole drag is undone.
5. Click **Subject** and raise Contrast: only the piece changes. Click **Background** and lower Saturation: only the
   background changes.
6. The section header now shows a dot. Click **Back to look**: the photo returns to its look and the dot goes.
7. Select three photos in the grid, open the editor on one, adjust, and click **Copy to 2 selected**: the other two
   match.
8. Type a value in a slider's number field and press Enter. Press Escape in a field: you leave the field and the
   editor stays open.
9. Framing, straighten and Split work exactly as before.
10. On a photo whose tag shows **Capture One**, the open section reads "Adjustments apply to the native rendering";
    **Show Native** switches the tag.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. The picker's look list (Deviation 1) is a sequencing gap for the orchestrator, not an owner decision.
