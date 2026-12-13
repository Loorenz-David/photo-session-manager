---
plan: MTC1_corrections_backend
role: implement
round: 1
state: DONE
date: 2026-12-12
actor: codex
---

# What was built

The measuring run now supplies each view's ready example drawing and placed lines in one read. The Mac gets a file path; the phone gets a run-scoped URL and serves the original PNG with sha-keyed immutable caching. A step points to its view and line. The old per-step drawing and lines routes are gone. Every step now carries a measured mark derived from the same rule as the total and Done count. For a list without a count field, the run's answer survives leaving and returning to the step, ahead of the stored-list length. The earlier checkpoint made the production T1M connect directly without a sync window; explicit memory-request mode still emits sync.

## ⚠ OWNER DECISIONS REQUIRED (0)

None.

## Tests → criterion rows

| Row | Boundary test and exact assertion |
|---|---|
| C1(a) | `mtc1_c1a_run_drawings_are_view_examples_with_placed_lines`: two views in order, first ready file 100×80, points equal `lines_on_example`, second no drawing and its line listed. The thin Mac command returns this read through its DTO. |
| C1(b) | `mtc1_c1b_run_uses_the_items_guide_set_points`: the matching set's moved ends, including x = 0.11, are returned. |
| C1(c) | `mtc1_c1c_steps_point_to_their_view_and_line`: first three steps name matching view lines; the list step with no line has null drawing. |
| C1(d) | `mtc1_c1d_phone_gets_the_same_views_and_cached_example_file`: phone view points and URL, two byte-identical file reads with immutable cache, both retired routes 404. |
| C2(a) | `mtc1_c2a_stored_list_length_is_the_count`: stored two-entry list counts as measured and contributes to the total while another step is current. |
| C2(b) | `mtc1_c2b_answer_survives_step_changes_and_partial_list`: answer 2 wins over one stored entry on return, no renewed question, entry 2 current. |
| C2(c) | `mtc1_c2c_count_field_wins_over_stored_list`: field count 3 wins over two entries, step unmeasured. |
| C3 | `mtc1_c3_snapshot_marks_only_the_empty_step`: four measured flags and empty count 1 in the run, emitted Mac event, paired phone GET and phone socket. |
| C4(a) | `mtc1_c4a_production_connects_without_a_sync_window` in `mt5_reekon.rs`: Connecting, battery 82, Connected; no sync. |
| C4(b) | `mtc1_c4b_live_press_immediately_after_subscribe_writes_step_one` in `mt5_reekon.rs`: press after subscribe writes step one and does not show memory loading. |
| C4(c) | `mt5_c5a_connect_sequence` in `mt5_reekon.rs`: manual mode still emits sync. |

## Assumptions

- A separate drawings read is appropriate because its source does not change during a run. The existing illustrator API is the port for the ready example and `lines_on_example`.
- The phone uses the original PNG, with a run-scoped relative URL. Its UI appends the pairing token when loading the image. No resized copy is kept.
- `StepDrawing.view_name` remains in the snapshot until MTC2/MTC3 replace the existing screens; the new read supplies the name per view.
- The per-step answer map remains in memory for the open run; the snapshot serializes the resulting count, not the map.

## Deviations

- `master_plan_tape.md` gained the MTC1 naming entry requested by its own amendment log, outside U1's enumerated file list.
- `apps/desktop/src/features/measuring/__tests__/fixtures.ts` gained required `measured` construction after the generated binding made it mandatory.
- The closing gate exposed two stale prior test fixtures: `mt_tests.rs` used 1,203,500 µm while asserting 121 cm despite D44 rounding, and `tape_check_bin.rs` expected the retired `--no-request` flag. Their inputs were corrected and each failing test target rerun.
- `mt3_phone.rs` C8(a)–(d) tests and their unused illustration fixture were removed because D46 explicitly retires per-step rendering and the kept-reference fallback. MTC1 C1(d) covers the new phone routes.
- To obey the launch wrapper's one-checkpoint rule, the closing gate preceded this continuation checkpoint.

