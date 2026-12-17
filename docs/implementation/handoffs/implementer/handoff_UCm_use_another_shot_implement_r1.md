---
plan: UCm_use_another_shot
role: implement
round: 1
state: DONE
date: 2026-12-17
actor: opus (Claude Opus 5.5)
---
# Handoff — UCm_use_another_shot, implement r1

## What was built
**For the owner:** every drawing card (in the strip, in the large view, and in the item form's AI review › Drawings) has a
**Use another shot** button, except while that drawing is being drawn. It opens a list of the session's photos: Main
first, then condition, then unreviewed, each in the session's order, never deleted ones, with the photo the view uses now
marked **In use**. Picking a photo makes it that view's photo and draws it at once: if the photo already has an AI drawing
in this session, that drawing is placed for the view (no new AI call), otherwise a new drawing is made. This happens even
when automatic drawing is off or the session is published. The choice is kept for that view: re-ordering or retaking the
container's photo does not change it, and other views of the same container still follow the container. While it holds,
the card says **Shot chosen by you** and offers **Back to shot N**, which drops the choice and draws the container's photo
again at once. If you delete the chosen photo or move it to another session, the view goes back to its container by
itself. Mac only; the phone shows each view's drawing as before.

**Technically:** U1 — table `illustration_shot_choices` (session, view → photo, `ensure_illustrator_tables`); store
`shot_choice_set` / `shot_choice_drop` / `shot_choices`; `ResearchService::view_sources` honours a choice in force
(`chosen_shots`, `trigger::choice_out`); the scan drops stale choices first (`illustrator.shot_dropped`);
`illustration_shot_choose` / `illustration_shot_follow` (SC.1, SC.3) with `IllustratorApi::{shot_choose, shot_follow}`,
Tauri commands, card field `chosen_photo_id`, regenerated bindings, TS services filed ACTION. U2 — `actionsOf` /
`labelOf` / `ShotChosenLine` in `DimensionCard.tsx`, `ShotPicker.tsx` (kept `reads.sessionView`, drawings lane),
`useDimensionStage` `picking`, words in `drawingWords.ts` `SHOT_WORDS`, guide 01/02/04/05.

## Tests → criterion rows
| Row | Test (boundary) |
|---|---|
| UCm·C1(a) | `crates/testkit/tests/suite/illustrator/ucm_shot_choice.rs` `ucm_c1a_a_chosen_photo_never_drawn_is_drawn_at_once` (`IllustratorApi::shot_choose`) |
| UCm·C1(b) | `ucm_c1b_a_chosen_photo_already_drawn_is_placed_without_a_style_call` |
| UCm·C1(c) | `ucm_c1c_chosen_shots_draw_with_auto_off_and_when_published` |
| UCm·C1(d) | `ucm_c1d_other_sessions_deleted_photos_and_unknown_views_are_refused` |
| UCm·C1(e) | `ucm_c1e_a_busy_photo_answers_busy_and_keeps_the_choice` |
| UCm·C2(a) | `ucm_c2a_the_choice_wins_over_a_reordered_container` (list + runner turns) |
| UCm·C2(b) | `ucm_c2b_another_view_of_the_container_follows_it` |
| UCm·C3(a) | `ucm_c3a_back_to_shot_follows_the_container_again` (`IllustratorApi::shot_follow`) |
| UCm·C3(b) | `ucm_c3b_back_to_an_empty_container_queues_nothing` |
| UCm·C3(c) | `ucm_c3c_back_to_shot_without_a_choice_is_refused` |
| UCm·C4(a) | `ucm_c4a_a_deleted_chosen_photo_drops_the_choice` (runner turn) |
| UCm·C4(b) | `ucm_c4b_a_moved_chosen_photo_drops_the_choice` (`photo_files::move_photos`) |
| UCm·C4(c) | `ucm_c4c_a_deleted_choice_is_ignored_before_any_turn` |
| UCm·C5 | `ucm_c5_a_chosen_photo_whose_run_failed_shows_the_failure` (the per-view scan) |
| UCm·C6 | `apps/desktop/src-tauri/src/lib.rs` `p50_tests::ucm_c6_shot_commands_reach_the_app` (mock app, `TestApp::with_research()`, bindings); ACTION filing by `src/lib/query/__tests__/cr30_read_guard.test.ts` |
| UCm·C7(a) | `apps/desktop/src/features/workspace/__tests__/ucm_use_another_shot.test.tsx` `ucm_c7a_every_card_but_drawing_offers_use_another_shot` |
| UCm·C7(b) | `ucm_c7b_the_large_view_offers_use_another_shot` |
| UCm·C7(c) | `ucm_c7c_the_ai_reviews_failed_drawing_offers_use_another_shot` (`ReviewDrawings` in `FormPhotosProvider`) |
| UCm·C8(a) | `ucm_c8a_the_picker_lists_main_condition_unreviewed_and_marks_the_photo_in_use` |
| UCm·C8(b) | `ucm_c8b_picking_a_photo_asks_for_it_and_the_card_says_waiting` |
| UCm·C8(c) | `ucm_c8c_a_busy_refusal_says_already_drawing` |
| UCm·C9(a) | `ucm_c9a_a_chosen_shot_says_so_and_offers_back_to_its_shot` |
| UCm·C9(b) | `ucm_c9b_back_to_shot_follows_the_container_and_says_waiting` |
| UCm·C10 | `ucm_c10_the_kept_list_shows_the_chosen_shot_waiting_in_the_card_and_the_large_view` |

Declared re-derivations (master plan §8, UCm): `p01_storage_identity.rs` `c1a_open_creates_all_domain_columns` gains the
table with `["session_id","view_id","photo_id","chosen_at"]`; `BlockingFinish` in `apps/desktop/src-tauri/src/lib.rs`
gains `shot_choose` / `shot_follow` (`unimplemented!()`; the only test `impl IllustratorApi`). Further re-derivations under
**Deviations**.

## Assumptions
- A1 The card DTO field `chosen_photo_id` is optional (absent when there is no choice, as `piece_tap` and `captions`); TS
  type `chosen_photo_id?: number | null`. Smallest option: the 18 window fixtures that build a card stay unchanged. The
  window treats absent and null alike (`shotChosen`).
- A2 While a choice is in force the card also shows `queued` / `drawing` (with its place in line) for an open run of the
  **chosen** photo, not only of the row's older source photo; otherwise a card whose old drawing came from another photo
  would show its stored state while the chosen shot's drawing waits (08D §27.4–§27.5 "every action shows its new state").
  Cards without a choice are unchanged.
- A3 An unknown photo id counts as `deleted` (refused by choose; a stored choice for it drops with `reason=deleted`).
- A4 Both actions note the session for the next scan (so the view's older drawing is marked out of date, and a busy choice
  is placed after the open run, without waiting for another event).
- A5 Button order: a state's own actions first, then **Use another shot**, then **Back to shot N**.
- A6 Delegated choices: picker grid of 4 square `Thumb` buttons inside the existing `components/ui/dialog`, Tailwind
  classes, no new colour (D14); "Shot chosen by you" sits under the state words (`data-shot-chosen`); the large view stays
  open on pick and updates from the kept list; the scan reads the choices with one query per scanned session.
- A7 C5's fixture has Side **without** a row (P2 never drawn), the failed run and the choice written directly, then one
  turn: VW.2 writes a failed row only for a view without a drawing (08D §30.2), so with P2 drawn Side would keep P2's
  drawing marked out of date instead.
- A8 The picker's buttons are named "Photo 1", "Photo 2", … (the photo DTO has no file name); the word lives in
  `SHOT_WORDS.photo`. The dialog has a one-line description and a Cancel button (existing dialog pattern).

## Deviations
- `crates/testkit/tests/suite/cr32_query_plans.rs` (outside the perimeter): the new table classified GROWING
  (`cr32_c1c_every_table_classified_once` failed on the unclassified table).
- Window tests outside or beside U2's files whose exact button lists gain "Use another shot" (08D §30.3–§30.4: a waiting
  card and every card but drawing offer it); drawing cards unchanged:
  `id3_strip.test.tsx` (c17a, c17c, c17d, c18a–d, c19a, c20c, the approval-off rows; `id3_c17a_waiting_card_names_its_shot_and_has_no_action`
  renamed `…_offers_use_another_shot`), `ucl_card_words.test.tsx` (`ucl_c10a`), `ucb_card_status.test.tsx` (`ucb_c2a`,
  `ucb_c4c`), `cr37_not_on_this_piece.test.tsx` (`cr37_c10a`, `cr37_c10b`; found by the gate).
