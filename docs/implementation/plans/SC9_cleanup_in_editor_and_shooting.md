---
phase: SC9_cleanup_in_editor_and_shooting
title: Clean-up on the Mac — the summary, switch, Show clean-up and Mark roller in the editor, the Even background override, the Check clean-up mark, and each shot's plate state with Take clean plate in the workspace
difficulty: normal
projection: no
implementer: fable
depends_on: [SC8_studio_set_page]
---
# SC9 — Clean-up in the editor and the shooting view (book `10L` §What the photographer gets 1, 3, 4, §Design; `10K` §Design 2–3)

**Tracker:** NOT_STARTED

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of
`plans/SC8_studio_set_page.md` reads APPROVED.)

## Goal
The Mac's clean-up surfaces, as the design boards draw them: inside the Look section the clean-up summary with its
switch, Show changes and Mark roller, and the Even background override; in the toolbar Show clean-up (H); on tiles the
Check clean-up mark; on the workspace's template shots the plate state with Take clean plate / Retake plate and "Next
shot is the plate…".
**Not here:** the phone (SC10); the outside region of the framing (SC12).

## Read first
`docs/process/flow.md` §4, §6 · `master_plan_native.md` §3 (UI words), §4.8, §6 · book `10L` §What the photographer
gets, §Design, and its changelog note on the word "clean-up" (never "retouch" for a content change) · book `10K` §Design 2–3 ·
**`docs/intention/evidence/design/10K_editor.dc.html`** (the Look section's clean-up block; the toolbar) and
**`10L_plates.dc.html`** (the shooting view rows) · `apps/desktop/src/features/compose/{LookSection.tsx,
EditorToolbar.tsx, ComposeStage.tsx, overlays.ts, useComposeKeys.ts}`, `apps/desktop/src/features/workspace/{ContainerGrid.tsx,
PhotoTile.tsx, PhotoMenu.tsx}`, `apps/desktop/src/features/publish/PublishPopover.tsx`,
`apps/desktop/src/services/studio.ts`.

## Files expected to change
`apps/desktop/src/features/compose/{CleanupBlock.tsx, CleanupOverlay.tsx, MarkRollerLayer.tsx, useCleanup.ts}` (new),
`apps/desktop/src/features/compose/{LookSection.tsx, EditorToolbar.tsx, ComposeStage.tsx, ComposeMode.tsx, machine.ts,
useComposeKeys.ts, compose.css}`, `apps/desktop/src/features/workspace/{ContainerGrid.tsx, PhotoTile.tsx, PlateRow.tsx
(new), workspace.css}`, `apps/desktop/src/features/publish/PublishPopover.tsx`, tests
`apps/desktop/src/features/compose/__tests__/{sc9_cleanup_block.test.tsx, sc9_show_cleanup.test.tsx,
sc9_mark_roller.test.tsx}`, `apps/desktop/src/features/workspace/__tests__/{sc9_plate_row.test.tsx,
sc9_check_mark.test.tsx}`, `apps/desktop/src/features/publish/__tests__/sc9_publish_warning.test.tsx` (new),
`docs/guide/01_product.md`, `docs/guide/02_architecture.md`.

## Core mechanisms (the only functions that may have unit tests)
`useCleanup.ts`: `summaryText(view)` (the one sentence of the summary).

## Tasks (in order)
1. `CleanupBlock` in the open Look section, between the look picker and "Adjust this photo…": the summary
   (`summaryText`: "2 rollers removed (clean plate) · 1 thing outside the set replaced", "Background evened", "Nothing
   to clean", "Check clean-up: camera moved since the plate", or for a Condition photo "Condition photos are never
   cleaned"); the **Clean-up** switch (`cleanupSetEnabled`); **Show changes** (same as H); **Mark roller**; the line
   "Even background · studio setting" with a switch showing the effective value and "Use the studio setting" when the
   photo overrides it (`cleanupSetEvening(id, on | null)`).
2. Toolbar: **Show clean-up** (key H, a toggle): `CleanupOverlay` outlines each changed region on the stage with a label
   of the method ("Clean plate", "Surrounding floor", "Marked by you") and, for a Check clean-up photo, the reasons.
3. **Mark roller** mode: choose the kind (when more than one), drag a box on the stage → `cleanupMarkRoller(id, kindId,
   box)` with the box as fractions of the source frame; existing marks show with a remove button (`cleanupUnmark`);
   Escape leaves the mode.
4. `PhotoTile`: a small "Check clean-up" mark with the reasons as its title, for photos whose status is `check`.
5. Publish popover: the line listing Check clean-up photos with their reasons, from the publish preview; the Publish
   button stays enabled.
6. Workspace template shots (`ContainerGrid`): `PlateRow` under each shot of the active session, with the design board's
   words — "Plate · <time>" + **Retake plate**; "Camera moved: take a new plate" + **Take clean plate**; "Plate not
   checked (plain set)" + **Retake plate**; "No plate yet · the surrounding floor is used" + **Take clean plate**; while
   a shot is armed its button reads "Next shot is the plate…" and clicking it again cancels; a session without
   template shots reads "No plate needed: surrounding floor" (owner card OD-1: on silence no shot is marked hand-held). A row for the
   **wide plate** at the end ("Take wide plate" / "Retake wide plate"). Rows show only when the session is native.
7. Guide.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| SC9·C1 | `summaryText` (unit), one test per row | 2 rollers by plate + 1 outside region; evened only; `none_found`; `check` with `camera_moved`; a Condition photo; clean-up switched off | "2 rollers removed (clean plate) · 1 thing outside the set replaced"; "Background evened"; "Nothing to clean"; "Check clean-up: camera moved since the plate"; "Condition photos are never cleaned"; "Clean-up is off for this photo" | 10L §Design, §What the photographer gets 3–4, 6 |
| SC9·C2(a) | `CleanupBlock` (DOM) | the switch turned off | one `cleanupSetEnabled(id, false)` | 10L §What the photographer gets 4 |
| SC9·C2(b) | same | Even background: the set's switch off, no override; the photo's switch turned on; then "Use the studio setting" | shows off with "studio setting"; `cleanupSetEvening(id, true)`; `cleanupSetEvening(id, null)` | 10L SR14, MC-SR11 §5 |
| SC9·C2(c) | same | a Condition photo; a Capture One photo | the switch, Show changes and Mark roller are disabled in both; the second reads "Clean-up needs native development" | MC-SR11 §1, 10L SR7 |
| SC9·C3(a) | `ComposeMode` (DOM) | H pressed on a photo with two rebuilt regions (plate) and one marked | three outlines positioned from the regions' fractions, labelled "Clean plate", "Clean plate", "Marked by you"; the toolbar button is pressed; H again removes them | 10L §Design, 10K §Design 3 |
| SC9·C3(b) | same | a `check` photo with `similar_colour` | the overlay shows "Roller near a part of similar colour" | MC-SR12 §2 |
| SC9·C4(a) | Mark roller mode | one kind; a box dragged from (0.30, 0.70) to (0.40, 0.80) of the picture | one `cleanupMarkRoller(id, kindId, {x: 0.30, y: 0.70, w: 0.10, h: 0.10})` (± 0.005), in source-frame fractions also when the photo is turned 90° | MC-SR9 §5 |
| SC9·C4(b) | same | an existing mark's remove button; Escape | `cleanupUnmark(id, 0)`; the mode closes with no call | MC-SR9 §5 |
| SC9·C5(a) | `PhotoTile` | status `check` with two reasons; `applied`; no status | the mark with both reasons in its title; no mark; no mark | 10L §What the photographer gets 3 |
| SC9·C5(b) | `PublishPopover` | a preview naming one Check clean-up photo | its line is shown; the Publish button is enabled | MC-SR12 §3, 10L SR10 |
| SC9·C6(a) | `PlateRow` (DOM) | states `missing`, `present`, `stale`, `unchecked` | "No plate yet · the surrounding floor is used" + Take clean plate; "Plate · <time>" + Retake plate; "Camera moved: take a new plate" + Take clean plate; "Plate not checked (plain set)" + Retake plate | MC-SR8 §4, 10L §Design |
| SC9·C6(b) | same | Take clean plate clicked; the row armed; its button clicked again | `plateArm(sessionId, shotKey, 'shot')`; the button reads "Next shot is the plate…"; `plateArmCancel()` | MC-SR7 §1, 10L §Design |
| SC9·C6(c) | `ContainerGrid` | a native session without template shots; a Capture One session | the one line "No plate needed: surrounding floor"; no plate rows at all | 10L §Design, MC-SR11 §1 |
| SC9·C6(d) | same | Take wide plate | `plateArm(sessionId, '', 'wide')` | MC-SR7 §5 |

## Delegated choices (decide the smallest option; record under Assumptions)
- The overlay's outline style and where labels sit.
- Whether the plate rows fold away when every shot has a present plate (they stay; small text).

## Manual try-out (owner; about 12 minutes; best on the studio's first day, with rollers)
1. In a native session with a typed item, the template shots now show a plate line. On the Front shot click **Take clean
   plate**: it reads "Next shot is the plate…". Remove the piece, press the shutter: the row reads "Plate · <time>" and
   no photo was added.
2. Put the piece on rollers and shoot. A few seconds after arrival the rollers are gone and the piece stands on the
   floor.
3. Press C, open **Look**: the summary says what was done. Press **H**: the changed regions are outlined with the
   method.
4. If a roller was missed: **Mark roller**, drag a box over it. It is removed.
5. Turn **Clean-up** off: the photo is exactly the plain development. Turn it on again.
6. Move the tripod slightly and shoot again: the plate line reads "Camera moved since the plate" and the photo may be
   marked **Check clean-up** on its tile; Publish lists it but lets you publish.
7. Shoot a piece without rollers: nothing changes and nothing is marked.
8. Classify a cleaned photo as Condition: it shows un-cleaned.

## Guide files
`docs/guide/01_product.md` (clean-up in daily use), `docs/guide/02_architecture.md`.

## Notes
- This try-out is where M-SR1, M-SR2, M-SR4 and M-SR6 are judged on real pieces (master plan §9); the results tune the
  Advanced values of SC8.
- Words: "clean-up", never "retouch", for these controls (master plan §3).

## Review log
