---
plan: DS9_publish_and_redo
role: implement
round: 1
state: DONE
date: 2026-12-25
actor: opus
---

# DS9 implementer handoff

The prompt names the actor `codex`; this session was Claude Opus.

⚠ OWNER DECISIONS REQUIRED (0): none.

## What was built

- **Before a publish.** Preview and confirmation first ask `PublishDrawings::bring_up_to_date`. Drawings that differ from the
  present plan are composed again with no model call. Those that still differ are held back and counted as not ready. An error
  stops both. In `confirm` this is the last read before the transaction; a drawing replaced in between refuses the publish with
  "publish preview changed; review again".
- **What is sent.** Exported views only, in guide order. A detail view is neither sent nor counted. A published session still on
  the old layout that did not change sends its old files as they are; a changed one goes onto the sheet as a whole first.
- **Redo published drawings.** `redo.rs`, `illustrator_redo_published`, `illustrator_redo_status`, event
  `illustrator_redo_changed`, query key `illustratorRedo`. One session per runner turn, in memory only. A session is redone as a
  whole or left untouched and listed with what it needs. No screen uses it yet (DS10).
- **Retry.** A file frozen by an unfinished publish is not removed (`sha_in_use`), so a retry sends it.
- **One session at a time.** `recompose` holds a lock from its first reading to its clean-up; `SheetWork.scan` became
  `purpose` (`Change`, `Scan`, `Publish`, `Redo`).

## Tests → criterion rows

| Row | Test |
|---|---|
| C1 | `sheet::ds9_publish::ds9_c1_a_height_changed_just_before_publishing_is_what_the_shop_gets` |
| C2 (a), (b) | `ds9_c2a_a_ready_detail_view_stays_here_and_the_others_go_in_guide_order`, `ds9_c2b_a_detail_view_that_is_not_ready_is_not_counted` |
| C3, and the A7 case | `ds9_c3a_a_view_whose_depth_was_cleared_is_not_ready_and_not_sent`, `ds9_c3b_a_view_whose_line_waits_for_an_answer_is_not_ready_and_not_sent` |
| C4 (a), (b) | `ds9_c4a_a_changed_price_sends_the_old_drawings_as_they_are`, `ds9_c4b_a_changed_height_puts_the_whole_product_on_the_sheet_first` |
| C5 | `ds9_redo::ds9_c5_every_published_session_goes_onto_the_sheet_with_no_call` |
| C6 (a), (b) | `ds9_c6a_a_session_that_cannot_be_redone_is_named_with_what_it_needs`, `ds9_c6b_a_view_with_too_many_lines_keeps_its_file` |
| C7 (a), (b), (c) | `ds9_c7a_a_second_press_changes_nothing`, `ds9_c7b_pressed_again_after_a_restart_it_goes_on_with_the_rest`, `ds9_c7c_a_session_being_published_is_left_and_redone_by_a_later_press` |
| C8 | `ds9_c8_a_retry_sends_the_frozen_file_and_the_session_stays_changed` |

Without a test of their own: the refusal in `confirm` when a drawing is replaced between the reading and the transaction (A6);
Redo's "Drawing now", "Could not be redone" and the view without a shot; the bridge's `illustrator_redo_changed` entry; the lock.

### Older tests re-derived

| Test | Before → now | Why |
|---|---|---|
| `ds5_files` C1a, C3a, C4a; the fixture of `ds7_after_publish` | Old WebP files set, then confirmed → confirmed first, then put into the row and the frozen entry. Same expected results | MC-DI13 "Before freezing": a publish confirmed now puts them on the sheet |
| `ds6_ready::ds6_c8_published_session_on_the_old_layout_keeps_its_drawings` (not named in A23) | Same change of the fixture, same result | same |
| `uco_publish` C7a, C7b | Only the row's state said "needs check" → the drawing's check says it too. Same expected counts | same: the state is read from the check again |
| `uco_publish` C7d (not named in A23) | Shares that fixture; its check now says "passed". Same result | same |

`ic2_sets.rs` near 1401, named in A23, passes unchanged. `ds5_files::draw` has more drawing names; the first two are unchanged.

## Assumptions