- `store.rs` gains a fourth helper `photo_session_class` (`pub(crate)`) beside the three named store functions.

## Files changed
Production: `crates/infra/src/sqlite/ensure.rs`; `crates/research/src/{store.rs, api_impl.rs}`;
`crates/research/src/illustrator/{trigger.rs, actions.rs, api.rs}`; `apps/desktop/src-tauri/src/commands/illustrations.rs`;
`apps/desktop/src-tauri/src/lib.rs` (registrations, `BlockingFinish`, the unavailable-commands list, test C6);
`apps/desktop/src/services/{bindings.ts, illustrations.ts}`; `apps/desktop/src/lib/query/readGuard.ts`;
`apps/desktop/src/features/workspace/{ShotPicker.tsx (new), DimensionCard.tsx, DimensionStage.tsx, drawingWords.ts,
useDimensionStage.ts, DimensionsStrip.tsx}`; `apps/desktop/src/features/form/ReviewDrawings.tsx`.
Tests: `crates/testkit/tests/suite/illustrator/{ucm_shot_choice.rs (new), mod.rs}`,
`crates/testkit/tests/suite/{p01_storage_identity.rs, cr32_query_plans.rs}`;
`apps/desktop/src/features/workspace/__tests__/{ucm_use_another_shot.test.tsx (new), id3_strip.test.tsx,
ucl_card_words.test.tsx, ucb_card_status.test.tsx, cr37_not_on_this_piece.test.tsx}`.
Docs: `docs/guide/{01_product.md, 02_architecture.md, 04_change_impact.md, 05_working.md}`;
`docs/implementation/plans/UCm_use_another_shot.md` (Tracker line, Review log); this handoff.
No archgraph or other tool-recorded state. No mutation-probe files (flow.md: no mutation regime).

