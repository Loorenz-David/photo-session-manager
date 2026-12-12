---
phase: MTC3_phone_corrections
title: Corrections after the hardware check, phone — typed values and the count are sent without a Return key, the count's OK, instant taps (one lane per run, Mac and phone), the view's example drawing with the shared zoom, the not-measured mark
difficulty: normal
projection: no
depends_on: [MTC2_mac_corrections]
blocked_on: none
implementer: opus
---
# MTC3 — Corrections after the hardware check, phone (book `10I` §Corrections after the hardware check 1–4, 6, 7; changelog D46)

**Tracker:** APPROVED 2026-12-12 (opus) — review r1 APPROVED_WITH_NOTES: perimeter = the 26 declared paths (`c6e36a98`, 5 declared deviations); unit commands (70 files, 593 tests) and typecheck green (reviewer run); all 10 rows have a boundary test that fails on a wrong outcome; H1–H8 hold; no assumption contradicts 10I; 8 notes in `backlog_tape/MTC3_phone_corrections.md`.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of `plans/MTC2_mac_corrections.md`.) Written by the orchestrator 2026-12-12 (owner D46). The owner's
phone log of 2026-12-12 had 20 `/measuring/choose` calls and **no** `/type` or `/count` call: typed values and counts
never left the phone.

## Goal
On the phone's Fill item properties page (`apps/desktop/src/phone/components/measuring/`, `PropertiesPage.tsx`):
1. **Typed values are sent without Return** (10I §Corrections 6). `PhoneCard.tsx` (~42–59) sends only on Enter, and
   iOS's decimal keypad has no Return key; blur only closes an empty field and choosing another row unmounts the card,
   losing the text. Now: a non-empty typed text is sent when the field loses focus **and** when another row is chosen
   (before the choose), exactly once (no double send when both happen); an invalid number shows the card's notice as
   today and keeps the text.
2. **The count's OK** (10I §Corrections 6). `PhoneCard.tsx` (~108–111): the "How many …?" field gets a visible **OK**
   button beside − / + that sends the number shown, **even when unchanged** (the prefilled 2); blur sends it too. The
   800 ms −/+ debounce stays.
3. **Instant** (10I §Corrections 7; `docs/guide/05_working.md` "How to make an action instant", phone section). Today
   `act` (`PropertiesPage.tsx` ~119–129) awaits each POST before the card moves. Now the run's actions — choose a step,
   a typed value, a count answer, back / Done — go through **one lane per run** (`measuring:<run_id>`, the phone's
   pending fold `lib/instant/pending`, as `phone/predict.ts` does for session actions) folded over the kept snapshot:
   the chosen row becomes the card at the tap; a typed value shows in its row and the run moves to the next empty step
   by the run's own rule (MC-MT7 next-empty, written as a pure function shared with the Mac where one exists, else in
   `lib/measuring/`); a count answer opens the first missing entry. The Mac's answer (the snapshot) replaces the
   prediction; a refusal puts the stored state back and shows its notice (`refusalText`). The Mac popup's own actions
   (`features/measuring/runAction.ts`) use the same lane subject, so a typed value or a row chosen on the Mac is also
   instant. Request ids as today (`requestIds`), so a repeat is answered once.
4. **The drawing** (10I §Corrections 1–3): `PhoneDrawing.tsx` uses MTC1's phone read of the run's drawings (one read
   per run, every view's file preloaded, HTTP-cached by sha) and the **shared** `lib/measuring/zoom.ts` of MTC2 (the
   context box, the letterbox, the 0.6 s glide), with the lines drawn over the image as SVG, the previous image kept
   until the next loads, the first view unzoomed for a step without a line and at Done, the "No drawing for this view
   yet" text — the same rules as the Mac (MTC2 Goal 1–3).
5. **The not-measured mark** on the phone's rows (`PhoneDimensions.tsx`), as the Mac's (MTC2 Goal 4), in the phone's
   styles.
6. **Start over on the phone** (10I §Corrections 8): "Start over…" in the phone page's three-dot drawer on the Dimensions
   page, with the book's confirm (the phone's sheet), calling MTC2's `POST /api/phone/v1/measuring/start_over` through
   the run's lane (the prediction: every row empty, the first step the card); disabled when nothing is measured.

**Not here:** backend changes (a needed one is a declared deviation; then the full gate runs); the Mac drawing (MTC2).

## How to work this plan (flow.md §10, master_plan_tape.md §3)
One runner phase, one unit; run the **Unit test commands**, then a `CHECKPOINT (not approved):` commit.
- **Row ids** `MTC3·C<n>(<row>)`; tests named after their row.
- **Open details:** `10I` §Corrections, §The phone, MC-MT7, MC-MT8, MC-MT11, MC-MT12; `05_working.md` (instant, phone
  reads); then the smallest option; record under **Assumptions**.
