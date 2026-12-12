---
plan: MG1_connection
role: implement
round: 1
state: DONE
date: 2026-12-11
actor: codex → claude (opus, pipeline-implementer)
---
# Handoff: MG1_connection, implement r1

Gate: intention RATIFIED; `depends_on: []`; Tracker was `NOT_STARTED`. Codex started this session and committed U1
and U2 (`4ba7a8f0`, `05cdf4e2`). It left U3 uncommitted and half-done, then stopped: Sol was at capacity and Terra hit its
usage limit. `tools/pipeline/run_phase.sh` then relaunched the session on Claude Opus. I reviewed Codex's U1/U2 code
against the plan and the contract. I corrected U2 (`73f6287d`), rewrote U3, and built U4.

## What was built
- **U1 core** (`crates/core/src/{domain,ports,mechanisms}/work.rs`): the §4.1 types (`ItemRef`, `Activity`,
  `WorkError`, `Refusal`, `AwakeHours` …); the ports `WorkTracker`, `ItemSupplier`, `WorkSettingsSlot` and `PublishWork`;
  the helpers `item_ref`, `search_text`, `set_retry_delay_s`, `outbox_backoff_ms` and `unlinked_description`.
- **U2 adapter** (`crates/integrations/src/work/manager/`):
  - `wire.rs` is the only place that knows the contract's words. It covers the envelope, the code before `:`, a bare
    404 (Manager not deployed), FastAPI's 422, 3xx read as a bad reply before any parse, and 502–504 read as asleep.
  - `mod.rs` holds `ManagerAdapter`. It reads the settings live and sends `X-Beyo-Activity` on every API call. It sends
    `X-API-KEY` only to the configured server, never on wake calls or previews. It keeps the activity bytes for each
    (instance, sequence) and logs `work.call {route} kind=… status=… ms=…` with no ids and no query.
  - `transport.rs` sends through reqwest with `Policy::none()`, a 10 s connect timeout and a 15 s total.
  - `address.rs` accepts https, or plain http to localhost only. `hours.rs` holds Stockholm's awake hours (`chrono-tz`).
  - The fake (`crates/testkit/src/fake_manager.rs`) works at HTTP level. Its contract model has workers, items
    `PSMT-01…05`, activity with quirks P1/P3/P4, complete/mark, search and a key check. Scripted answers, wake
    routes and image routes come only from the script.
- **U3 Settings**:
  - `crates/core/src/services/work/mod.rs` holds `WorkService`: settings save and validation, the Keychain key, Test
    connection (a background call), workers, pause reasons and the photographer.
  - The `work_tracker` slot lives in `settings.json`. `integrations/src/work/mod.rs` provides `SettingsFileSlot`, a
    lazily created live transport, `with_test_manager` and `build_work`, and gives a `psm-<uuid>` instance id per
    launch. `AppEvent::WorkChanged` maps to the `work_changed` event.
  - Eight `work_*` commands, with their DTOs, regenerated bindings, `services/work.ts` wrappers and read-guard classes.
  - `TestApp::with_manager()`.
  - Guide: `02_architecture.md`, `03_rules_and_principles.md`, `04_change_impact.md` and `05_working.md`.
- **U4 launcher** (`tools/manager_local/`): `run.sh up|key|sleep|read|check`, `manager_local.py`, `seed.py`,
  `wake_stub.py`, `read.py`, `check.py` and `README.md`. These are built on Manager's simulator machinery, and nothing
  in Manager's repository is edited.

