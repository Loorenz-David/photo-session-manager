---
plan: SC9_cleanup_in_editor_and_shooting
role: implement
round: 1
state: DONE
date: 2026-12-21
actor: opus
---
# SC9 — Clean-up in the editor and the shooting view · implement r1

Gate: intention RATIFIED; `plans/SC8_studio_set_page.md` Tracker APPROVED; SC9 was NOT_STARTED. Passed.

## What was built
- **Look section clean-up block** (`CleanupBlock`, between the look picker and "Adjust this photo…"): the one-sentence
  summary ("2 rollers removed (surrounding floor)", "Background evened", "Nothing to clean", "Check clean-up: roller near a
  part of similar colour", "Condition photos are never cleaned", "Clean-up is off for this photo", "Clean-up needs native
  development"), the **Clean-up** switch (`cleanupSetEnabled`), **Show changes**, **Mark roller**, and **Even background ·
  studio setting** with the photo's own switch (`cleanupSetEvening(id, on)`) and **Use the studio setting**
  (`cleanupSetEvening(id, null)`) while the photo overrides it. A Condition photo or a Capture One photo shows the block
  with every control disabled.
- **Show clean-up (H)** in the editor toolbar (and Show changes, the same toggle): dashed outlines over each region the
  clean-up found, placed from the region's source-frame fractions with the picture's own box, turn and flip (inside the
  perspective layer when there is one), each labelled "Surrounding floor" or "Marked by you"; a Check clean-up photo shows
  its reasons ("Roller near a part of similar colour") at the top of the stage.
- **Mark roller**: the stage shows the un-turned source picture; choose the kind when the set has several; drag a box →
  `cleanupMarkRoller(id, kindId, box)` in source-frame fractions (so a turned photo marks the same pixels); each mark has
  a remove button (`cleanupUnmark(id, index)`); Escape or Done leaves without a call.
- **Tiles**: a small "Check clean-up" mark on photos whose status is `check`, reasons as its title.
- **Publish popover**: the preview summary's " · Check clean-up: …" part on a line of its own; Publish stays enabled.
- **Wide plate (N14)**: the session's ⋯ menu has **Take wide plate** (set has none) / **Retake wide plate**, native
  sessions only → `plateArm(sessionId)`; while this session's arm is open the workspace (above Main images) reads "Next
  shot is the wide plate…" with **Cancel** (`plateArmCancel()`); the line goes when `studio_changed` reports the arm
  ended. Template shots carry nothing about plates.
- Guide: `01_product.md` "Clean-up in daily use", `02_architecture.md` SC9 paragraph.

## Tests → criterion rows
| Row | Test (file › name) |
|---|---|
| SC9·C1 (6 rows) | `compose/__tests__/sc9_cleanup_block.test.tsx` › `sc9_c1_two_rollers_by_the_surrounding_floor_and_one_thing_outside_the_set`, `sc9_c1_evened_only`, `sc9_c1_none_found`, `sc9_c1_check_with_similar_colour`, `sc9_c1_a_condition_photo`, `sc9_c1_clean_up_switched_off` |
| SC9·C2(a) | same file › `sc9_c2a_turning_the_switch_off_sends_one_cleanup_set_enabled_false` |
| SC9·C2(b) | same file › `sc9_c2b_even_background_follows_the_studio_setting_then_the_photo_then_the_studio_again` |
| SC9·C2(c) | same file › `sc9_c2c_a_condition_photo_has_every_control_disabled`, `sc9_c2c_a_capture_one_photo_has_every_control_disabled_and_reads_needs_native_development` |
| SC9·C3(a) | `compose/__tests__/sc9_show_cleanup.test.tsx` › `sc9_c3a_h_outlines_the_three_regions_from_their_fractions_with_their_methods_and_h_again_removes_them` (+ `sc9_c3_the_look_section_holds_the_clean_up_block_with_the_summary`: the block in the real editor, Show changes = H) |
| SC9·C3(b) | same file › `sc9_c3b_a_check_photo_shows_its_reason` |
| SC9·C4(a) | `compose/__tests__/sc9_mark_roller.test.tsx` › `sc9_c4a_one_kind_box_030_070_to_040_080_quarter_turns_0`, `…_quarter_turns_1` |
| SC9·C4(b) | same file › `sc9_c4b_the_marks_remove_button_sends_cleanup_unmark_0`, `sc9_c4b_escape_closes_the_mode_with_no_call` |
| SC9·C5(a) | `workspace/__tests__/sc9_check_mark.test.tsx` › `sc9_c5a_a_check_photo_carries_the_mark_with_both_reasons_and_the_others_none` |
| SC9·C5(b) | `publish/__tests__/sc9_publish_warning.test.tsx` › `sc9_c5b_the_check_clean_up_photo_is_listed_with_its_reasons_and_publish_stays_enabled` (+ `…_without_a_check_clean_up_photo_there_is_no_line`) |
| SC9·C6(a) | `workspace/__tests__/sc9_wide_plate.test.tsx` › `sc9_c6a_a_native_session_without_a_wide_plate_offers_take_wide_plate`, `sc9_c6a_a_native_session_whose_set_has_one_offers_retake_wide_plate`, `sc9_c6a_a_capture_one_session_has_no_wide_plate_entry` |
| SC9·C6(b) | same file › `sc9_c6b_the_entry_arms_once_the_line_shows_and_cancel_cancels_once` (+ `sc9_c6b_an_arm_of_another_session_shows_no_line_here`) |
| SC9·C6(c) | same file › `sc9_c6c_wide_plate_missing_…`, `…_present_…`, `…_armed_no_plate_row_text_or_button_on_any_shot` (through `PhotoPanel`, which holds the `ContainerGrid`) |
| SC9·C6(d) | same file › `sc9_c6d_the_arm_ends_with_a_new_wide_plate_the_line_goes_and_the_menu_reads_retake` |

Unit tests only for the core mechanism `summaryText` (C1).

## Assumptions
1. **"Things outside the set replaced" is not in `cleanup_get`** (its `found` holds roller regions only; set extension is
   not counted in any read). `summaryText` takes an optional `outside` count and C1's first row is proven with it; the
   block passes none, so on screen the summary names only rollers and evening until a read carries that count (a Rust
   change outside this UI phase). Smallest option consistent with 10L §Design.
2. **Marks have no read.** The editor shows the marks the last `cleanupMarkRoller` / `cleanupUnmark` answer gave in this
   window run; marks made before the app started have no remove button until the photo is marked again. Deriving them
   from `found` was rejected: a mark can merge with a found region, so the index sent to `cleanupUnmark` could name the
   wrong mark.
3. **A native session** = its photos' development sources (`sessionSourceOf`, as NE15's switch reads it); a session with
   no photos yet follows the Mac's `development.source` for new sessions.
