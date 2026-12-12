---
phase: MG1_connection
title: Manager connection — the work-tracker and item-supplier ports, the Manager adapter (addresses, envelope, codes, headers, the key, no redirects, 15 s), Stockholm's hours, the fake Manager, Settings storage and the Keychain key, the Settings commands, and the local-Manager launcher
difficulty: normal
projection: no
depends_on: []
blocked_on: none
---
# MG1 — Manager connection (book `09D` §3, §4, MC-MG14 §1, MC-MG16; master plan §4.1–§4.8, §5 AD)

**Tracker:** APPROVED (2026-12-11, opus, review r1 APPROVED_WITH_NOTES: perimeter = the 43 declared paths over `4ba7a8f0^..e297f862` + close commit; Review mode green (core 9, integrations 1, suite `manager::` 31, desktop 154, vitest query 25) and `run.sh check` 36/0 re-run by the reviewer; all 48 rows have a boundary test that fails on a wrong outcome; H1–H8 hold, key never leaves the server/Keychain, Manager repo clean at `944cb02c`; 6 backlog notes in `backlog_manager/MG1_connection.md`; handoff_MG1_connection_review_r1.md)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
The ground every later milestone stands on: core's platform-neutral ports and pure helpers, the Manager adapter that
speaks contract v2 and the wake addendum (and nothing else knows its words), the HTTP-level fake Manager every suite row
uses, the `work_tracker` settings slot and the Keychain key, the Settings commands (get, save, key, Test connection,
workers, pause reasons, photographer), and a launcher in `tools/manager_local/` that starts an isolated **local
Manager** seeded with 09D §14.1's items, so every later try-out runs against it.
**Not here:** any screen (MG2); any activity call from the app (MG3); waking (MG4: until then an asleep Test connection
answers `network`); search, pick, correction (MG6); the outbox (MG7).

## How to work this plan (flow.md §10, master_plan_manager.md §3)
One runner phase of 4 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `MG1·C<n>(<row>)`. Tests are named after their row (`mg1_c5d_<slug>`).
- **Open details:** book `09D` §4, §10A MC-MG14, MC-MG16; contract §2–§5, §6.2, §6.8, §7, §7a; wake §2–§3;
  `master_plan_manager.md` §4, §5 AD, TK.4, §6; then the smallest option. Record each under **Assumptions** in the
  Review log.
- §3's Perimeter rule applies. Existing suites stay green unchanged, except these **declared additions** (each listed in
  the handoff): `crates/infra/src/settings_file.rs` `Settings` gains `work_tracker` (every struct literal of
  `Settings` in tests gains `work_tracker: None`, or `..Default::default()` where one exists);
  `apps/desktop/src-tauri/src/lib.rs` `collect_commands!` gains §4.6's MG1 commands, and any test there that lists the
  commands gains them; `apps/desktop/src/lib/query/readGuard.ts` `CLASSES` gains the MG1 exports.
- **Never in the suite:** the network, production Manager, its wake service. The fake Manager (§5 AD.6) answers every
  suite row; answer bodies are written in the test from contract §n's examples with made-up ids (§4.8 constants).
- **Test homes:** pure rows in `crates/core/src/mechanisms/work.rs`' test module; adapter rows in
  `crates/testkit/tests/suite/manager/mg1_adapter.rs`; settings rows in `…/manager/mg1_settings.rs` (new folder:
  `mod manager;` in `crates/testkit/tests/suite/main.rs`, `manager/mod.rs` with the `mod` lines); launcher rows by
  `tools/manager_local/run.sh check` (not part of `cargo test`; its output pasted into the handoff).
- **Reviewer notes** go to `docs/implementation/backlog_manager/MG1_connection.md`.
- **Implementer:** the runner default (Codex; Claude Opus when Codex is out). The plan sets no `implementer:` key.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Core: domain, ports, pure helpers (item reference, search text, delays, description) | 4 | 9 | yes (core) |
| U2 | The Manager adapter, its transport, Stockholm's hours, the fake Manager | 6 | 17 | yes (integrations, testkit) |
| U3 | Settings slot, the Keychain key, `WorkService` (settings part), the Settings commands and window services | 5 | 14 | yes (core, infra, integrations, desktop commands, bindings, window services, guide) |
| U4 | The local-Manager launcher (`tools/manager_local/`) | 3 | 8 | no (tools only) |
| **Total** | | **18** | **48** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §7A, §10); `master_plan_manager.md` §3, §4, §5 AD, TK, §6, §8.
- Book `09D` §3, §4, §10A MC-MG14, MC-MG16; contract §2 (envelope, `404 {"detail":"Not Found"}`), §3 (401 body
  `{"ok": false, "error": "Unauthorized."}`), §4.1, §5.1–§5.4, §6.2, §6.8, §7, §7a; wake §1, §2.1, §3.1, §3.4–§3.5.
