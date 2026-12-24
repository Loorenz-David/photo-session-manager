---
phase: DS2_drawn_at_settings
title: Settings › Views: each view's Drawn at, suggested, confirmed with one press, changed per set, undoable
difficulty: normal
projection: no
implementer: opus
depends_on: [DS1_drawn_at]
---
# DS2 — Drawn at in Settings (book `08D` §32B points 1, 2, 7; book `08E` for the kit)

**Tracker:** APPROVED | 2026-12-24 | opus | review r1 APPROVED_WITH_NOTES: perimeter = the 14 declared paths (`27a5fd30`); settings UI 84 files / 502 tests, typecheck, fmt, clippy green (reviewer run); all 8 rows have a boundary test that fails on a wrong outcome; assumptions within §32B; H1–H8 hold; 3 backlog notes.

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
- **2026-12-24 implement r1 (Claude Opus, `pipeline-implementer`).** Built `DrawnAtRow.tsx` under the view's header
  (each side a kit `Menu`: "One measurement" or "A sum" with "+ <name>" members; not sizable → suggestion pre-filled,
  "Confirm this view's size", **Confirm**; sizable → each choice saves; in a set "Same as the Original" / "Changed in
  this set" + "Use the Original's size"), `GuideCommands.drawnAtSet` and the `ViewsChange` `drawn_at` inverse in
  `guideUndo.ts`, the drawer's "Size to confirm" mark in `useDimensionsNav.ts`, words in `words.ts`, an opt-in pretend
  Mac for Drawn at in `va3b_fixture.tsx` (`installDrawnAt`; default answer `[]`, so older pages show no row), guide rows.
  Assumptions: the list mark is text added to the row's sub line ("Shot 2 · Side · Size to confirm"), because the kit's
  rich row has no mark slot and the kit is outside the perimeter; "exported" for the mark is read in TypeScript as "on a
  shot and not a detail" (the drawn-at read has no such field); a detail view shows the same row and sentence; a view
  whose stored Drawn at names a measurement the guide lacks (PC-3) shows the suggestion and Confirm. No Rust change; no
  older test changed its expected outcome. Handoff: `handoffs/implementer/handoff_DS2_drawn_at_settings_implement_r1.md`.
- **2026-12-24 review r1 (Claude Opus, `pipeline-reviewer`): APPROVED_WITH_NOTES.** Perimeter: `git show --stat 27a5fd30`
  = the 14 declared paths. Checks (reviewer): `npx vitest run src/features/settings` 84 files / 502 passed, `npm run
  typecheck` 0, `cargo fmt --all -- --check` 0, `cargo clippy --workspace --all-targets -- -D warnings` 0; no Rust changed,
  so the implementer's full-suite stamp stands (known camera/`ucn_settings_log` failures passed alone).
  Verified correct: `DrawnAtRow` starts from the stored Drawn at only when `sizable` (PC-3), else the suggestion; choices
  before Confirm are local state, nothing saved (C1(a), C3 assert zero calls); Confirm sends both sides once (C1(b));
  on a confirmed view a "+ <name>" choice saves `["width","extensions"]` once and reads "Width + Extensions" (C2); in a set
  `follows_original` drives "Same as the Original" / "Changed in this set" + "Use the Original's size" → set command with
  `null`, the Original never written (C4); `inverseOfViews` `drawn_at` restores `before`'s Drawn at (none → `null`), and in
  a set a view that followed is cleared again rather than given the Original's sides as its own (`followed` read fresh in
  the change's turn) (C5: three unit tests + two page tests through ⌘Z); the drawer marks only a non-detail view on a shot
  that is not sizable, and the test's detail view is unconfirmed so it discriminates (C6); C7 compares line rows and stored
  lines and asserts no line command. Every guide/set answer invalidates every `drawnAt` key, so the drawer follows.
  Assumptions 1–7 read against §32B: none contradicts. Notes (backlog): exported decided in TS (add `exported` to the
  read); "Confirm this view's size" also on views never refused; the fixture clears the set mark the real Mac keeps.
