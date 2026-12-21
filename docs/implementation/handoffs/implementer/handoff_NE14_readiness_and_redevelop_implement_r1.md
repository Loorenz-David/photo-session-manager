---
plan: NE14_readiness_and_redevelop
role: implement
round: 1
state: DONE
date: 2026-12-21
actor: codex
---

# What was built

Native development now records the time to the first adjusted preview, interactive render time,
complete output render time, and terminal develop failures. The readiness report shows progress
against M-ND1…M-ND4, the most recent camera's calibration, and the photographer's comparison mark;
it never switches the development source. A change to a pass emits `readiness_changed`.

Re-develop now accepts a session or selected photos, acts only on native photos, refreshes the
stored engine and pins under MC-ND9, queues changed previews at background priority, and records
one undo step. A RAW decoder change remakes default framing or flags user framing for geometry
review. An engine change without the person's action leaves photos alone.

# Tests → criterion rows

| Criterion | Test |
|---|---|
| NE14·C1(a) | `native::ne14_readiness::c1a_first_native_preview_records_arrival_delay_once` (1300 ms, one row) |
| NE14·C1(b) | `native::ne14_readiness::c1b_interactive_and_output_render_timings_are_recorded` (90 ms and 2100 ms) |
| NE14·C1(c) | `native::ne14_readiness::c1c_terminal_native_failure_is_counted_once_and_health_names_file` |
| NE14·C2(a) | `services::readiness::tests::c2a_coverage_needs_files_days_and_no_failure` |
| NE14·C2(b) | `services::readiness::tests::c2b_calibration_thresholds_and_missing` |
| NE14·C2(c) | `services::readiness::tests::c2c_p95_threshold_and_sample_floor` |
| NE14·C2(d) | `services::readiness::tests::c2d_nearest_rank_p95` |
| NE14·C3(a) | `native::ne14_readiness::c3a_mark_changes_report_and_event_without_switching_source` (four pass transitions, four events, settings bytes unchanged) |
| NE14·C4(a) | `native::ne14_readiness::c4a_session_redevelop_refreshes_following_look_pinned_and_pinned` |
| NE14·C4(b) | `native::ne14_readiness::c4b_changed_pinned_hash_dirties_its_session_but_equal_following_does_not` |
| NE14·C4(c) | `native::ne14_readiness::c4c_capture_one_photo_in_selection_is_untouched` |
| NE14·C4(d) | `native::ne14_readiness::c4d_visible_preview_precedes_redevelop_background_batch` |
| NE14·C5(a) | `native::ne14_readiness::c5a_decoder_change_remakes_default_and_flags_user_framing` |
| NE14·C5(b) | `native::ne14_readiness::c5b_decoder_change_without_redevelop_leaves_photos_and_files_alone` |
| NE14·C6(a) | `native::ne14_readiness::c6a_redevelop_selection_is_one_undo_step_and_restores_recipe` |

# Assumptions

- Keep the newest 5,000 measure rows, as the plan delegates.
- Count distinct local calendar days with a first native preview up through today.
- A successful retry is not a failure; a render failure is terminal after eight attempts. A
  missing RAW hash remains a wait and does not exhaust that limit.
- The output time spans RAW rendering, framing, encoding and file commit. Cache hits add no sample.

# Deviations

- `crates/integrations/src/lib.rs` was necessary to bind `ReadinessService` to the App and lane;
  `crates/integrations/src/develop/render.rs` was necessary to time the complete output render.
  The plan's expected-file list did not name either existing file.
- The tracker is `IMPLEMENTING`, not `IMPLEMENTED`: the full Rust gate stopped in the Apple
  engine test program on a Core Image context failure that is not one of the wrapper's named
  sandbox exceptions. No code change in this phase touches the Apple engine.

# Files changed