## Files changed

Continuation checkpoint: `crates/core/src/domain/measuring.rs`, `mechanisms/measuring.rs`, `services/measuring.rs`; `crates/integrations/src/lib.rs`, `phone/measuring.rs`, `phone/routes.rs`, `tests/tape_check_bin.rs`; `apps/desktop/src-tauri/src/commands/measuring.rs`, `src/lib.rs`, `src/mt_tests.rs`; `apps/desktop/src/services/bindings.ts`, `src/features/measuring/__tests__/fixtures.ts`; `crates/testkit/tests/suite/tape/mt3_phone.rs`, `mtc1_corrections.rs`; `docs/guide/02_architecture.md`, `04_change_impact.md`; `docs/implementation/master_plan_tape.md`, `plans/MTC1_corrections_backend.md`. This handoff is runner-owned after the checkpoint. Earlier checkpoint `1d2502f5` contains the direct-connect adapter and the first count tests.

## Checkpoint SHA

Unit 1 prior partial checkpoint: `1d2502f5`. Unit 1 continuation checkpoint: `29d35ae4`.

## Stamp

| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite tape::` | 131 passed. |
| `cargo test -p psm-testkit --test suite illustrator::` | 144 passed. |
| `cargo test -p psm-integrations --lib measuring` | 18 passed. |
| `cargo check --workspace` | Passed. |
| `cd apps/desktop && npm run build` | Initial typecheck failed on a missing `measured` in the UI fixture; fixed and rerun passed. |
| `cargo test --workspace --no-fail-fast` | One full run: 2677/2682 suite tests passed, with five `cr18_smooth_updates` /bin/ps sandbox failures; three `psm-illustrate` Vision ANE sandbox failures; two stale prior test expectations identified and corrected. |
| `cargo test -p psm-desktop mt_tests::mt1_c20b_the_development_press_writes_live_and_a_stored_one_nothing` | 1 passed after fixture correction. |
| `cargo test -p psm-integrations --test tape_check_bin` | 2 passed after flag correction. |
| `cargo clippy --workspace --all-targets -- -D warnings` | Initial two MTC1 test-style diagnostics fixed; rerun passed. |
| `cargo fmt --all -- --check` | Passed. |
| `cd apps/desktop && npm run typecheck` | Passed. |
| `cd apps/desktop && npm test` | 320 files, 2283 tests passed. |
| `cargo test -p psm-testkit --test suite tape::mtc1_corrections::` | 8 passed after final phone URL/socket assertions. |
| `cargo clippy -p psm-integrations -p psm-testkit --all-targets -- -D warnings`; `cargo fmt --all -- --check` | Passed after final targeted changes. |
| `cd apps/desktop && npx vitest run src/features/measuring` | 5 files, 34 tests passed. |

SANDBOX-ONLY: `psm-illustrate --test engine`: `ic4_c4c_vision_scaled_mask`, `ic4_c4d_vision_empty_corner`, `id1_c2b_vision_cutout` (Apple Vision ANE model unavailable); `psm-testkit --test suite`: `cr18_c6a`, `cr18_c6b`, `cr18_c7b`, `cr18_c7c`, `cr18_c7f` (sandbox denies /bin/ps). The orchestrator runs the full gate outside the sandbox.

## Manual try-out

1. On a scratch item with a Dimensions guide, make a view's example drawing in Settings › Views and place two measurement lines on it. Arm a measuring run. The Mac's `measuring_drawings_get` read returns that PNG path, size, and placed line points; the paired phone's `/api/phone/v1/measuring/drawings` gives the same view and points plus its image URL. The new screens arrive in MTC2/MTC3.
2. On a list dimension without a count field, answer 2, record one length, switch steps, then return. Entry 2 stays ready and the count stays 2. A stored two-entry list is marked measured even when another step is current.
3. Connect the real T1M, arm Width, and press immediately. Width fills while tape status says Connected. The app does not show “Tape memory still loading.”
