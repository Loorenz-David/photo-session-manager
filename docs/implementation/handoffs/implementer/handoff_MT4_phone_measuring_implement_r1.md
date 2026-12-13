---
plan: MT4_phone_measuring
role: implement
round: 1
state: DONE
date: 2026-12-12
actor: opus
---
# Handoff — MT4_phone_measuring, implement r1

Gate: intention RATIFIED; `plans/MT3_phone_api.md` Tracker APPROVED 2026-12-12; MT4 was NOT_STARTED. Passed.

## What was built
**For the photographer:** the phone's **Fill item properties** page now measures. Tapping it in the item drawer joins
(or starts) the Mac's measuring run for the open session. The page follows the owner's phone design:
- **Header:** back arrow, the item type centred with its SKU / article number under it (monospace), a vertical ⋯.
- **Properties:** the fields that choose the set and the list counts, full width and 52 px tall: choices and Yes / No as
  the phone's own picker, whole numbers with − / + (never below 0), lengths with `cm`; each change is saved at once.
  **Continue to measure** sits on the bottom gradient.
- **Dimensions:** the square drawing (358 px) zoomed to the line being measured, its view name in the corner; under it
  the list: the current step as a card (`n of N`, name, the value large in cm, the hint), the other steps and list
  entries as 54 px rows (`—` when empty). A reading types in at 60 ms a digit. Tapping a row measures it again. Tapping
  the card's value opens the phone's number keypad; Enter saves (`45,5` works). A list of unknown count asks
  "How many extensions?" with − / + and sends 0.8 s after the last tap. Notices ("Tape memory still loading", a refused
  number) show for 1.6 s where the value is. **Done** (52 px pill), with `2 not measured · next: session photos` (or
  `Next: session photos`) under it, ends the run and returns to the session's photos; the Mac popup closes too.
