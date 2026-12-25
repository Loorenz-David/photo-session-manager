---
phase: DS10_illustrator_screens
title: The drawings' screens: what a waiting card says and where it leads, Redo published drawings with its list, Exported shape gone
difficulty: normal
projection: no
implementer: opus
depends_on: [DS2_drawn_at_settings, DS8_sheet_in_the_app, DS9_publish_and_redo]
---
# DS10 — The illustrator's screens (book `08D` §32 points 1, 3, 4, 12; MC-DI11, MC-DI12)

**Tracker:** IMPLEMENTED | 2026-12-25 | opus | the waiting sentences with the link to the view (in its set), Redo published drawings with its list, Exported shape gone; UI only; 14 new tests; gate in the handoff.

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker lines of `plans/DS2_drawn_at_settings.md`, `plans/DS8_sheet_in_the_app.md` and `plans/DS9_publish_and_redo.md` read APPROVED.)

## Goal
The owner reads on each card why a drawing waits and gets to the place that fixes it. Settings › Illustrator has Redo
published drawings and no longer has Exported shape.
**Not here:** any rule about states or sending (DS6, DS9 decide; the screen shows); Place points (unchanged, DS8).

## Read first
`flow.md` §4 · `master_plan_sheet.md` §4.5 · book `08D` MC-DI11, MC-DI12, §25, §29, §32 · book `08E` (kit) ·
`apps/desktop/src/features/workspace/{DimensionCard.tsx, DimensionStage.tsx, DimensionsStrip.tsx, drawingWords.ts,
illustrationsCache.ts}`, `apps/desktop/src/features/form/ReviewDrawings.tsx`,
`apps/desktop/src/features/settings/IllustratorSection.tsx`, `apps/desktop/src/features/settings/dimensions/useDimensionsNav.ts`,
`apps/desktop/src/services/illustrations.ts`.

## Files expected to change
`apps/desktop/src/features/workspace/{DimensionCard.tsx, DimensionStage.tsx, DimensionsStrip.tsx, drawingWords.ts,
workspace.css}`, `apps/desktop/src/features/form/ReviewDrawings.tsx`,
`apps/desktop/src/features/settings/IllustratorSection.tsx`, `apps/desktop/src/features/settings/RedoPublished.tsx` (new),
`apps/desktop/src/features/settings/dimensions/useDimensionsNav.ts`, tests
`apps/desktop/src/features/workspace/__tests__/ds10_waiting_cards.test.tsx` (new),
`apps/desktop/src/features/settings/__tests__/ds10_redo.test.tsx` (new),
`apps/desktop/src/features/settings/__tests__/cr35_exported_shape.test.tsx` (goes),
`apps/desktop/src/features/workspace/__tests__/cr35_frame_shown.test.tsx`, `docs/guide/{01_product.md, 02_architecture.md}`.

## Core mechanisms (the only functions that may have unit tests)
None.

## Tasks (in order)
1. Card and large view: the three waiting sentences; for "Set up this view in Settings › Views" a link to that type and view.
   Actions that would be refused are not offered.
2. The strip and the review form count a waiting view as waiting: neither failed nor needs check.
3. Remove Exported shape from the section.
4. Redo published drawings: the button, progress, the closing sentence, the list with a way to open each session.
5. Guide.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| DS10·C1 | `DimensionCard` (DOM), one test per state | `not_set_up`, `waiting`, `waiting_values`, and the too-many-lines reason | the sentences "Set up this view in Settings › Views", "Waiting for shot 2", "Waiting for measurements: Depth", "Too many lines to fit the sheet"; no Draw, Redraw or Approve | MC-DI12, MC-DI10 |
| DS10·C2 | card → Settings (DOM) | press the link on a set session's view | Settings › Views opens on that item type and view, in the set in use when the view is the set's own | §32 3 |
| DS10·C3 | `DimensionsStrip`, `ReviewDrawings` (DOM) | one ready, one waiting for values, one needs check | the badge counts the needs-check one only; the waiting one shows its sentence | §32 4, §29 |
| DS10·C4 | Settings › Illustrator (DOM) | the section with a stored `export.shape` | no Exported shape; saving another setting sends no `export` | §32 1 |
| DS10·C5 | `RedoPublished` (DOM), mocked service | press Redo; the status changes; it ends with 3 redone, 1 needing attention | one call; the button is disabled and shows "2 of 4"; then "3 redone, 1 need attention" | MC-DI11 |
| DS10·C6 | same | the list | one row per session with its title and what it needs; pressing it opens the session | MC-DI11 |
| DS10·C7 | card and large view (DOM) | a delivered sheet | shown whole and square, never cropped, on the present background | §32 1 |

## Delegated choices
- The explanation line under Redo (say that nothing is sent until the next publish).

## Manual try-out (5 minutes; dev app)
1. Open a session whose view is not confirmed: the card says so. Press the link, confirm, go back: the drawing is ready.
2. Clear the depth: the card says "Waiting for measurements: Depth". Type it again.
3. Settings › Illustrator: Exported shape is gone. Press **Redo published drawings** and read the result.
4. Open a session from the list and see "changed after publishing".

## Guide files
`01_product.md` (the drawings as the shop gets them), `02_architecture.md`.

## Notes
- The closing sentence is the book's: "<n> redone, <m> need attention".
- `cr35_exported_shape.test.tsx` is removed because the setting is (§32 point 1): declare it.

## Review log

- **2026-12-25, implement r1 (opus).** Built tasks 1–5; no Rust and no bindings changed. The large view, the badge and the AI
  review needed little: DS6 already kept waiting views out of the counts, so C3 proves it. Judgment calls: the set is found by
  the view's id, not by a new field on the session; "Use another shot" is not offered on a view without a size (the Mac refuses it);
  the button says "Looking…" until the Mac has counted; a session opens by the ordinary address, not as a visit. Outside the
  file list: `useDimensionStage.ts` (hands the card its link), `SettingsPage.tsx` (starts on the asked view),
  `04_change_impact.md`, `backlog.md`, and `export` taken out of two older test fixtures. `cr35_exported_shape.test.tsx` removed (§32
  point 1). Details in `handoff_DS10_illustrator_screens_implement_r1.md`.