- Evidence `docs/intention/evidence/manager_api.md` (what production and the simulator answered).
- Code: `crates/core/src/ports/{secrets.rs (SecretStore), clock.rs, conversations.rs (ConversationSettingsSlot),
  mod.rs}`; `crates/core/src/domain/conversation.rs` (`KEY_ACCOUNT`); `crates/integrations/src/conversations/
  {mod.rs (SettingsFileSlot ~65, RedactingSecrets ~103, NoTransport, with_test_conversations, build_service),
  beyo_pricing/{transport.rs (PricingHttp, ReqwestPricing, CONNECT/TOTAL, map_error), mod.rs (checked_server ~19)}}`;
  `crates/integrations/src/commerce/shopify/transport.rs` (`HttpReply` ~21); `crates/integrations/src/lib.rs`
  (`App` ~150, `Lanes` ~231, `open_with_adapter_bind`, `App::build`, `SettingsSetContext::prepare`);
  `crates/infra/src/settings_file.rs` (`Settings` ~49); `crates/testkit/src/{fake_pricing.rs, test_app.rs
  (with_pricing ~770, create_inner)}`; `apps/desktop/src-tauri/src/commands/conversations.rs`
  (`conversations_settings_get` ~118, `conversations_test` ~160); `apps/desktop/src/services/conversations.ts`.
- Manager (read-only): `app/scripts/session_manager_simulator.py` (`SIM_DB` 50, `_configure_environment` 58,
  `_recreate_database` 84, `_drop_database` 93, `_migrate` 101, `Processes` 117, `_seed` 152, readers 289–347, `_run`
  693); `beyo_manager/models/tables/items/{item.py, item_category.py, item_upholstery.py}`.

## What planning found (verified, 2026-12-11)
- reqwest follows redirects by default; the pricing transport does not turn it off. The Manager transport must
  (`redirect::Policy::none()`), or a 3xx would carry `X-API-KEY` to another host (MC-MG16).
- Manager answers a body that fails FastAPI's validation with 422 `{"detail": [...]}`, not the envelope
  (`routers/http/validation_logging.py:46`): mapped to `InvalidRequest` (AD.3).
- The local Manager serves `http://127.0.0.1:<port>`; 09D §4 says https only: AD.1 allows loopback http (proposed
  fold-back).