## Checkpoint SHA
- U1: `b9e89e35` — CHECKPOINT (not approved): UCm U1 — the stored shot choice …
- U2: `bbd15a10` — CHECKPOINT (not approved): UCm U2 — Use another shot on every card but drawing …
- Close: the commit after these (gate re-derivations cr32 / cr37, tracker, review log, handoff).

## Stamp
| Command | Result |
|---|---|
| U1: `cargo test -p psm-testkit --test suite illustrator::ucm_shot_choice::` | 14 passed |
| U1: `cargo test -p psm-testkit --test suite illustrator::` | 188 passed |
| U1: `cargo test -p psm-testkit --test suite p01_storage_identity::` | 20 passed |
| U1: `cargo test -p psm-desktop ucm_c6` · `export_bindings` · `id2_c29c` · `a25_c23` | 1 · 1 · 1 · 1 passed |
| U1: `npx vitest run src/lib/query/__tests__/cr30_read_guard.test.ts` | 15 passed |
| U2: the five window files of the plan | 56 passed; `npm run typecheck` green |
| Gate: `cd apps/desktop && npm run build` | ok |
| Gate: `cargo test --workspace --no-fail-fast` | 4909 passed, 4 failed: `cr32_c1c` (fixed; stem re-run 22 passed); `ucn_settings_log` c4a–c4c "start the isolated test process: Bad file descriptor" (spawning the child test process under the parallel suite; stem re-run alone 3 passed; UCn's tests, not touched here) |
| Gate: `cargo clippy --workspace --all-targets -- -D warnings` | green |
| Gate: `cargo fmt --all -- --check` | green |
| Gate: `cd apps/desktop && npm run typecheck` | green (re-run after the cr37 edit: green) |
| Gate: `npm test` | 2437 / 2439; `cr37_c10a`, `cr37_c10b` re-derived (file re-run 6 passed) |

## Manual try-out
On this Mac, dev data (`cd apps/desktop && PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev`); an OpenAI key is needed
for step 3.
1. Open a session with drawings.
2. On a drawing card press **Use another shot**: the session's photos open, Main first, then condition and unreviewed,
   the one in use marked "In use".
3. Pick another photo: the card says "Waiting…", then the drawing is made from that photo, and the card says "Shot chosen
   by you".
4. Re-order the photos so another photo fills that container: the view keeps your photo.
5. Press **Back to shot 2** (the card's shot number): the view follows its container's photo again.
6. Choose a shot again, then delete that photo: the view goes back to its container by itself (its drawing shows "Out of
   date" until redrawn).
7. The same button is on the large view and in the item form's AI review › Drawings.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
