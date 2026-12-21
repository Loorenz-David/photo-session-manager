---
phase: SC9_cleanup_in_editor_and_shooting
title: Clean-up on the Mac — the summary, switch, Show clean-up and Mark roller in the editor, the Even background override, the Check clean-up mark, and Take / Retake wide plate in the session's three-dot menu (amended N14)
difficulty: normal
projection: no
implementer: opus
depends_on: [SC8_studio_set_page]
---
# SC9 — Clean-up in the editor and the shooting view (book `10L` §What the photographer gets 1, 3, 4, §Design, SR17; `10K` §Design 2–3; amended N14)

**Tracker:** APPROVED (2026-12-21, opus: review r1 APPROVED_WITH_NOTES; perimeter = declared files + 2 disclosed deviations (`64316a6d`); SC9 + touched UI tests 37 files / 205 green, typecheck clean, implementer's full stamp stands; all 14 rows have a boundary test that fails on a wrong outcome; H1–H8 hold; 4 backlog notes)

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of
`plans/SC8_studio_set_page.md` reads APPROVED.)

## Goal
The Mac's clean-up surfaces, as the design boards draw them: inside the Look section the clean-up summary with its
switch, Show changes and Mark roller, and the Even background override; in the toolbar Show clean-up (H); on tiles the
Check clean-up mark; in the session's three-dot menu **Take wide plate** / **Retake wide plate**, and while armed the
line "Next shot is the wide plate…" with Cancel.
**Amended by N14 (owner, 2026-12-20; 10L SR17, R53):** no plate row, state or button per template shot; rollers are
removed from the surrounding floor on every shot.
**Not here:** the phone (SC10); the outside region of the framing (SC12).

