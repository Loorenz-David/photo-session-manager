---
phase: NE15_source_screens
title: The screens of the development source — the switch and readiness card in Settings, the per-session switch, Develop natively, Re-develop, and the Capture One needed message
difficulty: normal
projection: no
implementer: opus
depends_on: [NE11_looks_settings, NE14_readiness_and_redevelop]
---
# NE15 — Source screens (book `10K` ND11, ND12, §What the photographer gets 7; `10M` MC-ND14 §2, §4)

**Tracker:** APPROVED (2026-12-21, opus; re-review r2 after fix 1: F1 resolved, `npm test` 364 files / 2 514 tests, 0 unhandled errors, exit 0)

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker lines of
`plans/NE11_looks_settings.md` and `plans/NE14_readiness_and_redevelop.md` read APPROVED.)

## Goal
The owner's flip, on screen: Settings › Capture One gains "Development" (the source for new sessions, the shadow
previews switch, the readiness card with the owner's own approval mark); a session can be switched; a photo or
selection can be developed natively or re-developed; a Capture One photo that cannot render says why and offers
Develop natively.
**Not here:** retirement and the capture folder setting (NE20); anything about clean-up (SC phases).

## Read first
`docs/process/flow.md` §4, §6 · `master_plan_native.md` §3, §4.7, §4.8, §5 PC-9, §6 · book `10K` ND11, ND12, §Migration
"Exit" · book `10M` MC-ND14 §2, §4, MC-ND9 §2 (Re-develop) · book `08E` + `master_plan_settings.md` §4.1, §5 KT ·
`apps/desktop/src/features/settings/{LegacyPages.tsx (the Capture One page), categories.tsx}`,
`apps/desktop/src/components/settings-kit/`, `apps/desktop/src/features/workspace/{SessionsPanel.tsx, PhotoMenu.tsx,
TogglePill.tsx}`, `apps/desktop/src/services/develop.ts`.

## Files expected to change
`apps/desktop/src/features/settings/development/{DevelopmentCard.tsx, ReadinessCard.tsx}` (new),
`apps/desktop/src/features/settings/LegacyPages.tsx` (the cards mounted on the Capture One page),
`apps/desktop/src/features/workspace/{SessionsPanel.tsx, PhotoMenu.tsx, PhotoTile.tsx, workspace.css}`,
`apps/desktop/src/features/workspace/SourceSwitchDialog.tsx` (new), tests
`apps/desktop/src/features/settings/__tests__/ne15_development.test.tsx`,
`apps/desktop/src/features/workspace/__tests__/{ne15_session_source.test.tsx, ne15_photo_menu.test.tsx}` (new),
`docs/guide/01_product.md`, `docs/guide/02_architecture.md`.

## Core mechanisms (the only functions that may have unit tests)
None.

## Tasks (in order)
1. `DevelopmentCard` (kit parts): "New sessions are developed by" — Capture One | Session Manager (saves
   `development.source`); under it "Open sessions keep their source until you switch them. Published photos never
   change by themselves."; the switch "Also make a native preview of Capture One photos, to compare" (saves
   `development.shadow_previews`).
2. `ReadinessCard` from `readinessGet`: four rows with a state each — "Every photo develops" (count, days, failures),
   "Colour from the chart" (ΔE mean and max, or "Not calibrated yet"), "Speed on this Mac" (three p95 values), "Your
   look approved" with a checkbox "I compared about 30 items and approve the look" (`readinessMarkLookApproved`); a
   summary line: "Ready to switch" or "Not ready yet: <the rows that have not passed>". No button switches the source.
3. Sessions panel: a session's menu gains "Develop this session natively" / "Develop this session with Capture One"
   (the opposite of its source); a confirm dialog states how many photos change and how many published photos keep
   their rendering; then `sessionSourceSet`.
4. Photo menu (`PhotoMenu.tsx`, also for a multi-selection): "Develop natively" (shown when a selected photo is Capture
   One-sourced; a published photo in the selection adds "Published photos will show as changed") and "Re-develop"
   (shown when a selected photo is native).
