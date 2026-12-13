---
plan: MTC3_phone_corrections
role: implement
round: 1
state: DONE
date: 2026-12-12
actor: codex
---
# MTC3_phone_corrections — implement r1 handoff

(The session ran on Claude Opus 5.5, per `implementer: opus`. The actor field says `codex` because the prompt asked for it.)

## What was built
- **Typed values reach the Mac without a Return key.** On the phone's Fill item properties page, a value typed in the
  card is sent when the field loses focus. It is also sent when another row is tapped (or Done), before that tap's
  action. It is sent once only. A text that is not a number of 0 or more stays in the field, the card's notice says
  "Type a number of 0 or more", and nothing is sent.
- **The count question has an OK.** "How many extensions?" now has an **OK** button beside − / +. It sends the number
  shown, including an unchanged prefilled one. Enter, leaving the field after a change, and the 800 ms −/+ debounce
  still send it. Each number is sent once, so OK right after leaving the field does not send it again.
- **Instant on both screens.** The run's actions go through one lane per run, `measuring:<run_id>`: choose a row, a
  typed value, a count answer, Back, Done and Start over. The screen shows the predicted result at the tap:
  - a chosen row becomes the card;
  - a typed value shows in its row, and the card moves to the next empty step by the run's own rule;
  - a count answer opens the first missing entry;
  - Start over empties every row and puts step 1 on the card.

  The Mac's snapshot replaces the prediction. On the phone, a refusal puts the stored run back, shows its notice
  (`refusalText`) and reads the snapshot again. The Mac popup's chosen rows, typed values, counts, Done and Start
  over use the same lane subject and the same prediction.
- **The phone's drawing is the view's example drawing.** The phone reads the run's drawings once per run
  (`GET /measuring/drawings`) and preloads every file (each address carries the file's sha). It draws the lines over
  the image as SVG: the current one highlighted with its value, the others faint. It zooms with the Mac's shared
  `zoomToLine` (context box, letterbox, 0.6 s glide) for the 358 px frame.
  - The previous drawing stays until the next one loads.
  - A step without a line, and Done, show the first view whole with nothing highlighted.
  - A view without a drawing shows "No drawing for this view yet — make one in Settings › Views".
- **The not-measured mark** on the phone's rows matches the Mac's: a warning dot and "Not measured" in place of "—".
- **Start over on the phone.** "Start over…" is in the ⋯ drawer on the Dimensions page. It is disabled while nothing
  is measured. It uses the phone's confirm sheet ("Clear all dimensions and start from the first? You can undo it.",
  Start over / Cancel) and calls `POST /measuring/start_over` through the lane.

## Tests → criterion rows
| Row | Test (file) |
|---|---|
| MTC3·C1(a) | `mtc3_c1a_blur_sends_the_typed_value_once_and_the_row_shows_it_at_once` (`phone/__tests__/mtc3_phone.test.tsx`) |
| MTC3·C1(b) | `mtc3_c1b_choosing_another_row_sends_the_typed_value_first_and_keeps_it` (same) |
| MTC3·C1(c) | `mtc3_c1c_an_invalid_number_shows_the_notice_keeps_the_text_and_writes_nothing` (same) |
| MTC3·C2 | `mtc3_c2_ok_sends_the_prefilled_count_and_opens_the_first_missing_entry_and_no_question_later` (same) |
| MTC3·C3(a) | `mtc3_c3a_a_tapped_row_and_a_typed_value_show_at_once_with_one_call_each` (same) |
| MTC3·C3(b) | `mtc3_c3b_a_refused_typed_value_puts_the_stored_run_back_says_why_and_reads_again` (same) |
| MTC3·C3(c) | `mtc3_c3c_a_chosen_row_and_a_typed_value_show_at_once_with_one_call_each` (`features/measuring/__tests__/mtc3_mac_lane.test.tsx`) |
| MTC3·C4 | `mtc3_c4_one_read_the_previous_drawing_kept_then_the_first_view_whole_zoomed_by_the_shared_rules`, `mtc3_c4_a_view_without_a_drawing_says_where_to_make_one` (`phone/__tests__/mtc3_drawing.test.tsx`) |
| MTC3·C5 | `mtc3_c5_only_the_step_not_measured_shows_the_mark` (`mtc3_phone.test.tsx`) |
| MTC3·C6 | `mtc3_c6_start_over_asks_then_empties_every_row_and_stands_on_step_1_at_once`, `mtc3_c6_start_over_is_disabled_with_nothing_measured` (same) |

