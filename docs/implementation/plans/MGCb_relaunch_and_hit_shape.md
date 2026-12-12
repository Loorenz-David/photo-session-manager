---
phase: MGCb_relaunch_and_hit_shape
title: Manager corrections, backend — after a crash the relaunched app takes back its own leftover time (never another Mac's), the hit shape drops upholstery and the swatch, and a single listed photographer is the one shooting
difficulty: high
projection: no
depends_on: [MGCa_header_avatar_and_cards]
blocked_on: none
---
# MGCb — Crash relaunch, the hit shape, the single photographer (book `09D` §4, §5, §6.5; E36–E37; corrections MGC2, MGC1 backend, MGC3 backend)

**Tracker:** APPROVED (2026-12-12, opus, review r1 APPROVED_WITH_NOTES: perimeter `b8291072^..ebf1e841` = the declared paths (incl. the two disclosed table registries); review-mode `manager::` 236/236, desktop lib `work` 7/7, typecheck green (reviewer run, code tree `85035f40`); the implementer's full stamp stands (suite 2565, npm 309 / 2232); live check re-run by the reviewer on clean `85035f40`: 31/31, both MGCb·C5 rows PASS; all 25 rows have a boundary test that fails on a wrong outcome; `launch()` swaps first, `takeOver: true` at launch only through `launch_take_over`, no other cause changed; no upholstery/swatch left in core, integrations or src-tauri; H1–H8 hold; no assumption contradicts 09D; 3 backlog notes; 0 owner cards; handoff_MGCb_relaunch_and_hit_shape_review_r1.md)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
**MGC2 (card MG3-1 (b), E36):** the Mac keeps the `instanceId` of its last launch. At the next launch, when Manager's
`current` activity is owned by that instance (this Mac's own leftover from a crash or a forced quit), the launch `set`
carries `takeOver: true`: Manager accepts it, this launch owns the time, no "Continued on another device" latch, and
the photographer's next session is tracked without pressing Track here (backlog MG3 note 1). Another Mac's activity,
or anything older than the last launch, is never taken over; the launch still never wakes Manager.
**MGC1 backend (E36):** a hit no longer carries upholstery or a swatch: the core view, the command DTO, the phone
answer and the image kinds drop them (the window stopped reading them in MGCa).
**MGC3 backend (E37):** when Settings lists exactly one photographer, that photographer is the one shooting.
**Not here:** any screen (MGCa); the launch `set` still names §6.1's state (normally nothing: R-MG2); heartbeats,
latches, wake rules and every other `takeOver` cause are unchanged (MC-MG11 §4).

## How to work this plan (flow.md §10, master_plan_manager.md §3 and §12)
One runner phase of 2 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `MGCb·C<n>(<row>)`. Tests are named after their row (`mgcb_c2a_<slug>`).
- **Open details:** book `09D` §4, §5, §6.5 (E36, E37); `master_plan_manager.md` §5 (TK contracts), §12 (this track's
  names and choices); then the smallest option. Record each under **Assumptions** in the Review log.
- **difficulty: high.** The one rule that must not break: this Mac never sends `takeOver: true` at launch unless
  Manager's `current` is owned by the instance id this Mac's database recorded at its previous launch reconciliation.
  Fail closed: anything unreadable means `takeOver: false`.
- §3's Perimeter rule applies. Existing suites stay green unchanged, except these **declared re-derivations** (each
  listed in the handoff with its old and new outcome):
  - `crates/testkit/tests/suite/manager/mg3_lifecycle.rs` `mg3_c19a_launch_reads_then_says_nothing_as_a_new_instance`:
    its relaunch is exactly this Mac's own leftover. Old: the launch `set` carries `takeOver: false` (and is refused
    409). New: `takeOver: true`, accepted (it becomes MGCb·C2(a)'s twin; rename the test
    `mg3_c19a_launch_reads_then_takes_back_its_own_leftover`, its doc naming E36).
    `mg3_c19b` (Manager asleep) and `mg3_c19c` (another Mac owns it) stay green unchanged.
  - `crates/testkit/tests/suite/manager/mg1_settings.rs` `mg1_c11b_a_save_round_trips_across_a_restart`: one listed
    photographer, no choice. Old: the slot's `"current": null`. New: `"current": "wrk-a"` (C8).
  - `crates/testkit/tests/suite/manager/{mg6_search.rs, mg6_pick.rs, mg6_phone.rs}`: expectations built on
    `upholstery`, `has_swatch` or the swatch image drop those fields (known: `mg6_c2a_the_answer`'s view;
    `mg6_c15a_same_search_as_the_mac`'s phone item keys; `mg6_c15c_no_url_ever` keeps its assertion on the remaining
    keys). `mg6_pick.rs` `mg6_c10d_the_swatch_the_same_way` is deleted (the swatch no longer exists; C7 proves its
    refusal).
  - `apps/desktop/src/features/manager/__tests__/{mg8_search_group.test.tsx, mgca_cards.test.tsx}`: type-only — the
    typed hit fixtures drop `upholstery` and `has_swatch` after the bindings regenerate; no expectation changes.
  - Any MG9 live row whose outcome changes (none expected: MG9's restarts happen while Manager's `current` is null).
- **Declared additions outside the work service:** `crates/testkit/src/test_app.rs` gains
  `TestApp::with_shared_manager(fake: Arc<FakeManager>)` (a second wired app, its own database, the same fake: C4).
  `crates/testkit/src/fake_manager.rs` changes only if its model lacks a rule C2–C4 rely on (it already applies §6.6:
  a non-owner `set` with `takeOver: true` is accepted and becomes the owner, `fake_manager.rs` ~411–426); name any
  change in the handoff.
- **Never in the suite:** production Manager or Shopify; the network. Tests use the fake Manager. The live row (C5)
  runs only through `tools/manager_local/run.sh live` against the local Manager.
- **Test homes:** `crates/testkit/tests/suite/manager/{mgcb_relaunch.rs, mgcb_shape.rs}` (new; `mod.rs` gains them);
  the C7(a) row as a unit test in `apps/desktop/src-tauri/src/commands/work.rs`'s test module; C5 in
  `crates/testkit/examples/manager_live.rs`. One test stem: `cargo test -p psm-testkit --test suite --
  manager::mgcb_relaunch::`.
- **Reviewer notes** go to `docs/implementation/backlog_manager/MGCb_relaunch_and_hit_shape.md` (new).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The launch remembers its instance and takes back only its own leftover (MGC2); the live row | 5 | 15 | yes (core, infra, testkit) |
| U2 | The hit shape without upholstery or swatch (MGC1); the single photographer (MGC3); bindings; guide | 3 | 10 | yes (core, integrations, desktop, guide) |
| **Total** | | **8** | **25** | |

## Read first (whole milestone)
- `master_plan_manager.md` §4.4 (storage via `ensure_work_tables`), §4.7 (log lines), §5 TK (the tracker), §12 (this
  track: `work_instance`, `swap_work_instance`, `launch_take_over`, `shooting`, log lines, choices D13–D24).
- Book `09D` §6.5 (crash relaunch, E36), §6.6 (the contract's takeover rule), §5 (E36: upholstery neither shown nor
  stored), §4 (E37: the single photographer), §16 card MG3-1.
- `backlog_manager/MG3_activity_tracker.md` note 1 (the bug this fixes).
- Code: `crates/core/src/services/work/tracker.rs` (`launch()` ~1015, `new_set` ~809, the launch gate in `next_step`
  ~849, the owner check ~1137); `crates/core/src/services/work/mod.rs` (`config()` ~199, `save_with`, `photographer`);
  `crates/core/src/mechanisms/work.rs`; `crates/core/src/ports/store.rs` (the work methods ~738);
  `crates/infra/src/sqlite/{ensure.rs (ensure_work_tables ~571), store.rs}`; `crates/core/src/domain/work.rs`
  (`ActivityState`, `SupplierHit`, `Upholstery`); `crates/core/src/services/work/supplier.rs` (`SupplierHitView`,
  `UpholsteryView`, `ImageKind`, `image()`); `crates/integrations/src/work/manager/wire.rs` (~333);
  `apps/desktop/src-tauri/src/commands/work.rs` (`SupplierHitDto` ~489, `SupplierUpholsteryDto`, `SupplierImageDto`
  ~670, `fold_dto`); `crates/integrations/src/phone/routes.rs` (~1466–1481 the hit JSON, ~1524–1528 `which`);
  `crates/integrations/src/session_actions.rs` (~536); `crates/testkit/src/{test_app.rs (with_manager ~794,
  kill_and_restart ~860), fake_manager.rs (put_activity ~395)}`; `crates/testkit/tests/suite/manager/
  {mg3_lifecycle.rs, mg3_answers.rs (tracking_a ~86), mg3_inputs.rs (configured ~73, activity_calls ~120),
  mg3_sender.rs (sent ~32, shape ~65, set ~71)}`; `crates/testkit/examples/manager_live.rs` (`scenarios()` ~566).

## What planning found (verified, 2026-12-12, HEAD `5783af27`)
- Each launch makes a new `instanceId` in `WorkRuntime::new()` (`crates/integrations/src/work/mod.rs`) and nothing
  stores it. `launch()` reads the activity (`user`), ignores what an `Ok` says, and always sends
  `new_set(…, Some(false), Kind::Launch)`. With probe P4 a fresh instance's `set` while the crashed instance's
  `current` runs is refused 409 `INSTANCE_SUPERSEDED`, which latches Superseded: time stays stopped until Track here or
  a photographer change (backlog MG3 note 1). `mg3_c19a` pins today's `takeOver: false`.
- `launch()` runs once per process, only when not Off, after the window's first report or 5 s (`next_step` ~849:
  `inner.launched` is set before the step). Every `set` of an instance therefore leaves after its launch step started,
  so an id recorded **first thing in `launch()`** is recorded before the instance can own anything.