- **Test home:** `apps/desktop/src/phone/__tests__/mtc3_*.test.tsx` (helpers `mt4_helpers.ts`);
  `apps/desktop/src/features/measuring/__tests__/mtc3_mac_lane.test.tsx` for the Mac's lane.
- **Reviewer notes** go to `docs/implementation/backlog_tape/MTC3_phone_corrections.md`.
- **Implementer:** `implementer: opus` (owner 2026-12-12: Opus, not Fable).

## U1 — Sending, instant, the drawing, the mark

**Files:** `apps/desktop/src/phone/components/measuring/{PhoneCard.tsx,PhoneDimensions.tsx,PhoneDrawing.tsx,measuring.css}`,
`apps/desktop/src/phone/components/PropertiesPage.tsx`, `apps/desktop/src/phone/{api.ts,query.ts}`,
`apps/desktop/src/lib/measuring/` (the shared next-empty / fold, if new), `apps/desktop/src/features/measuring/{runAction.ts,DimensionsStep.tsx,StepCard.tsx}`
(the Mac's lane only), `docs/guide/{04_change_impact.md,05_working.md}`.

**Criteria**
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MTC3·C1(a) | phone page (rendered, `fetch` mocked) | card on Width; type "120"; blur (no Enter) | one `/measuring/type` with 120 and a request id; the row shows 120 at once | 10I §Corrections 6 |
| MTC3·C1(b) | same | type "80" on Depth; tap the Height row (no blur first) | `/type` 80 is sent before `/choose` Height; 80 kept; Height is the card | same |
| MTC3·C1(c) | same | type "12,5x" → blur | the card's invalid-number notice; the text kept; nothing written | MC-MT12 |
| MTC3·C2 | same | a list step asking "How many extensions?" prefilled 2; tap **OK** | one `/measuring/count` with 2; the first missing entry becomes the card; on a later return to the step no question | 10I §Corrections 6, 4 |
| MTC3·C3(a) | same, the POST never resolves | tap a row; type a value + blur | the card moves at the tap; the value and the next-empty card show at once; exactly one call each | 10I §Corrections 7 |
| MTC3·C3(b) | same | the Mac refuses the typed value (`run_changed`) | the stored snapshot is shown again; the notice shows; the snapshot is read again | 05_working instant §5 |
| MTC3·C3(c) | Mac popup (service mocked, never resolving) | choose a row; type a value | shown at once; one call each with a request id | 10I §Corrections 7 |
| MTC3·C4 | `PhoneDrawing` | run views as MTC2·C1(a); step d1 → d3 (V2 not loaded) → a step without a line → Done | one drawings read; V1 kept until V2 loads; then the first view unzoomed without highlight; the zoom equals `zoom.ts` for the phone's frame | 10I §Corrections 1–3 |
| MTC3·C5 | `PhoneDimensions` | one non-current step `measured = false` | that row alone shows the mark | 10I §Corrections 4 |
| MTC3·C6 | phone page | ⋯ → Start over… → Start over (POST never resolving) | the confirm text; every row empty and step 1 the card at once; one call with a request id; disabled with nothing measured |

**Unit test commands:** `cd apps/desktop && npx vitest run src/phone src/features/measuring src/lib/measuring src/lib/instant` ·
`npm run typecheck`.

## Files expected to change
As U1 **Files**.

## Delegated choices (implementer decides; record under Assumptions)
- Where the shared next-empty prediction lives and its name (registry `master_plan_tape.md` §4 "MTC3").
- The OK button's look (the phone kit's small primary button).

## Manual try-out (owner; the phone paired with the dev app, the real tape)
1. Phone → item drawer → Fill item properties → Continue to measure: the drawing is there at once, zoomed on the line.
2. Tap a row: it opens at once. Type a value and tap the next row (no Return): the value stays, the Mac shows it.
3. Extensions without a stored list: "How many extensions?" → OK: the first entry opens; leave and come back: no question.
4. Press the tape: both screens fill and move together.

## Closing gate
`master_plan_tape.md` §3 Closing gate for screens; the full §7.3 gate if a Rust file changed. As the last milestone of
the batch, the orchestrator runs the full §7.3 gate after approval.

## Guide files
`docs/guide/05_working.md` (the measuring lane on both screens), `04_change_impact.md`.

## Review log