- The simulator's environment setup reads `SIM_DB` at call time, refuses a non-localhost database and sets
  `SLEEP_MODE_ENABLED=false`; its module imports nothing from Manager at import time (the inventory's probe script
  imported it from outside Manager's tree). The launcher therefore needs no edit in Manager's repository.
- `chrono-tz` 0.10 is already in `Cargo.lock` (`crates/research`); the integrations crate adds it directly.

## Unit 1 — Core: domain, ports, pure helpers

**Unit id:** `MG1·U1` · **Rows:** MG1·C1–C4 · **Changes app files:** yes

### Goal
§4.1's types and traits exist with the names given; the pure helpers that MG1 needs exist and are tested.

### Files
New: `crates/core/src/domain/work.rs`, `crates/core/src/ports/work.rs`, `crates/core/src/mechanisms/work.rs`. Edited:
`crates/core/src/{domain/mod.rs, ports/mod.rs, mechanisms/mod.rs}`.

### Core mechanisms
- `item_ref` (MC-MG14 §1) — C1. `search_text` (MC-MG14 §4) — C2. `set_retry_delay_s`, `outbox_backoff_ms` (MC-MG11
  §6, MC-MG12 §5) — C3. `unlinked_description` (MC-MG11 §1) — C4.

### Ordered tasks
1. `domain/work.rs`: every type of §4.1 (serde where a DTO or a stored JSON needs it: `ItemRef` serialises as
   `{"supplier_id"?, "barcode"?, "sku"?}` with absent keys omitted).
2. `ports/work.rs`: the four traits of §4.1 with the signatures given (doc comments name the contract only as "the
   supplier's contract", H7).
3. `mechanisms/work.rs`: the four helpers; tests C1–C4.

### Criteria (4 criteria, 9 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MG1·C1(a) | trimmed values are sent | `item_ref("  T3-201126 ", Some(" A-104233"), Some("itm_1"))` | `ItemRef { supplier_id: Some("itm_1"), barcode: Some("A-104233"), sku: Some("T3-201126") }` | MC-MG14 §1 |
| MG1·C1(b) | empty values are omitted | `item_ref("X-1", Some("   "), None)`; `item_ref("X-1", None, Some(""))` | both `ItemRef { supplier_id: None, barcode: None, sku: Some("X-1") }` | MC-MG14 §1 |
| MG1·C1(c) | over 128 omitted, 128 kept | a barcode of 129 `A`s; a SKU of exactly 128 `S`s padded by two spaces | barcode `None`; sku `Some(<128 S>)` | MC-MG14 §1, M-MG12 |
| MG1·C2(a) | the search's length rule | `"ab"`, `"  abc "`, 128 chars, 129 chars | `None`, `Some("abc")`, `Some(<128>)`, `None` | MC-MG14 §4 |
| MG1·C3(a) | the set retry schedule | `set_retry_delay_s(1..=8)` | `1, 2, 4, 8, 16, 30, 30, 30` | MC-MG11 §6 |
| MG1·C3(b) | the outbox backoff | `outbox_backoff_ms(1..=11)` | `1000, 2000, 4000, …, 512000, 600000, 600000` (doubling, capped at 600 000) | MC-MG12 §5 |
| MG1·C4(a) | description from the barcode | `unlinked_description(Some("PSMA-01"), "PSMT-01")` | `"photographing PSMA-01"` | MC-MG11 §1 |
| MG1·C4(b) | description from the SKU | `unlinked_description(None, "PSMT-01")`; `unlinked_description(Some("  "), "PSMT-01")` | both `"photographing PSMT-01"` | MC-MG11 §1 |
| MG1·C4(c) | core holds no contract identifier | the three files `crates/core/src/{domain,ports,mechanisms}/work.rs` read with `include_str!` | none contains `itemId`, `articleNumber`, `X-Beyo`, `X-API-KEY`, `photography_task`, `non_task`, `PHOTOGRAPHY_`, `INSTANCE_SUPERSEDED`, `beyoworkaroundtheclock` (user-facing texts that name Manager are allowed, as `mechanisms/backoff.rs` names Capture One) | H7, 09D §3 |

### Unit test commands
`cargo test -p psm-core --lib work`

## Unit 2 — The Manager adapter, Stockholm's hours, the fake

**Unit id:** `MG1·U2` · **Rows:** MG1·C5–C10 · **Changes app files:** yes

### Goal
`ManagerAdapter` implements `WorkTracker` and `ItemSupplier` over `ManagerHttp` exactly as §5 AD.1–AD.5 say; the real
transport has no redirects and a 15 s timeout; `awake_hours` computes Stockholm's always-awake hours; the fake (AD.6)
exists with its model and script queues.

### Files
New: `crates/integrations/src/work/{mod.rs, manager/mod.rs, manager/transport.rs, manager/wire.rs, manager/hours.rs,
manager/address.rs}`, `crates/testkit/src/fake_manager.rs`, `crates/testkit/tests/suite/manager/{mod.rs,
mg1_adapter.rs}`. Edited: `crates/integrations/{Cargo.toml (chrono-tz), src/lib.rs (pub mod work)}`,
`crates/testkit/src/lib.rs`, `crates/testkit/tests/suite/main.rs` (`mod manager;`).

### Core mechanisms
- AD.3's answer mapping — C5. AD.2's headers and the key's single destination — C6. AD.4's bodies — C7. AD.5's wake
  answers — C8. AD.1's addresses — C9. Stockholm's hours (wake §1; MC-MG12 §6) — C10.

### Ordered tasks
1. `address.rs` `checked_server` (AD.1).
2. `transport.rs`: `ManagerHttp`, `HttpCall`, `HttpReply` (status, body bytes), `NetError { Timeout, Connect,
   Other }`; `ReqwestManager` (one client, `redirect::Policy::none()`, connect 10 s, total 15 s, rustls); `NoTransport`
   (every call `NetError::Connect`).
3. `wire.rs` + `mod.rs`: requests and answers of contract §5.1–§5.4, §6.2, §6.7, §7, §7a and wake §3.4; AD.3 mapping
   in one function `classify(status, body) -> Result<Json, WorkError>`; the key from the secrets port on each call
   (`KEY_ACCOUNT`), attached only to URLs under the server address.
4. `hours.rs`: `awake_hours(now_ms)` with `chrono_tz::Europe::Stockholm`: inside = Mon–Fri 07:00–20:00, Sat–Sun
   10:00–20:00 local; `next_start_ms` = the next 07:00 (Mon–Fri) or 10:00 (Sat–Sun) local start strictly after
   `now_ms` when outside, or the current window's start when inside.
5. `fake_manager.rs` (AD.6) with the §4.8 constants; `TestApp::with_manager()` arrives in U3 (it needs the settings).
6. Tests C5–C10 build the adapter over the fake directly (`ManagerAdapter::new(fake, secrets, settings)`).

### Criteria (6 criteria, 17 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MG1·C5(a) | a 200 envelope | `workers(User)`; fake answers 200 `{"ok":true,"data":{"workers":[{"workerId":"wrk-a","username":"photographer-a"}]},"warnings":[]}` | `Ok([Photographer { worker_id: "wrk-a", username: "photographer-a" }])` | contract §2, §5.2 |
| MG1·C5(b) | 401 and not deployed | 401 `{"ok": false, "error": "Unauthorized."}`; 404 `{"detail":"Not Found"}` | `Err(Refused)`; `Err(NotDeployed)` | contract §2, §3; 09D §4 |
| MG1·C5(c) | every refusal code | `put_activity` answered, one call each, with the envelope `{"ok":false,"error":"<CODE>: x"}` for the 12 codes of AD.3 (statuses as contract §6.8, §7, §7a) and `FOO_BAR` | each maps to AD.3's `Refusal` with its status; `FOO_BAR` → `Other("FOO_BAR")` | AD.3, contract §6.8 |
| MG1·C5(d) | a validation 422 without envelope | 422 `{"detail":[{"loc":["body","sequence"],"msg":"x"}]}` | `Err(Rejected { status: 422, refusal: InvalidRequest })` | AD.3 |
| MG1·C5(e) | asleep and other failures | 502 with an HTML body; 503; 504; `Hang`; `Refuse`; 500; a 302 to `https://elsewhere.test/`; 200 `not json` | `Asleep` ×5; `Server(500)`; `BadReply` (redirect); `BadReply` | AD.3, wake §3.2 |
| MG1·C6(a) | the activity header is explicit | `workers(User)`, `pause_reasons("wrk-a", User)`, `item_status(r, User)`, `put_activity(req, User)`, `read_activity("wrk-a", User)`, `complete(req)`, `mark_inaccurate(req, User)`, `search("PSMT")` | recorded `activity_header`: `user`, `user`, `user`, `user`, `user`, `background`, `user`, `user`; every call `key_sent: true`, host `manager.test` | MC-MG16, wake §2.1 |
| MG1·C6(b) | wake calls carry no key | `wake()`, `wake_status()` | two calls to host `wake.test` paths `/system/wake` (POST), `/system/status` (GET); `key_sent: false`; `activity_header: None` | MC-MG16, wake §3.1 |
| MG1·C6(c) | no redirect, no key elsewhere | the fake answers `workers` with 307 `Location: https://elsewhere.test/api/v1/photography/workers` | exactly one call recorded (to `manager.test`); result `BadReply`; and `ReqwestManager`'s client is built with `Policy::none()` (unit test in `transport.rs` against a local `TcpListener` answering 307: one request received, none to the `Location`) | MC-MG16, M-MG12 |
| MG1·C7(a) | task body | `put_activity` of `Set`, seq 3, take_over true, session 42, observed `2026-12-11T09:15:02.000Z`, `Task` with `ItemRef { supplier_id: "itm_1", barcode: "PSMA-01", sku: "PSMT-01" }`, worker `wrk-a` | `PUT /api/v1/photography/workers/wrk-a/activity` body exactly `{"instanceId":<id>,"sequence":3,"intent":"set","takeOver":true,"sessionRef":"42","observedAt":"2026-12-11T09:15:02.000Z","activity":{"kind":"photography_task","item":{"itemId":"itm_1","articleNumber":"PSMA-01","sku":"PSMT-01"}}}` (key order free; compared as JSON) | contract §6.2, AD.4 |
| MG1·C7(b) | published, unlinked, nothing | `Published` with `ItemRef { sku: "PSMT-04" }` and reason `rsn-photos`; `Published` without item and description `photographing PSMA-02`; `activity: None` heartbeat | `{"kind":"non_task","item":{"sku":"PSMT-04"},"pauseReasonId":"rsn-photos"}`; `{"kind":"non_task","pauseReasonId":"rsn-photos","description":"photographing PSMA-02"}` (no `item` key); `"intent":"heartbeat","activity":null` | contract §6.2, MC-MG11 §1 |
| MG1·C8(a) | the status body | wake answers `{"version":1,"state":"STARTING","phase":"DATABASE","retry_after_seconds":3,"estimated_remaining_seconds":40,"message_code":"x"}`; `READY`; `SLEEPING`; `FAILED` with `"needs_operator":true` | `Starting { phase: Some(Database), retry_after_s: 3 }`; `Ready`; `Sleeping`; `Failed { needs_operator: true }` | wake §3.4 |
| MG1·C8(b) | unknown and errors | `{"version":2,"state":"READY"}`; `{"version":1,"state":"DOZING"}`; 429; 503; `Hang`; 403; 404 | `Unknown`; `Unknown`; `RateLimited` ×3; `Refused(403)`; `Refused(404)` | wake §3.5, §5, AD.5 |
| MG1·C9(a) | addresses accepted | `https://api-manager.beyoworkaroundtheclock.com/`; `http://127.0.0.1:8765`; `http://localhost:8765`; `http://[::1]:8765` | stored as given without the trailing `/` | AD.1 |
| MG1·C9(b) | addresses refused | `http://manager.example.com`; `https://x.test/api/v1`; `https://u:p@x.test`; `ftp://x.test`; `https://x.test?q=1` | each `None` | AD.1, MC-MG16 |
| MG1·C10(a) | inside and outside the hours (winter) | `awake_hours` at Mon 2026-12-14 05:59 UTC (06:59 Stockholm); 06:00 UTC; Fri 2026-12-18 19:00 UTC (20:00 local); Sat 2026-12-19 08:59 UTC | `inside false, next 2026-12-14 06:00 UTC`; `inside true`; `inside false, next 2026-12-19 09:00 UTC`; `inside false, next 2026-12-19 09:00 UTC` | wake §1, MC-MG12 §6 |
| MG1·C10(b) | daylight saving days | Sun 2027-03-28 (Stockholm moves to UTC+2 at 01:00 UTC) at 03:00 UTC; Sun 2026-10-25 (back to UTC+1) at 03:00 UTC | next start `2027-03-28 08:00 UTC` (10:00 CEST); `2026-10-25 09:00 UTC` (10:00 CET) | MC-MG12 §6, M-MG11 |
| MG1·C10(c) | the Mac's zone does not matter | C10(a)'s first input with the process `TZ` set to `America/New_York` (set inside the test before the call) | the same answer | MC-MG12 §6 |

### Unit test commands
`cargo test -p psm-integrations --lib work::` · `cargo test -p psm-testkit --test suite -- manager::mg1_adapter::`

## Unit 3 — Settings, the key, the Settings commands

**Unit id:** `MG1·U3` · **Rows:** MG1·C11–C15 · **Changes app files:** yes

### Goal
`WorkService` (settings part) reads and writes the `work_tracker` slot, keeps the key in the Keychain through the
redacting secrets, answers Test connection (`background`), the worker and reason lists (`user`, never waking), and the
photographer choice; the desktop commands of §4.6 marked MG1 exist with bindings and window services; `TestApp::
with_manager()` exists.

### Files
New: `crates/core/src/services/work/mod.rs`, `apps/desktop/src-tauri/src/commands/work.rs`,
`apps/desktop/src/services/work.ts`, `crates/testkit/tests/suite/manager/mg1_settings.rs`. Edited:
`crates/core/src/services/mod.rs`, `crates/infra/src/settings_file.rs` (`work_tracker`),
`crates/integrations/src/{lib.rs (App.work, Lanes.work, build, prepare's excluded slots), work/mod.rs (SettingsFileSlot,
WorkRuntime skeleton with instance_id, build_work, with_test_manager)}`, `crates/testkit/src/test_app.rs`
(`with_manager`, `manager: Option<Arc<FakeManager>>`), `apps/desktop/src-tauri/src/{lib.rs, commands/mod.rs}`,
`apps/desktop/src/services/bindings.ts` (generated), `apps/desktop/src/lib/query/readGuard.ts`, the guide files below.

### Core mechanisms
- Settings validation and defaults (09D §4; §4.5) — C11. The key's custody (MC-MG16) — C12. Test connection's
  answers (09D §4) — C13. Lists never wake (MC-MG16) — C14. The photographer choice and the switch's precondition
  (09D §4, card 1) — C15.

### Ordered tasks
1. Infra: `Settings.work_tracker`. Integrations: `SettingsFileSlot` for it (addresses through `checked_server`).
2. Core `WorkService::new(slot, secrets, tracker: Arc<dyn WorkTracker>, supplier, clock, events, health)`:
   `settings()`, `save(patch)`, `key_set(key)`, `key_clear()`, `test()`, `workers()`, `pause_reasons(worker)`,
   `photographer(worker)`. Each save emits `AppEvent::WorkChanged` (add it to `events.rs` and the `TauriEvents` arm,
   `work_changed`). `test()` in MG1: `Asleep` → `network` with detail `Manager did not answer`.
3. Integrations wiring: `App.work`, `Lanes.work` (`WorkRuntime { instance_id }`; no thread yet), `RedactingSecrets`
   reused from `conversations` (move nothing; construct a second instance), `work_tracker` excluded from the rebuild
   diff in `SettingsSetContext::prepare`.
4. Desktop commands and `services/work.ts`; `CLASSES`; regenerate bindings.
5. `TestApp::with_manager()` (§4.8). Tests C11–C15.
6. Guide.

### Criteria (5 criteria, 14 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MG1·C11(a) | defaults | `work_settings_get` on a fresh `TestApp::with_manager()` (`settings.json` without `work_tracker`) | `enabled: false`, `server: "https://api-manager.beyoworkaroundtheclock.com"`, `wake_server: "https://manager.beyoworkaroundtheclock.com"`, `photographers: []`, `current: null`, `pause_reason: null`, `idle_minutes: 10`, `key_stored: false`, status `Not connected` | 09D §4, §4.5 |
| MG1·C11(b) | a save round-trips | save `server: SERVER`, `wake_server: WAKE`, photographers `[wrk-a/photographer-a]`, reason `rsn-photos/Product photos`, `idle_minutes: 25`; restart (`TestApp::kill_and_restart`); get | the same values; `settings.json`'s `work_tracker` holds them and no key of the secrets | §4.5 |
| MG1·C11(c) | refusals | `idle_minutes` 0, 121; `server` `http://manager.example.com` | `InvalidValue` with `Idle pause after must be 1 to 120 minutes`; the same; `Use an https address (http only for this Mac)`; nothing saved | 09D §4, MC-MG9 §2, AD.1 |
| MG1·C12(a) | the key is kept in the Keychain only | `work_key_set("mk-test-1")`; then `work_settings_get`; a `test()` call (fake accepts) | `FakeSecrets` holds `mk-test-1` under `work-tracker-api-key`; DTO `key_stored: true` and no field holds the value; the captured log (testkit `logs`) and every collected event contain no `mk-test-1` | MC-MG16, charter rule 8 |
| MG1·C12(b) | removing the key | `work_key_clear()` | secret gone; `key_stored: false`; status `Not connected`; `enabled` saved as `false` | 09D §4 |
| MG1·C13(a) | Connected | key set; fake `workers` 200 | `work_test` → `{ result: "connected" }`; the recorded call carries `background` | 09D §4, MC-MG16 |
| MG1·C13(b) | refused, not ready | 401; 404 `{"detail":"Not Found"}` | `key_refused` (status `Key refused`); `not_ready` (status `Manager is not ready yet`) | 09D §4 |
| MG1·C13(c) | no answer (before MG4) | `Hang`; `Refuse` | `network` with detail `Manager did not answer`; no call to `wake.test` | 09D §4; MG4 replaces this row |
| MG1·C14(a) | the worker list | `work_workers` | the fake's two photographers in its order; one call `GET /api/v1/photography/workers` with `user` | 09D §4, contract §5.2 |
| MG1·C14(b) | the reason list | `work_pause_reasons("wrk-a")` | `[{ id: "rsn-photos", name: "Product photos" }]`; query `workerId=wrk-a`; `user` | contract §5.3 |
| MG1·C14(c) | lists never wake; nothing without a key | `work_workers` with the fake answering 503; then with no key stored | `Err` text `Manager is asleep · Test connection wakes it` and no call to `wake.test`; with no key: `Err` `Not connected` and no call at all | MC-MG15 §1, MC-MG16 |
| MG1·C15(a) | choosing who's shooting | photographers `[wrk-a, wrk-b]`; `work_photographer_set(Some("wrk-b"))`; then `Some("wrk-x")`; then `None` | `current: "wrk-b"`; `InvalidValue` `Unknown photographer`; `current: null` | card 1 |
| MG1·C15(b) | the switch needs everything | `save(enabled: true)` with no key; with a key but no reason; with key, photographer chosen and reason | refused `Needs a key, a photographer and a pause reason` (twice); third saves `enabled: true` | 09D §4 |
| MG1·C15(c) | Manager off leaves the app alone | `TestApp::with_manager()` with no key: a photo captured into a session the way `a10_arrival_and_published_changes.rs` does, and `items_search("PSMT")` | outcomes equal to `TestApp::new()`'s; the fake records zero calls | M-MG5 |

### Unit test commands
`cargo test -p psm-testkit --test suite -- manager::mg1_settings::` · `cargo test -p psm-desktop --lib` ·
`cd apps/desktop && npm run build && cd ../.. && cargo test -p psm-desktop export_bindings` ·
`cd apps/desktop && npx vitest run src/lib/query` · `npm run typecheck`

## Unit 4 — The local-Manager launcher

**Unit id:** `MG1·U4` · **Rows:** MG1·C16–C18 · **Changes app files:** no

### Goal
`tools/manager_local/` starts an isolated local Manager that our dev app can be pointed at, by reusing Manager's
simulator machinery **without editing Manager's repository**: its own database `psm_local_manager` on the local
Postgres (refused if `DATABASE_URL` is not localhost), migrated to head, seeded with 09D §14.1, its own key and Redis
prefix, the server on `127.0.0.1:8765`, the workers (sweeper) started, a wake stub on `127.0.0.1:8766`, and a readback
of Manager's own records. Dropped on exit.

### Files
New: `tools/manager_local/{run.sh, manager_local.py, seed.py, wake_stub.py, read.py, check.py, README.md}`. Nothing
else.

### Core mechanisms
- Isolation (09D §14): `SIM_DB` set to `psm_local_manager` before `_configure_environment()`; the key replaced after it
  by a stable one kept in `~/.psm-local-manager/key` (made once, mode 600; D2); `REDIS_KEY_PREFIX=psm_local_<pid>`;
  the server started with `SESSION_MANAGER_WORKSPACE_ID` of the seed; workers with `-m` as the simulator does.
- Seed (09D §14.1): one workspace; photographers `psm-test`, `psm-test-2` in the Photography section; one personal pause
  reason `Product photos` allowed for both; items `PSMT-01`…`PSMT-05` with article numbers `PSMA-01`…`PSMA-05`, set up
  per §14.1 (categories Armchair (`seat`) with an upholstery for 01, a `wood` category for 02, none for 03; tasks and
  steps as listed: 01 a task whose only open step is Photography, pending; 02 a READY task, all steps done, no
  Photography step; 03 a task in work with an open Restoration step, no Photography step; 04 no task; 05 a task with
  a pending Photography step, never started). `_seed` (simulator lines 152–288) is the pattern; Manager's models are
  imported only after `_configure_environment()`.
- Wake stub (`wake_stub.py`, a `http.server` thread): `GET /system/status` → `{"version":1,"state":"READY","phase":
  null,"retry_after_seconds":3,"estimated_remaining_seconds":0,"message_code":"ready"}` while the server process is
  alive, `SLEEPING` otherwise; `POST /system/wake` while sleeping restarts the server and answers `STARTING` with
  `phase` stepping `DATABASE` → `SERVER` → `APPLICATION` → `HEALTH_CHECK` (one per status read) until the server
  answers, then `READY`. Never contacts production.
- Commands (`run.sh` resolves Manager's app folder from `PSM_MANAGER_APP`, default
  `~/Desktop/Developer/BeyoApps_2025/ManagerBeyo-app/backend/app`, and runs `manager_local.py` with its
  `.venv/bin/python`, inserting the app folder at `sys.path[0]`): `up [--port 8765] [--wake-port 8766] [--keep-db]`
  (foreground; prints the two addresses, the key file's path and the worker usernames; Ctrl-C stops and drops);
  `key` (copies the key to the clipboard with `pbcopy`; prints nothing of it); `sleep` (signals the running `up` to
  stop the server; the stub then answers `SLEEPING`); `read [SKU…]` (prints, per item: task state, step states,
  working records count and minutes, the open declaration of each test photographer, last heartbeat; through the
  simulator's readers); `check` (C16–C18, below).

### Ordered tasks
1. `manager_local.py` (`up`, `key`, `sleep` through a pid file in `~/.psm-local-manager/`, `read`), `seed.py`,
   `wake_stub.py`, `read.py`, `run.sh`, `README.md` (what it is, the commands, that production is never touched).
2. `check.py`: starts `up` in the background on free ports, runs C16–C18 with `httpx` (Manager's venv has it), stops it,
   and prints `N passed, M failed`.
3. Run `tools/manager_local/run.sh check`; paste its output into the handoff. Confirm `git -C
   ~/Desktop/Developer/BeyoApps_2025/ManagerBeyo-app status --short` is empty before and after.

### Criteria (3 criteria, 8 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MG1·C16(a) | isolated start | `run.sh check` step 1: `up` on free ports | database `psm_local_manager` exists while up; `GET /api/v1/photography/workers` with the key file's key → 200 listing `psm-test`, `psm-test-2`; with a wrong key → 401 | 09D §14 |
| MG1·C16(b) | refuses a remote database | `DATABASE_URL=postgresql+asyncpg://u:p@db.example.com/x run.sh up` | exits non-zero with the simulator's `Refusing to run` message; no database created | 09D §14 |
| MG1·C16(c) | clean exit | stop `up` (SIGINT) | `psm_local_manager` no longer exists (`--keep-db` keeps it); no server or worker process left; Manager's repository status empty | 09D §14 |
| MG1·C17(a) | the scenario items' status | `GET /photography/items/status?sku=PSMT-01` … `05`; `sku=PSMT-99`; `sku=PSMT-01&articleNumber=PSMA-02` | `open` (stepState `pending`), `addable`, `addable`, `unavailable`, `open` (`pending`); 404 `ITEM_NOT_FOUND`; 409 `ITEM_REF_CONFLICT` | 09D §14.1 |
| MG1·C17(b) | search and reasons | `GET /session-manager/items/search?q=PSMT`; `GET /photography/pause-reasons?workerId=<psm-test>` | 5 items; `PSMT-01` `itemType.name` `Armchair`, `majorCategory` `seat`, `upholstery` not null; `PSMT-03` `itemType` null; reasons include `Product photos` | 09D §14.1 |
| MG1·C18(a) | the wake stub | status while up; `sleep`; status; API call; `POST /system/wake`; status until `READY` | `READY`; then `SLEEPING`; API call refused (connection error); `STARTING` with phases in order `DATABASE`, `SERVER`, `APPLICATION`, `HEALTH_CHECK`; then `READY` and the API answers 200 | wake §3.4–§3.5 |
| MG1·C18(b) | readback | `read PSMT-01` after a `PUT …/activity` `photography_task` on `PSMT-01` for `psm-test` (made by `check.py` with `httpx`) | prints `PSMT-01` with step state `working` and one open working record for `psm-test` | 09D §14 |
| MG1·C18(c) | the sweeper runs | `ps` of `up`'s children | `recurring_scheduler_runner`, `task_router_process`, `tasks_worker` alive | 09D §14 (`--with-workers`) |

### Unit test commands
`tools/manager_local/run.sh check`

## Closing gate (once, after the last unit; master_plan_manager.md §8)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` ·
`cd apps/desktop && npm run typecheck` · `npm test`.

## Guide files (flow §7A)
- `docs/guide/02_architecture.md`: a new section **Manager (work tracking and the item supplier)** after §Conversations
  with Pricing: the ports (`ports/work.rs`), `services/work/`, the adapter (`integrations/src/work/manager/`), the
  transport (no redirects, 15 s), the `work_tracker` slot and the Keychain account, the fake; the local launcher
  (`tools/manager_local/`).
- `docs/guide/03_rules_and_principles.md` §Hard constraints: Manager's key only as `X-API-KEY`, only to the configured
  server, never a redirect, never logged; contract words only in `integrations/src/work/manager/wire.rs`; tests never
  call production Manager.
- `docs/guide/04_change_impact.md` §Backend ↔ frontend contract: the `work_*` commands; a new row **Manager adapter ↔**
  contract v2 and the wake addendum, the fake (`fake_manager.rs`), `mg1_adapter.rs`; what breaks: a header or a code
  mapped wrong.
- `docs/guide/05_working.md` §Where the logs are: `work.*` lines (§4.7); a line on `tools/manager_local/`.

## Review mode
The reviewer runs, once: `cargo test -p psm-core --lib work` · `cargo test -p psm-integrations --lib work::` ·
`cargo test -p psm-testkit --test suite -- manager::` · `cargo test -p psm-desktop --lib` ·
`cd apps/desktop && npx vitest run src/lib/query`. The launcher's `check` output in the handoff stands (the reviewer
may run `tools/manager_local/run.sh check` if Docker is up). Also check by reading: `grep -rn "X-API-KEY"
crates apps` finds only the adapter; no `Policy::` other than `none()` in `work/manager/transport.rs`; no contract code
string outside `wire.rs` and tests; no file under Manager's repository changed.

## Manual try-out (the narrative is built from this)
Nothing new is on screen. In Terminal:
1. `tools/manager_local/run.sh up` — it says where the local Manager listens (`http://127.0.0.1:8765`) and its wake
   stub (`http://127.0.0.1:8766`), and lists the test photographers `psm-test` and `psm-test-2`.
2. In a second Terminal: `tools/manager_local/run.sh read` — five test pieces `PSMT-01`…`PSMT-05` with their task and
   step states.
3. Press Ctrl-C in the first Terminal: the local Manager stops and its database is removed.

## Review log

### 2026-12-11 · implement r1 (codex → claude-opus)
**Built.** U1 the work types, ports and helpers (`domain/work.rs`, `ports/work.rs`, `mechanisms/work.rs`). U2 the
Manager adapter (`integrations/src/work/manager/`: `wire.rs` the envelope and code mapping, `transport.rs` reqwest with
no redirects and 10 s connect / 15 s total, `address.rs`, `hours.rs` Stockholm's awake hours) and the HTTP-level fake
(`testkit/src/fake_manager.rs`) with a contract model including the observed quirks P1, P3 and P4. U3 `WorkService`
(settings, Keychain key, Test connection, workers, pause reasons, photographer), the `work_tracker` slot, the eight
`work_*` commands with bindings, wrappers and read-guard classes, and the four guide files. U4 `tools/manager_local/`
(`up`/`key`/`sleep`/`read`/`check`); `run.sh check`: 36 passed, 0 failed.
**Who.** Codex committed U1 and U2 and left U3 half-done, then stopped (capacity, then usage limit); the runner
relaunched the session on Claude Opus. The U2 corrections commit fixes Codex's code: the wake POST's 202 was read as
unavailable; a 3xx with an empty body was read as invalid JSON rather than a redirect; the `pause-reasons` query was
not encoded; test hosts were hard-coded in production `build_work`; Test connection without a key reported a network
error; `instance_id` lacked `psm-`; the fake had no model and no key check; C5(c) went through `workers` rather than
the activity PUT; C10(a) lacked the Saturday case.
**Assumptions.** An empty key is refused with "Paste the API key"; Test connection without a key answers "Not
connected" and makes no call; removing the current photographer from the list clears the choice; a setup that lacks
key, photographer or reason saves `enabled: false`; the live transport is created on the first call; the activity body
is cached per (instance, sequence) so a retry sends the same bytes (AD.4); the fake answers any host; C15(c) compares
against `TestApp::with_fake_shop()` (an app with a document, so a photo can arrive) rather than `TestApp::new()`;
the launcher's `up` always recreates the database (`--keep-db` keeps it only after exit); the stub's READY carries
`message_code: "ready"`; the launcher runs from Manager's `app/` folder because Manager's settings read `.env`
relative to the working folder (nothing is written there).
**Deviations.** Row C3(b) lists 12 values for 11 inputs; the test checks 1..=12 (n = 12 is the second 600000). Manager's
git repository is `ManagerBeyo-app/backend`, not `ManagerBeyo-app` (that folder is not a repository): the
before/after status checks run against `backend` (empty both times, HEAD `944cb02c`). `X-API-KEY` appears in the
adapter, its transport test and the fake (which reads it), not only in the adapter.

### 2026-12-11 · review r1 (opus) · APPROVED_WITH_NOTES
**Gate.** Tracker `IMPLEMENTED`; checkpoints `4ba7a8f0`, `05cdf4e2`, `73f6287d`, `a25c92cc`, `e297f862`, close `b61a13fc`
in `git log`. **Perimeter.** `git diff --stat 4ba7a8f0^ e297f862` = the handoff's 43 code/tool/guide paths exactly; the
close commit adds only this plan (Tracker + Review log) and the implementer handoff. No existing test file changed.
**Checks (Review mode, reviewer run on code tree `e297f862`).** `cargo test -p psm-core --lib work` 9/0 ·
`cargo test -p psm-integrations --lib work::` 1/0 · `cargo test -p psm-testkit --test suite -- manager::` 31/0 ·
`cargo test -p psm-desktop --lib` 154/0 · `npx vitest run src/lib/query` 25/0 · `tools/manager_local/run.sh check`
36 passed 0 failed (reviewer re-run, Docker up, 13 s). Closing-gate stamp (workspace, clippy, fmt, typecheck, npm
test) stands. Read checks: `X-API-KEY` only in the adapter (`manager/mod.rs:86`), its transport unit test and the fake;
the only `Policy::` in `transport.rs` is `none()`; no contract code or field name outside `wire.rs` except the header
name `X-Beyo-Activity` in the adapter's `mod.rs` (adapter folder, H7 holds); Manager's repository
(`ManagerBeyo-app/backend`) status empty, HEAD `944cb02c`.
**Verified correct.** C1–C4: helpers read against MC-MG14 §1/§4, MC-MG11 §1/§6, MC-MG12 §5 (char counts, trim, caps);
C4(c) scans the three core files for split-literal words. C5: `wire::classify` order (5xx/401/3xx before parse; 404
bare `detail` → NotDeployed; 422 without `ok` → InvalidRequest; 404/409/422 envelope code before `:`) = AD.3 table;
C5(c) drives all 13 codes through the activity PUT. C6: key read per call, attached only under `<server>/`; wake calls
carry neither header; the real `ReqwestManager` test would panic on a followed 307 (destination never answers →
timeout) and asserts 307 returned. C7: bodies compared as JSON, `activity: null` key present on heartbeat. C8: AD.5
(200/202 parse, 429/5xx/transport → RateLimited, 403/404 → Refused). C9: `checked_server` (scheme, loopback host,
path, query, fragment, userinfo). C10: `hours.rs` in `chrono_tz::Europe::Stockholm` only; DST cases re-derived. C11–C15:
`WorkService` merge/validate/write (address refusal in `SettingsFileSlot::write` before the file is touched), key via a
second `RedactingSecrets`, log captured unredacted in C12(a), Test connection `background`, lists `user` and no
`/system` call, no-key paths make no call; C15(c) zero fake calls and equal outcomes. Desktop: 8 commands thin
(`spawn_blocking` → service), registered; `CLASSES` gains the 8 exports; `WorkSettingsPatchDto_Deserialize` keeps
every field optional, so an absent `current` never clears the photographer. Guide: four files updated as listed.
**Assumptions** (none contradicts 09D): read against §4, card 1, MC-MG11 §1, MC-MG16. The one with a product
consequence — a save that leaves the key, photographer or reason unset also saves the switch off (so "Nobody" → a
photographer leaves tracking off) — is reported to the owner in the narrative and noted for MG3 (backlog note 1).
**Findings.** None blocking (B1–B4: none).
**Notes** (→ `docs/implementation/backlog_manager/MG1_connection.md`): (1) switch coupled to photographer/reason and
MG3·C5(a)'s "no current, switch on" state unreachable through the service; (2) Test connection's remembered answer is
lost on any `App::build` rebuild; (3) `wake_call` maps `NetError::Other` to `RateLimited` (AD.5: Unavailable);
(4) `--keep-db` (C16(c) parenthesis) not exercised by `check`; (5) `check`'s "exited after SIGINT" also passes after the
fallback kill; (6) plan step 3's `git -C ManagerBeyo-app` path is not a repository (`backend` is) — fold into later plans.
**Lessons for the plans.** C3(b) lists 12 outputs for 11 inputs. MG3·C5(a) should say how its "switch on, no
photographer" fixture is made (seeded `settings.json`) or the coupling be revisited first.
