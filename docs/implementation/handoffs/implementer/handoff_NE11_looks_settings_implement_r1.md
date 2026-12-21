---
plan: NE11_looks_settings
role: implement
round: 1
state: DONE
date: 2026-12-21
actor: opus
---
# Handoff — NE11 Settings › Looks, implement r1

## What was built
- **Settings › Looks.** A new category, directly after Shooting templates. It is a Settings-kit page of its own, like Manager. The page has:
  - **Default looks** at the top: two selects, "Main shots without a look" and "Condition photos". Each offers "No look" plus every look, and saves `development.main_look` / `condition_look`.
  - **The looks list.** Each look shows where it is used, for example "Chair · Front, Settings: main look · 3 photos" (or "Not used").
    - **New look** opens a name field; Enter creates the look.
    - Each row has **Duplicate**, **Rename** (inline field) and **Remove**. While a template shot, a rule, Settings or a photo names the look, Remove is disabled and reads "Still used".
  - **The Camera baseline card**, read-only. It shows one row per camera (name, revision, "ΔE mean x · max y" or "Not calibrated"), or "No camera baseline yet. Photos are developed with the camera's own neutral colour."
  - **The look editor** for the selected look:
    - the reference photo with a **Before / After** switch;
    - **Change reference photo…**, a picker over the open session's photos;
    - **Match to an approved photo…**;
    - the line "Matched to an approved photo" with **Remove match**, or "Fitted on an earlier version of this look" with **Fit again**;
    - the tabs **Global | Subject | Background**;
    - **Light**: Exposure, Contrast, Brightness, Highlights, Shadows, Black level, White level;
    - **Colour**: Temperature, Tint, Saturation, Vibrance, Colour balance, Colour ranges, Curves (RGB, Red, Green, Blue, Luma; up to 5 points);
    - **Detail**: Sharpening amount, radius and threshold; Noise luma, colour and detail; Moiré;
    - **Lens**: "Lens corrections are always on".
  - **Saving and the picture.** Every edit saves the look when the slider or point is let go: one `lookSave`, one revision. The After picture is then read again.
- **Match dialog.** It explains the step and offers **Choose picture…** (a file picker), then fits the look to the chosen picture. A picture of another photo leaves the dialog open with "This picture is not of the same photo".
- **Template shot editor.** Every shot card has a **Look** select:
  - an Original shot or a set's added shot: "Settings' main look" plus the looks;
  - a set's type shot: "Unchanged", "Settings' main look" plus the looks.
- **The photo editor's Look section.** It now shows **Colour ranges, curves, detail ›**, which opens Settings on Looks with that photo's look selected.