`apps/desktop/src-tauri/src/commands/develop.rs`, `apps/desktop/src-tauri/src/lib.rs`,
`apps/desktop/src/lib/query/bridge.ts`, `apps/desktop/src/lib/query/keys.ts`,
`apps/desktop/src/lib/query/readGuard.ts`, `apps/desktop/src/lib/query/reads.ts`,
`apps/desktop/src/services/bindings.ts`, `apps/desktop/src/services/develop.ts`,
`crates/core/src/domain/develop.rs`, `crates/core/src/events.rs`,
`crates/core/src/ports/develop.rs`, `crates/core/src/services/develop.rs`,
`crates/core/src/services/mod.rs`, `crates/core/src/services/readiness.rs`,
`crates/infra/src/sqlite/develop.rs`, `crates/infra/src/sqlite/ensure.rs`,
`crates/integrations/src/develop/mod.rs`, `crates/integrations/src/develop/render.rs`,
`crates/integrations/src/lib.rs`, `crates/testkit/tests/suite/native/mod.rs`,
`crates/testkit/tests/suite/native/ne14_readiness.rs`, `docs/guide/02_architecture.md`,
`docs/implementation/plans/NE14_readiness_and_redevelop.md`; this handoff is left for the runner.

# Checkpoint SHA

`e4757529` — `CHECKPOINT (not approved): NE14 readiness and Re-develop`.

# Stamp

| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite native::ne14_readiness::` | 11 passed, 0 failed on the checkpoint code |
| `cargo test -p psm-core services::readiness::tests:: --lib` | 4 passed, 0 failed |
| `cargo test -p psm-desktop export_bindings --lib` | passed; generated bindings committed |
| `npx vitest run src/lib/query/__tests__/ne5_bridge.test.ts src/lib/query/__tests__/cr30_read_guard.test.ts` | 16 passed |
| `cargo test --workspace` | **failed** in `psm-apple-engine --test engine`: 19 tests panicked at `objc2-core-image ... CIContext.rs:269: unexpected NULL returned from +[CIContext contextWithOptions:]`. The workspace command stopped before the app suite. This failure is outside the wrapper's enumerated exceptions; the orchestrator must run the full gate outside the sandbox or investigate it. |
| `cargo clippy --workspace --all-targets -- -D warnings` | passed after fixing phase-local lint errors |
| `cargo fmt --all -- --check` | passed |
| `npm run typecheck` | passed |
| `npm test` | 361 files, 2,502 tests passed |
| `git diff --check` | passed |

# Manual try-out

1. Run `cargo test -p psm-testkit --test suite native::ne14_readiness::`; all 11 tests should pass.
2. Use the app for a few native photos. Their arrival and output timings enter the readiness
   report, whose card is scheduled for NE15.

# ⚠ OWNER DECISIONS REQUIRED (0)

None.

# Orchestrator note (2026-12-21, gate run outside the sandbox)

The implementer's sandbox cannot create a Core Image context, so the orchestrator ran
`PSM_APPLE_TESTS=1 cargo test --workspace` outside it on the checkpoint. The Apple engine tests pass there. State set to
DONE so the review runs; the reviewer must treat these gate failures as findings of this phase:

- `p01_storage_identity::c1a_open_creates_all_domain_columns`: the new table `develop_measures` is not in the test's
  expected table and column lists.
- `cr32_query_plans::cr32_c1c_every_table_classified_once`: `develop_measures` is classified neither GROWING nor SETTLED.
- `cr32_query_plans` (c1a and the rest of the module): one finding, a full scan of `photo_develop` in
  `crates/infra/src/sqlite/develop.rs`:
  `SELECT d.raw_info FROM photo_develop d JOIN photos p ON p.id=d.photo_id WHERE d.raw_info IS NOT NULL ORDER BY
  p.created_at DESC,p.id DESC LIMIT 1` (needs an index-backed plan or an allowed-list entry with its reason).

The camera suites (`p50`, `p51b`, `p54`, `p55`, `p57`, `p60`, `p63`, `ucn_settings_log`) also failed in that loaded run but
pass when re-run on their own in the foreground (58 passed); they are the known load-sensitive tests, not this phase's.
