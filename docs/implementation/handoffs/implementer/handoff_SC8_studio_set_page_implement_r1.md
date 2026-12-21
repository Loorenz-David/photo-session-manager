---
plan: SC8_studio_set_page
role: implement
round: 1
state: BLOCKED
date: 2026-12-21
actor: claude-opus (implementer: opus)
---
# SC8_studio_set_page — implement r1

**Gate:** passed. Intention RATIFIED. `NE19_chart_card` and `SC7_studio_calibration` are both APPROVED. SC8 was NOT_STARTED.

**Why BLOCKED:** one row, **C7(a)** (Task 7, the Advanced fields), cannot be built as the plan is written. Everything
else is built and green. See §Plan defect.

## What was built
- **Settings › Studio set** is a new page, listed straight after Looks. It has four cards, in this order: Wide plate,
  Rollers, Removing rollers, Background.
- **Wide plate**
  - With a plate: "Wide plate · 09:12" and **Retake wide plate**. Without one: "No wide plate yet" and **Take wide plate**.
  - With a session open, the button arms the next exposure. The button then reads "Next shot is the wide plate…", and
    clicking it again cancels.
  - With no session open, the button is disabled and the card says "Open a session to take it".
  - The card shows the note "Rollers are removed from the surrounding floor on every shot…". It has no row per shot.
  - **Edit outline…** is enabled only when the set has a wide plate. It opens the set's outline as draggable points:
    - click near an edge to add a point;
    - Backspace removes a point (at least three stay);
    - the arrow keys nudge a point;
    - Save sends the polygon as fractions.
- **Rollers**
  - Each roller kind shows its height ("60 mm"), its "Found by" chips (Colour, Shape, Location under the feet) and
    "Calibrated" or "Not calibrated".
  - Clicking a kind opens its dialog: name, height (mm), threshold and the chips.
  - **Calibrate (shoot it alone)…** lists the open session's photos. The service's refusal sentence is shown in the dialog.
  - **Add roller kind (shoot it alone)…** creates the kind, then asks for its photo at once.
- **Removing rollers**
  - Surrounding floor is listed as the active method ("On").
  - Clean plate per shot and AI fill are shown greyed and disabled, with "Later".
  - There is no reorder control.
  - **Calibrate (3 shots)…** opens a photo picker. Its Calibrate button stays disabled, with "Choose at least three",
    until three photos are chosen.
- **Background**
  - The **Even background** switch, with the note "Remembered for this set. A photo can override it in the editor.
    Published photos keep theirs."
  - The reference white is shown as a swatch with its colour code.
  - **Measure from the wide plate** is disabled while the set has no wide plate.
  - **Set…** takes a colour such as `#F2F1EE`.
- **Shooting templates:** every shot has a **Clean-up** group:
  - Remove rollers (switch);
  - Replace what is outside the set (switch);
  - Frame beyond the edge: Left, Right, Top and Bottom, each 0–50 %. A value above 50 shows "At most 50 %" and is
    not saved.
  - On a set's type shot, the group reads "Unchanged", or "Own values · Unchanged", where clicking "Unchanged" follows
    the Original again.
- **Guide:** `01_product.md` (the studio set) and `02_architecture.md` (§Studio clean-up, "Settings › Studio set (SC8)").

## Tests → criterion rows
| Row | Test (`apps/desktop/src/features/settings/__tests__/`) |
|---|---|
| C1(a) | `sc8_wide_plate_card.test.tsx` · `sc8_c1a_studio_set_is_listed_after_looks_with_its_four_cards` (the real `SettingsPage`) |
| C2(a) | same file · `sc8_c2a_the_wide_plate_with_its_time_and_retake` |
| C2(b) | same file · `sc8_c2b_outline_point_dragged_and_added_then_saved_as_fractions` (exact polygon `[[0.2,0.2],[0.9,0.1],[0.9,0.5],[0.9,0.9],[0.1,0.9]]`) |
| C2(c) | same file · `sc8_c2c_no_wide_plate_yet` |
| C2(d) | same file · `sc8_c2d_arming_in_the_open_session_cancelling_and_no_session` |
| C3(a) | `sc8_roller_kinds.test.tsx` · `sc8_c3a_each_kind_with_height_finders_and_calibration` |
| C3(b) | same file · `sc8_c3b_shape_toggled_on_and_height_45_saved` |
| C3(c) | same file · `sc8_c3c_calibrate_with_a_photo_and_the_refusal_shown` |
| C4(a) | `sc8_methods_evening.test.tsx` · `sc8_c4a_surrounding_floor_active_later_methods_disabled_nothing_to_move` |
| C4(b) | same file · `sc8_c4b_contact_shadow_needs_three_photos` |
| C5(a) | same file · `sc8_c5a_even_background_switched_on` |
| C5(b) | same file · `sc8_c5b_reference_white_measured_set_and_no_wide_plate` |
| C6(a) | `sc8_template_cleanup.test.tsx` · `sc8_c6a_remove_rollers_off_and_left_margin_20_saved` (last save exactly `{rollers:false, set_extension:true, margins:{left:0.2}}`) |
| C6(b) | same file · `sc8_c6b_a_margin_above_50_is_refused_in_the_field` |
| **C7(a)** | **none: not built (plan defect)** |

