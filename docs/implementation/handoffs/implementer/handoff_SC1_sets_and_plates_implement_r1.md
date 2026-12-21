---
plan: SC1_sets_and_plates
role: implement
round: 1
state: DONE
date: 2026-12-21
actor: codex
---

# SC1 sets and plates — implement handoff

## What was built

A studio set now owns one current wide plate. The photographer can arm Retake wide plate for the active session from the Mac command or a paired phone, cancel it, and read its state. The next qualifying exposure becomes a hashed, app-owned plate copy while its source RAW stays in place. It never becomes an item photo or advances the current/template shot. Hook, watcher, startup scan, delivery-first and crash-before-copy paths converge on the same plate. Rename, activation, supersession, events, command bindings, phone routes and feed, and guide entries are included.

This continues the interrupted implementation checkpoint b13cb465. No production code was changed in this continuation.

## Tests → criterion rows

| Criterion row | Boundary test and exact assertion |
|---|---|
| C1(a) | ne_tests::sc1::sc1_c1a_retake_wide_plate_arms_the_active_set_once; sc1_c1a_arming_another_session_is_refused. |
| C1(b) | ne_tests::sc1::sc1_c1b_a_second_arm_ends_the_first. |
| C1(c) | sc1_c1c_the_arm_holds_until_ten_minutes; sc1_c1c_cancel_ends_the_arm; sc1_c1c_another_active_session_ends_the_arm; sc1_c1c_back_to_the_first_session_the_next_exposure_is_a_photo; core studio_cleanup arm tests. |
| C1 rename/activation amendment | ne_tests::sc1::sc1_c1a_a_rename_persists_and_one_set_is_active. |
| C2(a) | sc1_c2a_the_armed_exposure_becomes_the_wide_plate_and_no_photo. |
| C2(b)(i–iv) | sc1_c2b_i_hook_first; sc1_c2b_ii_watcher_first; sc1_c2b_iii_only_the_startup_scan_after_a_kill; sc1_c2b_iv_the_file_before_its_exposure_report. |
| C2(c) | sc1_c2c_the_tether_takes_the_first_raw_stable_after_arming. |
| C3(a) | sc1_c3a_the_plate_is_not_a_shot; sc1_c3a_untemplated_the_plate_is_not_incoming. |
| C4(a) | sc1_c4a_the_copy_holds_the_raws_bytes_and_the_raw_stays. |
| C4(b) | sc1_c4b_a_copy_interrupted_by_a_kill_is_made_once. |
| C5(a) | sc1_c5a_the_newest_wide_plate_is_the_sets_and_the_older_is_superseded; core studio_cleanup current_plate tests. |
| C5(b) | sc1_c5b_the_app_writes_only_wide_plates_and_shot_is_reserved. |
| C5(c) | sc1_c5c_the_outcome_check_is_widened_keeping_rows_and_indexes. |
| C6(a) | sc1_c6a_after_ten_minutes_the_exposure_is_a_photo. |
| C6(b) | sc1_c6b_after_cancel_the_exposure_is_a_photo. |
| C7(a) | sc1_c7a_the_phone_arms_the_same_wide_plate. |
| C8(a) | cr30_read_guard.test.ts: 15 tests pass, including the new service and phone exports in their classes. |

The SC1 tests are in crates/testkit/tests/suite/native/sc1_plates.rs unless a different file is named.

## Assumptions

- Arming uses exposed_at ≥ armed_at. A delivery before its late exposure uses completed_at ≥ armed_at. Expiry is lazy on read; a new arm closes an already expired arm with ended_by = expired.
- Plate extensions are lower-case. captured_at follows MC-2 rule 0. The source hash is available before the arrival transaction.
- The newest consumed exposure arm chooses the plate's set; otherwise the active set does. An arm ends on a session switch in the store, with the system clock because that store has no injected clock.
- The plate freezes its item folder key like a photo. A session switch emits studio_changed when it ended an open arm.
- StudioService is constructed on demand, and the general app job runner handles plate_copy.
- The camera focal length uses raw_info.f35, the available 35 mm-equivalent value.

## Deviations

- NoActiveSet is omitted per amendment L16 because SC1 has no operation that can raise it.
- phone/query.ts and camera/runtime.rs stayed unchanged because the route and exposure store hooks provide the needed behavior.
- Compiler-required and existing-contract test edits beyond the initial perimeter are recorded in the SC1 Review log: cr32_clearing.rs, cr32_query_plans.rs, lv2_phone_http.rs, cr23_session_actions.rs, cr24_phone_start.rs, tape/mt3_phone.rs, and the phone prediction fixture. These align the new arrival return shape, table classification, feature list and feed shape.

## Files changed

