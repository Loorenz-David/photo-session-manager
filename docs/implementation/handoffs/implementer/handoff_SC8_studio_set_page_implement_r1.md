---
plan: SC8_studio_set_page
role: implement
round: 1
state: DONE
date: 2026-12-21
actor: claude-opus (implementer: opus)
---
# SC8_studio_set_page — implement r1 (continued after the orchestrator note)

**Gate:** passed. The intention reads RATIFIED. `NE19_chart_card` and `SC7_studio_calibration` are APPROVED. SC8 was
not APPROVED (it was BLOCKED on a plan defect at `be86fd56`).

This session continued from checkpoint `be86fd56`, as the plan's **Orchestrator note (2026-12-21)** says. Everything
from the first part of r1 stands: Tasks 1–6 and 8, rows C1(a)–C6(b), and their Assumptions and Deviations, which the
orchestrator accepted. Those are repeated briefly below so this handoff is complete. This session built the four
points of the note.

## What was built
**Settings › Studio set** (first part of r1, `be86fd56`)
- The page sits after Looks and has four cards: **Wide plate**, **Rollers**, **Removing rollers** and **Background**.
- Take / Retake wide plate arms the next shot in the open session; clicking again cancels.
- **Edit outline…** opens the outline editor.
- Roller kinds show their chips and whether they are calibrated, with Calibrate and Add.
- Surrounding floor is the active removal method. Clean plate per shot and AI fill read "Later".
- **Calibrate (3 shots)…** calibrates the contact shadow.
- The Background card has the Even background switch and the reference white (Measure, Set…).
- In Shooting templates, every shot has a **Clean-up** group.

**This session (orchestrator note)**
1. **Advanced settings now reach the app (this fixes the plan defect).**
   - Under the four cards there is a folded **Advanced** section with seven number fields:
     - Largest alignment error (px)
     - Match tolerance (px)
     - Fewest details to align on
     - Fewest matching details
     - Smallest share of matches that agree (0–1)
     - Alignment attempts
     - Floor texture limit
   - A field is saved when you leave it or press Enter. A wrong value shows a sentence and is not sent.
   - **Reset to defaults** saves the values of master plan §4.7.
   - Plumbing:
     - `settings_get` now returns a `studio` block. It is always present and filled with the defaults where nothing
       is stored.
     - `settings_set` accepts a partial `studio` patch.
     - The core merge now accepts `studio.surround.max_texture` (finite, > 0) and a `studio` block without
       `registration`.
     - The bindings were regenerated.
2. **The outline is edited over the wide plate's picture.**
   - `studio_get`'s wide plate now carries `preview_path`. This is the newest analysis picture of the plate already on
     disk (`plates/<set>/<plate>-analysis-*.png`), or `null`.
   - The outline editor draws that picture under the points. The editing area takes the picture's shape, so the
     points stay true fractions of the plate.
3. **The contact shadow's values are shown.**
   - `studio_get` now carries `contact_shadow` (`{radius_px, density, rev}` from the newest calibration), or `null`.
   - The Removing rollers card reads "Contact shadow: 30 % · 12 px", or "Not calibrated".
   - After a calibration the line updates at once.
4. **Closing gate:** the Rust gate (§7.3) plus the screen gate. See the Stamp.

## Tests → criterion rows
| Row | Test |
|---|---|
| C1(a) | `apps/desktop/src/features/settings/__tests__/sc8_wide_plate_card.test.tsx` · `sc8_c1a_studio_set_is_listed_after_looks_with_its_four_cards` |
| C2(a) | same file · `sc8_c2a_the_wide_plate_with_its_time_and_retake` |
| C2(b) | same file · `sc8_c2b_outline_point_dragged_and_added_then_saved_as_fractions`. This session added: the dialog shows `img` "Wide plate" with `src` = the plate's preview |
| C2(c) | same file · `sc8_c2c_no_wide_plate_yet` |
| C2(d) | same file · `sc8_c2d_arming_in_the_open_session_cancelling_and_no_session` |
| C3(a) | `sc8_roller_kinds.test.tsx` · `sc8_c3a_each_kind_with_height_finders_and_calibration` |
| C3(b) | same file · `sc8_c3b_shape_toggled_on_and_height_45_saved` |
| C3(c) | same file · `sc8_c3c_calibrate_with_a_photo_and_the_refusal_shown` |
| C4(a) | `sc8_methods_evening.test.tsx` · `sc8_c4a_surrounding_floor_active_later_methods_disabled_nothing_to_move` |
| C4(b) | same file · `sc8_c4b_contact_shadow_needs_three_photos`. This session added: the line reads exactly "Not calibrated" before and exactly "Contact shadow: 30 % · 12 px" after the calibration |
| C5(a) | same file · `sc8_c5a_even_background_switched_on` |
| C5(b) | same file · `sc8_c5b_reference_white_measured_set_and_no_wide_plate` |
| C6(a) | `sc8_template_cleanup.test.tsx` · `sc8_c6a_remove_rollers_off_and_left_margin_20_saved` |
| C6(b) | same file · `sc8_c6b_a_margin_above_50_is_refused_in_the_field` |
| **C7(a)** | `sc8_wide_plate_card.test.tsx` · `sc8_c7a_advanced_threshold_saved_then_reset_to_defaults`. It checks two calls: (1) exactly `saveSettings({studio:{registration:{max_rms_px:0.8}}})`; (2) after Reset, exactly the six registration defaults plus `surround.max_texture: 0.015` |
| **C7(b)** | `crates/testkit/tests/suite/native/sc8_studio_settings.rs` · `sc8_c7b_studio_thresholds_saved_and_read_back_bad_values_refused` (`TestApp`). It saves `max_rms_px = 0.8` and `max_texture = 0.05`, and `settings_get` returns both. Six bad values are each refused with `InvalidValue`: 0, −0.01, a non-finite number (null in JSON), 0, −1 and null. After them `studio` is unchanged |

