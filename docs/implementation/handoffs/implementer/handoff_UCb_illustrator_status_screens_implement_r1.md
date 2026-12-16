---
plan: UCb_illustrator_status_screens
role: implement
round: 1
state: DONE
date: 2026-12-16
actor: claude-opus-5.5 (pipeline-implementer, `implementer: opus`)
---
# Handoff — UCb illustrator status screens, implement r1

Gate: intention RATIFIED; `UCa_illustrator_runtime` Tracker APPROVED (2026-12-16); UCb was NOT_STARTED. Passed.

## What was built
- **Settings › Illustrator** has a new switch, **"Use the local drawing when the AI drawing cannot be made"**, with the
  sub-text "Off: the drawing waits for Redraw. The local drawing is a rough outline." It is off when the stored settings
  have no `local_fallback`. Turning it on saves `{local_fallback: true}`. The switch shows the value the engine answers,
  and a refusal shows its text in that row.
- **A drawing's card and its large view** say **"Waiting · n before it"** / **"Waiting · next"** while the run is queued
  (no dots, faded drawing, only [Cancel]). They say **"Drawing…"** with the dots only while it runs. The words come from
  the new registry `features/workspace/drawingWords.ts`, read by both views through `cardWords`.
- **Taps that answer.** Draw, Redraw, Use other attempt, Send back and Tap the piece show **"Waiting…"** on the card
  (and in the large view) at once. That stays until the drawings list shows the run as `queued`/`drawing`, or until the
  accepted action's reload answers. A refusal `illustration_busy` shows **"Already drawing"** / **"Already waiting"**
  on the card. It goes at the next answer of the session's drawings list (an `illustrations_changed`) or after 4 s,
  whichever comes first. The stored state, pill and actions stay as they were. Send back's popover and the tap's alert
  say the same words. Other refusals work as before.
- **Illustrator pill** beside the research and writer pills, in the sessions list row, the labels list row and the
  session header: "Drawing…" (with the dot), "Drawing waits · n before it" / "Drawing waits · next", "Drawings need
  you · n", "Drawing failed" / "n drawings failed". There is no pill when the drawings are done.
- **"Drawings ready for <SKU>"** appears once, when a session the window saw drawing or waiting is next seen in another
  state (not failed) or not listed any more. It never appears on the first read. It is mounted in `App.tsx` beside the
  writer's toasts.
- **Bridge:** `illustrations_changed` now also offers the overview read (`qk.researchOverview(null)`, one read in
  flight and one after), alongside the drawings read it already did.

## Tests → criterion rows
| Row | Test (file :: name) |
|---|---|
| UCb·C1(a) | `features/settings/__tests__/ucb_local_drawing.test.tsx` :: `ucb_c1a_local_drawing_switch_off_when_missing` |
| UCb·C1(b) | same file :: `ucb_c1b_turning_it_on_saves_and_shows_the_answer_a_refusal_shows_in_the_row` |
| UCb·C2(a) | `features/workspace/__tests__/ucb_card_status.test.tsx` :: `ucb_c2a_queued_card_says_its_place_in_line` |
| UCb·C2(b) | same :: `ucb_c2b_next_in_line_then_drawing` |
| UCb·C2(c) | same :: `ucb_c2c_large_view_says_the_same_words` |
| UCb·C3(a) | same :: `ucb_c3a_refused_redraw_says_already_drawing` |
| UCb·C3(b) | same :: `ucb_c3b_refused_draw_and_send_back` |
| UCb·C3(c) | same :: `ucb_c3c_refusal_words_go_on_the_next_change_message`, `ucb_c3c_refusal_words_go_after_4_seconds` |
| UCb·C4(a) | same :: `ucb_c4a_accepted_redraw_says_waiting_at_once` |
| UCb·C4(b) | same :: `ucb_c4b_the_list_answers_queued_and_its_place_replaces_waiting` |
| UCb·C4(c) | same :: `ucb_c4c_a_busy_refusal_replaces_waiting_and_the_stored_state_shows` |
| UCb·C5(a) | `features/sessions/__tests__/ucb_illustrator_pill.test.tsx` :: `ucb_c5a_drawing_pill_with_its_dot_beside_research_and_writer` |
| UCb·C5(b) | same :: `ucb_c5b_waiting_pill_says_its_place_in_line` |
| UCb·C5(c) | same :: `ucb_c5c_needs_you_failed_and_done` |
| UCb·C5(d) | same :: `ucb_c5d_the_session_header_shows_the_pill` |
| UCb·C5(e) | same :: `ucb_c5e_a_label_row_shows_the_same_pill`; core-mechanism word table `ucb_c5e_word_table` (`illustratorLabel`) |
| UCb·C6(a) | same :: `ucb_c6a_drawings_ready_once` |
| UCb·C6(b) | same :: `ucb_c6b_no_toast_on_load_or_failure_one_when_the_row_goes` |
| UCb·C7 | `lib/query/__tests__/ucb_bridge.test.ts` :: `ucb_c7_illustrations_changed_reads_the_overview_again_once_and_the_drawings` |

**Declared re-derivation (§8 UCb):** `features/workspace/__tests__/id3_strip.test.tsx`
`id3_c17b_first_drawing_is_cancelled_by_its_source_photo`. Its comment says the run is queued, so its card is now
mocked `state: 'queued', queue_before: 1` (was `'drawing'`). The other `state: 'drawing'` mocks (id3_c17b
`drawing_card_shows_progress…`, id3_c21c, id3_c26b, cr37) mean a running run and are unchanged.
`cr30_read_guard` stays green: no new read outside `lib/query`.