- **⋯ drawer** from the bottom: MEASURING TAPE, Status (a dot and the tape's text, the same words as the Mac), Battery
  (hidden while unknown), Reconnect tape.
- An older Mac without the `measuring` feature still gets the old empty page, and no request is sent.

**In code:** `phone/api.ts` (16 exports, all in `PHONE_CLASSES`), `phone/query.ts` (keys and reads; the highest `rev`
wins), `phone/socket.ts` (two messages), `PhoneApp.tsx` (keeps the messages, counts socket opens, opens/closes the page),
`components/PropertiesPage.tsx` (rewritten), `components/measuring/*` (new), `lib/measuring/words.ts` (`phoneDoneNote`),
`lib/query/readGuard.ts`, guide 02/04/05. No Rust file changed.

## Tests → criterion rows
All in `apps/desktop/src/phone/__tests__/`; the phone runs for real against `FakeMac` / `FakeSocket`.
| Row | Test |
|---|---|
| MT4·C1(a) | `mt4_properties` `mt4_c1a_fill_item_properties_attaches_the_phone_and_reads_the_properties` |
| MT4·C1(b) | `mt4_properties` `mt4_c1b_back_on_properties_leaves_the_run_and_closes_to_the_item_drawer` |
| MT4·C1(c) | `mt4_properties` `mt4_c1c_a_done_snapshot_closes_the_page_to_the_sessions_photos`, `mt4_c1c_a_session_switched_snapshot_closes_the_page` |
| MT4·C1(d) | `mt4_properties` `mt4_c1d_an_older_mac_without_measuring_gets_the_empty_container_and_no_request` |
| MT4·C2(a) | `mt4_drawer` `mt4_c2a_the_dots_open_the_measuring_tape_drawer_with_status_battery_and_reconnect`, `mt4_c2a_the_battery_is_hidden_while_unknown` |
| MT4·C2(b) | `mt4_drawer` `mt4_c2b_reconnect_tape_sends_reconnect` |
| MT4·C2(c) | `mt4_drawer` `mt4_c2c_a_tape_message_that_needs_action_shows_its_text_and_marks_the_dots` |
| MT4·C3(a) | `mt4_properties` `mt4_c3a_fields_are_drawn_by_kind` |
| MT4·C3(b) | `mt4_properties` `mt4_c3b_a_choice_and_a_plus_are_written_at_once_each_with_its_request_id`, `mt4_c3b_at_0_the_minus_sends_nothing` |
| MT4·C3(c) | `mt4_properties` `mt4_c3c_an_item_without_a_type_chooses_one` |
| MT4·C3(d) | `mt4_properties` `mt4_c3d_continue_to_measure_sends_continue` |
| MT4·C4(a) | `mt4_properties` `mt4_c4a_the_header_centres_the_item_type_and_its_id_line_in_monospace` |
| MT4·C4(b) | `mt4_properties` `mt4_c4b_back_on_dimensions_goes_back_to_properties` |
| MT4·C5(a) | `mt4_dimensions` `mt4_c5a_the_page_keeps_the_highest_rev` |
| MT4·C5(b) | `mt4_dimensions` `mt4_c5b_a_reopened_socket_reads_the_run_and_the_tape_once_each` |
| MT4·C5(c) | `mt4_dimensions` `mt4_c5c_a_write_types_in_at_60_ms_a_digit_and_a_notice_shows_once_for_1_6_s` |
| MT4·C6(a) | `mt4_dimensions` `mt4_c6a_the_stage_shows_the_steps_drawing_zoomed_to_its_line` |
| MT4·C6(b) | `mt4_dimensions` `mt4_c6b_a_drawing_the_mac_cannot_serve_leaves_a_plain_square_with_the_view_name` |
| MT4·C6(c) | `mt4_dimensions` `mt4_c6c_the_card_and_one_row_per_step_and_entry_choose_what_is_measured` |
| MT4·C7(a) | `mt4_dimensions` `mt4_c7a_tapping_the_value_opens_the_keypad_and_enter_sends_the_text` |
| MT4·C7(b) | `mt4_dimensions` `mt4_c7b_a_refused_text_stays_and_the_notice_slot_says_why_for_1_6_s` |
| MT4·C7(c) | `mt4_dimensions` `mt4_c7c_the_count_question_sends_one_count_800_ms_after_the_last_plus` |
| MT4·C8(a) | `mt4_dimensions` `mt4_c8a_the_note_under_done_counts_what_is_empty` |
| MT4·C8(b) | `mt4_dimensions` `mt4_c8b_done_ends_the_run_and_the_closing_snapshot_shows_the_sessions_photos` |
| MT4·C8(c) | `mt4_dimensions` `mt4_c8c_no_save_skip_retake_confirm_or_cancel_and_no_line_under_the_reading` |

Notes on two boundaries: C6(b) — the drawing is an `<img>` with `?pair=` (as the phone's other images), so a 404 reaches
the page as the image's `error` event; jsdom loads no image, so the test fires that event (the `FakeMac` 404 answer is
set for the record). Layout sizes are not criteria (§3); they are in `measuring.css` from the design.

## Assumptions
1. **Which run the page shows:** only the run its own `open` answer named; the page closes when the kept snapshot no
   longer holds that run — to the session's photos when `closed.why = done`, to the item drawer otherwise
   (`session_switched`, `views_left`, `rearmed`, `item_changed`). (Delegated: the page's state machine; Properties /
   Dimensions follows `run.page`.)
2. **Back on Properties** sends `leave` and closes at once (D31). Back pressed before the `open` answer came: the page
   closes and leaves the run the answer names when it arrives.
3. **Measuring actions are sent directly** with their own request ids (one generator for the page), not through the
   shooting send queue: no resend after a lost answer, a refusal is a toast (`run_changed` also reads the snapshot again;
   `nothing_to_measure` / `session_changed` at open close the page with a toast).
4. **Reads:** `GET /measuring` and `GET /tape` at page open and at each socket reopen while the page is open; the socket's
   `measuring` / `tape` messages are kept whether the page is open or not. Properties are read at each page open and
   re-read on a `session` message for that session (a change on the Mac).
5. **A Properties write is shown at once** (D31) and replaced by the Mac's `properties` answer; a refusal reads them again.
6. **"cm" on a Properties decimal** when its key is one of the run's step keys (the phone has no guide read; the steps
   are the guide's dimensions). Boolean is a Yes / No picker (MC-MT12, design). `text`, `choices`, `decimal_list`,
   `other` drawn as the start step draws them (other: "Change this on the Mac").
7. **The keypad:** tapping the card's value opens an `inputmode="decimal"` field with focus; Enter sends the text as
   typed; leaving an empty field closes it, a field with text stays open (nothing lost). A refused number stays in the
   field and the notice shows under it for 1.6 s.
8. **The count question** follows MT2's delegated choice: sent 800 ms after the last − / +, on Enter (also the prefilled
   number), or when left after a change; 0…99.
9. **The drawing:** an `<img>` of the Mac's render (lines not redrawn as SVG — delegated choice); the zoom and the value
   over the line's middle use `GET /measuring/lines` (asked once per view); zoom margin 40 px of the 358 px stage (the
   Mac's 60 of 520). No drawing for the step, or at Done: a plain square.
10. **No haptics** on a reading (delegated; smallest).
11. **The ⋯ drawer** closes when Reconnect tape is tapped; no toast (the status row shows the result).
12. Card and row numbers count available steps only; a list step shows one row per entry (`Extensions 1`, `Extensions 2`,
    number on the first), as MT2 does on the Mac.