No unit tests (the plan's Core mechanisms list is empty).

## Plan defect (the reason for BLOCKED; for the orchestrator)
Task 7 and row C7(a) need `settingsSet({studio: {registration: {max_rms_px: 0.8}}})`, and the Advanced fields need the
stored values. Neither works through the app today:
1. `apps/desktop/src-tauri/src/commands/settings.rs` `SettingsPatchDto` has **no `studio` field**. The patch is typed,
   so serde drops a `studio` block silently and nothing is saved. A UI test with `saveSettings` mocked would pass while
   the real app does nothing. That is exactly the hole the doctrine says not to work around. `SettingsPatch` in TS has
   no `studio` either, so it does not typecheck without a cast.
2. `SettingsDto` has **no `studio`**, so the page cannot show the current thresholds.
3. `crates/core/src/services/settings.rs` accepts only `studio.registration.*` and **refuses** a `studio` value
   without `registration`. `studio.surround.max_texture` (named in Task 7) cannot be saved at all.

The plan's Files list has no Rust file, and its gate is the screen-phase gate.

**Smallest fix**, for a plan amendment or a fix round:
- add `studio: Option<StudioSettingsDto>` to `SettingsDto` (read tolerantly, all six registration fields plus
  `surround.max_texture`) and to `SettingsPatchDto`;
- regenerate `bindings.ts`;
- let the core merge accept `surround.max_texture` (finite, > 0);
- then build the Advanced disclosure as written.

This touches Rust, so the closing gate becomes §7.3. No owner decision is needed.

## Assumptions
1. **Labels:** "Studio set", "Wide plate", "Rollers", "Removing rollers" and "Background" come from the plan and the
   design. The design's "Removing them" became "Removing rollers", as C1(a) names it.
2. **"Calibrated":** a kind counts as calibrated once it has a shape outline or a colour band. SC7's calibration always
   writes the outline. A calibrated kind that lists Colour but has no measured band shows the chip as "Colour (no
   colour measured)" (SC7 review note 3).
3. **Outline:** with no outline of the person's own (`set_region` null), the editor starts from the plate's whole
   frame `[[0,0],[1,0],[1,1],[0,1]]`. A click within 10 px of an edge adds a point. At least three points stay.
4. **Reference white, Set…:** the person types a screen colour `#RRGGBB`, and it is converted to the linear RGB the
   set stores, using the sRGB curve. The swatch converts back the same way.
5. **Photo choosers** (roller calibration and contact shadow) list every photo of the open session, without checking
   which development source made it. The service refuses non-native photos with its own sentence, and that sentence
   is shown.
6. **Roller kind save** sends the kind's current `params` back. Without them the save would clear the calibration,
   because the command's `params` defaults to empty. A new kind's chips start with all three finders on, and its
   threshold starts at 0.8.
7. **Add roller kind:** after the kind is created, the dialog switches straight to the photo chooser. "Later" closes
   it, and the kind stays "Not calibrated".
8. **Margins:** they are typed in %, at most one decimal (saved as fractions). Only non-zero sides are sent, and all
   zero is sent as `margins: null`. A negative or non-numeric value reads "From 0 to 50 %" and is not sent.
9. **A set's type shot:** its clean-up reads "Unchanged" when it equals the Original's. Changing a value sends
   `inherit: false` with the values. "Own values · Unchanged" sends `inherit: true`.
10. **Wide plate time:** shown in 24 h, "09:12", using the Mac's locale.

## Deviations
- **`apps/desktop/src/features/settings/SettingsNav.tsx`:** the `SettingsSection` union gains `'studio-set'`. The
  compiler requires this for the new category.
- **`apps/desktop/src/components/settings-kit/__tests__/va1_shell.test.tsx` and
  `apps/desktop/src/features/settings/__tests__/t1_settings_drawer.test.tsx`:** their exact category lists gain
  "Studio set". They failed only because of the declared category (master plan §3 perimeter rule).