4. Mark roller shows the **un-turned source picture** over the stage (as NE17's four points do), so the dragged box is
   source-frame fractions by construction. With several roller kinds, none is pre-chosen; with one, it is used.
5. "Not cleaned yet" while a photo has no decision; regions without a method are outlined as "Not removed".
6. Delegated: outlines dashed violet (found) / blue (marked) with pill labels below, as the design board; labels are
   turned back upright on a turned photo; `WidePlateLine` sits in `PhotoPanel` above Main images (both templated and
   plain sessions), reusing SC8's words (`STUDIO_TEXTS.armed`) and `studioAnswered`.
7. Mark roller is disabled (with a title) when the active set has no roller kind.

## Deviations
- `apps/desktop/src/features/workspace/PhotoPanel.tsx` (outside the Files list): one import + one mount line for
  `WidePlateLine`, so the line shows in a session without a template too (`ContainerGrid` exists only for templated
  sessions).
- `apps/desktop/src/features/compose/__tests__/p37_editor_chrome.test.tsx`: its toolbar list gains 'Show clean-up' (a
  test failing only because of the declared toolbar addition).
- `machine.ts` listed in Files but not changed (no state-machine change needed).
- No Rust, bindings, `readGuard.ts` or registry change (all commands and reads existed).

## Files changed
New: `apps/desktop/src/features/compose/{CleanupBlock.tsx, CleanupOverlay.tsx, MarkRollerLayer.tsx, useCleanup.ts}`,
`apps/desktop/src/features/workspace/WidePlateLine.tsx`, tests
`apps/desktop/src/features/compose/__tests__/{sc9_cleanup_block, sc9_show_cleanup, sc9_mark_roller}.test.tsx`,
`apps/desktop/src/features/workspace/__tests__/{sc9_wide_plate, sc9_check_mark}.test.tsx`,
`apps/desktop/src/features/publish/__tests__/sc9_publish_warning.test.tsx`.
Changed: `apps/desktop/src/features/compose/{ComposeMode.tsx, ComposeStage.tsx, EditorToolbar.tsx, LookSection.tsx,
useComposeKeys.ts, compose.css}`, `apps/desktop/src/features/compose/__tests__/p37_editor_chrome.test.tsx`,
`apps/desktop/src/features/workspace/{PhotoTile.tsx, PhotoPanel.tsx, workspace.css}`,
`apps/desktop/src/features/sessions/DeleteSession.tsx`, `apps/desktop/src/features/publish/PublishPopover.tsx`,
`docs/guide/01_product.md`, `docs/guide/02_architecture.md`, `docs/implementation/plans/SC9_cleanup_in_editor_and_shooting.md`
(Tracker line, Review log). This handoff (committed by the runner).
No tool-recorded state (no archgraph delta).

## Checkpoint SHA
`64316a6d` — CHECKPOINT (not approved): SC9_cleanup_in_editor_and_shooting implement r1

## Stamp
Screen phase, no Rust changed (master plan §3 Closing gate): run once, one after the other, from `apps/desktop`:
- `npm run build` → exit 0 (after fixing a fixture cast in `sc9_wide_plate.test.tsx`; re-run green).
- `npm run typecheck` → clean.
- `npm test` → 381 files, 2588 tests; first run 1 failure (`p37_editor_chrome` C1(a), the toolbar list — see
  Deviations); fixed and re-run only that file (+ the wide-plate file): 17 passed. No pre-existing failures.

## Manual try-out
`cd apps/desktop && PSM_DATA_DIR=$HOME/psm-native-dev npm run tauri -- dev` (or the usual build), a native session:
1. Session **⋯** → **Take wide plate** (or **Retake wide plate**). Above Main images: "Next shot is the wide plate…"
   with Cancel. Empty the set, shoot: the line goes; the menu reads **Retake wide plate**.
2. Shoot pieces on rollers; open a photo (C), open **Look**: the clean-up block says what was done.
3. Press **H** (or Show changes): the regions are outlined with "Surrounding floor" / "Marked by you".
4. **Mark roller** → drag a box over a missed roller; it shows with a × to remove it; Esc leaves.
5. Turn **Clean-up** off and on; flip **Even background** and use **Use the studio setting**.
6. A Check clean-up photo shows the mark on its tile (reasons on hover); Publish lists it and still publishes.
7. A Condition photo or a Capture One photo shows the block disabled.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