## Tests → criterion rows
| Row | Test (`apps/desktop/src/features/settings/__tests__/`) |
|---|---|
| NE11·C1(a) | `ne11_looks_list` › `ne11_c1a_looks_follows_shooting_templates_and_opens_the_looks_page` |
| NE11·C1(b) | `ne11_looks_list` › `ne11_c1b_a_used_look_says_where_and_cannot_be_removed_an_unused_one_can` |
| NE11·C1(c) | `ne11_looks_list` › `ne11_c1c_new_look_named_detail_and_duplicate_on_a_row` |
| NE11·C2(a) | `ne11_look_editor` › `ne11_c2a_tabs_groups_and_every_registered_control_once_per_tab`. It iterates the full schema-1 registry, so each of the 25 control ids must appear exactly once on each tab. |
| NE11·C2(b) | `ne11_look_editor` › `ne11_c2b_subject_saturation_dragged_to_minus_20_saves_once_on_release` |
| NE11·C2(c) | `ne11_look_editor` › `ne11_c2c_a_curve_holds_five_points_and_a_point_stops_before_its_neighbour` |
| Core mechanism `movePoint` | `ne11_look_editor` › `ne11_movepoint_stops_one_unit_before_each_neighbour`, `…_ends_stay_within_0_and_1000_and_y_is_clamped`, `…_keeps_the_others_and_at_most_five_points` |
| NE11·C3(a) | `ne11_look_editor` › `ne11_c3a_before_and_after_show_the_addresses_of_look_get` |
| NE11·C3(b) | `ne11_look_editor` › `ne11_c3b_change_reference_photo_sets_the_chosen_photo` |
| NE11·C4(a) | `ne11_match` › `ne11_c4a_a_chosen_picture_is_matched_and_the_editor_says_so` |
| NE11·C4(b) | `ne11_match` › `ne11_c4b_a_picture_of_another_photo_is_refused_and_the_dialog_stays` |
| NE11·C4(c) | `ne11_match` › `ne11_c4c_a_fit_on_an_earlier_version_offers_fit_again` |
| NE11·C5(a) | `ne11_looks_list` › `ne11_c5a_main_shots_without_a_look_set_to_look_b_saves_main_look` |
| NE11·C6(a) | `ne11_looks_list` › `ne11_c6a_no_baseline_then_one_with_its_delta_e` |
| NE11·C7(a) | `ne11_template_look` › `ne11_c7a_a_shots_look_and_a_sets_change_of_it`. "Unchanged" → `setRuleShotLook(41, 2, true, null)`, which is the `look` absent case; look B → `(41, 2, false, B)`. |
| NE11·C8(a) | `ne11_look_editor` › `ne11_c8a_colour_ranges_curves_detail_opens_looks_on_the_photos_look`. Clicking the link in `LookSection`, then mounting `SettingsPage`, shows the Looks page with look "Spare" selected. |

