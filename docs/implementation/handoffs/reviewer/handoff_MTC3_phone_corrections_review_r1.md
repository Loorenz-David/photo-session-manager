---
plan: MTC3_phone_corrections
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-12
actor: opus
---
# MTC3_phone_corrections — review r1

**Verdict: APPROVED_WITH_NOTES.** No B1–B4 finding. There are 8 notes in `docs/implementation/backlog_tape/MTC3_phone_corrections.md`
(the plan names this file as the reviewer-notes home).

## Gate
- The plan's Tracker read `IMPLEMENTED`.
- Checkpoint `c6e36a98` is in `git log`. It is the only checkpoint, since the plan has one unit.

## Verified correct
- **Perimeter.** `git show --stat c6e36a98` lists exactly the handoff's declared 26 paths. Some of them are outside
  U1's Files list, and each is declared and minimal:
  - `TapeDrawer.tsx`: a `children` slot.
  - `CountQuestion.tsx` and `TapeMenu.tsx`: one call each, routed into `runLaneAction`.
  - `readGuard.ts`, with `cr30_read_guard.test.ts` following its literal lists.
  - `master_plan_tape.md` §4.14.
  - `mt4_dimensions.test.tsx`: c6a/c6b tested the routes MTC1 retired, and c6c now expects the C5 mark.
- **Checks (reviewer run, tree = `c6e36a98` + runner docs):**
  - The unit commands, widened to `src/lib/query`, gave 70 files and 593 tests, all passed.
  - `npm run typecheck` is clean.
  - No Rust changed, so the screens closing gate applies. The implementer's `npm run build` / `npm test` stamp (326
    files, 2298 tests) stands.
  - The repo has no ESLint config, so there is no lint step.
- **C1(a)** (`mtc3_c1a_…`, phone page against the fake Mac, POST held). Blur sends exactly one `/measuring/type`
  `{run_id, step 0, text "120"}` with an `X-PSM-Request` id. The row shows "120 cm" and the card moves to Depth
  before any answer. If blur did not send, the post list would be empty and the test fails.
- **C1(b).** `PhoneDimensions.choose` calls the card's `flushRef` before the lane's choose. The test's `.click()`
  fires no blur, so the only way `/type` can come before `/choose` is the flush. The reviewer also ran a scratch
  variation with the real browser's order, blur then click. It gave type → choose, one `/type`, and Height as the
  card. The scratch file was deleted and `git status` is clean.
- **C1(c).** `typedNumber` was read against Rust `typed_number` + `canonical_decimal`. They agree on:
  - commas (all of them replaced in Rust, versus the first one in TS, where any second separator fails both);
  - "-0" and a leading "-";
  - "1." and ".5";
  - ASCII-only digits.

  An invalid text flashes `INVALID_NUMBER`, keeps the text and posts nothing (Assumption 4). A row tap with an invalid
  text does not choose (Assumption 5), which matches the plan's "keeps the text".
- **C2.** OK sends the shown number even when unchanged. `sent` stops a blur + OK pair from sending twice. The suite
  test asks with an already-known count (N7). The reviewer ran the realistic cases as scratch variations with the POST
  held, and both passed:
  - an unknown count prefilled 2 from two stored entries: the card moves on at once;
  - an empty list with 3 typed: "Extensions 1" at once, with rows 2 and 3.

  The return visit asks nothing, because `chosen()` enters `ready` when `count` is known (MTC1 keeps the answer per
  step).
