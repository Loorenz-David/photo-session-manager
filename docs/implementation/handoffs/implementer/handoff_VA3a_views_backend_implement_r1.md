---
plan: VA3a_views_backend
role: implement
round: 1
state: DONE
date: 2026-12-09
actor: codex gpt-6-sol (U1–U3, most of U4) + claude opus 5.5 (finished U4, closing gate, handoff)
---
# VA3a — The Views backend — implement r1

How this round ran: the runner started Codex (gpt-6-sol). It checkpointed U1, U2 and U3 and wrote most of U4, then ran
out of usage (`[23:04:27] codex out of usage → claude opus`). Claude Opus picked up from the uncommitted U4 tree,
finished U4, ran the closing gate once, fixed what it found, and checked the earlier units' tests against their rows.
Codex's own session log was overwritten when the runner retried, so the U1–U3 judgment calls below are the ones
visible in the code.

## What was built
Nothing new on screen. This milestone is the Views page's backend; the page itself is VA3b.
- **Lines can carry the owner's drawn ends, a distance and a number side**, and a line can be drawn **by example**
  (`{"rule":"example"}`). Old lines are read and written byte for byte as before. The drawing engine pushes a line out
  by `distance` rows, moves its number above, below, left or right, places an example line from the spot map, and
  finds the Across height that puts a gap line at the drawn ends. Until VA5a, an example line on a new piece asks for
  its points ("Show where "Leg gap" goes").
- **A view's example drawing** is made only when asked for. One style call and one check run in a finished `setup`
  run of session 0, with the shot's example photo as input: black and white, at most 1536 px, sent as an owner file,
  so nothing of a session leaves the Mac. The check's findings are kept, never retried. A drawing can also be reused
  for free from the view's kept drawing or from one of the 3 most recent pieces drawn from that shot. Refused before
  any call with no key or at the day limit. A drawing still `generating` at a quit becomes `failed · interrupted`.
  Its cost counts in today's and the month's spending and in the day limit; session 0 is never listed among the
  costliest sessions. One drawing is kept per view and shot.
- **Reads on the example, no AI call:** the outline (512 px rows, for snapping), the lines on the example (stored ends /
  placed by rule / from the kept drawing / none), the rule choice for drawn ends (`rule_for`: outer edges → `extent`,
  an opening → `gap` with the right pick and Across height, repeated parts → `parts`, otherwise `example`), sample
  values (newest valid value per measurement), and the **As published** render with sample numbers or names.
- **Line drafts:** a line drawn but not yet confirmed lives in `dimension_line_drafts`. Research and publish never see
  it. Confirming writes the guide line (Original or set, single or sum, new or a revision) and removes the draft in one
  transaction. A refused write leaves the draft as it was. Moving a confirmed line's ends keeps its id. Removing a
  measurement, a view or a set removes its drafts (a view also takes its example rows).
- **13 commands** (`view_example_*`, `view_lines_on_example`, `view_drafts`, `view_draft_*`, `view_line_move`), their
  TypeScript bindings and `services/viewSetup.ts` wrappers, read-guard classes, `qk.view*` keys, `reads.view*`, and two
  window events (`guide_example_changed`, `guide_drafts_changed`) that refresh the right keys. `view_example_make`
  answers `generating` at once and finishes in the background. Every command answers `research_unavailable` when the
  app has no illustrator.
- Agent guide: architecture, rules, change impact, log lines.