## Assumptions
1. **Pill tone (delegated):** it reuses the research pill's `data-research-state` tones. Drawing → `researching`
   (with the dot), waiting → `waiting`, needs you → `to_review`, failed → `failed`. `data-illustrator-state` carries the
   raw state. No new colour.
2. **Where the refusal words sit (delegated):** a note (Waiting… / Already …) replaces the card's words line, in the
   `dimension-card-state` style, for as long as it lasts. On a `needs_check`/`failed` card that hides the reason line for
   up to 4 s.
3. **Keying of "Waiting…" (delegated):** notes are per view id inside the session's drawings lane `drawings:<session>`.
   `useDrawingNotes` (in `drawingWords.ts`) publishes them with `publishShown`, and the card and the large view read them
   with `useShown`.
4. **Which actions show "Waiting…":** the ones that queue a run (Draw, Redraw, Use other attempt, Send back, Tap the
   piece; UCa makes all five refuse with `illustration_busy`). Approve, Remove, Cancel, Place points and Not on this
   piece go through `run` as before.
5. **Queuing actions no longer lock the strip's buttons while their command is out** (RT.4: "never blocks the strip").
   A second tap reaches the Mac, which answers "Already …". This is what C3(a)'s "Redraw usable again" needs.
6. **When "Waiting…" ends after an accepted action:** when the list shows the card `queued`/`drawing`, or when the
   accepted action's own reload has answered (whatever state that shows). A fast run that already finished therefore
   shows its result.
7. **"Not listed" for the toast** means the session has no `illustrator` entry in the overview (row gone, or the row
   without `illustrator`).
8. **A refusal ends on any new answer of `qk.drawings(s)`.** This is detected through the window client's query-cache
   events. An `illustrations_changed` read and an action's reload both count.
9. **Waiting pill with `before` missing** reads "Drawing waits · next", the same as 0. A queued card with
   `queue_before` missing reads "Waiting…".

## Deviations
None. There is no backend change and nothing outside the U1 file list, apart from the plan file (Tracker line and Review
log, as the prompt directs). `workspace.css` was not needed: every class already existed.

## Files changed
Production: `apps/desktop/src/features/workspace/drawingWords.ts` (new),
`apps/desktop/src/features/settings/IllustratorSection.tsx`,
`apps/desktop/src/features/workspace/{DimensionCard.tsx, DimensionsStrip.tsx, DimensionStage.tsx, SendBackPopover.tsx}`,
`apps/desktop/src/features/sessions/{ResearchPill.tsx, SessionRow.tsx}`, `apps/desktop/src/features/shell/Header.tsx`,
`apps/desktop/src/features/labels/LabelRow.tsx`, `apps/desktop/src/App.tsx`, `apps/desktop/src/lib/query/bridge.ts`.
Tests: `apps/desktop/src/features/settings/__tests__/ucb_local_drawing.test.tsx` (new),
`apps/desktop/src/features/workspace/__tests__/ucb_card_status.test.tsx` (new),
`apps/desktop/src/features/sessions/__tests__/ucb_illustrator_pill.test.tsx` (new),
`apps/desktop/src/lib/query/__tests__/ucb_bridge.test.ts` (new),
`apps/desktop/src/features/workspace/__tests__/id3_strip.test.tsx` (re-derived, §8).
Docs: `docs/guide/01_product.md` (Illustrator status row), `docs/guide/04_change_impact.md` (appended section),
`docs/implementation/plans/UCb_illustrator_status_screens.md` (Tracker line, Review log).
No tool-recorded state. No mutation-probe files (none under flow §4).

## Checkpoint SHA
- UCb·U1: `d45d9669`

## Stamp
| Command | Result |
|---|---|
| `cd apps/desktop && npx vitest run src/features/workspace src/features/sessions src/features/settings src/features/shell src/features/labels src/lib/query` | 161 files, 1025 tests passed |
| `npm run typecheck` | clean |
| `cd apps/desktop && npm test` | 334 files, 2370 tests passed |
| `cargo test --workspace` | all green except **one failure that comes from the environment**: `psm-testkit` suite 2742 passed / 1 failed, `cr18_smooth_updates::cr18_c7c_an_app_that_does_not_quit_is_ended` (line 744: the installer run took 10.7 s against its < 6 s limit; it fails the same way when re-run alone). Research engine 732/0, every other crate green |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | clean |

About the `cr18_c7c` failure: UCb changes no Rust, no `tools/release/` file and nothing the test runs. The test starts
`tools/release/install_session_manager.command` against a fake app. The script's slow part is its system lookups of
the running app (`lsappinfo` / LaunchServices) on this Mac today. UCa's review run on its checkpoint tree passed the
same test (2743/0), so the slowness is in this Mac's state, not in the code. Worth one re-run by the reviewer, or a
backlog note if it keeps failing.

## Manual try-out
1. `cd apps/desktop && PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev`.
2. Open Settings › Illustrator. The switch **Use the local drawing when the AI drawing cannot be made** is off.
3. Open a session with drawings while research runs in another session, then press **Redraw** on a card. The card says
   **Waiting…** at once, then **Waiting · 1 before it** (or **Waiting · next**), then **Drawing…** with the dots when
   its turn comes. The large view says the same.
4. Press **Redraw** (or Send back) again while it draws. The card says **Already drawing** for a few seconds.
5. Go back to the sessions list. The session's row shows a **Drawing…** pill beside the AI pill (the session header
   and the Labels list show it too). When it finishes, **Drawings ready for <SKU>** appears once. A session that needs
   points shows **Drawings need you · 1**. Steps 3–5 need an OpenAI key for a real drawing.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
