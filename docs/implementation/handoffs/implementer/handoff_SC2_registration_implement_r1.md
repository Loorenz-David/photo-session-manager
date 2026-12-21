---
plan: SC2_registration
role: implement
round: 1
state: DONE
date: 2026-12-21
actor: codex
---

# SC2 registration — implement r1

## What was built

The current wide plate is aligned to each native photo after its analysis mask exists. A matching scene stores a homography and RMS; a different scene stores `stale`; a featureless scene stores `unregistrable`. Plate analysis and Subject-mask PNGs are kept beside the copied RAW. A new wide plate queues registration of `following` photos while leaving pinned photos' rows alone. Registration settings can change the thresholds and cause a new keyed decision. The guide describes the flow.

## Tests → criterion rows

| Criterion | Boundary proof |
|---|---|
| SC2·C1(a) | `sc2_c1a_known_warp_registers`: `registered`, RMS ≤ 0.5 px, all four mapped corners < 1 px from the known warp. |
| SC2·C1(b) | `sc2_c1b_a_different_floor_is_stale`. |
| SC2·C1(c) | `sc2_c1c_a_white_field_is_unregistrable`. |
| SC2·C2 | Five `mc_sr8_*` unit tests in `mechanisms::studio_cleanup`: 39 features, 39 inliers, 40/81 ratio, 1.01 px RMS, and the 1.0 px passing boundary. |
| SC2·C3(a) | `sc2_c3a_equal_analysis_keys_give_identical_alignment`: bit-equal homography JSON, RMS, inliers across two apps. |
| SC2·C3(b) | `sc2_c3b_features_inside_the_dilated_subject_are_excluded`: fewer than 40 features and `unregistrable`. |
| SC2·C4(a) | `sc2_c4a_threshold_change_replaces_the_row_and_key`: 0.1 px maximum gives `stale` and a different key. |
| SC2·C5(a) | `sc2_c5a_only_a_set_with_a_plate_gets_a_registration_row`: exactly one row with a wide plate; none without. |
| SC2·C5(b) | `sc2_c5b_failed_registration_does_not_change_the_wide_plate_state`: `stale` and `unregistrable` stay stored; `studio_get` retains the wide plate and capture time. |
| SC2·C6(a) | Structural hold per plan: the configured list has one `LooseFeatures` source, and `register` accepts a source list. |
| SC2·C7(a) | `sc2_c7a_new_plate_registers_following_photos_only`: two following photos gain new rows; pinned has none and its old row is unchanged. |

## Assumptions

- `LooseFeatures` uses deterministic local colour corners and descriptors; its version is in the registration key. RANSAC and a normalized least-squares homography solver are implemented in tree.
- Photo analysis is re-rendered from the engine when registering. The same analysis key must yield the same pixels.
- SC1 has no durable photo-to-studio-set link. The active set supplies the current wide plate for a native photo. Re-registration selects following native photos; set affinity cannot yet be filtered independently. The reviewer should assess this limitation against multi-set use.
- When no develop engine is available, plate analysis is deferred to registration. With an available engine, plate analysis or mask failure retries the durable `plate_copy` job.

## Deviations

- Construction and arrival wiring required `crates/integrations/src/lib.rs` and `crates/infra/src/sqlite/develop.rs`; the develop job implementation is in `crates/integrations/src/develop/mod.rs` rather than `develop/jobs.rs`.
- Existing table-enumeration tests in `cr32_query_plans.rs` and `p01_storage_identity.rs` needed the new registration table classified and listed.
- The active-set assumption above is a contract limitation for multiple sets. No other plan or intention deviation is known.

## Files changed

- `crates/core/src/domain/studio.rs`, `mechanisms/studio_cleanup.rs`, `ports/studio.rs`, `services/settings.rs`, `services/studio.rs`
- `crates/infra/src/imaging/mod.rs`, `imaging/studio/mod.rs`, `imaging/studio/features.rs`, `imaging/studio/register.rs`, `media_store.rs`, `settings_file.rs`, `sqlite/develop.rs`, `sqlite/ensure.rs`, `sqlite/studio.rs`
- `crates/integrations/src/develop/mod.rs`, `lib.rs`, `studio/mod.rs`
- `crates/testkit/src/fake_develop.rs`, `tests/suite/cr32_query_plans.rs`, `tests/suite/native/mod.rs`, `tests/suite/native/sc2_registration.rs`, `tests/suite/p01_storage_identity.rs`
- `docs/guide/02_architecture.md`, `docs/implementation/plans/SC2_registration.md`

## Checkpoint SHA

`9cd41cee` — `CHECKPOINT (not approved): SC2 wide plate registration`.

## Stamp

The closing gate was run once, in the order specified by master plan §7.3. After failures, only affected files or crates were rerun.

| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | PASS. |
| `cargo test --workspace --no-fail-fast` | Initial run failed in the sandbox and under concurrent suite load. `psm-apple-engine --test engine`: Core Image `CIContext NULL` with `PSM_APPLE_TESTS=1`/`PSM_TEST_RAW` in the environment (**SANDBOX-ONLY**, master plan §7.4); `psm-illustrate --test engine`: three Vision ANE model loads (**SANDBOX-ONLY**); `cr18_smooth_updates`: five `/bin/ps operation not permitted` cases (**SANDBOX-ONLY**, wrapper rule). Two inherited table-enumeration failures were fixed and their test modules passed. Other affected camera, process, socket and settings modules passed when rerun individually. The orchestrator must run the framework tests outside the sandbox before review. |
| `cargo clippy --workspace --all-targets -- -D warnings` | Initial run found two new loop warnings; after fixes, targeted `cargo clippy -p psm-infra -p psm-integrations -p psm-testkit --all-targets -- -D warnings` passed; the final integration edit also passed `cargo clippy -p psm-integrations --all-targets -- -D warnings`. |
| `cargo fmt --all -- --check` | Initial run found one test formatting issue; after formatting, rerun PASS. |
| `cd apps/desktop && npm run typecheck` | PASS. |
| `cd apps/desktop && npm test` | Initial run had one timing failure in `p33_split_grid.test.tsx` C4(d) (2,543 passed); isolated `npx vitest run src/features/workspace/__tests__/p33_split_grid.test.tsx` PASS, 7/7. |
| `cargo test -p psm-testkit --test suite -- native::sc2_registration::` | PASS, 9/9 after final code edit. |
| `cargo test -p psm-core --lib mechanisms::studio_cleanup::tests::` | PASS, 9/9, including the five SC2 outcome boundaries. |
| `env -u PSM_APPLE_TESTS -u PSM_TEST_RAW cargo test -p psm-apple-engine --test engine` | PASS, 30 tests; framework/RAW cases are internally skipped when the gate is unset. |
| `git diff --check` | PASS. |

## Manual try-out

1. In the repository root, run `cargo test -p psm-testkit --test suite -- native::sc2_registration::`.
2. Observe all nine registration cases end in `ok`, including the known warp, different and white floors, settings change, and wide-plate retake.

## ⚠ OWNER DECISIONS REQUIRED (0)

none
