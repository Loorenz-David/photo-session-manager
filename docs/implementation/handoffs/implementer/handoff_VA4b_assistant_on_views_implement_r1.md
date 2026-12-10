---
plan: VA4b_assistant_on_views
role: implement
round: 1
state: DONE
date: 2026-12-10
actor: claude fable
---
# Handoff — VA4b_assistant_on_views, implement r1

Both units and the ten carried items are built; the full closing gate is green on a clean tree at `f0f51642`
(before this close commit, which changes only the plan file and this handoff). Gate at start: intention RATIFIED,
`VA4a_setup_agent` APPROVED, VA4b NOT_STARTED, tree clean at `4c84d6a4`.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## What was built
In product terms: on Settings → Dimensions → a view, a line you drag is now read by the assistant. The line turns
grey and dashed ("Assistant is reading the line…"); when the answer comes, the round Assistant's card shows one of:
- **a proposal**: one sentence, `Accept`, and every part changeable first (Measures, Between by dragging the dots,
  Drawn, Kind, Fine placement, Delete line);
- **a question**: its text, one button per choice, a field "Or answer in your words, then ↵", and
  `Set it by hand instead`; the offer to add a missing shop field is such a question, without the text field;
- **can't tell**: the red dashed line and "I can't tell what this line measures. Pick the measurement below…".

Answers that wait raise the Assistant's badge (a count) and pill (the newest, e.g. "Leg gap · needs your answer");
clicking the pill opens the card on that line and selects it in the list and on the drawing. Nothing opens by itself.
A line that waits for an answer has a "?" on the drawing. When the assistant cannot run (offline, no key, the day's
limit, research not set up) the Assistant's button is dimmed, the canvas hint and the card say why, drawn lines are
set up by hand as before, and `Redraw example` / `Make the example drawing` are disabled with the reason.

Technically:
- `dimensions/ViewsPage.tsx`: reads `reads.viewAssistant()`; `draw` asks (`viewDraftAdd` → `viewSetupAsk`, `'clear'`)
  when `assistantOn()`; `accept` (`viewDraftConfirm`, inverse `line_confirmed`), `answerQuestion` (`viewSetupAnswer`,
  `'clear'`; the guide is read again after an add-field answer), `byHand` (`viewSetupByHand`); `measure` on a proposal
  only updates the draft; `setSide` on a draft; the registration's `pending` and `unavailable`; `off` to the canvas.
- `dimensions/LineCard.tsx`: one card per state; `dimensions/ViewCanvas.tsx`: the "?" badge
  (`data-testid="line-question-badge"`), the off hint and disabled paid buttons; `dimensions/words.ts`: the texts,
  `turnsOf`, `assistantTurn`, `questionOf`, `assistantOff`.
- Carried from VA3b: kit `ShotChoice` (used by `NewViewDialog`); kit `NOT_MADE` (a dropped change is not tracked;
  `ViewsPage`, `MeasurementsPage`); `ItemList` `action.name` (`Bring back <line>`); C6(a)'s test.
- Carried from VA4a: `ensure_view_setup_tables` turns `thinking` drafts `unplaced` (reason `The app closed while the
  assistant was reading this line.`); `setup_by_hand` refuses a `thinking` draft; `turn_number` (the assistant's
  earlier replies + 1); `asked_line(draft, calls)` with the calls really sent; C6(b); C11(c).

## Tests → criterion rows
`apps/desktop/src/features/settings/__tests__/va4b_proposals.test.tsx` (U1) and `va4b_questions.test.tsx` (U2), at
`<ViewsPage itemType="Tables" viewId={3} />` in `AssistantProvider` with `<Assistant />`, services mocked.