- **The outline editor shows no picture of the wide plate.** No command serves the plate's image (`StudioView` carries
  only its state and time). The points are drawn over a plain stage of the plate's frame.
- **The contact shadow's current radius and strength are not shown.** `StudioView` does not carry the calibration.
  After a successful calibration the card reads "Contact shadow calibrated". Fixing this would mean adding the newest
  `studio_calibration` to `studio_get` (Rust).
- **Task 7 (Advanced) is not built** (§Plan defect).

## Files changed
All in checkpoint `be86fd56`:
- `apps/desktop/src/features/settings/studio/StudioSetPage.tsx` (new)
- `apps/desktop/src/features/settings/studio/WidePlateCard.tsx` (new)
- `apps/desktop/src/features/settings/studio/OutlineDialog.tsx` (new)
- `apps/desktop/src/features/settings/studio/RollerKindsCard.tsx` (new)
- `apps/desktop/src/features/settings/studio/RollerKindDialog.tsx` (new)
- `apps/desktop/src/features/settings/studio/MethodsCard.tsx` (new)
- `apps/desktop/src/features/settings/studio/ContactShadowDialog.tsx` (new)
- `apps/desktop/src/features/settings/studio/EveningCard.tsx` (new)
- `apps/desktop/src/features/settings/studio/useStudio.ts` (new)
- `apps/desktop/src/features/settings/categories.tsx`
- `apps/desktop/src/features/settings/SettingsPage.tsx`
- `apps/desktop/src/features/settings/TemplatesSection.tsx`
- `apps/desktop/src/features/settings/SettingsNav.tsx` (deviation)
- `apps/desktop/src/features/settings/__tests__/sc8_wide_plate_card.test.tsx` (new)
- `apps/desktop/src/features/settings/__tests__/sc8_roller_kinds.test.tsx` (new)
- `apps/desktop/src/features/settings/__tests__/sc8_methods_evening.test.tsx` (new)
- `apps/desktop/src/features/settings/__tests__/sc8_template_cleanup.test.tsx` (new)
- `apps/desktop/src/features/settings/__tests__/t1_settings_drawer.test.tsx` (deviation)
- `apps/desktop/src/components/settings-kit/__tests__/va1_shell.test.tsx` (deviation)
- `docs/guide/01_product.md`
- `docs/guide/02_architecture.md`
- `docs/implementation/plans/SC8_studio_set_page.md` (Tracker line and Review log only)

Plus this handoff, which the runner commits.

No Rust file, no service export, no read-guard class and no archgraph state was changed.

## Checkpoint SHA
`be86fd56`

## Stamp
Screen-phase closing gate (master plan native §3), run once, in `apps/desktop`:
- `npm run build`: exit 0 (only the usual chunk-size warning).
- `npm run typecheck`: exit 0.
- `npm test`: 373 of 375 files passed (2556 of 2558 tests). The 2 failures were `va1_c13a` and `t1_c5a`, which list
  the categories exactly; they were updated (see Deviations).
- Re-run of only those two files: 2 files, 11 tests passed.
- While working: the 4 `sc8_*` files pass, 14 of 14 tests.

## Manual try-out
1. Open Settings and choose **Studio set** (just below Looks). Four cards show: Wide plate, Rollers, Removing rollers,
   Background.
2. Rollers:
   - click **Add roller kind (shoot it alone)…**;
   - type a name and a height in mm, then click Add;
   - choose the photo of the roller alone on the floor and click Calibrate.
   The kind reads "Calibrated". If the photo is not usable, the reason shows in the dialog.
3. Removing rollers: Surrounding floor reads "On". Clean plate per shot and AI fill read "Later".
   **Calibrate (3 shots)…** needs three photos of pieces without rollers.
4. Wide plate:
   - with a session open, empty the set and zoom out;
   - click **Take wide plate**; it reads "Next shot is the wide plate…";
   - shoot once; the card reads "Wide plate · <time>";
   - click **Edit outline…**, drag the points, click an edge to add one, then Save.
   - Clicking the button again while it is armed cancels.
5. Background: leave Even background off, then click **Measure from the wide plate**. The swatch changes to the
   measured white.
6. Settings › Shooting templates → a shot: the **Clean-up** group has both switches on and all four margins at 0.
   Typing 60 in a margin shows "At most 50 %".

Not there yet: the Advanced fields (registration thresholds, texture limit).

## ⚠ OWNER DECISIONS REQUIRED (0)
None. The blocking item is a plan defect for the orchestrator (§Plan defect), not an owner decision.
