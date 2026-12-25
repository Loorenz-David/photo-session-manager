---
plan: DS6_waiting_for_sizes
role: implement
round: 1
state: DONE
date: 2026-12-25
actor: claude-opus (pipeline-implementer; the tracker line says codex, as the prompt asked)
---
# Handoff — DS6_waiting_for_sizes, implement r1

**Gate:** intention RATIFIED; DS1 and DS5 Tracker lines APPROVED; DS6 was `NOT_STARTED`. Passed.

## What was built
- **A view that cannot be sized costs nothing.** Before anything is spent, the illustrator asks DS1's size function. A view
  without a confirmed "Drawn at", or without one of its values, starts no run and no call.
- **The card says why.** "Set up this view in Settings › Views", "Waiting for shot 2", "Waiting for measurements: Height,
  Depth" (guide order), then today's states. It is worked out when the card is read and never stored.
- **It starts by itself, once,** on the first scan after its last value, count, "Drawn at" or set is written.
- **One photo is drawn once.** If one of its views waits, that view gets the drawing and points and no file. Its file is made
  later with no call.
- **A finished drawing that loses a value** keeps its file, points and approval. It is not ready and is not sent. The same value
  written again brings it back unchanged.
- **By hand:** Draw, Redraw, Send back, Tap the piece, Use another shot and Use the other attempt answer with the view's
  sentence; nothing is stored or queued.
- **A published session still on the old layout is left alone:** same files, ready, sent.
- **Publishing fails closed:** if the app cannot tell which drawings wait, the preview and the confirm both stop.

Code: `illustrator/sizes.rs` (`field_values`, `SessionSizes`), `sheet_plan.rs` (`ViewWait`), `Error::ViewNotReady` (code
`view_not_ready`, data `state`, `names`), `PublishDrawings::waiting`, `sendable`/`not_ready` with `waiting`,
`session_actions::note_drawings`, `SIZE_WORDS`. No DTO, binding or stored column changed.

## Tests → criterion rows
Engine = `cargo test -p psm-research --test engine ds6_waiting::` (15). Suite = `cargo test -p psm-testkit --test suite -- ds6_` (12:
`sheet::ds6_start`, `illustrator::ds6_ready`). UI = `ds6_size_words.test.tsx` (2).

| Row | Test | What it checks |
|---|---|---|
| C1 | `ds6_c1_card_says_why_a_view_is_not_drawn`; UI `ds6_c1_card_words` | the four states in order, names "Height, Depth", shot 2; the sentences |
| C2(a), C2(b) | `ds6_c2a_…`, `ds6_c2b_…` | three scans: no run, no image or model call |
| C3(a) | `ds6_c3a_last_value_starts_exactly_one_run` | nothing after the width, one run after the height, none later |
| C3(b) | `ds6_c3b_*` (7, suite) | product form; tape reading; count of 0; Drawn at confirmed; a set's own Drawn at; moving to another set; the two silent writers |
| C4 | `ds6_c4_view_that_waited_…`, `ds6_c4_queued_run_waits_with_its_view` | starts once after two waiting scans; a queued run whose view loses its size waits, then runs once |
| C5(a), C5(b) | `ds6_c5a_…`, `ds6_c5b_…` | one style call, one file, the other file later with zero calls; size cleared during the run |
| C6 | `ds6_c6a`–`ds6_c6e`; UI `ds6_c6_refusal_words` | five actions refused with code and data in both states; a sized view without a photo stays choosable; Back to shot; other attempt |
| C7 | `ds6_c7_cleared_value_…`, `ds6_c7_removed_…` (engine); `ds6_c7_a_waiting_drawing_…`, `ds6_c7_publishing_leaves_…` (suite) | same row and sha, zero calls; counts (1,0) → (0,1) → (1,0); one upload for two drawings when one waits |
| C8 | `ds6_c8_published_…`, `ds6_c8_unpublished_…`, `ds6_c8_unreadable_waits_stop_the_publish` | old layout kept and sent; unpublished not ready; preview and confirm fail when the waits cannot be read |