| Row | Test | Asserts the row's outcome |
|---|---|---|
| C1(a) | `va4b_c1a_a_drawn_line_is_given_to_the_assistant` | yes (dot = `data-dot`, deviation 2) |
| C1(b) | `va4b_c1b_an_armed_line_is_asked_with_its_measurement` | yes |
| C2(a) | `va4b_c2a_a_proposal_shows_its_sentence_accept_and_every_part` | yes |
| C2(b) | `va4b_c2b_accept_confirms_the_proposal` | yes |
| C2(c) | `va4b_c2c_a_proposal_changed_by_hand_stays_a_proposal_until_accept` | yes |
| C3(a) | `va4b_c3a_a_question_shows_its_choices_a_free_answer_and_by_hand` | yes |
| C3(b) | `va4b_c3b_a_question_is_answered_with_a_choice_in_words_or_by_hand` | yes |
| C3(c) | `va4b_c3c_the_offer_to_add_a_shop_field_is_a_question_without_free_text` | yes |
| C4(a) | `va4b_c4a_a_line_the_assistant_cannot_tell_is_picked_by_hand` | yes |
| C4(b) | `va4b_c4b_another_line_can_be_drawn_while_one_waits` | yes |
| C5(a) | `va4b_c5a_answers_that_wait_raise_the_badge_and_the_pill_and_open_nothing` | yes |
| C5(b) | `va4b_c5b_the_pill_opens_the_card_on_its_line_and_selects_it` | yes |
| C5(c) | `va4b_c5c_an_accepted_proposal_leaves_the_badge` | yes |
| C6(a) | `va4b_c6a_off_a_drawn_line_is_set_up_by_hand_and_the_page_says_why` | yes |
| C6(b) | `va4b_c6b_off_the_card_says_why_and_the_paid_button_is_disabled` | yes |
| C6(c) | `va4b_c6c_the_hint_words_the_reason_%s` (3 cases) | yes |
| C7(a) | `va4b_c7a_an_answer_shows_in_the_open_card_with_no_click` | yes |

Carried items (one test each, as the plan asks):
| Item | Test |
|---|---|
| VA3b 1 photo choice in the kit | existing `va3b_new_view` rows (the dialog's tiles by role and name), unchanged |
| VA3b 2 C6(a) | `va3b_c6a_show_switches_between_the_drawing_and_the_shots_photo` (+ the two lines are back) |
| VA3b 3 dropped change | `va4b_carried_va3b_3_a_change_dropped_by_another_item_type_is_not_reported` (`va2_measurements.test.tsx`) |
| VA3b 4 "↺" | `va3b_sets_and_preview.test.tsx` (button `Bring back Height`, by role and name) |
| VA4a 1 thinking after a quit | `va4b_carried_va4a_1_a_line_left_thinking_by_a_quit_is_unplaced_at_the_next_start` |
| VA4a 2 by hand during a turn | `va4b_carried_va4a_2_by_hand_is_refused_while_the_assistant_reads_the_line`; the card: `va4b_c3b` (no by-hand button while thinking) |
| VA4a 3 turn number | `va4b_carried_va4a_3_asking_again_after_by_hand_is_a_new_turn_number` |
| VA4a 4 asked log | `va4b_carried_va4a_4_the_asked_line_counts_a_call_only_when_one_was_sent` (reads the log) |
| VA4a 5 C6(b) | `va4a_c6b_answer_ends_snap` (input 4 px off the edge) |
| VA4a 6 events | `va4a_c11c_…` (`apps/desktop/src-tauri/src/lib.rs`): at least one, waits for the event |
(The four `va4b_carried_va4a_*` tests are in `crates/research/tests/engine/va4a_setup_call.rs`.)
No test without a row or a carried item.

## Assumptions
1. "Can't tell" is an unplaced line whose last turn was the assistant's; a line set by hand, or one that never had a
   turn, shows the by-hand sentence and does not count in the badge.
2. A line being read by the assistant offers nothing in its card and cannot be deleted until the answer comes.
3. A line with no measurement that the assistant reads or asks about is called "Line" (not "Pick measurement").
4. A proposal's Fine placement offers the Side only; distance and the number's place come after Accept.
5. Changing Measures on a proposal keeps it a proposal; on an unplaced line it confirms at once (as before).
6. "Set it by hand instead" is not undoable and does not clear ⌘Z's history.
7. If the Mac refuses to ask (for example research went away), the page says so and the line is set up by hand.
8. The question card also has "Delete line"; the add-field offer keeps "Set it by hand instead".
9. "Try again" on a failed example drawing stays enabled when the assistant is off.
10. A waiting line without a readable history is ordered by when it was drawn.
11. A turn's number is the assistant's earlier replies on the line + 1.
12. A change dropped by switching item type, set or view is not reported; the header shows the last real save.

## Deviations
1. Rust files changed although the Goal says "Not here: a Rust change": the plan's "Carried from VA4a review" asks for
   it. The full gate was run; `cargo test --workspace` was run as three commands with the same test programs
   (`--no-run`; `--workspace --exclude psm-testkit --no-fail-fast`; `-p psm-testkit --no-fail-fast`) so each ends
   inside the session's 10-minute foreground limit.
2. C1(a): the row's dot is `data-dot` (the kit's), the canvas line `data-state`; the row's title is `Line`.
3. VA3b tests: the assistant mock is in the shared fixture (default off, `no_research`); `va3b_c12a`, `va3b_c16c` and
   the two `va3b_c4c` tests run with it on (the plan named only `c12a`); no assertion of theirs changed. Three tests
   re-derived by the carried items (table above).