- **C3(a)/(b)/(c).**
  - `useRunLane` adds and never awaits. It folds `predictRun` over the kept snapshot.
  - An answered entry leaves at its answer's `rev`. A `type` stays one snapshot longer, which covers MC-MT7's 0.5 s
    review so the card does not step back.
  - A refusal runs `dropWithDependants`. The phone then shows `refusalText` (or the card's `INVALID_NUMBER`) and reads
    `/measuring` again. C3(b) asserts the stored card, the "not measured" row, the toast text and one more read.
  - The Mac's popup registers the same subject (`measuring:<run_id>`). Its `TypeField`, `CountQuestion`, `TapeMenu`
    Start over and Done go through `runLaneAction`. Properties has no lane and falls back to `runAction`.
  - With a serial lane, C3(a)'s second call would never be made, so the test bites on that design.
- **`predictRun` against MC-MT7 and MC-MT8, read rule by rule:**
  - next-empty is forward only: the list's own later missing entries first, then later available steps;
  - choosing past the first missing entry chooses the first missing one;
  - a write appends or replaces with no gap, and entries beyond the count are kept;
  - a count of 0, or a list already full, moves to next-empty; otherwise the run stands on the first missing entry;
  - Start over clears values and answered counts, keeps a count *field* (a property, §Corrections 8), and is refused
    when nothing is measured.
- **C4** (`mtc3_c4_…`). There is one `/measuring/drawings` read across four moves, and both files are preloaded.
  - V1 stays, with its own line, until V2 fires `load`.
  - The transform equals `zoomTransform(zoomToLine(line, drawing size, 358))`, the shared MTC2 rule. The line ends are
    mapped through `letterbox` / `inFrame`.
  - A step without a line, and Done, show the first view with `WHOLE` and no highlight.
  - A view without a drawing shows `NO_DRAWING` and its name.
- **C5.** Only the non-current available row with `measured = false` shows `.pm-row-missing` (the list is asserted
  exactly).
- **C6.** The confirm sheet shows `START_OVER_QUESTION`. With the POST held, there is one `/start_over` with an id, the
  card is Width "— cm", and the rows say "Not measured". The entry is disabled when nothing has a value.
- **Hard constraints H1–H8.** No integration call. RAW files untouched. No pixel work beyond drawing SVG over an image.
  Phone actions carry request ids (H4). The TS run rules only predict, and `MeasuringService` stays the authority, so
  business logic is not moved into the UI (H8). No secrets, no live services in tests.
- **Assumptions 1–9: none contradicts 10I.**
  - Assumption 1 (concurrent sends) is what C3(a)'s "exactly one call each while the POST never resolves" requires.
  - Assumptions 2, 3 and 9 cover what is predicted. §Corrections 7 lists choose, type and count, and those are all
    predicted.
  - All nine are told to the owner in the narrative.
- **Guide.** `04_change_impact.md` and `05_working.md` have the measuring-lane entries.

## Findings
None blocking (B1–B4).

The handoff's Deviation 1 is judged a note (N1): the Mac's commands carry no request id although row C3(c) says "with a
request id". The plan also says "Request ids as today" and rules out backend changes, and the Mac's measuring commands
take no id today. The Mac never resends, so no user or integration can see the difference. That makes it a
plan-internal contradiction, not B1. The C3(c) test still observes the row's user-visible outcome (shown at once, one
call each).

## Notes written to backlog
`docs/implementation/backlog_tape/MTC3_phone_corrections.md`:
- **N1:** the Mac lane has no request id (plan contradiction; destination: orchestrator, a later `instant::act_on`
  tidy-up).
- **N2:** concurrent phone requests can reach the Mac out of order. A type on the last step plus an immediate row tap
  can end at Done instead of the tapped row, and the value is still saved.
- **N3:** the phone's frame is blank in MTC2 N3's three cases (loading, failed read, no view with a drawing).
- **N4:** rules written twice: `anyMeasured`, `drawingTarget` / `targetOf`, and `sendRunAction` on each screen. The old
  `zoomTo` is left over.
- **N5:** the Mac's Start over entry and Back in the popup header read the stored run, not the prediction.
- **N6:** the "cr30 stays green unchanged" rule cannot be kept. There are 4 declared out-of-list files.
- **N7:** the C2 fixture asks with a known count. The realistic case was verified by scratch variation.
- **N8:** a fresh run marks every row "Not measured" (MTC2 N2 carried over).

## Lessons for the plans
- A row on the Mac should not require a request id while the same plan rules out the backend change that would carry
  it. Either allow the deviation or drop the clause.
- A plan that retires or adds a phone export should name `lib/query/readGuard.ts` and
  `lib/query/__tests__/cr30_read_guard.test.ts` in its Files. The test's literal lists make "unchanged" impossible.
- Test fixtures for `asking_count` should use an unknown count (`count: null`). A known count does not ask in
  production.

## Write perimeter (this session)
- `docs/implementation/plans/MTC3_phone_corrections.md` (Tracker line; Review log entry appended)
- `docs/implementation/narratives/MTC3_phone_corrections.md` (rewritten)
- `docs/implementation/backlog_tape/MTC3_phone_corrections.md` (new)
- this handoff

Scratch test `apps/desktop/src/phone/__tests__/zz_review_scratch.test.tsx`: created, run and deleted, so it is not in the
tree. No production file was touched. No database or state side effects. Nothing committed (the runner commits).

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
