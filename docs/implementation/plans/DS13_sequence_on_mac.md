---
phase: DS13_sequence_on_mac
title: New session on the Mac goes on into Properties and Dimensions; Open session; Dimensions to take on the session's header
difficulty: normal
projection: no
implementer: opus
depends_on: [DS12_session_sequence]
---
# DS13 — The sequence on the Mac (book `10I` rules 17, 18, 21; MC-MT15, MC-MT19, MC-MT20)

**Tracker:** APPROVED | 2026-12-25 | opus | review r1 APPROVED_WITH_NOTES: perimeter = the 20 declared paths (`03ef3b0b`); typecheck green, measuring/sessions/workspace/lib-measuring UI tests 546/546 (reviewer run), implementer's full-suite stamp stands (no Rust changed); all 8 rows have a DOM-boundary test that fails on a wrong outcome; H1–H8 hold; 5 backlog notes; handoff `handoff_DS13_sequence_on_mac_review_r1.md`.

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

### 2026-12-25 — implement r1 (Claude Opus 5.5)
- **Built.** `NewSessionDialog` calls `sessionSequenceBegin(session, 'new_session')` once after `createSession` on every path,
  keeps the snapshot and opens the session (a failed call is a toast, the session still opens); its property step and
  `SessionProperties.tsx` are gone, and it reads no rule keys, form or shop. The popup's last button is `lastButton(origin)`
  (Open session / Done), disabled on a `new_session` run while `blocking` is not empty with "Still needed: <names>"; a
  `values_missing` refusal keeps the popup with the refusal's names. Properties ends in Open session on a `new_session` run
  with nothing empty and nothing blocking. Rows and the card show "Required" for `StepView.required`. New
  `DimensionsToTake.tsx` in the photo panel's header follows the kept session view and starts the sequence on Dimensions.
- **Assumptions.** "The session's header" = the photo panel header (the plan's file list), as a `pill pill-action` with the
  names in its tooltip; tool runs keep "Continue to measure" on Properties; a refusal's names show until the next snapshot;
  the window no longer calls `refreshItem` (the sequence reads the shop, MC-MT15 (2)).
- **Deviations.** `features/measuring/runAction.ts` gained `refusedNames` (outside the listed files). Backlog note DS12 (3)
  (make `dimensions_to_take` required in TypeScript) not done: it needs a Rust DTO change outside this phase; a missing
  value is read as empty.
- **Re-derivations.** `cr9_new_session_properties` (all six) and `cr22_open_and_start` C11(b), C11(c): old and new outcomes
  in the handoff.


### 2026-12-25 — review r1 (Claude Opus 5.5) — APPROVED_WITH_NOTES
- **Gate.** Tracker IMPLEMENTED; checkpoint `03ef3b0b` in `git log`. `git show --stat` = the 20 paths the handoff declares
  (the `runAction.ts` deviation is declared). No Rust, bindings or archgraph change.
- **Checks (Review mode default).** `npm run typecheck` exit 0; `vitest run src/features/{measuring,sessions,workspace}
  src/lib/measuring` 90 files / 546 tests passed. No cargo run: no Rust file changed, the implementer's closing-gate stamp stands
  (camera modules known, 158/158 alone).
- **Verified correct, by row.** C1(a)/(b): `NewSessionDialog.proceed` calls `sessionSequenceBegin(id,'new_session')` once on every
  path (Mac item, shop adoption, Manager hit, new item), keeps the snapshot (`measuringChanged`) then `onOpened`; property step and
  `SessionProperties.tsx` gone; tests assert the one call, the popup page (Properties heading / "0 of 1 measured"), no popup on
  `session`, the window closed. C2: the catch toasts and still opens; `createSession` once. C3: `DimensionsStep` disables the last
  button only for `origin === 'new_session'` with `blocking` non-empty, note `stillNeeded(blocking)`; `RunView.blocking` carries
  **labels** (`blocking_labels`, services/measuring.rs), so the note reads names; test walks blocked → enabled → tool/Done. C4: ×
  calls `measuringClose` on both pages; a `values_missing` refusal reads `data.labels` (`error.rs` joins with ", "), keeps the popup
  keyed to the refusal's rev; test asserts popup stays, status text, no toast. C5: Properties shows Open session only on a
  `new_session` run with `empty_count 0` and no blocking (MC-MT15 "no guide → Open session"); `Required` on row (first entry of a list)
  and card from `StepView.required`; the `steps_changed` notice text is the Mac's. C6: `DimensionsToTake` follows the kept
  `sessionView` (no read of its own), hides on `[]`, begins with `dimensions_to_take`; test drives the kept view and checks the
  popup on Dimensions. C7: list open, Move to session and the tape button start no sequence; tape keeps Continue to measure.
- **Assumptions.** None contradicts 10I. #5 checked in the backend: `read_shop_first` refreshes a linked item synchronously when the
  type has rule keys, a guide or no type, else in a background thread, best effort (`item_pick::read_values` never errors).
- **H1–H8.** UI-only; nothing written to the shop; the service is the gate (MC-MT19), the screen only pictures it (H8).
- **Notes → backlog (5):** header placement hidden when the panel is folded/composing; `dimensions_to_take` still optional in TS;
  a notice briefly replaces "Still needed"; disappearance relies on DS12's kept-view rebuild (unwatched live); `runAction.ts` outside
  the list.