5. A tile whose render failed with `capture_one_needed` shows "Capture One is needed to render this photo" and the
   button "Develop natively".
6. Guide: the product page's transition paragraph.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| NE15·C1(a) | `DevelopmentCard` (DOM) | settings with no `development` key | "Capture One" is selected; the shadow switch is on | MC-ND14 §1, master plan §4.7 |
| NE15·C1(b) | same | "Session Manager" chosen | one `settingsSet({development: {source: 'native'}})`; the note about open sessions and published photos is shown | 10K ND11, ND12 |
| NE15·C2(a) | `ReadinessCard` | a report with M-ND1 120 developed / 3 days / 0 failed, no baseline, speed passed, not approved | four rows in order with those figures; the summary "Not ready yet: every photo develops, colour from the chart, your look approved" | 10K ND12, PC-9 |
| NE15·C2(b) | same | all four passed | the summary reads "Ready to switch"; the source control is unchanged (still what the setting says) and no `settingsSet` was called | 10K ND12 |
| NE15·C2(c) | same | the approval checkbox ticked | one `readinessMarkLookApproved(true)` | M-ND3, PC-9 |
| NE15·C3(a) | `SessionsPanel` menu + dialog | a Capture One session with 5 photos, 2 of them published | the item "Develop this session natively"; the dialog reads "3 photos will be developed natively. 2 published photos keep their rendering."; Confirm calls `sessionSourceSet(id, 'native')` once; Cancel calls nothing | MC-ND14 §2, 10K ND11 |
| NE15·C3(b) | same | a native session | the item reads "Develop this session with Capture One" | MC-ND14 §2 |
| NE15·C4(a) | `PhotoMenu` | one unpublished Capture One photo | "Develop natively" present, "Re-develop" absent; click → `developNatively([id])` | MC-ND14 §2 |
| NE15·C4(b) | same | a selection of one published Capture One photo and one native photo | both items present; "Develop natively" carries "Published photos will show as changed"; it sends only the Capture One photo's id; "Re-develop" sends only the native one's | MC-ND14 §2, MC-ND9 §2 |
| NE15·C5(a) | `PhotoTile` | a photo whose render error code is `capture_one_needed` | the sentence "Capture One is needed to render this photo" and the button "Develop natively" (→ `developNatively([id])`) | MC-ND14 §4 |

## Delegated choices (decide the smallest option; record under Assumptions)
- Where a session's source is hinted in the sessions panel (a small "Native" label; none for Capture One).
- The readiness rows' icons (kit states only).

## Manual try-out (owner; about 10 minutes; this is the first full native run)
1. Settings › Capture One: the new **Development** card. Leave "New sessions are developed by" on Capture One.
2. Read the readiness rows: what has passed and what has not (the chart row stays open until NE19 and the chart day).
3. In the sessions list open a test session's menu → **Develop this session natively**, confirm.
4. Its photos re-appear developed by the app. Adjust, frame, **export** and **publish** one item with Capture One
   closed.
5. On a published Capture One photo in another session choose **Develop natively**: the session shows as changed and
   Publish offers to replace that photo.
6. When you are ready to work natively by default (after the chart day and your own comparison), set "New sessions are
   developed by" to **Session Manager**. Until then nothing about your routine changes.