### 2026-12-12 implement r1 (Opus, actor recorded as codex per the prompt)
**Built (U1):** the phone's card sends a typed value on blur and before another row (or Done) is chosen, once; an
invalid number stays with the card's notice and nothing is sent. The count question has an OK beside − / + that sends
the number shown, unchanged too (each number once). One lane per run (`measuring:<run_id>`, `lib/measuring/useRunLane.ts`)
on the phone page and in the Mac popup (`DimensionsStep`), folding `predictRun` (`lib/measuring/run.ts`, the run's rules
mirrored from `mechanisms/measuring.rs` and `MeasuringService`) over the kept snapshot; the answer replaces it, a refusal
puts the kept run back with its notice and reads again (phone). `PhoneDrawing` reads `GET /measuring/drawings` once per
run, preloads every file, draws the lines as SVG and zooms with the shared `zoomToLine`; the previous drawing stays until
the next loads; no line / Done → the first view whole; a view without a drawing says so. The not-measured mark on the
phone's rows. Start over in the phone's ⋯ drawer with the phone's confirm sheet, through the lane, disabled with nothing measured.
**Assumptions:** see the handoff (actions are sent at once in the order made, not one at a time; `continue` and `done`
are not predicted; a choose with an invalid typed text does not move; local number check mirrors `typed_number`).
**Deviations:** the Mac's measuring commands take no request id (no backend change made); `TapeDrawer.tsx`,
`CountQuestion.tsx`, `TapeMenu.tsx`, `lib/query/readGuard.ts` and two existing tests (`cr30_read_guard`, `mt4_dimensions`)
changed outside the Files list; details in the handoff.


### 2026-12-12 review r1 (opus) — APPROVED_WITH_NOTES
**Gate:** Tracker IMPLEMENTED; checkpoint `c6e36a98` in `git log`. **Perimeter:** `git show --stat c6e36a98` lists exactly
the handoff's 26 paths. Five of them are outside U1's Files list, all declared and minimal: `TapeDrawer.tsx` (children
slot), `CountQuestion.tsx` and `TapeMenu.tsx` (one line each), `readGuard.ts` plus `cr30_read_guard.test.ts`, and
`master_plan_tape.md` §4.14. Also `mt4_dimensions.test.tsx`, whose c6a/c6b tested routes MTC1 retired.
**Checks (reviewer run):** `npx vitest run src/phone src/features/measuring src/lib/measuring src/lib/instant src/lib/query`
→ 70 files, 593 tests passed; `npm run typecheck` clean. No Rust changed, so the implementer's `npm test` / build stamp
stands (326 files, 2298 tests).
**Verified correct:**
- C1(a–c) at the phone page against the fake Mac. Blur sends one `/type` with its request id, and the row shows at once
  with the POST held. A row tap flushes the card's text through `flushRef` before the choose, without a blur. A scratch
  variation fired the real browser's blur before the click, and the order was again type → choose with one `/type`.
  An invalid text keeps the notice and the text, and nothing is posted. `typedNumber` matches Rust
  `typed_number`/`canonical_decimal` on every case read: all commas, leading "-", "1.", "-0", non-ASCII digits.
- C2: OK sends the shown number when unchanged, and `sent` stops a blur + OK pair sending twice. The return visit asks
  nothing. Scratch variations with the POST held passed: an unknown count prefilled from a stored list of 2, and an
  empty list with 3 typed.
- C3(a)/(b) phone, C3(c) Mac: `useRunLane` folds `predictRun` over the kept snapshot and never awaits. A typed entry
  stays until a snapshot newer than its answer, which covers MC-MT7's 0.5 s review. A refusal drops the action with its
  dependants, shows `refusalText` and reads again. The Mac's `TypeField`, `CountQuestion`, `TapeMenu` and Done join the
  popup's lane through `runLaneAction`. Properties has no lane and keeps `runAction`.
- `predictRun` was read against MC-MT7 and MC-MT8: next-empty forward only, the first missing entry, no gaps, entries
  beyond the count kept, a count of 0 or a list already full moving on, Start over keeping a count field (a property)
  and dropping answers.
- C4: one `/measuring/drawings` read per run, every file preloaded, the previous drawing kept until the next loads, no
  line and Done showing the first view whole, `zoomToLine` and `letterbox` shared with the Mac, `NO_DRAWING`. C5: the
  mark on non-current rows with `measured = false` only. C6: the confirm sheet's text, the prediction at once, one call
  with an id, disabled with nothing measured.
- H1–H8 hold. No integration call is made. The TS rules only predict, and the Rust service stays the authority (H8).
- Guide 04 and 05 are updated.
**Findings:** none blocking.
**Notes (8, `backlog_tape/MTC3_phone_corrections.md`):**
- N1: the Mac lane carries no request id. Row C3(c) and "no backend changes" contradict each other.
- N2: two phone requests sent at once can reach the Mac in the opposite order.
- N3: the frame can be blank in MTC2 N3's three cases.
- N4: rules written twice (`anyMeasured`, `drawingTarget`, `sendRunAction`), and `zoomTo` is left over.
- N5: the Mac's Start over entry reads the stored run.
- N6: the cr30 "unchanged" rule cannot be kept.
- N7: the C2 fixture asks with a known count (variation run by the reviewer).
- N8: a fresh run marks every row.
**Lessons for the plans:**
- A Mac row should not ask for a request id while the plan rules out the backend change that would carry it.
- A plan that retires or adds a phone export should list `readGuard.ts` and `cr30_read_guard.test.ts` in its Files.
