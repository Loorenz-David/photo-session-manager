---
plan: DS10_illustrator_screens
role: implement
round: 1
state: DONE
date: 2026-12-25
actor: opus
---

# DS10 implementer handoff

The prompt names the actor `codex`; this session was Claude Opus.

⚠ OWNER DECISIONS REQUIRED (0): none.

## What was built

- **A waiting card says why.** The card and the large view say "Set up this view in Settings › Views", "Waiting for shot 2",
  "Waiting for measurements: Depth" or "Too many lines to fit the sheet". None of these offers Draw, Redraw, Approve or Tap the
  piece. A view without a size does not offer Use another shot either, because the Mac refuses it.
- **The way there.** "Set up this view in Settings › Views" is a link. It opens Settings › Views on that item type and view, in the
  set when the view is a set's own.
- **Counts.** A waiting view is not in "n to check" and not in the AI review. DS6 already did this; the tests now prove it.
- **Exported shape is gone** from Settings › Illustrator, and no save sends it.
- **Redo published drawings**, last in Settings › Illustrator: a button that shows "Looking…", then "2 of 4"; then "3 redone, 1 need
  attention"; and one row per session left as it was, with its title and what it needs. A row opens the session.

## Tests → criterion rows

| Row | Test |
|---|---|
| C1 | `ds10_waiting_cards`: `ds10_c1a_not_set_up`, `c1b_waiting_for_its_shot`, `c1c_waiting_for_measurements`, `c1d_too_many_lines` (each on the card and the large view, with and without a delivered drawing); `c1e_a_view_without_a_size_does_not_offer_another_shot` (task 1, second sentence) |
| C2 | `ds10_c2a_a_sets_own_view_opens_in_its_set`, `ds10_c2b_a_view_of_the_original_opens_in_the_original` |
| C3 | `ds10_c3a_the_strips_badge_counts_the_needs_check_drawing_only`, `ds10_c3b_the_review_form_lists_and_counts_the_needs_check_drawing_only` |
| C4 | `ds10_redo`: `ds10_c4_no_exported_shape_and_another_setting_saves_without_it` |
| C5 | `ds10_c5_one_press_shows_the_progress_and_ends_with_the_counts` |
| C6 | `ds10_c6_each_session_that_needs_attention_is_listed_and_opens` |
| C7 | `cr35_frame_shown`: `ds10_c7a_the_card_shows_the_whole_square_sheet`, `ds10_c7b_the_large_view_shows_the_whole_sheet` |

C3 and C7 passed on the code as it was; they needed no production change. C7 reads the real stylesheet in jsdom, which does no
layout: it proves the rules, not the pixels. No red baseline was captured before the work.

### Older tests changed or removed

| Test | Change | Why |
|---|---|---|
| `cr35_exported_shape.test.tsx` (3 tests) | removed | §32 point 1: the setting is removed (named in the plan) |
| `id3_illustrator_section`, `ucb_local_drawing` | `export` taken out of the fixture; same expected results | same: the field is no longer in the type |

## Assumptions

- **The set in use** is found by the view's id: a set's own view is in one set only, and the session shows it because that set is in use.
  A few local reads run before Settings opens. If one fails, the view opens in the Original.
- **C3's "ready" drawing** is an approved one. A drawing still "to check" keeps counting in "n to check", as before.
- **"Use another shot"** stays on "Waiting for shot N" and "Too many lines…", which the Mac does not refuse.
- **Redo:** a session opens by the ordinary address, not as a visit with a Back bar. The list stays until the next pass or a restart of
  the app. A pass that found nothing says "0 redone, 0 need attention" after a press.
- Words not in the book: "Published drawings", the explanation line, "Looking…".

## Deviations

- Files outside the plan's list: `useDimensionStage.ts` (hands the card its link), `SettingsPage.tsx` (starts on the asked view; it
  holds where Dimensions is), `04_change_impact.md`, `backlog.md` and the two fixtures above.
- **Known gap, in the backlog:** a view of the Original that only the set in use makes impossible to size opens in the Original, where it
  looks confirmed. The plan opens the set only for a set's own views; more needs a Rust field.
- Earlier reviewers' suggestions for DS10 that the plan does not name were not taken; the backlog lists them.

## Files changed

The 21 paths of the checkpoint commit (`git show --stat`), and this file. New: `RedoPublished.tsx`, `ds10_redo.test.tsx`,
`ds10_waiting_cards.test.tsx`. No Rust, no bindings, no stored state, no archgraph delta, no mutation probes.

## Checkpoint SHA

`19b8385e5a60af3ccb0fbcbfac4f6bba69d1d1e1`. This handoff was written after it and is not in it.

## Stamp

| Command | Result |
|---|---|
| `npm run build` | ok |
| `cargo test --workspace --exclude psm-testkit --no-fail-fast` | all passed |
| `cargo test -p psm-testkit --no-fail-fast`, without the known camera modules and `ucn_settings_log` | 2 947 passed, 0 failed |
| the same suite, only those modules (`p42`–`p63` camera, `ucn_settings_log`) | 221 passed, 0 failed |
| `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check` | ok |
| `npm run typecheck`, `npm test` | ok; 391 files, 2 689 tests |

The testkit was split because one command is limited to 10 minutes here; 2 947 + 221 = 3 168, every test once. The known
failures did not appear this way, but the suite was not run in one piece. My first run of the camera part matched 0 tests (a
quoting mistake); the figure above is the second run. **The app itself was not started:** the look of the link and the list was
not checked by eye.

## Manual try-out

Dev app: `cd apps/desktop && PSM_DATA_DIR=$HOME/psm-sheet-dev npm run tauri -- dev`. A new drawing there costs money.
1. Open a session whose view's size is not confirmed: the card says "Set up this view in Settings › Views". Press the sentence,
   press **Confirm**, go back: the view no longer asks to be set up.
2. Clear the depth: the card says "Waiting for measurements: Depth". Type it again.
3. Settings › Illustrator: Exported shape is gone. Press **Redo published drawings** and read the result.
4. Press a session in the list: it opens. A redone session says "Changed after publishing".