## Tests → criterion rows
| Row | Test |
|---|---|
| C1(a–c), C2(a), C3(a–b), C4(a–c) | `psm-core` `mechanisms::work::tests::mg1_c1a_trimmed`, `mg1_c1b_empty`, `mg1_c1c_length`, `mg1_c2a_search`, `mg1_c3a_retry`, `mg1_c3b_outbox`, `mg1_c4a_barcode`, `mg1_c4b_sku`, `mg1_c4c_no_wire_words` |
| C5(a–e) | `suite manager::mg1_adapter::mg1_c5a_…`, `mg1_c5b_…`, `mg1_c5c_every_refusal_code_maps_with_its_status`, `mg1_c5d_…`, `mg1_c5e_asleep_and_other_failures` |
| C6(a), C6(b) | `mg1_adapter::mg1_c6a_every_api_call_names_its_activity_and_sends_the_key_to_the_server`, `mg1_c6b_wake_calls_carry_no_key_and_no_activity_header` |
| C6(c) | `mg1_adapter::mg1_c6c_a_redirect_is_bad_reply_and_nothing_else_is_called` (at the port) + `psm-integrations` `work::manager::transport::tests::mg1_c6c_redirect_is_not_followed` (real sockets: a 307 is not followed) |
| C7(a–b), C8(a–b), C9(a–b), C10(a–c) | `mg1_adapter::mg1_c7a_the_task_body`, `mg1_c7b_published_unlinked_and_nothing`, `mg1_c8a_the_status_body`, `mg1_c8b_unknown_bodies_and_wake_service_errors`, `mg1_c9a_accepted_addresses`, `mg1_c9b_refused_addresses`, `mg1_c10a_…`, `mg1_c10b_daylight_saving_days`, `mg1_c10c_the_macs_zone_does_not_matter` |
| C11(a–c), C12(a–b), C13(a–c), C14(a–c), C15(a–c) | `suite manager::mg1_settings::mg1_c11a_…` … `mg1_c15c_manager_off_leaves_the_app_alone` (one test per row) |
| C15(a), null clears | also `psm-desktop` `commands::work::tests::mg1_c15a_a_null_photographer_clears_the_choice` (the DTO's `null` reaches the service as "clear") |
| C16–C18 | `tools/manager_local/run.sh check` (output below) |

## Assumptions
- An empty key (after trimming) is refused with "Paste the API key".
- Test connection without a key answers `Err("Not connected")` and makes no call.
- Network details: Asleep → "Manager did not answer"; Server(s) → "Manager answered {s}"; a bad reply → "Manager's
  answer could not be read".
- If the current photographer is removed from the list, the choice is cleared. A setup that lacks the key, the
  photographer or the reason is saved with `enabled: false`.
- The live transport is created on the first call. The activity body is cached per (instance, sequence), so a retry
  sends the same bytes (AD.4).
- The fake answers any host; the tests check the host recorded in each call. The C6(c) adapter test uses the reply
  body to stand in for `Location`, because the fake reply has no headers. The real-socket transport test covers
  `Location`.
- C15(c) compares against `TestApp::with_fake_shop()` (an app with a document, so a photo can arrive), not
  `TestApp::new()`.
- The launcher's `up` always recreates `psm_local_manager`; `--keep-db` only keeps it after exit. The stub's READY
  answer carries `message_code: "ready"`. The launcher changes into Manager's `app/` folder, because Manager's
  settings read `.env` relative to the working folder. Nothing is written there: bytecode is off and logs go to a
  temporary folder.
- Loopback http is accepted for the server and wake addresses (D1).

## Deviations
- **Corrections to Codex's U1/U2 (`73f6287d`) and the U3 rewrite.**
  - The wake POST's 202 was read as unavailable.
  - A 3xx with an empty body was read as invalid JSON rather than a redirect.
  - The `pause-reasons` query was not encoded.
  - Production `build_work` hard-coded the test hosts `manager.test`/`wake.test`; they now come from a test-only
    registry, `with_test_manager`.
  - Test connection without a key reported a network error.
  - `instance_id` lacked the `psm-` prefix.
  - The fake had no model, no constants and no key check.
  - C5(c) called `workers` instead of the activity PUT.
  - C10(a) lacked the Saturday case.
- **C3(b):** the row lists 12 values for 11 inputs. The test checks `1..=12`; n = 12 gives the second 600000.
- **Manager's repository root** is `~/Desktop/Developer/BeyoApps_2025/ManagerBeyo-app/backend`. `ManagerBeyo-app` itself
  is not a git repository, so the plan's `git -C …/ManagerBeyo-app status --short` cannot run as written. I checked
  `backend` instead: empty before and after, HEAD `944cb02c`. `check.py` resolves the root itself.
- **Review-mode grep:** `X-API-KEY` appears in the adapter (`mod.rs:86`), in its transport unit test, and in the fake,
  which reads the header. It appears nowhere else, and nowhere in `apps/`.
- `read`'s per-photographer line says "open non-task declaration", because the simulator's reader covers non-task
  declarations only; a task activity appears as the step's open working record.

## Files changed (write perimeter)
Code:
- `crates/core/src/{domain,ports,mechanisms}/work.rs`, `crates/core/src/{domain,ports,mechanisms}/mod.rs`,
  `crates/core/src/services/work/mod.rs`, `crates/core/src/services/mod.rs`, `crates/core/src/events.rs`
- `crates/infra/src/settings_file.rs`
- `crates/integrations/Cargo.toml` (`chrono-tz`), `Cargo.lock`, `crates/integrations/src/lib.rs`,
  `crates/integrations/src/work/mod.rs`, `crates/integrations/src/work/manager/{mod,wire,transport,address,hours}.rs`
- `crates/testkit/src/{fake_manager.rs,lib.rs,test_app.rs}`, `crates/testkit/tests/suite/main.rs`,
  `crates/testkit/tests/suite/manager/{mod,mg1_adapter,mg1_settings}.rs`
- `apps/desktop/src-tauri/src/commands/{mod,work}.rs`, `apps/desktop/src-tauri/src/lib.rs`
- `apps/desktop/src/services/{bindings,work}.ts`, `apps/desktop/src/lib/query/readGuard.ts`

Tools: `tools/manager_local/{run.sh,manager_local.py,seed.py,wake_stub.py,read.py,check.py,README.md}`

Docs:
- `docs/guide/{02_architecture,03_rules_and_principles,04_change_impact,05_working}.md`
- `docs/implementation/plans/MG1_connection.md` (the Tracker line and the Review log only)
- this handoff

Outside the repository: `~/.psm-local-manager/key` (the local Manager's own key, mode 600) and `up.json` while `up`
runs. A database `psm_local_manager` exists on the local Postgres only while `up` runs; it was removed after the
check. Manager's repository: not touched. Mutation-probe files: none (no mutation regime, flow.md).

## Checkpoint SHA
1. `4ba7a8f0` U1 core (Codex)
2. `05cdf4e2` U2 adapter and fake (Codex)
3. `73f6287d` U2 corrections and the fake's model
4. `a25c92cc` U3 settings, key and Settings commands
5. `e297f862` U4 local Manager launcher
6. The final commit `CHECKPOINT (not approved): MG1 close …` (tracker, Review log, this handoff)

## Stamp
| Command | Result |
|---|---|
| `cargo test -p psm-core --lib work` | 9 passed |
| `cargo test -p psm-integrations --lib work::` | 1 passed |
| `cargo test -p psm-testkit --test suite -- manager::` | 31 passed |
| `cargo test -p psm-desktop --lib` | 154 passed |
| `cd apps/desktop && npx vitest run src/lib/query` | 25 passed |
| `tools/manager_local/run.sh check` | 36 passed, 0 failed |
| closing gate `cd apps/desktop && npm run build` | ok (chunk-size warning only, as before) |
| `cargo test --workspace` | all green (suite 2360, integrations 704, core 320 …; 0 failed) |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | clean |
| `cd apps/desktop && npm run typecheck` | clean |
| `npm test` | 295 files, 2125 tests passed |

### `tools/manager_local/run.sh check` output
```
Manager's repository status before: 'empty'
- C16(b) a remote database is refused
  PASS  C16(b) exits non-zero
  PASS  C16(b) with the simulator's `Refusing to run` message
  PASS  C16(b) no database created
  PASS  `up` became ready
- C16(a) isolated start
  PASS  C16(a) database psm_local_manager exists while up
  PASS  C16(a) workers with the key file's key → 200 psm-test, psm-test-2
  PASS  C16(a) a wrong key → 401
- C17(a) the scenario items' status
  PASS  C17(a) PSMT-01 → open (pending)
  PASS  C17(a) PSMT-02 → addable
  PASS  C17(a) PSMT-03 → addable
  PASS  C17(a) PSMT-04 → unavailable
  PASS  C17(a) PSMT-05 → open (pending)
  PASS  C17(a) PSMT-99 → 404 ITEM_NOT_FOUND
  PASS  C17(a) PSMT-01 with PSMA-02 → 409 ITEM_REF_CONFLICT
- C17(b) search and reasons
  PASS  C17(b) search q=PSMT → 5 items
  PASS  C17(b) PSMT-01 is an Armchair (seat) with an upholstery
  PASS  C17(b) PSMT-03 has no item type
  PASS  C17(b) psm-test's reasons include Product photos
- C18(c) the sweeper runs
  PASS  C18(c) recurring_scheduler_runner alive
  PASS  C18(c) task_router_process alive
  PASS  C18(c) tasks_worker alive
- C18(b) readback
  PASS  C18(b) the task activity on PSMT-01 for psm-test is accepted
    PSMT-01 (PSMA-01) task working
      step Restoration: completed · working records 0 (open 0) · 0.0 min
      step Photography: working · working records 1 (open 1, psm-test) · 0.0 min
    psm-test: open declaration none · last heartbeat 2026-12-11T21:19:53.729239+00:00
    psm-test-2: open declaration none · last heartbeat none
  PASS  C18(b) `read PSMT-01` shows the Photography step working
  PASS  C18(b) … with one open working record for psm-test
- C18(a) the wake stub
  PASS  C18(a) status while up → READY
  PASS  C18(a) `sleep` was accepted
  PASS  C18(a) then SLEEPING
  PASS  C18(a) an API call is refused while asleep (connection error)
  PASS  C18(a) POST /system/wake → 202 STARTING
  PASS  C18(a) phases in order DATABASE, SERVER, APPLICATION, HEALTH_CHECK
  PASS  C18(a) then READY
  PASS  C18(a) and the API answers 200
- C16(c) clean exit
  PASS  C16(c) `up` exited after SIGINT
  PASS  C16(c) psm_local_manager no longer exists
  PASS  C16(c) no server or worker process left
  PASS  C16(c) Manager's repository status empty

36 passed, 0 failed
```

## Manual try-out
Nothing new is on screen. In Terminal, from the repository folder (with Docker's Postgres and Redis running):
1. `tools/manager_local/run.sh up`. It says the local Manager listens on `http://127.0.0.1:8765` and its wake stub
   on `http://127.0.0.1:8766`, and lists the test photographers `psm-test` and `psm-test-2`.
2. In a second Terminal, `tools/manager_local/run.sh read` lists five test pieces, `PSMT-01`…`PSMT-05`, with their
   task and step states (04 has no task).
3. Press Ctrl-C in the first Terminal. The local Manager stops and says "Removed psm_local_manager."

## ⚠ OWNER DECISIONS REQUIRED (0)
none