The plan lists no Core mechanisms, so there are no unit tests. Every row is checked at the screen boundary: the phone
against the fake Mac (real `api.ts` and socket), and the Mac popup with its services mocked.

## Assumptions
1. **Actions are sent at once, in the order made. They do not wait for each other.** The shared `Lane` class sends one
   action at a time, so with a POST that never answers, the second action would never be sent. That breaks C3(a)/(c)
   ("exactly one call each" while the POST never resolves). It also means one lost phone request would freeze every
   later tap. The MT4 page and the Mac popup already sent concurrently, so this keeps today's sending.
   - What the lane adds: the subject `measuring:<run_id>`, the pending fold (`lib/instant/pending`: `fold`,
     `dropWithDependants`), a request id per action (`requestIds`), and settling by `rev`.
   - The order C1(b) needs ("type sent before choose") is the order the requests are made.
   - Remaining risk: two requests from the phone could reach the Mac in the opposite order. Every action except
     back/done/start_over names its own step, which makes this low.
   - To change: make `useRunLane` use the serial `Lane` class. C3(a)/(c) would then have to answer the first POST.
2. **What is predicted.** choose, type, count, back and start_over are predicted by rules mirrored from
   `mechanisms/measuring.rs` (`typed_number`, `has_value`, `next_empty`, `first_empty`) and `MeasuringService`
   (`choose`, `type_value`, `answer_count`, `back_to_properties`, `start_over`). `continue` and `done` are not predicted:
   Continue re-reads the guide, and Done closes the run, so the page closes when the answer comes. Both still go
   through the lane.
3. **A typed value stays predicted one snapshot longer.** The Mac answers a typed value with a 0.5 s review on the
   typed step (MC-MT7 row 11). The prediction (card on the next empty step) is kept until a snapshot newer than that
   answer arrives, so the card does not jump back to the typed step and forward again.
4. **The local number check.** A typed text is checked on the screen with the exact rule of `typed_number` /
   `canonical_decimal` (digits, an optional comma or dot with digits, no sign). An invalid text is never sent (C1(c)
   "nothing written"). On the Mac this replaces the round trip that produced the same notice before.
5. **An invalid text blocks the tap that would discard it.** If a row (or Done) is tapped while the card holds an
   invalid text, the row is not chosen. The text stays and the notice says why, because choosing would unmount the
   card and lose the text.
6. **What the OK looks like.** A 52 px black pill reading "OK", beside the − / + box, in the phone kit's primary style
   (the plan's delegated choice).
7. **Where the names live.** The shared rules are in `lib/measuring/run.ts`, the lane is `lib/measuring/useRunLane.ts`,
   and the phone's drawing-target rule is `lib/measuring/drawing.ts`. They are recorded in
   `master_plan_tape.md` §4.14 (the delegated choice). The Mac's `StepDrawing.tsx` is unchanged (outside the
   perimeter), so `drawingTarget` duplicates its private `targetOf`.
8. **The old `zoomTo` stays in `zoom.ts`.** The phone no longer uses it, but `mt2_helpers.test.ts` still tests it.
   Removing it is a follow-up.
9. **Back on the Mac** (the popup header, `MeasuringPopup.tsx`, outside the perimeter) is still a direct command and
   not predicted. Choose, type, count, Done and Start over on the Mac go through the lane.

## Deviations
1. **The Mac's commands carry no request id (MTC3·C3(c) "with a request id").** `measuring_choose`, `measuring_type`
   and the other measuring commands take no `request_id`, and the plan rules out backend changes. The Mac test asserts
   "shown at once, one call each" but not an id. The phone's actions all carry their id (`X-PSM-Request`). Adding ids
   on the Mac would mean `request_id: Option<String>` on the six measuring commands through `psm_integrations::instant::act_on`
   (subject `measuring:<run>`), regenerating the bindings, and the full §7.3 gate. The Mac never resends (IA5 (c)), so
   a repeat cannot happen there today.
2. **Files changed outside U1's Files list:**
   - `phone/components/measuring/TapeDrawer.tsx`: an optional `children` slot, so the page can add "Start over…" to the
     drawer (Goal 6).
   - `features/measuring/CountQuestion.tsx` and `TapeMenu.tsx`: one line each, so the Mac's count and Start over go
     through the run's lane (`runLaneAction`).
   - `lib/query/readGuard.ts`: the new phone exports filed and the retired ones removed (master plan §3 "Read guard").
   - `docs/implementation/master_plan_tape.md`: §4.14, the registry entry for the delegated names.