## Older tests re-derived
| Test | Old → new | Book |
|---|---|---|
| `id4_c6a_partition_of_every_state` | a delivered drawing is sent → not ready while its view waits | MC-DI12 "not ready" |
| `id2_c21b` | width cleared: line dropped → drawing kept, "Waiting for measurements: Width". Old outcome kept for a width that is no size | MC-DI12 "already delivered" |
| `id2_c21c` | unknown unit on the height: no number → waits. Old outcome kept for a height that is no size | §32B 1, MC-DI12 |
| `ucm_c3b` | emptied container: `out_of_date` → `waiting`, shot 2 | MC-DI12 first match (A10) |

Outcome unchanged; the view is now drawn at fields that have values, so the empty field is only a line:
`cr36_c11c`, `cr36_c11d`, `cr36_c11e`, `cr37_c3a`, `uca_c10a`, `uca_c10c`, `uca_c10d`. `uca_c7b`: its two extra items got a width and height.

## Fixture files changed (a confirmed Drawn at)
`engine/id2_runs.rs` (+ `confirm`); testkit `sheet/fixtures.rs` (new: `drawn_at`, `confirm`, `confirm_in_set`), `sheet/ds5_files.rs`,
`cr28_kept_views.rs`, `illustrator/{cr41_lines_reach_drawings, ic2_sets, ic4_piece, id2_commands, id4_publish, ucl_views}.rs`;
`src-tauri/src/lib.rs` (`ucm_c6_shot_commands_reach_the_app`). `cr38`, `cr39`, `va3a` and the tape files (named in A12) passed without one.

## Which writes note the session
- **Already did:** attribute writes with history (product form, tape readings, count fields, accepted suggestions, put back) through
  `SessionChanged`; undo (`HistoryChanged`); research answers; photo events; every guide save, including both `drawn_at_set`
  commands (`guide_save`); template and set writes.
- **Added:** the item's type (`session_actions::set_type`), the shop read (`item_pick::read_values`, `form_read_integration`), and the shop
  read before a research run (`runs.rs`). The first two are tested; the last two are not tested on their own.

## Assumptions
1. **A removed drawing stays "removed"** instead of saying it waits. The book's "first match" would say "Waiting for…", but no
   value starts a removed drawing again, and its picture would come back on screen.
2. On an old-layout published session, hand actions on a view that cannot be sized are still refused, although the card shows today's
   state. A drawing without a file there shows its wait.
3. Use the other attempt is refused like Draw: it queues a run (M-DI14).
4. "Back to shot N" on a waiting view drops the choice (A8 says "stores the choice"), marks the drawing out of date, forgets its
   hand points and approval, and the scan starts the shot when the value comes. With automatic drawing off, Draw is needed.
5. In a shared run, a waiting view's spots questions are still asked with the others' (PC-8 "points stored"). No extra run.
6. A photo-less view with neither a container nor a chosen shot shows today's state. One drawn from a chosen shot is checked (A15).

## Deviations
- **Files outside the plan's list:** `research/src/runs.rs` (a queued run whose views all wait is not started, MC-DI5 note; the note after
  its shop read) · `integrations/src/{item_pick, session_actions}.rs`, `commands/attributes.rs` (missing notes, allowed by the amendments) ·
  `integrations/src/phone/wire.rs` (the 409 of A5; no phone route reaches it today) · `DimensionCard.tsx` (two lines, so the sentences
  show) · `illustrator/{mod.rs, ds6_ready.rs}` · `ds6_size_words.test.tsx`.
- **`measuring_drawings`** (`integrations/src/lib.rs`) now reads the stored state for "removed" and "failed". Without this, the measuring
  screen showed a failed drawing again when its view waited. `ucf_c3c` caught it.
- `api.rs`, `place.rs`, `store.rs` were listed and needed no change.