No unit tests: the plan's Core mechanisms list is empty.

## Assumptions
First part of r1 (accepted by the orchestrator, unchanged): labels; "Calibrated" means an outline or a colour band; the
outline starts from the whole frame; Set… takes `#RRGGBB` and converts it to linear; the photo choosers list the open
session's photos; a kind's save sends its `params` back; Add goes straight to the photo chooser; margins in %; a type
shot reads "Unchanged" / "Own values"; times shown in 24 h.

This session:
1. **Labels of the Advanced fields** (the delegated choice) are those listed above. "Largest alignment error" is the
   label the plan names.
2. **Reset to defaults** also restores the floor texture limit (0.015), not only the six registration thresholds.
   Reason: the button sits under all seven fields. C7(a)'s test asserts the six registration defaults plus this value.
3. **Each field is saved on its own**, when you leave it or press Enter. An unchanged value sends nothing.
   - Whole-number fields (details, matches, attempts) refuse a fraction.
   - "Share that agree" must be above 0 and at most 1.
   - The other fields must be above 0.
   - The service's own upper limits still apply, and a refusal's sentence is shown under the field.
4. **The plate's picture** is the newest `-analysis-*.png` beside the plate's copy, or none.
   - Nothing is rendered just to show it. The analysis picture is made the first time the plate is analysed (its
     first registration, or Measure from the wide plate).
   - So a brand-new wide plate may show the plain area until that has happened.
   - When there is no picture, the editing area keeps the camera's 3 : 2 shape.
5. **The contact shadow line** reads "Contact shadow: <strength> % · <radius> px". Strength is the density × 100,
   rounded. Radius is in analysis pixels, rounded, as the calibration stores it.

## Deviations
First part of r1 (accepted): `SettingsNav.tsx`; `va1_shell.test.tsx` and `t1_settings_drawer.test.tsx` gained the new
category.

This session:
- **`crates/integrations/src/studio/mod.rs`:** `service_of_app` adds the plate-picture lookup
  (`with_plate_preview`), and the new fn `plate_preview_on_disk` is there. This is "the store read that fills it". The
  core service knows no file paths, so the lookup is passed in as a hook. The phone's `service(h)` does not set the
  hook; the phone does not show the outline.
- **`apps/desktop/src-tauri/src/commands/studio.rs`:** `WidePlateDto.preview_path` and `StudioViewDto.contact_shadow`
  (the new `ContactShadowDto`) are how the two new fields reach the window.
- **`apps/desktop/src-tauri/src/ne_tests.rs`:** `sc1_c1a_retake_wide_plate_arms_the_active_set_once` compares the wide
  plate's exact JSON. Its expected value gains `"preview_path": null`. It failed only because of the declared addition
  (perimeter rule).
- **`crates/testkit/tests/suite/native/sc8_studio_settings.rs`** (new) and one appended line in `native/mod.rs` hold
  C7(b). The note named only "the existing settings tests", and none of them fits a new row.
- **`apps/desktop/src/services/settings.ts`** did not change. Its `SettingsPatch` / `Settings` types come from the
  bindings, so `studio` arrived with the regeneration.
- **Advanced lives in `StudioSetPage.tsx`** (`StudioAdvanced`, `STUDIO_DEFAULTS`) rather than in a new file, to stay in
  the plan's Files list. It is a kit `Disclosure`, not a card, so C1(a)'s four cards are unchanged.
- **`StudioService` gains a public field** `plate_preview` and the type alias `PlatePreview`.
  **`StudioView`** gains `contact_shadow`, and the new type is `ContactShadowSummary`.
  **`WidePlate`** is no longer `Copy`, because it now holds a `String`.