- `ActivityState` already carries `owner_instance_id` and `current` (`domain/work.rs` ~115), so the decision needs no
  new port call: the launch `GET`'s answer holds both.
- `WorkService` has the store (`mod.rs` ~138); the `Store` trait has one implementation (`SqliteStore`). Work tables are
  created in `ensure_work_tables` (`ensure.rs` ~571).
- The fake Manager already models §6.6: `takeOver: true` from a non-owner is accepted and the sender becomes the owner
  (`fake_manager.rs` ~411–426). A `set` naming nothing pauses the current step and leaves `current` null.
- The upholstery chain: Manager's wire (`wire.rs` ~333 parses `upholstery` and its `imageUrl`) → `SupplierHit.upholstery`
  → `SupplierHitView.upholstery`, `has_swatch` → `SupplierHitDto` (`upholstery`, `has_swatch`), `SupplierImageDto::Swatch`
  → the phone's hit JSON (`"upholstery"`) and `which=swatch`. `session_actions.rs` ~536 and `mechanisms/work.rs` ~408
  only fill `upholstery: None`. The fake keeps sending Manager's real `upholstery` (it is Manager's shape, not ours).
- All settings reads go through `WorkService::config()` (`mod.rs` ~199): `settings()`, `save_with`, `key_clear`,
  `crates/core/src/services/work/correction.rs` ~88 and the tracker's `cached()` (which `crates/core/src/services/work/outbox.rs`'s frozen worker uses). `save_with` clears a
  `current` no longer listed and refuses `enabled: true` while key, `current` or pause reason is missing.

