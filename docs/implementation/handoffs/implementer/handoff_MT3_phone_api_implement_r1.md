---
plan: MT3_phone_api
role: implement
round: 1
state: BLOCKED
date: 2026-12-12
actor: codex
---
# MT3 phone API — implement r1

## What was built
The paired phone can read the Mac's measuring snapshot and tape state, join and leave a run, and receive complete measuring and tape updates over its socket. A phone-only view detaches 60 seconds after its last socket closes; reconnecting the same pairing cancels that deadline. The phone can perform the measuring and Properties actions through the same runtime as the Mac, reconnect the tape, and fetch placed lines and a rendered drawing. `hello.features` now ends with `measuring`. The desktop starts the phone server with the measuring runtime. The architecture, change-impact, and working guides describe these routes and tests. The phone screen remains the MT4 phase.

## Tests → criterion rows
All 25 rows have one phone-boundary test in `crates/testkit/tests/suite/tape/mt3_phone.rs` and pass (`cargo test -p psm-testkit --test suite -- tape::mt3_phone::`: 25 passed).

| Criterion | Test |
|---|---|
| C1(a) | `mt3_c1a_get_run_matches_mac_snapshot` |
| C1(b) | `mt3_c1b_get_without_token_is_unauthorized` |
| C1(c) | `mt3_c1c_tape_get_whole_state` |
| C2(a) | `mt3_c2a_phone_joins_mac_run` |
| C2(b) | `mt3_c2b_leave_then_mac_close` |
| C2(c) | `mt3_c2c_open_refuses_wrong_or_empty_session` |
| C3(a) | `mt3_c3a_press_broadcasts_same_snapshot` |
| C3(b) | `mt3_c3b_status_broadcasts_tape_state` |
| C3(c) | `mt3_c3c_socket_hello_lists_measuring_last` |
| C4(a) | `mt3_c4a_get_after_missed_socket_changes` |
| C5(a) | `mt3_c5a_last_phone_socket_has_exact_grace` |
| C5(b) | `mt3_c5b_reopen_same_pairing_cancels_grace` |
| C5(c) | `mt3_c5c_mac_keeps_run_after_phone_grace` |
| C5(d) | `mt3_c5d_revoked_pairing_detaches_after_grace` |
| C6(a) | `mt3_c6a_phone_actions_write_through_mac_run` |
| C6(b) | `mt3_c6b_bad_number_is_refused_without_write` |
| C6(c) | `mt3_c6c_old_run_is_refused_without_change` |
| C6(d) | `mt3_c6d_request_id_applies_type_once` |
| C7(a) | `mt3_c7a_properties_equal_mac_read` |
| C7(b) | `mt3_c7b_field_rejects_non_property_and_item_type_sets` |
| C7(c) | `mt3_c7c_reconnect_calls_tape_port` |
| C8(a) | `mt3_c8a_lines_match_placed_points` |
| C8(b) | `mt3_c8b_drawing_matches_highlight_render` |
| C8(c) | `mt3_c8c_kept_reference_serves_when_illustration_removed` |
| C8(d) | `mt3_c8d_no_illustrator_has_empty_lines` |

The named core mechanism, the per-pairing 60-second grace, also passes its unit test in `crates/core/src/services/measuring.rs` (1 passed). The three existing feature-list test files pass after appending `measuring`: 21 + 17 + 27 tests.

## Assumptions
- The grace state belongs in `MeasuringService` and uses its injected clock. A phone view opened without a live socket starts its 60-second grace at once.
- Phone action log kinds are `measuring.<verb>`. `GET /measuring/properties` can read the named session without checking that it is active.
- When a session illustration was removed, drawing lookup falls back to its kept reference.

## Deviations
- U2 finished U1 files in the core service and phone routes/socket code to complete the action and response semantics. The reconnect route returns exactly `{}` as C7(c) requires.
- The plan's declared additions applied to three existing exact hello feature-list tests.
- Closing gate could not be green in this sandbox: five unrelated CR18 process tests require `/bin/ps`, which the sandbox denies, and three `psm-illustrate` Vision tests could not load Apple's subject-lifting ANE model. The three feature-list failures in the first full suite run were fixed and their exact test files rerun green. The full suite was not rerun, as the phase prompt requires.

## Files changed
- U1: `apps/desktop/src-tauri/src/lib.rs`; `crates/core/src/services/measuring.rs`; `crates/integrations/src/phone/{measuring.rs,mod.rs,routes.rs,server.rs,wire.rs,ws.rs}`; `crates/testkit/tests/suite/tape/{mod.rs,mt3_phone.rs}`.
- U2: the core service, phone measuring/routes/socket files, MT3 test file, and `docs/guide/{02_architecture.md,04_change_impact.md,05_working.md}`.
- Closing repair: `crates/testkit/tests/suite/{cr23_session_actions.rs,cr24_phone_start.rs,lv2_phone_http.rs}`; this plan's Tracker and Review log; this handoff.

## Checkpoint SHA
U1 `9b3cfb97` · U2 `e2c6e3a8`. The closing repair, plan entry, and this handoff are in the final `CHECKPOINT (not approved):` commit.

## Stamp
- `cargo test -p psm-testkit --test suite -- tape::mt3_phone::` — PASS, 25/25 (after U2).
- Core measuring grace unit test — PASS, 1/1.
- `cd apps/desktop && npm run build` — PASS.
- `cargo test --workspace --no-fail-fast` — FAIL. `psm-testkit --test suite`: 2658 passed, 8 failed; three exact hello feature tests were corrected and rerun green, five CR18 process tests remain sandbox-blocked. `psm-illustrate --test engine`: three Vision ANE model-load failures.
- `cargo clippy --workspace --all-targets -- -D warnings` — PASS.
- `cargo fmt --all -- --check` — invoked in the closing gate; its tool result was lost to output truncation. A targeted `rustfmt --edition 2024 --check --config skip_children=true` of the changed Rust files passed.
- `cd apps/desktop && npm run typecheck` — PASS.
- `cd apps/desktop && npm test` — PASS, 317 files and 2255 tests.
- `cargo test -p psm-testkit --test suite -- cr23_session_actions::`, `cr24_phone_start::`, and `lv2_phone_http::` — PASS, 21, 17, and 27 tests respectively.
- `cargo test -p psm-testkit --test suite -- cr18_smooth_updates:: --nocapture` — FAIL, 14 passed and 5 failed. Exact sandbox refusal: `pids_with_prefix:2: operation not permitted: /bin/ps` and `helper_pids:2: operation not permitted: /bin/ps`. The test command was needed to classify the full-suite failure; under the launch rule, this is `STATE: BLOCKED`. No bypass attempted.

## Manual try-out
From the repository root, run `cargo test -p psm-testkit --test suite -- tape::mt3_phone::`; all 25 phone API tests should pass. Optionally run the MT2 development app, pair a phone, open the Mac's measuring popup, and use its dashed **Press tape** button. The phone page does not display measuring yet; MT4 adds that screen.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. The sandbox process restriction and Vision model-load failure need an environment where the closing Rust suite can complete before review approval.

## Orchestrator (2026-12-12 11:30)
BLOCKED only by the implementer's sandbox (`/bin/ps` denied; Apple's Vision model not loadable). The orchestrator ran
the closing gate on the Mac outside the sandbox at `1e3ea5f0`: `cargo fmt --all -- --check` PASS; `cargo test
--workspace` PASS (4 547 passed, 0 failed), CR18 and `psm-illustrate` included. State set to DONE; the run resumes at
the review (`RESUME=1`).