## Tests → criterion rows (56 rows, each with a test at its boundary)
| Row | Test |
|---|---|
| C1(a) | `crates/core/src/domain/dimension_guide.rs` `va3a_tests::va3a_c1a_example_spec_round_trips` |
| C1(b) | `va3a_tests::va3a_c1b_refusals` |
| C1(c) | `va3a_tests::va3a_c1c_old_specs_keep_serialized_shape` |
| C2(a) | `crates/illustrate/tests/engine/va3a_lines.rs` `va3a_c2a_distance_moves_by_rows` |
| C2(b) | `va3a_c2b_number_side_moves_label` |
| C3(a) | `va3a_c3a_example_uses_spot_map` |
| C3(b) | `va3a_c3b_human_overrides_missing_example` |
| C3(c) | `va3a_c3c_spots_ignores_example` |
| C4(a) | `va3a_c4a_across_inverse_hits_drawn_height` |
| C4(b) | `va3a_c4b_across_inverse_refuses_slab` |
| C5(a) | `crates/research/tests/engine/va3a_setup_reads.rs` `va3a_c5a_example_waits_without_spots_call` |
| C5(b) | `va3a_c5b_research_hands_distance_and_side_to_layout` |
| C5(c) | `va3a_c5c_old_rules_map_unchanged` |
| C5(d) | `crates/testkit/tests/suite/illustrator/cr36_guide_lines.rs` `va3a_c5d_service_stores_example_spec` |
| C6(a) | `crates/research/tests/engine/va3a_example.rs` `va3a_c6a_owner_file_has_no_outbound_photo` |
| C6(b) | `va3a_c6b_piece_style_keeps_photo_record` |
| C7(a) | `va3a_c7a_ready_is_style_then_check_in_finished_setup_run` (now also the log line) |
| C7(b) | `va3a_c7b_style_input_is_greyscale_and_bounded` |
| C7(c) | `va3a_c7c_findings_keep_ready_without_retry` |
| C7(d) | `va3a_c7d_style_failure_is_failed_without_check` |
| C8(a) | `va3a_c8a_refusals_create_failed_row_without_run` |
| C8(b) | `va3a_c8b_no_example_photo_refuses_without_row` |
| C9(a) | `va3a_c9a_sources_reference_then_three_recent_pieces` |
| C9(b) | `va3a_c9b_reuse_piece_is_free_and_keeps_sha` (now also the log line) |
| C10(a) | `va3a_c10a_restart_marks_generating_interrupted` |
| C10(b) | `va3a_c10b_each_shot_keeps_its_own_example` |
| C10(c) | `va3a_c10c_changes_do_not_remake_example` |
| C11(a) | `va3a_c11a_setup_cost_counts_but_session_zero_is_not_listed` (now also `day_limit_reached`: a cap equal to the cost refuses, one µ$ more does not) |
| C12(a) | `va3a_setup_reads.rs` `va3a_c12a_outline_scales_to_512_and_preserves_rows` |
| C13(a) | `va3a_c13a_rule_stored_and_none_in_guide_order` |
| C13(b) | `va3a_c13b_kept_reference_supplies_legacy_spot_ends` |
| C13(c) | `va3a_c13c_without_ready_example_every_origin_is_none` |
| C14(a) | `va3a_c14a_outer_edge_and_reverse_keep_the_line_side` |
| C14(b) | `va3a_c14b_gap_across_keeps_height` |
| C14(c) | `va3a_c14c_second_opening_is_nth_two` |
| C14(d) | `va3a_c14d_vertical_and_repeat` |
| C14(e) | `va3a_c14e_unmatched_or_across_extent_becomes_example` |
| C14(f) | `va3a_c14f_same_input_same_spec` |
| C15(a) | `va3a_c15a_latest_valid_value_per_measurement` |
| C16(a) | `va3a_c16a_as_published_draws_sample_and_name_without_call` |
| C16(b) | `va3a_c16b_parts_and_sum_show_sample_totals` |
| C16(c) | `va3a_c16c_sum_with_missing_member_shows_name` |
| C17(a) | `crates/testkit/tests/suite/illustrator/va3a_drafts.rs` `va3a_c17a_drawn_line_is_unplaced_draft_not_guide_line` |
| C17(b) | `va3a_c17b_wrong_dimension_and_off_canvas_end_refuse` |
| C17(c) | `va3a_c17c_moving_end_clears_its_words_and_keeps_proposal` |
| C18(a) | `va3a_c18a_confirm_writes_exact_spec_and_removes_draft` |
| C18(b) | `va3a_c18b_refused_duplicate_keeps_draft` |
| C18(c) | `va3a_c18c_without_measurement_refuses_without_write` |
| C18(d) | `va3a_c18d_set_sum_and_revision_write_the_right_line_atomically` ((i)–(iv) in order) |
| C19(a) | `va3a_c19a_line_move_keeps_id_and_replaces_spec` |
| C20(a) | `va3a_c20a_dimension_view_and_set_delete_their_drafts_and_example` |
| C21(a) | `apps/desktop/src-tauri/src/lib.rs` `w1_writer_command_tests::id2_c29c_illustrator_commands_without_the_engine_answer_research_unavailable` (list gains the 13 commands) |
| C21(b) | `apps/desktop/src/lib/query/__tests__/cr30_read_guard.test.ts` (unchanged, green) |
| C21(c) | `apps/desktop/src/lib/query/__tests__/va3a_bridge.test.ts` `va3a_c21c_reads_use_their_argument_keys` |
| C21(d) | `va3a_bridge.test.ts` `va3a_c21d_events_invalidate_the_example_sources_drafts_and_lines` |
| C21(e) | `lib.rs` `va3a_command_tests::va3a_c21e_make_answers_generating_and_emits_after_finish` (a stub illustrator whose `example_finish` waits on a channel) |