## Read first
`docs/process/flow.md` §4, §6 · `master_plan_native.md` §3 (UI words), §4.8, §6 · book `10L` §What the photographer
gets, §Design, and its changelog note on the word "clean-up" (never "retouch" for a content change) · book `10K` §Design 2–3 ·
**`docs/intention/evidence/design/10K_editor.dc.html`** (the Look section's clean-up block; the toolbar) and
**`10L_plates.dc.html`** (N14: its per-shot rows are not built; only its "Next shot is the plate…" wording is
used, for the wide plate) · `apps/desktop/src/features/sessions/DeleteSession.tsx` (`SessionActionsMenu`, the
session's ⋯ menu), `apps/desktop/src/features/shell/Header.tsx` · `apps/desktop/src/features/compose/{LookSection.tsx,
EditorToolbar.tsx, ComposeStage.tsx, overlays.ts, useComposeKeys.ts}`, `apps/desktop/src/features/workspace/{ContainerGrid.tsx,
PhotoTile.tsx, PhotoMenu.tsx}`, `apps/desktop/src/features/publish/PublishPopover.tsx`,
`apps/desktop/src/services/studio.ts`.

## Files expected to change
`apps/desktop/src/features/compose/{CleanupBlock.tsx, CleanupOverlay.tsx, MarkRollerLayer.tsx, useCleanup.ts}` (new),
`apps/desktop/src/features/compose/{LookSection.tsx, EditorToolbar.tsx, ComposeStage.tsx, ComposeMode.tsx, machine.ts,
useComposeKeys.ts, compose.css}`, `apps/desktop/src/features/workspace/{ContainerGrid.tsx, PhotoTile.tsx,
WidePlateLine.tsx (new), workspace.css}`, `apps/desktop/src/features/sessions/DeleteSession.tsx`, `apps/desktop/src/features/publish/PublishPopover.tsx`, tests
`apps/desktop/src/features/compose/__tests__/{sc9_cleanup_block.test.tsx, sc9_show_cleanup.test.tsx,
sc9_mark_roller.test.tsx}`, `apps/desktop/src/features/workspace/__tests__/{sc9_wide_plate.test.tsx,
sc9_check_mark.test.tsx}`, `apps/desktop/src/features/publish/__tests__/sc9_publish_warning.test.tsx` (new),
`docs/guide/01_product.md`, `docs/guide/02_architecture.md`.

## Core mechanisms (the only functions that may have unit tests)
`useCleanup.ts`: `summaryText(view)` (the one sentence of the summary).

## Tasks (in order)
1. `CleanupBlock` in the open Look section, between the look picker and "Adjust this photo…": the summary
   (`summaryText`: "2 rollers removed (surrounding floor) · 1 thing outside the set replaced", "Background evened",
   "Nothing to clean", "Check clean-up: roller near a part of similar colour", or for a Condition photo "Condition photos are never
   cleaned"); the **Clean-up** switch (`cleanupSetEnabled`); **Show changes** (same as H); **Mark roller**; the line
   "Even background · studio setting" with a switch showing the effective value and "Use the studio setting" when the
   photo overrides it (`cleanupSetEvening(id, on | null)`).
2. Toolbar: **Show clean-up** (key H, a toggle): `CleanupOverlay` outlines each changed region on the stage with a label
   of the method ("Surrounding floor", "Marked by you") and, for a Check clean-up photo, the reasons.
3. **Mark roller** mode: choose the kind (when more than one), drag a box on the stage → `cleanupMarkRoller(id, kindId,
   box)` with the box as fractions of the source frame; existing marks show with a remove button (`cleanupUnmark`);
   Escape leaves the mode.
4. `PhotoTile`: a small "Check clean-up" mark with the reasons as its title, for photos whose status is `check`.
5. Publish popover: the line listing Check clean-up photos with their reasons, from the publish preview; the Publish
   button stays enabled.
6. The wide plate (N14): `SessionActionsMenu` (the session's ⋯ menu) gains **Take wide plate** (the set has none) or
   **Retake wide plate**, for a native session only → `plateArm(sessionId)`. While the arm is open for this session,
   `WidePlateLine` in the workspace reads "Next shot is the wide plate…" with **Cancel** (`plateArmCancel()`); it goes
   when the arm ends. The template shots (`ContainerGrid`) carry no plate row, state or button (card OD-1 closed: no
   hand-held mark).
7. Guide.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| SC9·C1 | `summaryText` (unit), one test per row | 2 rollers by surround + 1 outside region; evened only; `none_found`; `check` with `similar_colour`; a Condition photo; clean-up switched off | "2 rollers removed (surrounding floor) · 1 thing outside the set replaced"; "Background evened"; "Nothing to clean"; "Check clean-up: roller near a part of similar colour"; "Condition photos are never cleaned"; "Clean-up is off for this photo" | 10L §Design, §What the photographer gets 3–4, 6 |
| SC9·C2(a) | `CleanupBlock` (DOM) | the switch turned off | one `cleanupSetEnabled(id, false)` | 10L §What the photographer gets 4 |
| SC9·C2(b) | same | Even background: the set's switch off, no override; the photo's switch turned on; then "Use the studio setting" | shows off with "studio setting"; `cleanupSetEvening(id, true)`; `cleanupSetEvening(id, null)` | 10L SR14, MC-SR11 §5 |
| SC9·C2(c) | same | a Condition photo; a Capture One photo | the switch, Show changes and Mark roller are disabled in both; the second reads "Clean-up needs native development" | MC-SR11 §1, 10L SR7 |
| SC9·C3(a) | `ComposeMode` (DOM) | H pressed on a photo with two rebuilt regions (surround) and one marked | three outlines positioned from the regions' fractions, labelled "Surrounding floor", "Surrounding floor", "Marked by you"; the toolbar button is pressed; H again removes them | 10L §Design, 10K §Design 3 |
| SC9·C3(b) | same | a `check` photo with `similar_colour` | the overlay shows "Roller near a part of similar colour" | MC-SR12 §2 |
| SC9·C4(a) | Mark roller mode | one kind; a box dragged from (0.30, 0.70) to (0.40, 0.80) of the picture | one `cleanupMarkRoller(id, kindId, {x: 0.30, y: 0.70, w: 0.10, h: 0.10})` (± 0.005), in source-frame fractions also when the photo is turned 90° | MC-SR9 §5 |
| SC9·C4(b) | same | an existing mark's remove button; Escape | `cleanupUnmark(id, 0)`; the mode closes with no call | MC-SR9 §5 |
| SC9·C5(a) | `PhotoTile` | status `check` with two reasons; `applied`; no status | the mark with both reasons in its title; no mark; no mark | 10L §What the photographer gets 3 |
| SC9·C5(b) | `PublishPopover` | a preview naming one Check clean-up photo | its line is shown; the Publish button is enabled | MC-SR12 §3, 10L SR10 |
| SC9·C6(a) | `SessionActionsMenu` (DOM) | a native session whose set has no wide plate; one whose set has one; a Capture One session | the entry "Take wide plate"; the entry "Retake wide plate"; no wide-plate entry | 10L SR17, MC-SR7 §1, MC-SR11 §1 |
| SC9·C6(b) | same + `WidePlateLine` | the entry chosen; `studioGet` then reports the arm for this session; Cancel on the line | one `plateArm(sessionId)`; the workspace shows "Next shot is the wide plate…" with Cancel; one `plateArmCancel()` | MC-SR7 §1, 10L SR17 |
| SC9·C6(c) | `ContainerGrid` | a native session with template shots, with the wide plate missing, present and armed | no plate row, plate text or plate button on any shot | 10L SR9 (withdrawn N14), SR17 |
| SC9·C6(d) | `WidePlateLine` | `studioGet` reports the arm ended and a new wide plate | the line is gone; the menu entry reads "Retake wide plate" | MC-SR7 §1, §5 |

## Delegated choices (decide the smallest option; record under Assumptions)
- The overlay's outline style and where labels sit.
- Where `WidePlateLine` sits in the workspace (above the template grid unless the layout says otherwise).

## Manual try-out (owner; about 12 minutes; best on the studio's first day, with rollers)
1. In a native session, open the session's **⋯** menu and choose **Take wide plate** (or **Retake wide plate**). The
   workspace reads "Next shot is the wide plate…". Zoom out, empty the set, press the shutter: the line goes, no photo
   was added, and the menu now reads **Retake wide plate**.
2. Put the piece on rollers and shoot, on the tripod and hand-held, a close-up too. A few seconds after arrival the
   rollers are gone and the piece stands on the floor.
3. Press C, open **Look**: the summary says what was done. Press **H**: the changed regions are outlined with the
   method.
4. If a roller was missed: **Mark roller**, drag a box over it. It is removed.
5. Turn **Clean-up** off: the photo is exactly the plain development. Turn it on again.
6. If a photo is marked **Check clean-up** on its tile, its reason is in the title; Publish lists it but lets you
   publish.
7. Shoot a piece without rollers: nothing changes and nothing is marked.
8. Classify a cleaned photo as Condition: it shows un-cleaned.

## Guide files
`docs/guide/01_product.md` (clean-up in daily use), `docs/guide/02_architecture.md`.

## Notes
- This try-out is where M-SR1, M-SR2, M-SR4 and M-SR6 are judged on real pieces (master plan §9); the results tune the
  Advanced values of SC8.
- Words: "clean-up", never "retouch", for these controls (master plan §3).
- N14 (2026-12-20): the per-shot `PlateRow` (old C6(a)–(d)) is not built; C6 now covers the wide plate in the session's
  ⋯ menu; C1 and C3(a) use the surround method and a first-build reason. The criteria count is unchanged.

## Review log
- **2026-12-21 implement r1 (opus).** Built: `useCleanup.ts` (`summaryText`, reason/method words, the clean-up read and
  its answers, the marks as the last mark/unmark answer gave them), `CleanupBlock` in the Look section (also for a
  Capture One photo, disabled), `CleanupOverlay` + `CleanupReasons` on the stage (toolbar Show clean-up, key H),
  `MarkRollerLayer` (the un-turned source picture over the stage; Escape through the editor's placing key path), the
  tile's Check clean-up mark, the publish popover's Check clean-up line, Take / Retake wide plate in
  `SessionActionsMenu` and `WidePlateLine` (in `PhotoPanel`). Assumptions: the outside-the-set count is not in
  `cleanup_get`, so the block passes none (the sentence supports it); marks made before the window started show no
  remove button (no read carries marks); a session is native by its photos' sources, or the Mac's development source
  when it has none; "Not cleaned yet" while nothing is decided. Deviations: `PhotoPanel.tsx` (one mount line, so the
  line shows for templated and plain sessions) and `p37_editor_chrome.test.tsx` (the toolbar gains Show clean-up)
  outside the Files list; `machine.ts` unchanged. Handoff `handoffs/implementer/handoff_SC9_cleanup_in_editor_and_shooting_implement_r1.md`.
- **2026-12-21 review r1 (opus): APPROVED_WITH_NOTES.** Perimeter: `git show --stat 64316a6d` = the declared Files list
  plus the two disclosed deviations (`PhotoPanel.tsx` mount line, `p37_editor_chrome.test.tsx` toolbar list); `machine.ts`
  unchanged as disclosed; no Rust. Checks (Review mode = master plan §3 screen phase; implementer's full `npm test` stamp
  stands): `vitest run` on the six SC9 files + `p37_editor_chrome` + `features/publish` + `features/sessions` → 37 files /
  205 passed; `npm run typecheck` clean. Verified correct: C1 `summaryText` gives the six exact sentences (removed count
  only for regions with a method, evening only on `applied`); C2(a)–(c) the switch sends one `cleanupSetEnabled(1,false)`,
  Even background reads "studio setting" off, sends `true` then `null` with "Use the studio setting" only while
  `even_override` is set, Condition and Capture One disable all three controls; C3(a)/(b) the overlay sits inside
  `.compose-image` with the picture's own transform, outlines at the region fractions, labels "Surrounding floor" /
  "Marked by you", H and Show changes share one toggle, reasons shown for `check`; C4(a) the layer draws the un-turned
  source picture so the drag is source-frame fractions by construction (test at 0 and 1 quarter turns), C4(b) remove →
  `cleanupUnmark(1,0)`, Escape routed through the placing key path closes the mode with no call and keeps Compose open;
  C5(a) tile mark only for `check`, title joins both reasons; C5(b) the line split from the preview summary at SC6's exact
  marker (`publish.rs` " · Check clean-up: "), Publish enabled; C6(a)–(d) Take/Retake from `wide_plate.state`, hidden for
  Capture One sessions, one `plateArm(12)`, line only for `armed_session_id == sessionId`, one `plateArmCancel()`, line
  goes on `studio_changed`, grid holds no plate text/button/class. Assumptions: none contradicts 10L/10M (outside count and
  marks have no read; native-by-photos is NE15's rule). H1–H8: UI only, no engine symbols, no "retouch" on screen. Notes:
  backlog (marks after restart, outside count never fed, publish line by string split, H persists across photos).
  Handoff `handoffs/reviewer/handoff_SC9_cleanup_in_editor_and_shooting_review_r1.md`.