## Unit 1 — The launch remembers its instance

**Unit id:** `MGCb·U1` · **Rows:** MGCb·C1–C5 · **Changes app files:** yes

### Goal
The database keeps one row: the instance id of the last launch reconciliation. `launch()` swaps it for its own first,
then decides `takeOver` from the launch `GET`'s answer and the previous id (§12 TK-L).

### Files
New: `crates/testkit/tests/suite/manager/mgcb_relaunch.rs`. Edited: `crates/infra/src/sqlite/ensure.rs`
(`work_instance`), `crates/core/src/ports/store.rs` and `crates/infra/src/sqlite/store.rs` (`swap_work_instance`),
`crates/core/src/mechanisms/work.rs` (`launch_take_over`), `crates/core/src/services/work/tracker.rs` (`launch()`),
`crates/testkit/src/test_app.rs` (`with_shared_manager`), `crates/testkit/tests/suite/manager/{mod.rs,
mg3_lifecycle.rs (C19(a), declared)}`, `crates/testkit/examples/manager_live.rs` (C5),
`docs/intention/evidence/manager_live_check.md` (regenerated by the live run, when it runs).

### Core mechanisms
- `swap_work_instance(instance_id, at) -> Result<Option<String>>` — one transaction: read the row's `instance_id`
  (none on a fresh database), upsert this one with `launched_at = at`, return the previous — C1.
- `launch_take_over(state: &ActivityState, previous: Option<&str>) -> bool` (pure) — `state.current.is_some()` and
  `previous` is some, non-empty and equal to `state.owner_instance_id` — C2.