Core mechanisms with unit tests: `GuideLineSpec` validation (C1, in core); `layout`/`place`/`across_height_of` (C2–C4,
engine). C7, C10, C14, C15 and C18 are tested at their service boundary (harness / `TestApp`). No orphan tests.

## Assumptions
- `IllustratorApi` keeps U3's `example_outline(view)` (the view's own shot) and adds `example_outline_for(view, shot)`,
  which the `view_example_outline(view_id, container_id)` command calls. `lines_on_example` reads the example of the
  view's own shot.
- `GuideExampleChanged` is emitted by the commands, not by research, so it is heard once. `view_example_make` emits
  after `example_finish` ends, or at once when `begin` refused. `view_example_use` emits after the reuse.
- `draft_confirm` validates in the service against the effective guide (measurement belongs to it,
  `DimensionAlreadyInView`, the field's allowed rules, Outside place taken → `LinePlaceTaken`, sum members ordered).
  It then writes the line and deletes the draft in one SQLite transaction (`infra/sqlite/guide.rs::draft_commit`).
  Unlike `line_set` on an Across → Outside change, it refuses a taken Outside place instead of moving to the next row.
  A revision that changes the measurement deletes the old line together with its set changes, as `replace` does.
- `view_line_move` recomputes the spec with `rule_for` from the new ends and keeps the line's `row`, `sum_of`,
  `distance` and `number_side`.
- `draft_update` ignores a `state` other than `unplaced` (DR.3). In `DraftPatchDto`, a `null` value clears
  `dimension_id` / `part`, and a missing key leaves them as they are.
- All new DTO fields are snake_case like the app's other DTOs.
- On `guide_example_changed`, the bridge also invalidates `qk.viewOutline(view, shot)` and `qk.viewLines(view, *)`
  (both read the example), beside §4.6's keys.
- U2's rows (C6–C11) are tested on the research harness; no `testkit/…/va3a_examples.rs` file was needed.

## Deviations
- Declared additions made as listed: `GuideLineSpec`/`LineSpec` literals (U1: `illustrate/tests/engine/{cr35_frame,
  cr36_lines, ic1_look, id1_lines, id1_render}.rs`, `testkit/…/{ic2_sets, cr36_guide_lines}.rs`); `ImageEditRequest {
  source: EditSource::Photo(..) }` (U2: `research/tests/engine/id2_calls.rs`, `fakes.rs`, the adapter, `run.rs`); the
  two tables in `p01_storage_identity.rs`; the 13 commands in the `id2_c29c` list.
- **Not declared:** `crates/testkit/tests/suite/cr32_query_plans.rs`. The query-plan check failed at the closing gate
  only because of the declared new tables and U2's runs list: the two tables were added to `SETTLED`, and the
  `research_runs` `ALLOWED` entry's text now has `'setup'`. The pieces query in `example_sources` now starts from
  `dimension_guide_views` (`CROSS JOIN illustrations`, uses `illustrations_view`) instead of scanning `illustrations`.
- Clippy fixes (collapsible `if`s, one range check, a row type alias) in U1–U3 files (`research/illustrator/{place.rs,
  setup.rs}`, `infra/sqlite/guide.rs`, `illustrate/tests/engine/va3a_lines.rs`) and U4's `core/services/
  dimension_guide.rs`. The logic is unchanged.
- Compiler-required by the new `Stage` variants (U2): `research/src/rules/cost.rs`, `adapters/openai/schema.rs`. The
  research runs lists skip `setup` runs (`research/src/store.rs`).
- Tests made to match their rows: C7(a), C9(b) (log line), C11(a) (day limit).
- Closing gate: `cargo test --workspace` ran as two commands, one after the other (`--workspace --exclude psm-testkit`,
  then `-p psm-testkit`), because a command in this session is cut at 10 minutes. Together they run the same tests.

## Files changed (`55da5096..27615f70`, 56 files)
apps/desktop/src-tauri/src/{commands/mod.rs, commands/view_setup.rs (new), lib.rs}; apps/desktop/src/lib/query/{bridge.ts,
keys.ts, readGuard.ts, reads.ts, __tests__/va3a_bridge.test.ts (new)}; apps/desktop/src/services/{bindings.ts (generated),
viewSetup.ts (new)}; crates/core/src/{domain/dimension_guide.rs, events.rs, ports/store.rs, services/dimension_guide.rs};
crates/illustrate/src/{layer.rs, lines.rs}; crates/illustrate/tests/engine/{cr35_frame.rs, cr36_lines.rs, ic1_look.rs,
id1_lines.rs, id1_render.rs, main.rs, va3a_lines.rs (new)}; crates/infra/src/sqlite/{ensure.rs, guide.rs, store.rs};
crates/research/src/{adapters/openai/images.rs, adapters/openai/schema.rs, api_impl.rs, domain.rs, fakes.rs, gateway.rs,
ports.rs, rules/cost.rs, store.rs}; crates/research/src/illustrator/{api.rs, files.rs, mod.rs, place.rs, run.rs, setup.rs
(new)}; crates/research/tests/engine/{id2_calls.rs, main.rs, va3a_example.rs (new), va3a_setup_reads.rs (new)};
crates/testkit/tests/suite/{cr32_query_plans.rs, p01_storage_identity.rs}; crates/testkit/tests/suite/illustrator/
{cr36_guide_lines.rs, ic2_sets.rs, mod.rs, va3a_drafts.rs (new)}; docs/guide/{02_architecture.md,
03_rules_and_principles.md, 04_change_impact.md, 05_working.md}; docs/implementation/plans/VA3a_views_backend.md (Tracker
line, Review log). No mutation probes; no other files touched. This handoff file is left to the runner to commit.

## Checkpoint SHA
In order: U1 `78c6f70f` · U2 `f68a985d` · U3 `0209cef8` · U4 `12588264` · close (query plans, clippy, tracker, review
log) `76fd644e` · tests matched to rows `27615f70` (HEAD; tree clean apart from this handoff).

## Stamp
On the tree of `76fd644e`, one command after the other:
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ok |
| `cargo test --workspace --exclude psm-testkit` | ok: 1,666 passed, 0 failed |
| `cargo test -p psm-testkit` | first run 2,304 passed, **9 failed** (all `cr32_query_plans::`: new tables not classified, the `setup` runs list's stale `ALLOWED` text, a scan in `example_sources`). Fixed (see Deviations); re-ran only the failing files and the ones the fix touched: `-- cr32_query_plans:: illustrator:: p01_` 170 passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | first run red (collapsible `if`s, a range check, a complex type); fixed; clean |
| `cargo fmt --all -- --check` | ok |
| `cd apps/desktop && npm run typecheck` | ok |
| `npm test` | 283 files, 2,036 tests passed |
After the clippy fixes, re-ran the touched areas: `cargo test -p psm-research --test engine -- va3a_ cr36_ id2_` (120
passed), `cargo test -p psm-illustrate --test engine va3a_` (7), `cargo test -p psm-core --lib dimension_guide` (17).
After `27615f70`: `cargo test -p psm-research --test engine -- va3a_` 31 passed; `cargo clippy -p psm-research
--all-targets -- -D warnings` clean. Pre-existing failures: none.

## Manual try-out
Nothing new is on screen after this milestone, and the old views editor still works. On the work Mac, with its real data:
1. Open Settings → Dimensions → a view in the old views editor: its lines are as before. In a session, make a piece's
   drawing: it is drawn as before.
2. Settings → AI spending: no new cost (nothing in this milestone makes an example drawing by itself).
(The Views page that uses this backend comes in VA3b; its try-out makes the first example drawing, about 3¢.)

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