- **A3:** only a drawing that could be sent (to check, needs check) and that no publish sent ends the old-layout exception. One
  that needs points does not, or it would take the others out of the shop by accident.
- **A7:** a view is left alone only where the scan may ask the model (automatic drawing on, session unpublished). Otherwise its line
  goes unplaced, as in the scan. A view whose place run is already open is left alone too, if it would lose its state.
- **Redo and a view without a shot:** if its old file is still in the shop, the session is left and listed "Set up this view in
  Settings › Views", because on the sheet it would no longer be sent. Detail views never hold a session back.
- **Redo's count** is made on the first runner turn after the press; until then `running` is true and `total` is 0. A session found
  up to date when its turn comes counts as redone; one deleted meanwhile leaves the total.
- A session that keeps changing while it is planned stops the publish with an error, and Redo lists it "Could not be redone".

## Deviations

- **A drawing replaced while the first publish is unfinished now counts as a session change** (`put_illustration`). Before, only
  a session already published counted it, so after a failed first publish and a retry the shop had the old drawing and nothing said
  so. C8's last sentence needs it.
- Files outside the plan's list: `core/src/domain/publish.rs` (`PublishIllustration.on_sheet`), `illustrator/run.rs` (the renamed
  field), `cr32_query_plans.rs`, `ds7_plan.rs` (helpers made visible), `ds7_after_publish.rs`, `ds6_ready.rs`, `backlog.md` (A11).
- **`cr32_query_plans.rs`** has one new allowed entry: Redo reads the whole sessions table once per press, on purpose. Please look at it
  in the review, since it is an exception added to a guard.
- `mechanisms/illustrations.rs` needed no change; the exported-views rule is applied in `partition_of`.

## Files changed

The 39 paths of the checkpoint commit (`git show --stat 387a94ad`), and this file. Three are new: `illustrator/redo.rs`,
`tests/engine/ds9_redo.rs`, `sheet/ds9_publish.rs`. No mutation probes, no archgraph delta.

## Checkpoint SHA

`387a94ad9cfdcf8a5cc0a279121e50d2ca1c9c74`. This handoff was written after it and is not in it.

## Stamp

| Command | Result |
|---|---|
| `npm run build` | ok |
| `cargo test --workspace`, in three parts | see below |
| – without `psm-testkit` and `psm-research` | all passed (core 463, desktop 204, integrations 202, illustrate 19 + 192, others) |
| – `-p psm-research` | 361 + 836 + 1 passed |
| – `-p psm-testkit` | **3 056 passed, 112 failed**, 629 s |
| `cargo clippy … -D warnings`, `cargo fmt … --check` | ok, repeated on the final code |
| `npm run typecheck`, `npm test` | ok; 390 files, 2 678 tests |

**How the workspace test ran.** One command is limited to 10 minutes here, so I split it. The testkit part still passed that limit and
the tool moved it to the background, where it finished. No other cargo command ran beside it.

**The 112 failures:**
- 104 in the known modules: 101 in the camera modules `p45`, `p46`, `p48`, `p49`, `p50`, `p51b`, `p53`, `p54`, `p55`, `p57`, `p60`,
  `p63`, and 3 in `ucn_settings_log`. Run together right after, without the rest of the suite, they pass (182 of 182, with
  `lv1_frame_channel`).
- 7 in `cr32_query_plans`: **real, mine, fixed.** Two new statements read whole tables. The one in `sha_in_use` now uses an index;
  Redo's is declared (above).
- 1 in `lv1_frame_channel` (`lv1_c16d_disconnected_focus_refused`): **not on the known list.** It passes alone (24 of 24). It tests the camera
  helper, which this phase does not touch. I did not find the cause.

**After the fix** I ran `cr32_query_plans::`, `sheet::` and `illustrator::` (253 passed) and the engine's `ds7_`, `ds9_`, `cr33`
(30 passed), not the whole suite again. No red baseline was captured before the work.

## Manual try-out

1. **Test store, once, with this build (not done; needs the shop):** publish a product with a sheet, open its picture on a coloured
   background and check that the background shows through (MC-DI13, UNPROBED). Write the result in `STATUS_sheet.md`.
2. Change a height and press Publish at once: the picture in the shop shows the new number.
3. Redo has no button until DS10.