The implementation checkpoint b13cb465 changed these paths; this continuation additionally changed the plan Review log and this handoff:
- apps/desktop/src-tauri/src/commands/mod.rs
- apps/desktop/src-tauri/src/commands/studio.rs
- apps/desktop/src-tauri/src/lib.rs
- apps/desktop/src-tauri/src/ne_tests.rs
- apps/desktop/src/lib/query/bridge.ts
- apps/desktop/src/lib/query/keys.ts
- apps/desktop/src/lib/query/readGuard.ts
- apps/desktop/src/lib/query/reads.ts
- apps/desktop/src/phone/__tests__/fixtures/prediction_cases.json
- apps/desktop/src/phone/api.ts
- apps/desktop/src/services/bindings.ts
- apps/desktop/src/services/studio.ts
- crates/core/src/domain/camera.rs
- crates/core/src/domain/mod.rs
- crates/core/src/domain/studio.rs
- crates/core/src/events.rs
- crates/core/src/mechanisms/mod.rs
- crates/core/src/mechanisms/studio_cleanup.rs
- crates/core/src/ports/mod.rs
- crates/core/src/ports/store.rs
- crates/core/src/ports/studio.rs
- crates/core/src/services/arrival.rs
- crates/core/src/services/camera_ledger.rs
- crates/core/src/services/current_shot.rs
- crates/core/src/services/mod.rs
- crates/core/src/services/phone_view.rs
- crates/core/src/services/sessions.rs
- crates/core/src/services/studio.rs
- crates/infra/src/ftp/session.rs
- crates/infra/src/media_store.rs
- crates/infra/src/paths.rs
- crates/infra/src/sqlite/ensure.rs
- crates/infra/src/sqlite/mod.rs
- crates/infra/src/sqlite/store.rs
- crates/infra/src/sqlite/studio.rs
- crates/integrations/src/lib.rs
- crates/integrations/src/phone/mod.rs
- crates/integrations/src/phone/routes.rs
- crates/integrations/src/phone/studio.rs
- crates/integrations/src/phone/wire.rs
- crates/integrations/src/studio/mod.rs
- crates/testkit/tests/suite/cr23_session_actions.rs
- crates/testkit/tests/suite/cr24_phone_start.rs
- crates/testkit/tests/suite/cr32_clearing.rs
- crates/testkit/tests/suite/cr32_query_plans.rs
- crates/testkit/tests/suite/lv2_phone_http.rs
- crates/testkit/tests/suite/native/mod.rs
- crates/testkit/tests/suite/native/sc1_plates.rs
- crates/testkit/tests/suite/p01_storage_identity.rs
- crates/testkit/tests/suite/tape/mt3_phone.rs
- docs/guide/02_architecture.md
- docs/guide/04_change_impact.md
- docs/implementation/plans/SC1_sets_and_plates.md
- docs/implementation/handoffs/implementer/handoff_SC1_sets_and_plates_implement_r1.md

## Checkpoint SHA

- Implementation WIP checkpoint: b13cb465.
- Closing CHECKPOINT commit: the commit containing this handoff and the plan's closing verification note (SHA reported in final chat; self-reference is intentionally omitted from the committed file).

## Stamp

| Command | Result |
|---|---|
| cargo test -p psm-testkit --test suite -- native::sc1_plates:: | PASS 20/20. |
| cargo test -p psm-testkit --test suite -- p01_storage_identity:: | PASS 20/20. |
| cargo test -p psm-testkit --test suite -- cr32_query_plans:: | PASS 22/22. |
| cargo test -p psm-core studio_cleanup:: | PASS 4/4. |
| cargo test -p psm-desktop sc1:: | PASS 4/4. |
| npx vitest run src/lib/query/__tests__/cr30_read_guard.test.ts | PASS 15/15. |
| npm run build | PASS. |
| cargo test --workspace --no-fail-fast | RED in this sandbox: 46 application-suite tests failed, 3 psm-illustrate Vision tests failed, and optional psm-apple-engine framework tests failed because this runner inherited PSM_APPLE_TESTS=1. All SC1 tests passed. |
| cargo clippy --workspace --all-targets -- -D warnings | PASS. |
| cargo fmt --all -- --check | PASS. |
| npm run typecheck | PASS. |
| npm test | PASS 371 files, 2,544 tests. |
| env -u PSM_APPLE_TESTS cargo test -p psm-apple-engine --test engine | PASS 30/30, normal default gate. |
| env -u PSM_APPLE_TESTS cargo test -p psm-testkit --test suite -- --quiet | RED: 48 application-suite failures; see classification below. |
| cargo test -p psm-testkit --test suite -- p50_camera_settings_and_support:: --nocapture | PASS 22/22. |
| Individual affected suite modules p48_camera_ownership::, p51b_fingerprint_exact_confirm::, p53_camera_upload_and_log::, p54_camera_cable_and_take_back::, p55_camera_setup_polish::, p57_camera_auto_take_back_and_run2_fixes::, p60_take_back_and_self_healing::, p63_final_check_fixes::, ucn_settings_log:: | PASS respectively 32/32, 4/4, 7/7, 6/6, 3/3, 8/8, 8/8, 4/4, 3/3. Each ran as cargo test -p psm-testkit --test suite -- <stem> --quiet, one cargo command at a time. |
| PSM_APPLE_TESTS=1 cargo test -p psm-apple-engine --test engine -- --quiet | RED: optional Apple framework tests returned unexpected NULL from CIContext contextWithOptions: in this sandbox. |

SANDBOX-ONLY: cr18_smooth_updates process tests (operation not permitted: /bin/ps); psm-illustrate engine ic4_c4c, ic4_c4d and id1_c2b (Vision ANE model load). The camera and isolated-process suite failures are socket/timing flakes in the concurrent full run: all affected files pass on individual rerun. The inherited PSM_APPLE_TESTS=1 activated optional Apple framework tests; their normal-gate file passes with the flag unset. The orchestrator runs the full gate outside the sandbox before review. No SC1 test failed.

## Manual try-out

1. From the repository root, run: cargo test -p psm-testkit --test suite -- native::sc1_plates::
2. Check that all 20 test lines end in ok. The Mac and phone controls appear in SC8–SC10, so this phase's visible try-out is the behavior test.

## ⚠ OWNER DECISIONS REQUIRED (0)

None.