4. Files beyond the units' lists (below, marked †).
5. `asked_line(draft, calls)`: signature changed (one caller, one test).

## Files changed (the session's full write perimeter; no archgraph, no tool-recorded state)
U1 `1fe6c0e6`: `apps/desktop/src/features/settings/dimensions/{ViewsPage.tsx, ViewCanvas.tsx, LineCard.tsx, words.ts}`,
`apps/desktop/src/features/settings/__tests__/va4b_proposals.test.tsx` (new), `…/__tests__/{va3b_fixture.tsx†,
va3b_mocks.ts†, va3b_line_card.test.tsx, va3b_views_page.test.tsx}`, `apps/desktop/src/components/settings-kit/kit.css†`.
U2 `a5077750`: `…/dimensions/{ViewsPage.tsx, NewViewDialog.tsx†, MeasurementsPage.tsx†}`, `…/__tests__/
va4b_questions.test.tsx` (new), `…/__tests__/{va2_measurements.test.tsx†, va3b_sets_and_preview.test.tsx,
va3b_views_page.test.tsx}`, `apps/desktop/src/components/settings-kit/{ShotChoice.tsx (new)†, ItemList.tsx†,
useSaveStatus.ts†, index.ts†}`, `docs/guide/{01_product.md, 02_architecture.md}`.
Carried backend `f0f51642`: `crates/infra/src/sqlite/ensure.rs†`, `crates/research/src/illustrator/setup.rs†`,
`crates/research/tests/engine/va4a_setup_call.rs†`, `apps/desktop/src-tauri/src/lib.rs†` (test module only),
`docs/guide/{02_architecture.md, 05_working.md†}`.
Close commit: `docs/implementation/plans/VA4b_assistant_on_views.md` (Tracker line, Review log), this handoff.
No production file was edited and reverted for a probe (no mutation regime, flow §4).

## Checkpoint SHA
In order: U1 `1fe6c0e6` · U2 `a5077750` · carried backend `f0f51642` · close (tracker, Review log, handoff): the
commit that contains this file (its SHA is in the session's final message).

## Stamp
Tree: `f0f51642`, `git status --porcelain` empty before and after. One command after the other, once:
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | exit 0 |
| `cargo test --workspace --no-run` | exit 0 |
| `cargo test --workspace --exclude psm-testkit --no-fail-fast` | exit 0; 1700 passed, 0 failed (research engine 601, desktop lib 146) |
| `cargo test -p psm-testkit --no-fail-fast` | exit 0; suite 2313 passed, 0 failed (300 s) |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `cd apps/desktop && npm run typecheck` | exit 0 |
| `npm test` | exit 0; 287 files, 2067 tests passed |
No pre-existing failure; the three `psm-illustrate` Vision tests that were environmental in VA4a passed here. Unit
commands while working: U1 `npx vitest run src/features/settings src/components/settings-kit` 63 files / 409 passed;
U2 `… src/lib/query` 67 files / 443 passed; `cargo test -p psm-research --test engine -- va4a_ va4b_` 25 passed.

## Manual try-out
Not tried in the real app by this session (each line the assistant reads is paid, about ½¢). On the work Mac:
1. Settings → Dimensions → a view with its example drawing. Drag across the legs: the line turns grey and dashed, the
   Assistant's card opens on "Assistant is reading the line…", then shows a proposal. Read it; `Accept`.
2. Draw a line it cannot be sure of (between two legs that could be front or back): it asks. Answer with a button, or
   type an answer and press Enter. A "?" sits on the line while it waits.
3. On a type without Floor clearance, draw from the floor to the underside: it offers to add the shop field; add it.
4. Draw two lines, then fold the Assistant (–) while they are read (a new line opens the card, so fold after
   drawing): the badge counts the answers and the pill names the newest; click the pill.
5. Turn the Wi-Fi off and reopen the page: the Assistant button is dimmed, the hint says you are offline, a drawn
   line asks you to pick the measurement, `Redraw example` is disabled (hover: the reason).
6. Quit the app while a line is being read and open it again: the line reads "Could not be placed" and can be set by
   hand or deleted.
7. Settings → AI spending: the assistant's cost is in today's total.

## For the coordinator
- The plan's try-out step 4 says "fold, then draw two lines"; a newly drawn line is selected, which opens the card
  (AS.5, the design's "selecting an item, or creating one, opens the card"), so the fold comes after drawing.
- Master plan §4.7 / `asked_line`: the line now ends `calls=<0|1>`; `05_working.md` is updated.
- The closing gate's `cargo test --workspace` exceeds a 10-minute foreground command in one piece on this Mac after a
  rebuild; plans could name the split used here.