## Files changed
**This session**, checkpoint `ab4523e9`:
- `apps/desktop/src-tauri/src/commands/settings.rs`
- `apps/desktop/src-tauri/src/commands/studio.rs` (deviation)
- `apps/desktop/src-tauri/src/ne_tests.rs` (deviation)
- `apps/desktop/src/services/bindings.ts` (regenerated)
- `apps/desktop/src/features/settings/studio/StudioSetPage.tsx`
- `apps/desktop/src/features/settings/studio/OutlineDialog.tsx`
- `apps/desktop/src/features/settings/studio/WidePlateCard.tsx`
- `apps/desktop/src/features/settings/studio/MethodsCard.tsx`
- `apps/desktop/src/features/settings/studio/ContactShadowDialog.tsx`
- `apps/desktop/src/features/settings/studio/useStudio.ts`
- `apps/desktop/src/features/settings/__tests__/sc8_wide_plate_card.test.tsx`
- `apps/desktop/src/features/settings/__tests__/sc8_methods_evening.test.tsx`
- `crates/core/src/domain/studio.rs`
- `crates/core/src/services/studio.rs`
- `crates/core/src/services/settings.rs`
- `crates/integrations/src/studio/mod.rs` (deviation)
- `crates/testkit/tests/suite/native/mod.rs` (one appended line)
- `crates/testkit/tests/suite/native/sc8_studio_settings.rs` (new)
- `docs/guide/01_product.md`
- `docs/guide/02_architecture.md`
- `docs/implementation/plans/SC8_studio_set_page.md` (Tracker line and Review log only)

**First part of r1**, checkpoint `be86fd56`: the 22 paths listed in that commit. They are the new `studio/` files, the
four `sc8_*` tests, `categories.tsx`, `SettingsPage.tsx`, `TemplatesSection.tsx`, `SettingsNav.tsx`, the two category
tests, the guide files and the plan.

Plus this handoff, which the runner commits.

- No read-guard class changed: there is no new export in `services/*.ts`.
- No table or ensure step changed.
- No archgraph state changed.

## Checkpoint SHA
In order:
1. `be86fd56`: the first part of r1.
2. `ab4523e9`: the orchestrator note's work.

## Stamp
The §7.3 gate plus the screen gate, run once, one command after the other:
- `cd apps/desktop && npm run build`: exit 0 (only the usual chunk-size warning).
- `cargo test --workspace --no-fail-fast`: 81 failures in total.
  - **1 was caused by this change:** `ne_tests::sc1::sc1_c1a_retake_wide_plate_arms_the_active_set_once` (the exact
    JSON; see Deviations). I fixed it and re-ran `cargo test -p psm-desktop ne_tests::sc1::`: 4 passed.
  - **The other 80 were not caused by this change.** They are in the camera, sidecar and isolation stems: p45, p46,
    p48, p49, p50, p51b, p53, p54, p55, p57, p60, p63 and ucn_settings_log. They failed with "Bad file descriptor"
    when starting a child process, or "camera condition did not settle". The cause was the shell: the run passed the
    tool's 10-minute foreground limit and was moved to the background, which left the child processes without a
    usable stdin.
  - I re-ran just those stems in the foreground with stdin from `/dev/null`:
    `cargo test -p psm-testkit --test suite -- p45_sidecar_and_protocol:: … ucn_settings_log::`. Result: 158 passed,
    0 failed.
  - Everything else passed: the suite program had 3 023 passing and every other result line was ok.
- `cargo clippy --workspace --all-targets -- -D warnings`: exit 0.
- `cargo fmt --all -- --check`: exit 0.
- `cd apps/desktop && npm run typecheck`: exit 0.
- `npm test`: 375 files and 2 559 tests passed.
- While working:
  - the `sc8_*` UI files: 4 files, 15 tests passed;
  - `native::sc8_studio_settings::` and `native::sc2_registration::sc2_c4a`: 2 passed.

## Manual try-out
1. Open Settings and choose **Studio set**. Four cards show; **Advanced** is folded underneath.
2. Removing rollers: until you calibrate, the line reads "Not calibrated".
   - Click **Calibrate (3 shots)…** and choose three photos of pieces without rollers.
   - The line then reads, for example, "Contact shadow: 30 % · 12 px".
3. Wide plate: with a session open, click **Take wide plate** and shoot once.
   - Click **Measure from the wide plate** in Background. This makes the plate's analysis picture.
   - Then click **Edit outline…**: the points are drawn over the wide plate's picture. Drag a point, click an edge to
     add one, then Save.
4. Open **Advanced**. "Largest alignment error (px)" reads 1.
   - Type 0.8 and press Tab. It is saved; close Settings, reopen it, and it still reads 0.8.
   - Type 0 instead: "Type a number above 0" shows and nothing is saved.
   - Click **Reset to defaults**: every field returns to its starting value (1, 2, 40, 40, 0.5, 2000, 0.015).
5. The rest is as before: Rollers → Add roller kind (shoot it alone)…, Background, and Shooting templates → a shot →
   Clean-up.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
