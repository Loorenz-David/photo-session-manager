---
plan: NE15_source_screens
role: implement
round: 1
state: DONE
date: 2026-12-21
actor: opus (pipeline-implementer, `implementer: opus`)
---
# NE15 source screens: implement r1

Gate: intention RATIFIED; `NE11_looks_settings` and `NE14_readiness_and_redevelop` Tracker lines read APPROVED; NE15 was
NOT_STARTED. Gate passed.

## What was built
- **Settings › Capture One › Development** (a new card under the page's existing content). It has three parts:
  - "New sessions are developed by": Capture One | Session Manager. It saves `development.source`, and a missing key reads
    as Capture One.
  - The note "Open sessions keep their source until you switch them. Published photos never change by themselves."
  - The switch "Also make a native preview of Capture One photos, to compare". It saves `development.shadow_previews`, and
    a missing key reads as on.

  Each control saves by itself.
- **The readiness card**, beside it. It has four rows in order, each with a state (Passed / Not yet) and its figures:
  - "Every photo develops": developed · days · failed.
  - "Colour from the chart": ΔE mean · max, or "Not calibrated yet".
  - "Speed on this Mac": three p95 values.
  - "Your look approved": with the switch "I compared about 30 items and approve the look".

  Under the rows is one summary line: "Ready to switch", or "Not ready yet: <rows not passed>". Nothing on the card
  switches the source. The card reads the report again each time it is shown, because the counts move without a
  `readiness_changed` (backlog NE14 r1 note 4).
- **Sessions panel**: each session row has a ⋯ menu. Its one item is the opposite of the session's source: "Develop this
  session natively" or "Develop this session with Capture One". A confirm dialog then says, for example, "3 photos will be
  developed natively. 2 published photos keep their rendering." Confirm sends `sessionSourceSet(id, target)` once. Cancel
  sends nothing.
- **Photo menu** (the ⋯ on the stage and the right-click menu, both for one photo or a selection):
  - "Develop natively" appears when a targeted photo is Capture One-sourced. It sends only those photos. If one of them is
    published, the item carries "Published photos will show as changed".
  - "Re-develop" appears when a targeted photo is native. It sends only the native ones (`redevelop(null, ids)`).
- **A tile that needs Capture One** shows "Capture One is needed to render this photo" and a "Develop natively" button
  (`developNatively([id])`).
- **Guide**: `01_product.md` has a new section on the transition (two sources, the owner's switch, the readiness card).
  `02_architecture.md` has a "Source screens (NE15)" paragraph.

## Tests → criterion rows
| Row | Test | File |
|---|---|---|
| NE15·C1(a) | `ne15_c1a_no_development_key_reads_capture_one_and_shadow_on` | `features/settings/__tests__/ne15_development.test.tsx` |
| NE15·C1(b) | `ne15_c1b_choosing_session_manager_saves_the_source_once_and_shows_the_note` | same |
| NE15·C2(a) | `ne15_c2a_a_report_not_ready_lists_the_four_rows_and_what_has_not_passed` | same |
| NE15·C2(b) | `ne15_c2b_all_passed_reads_ready_and_switches_nothing` | same |
| NE15·C2(c) | `ne15_c2c_ticking_the_approval_marks_the_look_approved_once` | same |
| NE15·C3(a) | `ne15_c3a_a_capture_one_session_offers_develop_natively_and_confirms_once`, `ne15_c3a_cancel_sends_nothing` | `features/workspace/__tests__/ne15_session_source.test.tsx` |
| NE15·C3(b) | `ne15_c3b_a_native_session_offers_capture_one` | same |
| NE15·C4(a) | `ne15_c4a_an_unpublished_capture_one_photo_offers_develop_natively_only` | `features/workspace/__tests__/ne15_photo_menu.test.tsx` |
| NE15·C4(b) | `ne15_c4b_a_mixed_selection_sends_each_photo_to_its_own_action` | same |
| NE15·C5(a) | `ne15_c5a_the_tile_says_capture_one_is_needed_and_develops_natively`, `ne15_c5a_a_tile_without_the_error_shows_neither` | same |

Services are mocked with `vi.mock('@/services/<module>')`. Reads go through the real `lib/query` client. No unit tests,
because the plan lists no core mechanisms.

## Assumptions
1. **"Published" means `pin_state: pinned`.** Master plan PC-1: a confirmed publish run holds the photo. MC-ND14 §2:
   pinned photos keep their source on a session switch.
2. **A session's source is read from its photos.** No read carries the session's own `development_source` column. A
   session counts as native when it has unpinned photos and every one of them is native. Otherwise it counts as Capture
   One, the book's default. The menu reads the session's view and its photos' develop views only while the menu is open.
   Edge case: a native session whose photos are all pinned, or that has no photos, offers "Develop this session natively".
   Adding the column to the session row would make this exact and cheap. That is a Rust change, so it is left as a
   follow-up.
3. **The per-photo `capture_one_needed` is inferred from the session's failed run.** No read carries a per-photo render
   error. The backend reports `capture_one_needed` only as a run's reason: the export's `export_progress.reason`, or the
   publish run's error. So `useRenderErrors` marks every Capture One-sourced photo of the session when the session's export
   or publish failed with it. A later export event of the session clears it. The tile itself (row C5) shows the message
   for any photo whose code in `RenderErrorsContext` is `capture_one_needed`. A per-photo error field in the photo read
   would be the exact feed (follow-up).
4. **The approval "checkbox" is the kit's `Switch`.** The Settings kit has no checkbox, and Settings uses only kit parts
   (KT.1).
5. **Delegated: no "Native" hint on session rows.** It would cost one session view and one develop read per photo, for
   every row, all the time. The menu item says the source when the menu is opened.
6. **Delegated: the readiness rows' states** use the kit's `StatusPill`: tone `ok` "Passed", tone `neutral` "Not yet".
7. **The summary lists the rows that have not passed in the card's order** (develops, colour, speed, look). This gives
   C2(a)'s exact sentence.
8. Speed figures read "p95 · arrival N ms · adjusting N ms · output N ms" ("no data yet" when a value is absent).

## Deviations
- **`WorkspacePage.tsx`** (not in the Files list): 5 lines. It provides `PhotoSelectionContext`, so the menus know the
  selection, and `RenderErrorsContext` from `useRenderErrors`. Without these, the multi-selection menu (C4) and the
  tile's message (C5) never reach the app.
- **The cards' placement in `LegacyPages.tsx`.** They sit in their own `section` right after the Capture One page's
  `<form>`, shown only while that page is active, not inside the form. Inside a form, Radix's Switch renders a hidden
  input that needs `ResizeObserver`. That made 25 existing Settings test files (65 tests) fail at the first full run. The
  cards save by themselves anyway, so leaving them out of the form also keeps them out of its Save button and its
  unsaved-changes guard. On screen they show under the page's Save footer.
- No service, binding, read-guard or Rust change.

## Files changed
- New: `apps/desktop/src/features/settings/development/DevelopmentCard.tsx`,
  `apps/desktop/src/features/settings/development/ReadinessCard.tsx`,
  `apps/desktop/src/features/workspace/SourceSwitchDialog.tsx`,
  `apps/desktop/src/features/settings/__tests__/ne15_development.test.tsx`,
  `apps/desktop/src/features/workspace/__tests__/ne15_session_source.test.tsx`,
  `apps/desktop/src/features/workspace/__tests__/ne15_photo_menu.test.tsx`
- Changed: `apps/desktop/src/features/settings/LegacyPages.tsx`, `apps/desktop/src/features/workspace/PhotoMenu.tsx`,
  `apps/desktop/src/features/workspace/PhotoTile.tsx`, `apps/desktop/src/features/workspace/SessionsPanel.tsx`,
  `apps/desktop/src/features/workspace/WorkspacePage.tsx` (deviation), `apps/desktop/src/features/workspace/workspace.css`,
  `docs/guide/01_product.md`, `docs/guide/02_architecture.md`, `docs/implementation/plans/NE15_source_screens.md`
  (Tracker line, Review log)
- This handoff (committed by the runner).

## Checkpoint SHA
`3d18ac26`: CHECKPOINT (not approved): NE15 source screens.

## Stamp
This is a screen phase with no Rust change, so the closing gate is master plan §3's screen gate. All commands ran in
`apps/desktop`.

| Command | Result |
|---|---|
| `npm run build` | exit 0 (re-run after the last edit: exit 0) |
| `npm run typecheck` | exit 0 (re-run after the last edit: exit 0) |
| `npm test` | First run: 364 files, 2 514 tests, 65 failed in 25 files. Cause: `ResizeObserver is not defined`, from the Switch inside the form (see Deviations). Fixed. |
| `npx vitest run <those 25 files>` | 25 files, 177 tests passed |
| `npx vitest run` on the three NE15 files | 3 files, 12 tests passed |

No pre-existing failures.

## Manual try-out
Start the app with `cd apps/desktop && PSM_DATA_DIR=$HOME/psm-native-dev npm run tauri -- dev`, or use the owner's build.
1. Open Settings › Capture One and scroll below the page's fields and its Save button. The **Development** card shows
   "New sessions are developed by" set to Capture One, the note, and the native-preview switch, which is on.
2. Under it, the readiness card shows four rows with their figures and the summary "Not ready yet: …". The chart row stays
   open until the chart day.
3. In a session open the sessions panel. On another session's row press ⋯ → **Develop this session natively**. The dialog
   says how many photos change and how many published photos keep their rendering. Confirm.
4. Open that session. Its photos re-develop in the app. Right-click a native photo: **Re-develop** is offered.
5. In another session, right-click a published Capture One photo, or a selection that holds one. **Develop natively**
   carries "Published photos will show as changed". Choose it: the session shows as changed.
6. With Capture One quit, export a Capture One session and wait for its 10-minute wait to run out. Its Capture One photos'
   tiles then read "Capture One is needed to render this photo" with **Develop natively**.
7. Tick "I compared about 30 items and approve the look" only after your own comparison. Switch "New sessions are
   developed by" to Session Manager only when you are ready. Nothing switches by itself.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