## Assumptions
- **Colour balance:** per zone (Shadows, Midtones, Highlights), a hue (0–359°) and an amount (0–100). They are converted to the registry's `[r, g, b]` shift (r at 0°, g at 120°, b at 240°) and read back the same way. A stored shift with an equal part on all three channels reads as neutral.
- **Colour ranges:** a list of `{hue, shift, saturation, lightness}` with Add range and Remove range. There is no "width": the registry's range shape (N15) has none.
- **Saving:** every look edit saves on release, as in the editor. There is no Save button.
- **Reference photo picker:** lists the photos of the active session, the one open in the workspace. With no session open it says so.
- **Vibrance** is shown after Saturation: it is in the registry, and C2(a) requires every registry control.
- **Subject and Background tabs:** the whole-photo controls (vibrance, sharpening, noise, moiré) are shown disabled, with "Detail applies to the whole photo". The service refuses them on those layers (master plan §4.3). They still appear once per tab, as C2(a) asks.
- **Curves:** one curve is edited at a time. A channel row (RGB / Red / Green / Blue / Luma) picks it, and each channel button carries its control id. Pressing the square adds a point and drags it; dragging moves a point; double-clicking removes one. One save per gesture.
- **A set's type shot** reads "Unchanged" when its effective look equals the Original shot's. The rules answer carries only the effective look, so a set that explicitly names the same look also reads "Unchanged".
- **Option order:** in a set's change, "Unchanged" comes first and "Settings' main look" second. Task 7's "first option Settings' main look" is applied to shots and added shots.
- **Default-look selects** offer "No look" plus the looks. After a default is saved, the looks list is read again so its where-used lines update.
- **Write answers:** a look write's answer is put into the kept list at once (`lookAnswered`). The Mac's `looks_changed` then refreshes the whole list.
- **Approved-picture picker:** accepts jpg, jpeg, png, tif and tiff (what NE10's `read_approved` decodes).
- **Match button:** disabled until the look has a reference photo.

## Deviations
These are edits outside the Files list, each needed by a declared addition:
- `apps/desktop/src/features/compose/AdjustSlider.tsx`: optional `onSave`, `live` and `disabled` props, so the look editor re-uses NE9's slider instead of copying it (the plan says "re-used, not copied"). The photo editor's behaviour is unchanged (defaults).
- `apps/desktop/src/features/settings/SettingsNav.tsx`: `'looks'` added to the `SettingsSection` type. The compiler needs it for the new category.
- `apps/desktop/src/features/settings/__tests__/t1_settings_drawer.test.tsx` and `apps/desktop/src/components/settings-kit/__tests__/va1_shell.test.tsx`: their expected category lists gain "Looks". They failed only because of the declared new category.
- **Layout:** no CSS file was added. The page is built from kit classes (`sk-views-body` / `sk-views-side` / `sk-page-body`, `sk-item-*`, `sk-card`, `sk-range`, `sk-segmented`) and the editor's `adjust-*` classes for the re-used sliders.

## Files changed
**New:**
- `apps/desktop/src/features/settings/looks/`: `LooksPage.tsx`, `LooksList.tsx`, `LookEditor.tsx`, `LookPreview.tsx`, `CurveEditor.tsx`, `ColourRanges.tsx`, `ColourBalance.tsx`, `MatchDialog.tsx`, `BaselineCard.tsx`, `useLooks.ts`
- `apps/desktop/src/features/settings/__tests__/`: `ne11_looks_list.test.tsx`, `ne11_look_editor.test.tsx`, `ne11_match.test.tsx`, `ne11_template_look.test.tsx`

**Modified:**
- `apps/desktop/src/features/settings/`: `categories.tsx`, `SettingsPage.tsx`, `TemplatesSection.tsx`, `SettingsNav.tsx` (deviation)
- `apps/desktop/src/features/compose/`: `AdjustPanel.tsx`, `LookSection.tsx`, `AdjustSlider.tsx` (deviation)
- `apps/desktop/src/features/settings/__tests__/t1_settings_drawer.test.tsx` (deviation)
- `apps/desktop/src/components/settings-kit/__tests__/va1_shell.test.tsx` (deviation)
- `docs/guide/02_architecture.md` (Native development: the NE11 paragraph)
- `docs/implementation/plans/NE11_looks_settings.md` (Tracker line and Review log)

**Plus this handoff.** No Rust, database, bindings or read-guard changes: no new export in `services/`.

## Checkpoint SHA
`1debd4bb`

## Stamp
This is a screen phase that changes no Rust file, so the gate is the one master plan §3 gives for that case.

| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ok. The first run failed on one unused test helper, which was removed; the re-run passed. |
| `npm run typecheck` | clean |
| `npm test` | 361 files: 2501 passed, 1 failed (`va1_c13a`, the expected category list). It was updated, and `va1_shell.test.tsx` re-run alone: 7/7 passed. |
| `npx vitest run src/features/settings src/features/compose` (while working) | 105 files, 686 tests green after the `t1` list update |

The Rust suite, clippy and fmt were not run, because no Rust file changed.

## Manual try-out
1. Start the app (`cd apps/desktop && PSM_DATA_DIR=$HOME/psm-native-dev npm run tauri -- dev`), then open Settings › **Looks** (just under Shooting templates).
2. Click **New look**, type "Main shot", press Enter. It appears in the list, selected, reading "Not used".
3. Open a session with photos in the workspace, come back, click **Change reference photo…** and pick a typical piece. Toggle **Before / After**.
4. Under Light raise Contrast and let go. Under Colour lower Saturation a little. In Curves press inside the square and drag to bend the curve. The After picture updates after each release.
5. Click **Subject** and raise Exposure slightly. Click **Background** and lower Saturation.
6. At the top set "Main shots without a look" to "Main shot". The look's row now says "Settings: main look".
7. Settings › Shooting templates: pick a type. Each shot card now has a **Look** select; set one. Open a set: its shots offer "Unchanged" or a look.
8. Back in Looks, click **Match to an approved photo…** → **Choose picture…** and choose an export of the same photo you liked. The editor reads "Matched to an approved photo". A different photo is refused with "This picture is not of the same photo".
9. In the photo editor, open the Look section → **Adjust this photo…** → **Colour ranges, curves, detail ›**. Settings opens on Looks with that photo's look selected.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