### Ordered tasks
1. `ensure_work_tables`: `CREATE TABLE IF NOT EXISTS work_instance (id INTEGER PRIMARY KEY CHECK (id = 1),
   instance_id TEXT NOT NULL, launched_at INTEGER NOT NULL)`.
2. The port method and its SQLite body.
3. `launch_take_over` with its unit test (the C2 table on values).
4. `launch()`: first, `swap_work_instance(self.tracker.instance_id(), self.clock.now_ms())`; an error is logged
   `work.launch previous=unreadable` and counts as no previous. Then as today; on an `Ok(state)` the launch `set` is
   `new_set(…, Some(launch_take_over(&state, previous.as_deref())), Kind::Launch)` and the line
   `work.launch own_leftover=<bool>` is logged. An `Err` read sends nothing, as today. Nothing else in the tracker changes.
5. `TestApp::with_shared_manager`; tests C1–C4; re-derive `mg3_c19a`.
6. C5: append the scenario at the end of `scenarios()` in `manager_live.rs` and run `tools/manager_local/run.sh live`
   (it writes `docs/intention/evidence/manager_live_check.md`). If this session cannot run it (the sandbox forbids the
   local Manager's ports or its Postgres), say so in the Review log with the exact error; the orchestrator runs it
   before review, as for MG9.

### Criteria (5 criteria, 15 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MGCb·C1(a) | the database (`rusqlite` read of `a.app.paths.db()`) | `configured()`; tick 5 s (the launch runs) | `work_instance` holds exactly one row whose `instance_id` equals the `instanceId` of the launch `set` | 09D §6.5 "the Mac keeps its last launch's instanceId", §12 TK-L |
| MGCb·C1(b) | the database across launches | then `kill_and_restart`, tick 5 s | still exactly one row; its `instance_id` is the new launch `set`'s `instanceId`, different from (a)'s | §12 TK-L |
| MGCb·C1(c) | a launch that never runs | `configured()`, tick 5 s (row = I1); switch off (`enabled: false`); `kill_and_restart`; tick 10 s | no activity call after the restart; the row still holds I1 | §12 TK-L "the last launch reconciliation", D14 |
| MGCb·C2(a) | the launch `set`, own leftover | `tracking_a()` (instance I1 tracking `PSMT-01`; Manager's `current` owned by I1); `kill_and_restart`; tick 5 s | the calls after the restart are exactly `GET` (`user`) then `PUT` (`user`); the `PUT` has `intent` `set`, `activity` null, `takeOver` `true`, an `instanceId` I2 ≠ I1, `sequence` 1; it is answered 200; the fake's `ownerInstanceId` is I2; the tracker's state is not `Superseded` | 09D §6.5 (E36), card MG3-1 (b) |
| MGCb·C2(b) | another Mac | a configured app launched once (row = I1); `kill_and_restart`; the fake's `GET` scripted to answer `ownerInstanceId` `psm-another` with a running `current`, then 409 `INSTANCE_SUPERSEDED` | the launch `PUT` carries `takeOver` `false`; the state becomes `Superseded`; 300 s of ticks send nothing more | 09D §6.5 "another Mac's activity is never taken over", `mg3_c19c` |
| MGCb·C2(c) | own instance, nothing running | `tracking_a()`, then the session is left (idle) so Manager's `current` is null with owner I1; `kill_and_restart`; tick 5 s | the launch `PUT` carries `takeOver` `false` and is answered 200 | §12 TK-L "current is some" |
| MGCb·C2(d) | nothing recorded | a fresh database (first launch ever) and the fake's `GET` scripted to answer `ownerInstanceId` `psm-old` with a running `current`, then 409 `INSTANCE_SUPERSEDED` | `takeOver` `false`; the state becomes `Superseded` | §12 TK-L, fail closed |
| MGCb·C2(e) | two launches ago | `tracking_a()` (I1); `kill_and_restart` (I2 launches and owns it); `kill_and_restart` again (I3), the fake's `GET` scripted to answer `ownerInstanceId` I1 with a running `current`, then 409 | I3's launch `PUT` carries `takeOver` `false` | §12 TK-L "only the last launch" |
| MGCb·C2(f) | the read fails | `tracking_a()`; `kill_and_restart`; the fake answers the launch `GET` 503 | no `PUT` and no call to the wake address in the next 30 s; the row holds the new instance (the swap came first) | 09D §6.5 "never wakes Manager", `mg3_c19b` |
| MGCb·C3(a) | crash, relaunch, keep shooting | `tracking_a()` (session `s7`, `PSMT-01`); `kill_and_restart`; tick 5 s; the photographer opens `s7` (input + report); tick 1 s | after the launch `PUT`, the next `PUT` is a `set` of `photography_task` `PSMT-01` with `takeOver` `true` from I2, answered 200; no answer after the restart is a 409; the tracker's state is tracking `PSMT-01`; no Track here was pressed | backlog MG3 note 1, 09D §6.5 |
| MGCb·C3(b) | heartbeats after it | then 60 s | one `heartbeat` from I2, answered 200 | 09D §6.3 |
| MGCb·C4(a) | two Macs, one Manager | Mac A `tracking_a()`; Mac B = `TestApp::with_shared_manager(A's fake)`, configured for the same photographer, launched once, then `kill_and_restart` and tick 5 s | B's launch `PUT` carries `takeOver` `false`, is answered 409 `INSTANCE_SUPERSEDED`; B's state is `Superseded`; the fake's owner is still A's instance; A's next heartbeat is answered 200 | 09D §6.5 "never another Mac" |
| MGCb·C4(b) | the other Mac crashed | then A is killed (no quit) and B is restarted again; tick 5 s | B's launch `PUT` still carries `takeOver` `false` (A's instance is not B's previous) | 09D §6.5 |
| MGCb·C5(a) | the live check (local Manager) | the live app opens `PSMT-01` (tracking, owner I1); `kill_and_restart`; tick 5 s | row `MGCb·C5(a) after a crash the launch set takes back this Mac's own activity (takeOver true, applied, owner the new instance)` passes: the launch `PUT` has `takeOver` `true`, status 200, and Manager's `ownerInstanceId` is the new launch's | 09D §6.5 (E36), probe P4 |
| MGCb·C5(b) | the live check | then the app opens `PSMT-01` again | row `MGCb·C5(b) after the relaunch PSMT-01 is booked without Track here` passes: no 409 since the restart and `PSMT-01`'s Photography step is `working` | backlog MG3 note 1 |

### Unit test commands
`cargo test -p psm-testkit --test suite -- manager::mgcb_relaunch::` ·
`cargo test -p psm-testkit --test suite -- manager::mg3_` · `cargo test -p psm-core work` ·
`tools/manager_local/run.sh live` (C5; see task 6)

## Unit 2 — The hit shape and the single photographer

**Unit id:** `MGCb·U2` · **Rows:** MGCb·C6–C8 · **Changes app files:** yes

### Goal
Upholstery and the swatch leave every layer we own (§12 HS); `category` and the preview stay. A single listed
photographer is the one shooting (§12 SP).

### Files
New: `crates/testkit/tests/suite/manager/mgcb_shape.rs`. Edited: `crates/core/src/domain/work.rs` (`SupplierHit`
without `upholstery`; `Upholstery` removed), `crates/core/src/services/work/supplier.rs` (`SupplierHitView` without
`upholstery`/`has_swatch`; `UpholsteryView` and `ImageKind::Swatch` removed), `crates/core/src/mechanisms/work.rs`
(`shooting`; the test helper ~408), `crates/core/src/services/work/mod.rs` (`config()`, `save_with`),
`crates/integrations/src/work/manager/wire.rs` (the upholstery field is not read), `crates/integrations/src/
session_actions.rs` (~536), `crates/integrations/src/phone/routes.rs` (the hit JSON; `which`),
`apps/desktop/src-tauri/src/commands/work.rs` (`SupplierHitDto`, `SupplierUpholsteryDto` removed,
`SupplierImageDto::Swatch` removed, `fold_dto`; the C7(a) test), `apps/desktop/src/services/bindings.ts`
(regenerated), the declared test files, guide files below.

### Core mechanisms
- `shooting(settings: &WorkSettings) -> Option<String>` (pure) — `current` when it is listed; else the only listed
  photographer's `worker_id` when exactly one is listed; else none — C8.

### Ordered tasks
1. Remove the upholstery chain bottom-up (domain → wire → view → DTO → phone JSON → image kinds); the fake Manager is
   unchanged and still sends `upholstery` (the wire must tolerate it).
2. Regenerate bindings: `cd apps/desktop && npm run build && cd ../.. && cargo test -p psm-desktop export_bindings`;
   fix the two declared window fixtures (type-only).
3. `shooting` with its unit test; `config()` returns settings with `current = shooting(&s)`; `save_with` applies it
   after the patch and before `complete` is computed (so it is stored).
4. Re-derive the declared tests; tests C6–C8; guide.

### Criteria (3 criteria, 10 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MGCb·C6(a) | the search command's answer (the view the `items_supplier_search` command returns, serialized) | the fake answers `ARMCHAIR`-like data with Manager's `upholstery` and its image URL; search `PSMT` | each hit's JSON keys are exactly `barcode`, `category`, `has_preview`, `proposed_type`, `sku`, `supplier_id`; the hit is found (Manager's extra field does not break parsing) | 09D §5 (E36) "upholstery is neither shown nor stored" |
| MGCb·C6(b) | the phone search (`GET /api/phone/v1/items/search/manager`) | the same | each item's keys are exactly `barcode`, `category`, `folded`, `kind`, `proposed_type`, `sku`, `supplier_id` | 09D §5, MG6·C15 carried |
| MGCb·C6(c) | the generated bindings | `apps/desktop/src/services/bindings.ts` after regeneration | `SupplierHitDto` has no `upholstery` and no `has_swatch`; no type `SupplierUpholsteryDto`; `SupplierImageDto` is `"preview"` | §12 HS |
| MGCb·C7(a) | the IPC (`SupplierImageDto` deserialization, lib test) | `"preview"`; `"swatch"` | `Preview`; an error | §12 HS |
| MGCb·C7(b) | the phone image route | after a search, `…/items/search/manager/image?which=swatch`; `which=other`; `which=preview` | `swatch` is refused exactly as `other` (same status, same body); no image request reaches the fake for it; `preview` answers the `data_url` as before | §12 HS, MG6 carried |
| MGCb·C8(a) | `WorkService::settings()` | a slot written by an earlier build: `photographers` `[A]`, `current` null | `current` is `wrk-a` | 09D §4 (E37) "when Settings lists exactly one photographer, that photographer is the one shooting" |
| MGCb·C8(b) | settings with two | `[A, B]`, `current` null; then `photographer(None)` with `[A]` only | the first: `current` null and the tracker Off (`not_configured`); the second answers `current` `wrk-a` | 09D §4, D18 |
| MGCb·C8(c) | one save turns it on | key stored; one `save` with `photographers` `[A]`, a pause reason and `enabled: true` | accepted; the answer and the slot have `enabled` true and `current` `wrk-a` | 09D §4 (E37), MGC3 |
| MGCb·C8(d) | removing the other | key, `[A, B]`, `current` `wrk-b`, a reason, enabled; save `photographers` `[A]` | `current` `wrk-a`; `enabled` stays true | 09D §4 |
| MGCb·C8(e) | the tracker follows | key, `[A]` only (no choice ever made), a reason, enabled; open `PSMT-01`'s session (input + report) | the first `set` goes to `wrk-a`'s activity route | 09D §4, §6.1 |

### Unit test commands
`cargo test -p psm-testkit --test suite -- manager::mgcb_shape::` · `cargo test -p psm-testkit --test suite --
manager::mg6_` · `cargo test -p psm-testkit --test suite -- manager::mg1_` · `cargo test -p psm-desktop --lib work` ·
`cd apps/desktop && npm run typecheck`

## Closing gate (once, after the last unit; master_plan_manager.md §8)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` ·
`npm run typecheck` · `npm test`.

## Guide files (flow §7A)
- `docs/guide/02_architecture.md` §Manager: the instance line (~1128) gains "the last launch's id is kept in
  `work_instance`; the launch `set` takes back only that instance's running activity"; the hit line (~1193) loses
  `has_swatch` and upholstery; the settings line names the single-photographer rule.
- `docs/guide/03_rules_and_principles.md` (~17, Manager rules): "a hit is the preview only (no swatch, no upholstery)";
  "the launch takes over only this Mac's previous instance".
- `docs/guide/04_change_impact.md` §Manager: changing `launch()` or `work_instance` → `mgcb_relaunch.rs` and the live
  check; changing the hit shape → the Mac card, the phone card and the phone route together; §Persistence: the
  `work_instance` table.

## Review mode
The reviewer runs, once: `cargo test -p psm-testkit --test suite -- manager::` · `cargo test -p psm-desktop --lib work` ·
`cd apps/desktop && npm run typecheck`, and reads `docs/intention/evidence/manager_live_check.md` for C5 (both rows
passed, dated after the implementer's last commit). The implementer's closing stamp stands. Also check by reading:
`launch()` swaps before anything else; `takeOver: true` at launch has no path but `launch_take_over`; no other `takeOver`
cause changed; no `upholstery` or `swatch` left in `crates/core`, `crates/integrations` (except the wire's tolerated
input) or `apps/desktop/src-tauri`.

## Manual try-out (the narrative is built from this)
With the local Manager up (`tools/manager_local/run.sh up`) and the dev app on scratch data
(`cd apps/desktop && PSM_DATA_DIR=$HOME/psm-manager-dev npm run tauri -- dev`), Settings → Manager configured, Time
tracking on:
1. In Settings → Manager keep only `psm-test` as photographer: the avatar shows its letter without picking anyone, and
   Time tracking can be turned on in one go.
2. Open `PSMT-01`'s session and click in the window. In a second Terminal, `tools/manager_local/run.sh read PSMT-01`:
   its Photography step is working.
3. Make the app crash: `pkill -9 -x psm-desktop` (the dev app's process). Start it again with the same command as
   above within a minute.
4. Open the avatar: no "Continued on another device". Open `PSMT-01`'s session again and click in the window:
   `run.sh read PSMT-01` shows the step working again, without pressing Track here.
5. New session, type `PSMT`: the "In Manager" cards still show their pictures; nothing else about them changed.

## Review log

### Implement r1 (2026-12-12, codex gpt-6-sol → opus)
**Built.** U1 (`b8291072` Codex; `f204ad1a` Opus): table `work_instance` (one row, `ensure_work_tables`);
`Store::swap_work_instance` (one transaction, returns the previous id); pure `mechanisms::work::launch_take_over`;
`launch()` swaps first (error → `work.launch previous=unreadable`, no previous), then on an `Ok` read sends the launch
`set` with `takeOver = launch_take_over(&state, previous)` and logs `work.launch own_leftover=<bool>`; nothing else in
the tracker changed. `TestApp::with_shared_manager`. Tests C1–C4 in `mgcb_relaunch.rs` (the follow-up commit made every
"answered 200" explicit through the fake's applied owner and `lastSequence`); `mg3_c19a` re-derived and renamed. C5:
the live scenario in `manager_live.rs`; `tools/manager_local/run.sh live` ran in this session: **31 passed, 0 failed**
(both MGCb·C5 rows PASS; `docs/intention/evidence/manager_live_check.md`). U2 (`b33203af`): upholstery and the swatch
removed from the domain hit, the wire (Manager's field ignored), the view, the DTO, the bindings (regenerated), the
phone JSON and the image kinds; `mechanisms::work::shooting` applied in `config()` and in `save_with` before
`complete`; tests C6–C8 in `mgcb_shape.rs`, C7(a) in `commands/work.rs`; declared re-derivations done; guide 02/03/04.
**Assumptions.** (1) "Answered 200" is asserted via the fake's applied state (its call log has no statuses).
(2) C2(f) "the row holds the new instance" is asserted as "the row changed" (no request carries the new id when the
read fails). (3) `shooting` drops a choice no longer listed. (4) A legacy slot is not rewritten on read; the next save
stores `current`. (5) C6(a)'s boundary is the serialized `SupplierHitView`. (6) The phone's refusal text for an unknown
`which` is `which: preview`. (7) The swap-error path has no test (no seam to fail SQLite there).
**Deviations.** Two inherited table registries named every table and went red on `work_instance`; they now list it
(outside the declared files, not re-derivations of an outcome): `cr32_query_plans.rs` `SETTLED` ("one row: the last
launch's instance id") and `p01_storage_identity.rs` `c1a` (columns `id`, `instance_id`, `launched_at`). A clippy fix
in the declared `mg6_search.rs` (`assert!` for a bool). `fake_manager.rs` unchanged.
**Notes for the reviewer.** Stale comments outside the perimeter: `apps/desktop/src/services/work.ts` (~92, ~109) still
name `has_swatch` / "preview or swatch"; `apps/desktop/src/phone/__tests__/mgca_phone_cards.test.tsx` says the Mac sends
upholstery "until MGCb" (its fixture's extra key is harmless).

### Review r1 (2026-12-12, opus) — APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED; checkpoints `b8291072`, `f204ad1a`, `b33203af`, `ebf1e841` in `git log`.
**Perimeter.** `git diff --stat b8291072^ ebf1e841`: 33 paths = the handoff's declared list (plan files + declared
re-derivations + the two disclosed table registries `cr32_query_plans.rs`, `p01_storage_identity.rs`, which only name
the new table). `fake_manager.rs` unchanged.
**Checks (Review mode, once, reviewer run on `85035f40`).** `cargo test -p psm-testkit --test suite -- manager::` →
236 passed; `cargo test -p psm-desktop --lib work` → 7 passed; `npm run typecheck` → clean. Implementer's full stamp
stands. C5: the evidence was written at 17:44 on `b8291072` + uncommitted changes, before U2's commit; production did
not change after `b33203af`, and the reviewer re-ran `tools/manager_local/run.sh live` on the clean tree `85035f40`:
**31 passed, 0 failed**, both MGCb·C5 rows PASS (`docs/intention/evidence/manager_live_check.md` rewritten by the run).
**Verified correct (by reading).**
- `launch()`: `swap_work_instance` is its first statement; an error logs `work.launch previous=unreadable` and counts
  as no previous; an `Err` read returns before any `set`; the launch `set` is `new_set(…, Some(launch_take_over(…)),
  Kind::Launch)`; no other line of the tracker changed, so no other `takeOver` cause moved.
- `launch_take_over`: `current.is_some()` ∧ previous non-empty ∧ previous == `owner_instance_id`; unit table covers
  each conjunct's false side. `swap_work_instance`: one transaction, read then upsert `id=1`, returns the old id;
  `CHECK (id = 1)` keeps one row.
- C1(a)–(c), C2(a)–(f), C3(a)(b), C4(a)(b): each test asserts the row's outcome at the fake's request log, the fake's
  applied state (owner, `lastSequence`) or the SQLite row; each fails on the wrong outcome (always-false fails C2(a),
  C3(a); always-true or "any previous ever" fails C2(b), C2(d), C2(e), C4; swap after the read fails C2(f), whose
  call list covers the wake host too, since `FakeCall` records every host).
- `shooting`: listed explicit choice wins, else the sole listed photographer, else none; applied in `config()` (every
  settings read, incl. the tracker's `cached()`) and in `save_with` after the patch, before `complete`. C8(a)–(e) at
  `settings()`, `save`'s answer and the stored slot, and the tracker's route. MGCa's panel offers Nobody only with two
  or more photographers, so the rule leaves no dead option.
- Hit shape: no `upholstery`/`swatch` left in `crates/core`, `crates/integrations` (Shopify fixtures' `upholstery`
  metafield is unrelated) or `apps/desktop/src-tauri` (only C7(a)'s test literal); the wire simply no longer reads the
  field. C6(a)(b) assert exact key sets; C6(c) the generated bindings; C7(a) the IPC enum; C7(b) swatch == other, no
  request to the swatch image, preview still answers.
- Declared re-derivations match the plan (`mg3_c19a` renamed with E36; `mg1_c11b` → `wrk-a`; mg6 expectations;
  `mg6_c10d` deleted; two TS fixtures type-only). Guide 02/03/04 updated as the plan lists.
- Assumptions 1–7: none contradicts 09D §4/§5/§6.5 or card MG3-1 (b). H1–H8 hold (no commerce write, nothing in core
  names Manager's contract; commands only lost a variant).
**Findings.** None blocking.
**Notes** (`backlog_manager/MGCb_relaunch_and_hit_shape.md`): (1) stale swatch/upholstery comments in
`services/work.ts` and `mgca_phone_cards.test.tsx`; (2) a launch interrupted between swap and `set` gives up the claim
for the next launch (fail closed, falls back to Track here); (3) plan lesson: put a live row in the closing gate or
have the reviewer run it.
**Reviewer writes.** This entry and the tracker line; `backlog_manager/MGCb_relaunch_and_hit_shape.md` (new);
one line in `backlog.md`; `narratives/MGCb_relaunch_and_hit_shape.md`; the review handoff;
`docs/intention/evidence/manager_live_check.md` (regenerated by the live run). No production file touched.
