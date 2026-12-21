---
plan: NE15_source_screens
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-21
actor: opus (pipeline-reviewer)
---
# NE15 source screens: review r1

**Gate.** Tracker line reads `IMPLEMENTED`; checkpoint `3d18ac26` exists. Passed.

**Perimeter.** `git show --stat 3d18ac26`: 15 paths. They equal the handoff's declared Files changed, including the
declared deviation `WorkspacePage.tsx`. No extra or missing path.

**Checks run** (screen phase, no Rust change, so no cargo command; the plan names no Review mode or Closing gate):
| Command (in `apps/desktop`) | Result |
|---|---|
| `npm run typecheck` | exit 0 |
| `npx vitest run` on the three NE15 files | 3 files, 12 tests passed, exit 0 |
| `npx vitest run src/features/settings src/features/workspace` (the touched features) | 123 files, 773 tests passed, **185 unhandled errors, exit 1** |

## Verified correct
- **C1(a)/(b)** `DevelopmentCard`: a missing `development` key reads as Capture One with the shadow switch on;
  choosing Session Manager sends exactly `saveSettings({development: {source: 'native'}})`. The Rust settings service
  (`services/settings.rs` ~L156–183) merges `development` per field, so a one-field patch keeps `shadow_previews`,
  `main_look` and `condition_look`. The note is shown. The tests assert `aria-pressed`/`aria-checked` and the exact
  patch, so they fail on a wrong default or a wrong payload.
- **C2(a)/(b)/(c)** `ReadinessCard`: rows in the order develops, colour, speed, look with the report's figures; the
  summary is built from the rows that have not passed, giving C2(a)'s exact sentence; "Ready to switch" when all four
  pass; the card has no control that writes the source (C2(b) asserts `saveSettings` not called and the Segmented
  unchanged); the approval Switch sends `readinessMarkLookApproved(true)` once. The card re-reads on every mount
  (`refetchOnMount: 'always'`), closing NE14 r1 note 4.
- **C3(a)/(b)** session menu and `SourceSwitchDialog`: the target is the opposite of the session's source as read from
  its photos; the sentence counts unpinned photos of another source and pinned photos ("3 photos will be developed
  natively. 2 published photos keep their rendering." for 5 photos / 2 pinned); Confirm sends
  `sessionSourceSet(12, 'native')` once; Cancel sends nothing; a native session reads "Develop this session with
  Capture One". The tests go through the real `SessionsPanel` and `lib/query`.
- **C4(a)/(b)** photo menus: "Develop natively" takes only Capture One photos and shows "Published photos will show as
  changed" when one of them is pinned; "Re-develop" takes only native photos via `redevelop(null, ids)`; the selection
  applies only when the clicked photo is in it. The mixed-selection test checks each action's exact id list.
- **C5(a)** `PhotoTile`: with `capture_one_needed` in `RenderErrorsContext` the tile shows the sentence and a button
  that sends `developNatively([id])`; a tile without the code shows neither.
- **Assumptions** against the intention (`10M` MC-ND14 §1–§4, `10K` ND11–ND12): none contradicts it. "Published =
  pinned" matches MC-ND14 §2; inferring the per-photo `capture_one_needed` from the session's failed export/publish run
  matches §4 in effect (every Capture One photo of that run needs the absent provider; a native photo never does, §3).
  The backend does emit `export_progress {state: failed, reason: "capture_one_needed"}` (`services/export.rs` ~L495).
- **H1–H8:** frontend only; no write to an external platform (H1), no file touched (H2), no automation of another app
  (H5), nothing commerce-specific needed (H6), no core/Tauri coupling added (H7, H8). Hold.
- **Guide:** `01_product.md` and `02_architecture.md` updated in the same change (§7A).

## Findings

### F1 (blocking, B4, route: production): the touched features' test run is red
- **What is wrong.** `useRenderErrors` (`PhotoTile.tsx` ~L420–431), now called from every `WorkspacePage` render,
  subscribes with `void onExportProgress(...)`. Where the Tauri event bridge is absent (every jsdom test that renders
  `WorkspacePage` without mocking `@/services/export`), `listen` rejects with
  `TypeError: Cannot read properties of undefined (reading 'transformCallback')`, and the rejection is unhandled.
  Vitest reports 185 unhandled errors from 21 existing workspace test files (cr29_views_in_client 44, p08_workspace_ui
  23, h4_remote_workspace 16, cr27_page_view 16, p35_chrome 12, …) and **exits 1**, so `npm test` (`vitest run`) is
  red. The stack points at `PhotoTile.tsx:40` (the new `onExportProgress` call). The implementer's stamp re-ran only
  the 25 Settings files after its first full run and never re-ran the whole suite, so this was not seen.
- **Authority.** `flow.md` §5 B4 (suite red); master plan §3 screen gate (`npm test` green).
- **Correction.** Handle the subscription's failure in `useRenderErrors` (e.g. `onExportProgress(...).then(...)
  .catch(() => undefined)`), so a missing event bridge
  is not an unhandled rejection; then run `npm test` once in full and record its exit code. Mocking
  `@/services/export` in 21 unrelated test files is not the intended fix.
- **Files the fix may touch.** `apps/desktop/src/features/workspace/PhotoTile.tsx` (and, only if needed,
  `apps/desktop/src/services/export.ts`).

## Notes written to backlog
1. A session's source is inferred from its photos' develop views (no read carries `development_source`): a native
   session with no photos, or with all photos pinned, offers "Develop this session natively" (confirming is a no-op).
   Add the column to the session row read; it also allows the "Native" hint on rows.
2. The tile's `capture_one_needed` is inferred from the session's failed export/publish run and held only in the open
   workspace's memory; it is lost on reload and flags every Capture One photo of that session. A per-photo render
   error in the photo or develop read would be exact.
3. The Development and readiness cards sit after the Capture One page's form, i.e. under its sticky Save footer; the
   owner may find them only by scrolling past "Save settings". Owner try-out judges.
4. Carried, still open (NE15's plan did not take them up): NE11 notes 1–3 (`ComposeMode.tsx:312` still passes
   `looks={[]}`; `LookPreview` can say "Developing the reference photo…" forever; colour-balance hue lost at amount 0),
   NE14 r1 notes 1–3/r2 note, NE13 note 2. → next corrections pass / NE18.

## Lessons for the plans
- The screen gate should require one full `npm test` **exit code** at the end, after the last edit (a partial re-run
  of only the files that failed first cannot see a new failure elsewhere).

## Probe declaration
No file was edited by this review besides the review artifacts (this handoff, the plan's Tracker line and Review log,
the backlog). No production or test file touched; no state changed.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
