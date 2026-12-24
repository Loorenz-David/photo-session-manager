---
phase: DS13_sequence_on_mac
title: New session on the Mac goes on into Properties and Dimensions; Open session; Dimensions to take on the session's header
difficulty: normal
projection: no
implementer: opus
depends_on: [DS12_session_sequence]
---
# DS13 — The sequence on the Mac (book `10I` rules 17, 18, 21; MC-MT15, MC-MT19, MC-MT20)

**Tracker:** NOT_STARTED

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of `plans/DS12_session_sequence.md` reads APPROVED.)

## Goal
Picking or creating an item in New session opens the session with the measuring popup on the page that has something to fill.
**Open session** waits for what the set and the drawings need, and names it.
**Not here:** the phone (DS14); any rule (DS12 decides, the screen shows); the search and the Manager group.

## Read first
`flow.md` §4 · `master_plan_sheet.md` §4.5 · book `10I` rules 17–22, MC-MT15, MC-MT18 (`steps_changed`), MC-MT19, MC-MT20 ·
`apps/desktop/src/features/sessions/{NewSessionDialog.tsx, SessionProperties.tsx}`,
`apps/desktop/src/features/measuring/{MeasuringHost.tsx, MeasuringPopup.tsx, PropertiesStep.tsx, DimensionsStep.tsx,
StepCard.tsx, TapeButton.tsx}`, `apps/desktop/src/lib/measuring/words.ts`,
`apps/desktop/src/features/workspace/{PhotoPanel.tsx, WorkspacePage.tsx}`,
`apps/desktop/src/features/sessions/__tests__/{cr9_new_session_properties.test.tsx, cr22_open_and_start.test.tsx}`.

## Files expected to change
`apps/desktop/src/features/sessions/NewSessionDialog.tsx`, `apps/desktop/src/features/measuring/{MeasuringPopup.tsx,
PropertiesStep.tsx, DimensionsStep.tsx, StepCard.tsx, measuring.css}`, `apps/desktop/src/lib/measuring/words.ts`,
`apps/desktop/src/features/workspace/DimensionsToTake.tsx` (new), `apps/desktop/src/features/workspace/{PhotoPanel.tsx,
workspace.css}`, `apps/desktop/src/features/sessions/SessionProperties.tsx` (goes if nothing else uses it), tests
`apps/desktop/src/features/measuring/__tests__/ds13_sequence.test.tsx` and
`apps/desktop/src/features/workspace/__tests__/ds13_dimensions_to_take.test.tsx` (new), the two older session tests above,
`docs/guide/{01_product.md, 02_architecture.md, 04_change_impact.md}`.

## Core mechanisms (the only functions that may have unit tests)
None.

## Tasks (in order)
1. New session: after the session exists, one `session_sequence_begin`; the window closes; the session opens with the popup on the
   answered page, or without it. The window's own property fields go.
2. The popup: last button **Open session** or **Done** by the run's origin; disabled with "Still needed: <names>"; required marks;
   the notice "The list changed — press again".
3. × closes and the session is open.
4. **Dimensions to take** on the session's header while the list is not empty; it starts the sequence on Dimensions. Guide.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| DS13·C1(a) | New session (DOM), mocked services | pick an item whose sequence answers `properties`; create a new item | one `session_sequence_begin` with `new_session` each; the popup on Properties over the open session; no property fields in the window | MC-MT15, M-MT12 |
| DS13·C1(b) | same | the answer is `dimensions`; the answer is `session` | the popup on Dimensions; no popup, the session open | MC-MT15 |
| DS13·C2 | same | the sequence call fails | the session opens; the error is shown; no second session is created | MC-MT15 |
| DS13·C3 | the popup (DOM) | a `new_session` run blocking Depth; Depth arrives; a `tool` run with the same values | Open session disabled, "Still needed: Depth"; enabled; **Done**, enabled | MC-MT19, M-MT10 |
| DS13·C4 | same | × on each page; Open session refused `values_missing` by the service | the popup closes and the session stays open; the popup stays, with the names from the refusal | MC-MT19, M-MT10 |
| DS13·C5 | same | Properties with nothing left to measure; a required optional-by-guide step; the notice `steps_changed` | its last button is Open session; the step is marked required; "The list changed — press again" | MC-MT15, MC-MT18, MC-MT19, M-MT12 |
| DS13·C6 | the session's header (DOM) | `dimensions_to_take` with Depth, then empty; press it | shown, then gone; one `session_sequence_begin` with `dimensions_to_take`, the popup on Dimensions | MC-MT20, M-MT10 |
| DS13·C7 | other ways in | open an existing session from the list; move photos to an item; the tape button | no sequence starts for the first two; the tape button opens measuring as today | MC-MT15 |

## Delegated choices
- The look and place of "Dimensions to take" on the header (the nearest existing status pill), and whether its tooltip names the
  missing ones.

## Manual try-out (5 minutes; dev app)
1. **New session**, pick a sideboard without measurements: the popup asks for what is missing, width first.
2. Try to leave with Depth empty: Open session is grey and says "Still needed: Depth".
3. Press ×: the session is open and shows **Dimensions to take**. Press it, type the depth, press Open session: it is gone.
4. Start New session again for the same item: it opens at once.

## Guide files
`01_product.md` (starting a session), `02_architecture.md`, `04_change_impact.md` (the row "The New session dialog").

## Notes
- **Re-derivations expected:** `cr9_new_session_properties` and `cr22_open_and_start` (the window no longer asks the fields).
- Words of the book: "Open session", "Still needed: <names>", "Dimensions to take", "The list changed — press again".

## Review log
