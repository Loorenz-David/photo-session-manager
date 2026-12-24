---
phase: DS2_drawn_at_settings
title: Settings › Views: each view's Drawn at, suggested, confirmed with one press, changed per set, undoable
difficulty: normal
projection: no
implementer: opus
depends_on: [DS1_drawn_at]
---
# DS2 — Drawn at in Settings (book `08D` §32B points 1, 2, 7; book `08E` for the kit)

**Tracker:** NOT_STARTED

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of `plans/DS1_drawn_at.md` reads APPROVED.)

## Goal
On a view's page the owner sees **Drawn at: [horizontal] × [vertical]**, already filled in with the suggestion, and
confirms it with one press. A view that still needs this is easy to find.
**Not here:** drawing the fields as lines (never, §32B 1); a "Spans the whole piece" switch (withdrawn); the drawings'
cards (DS10).

## Read first
`flow.md` §4 · `master_plan_sheet.md` §4.5, §5 (PC-3, PC-4) · `master_plan_settings.md` §4.1, §5 (UD: undo) · book `08D`
§32B · book `08E` (the view page) · `apps/desktop/src/features/settings/dimensions/{ViewsPage.tsx, guideUndo.ts,
words.ts, useDimensionsNav.ts, MeasurementsPage.tsx}`, `apps/desktop/src/services/dimensionGuide.ts`,
`apps/desktop/src/components/settings-kit/`.

## Files expected to change
`apps/desktop/src/features/settings/dimensions/DrawnAtRow.tsx` (new),
`apps/desktop/src/features/settings/dimensions/{ViewsPage.tsx, guideUndo.ts, words.ts, useDimensionsNav.ts}`, tests
`apps/desktop/src/features/settings/__tests__/{ds2_drawn_at.test.tsx, ds2_drawn_at_sets.test.tsx}` (new),
`apps/desktop/src/features/settings/__tests__/{va3b_fixture.tsx, va3b_mocks.ts}`,
`apps/desktop/src/features/settings/dimensions/__tests__/guideUndo.test.ts`, `docs/guide/{02_architecture.md,
04_change_impact.md}`.

## Core mechanisms (the only functions that may have unit tests)
`guideUndo.ts` (the new inverses).

## Tasks (in order)
1. `DrawnAtRow` under the view's header: two sides, each one field or a sum of fields, from the type's measurements.
2. Not confirmed: the sides hold the suggestion, the row says "Confirm this view's size", and **Confirm** saves it. A side
   without a suggestion is empty and Confirm is disabled until it is chosen.
3. Confirmed: a change saves by itself like the rest of the page (no Save button).
4. In a set: "Same as the Original" or the set's own, with the way back to the Original.
5. The view list marks exported views that cannot be sized. A detail view offers the row but is never marked.
6. Undo through `guideUndo.ts`. Guide.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| DS2·C1(a) | view page (DOM), mocked service | a front view, not confirmed, suggestion width × height | "Confirm this view's size", both sides pre-filled, nothing saved yet | §32B 2 |
| DS2·C1(b) | same | press Confirm | one `dimension_guide_view_drawn_at_set` with width and height; the sentence goes when the answer arrives | §32B 2 |
| DS2·C2 | same | make the horizontal side Width + Extensions on a confirmed view | one save with `["width", "extensions"]`; the row reads "Width + Extensions × Height" | §32B 1 |
| DS2·C3 | same | no suggestion for the vertical side | that side is empty, Confirm disabled; choosing Height enables it | §32B 2 |
| DS2·C4 | the page in a set (DOM) | follow the Original; change the vertical side; go back | shown as the Original's; one `dimension_guide_set_view_drawn_at_set` with the new sides and shown as changed; then one with `null` | §32B 1 |
| DS2·C5 | page + undo stack | confirm, then ⌘Z; change, then ⌘Z | back to not confirmed; back to the earlier sides | 08E, UD |
| DS2·C6 | the view list (DOM) | one confirmed, one unconfirmed, one detail view, one view without a shot | only the unconfirmed exported view is marked | §32 3, §32B 5 |
| DS2·C7 | the lines on the view | confirm a size | the view's lines are the same before and after | §32B 1 |

## Delegated choices
- The control for a sum (chips or a menu with several choices), from the Settings kit; the mark in the list.

## Manual try-out (about 3 minutes; the dev app on a copy of the guides, master plan §7)
1. Settings › Dimensions › Views, open a sideboard's front view: Drawn at shows Width × Height with a Confirm button.
2. Press **Confirm**. Do the side view (Depth × Height) and the top view (Width × Depth).
3. Open an extending table's extended view and make the first side Width + Extensions. Confirm.
4. Press ⌘Z: the last change goes back. The drawing's lines never changed.

## Guide files
`02_architecture.md` (Settings › Views), `04_change_impact.md` (the row "A guide command ↔ the undo of Settings pages").

## Notes
- The words "Confirm this view's size" are the book's. "Same as the Original" follows the page's present set words.

## Review log