## Deviations
- `apps/desktop/src/lib/query/__tests__/cr30_read_guard.test.ts`: its pinned `PHONE_CLASSES.READ` and `ON_DEMAND` lists
  gained the new exports (the plan's declared addition: "stays green with the new `api.ts` exports").
- `apps/desktop/src/lib/measuring/words.ts`: `phoneDoneNote` added (§4.9's phone note); not in U2's Files list.
- `apps/desktop/src/phone/__tests__/mt4_helpers.ts`: a test helper beside the three test homes.
- The page imports `useNotice` from `features/measuring/useNotice.ts` (MT2's; shared rather than copied).
- No test asserting the old container needed changing: `lv3_drawers` `lv3_c24` uses a Mac without `measuring`, which is
  row C1(d)'s case and still shows the empty container.
- The tracker's actor is `opus` (this session's model), not `codex` as the prompt template says.

## Files changed
**Unit 1 (`4764ebe6`):** `apps/desktop/src/phone/api.ts`, `apps/desktop/src/phone/query.ts`,
`apps/desktop/src/phone/socket.ts`, `apps/desktop/src/phone/PhoneApp.tsx`, `apps/desktop/src/lib/query/readGuard.ts`,
`apps/desktop/src/lib/query/__tests__/cr30_read_guard.test.ts`, `apps/desktop/src/phone/components/PropertiesPage.tsx`,
`apps/desktop/src/phone/components/measuring/{PhoneProperties.tsx, TapeDrawer.tsx, measuring.css}` (new),
`apps/desktop/src/phone/__tests__/{mt4_helpers.ts, mt4_properties.test.tsx, mt4_drawer.test.tsx}` (new).
**Unit 2 (`fd63c826`):** `apps/desktop/src/lib/measuring/words.ts`, `apps/desktop/src/phone/components/PropertiesPage.tsx`,
`apps/desktop/src/phone/components/measuring/{PhoneDimensions.tsx, PhoneCard.tsx, PhoneDrawing.tsx}` (new),
`apps/desktop/src/phone/__tests__/mt4_dimensions.test.tsx` (new), `docs/guide/{02_architecture.md, 04_change_impact.md,
05_working.md}`.
**Closing checkpoint:** `docs/implementation/plans/MT4_phone_measuring.md` (Tracker line, Review log), this handoff.
No Rust file, no binding, no tool-recorded state.

## Checkpoint SHA
- U1: `4764ebe6`
- U2: `fd63c826`
- Closing (tracker, Review log, handoff): the commit after `fd63c826` with subject
  `CHECKPOINT (not approved): MT4_phone_measuring — tracker IMPLEMENTED, Review log, handoff`.

## Stamp
| Command | Result |
|---|---|
| U1: `cd apps/desktop && npx vitest run src/phone src/lib/query` | 55 files, 520 tests passed |
| U2: `cd apps/desktop && npx vitest run src/phone src/lib/measuring` | 52 files, 511 tests passed |
| Closing: `cd apps/desktop && npm run build` | exit 0 (the usual chunk-size warning) |
| Closing: `npm run typecheck` | exit 0 |
| Closing: `npm test` | 320 files, 2283 tests passed |

The full Rust gate was not run: no Rust file changed (plan §Closing gate). No pre-existing failures.

## Manual try-out
About 10 minutes, this Mac and your phone:
1. `cd ~/Desktop/Developer/Photo-Session-Manager-tape/apps/desktop` then
   `PSM_DEV_TAPE=1 PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev`.
2. Settings › Phone: pair your phone and open the phone page. Settings › Tape: **Use this tape** on "Development tape".
3. On the Mac, open a session of a type with measurements. On the phone, open the item drawer and tap
   **Fill item properties**: the page shows the type and SKU on top and the Properties fields.
4. Change a property (it saves at once), then **Continue to measure**: the drawing zooms to the first line.
5. On the Mac, open the popup with **Measure** in the product form and press the dashed **Press tape**: the phone's card
   types the value in; both screens show the same step.
6. On the phone, tap the card's value, type `45,5` on the keypad and press Go/Enter: the Mac shows it.
7. Tap ⋯: the drawer shows the tape's status and battery; **Reconnect tape** works.
8. Close the phone's page with the back arrow (twice from Dimensions), then reopen it: same step, same values.
9. Tap **Done** on the phone: it returns to the session's photos and the Mac popup closes.
10. Put the phone away without leaving the page: a minute later the Mac's ⋯ menu no longer says "also open on the phone".

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
