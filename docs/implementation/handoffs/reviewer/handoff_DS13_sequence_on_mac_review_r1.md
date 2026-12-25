---
plan: DS13_sequence_on_mac
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-25
actor: Claude Opus 5.5 (pipeline-reviewer)
---

# DS13_sequence_on_mac review r1

**Gate:** passed. The tracker read IMPLEMENTED, and checkpoint `03ef3b0b` is in `git log`.

## Verified correct

- **Perimeter.** `git show --stat 03ef3b0b` lists exactly the 20 paths the handoff declares. That includes the declared deviation
  `features/measuring/runAction.ts` and the deletion of `SessionProperties.tsx`. The checkpoint changes no Rust, bindings or
  archgraph state.
- **Checks.** I ran these myself:
  - `npm run typecheck`: exit 0.
  - `npx vitest run src/features/measuring src/features/sessions src/features/workspace src/lib/measuring`: 90 files, 546/546
    passed.
  - I did not run cargo because no Rust changed. The implementer's closing-gate stamp stands: build, clippy, fmt, typecheck and the
    full `npm test` (2,714) are green. The only Rust failures are in the known camera modules, which pass alone (158/158).
- **C1(a), C1(b).** Every path calls `NewSessionDialog.proceed` once after `createSession`: Mac item, shop adoption, Manager hit and
  new item. It calls `sessionSequenceBegin(id, 'new_session')`, keeps the snapshot (`measuringChanged`) and then calls `onOpened`.
  The property step is gone, and so are the rule-key and form reads.
  - Tests: one call with `new_session`; the popup's Properties heading or Dimensions count; no popup on `session`; the window closed;
    no "Properties for the shots"; `getForm` not called.
- **C2.** A failed sequence call is a toast with the backend's text, and the session still opens. `createSession` is called exactly
  once. The test asserts all three.
- **C3.** `DimensionsStep` disables the last button only when `origin === 'new_session'` and `blocking` is not empty. The note is
  `stillNeeded(blocking)`.
  - `RunView.blocking` holds **labels**, not keys (`blocking_labels`, `crates/core/src/services/measuring.rs`), so the note shows
    names.
  - The test walks blocked → enabled → a tool run with the same values shows Done, enabled.
- **C4.**
  - × calls `measuringClose` on both pages, and the test asserts the popup is gone after each.
  - A `values_missing` refusal is read from `data.labels`. The backend joins the labels with ", " (`crates/core/src/error.rs` 291).
    The names stay keyed to the refusal's revision. The test asserts the popup stays, the status reads "Still needed: Depth", and no
    toast appears.
- **C5.**
  - Properties shows Open session when the run is `new_session`, `empty_count` is 0 and nothing blocks. That matches MC-MT15: with no
    guide, the last button of Properties is Open session.
  - `Required` is drawn from `StepView.required` on the row (first entry of a list) and on the card. The test checks both places and
    checks that an unrequired step has no mark.
  - The `steps_changed` notice text is shown as the Mac sends it.
- **C6.** `DimensionsToTake` follows the kept `sessionView` (`enabled: false`), renders nothing on `[]`, and begins the sequence with
  `dimensions_to_take`. The test sets the kept view to Depth, then empty, then Depth again; it presses the button and sees one call
  and the popup on Dimensions with Open session disabled.
- **C7.** Opening a session from the list and Move to session make no sequence or `measuringOpen` call. The tape button calls
  `measuringOpen` and shows Continue to measure.
- **Tests and over-engineering.** All of the above are DOM-boundary tests with services mocked at the boundary. None asserts
  internal call counts or private helpers, and each would fail on a wrong outcome.
- **Assumptions.** None contradicts 10I.
  - I checked assumption 5 in the backend. `session_actions::read_shop_first` refreshes a linked item synchronously when its type has
    rule keys, a guide or no type, and otherwise in a background thread. `item_pick::read_values` is best effort and never errors,
    which matches MC-MT15 (2): on failure, the stored values count.
- **H1–H8.** The change is UI-only, so nothing is written externally (H1). The service is the gate for Open session (MC-MT19); the
  disabled button only pictures it (H8). H2–H7 are not touched.
- **Guide.** `01_product.md`, `02_architecture.md` and `04_change_impact.md` were updated in the same change.

## Findings

None blocking (B1–B4).

## Notes written to backlog

Under "DS13_sequence_on_mac reviewer r1" in `docs/implementation/backlog.md`:
1. "Dimensions to take" is only in the photo panel's header. It is not on screen while the panel is folded into the strip or while
   composing.
2. DS12 note (3) is still open: `dimensions_to_take` is optional in TypeScript, and a missing value hides the reminder silently.
3. On Dimensions at Done, a fresh notice replaces "Still needed: …" until it fades. The button stays grey meanwhile.
4. The button disappearing after a value lands relies on DS12's kept-view rebuild. Nobody has watched it in the live app yet; the
   narrative's try-out step 4 does that.
5. `runAction.ts` was changed outside the plan's file list (declared, small).

**Carry-forward:** notes 1 and 4 go to the owner's try-out and DS14 (the phone shows the same reminder). Note 2 goes to the next
phase that touches the session-view DTO. Notes 3 and 5 are informational.

**Mutation-probe declaration:** none. Per flow.md §4, I edited no production file.

**Write perimeter:**
- `docs/implementation/plans/DS13_sequence_on_mac.md` (Tracker line, Review log entry)
- `docs/implementation/backlog.md` (appended)
- `docs/implementation/narratives/DS13_sequence_on_mac.md` (new)
- this handoff

## Lessons for the plans

- "The session's header" was left to the implementer through the plan's file list (PhotoPanel). A plan for a reminder that must always
  be visible should name the layout states it has to survive: folded strip, composing.

## ⚠ OWNER DECISIONS REQUIRED (0)

None.