## Guide files
`docs/guide/01_product.md` (the transition: two sources, the owner's switch), `docs/guide/02_architecture.md`.

## Notes
- From here M-ND1 and the two production weeks of M-ND7 run on the owner's real work (operational, master plan §9).
- The Capture One page keeps its existing content; the cards are appended under it.

## Review log

### Implement r1 (2026-12-21, opus)
- **Built:** `DevelopmentCard` (source Segmented + note + shadow Switch, saves `settingsSet({development: …})`) and
  `ReadinessCard` (four rows with kit StatusPills and figures, the approval Switch → `readinessMarkLookApproved`, the summary;
  re-read each time it is shown, backlog NE14 r1 note 4) under Settings › Capture One; the sessions panel's per-row ⋯ with
  "Develop this session natively / with Capture One" and `SourceSwitchDialog`; "Develop natively" / "Re-develop" in both photo
  menus (selection-aware); the tile's "Capture One is needed to render this photo" + Develop natively; guide 01 and 02.
- **Assumptions:** published = `pin_state: pinned`; a session's source is read from its photos (no read carries the
  column); the per-photo `capture_one_needed` is inferred from the session's failed export/publish run (no read carries a
  per-photo render error); the approval "checkbox" is the kit's Switch (the kit has no checkbox); no "Native" hint on the
  session rows (it would cost one read per photo per row); readiness rows show as kit StatusPills (Passed / Not yet).
- **Deviations:** `WorkspacePage.tsx` (outside the Files list) provides `PhotoSelectionContext` and `RenderErrorsContext`
  (5 lines); the cards sit in their own section just outside the Capture One page's `<form>` (inside it, Radix's Switch
  needs `ResizeObserver`, which broke 25 existing Settings test files).
- **Gate:** `npm run build` 0 · `npm run typecheck` 0 · `npm test` 364 files / 2 514 tests green (first run 65 failures in
  25 files from the form placement; fixed; those 25 files re-run green).

### Review r1 (2026-12-21, opus): CHANGES_REQUESTED
- **Checks:** perimeter of `3d18ac26` equals the declared files (15). `npm run typecheck` 0; the three NE15 files 12/12
  green; `vitest run src/features/settings src/features/workspace` 773/773 tests passed but **185 unhandled errors, exit 1**.
- **F1 (B4, route: production):** `useRenderErrors` (`PhotoTile.tsx` ~L426) calls `void onExportProgress(...)`; with no
  Tauri bridge (21 existing workspace test files that render `WorkspacePage`) `listen` rejects (`transformCallback` of
  undefined) unhandled, so `npm test` exits 1. Fix: handle the subscription's failure in the hook, then one full
  `npm test` with its exit code recorded. Files: `PhotoTile.tsx` (and `services/export.ts` only if needed).
- **Verified correct:** C1(a)–C5(a) at their boundaries (exact patch, exact summary sentence, exact dialog sentence and
  call, exact id lists per action, the tile's sentence and button); the backend merges `development` per field; the
  export emits `capture_one_needed`; assumptions consistent with MC-ND14 §1–§4; H1–H8 hold; guide updated.
- **Notes (backlog):** session source inferred from photos; `capture_one_needed` inferred per session run and kept in
  memory only; cards sit under the page's sticky Save footer; NE11/NE13/NE14 carried notes still open.

### Fix r2 (2026-12-21, opus): fix 1
- **F1:** `useRenderErrors` (`PhotoTile.tsx`) now ends its `onExportProgress(...)` subscription chain with
  `.catch(() => undefined)`, so a window without the Tauri event bridge (jsdom tests) has no unhandled rejection; no test
  file mocked. `services/export.ts` untouched.
- **Gate:** `npx vitest run src/features/settings src/features/workspace` 123 files / 773 tests, 0 unhandled errors, exit 0;
  `npm test` 364 files / 2 514 tests, exit 0; `npm run typecheck` exit 0. No Rust changed (no cargo run).

### Review r2 (2026-12-21, opus): APPROVED
- **Perimeter:** `452eb85a` touched `PhotoTile.tsx` (the file F1 allowed) and this plan's own lines; no test file mocked.
- **Checks:** `npm test` 364 files / 2 514 tests, 0 unhandled errors, exit 0; `npm run typecheck` exit 0 (no Rust changed).
- **F1 resolved:** the `onExportProgress` chain ends with `.catch(() => undefined)`. In the app, subscribe and unsubscribe
  are unchanged. With no event bridge, nothing is learned from exports and the tile falls back to the publish error.
- **Notes:** none new; the r1 notes stay in the backlog.