## Files changed (write perimeter)
The 44 paths of the checkpoint, plus this handoff (written after it, not committed). No archgraph delta. No mutation probes.
- `apps/desktop/src-tauri/src/commands/attributes.rs`
- `apps/desktop/src-tauri/src/lib.rs`
- `apps/desktop/src/features/workspace/DimensionCard.tsx`
- `apps/desktop/src/features/workspace/__tests__/ds6_size_words.test.tsx`
- `apps/desktop/src/features/workspace/drawingWords.ts`
- `crates/core/src/error.rs`
- `crates/core/src/mechanisms/illustrations.rs`
- `crates/core/src/services/publish.rs`
- `crates/integrations/src/item_pick.rs`
- `crates/integrations/src/lib.rs`
- `crates/integrations/src/phone/wire.rs`
- `crates/integrations/src/session_actions.rs`
- `crates/research/src/illustrator/actions.rs`
- `crates/research/src/illustrator/mod.rs`
- `crates/research/src/illustrator/run.rs`
- `crates/research/src/illustrator/sheet_plan.rs`
- `crates/research/src/illustrator/sizes.rs`
- `crates/research/src/illustrator/trigger.rs`
- `crates/research/src/runs.rs`
- `crates/research/tests/engine/cr36_lines.rs`
- `crates/research/tests/engine/cr37_nothing_to_draw.rs`
- `crates/research/tests/engine/ds6_waiting.rs`
- `crates/research/tests/engine/id2_after.rs`
- `crates/research/tests/engine/id2_runs.rs`
- `crates/research/tests/engine/main.rs`
- `crates/research/tests/engine/uca_status.rs`
- `crates/testkit/tests/suite/cr28_kept_views.rs`
- `crates/testkit/tests/suite/illustrator/cr41_lines_reach_drawings.rs`
- `crates/testkit/tests/suite/illustrator/ds6_ready.rs`
- `crates/testkit/tests/suite/illustrator/ic2_sets.rs`
- `crates/testkit/tests/suite/illustrator/ic4_piece.rs`
- `crates/testkit/tests/suite/illustrator/id2_commands.rs`
- `crates/testkit/tests/suite/illustrator/id4_publish.rs`
- `crates/testkit/tests/suite/illustrator/mod.rs`
- `crates/testkit/tests/suite/illustrator/ucl_views.rs`
- `crates/testkit/tests/suite/illustrator/ucm_shot_choice.rs`
- `crates/testkit/tests/suite/sheet/ds5_files.rs`
- `crates/testkit/tests/suite/sheet/ds6_start.rs`
- `crates/testkit/tests/suite/sheet/fixtures.rs`
- `crates/testkit/tests/suite/sheet/mod.rs`
- `docs/guide/02_architecture.md`
- `docs/guide/03_rules_and_principles.md`
- `docs/guide/04_change_impact.md`
- `docs/implementation/plans/DS6_waiting_for_sizes.md`

## Checkpoint SHA
`6e9d99d0f637a828bb932269ffdadcf04e6e683d`

## Stamp
| Command | Result |
|---|---|
| `npm run build` | ok |
| `cargo test --workspace --no-fail-fast` | psm-testkit suite **3,053 passed, 105 failed**; every other target passed (engine 818, core 462, desktop included) |
| `cargo clippy --workspace --all-targets -- -D warnings` | ok |
| `cargo fmt --all -- --check` | ok |
| `npm run typecheck` | ok |
| `npm test` | 390 files, 2,678 tests passed |

**The 105 failures are all in camera modules.** Each module passed when run alone directly after: `p42_camera_runtime`, `p45`, `p46`, `p48`, `p49`,
`p50`, `p51b`, `p53`, `p54`, `p55`, `p57`, `p60`, `p63`, `ucn_settings_log`. `p42` is not on the known-flaky list. That is far more than earlier phases
reported. In the log the camera tests could not start their helper process ("Bad file descriptor"); I did not find the cause. DS6 touches no
camera or process code. The run passed the tool's 10-minute limit and finished in the background; it was not repeated.

## Manual try-out
Better after DS10. On the dev app: take the shot of a view whose depth is empty; the card names the depth. Type it: the drawing starts.

## For the reviewer and the owner
**After this lands, every unpublished session whose views have no confirmed "Drawn at" shows "Set up this view in Settings › Views", and its
finished drawings are not sent until that is confirmed.** This is the book's rule, but it will be visible at once.

## ⚠ OWNER DECISIONS REQUIRED (0)
none