3. **Existing tests changed only because of the declared changes:**
   - `lib/query/__tests__/cr30_read_guard.test.ts`: its hard-coded phone READ and ON_DEMAND lists now include
     `measuringDrawings` and drop the retired `measuringDrawingUrl` and `measuringLines`. The master plan says this
     file "stays green unchanged", but the lists are literal, so a change was unavoidable.
   - `phone/__tests__/mt4_dimensions.test.tsx`: `mt4_c6a`/`mt4_c6b` are removed. They tested the per-step drawing
     routes MTC1 retired (D46); MTC3·C4 replaces them. `mt4_c6c` now expects "Not measured" for the two unmeasured rows
     (MTC3·C5).
4. **No Rust file changed**, so the full §7.3 gate did not run (screens closing gate only).

## Files changed
**Code (new):** `apps/desktop/src/lib/measuring/{run.ts, useRunLane.ts, drawing.ts}`.
**Code (changed):**
- `apps/desktop/src/phone/{api.ts, query.ts}`
- `apps/desktop/src/phone/components/PropertiesPage.tsx`
- `apps/desktop/src/phone/components/measuring/{PhoneCard.tsx, PhoneDimensions.tsx, PhoneDrawing.tsx, TapeDrawer.tsx, measuring.css}`
- `apps/desktop/src/features/measuring/{runAction.ts, DimensionsStep.tsx, StepCard.tsx, CountQuestion.tsx, TapeMenu.tsx}`
- `apps/desktop/src/lib/query/readGuard.ts`

**Tests (new):** `apps/desktop/src/phone/__tests__/{mtc3_phone, mtc3_drawing}.test.tsx`, `apps/desktop/src/features/measuring/__tests__/mtc3_mac_lane.test.tsx`.
**Tests (changed):** `apps/desktop/src/lib/query/__tests__/cr30_read_guard.test.ts`, `apps/desktop/src/phone/__tests__/mt4_dimensions.test.tsx`.
**Docs:** `docs/guide/04_change_impact.md` (the measuring lane), `docs/guide/05_working.md` (the measuring lane on both screens), `docs/implementation/master_plan_tape.md` (§4.14), `docs/implementation/plans/MTC3_phone_corrections.md` (Tracker line, Review log).
**This handoff:** `docs/implementation/handoffs/implementer/handoff_MTC3_phone_corrections_implement_r1.md` (not in the checkpoint; the runner commits handoffs).
No tool-recorded state (no archgraph in this repo). No mutation-probe files (flow.md: no mutation regime). No Task 0 coverage map: the Tests table above maps each row.

## Checkpoint SHA
U1: `c6e36a98` — `CHECKPOINT (not approved): MTC3_phone_corrections U1 — …`

## Stamp
| Command (in `apps/desktop`) | Result |
|---|---|
| `npx vitest run src/phone src/features/measuring src/lib/measuring src/lib/instant` (unit test commands) | 65 files, 566 tests passed |
| `npm run typecheck` | clean |
| `npm run build` | built (only the existing chunk-size warning) |
| `npm test` | 326 files, 2298 tests passed |
No pre-existing failures. No Rust changed, so no cargo commands ran.

## Manual try-out
With the phone paired to the dev app (`cd apps/desktop && PSM_DEV_TAPE=1 PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev`, or the real tape):
1. Phone → item drawer → **Fill item properties** → **Continue to measure**. The drawing (the view's example drawing
   made in Settings › Views) shows at once, zoomed on the current line, with the line drawn over it.
2. Tap a row. It becomes the card at once.
3. Tap the card's value, type `45,5` on the keypad, then tap another row without pressing anything else. The value
   stays in its row, the tapped row opens, and the Mac popup shows 45.5 too.
4. Type a value and just tap outside the field. It is sent. Type `12,5x`: the card says "Type a number of 0 or more"
   and keeps the text.
5. On a list step without a stored list ("How many extensions?"), tap **OK**. The first entry opens. Leave the step
   and come back: no question.
6. A step never measured shows a small dot and "Not measured" on its row.
7. ⋯ → **Start over…** → **Start over**. Every row empties and step 1 is the card at once. ⌘Z on the Mac puts the
   values back. With nothing measured, "Start over…" is greyed out.
8. In the Mac popup, type a value and press Enter: the row fills and the card moves on at once.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
