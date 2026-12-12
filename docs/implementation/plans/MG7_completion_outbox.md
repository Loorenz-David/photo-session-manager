---
phase: MG7_completion_outbox
title: The completion outbox — the photographer frozen at publish confirmation, one completion row in the publish success commit (iff tracking on, a key and a frozen worker), the backend sender (id order, held rows never block, backoff, final and held answers, the reference mismatch resent once), the status read that decides markTimeInaccurate, never waking (Stockholm's always-awake hours), release on save, 30-day retention, the Health row
difficulty: high
projection: no
depends_on: [MG6_manager_search]
blocked_on: none
---
# MG7 — The completion outbox (book `09D` §7, MC-MG4, MC-MG12, MC-MG13 §2–§3, R-MG5, R-MG8, R-MG9; M-MG2, M-MG5, M-MG7, M-MG11)

**Tracker:** APPROVED (2026-12-12, opus, review r1 APPROVED_WITH_NOTES: perimeter = the handoff's declared paths over `8b257c75^..6132981e` (U1–U3 + close); Review mode green (311 passed: `manager::`, a17, p01, cr32, h3, h4); implementer's full-suite stamp stands; all 48 rows have a boundary test that fails on a wrong outcome; the row is inserted inside `complete_publish_item`'s transaction, the outbox never calls `wake`/joins, the mark comes only from the status read + `untracked`, Stockholm hours from `chrono-tz`; H1–H8 hold; no assumption contradicts 09D; C12(b) deviation follows MC-MG12 §5; 0 owner cards; 7 backlog notes in `backlog_manager/MG7_completion_outbox.md`; handoff_MG7_completion_outbox_review_r1.md)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
After every successful publish Manager hears that the Photography work is done, durably: a row written in the same
transaction as the publish success (MC-MG12 §1–§3), delivered by a backend sender across restarts and network losses
until a final answer (§4–§9), with `markTimeInaccurate` decided by a status read at delivery (MC-MG13 §3), never waking
Manager and waiting for its always-awake hours when it sleeps (§6). Held rows are shown in Settings → Manager's DTO and
in Health (D9).
**Not here:** the held rows' screen (MG8 renders them); backfill of earlier publishes (09D §11 non-goal).

## How to work this plan (flow.md §10, master_plan_manager.md §3)
One runner phase of 3 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `MG7·C<n>(<row>)`. Tests are named after their row (`mg7_c8a_<slug>`).
- **Open details:** book `09D` §7, §10A MC-MG12, MC-MG13, R-MG5, R-MG8, R-MG9; contract §5.4, §7 (and scenario 9);
  evidence `manager_api.md` probe P2; `master_plan_manager.md` §4.4, §5 TK.2, ST.3, WJ.3; then the smallest option.
  Record each under **Assumptions** in the Review log.
- §3's Perimeter rule applies. Existing suites stay green unchanged, except these **declared additions**:
  `Store::complete_publish_item` gains `completion: Option<&NewCompletion>` (its one caller, `publish.rs` ~1235; store
  fakes gain the argument); `StoreTx::insert_publish_item` / the `PublishItem` literal carry `frozen_worker`
  (`#[serde(default)]` as `frozen_illustrations`; test literals gain `frozen_worker: None`);
  `p01_storage_identity.rs` gains `publish_items.frozen_worker` and the table `work_completions`; `cr32_query_plans.rs`
  passes with the new SQL (the two indexes of §4.4); `a17_delete_session.rs`' schema-wide check passes with ST.3 (the
  detached rows have NULL ids).
- **Never in the suite:** the network. Publish runs on `FakeCommerce`; Manager on the fake; Stockholm time by setting
  `ManualClock` to UTC instants.
- **Test homes:** `crates/testkit/tests/suite/manager/{mg7_row.rs, mg7_sender.rs, mg7_hours.rs}`.
- **Reviewer notes** go to `docs/implementation/backlog_manager/MG7_completion_outbox.md`.
- **Implementer:** the runner default (Codex; Claude Opus when Codex is out). The plan sets no `implementer:` key.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The frozen worker and the row in the publish commit | 6 | 15 | yes (core, infra) |
| U2 | The sender: order, status read and mark, answers, mismatch, held, backoff, headers | 7 | 18 | yes (core, integrations) |
| U3 | Asleep and Stockholm's hours, no key, restarts, retention, session delete, Health, the lane | 7 | 15 | yes (core, infra, integrations, guide) |
| **Total** | | **20** | **48** | |

## Read first (whole milestone)
- `master_plan_manager.md` §4.1 (`PublishWork`, `CompletionRequest`, `ItemStatus`), §4.4, §4.7, §4.9 (Held), §5 TK,
  ST, WJ.3.
- Book `09D` §7, §10A MC-MG12, MC-MG13, M-MG2, M-MG11; contract §7 (body, answers, errors), §5.4 (status).
- Code: `crates/core/src/services/publish.rs` (`PublishService::new` ~256, `set_drawings` (the setter pattern),
  `confirm` ~914 with its transaction and the `PublishItem` literal ~1050, the success commit ~1235);
  `crates/core/src/domain/publish.rs` (`PublishItem` ~270); `crates/core/src/ports/store.rs` (`complete_publish_item`
  ~640, `insert_publish_run`/`insert_publish_item` ~249); `crates/infra/src/sqlite/{store.rs (complete_publish_item
  ~4502), ensure.rs, session_delete.rs}`; `crates/core/src/services/health.rs` (`set`, `clear`);
  `crates/integrations/src/lib.rs` (where `PublishService` is built ~797, only with commerce).
- Tests to copy from: `crates/testkit/tests/suite/{h3_publish_after_bring_back.rs, h4_details_only_publish.rs,
  a10_arrival_and_published_changes.rs}` (publish kinds); `a17_delete_session.rs`.

## What planning found (verified, 2026-12-11)
- `complete_publish_item` is the only success commit for every kind of publish (MC-MG12 §1) and has one caller
  (`publish.rs` ~1235): the row rides on it.
- `PublishService` is built only when a commerce integration exists; `set_work` follows `set_drawings` (a `OnceLock`)
  so the publish path stays testable without Manager.
- The confirming transaction writes the `publish_items` rows (`confirm` ~914): the worker is frozen there.
- `a17`'s schema-wide check finds every column named `session_id` / `item_id` (`a17_delete_session.rs` ~107): pending
  rows are kept by setting both to NULL (ST.3).
- Probe P2 (evidence): a completion without a reference after a republish marks the latest completed step — why the
  mark is decided by the status read, not frozen (MC-MG13 §3).

## Unit 1 — The row in the publish commit

**Unit id:** `MG7·U1` · **Rows:** MG7·C1–C6 · **Changes app files:** yes

### Goal
`PublishWork` set on `PublishService`: `confirm` freezes `frozen_worker()`; the success commit inserts the row built by
core (`completion_ref(item_id)` + the frozen worker) iff `completion_wanted()` and the worker is not null.

### Files
New: `crates/core/src/services/work/outbox.rs` (row building), `crates/testkit/tests/suite/manager/mg7_row.rs`.
Edited: `crates/core/src/{services/publish.rs, domain/publish.rs, ports/store.rs, ports/work.rs, services/work/mod.rs}`,
`crates/infra/src/sqlite/{ensure.rs (frozen_worker, work_completions + indexes), store.rs}`,
`crates/integrations/src/lib.rs` (`set_work`), the declared literals and fakes.

### Core mechanisms
- Freeze at confirmation (R-MG8) — C1. The row in the commit (MC-MG12 §1–§3) — C2–C4. `untracked` and the stored ref
  frozen (MC-MG13 §3) — C5.

### Criteria (6 criteria, 15 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MG7·C1(a) | the photographer is frozen | configured, current `wrk-a`; confirm a publish of S7; `work_photographer_set("wrk-b")`; the publish succeeds | `publish_items.frozen_worker` = `wrk-a`; the row's `worker_id` = `wrk-a` | MC-MG12 §2, R-MG8 |
| MG7·C1(b) | nobody chosen at confirmation | current `null` at confirm; `wrk-a` chosen before success | `frozen_worker` NULL; no row | R-MG8 |
| MG7·C2(a) | the first publish | configured; S7 (item `PSMT-01`, barcode `PSMA-01`, `manager` link `itm_1`) published successfully | exactly one `work_completions` row: `session_id` S7, `item_id`, `session_ref` `"7"`, `worker_id` `wrk-a`, `item_ref` `{"supplier_id":"itm_1","barcode":"PSMA-01","sku":"PSMT-01"}`, `state` `pending`, `attempts` 0, `next_at` = the commit's time, `created_at` = the same | MC-MG12 §3, M-MG2 |
| MG7·C2(b) | every kind of publish | republish; changes-only; a selection of two items (each its own commit); details-only (`h4`); an archived item's publish (`h3`); a held item released (08B MC-A10) | one row per item commit, each committed with its `published_at` | MC-MG12 §1, M-MG2 |
| MG7·C2(c) | failures write nothing | a publish whose upload fails; one cancelled; a selection where the second item fails | no row for the failed or cancelled item; the first item of the selection has its row | MC-MG12 §1, M-MG2 |
| MG7·C3(a) | written iff | separately: the switch off; no key stored (switch was on); Manager answering 401 (Off) at the time | a row is written when the switch is on and a key stored, whatever Manager's last answer; none for the first two | MC-MG12 §2, 09D §7 |
| MG7·C4(a) | atomic | the test adds a SQLite trigger `AFTER INSERT ON work_completions BEGIN SELECT RAISE(ABORT, 'injected'); END` to the test database, then a publish of S7 succeeds at the shop | `complete_publish_item` fails; neither a `work_completions` row nor S7's `published_at` / `published_seq` is committed (no production hook needed) | MC-MG12 §1, M-MG11 |
| MG7·C5(a) | tracked item | S7's item has accepted task work (`work_items`, ref `tsp_1`) | the row: `untracked` 0, `work_ref` `tsp_1` | MC-MG13 §3 |
| MG7·C5(b) | untracked item | no `work_items` row | `untracked` 1, `work_ref` NULL | MC-MG13 §3 |
| MG7·C5(c) | the reference at the commit | the item's SKU edited after the commit | the row's `item_ref` keeps the SKU of the commit | MC-MG14 §1 |
| MG7·C6(a) | publish never waits on Manager | the fake blocks 2 s per call; publish S7 | the publish's duration equals a publish without Manager (± 100 ms); no Manager call is made by the publish path | M-MG5 |
| MG7·C6(b) | Manager off does not change publish | no key; 401; `Refuse` | publish outcome and `published_at` equal to `TestApp::new()`'s | M-MG5 |
| MG7·C6(c) | no row without Manager configured | `TestApp::new()` (no work slot) | publish succeeds; `work_completions` empty | 09D §7 |
| MG7·C6(d) | the switch to published-item work follows | tracking S7 (`Task`); the publish commits | the row exists before the next activity `set`, which names published-item work (`takeOver` false) | 09D §7 last line, §6.2 |
| MG7·C6(e) | one row per commit | the same item committed twice (republish) | two rows, ids increasing | MC-MG12 §3 |

### Unit test commands
`cargo test -p psm-testkit --test suite -- manager::mg7_row:: h3_publish_after_bring_back h4_details_only_publish
a10_arrival_and_published_changes`

## Unit 2 — The sender

**Unit id:** `MG7·U2` · **Rows:** MG7·C7–C13 · **Changes app files:** yes

### Goal
`outbox.rs` `tick(now)`: pick the lowest-id `pending` row whose `next_at ≤ now`; read the item status (`background`);
decide the mark (MC-MG13 §3); send the completion (`background`, `instanceId` this launch, `sessionRef` the row's);
apply the answer (MC-MG12 §7–§8); one row per tick, one call in flight.

### Files
New: `crates/testkit/tests/suite/manager/mg7_sender.rs`. Edited: `crates/core/src/{services/work/outbox.rs,
ports/store.rs}`, `crates/infra/src/sqlite/store.rs`, `crates/integrations/src/work/manager/{mod.rs, wire.rs}`.

### Core mechanisms
- `mark_wanted(status, untracked)` (pure) — C8. The answer table — C9–C11. `outbox_backoff_ms` — C12.

### Criteria (7 criteria, 18 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MG7·C7(a) | id order, one at a time | rows 1, 2, 3 pending and due | calls in the order status 1, complete 1, status 2, complete 2, status 3, complete 3; never two in flight | MC-MG12 §4 |
| MG7·C7(b) | held rows never block | row 1 held, row 2 pending | row 2 delivered; row 1 untouched | MC-MG12 §4 |
| MG7·C8(a) | the mark on a never-worked step | row `untracked` 1; status `open`, `stepState` `pending`, `photographyRef` `tsp_9` | complete body `markTimeInaccurate: true`, `photographyRef` `tsp_9` | MC-MG13 §3, card I1 (b), M-MG2 |
| MG7·C8(b) | worked steps are never marked | `untracked` 1 with `stepState` `working`; with `paused` | `markTimeInaccurate: false` each | MC-MG13 §3, M-MG2 |
| MG7·C8(c) | tracked here | `untracked` 0; status `open`, `pending` | `false` | MC-MG13 §3 |
| MG7·C8(d) | not open | status `addable`; `unavailable` | `false`; `photographyRef` = the row's stored one (or absent) | MC-MG13 §3 |
| MG7·C8(e) | the status read fails | status answered 500; separately 503 | no complete sent; the row's `attempts` +1 and `next_at` as a failed delivery (C12 / U3) | MC-MG13 §3 |
| MG7·C9(a) | final: success | complete answered `completed` (`photographyRef` `tsp_9`); separately `already_completed` | row `final`, `result` `completed` / `already_completed`, `final_at` now; `work_items.work_ref` of the item = `tsp_9` | MC-MG12 §7–§8 |
| MG7·C9(b) | final: nothing to complete | 409 `NO_PHOTOGRAPHY_TASK`; 409 `STEP_NOT_OPEN`; 404 `ITEM_NOT_FOUND` | `final` with `result` `no_task`, `step_not_open`, `item_unknown` | MC-MG12 §7 |
| MG7·C10(a) | reference mismatch | row with `work_ref` `tsp_1`; status `addable`; complete answered 409 `PHOTOGRAPHY_REF_MISMATCH`, then `completed` | the second complete sent at once, without `photographyRef`; the row `final` `completed`; the row's `work_ref` now NULL | MC-MG12 §7 |
| MG7·C10(b) | mismatch again | the resent complete answered `PHOTOGRAPHY_REF_MISMATCH` again (a fake's oddity) | the row `held` with reason `invalid_request` (Assumption: handled "like any other" non-final answer) | MC-MG12 §7 |
| MG7·C11(a) | held answers | 401; 422 `WORKER_NOT_PHOTOGRAPHER`; 422 `INVALID_REQUEST`; 404 `WORKER_NOT_FOUND`; 409 `ITEM_REF_CONFLICT`; 409 `ITEM_AMBIGUOUS`; 404 `{"detail":"Not Found"}` | `held` with reason `key_refused`, `worker_not_allowed`, `invalid_request`, `worker_unknown`, `item_unclear`, `item_unclear`, `not_deployed`; `work_settings_get().held` lists each with its SKU | MC-MG12 §7 |
| MG7·C11(b) | a save releases them | two held rows; `work_settings_save({ idle_minutes: 12 })`; then another save before any delivery | both `pending` with `next_at` = now after the first save; the second save changes nothing (each row released once per save) | MC-MG12 §7 |
| MG7·C11(c) | the photographer picker releases too | held rows; `work_photographer_set("wrk-b")` | `pending` (D7) | D7 |
| MG7·C12(a) | backoff | complete answered 500 five times | `next_at` = answer time + 1 s, 2 s, 4 s, 8 s, 16 s; `attempts` 5 | MC-MG12 §5 |
| MG7·C12(b) | capped, and later rows wait | 500 eleven times; row 2 pending behind | the 10th and 11th waits are 600 s; row 2 not attempted while row 1 is pending | MC-MG12 §5 |
| MG7·C13(a) | headers and fields | any delivery | the status read and the complete carry `background` and the key; complete body has `workerId` (the row's), `instanceId` (this launch's), `sessionRef` (the row's) | MC-MG12 §4, MC-MG16 |
| MG7·C13(b) | never a wake | complete answered 504 (and the status read 502) | no call to `wake.test` | wake §5 row 4, MC-MG12 §4, M-MG7 |

### Unit test commands
`cargo test -p psm-testkit --test suite -- manager::mg7_sender::`

## Unit 3 — Asleep, hours, lifecycle

**Unit id:** `MG7·U3` · **Rows:** MG7·C14–C20 · **Changes app files:** yes

### Goal
MC-MG12 §6 (asleep waits for the next non-asleep answer or `READY`, or the next always-awake start; inside the hours,
the backoff), §7 (no key → idle), §9 (retention), ST.3 (session delete), D9 (Health), the outbox lane (TK.2) and its
start at launch (deliver pending rows, prune finals).

### Files
New: `crates/testkit/tests/suite/manager/mg7_hours.rs`. Edited: `crates/core/src/services/work/{outbox.rs, mod.rs,
wake.rs (last_awake_mono)}`, `crates/infra/src/sqlite/{store.rs, session_delete.rs}`, `crates/integrations/src/
{work/mod.rs (outbox lane), lib.rs}`, guide files below.

### Core mechanisms
- The asleep wait: `waiting_since_mono` + `awake_hours(now).next_start_ms`; released when `last_awake_mono` passes it
  (WJ.3) — C14, C15.

### Criteria (7 criteria, 15 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MG7·C14(a) | asleep at night waits for the morning | Tue 2026-12-15 22:00 UTC (23:00 Stockholm): complete answered 504; ticks (1 s) to Wed 05:59:59 UTC; then 06:00 UTC | no call to the fake between; at 06:00 UTC (07:00 local) the row is attempted | MC-MG12 §6, M-MG11 |
| MG7·C14(b) | another answer releases it | asleep at 23:00 local; at 23:30 an activity `set` gets 200 | the row is attempted at the next outbox tick | MC-MG12 §6 (a) |
| MG7·C14(c) | a wake's READY releases it | asleep at 23:00; a photographer's `set` starts a wake that reaches `READY` | the row attempted after `READY` (the outbox itself never joined) | MC-MG12 §6 (a), WJ.3 |
| MG7·C14(d) | asleep inside the hours | Wed 13:00 UTC (14:00 local): 503 | `next_at` = +1 s (the backoff), not the next morning | MC-MG12 §6 |
| MG7·C15(a) | weekend and summer time | Sat 2027-03-27 22:30 UTC (23:30 CET): asleep | next attempt at Sun 2027-03-28 08:00 UTC (10:00 CEST) | MC-MG12 §6, M-MG11 |
| MG7·C16(a) | no key, idle | rows pending; the key removed | no call; rows stay `pending`; the key stored again → delivered at the next tick | MC-MG12 §7 |
| MG7·C17(a) | across a crash | a row pending, the complete scripted `Hang`; `TestApp::kill_and_restart`; the fake answers `completed` | after restart the row is delivered (new `instanceId` in the body) and `final` | MC-MG12, M-MG2 |
| MG7·C17(b) | across a network loss | complete answered `Refuse` three times inside the hours, then 200 | attempts at the backoff; then `final` | MC-MG12 §5–§6, M-MG2 |
| MG7·C18(a) | retention | final rows with `final_at` 31 days and 29 days ago; a pending row created 40 days ago; a held one 40 days ago | at launch: the 31-day final row deleted; the others kept | MC-MG12 §9 |
| MG7·C18(b) | pruned after a delivery | a row delivered while a 31-day final row exists | the old row deleted after the delivery | MC-MG12 §9 |
| MG7·C19(a) | deleting a session keeps what is owed | S7 has one pending, one held, one final row and a `work_items` row; delete S7 | pending and held rows kept with `session_id` and `item_id` NULL; the final row deleted; `work_items` row deleted; `a17`'s schema check finds no S7 id | ST.3, a17 |
| MG7·C19(b) | a detached row is delivered | then the pending row's delivery answered `completed` with a `photographyRef` | `final`; no `work_items` write (no item) | ST.3 |
| MG7·C20(a) | Health | two held rows | Health item `work_completions_held` (not ok) with detail `2 completion(s) to Manager waiting · Settings → Manager` | D9, MC-MG12 §7 |
| MG7·C20(b) | Health clears | the held rows released and delivered | the Health item gone | D9 |
| MG7·C20(c) | the lane | `open_with_adapter_bind` with `run_startup` | an `outbox` thread ticks every 1 s and is joined in `shutdown` within the bound; with `TestApp` no thread (ticks by `TestApp::tick`) | TK.2 |

### Unit test commands
`cargo test -p psm-testkit --test suite -- manager::mg7_hours:: a17_delete_session p01_storage_identity
cr32_query_plans cr32_indexes`

## Closing gate (once, after the last unit; master_plan_manager.md §8)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` ·
`cd apps/desktop && npm run typecheck` · `npm test`.

## Guide files (flow §7A)
- `docs/guide/02_architecture.md` §Publish: the completion row in `complete_publish_item`, the frozen worker;
  §Manager: the outbox lane, the status read and the mark; §Persistence: `work_completions`, `publish_items.
  frozen_worker`.
- `docs/guide/03_rules_and_principles.md` §Hard constraints: the outbox never wakes Manager; a completion is written
  in the publish success commit or not at all; `markTimeInaccurate` only for an open, pending step this Mac never
  tracked.
- `docs/guide/04_change_impact.md` §Persistence: `work_completions` ↔ `complete_publish_item`, `session_delete` (detach,
  not delete), cr32; a new row **The completion outbox ↔** every publish kind; what breaks: lost completions, wrong
  marks, night knocking; tests `manager::mg7_*`.

## Review mode
The reviewer runs, once: `cargo test -p psm-testkit --test suite -- manager:: a17_delete_session p01_storage_identity
cr32_query_plans h3_publish_after_bring_back h4_details_only_publish`. The implementer's full-suite stamp stands. Also
check by reading: the row is inserted inside `complete_publish_item`'s transaction (not after it); the outbox never
calls `join` or `wake`; the mark is decided only from the status read and `untracked`; Stockholm's hours come from
`chrono-tz`, not a fixed offset.

## Manual try-out (the narrative is built from this)
With the local Manager up and the dev app configured as in MG2 (and a Shopify dev store connected on the scratch data,
as for any publish try-out):
1. Shoot `PSMT-05` (a never-started Photography step) **without** time tracking (switch it off), switch tracking back
   on, then publish. `tools/manager_local/run.sh read PSMT-05`: the step is **completed** and its time **marked
   inaccurate**.
2. Shoot and publish `PSMT-01` with tracking on: `read PSMT-01` shows the step completed, real minutes, **not**
   marked; the header now says **Tracking · PSMT-01 · published**.
3. `tools/manager_local/run.sh sleep`, then republish `PSMT-01`: Settings → Manager shows nothing held; the launcher's
   log shows no wake; when you open a session again (which wakes Manager), the completion is delivered
   (`already_completed`).
4. Replace the key with `wrong`, publish `PSMT-02`: Health shows **1 completion(s) to Manager waiting**. Paste the right
   key back and save: it is delivered.

## Review log

### 2026-12-12 — implement r1 (codex)
**Built:** U1 the photographer frozen at confirmation (`publish_items.frozen_worker`, `PublishWork::frozen_worker`,
wired by `PublishService::set_work`) and one `work_completions` row inserted inside `complete_publish_item`'s
transaction iff the switch is on, a key is stored (read fresh at the commit) and a photographer was frozen
(`outbox::new_completion`; `untracked` = no `work_items.task_first_at`, `work_ref` from `work_items`); U2 the sender
(`services/work/outbox.rs::outbox_tick`: the lowest-id due `pending` row, the status read then one complete, both
`background`; `mechanisms::work::mark_wanted`; one answer table `failed()` → final / held with a reason / backoff /
asleep / idle; the reference mismatch resent once without the reference; release of held rows on every save, key set
and key clear; `work_settings_get().held`); U3 asleep outside Stockholm's always-awake hours waits for the next start
or for Manager to show itself awake (`OutboxMemory::last_awake`, fed by the `AwakeWatch` port wrapper and the wake
flow's `READY`), inside the hours the backoff; no key → idle; 30-day retention (at the first tick and after each
final); `session_delete` detaches pending and held rows and deletes final ones; Health `work_completions_held`; the
`psm-work-outbox` lane (1 s, only with `run_startup`, joined in `shutdown`). Checkpoints 8b257c75 (U1), b9a4ab6a
(U2), 2112773f (U3). Closing gate green (after one fix: the outbox looks for a due row before it reads the key, so a
Mac with nothing owed never reads the keychain, `p50…c5e`).
**Assumptions:** `session_ref` is the session id in decimal; a failed status read uses the same answer table as the
completion; an unknown refusal and any other 422 are held as `invalid_request`; a bad reply follows the backoff;
`NotConfigured` is idle; the photographer picker releases through `save_with` like any save; the asleep wait lives in
memory only (after a restart rows wait for their stored `next_at`); the open status's `photographyRef` is stored in
`work_items`; `frozen_worker` is the current photographer whatever the switch (the row decides on the switch);
`attempts` is not reset on release; a 401 / not-deployed status read holds the row like the completion's answer;
C6(a)'s and C6(b)'s baseline is `TestApp::with_fake_shop()` (a publish needs commerce; `TestApp::new()` has none).
**Deviations:** C12(b): with 1 s doubling the 10th wait is 512 s, not 600 s (MC-MG12 §5 and MG1's
`outbox_backoff_ms` cap at 600 s); the test asserts the 10th = 512 s, the 11th and 12th = 600 s (twelve 500 answers).
Files beyond the plan's lists: `crates/testkit/src/test_app.rs` (`TestApp::tick` also ticks the outbox;
`pause_outbox` / `resume_outbox`), `crates/core/src/domain/{publish.rs, work.rs}`, `crates/core/src/services/publish.rs`,
`crates/integrations/src/work/manager/wire.rs` (`photographyRef` omitted when none), `crates/infra/src/sqlite/ensure.rs`,
`p01_storage_identity.rs` (the new columns and table) and `cr32_query_plans.rs` (a GROWING row for
`work_completions`). The C19 rows are one test (`mg7_c19ab_…`), the C20 (a)/(b) rows one test (`mg7_c20ab_health`).
Health's window name for `work_completions_held` (`HealthPage.tsx`) is left to MG8 (outside this perimeter).

### 2026-12-12 — review r1 (opus, pipeline-reviewer): APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED; checkpoints `8b257c75` (U1), `b9a4ab6a` (U2), `2112773f` (U3) and close `6132981e` in
`git log`; worktree clean.
**Perimeter.** `git diff --stat 8b257c75^ 6132981e` = the handoff's declared files exactly (production 15 incl.
`test_app.rs`, tests 6, guide 3, plan + handoff). The beyond-list files are disclosed deviations. Plan-listed
`ports/work.rs` is untouched, because `PublishWork` already existed.
**Checks (Review mode, once).** `cargo test -p psm-testkit --test suite -- manager:: a17_delete_session
p01_storage_identity cr32_query_plans h3_publish_after_bring_back h4_details_only_publish`: 311 passed, 0 failed. The
implementer's stamp stands: build, `cargo test --workspace` (one failure fixed, then its file re-run), clippy, fmt,
typecheck, `npm test` 303/2173. Nothing contradicts it.
**Verified correct.**
- Row in the commit (MC-MG12 §1–§3).
  - `confirm` freezes `PublishWork::frozen_worker()` into every `publish_items` row of the run (R-MG8).
  - At `done`, `new_completion` returns `None` when there is no frozen worker, the switch is off, or no key is read
    fresh at the commit. Otherwise it builds the row: the item ref at the commit, `work_ref` from `work_items`, and
    `untracked` = no `task_first_at`.
  - `SqliteStore::complete_publish_item` INSERTs it **inside** the same `tx` as `published_at`, before `commit`.
    C4(a)'s trigger proves that neither is committed when the insert fails.
  - No `PublishWork` (bare service) or no local item means no row.
- Sender (`outbox_tick`).
  - The lane is a `try_lock` mutex in the process-wide `OutboxMemory`, so one delivery at a time across threads and
    rebuilds.
  - `work_completion_due` reads only the lowest-id `pending` row and returns it only when due, so later rows wait
    behind it (§4, §5). `held` rows are never selected.
  - The status read and the completion both go out `CallKind::Background`. No `wake`/`wake_status`/join anywhere in
    `outbox.rs`.
  - `mark_wanted` = `Open` ∧ `stepState == Pending` ∧ `untracked`, and nothing else feeds the mark.
  - `photographyRef` = the status's ref when open, else the row's. The open ref is stored in `work_items` (MC-MG13 §2).
  - A mismatch clears the row's ref, persists it, and resends once without it (the wire omits the field). A second
    mismatch falls into `invalid_request`.
  - The answer table `failed()` matches MC-MG12 §7 code for code. A 200 stores the answer's ref (§8), except for a
    detached row.
- Asleep and hours.
  - Outside the hours: `next_at` = `awake_hours(now).next_start_ms` (`integrations/work/manager/hours.rs`,
    `chrono_tz::Europe::Stockholm`), and `asleep_since = mono`.
  - `AwakeWatch` wraps every Manager port call (not the wake service or the previews) and records `last_awake` on any
    non-asleep answer. The wake's `READY` records it too. A strict `awake > since` releases the head row regardless of
    `next_at`.
  - Inside the hours: the backoff. `outbox_backoff_ms` = 1 s doubling, capped at 600 s.
- Lifecycle.
  - No key: the due row is found first, then the key read, then idle.
  - Retention: the first tick of the process prunes final rows older than 30 days, and so does every final.
  - `session_delete` deletes final rows and detaches pending/held ones (NULL ids) before the session goes.
  - Health `work_completions_held` follows the held count, synced on the first tick of each service and on
    held/release.
  - Every save, key set and key clear releases held rows (`next_at` = now, reason cleared).
  - The `psm-work-outbox` lane runs only with `run_startup`, at 1 s, and is joined in `shutdown` within the bound.
- Tests. Every row's test reads its outcome at the row's boundary, with exact values that would fail on a wrong
  outcome:
  - stored rows and columns, the fake's call log with path, query, header, key and body, `settings().held`, the
    Health item, and wake calls;
  - C7(a) with three concurrent threads and an overlap counter;
  - C14/C15 at UTC instants across midnight and the DST night;
  - C19 with a17's schema-wide trace check.
- H1–H8. Completions follow a confirmed publish (H1), and a resend after a crash is answered `already_completed`
  (H4). Core uses only work vocabulary (`work_ref`, `ItemRef`), and the wire names stay in `integrations` (H7). No
  Tauri dependency (H8). The key is never logged, and the suite makes no network call.
- The guide's §Publish/§Manager/§Persistence, rules and change-impact rows are updated.
**Assumptions** (handoff). None contradicts 09D:
- the session id as `sessionRef` is MC-MG13 §1;
- the failed status read uses the delivery's table ("retried like the delivery");
- any other 422 → `invalid_request` is §7's "any 422".
The in-memory asleep wait, the unreset `attempts` and `frozen_worker` regardless of the switch are reported in the
narrative.
**Deviation C12(b).** The implementer is right. 1 s doubling gives 512 s at the 10th wait and 600 s from the 11th
(MC-MG12 §5). The plan's row was off by one. Lesson noted.
**Notes** (7, `backlog_manager/MG7_completion_outbox.md`):
1. a keychain read error at the commit silently writes no row;
2. an in-flight delivery during Delete session can recreate an orphan `work_items` row;
3. `attempts` is not reset on release;
4. `mg7_c6a`'s timing comparison may flake;
5. `mg7_c6d`'s ordering check is non-discriminating under `ManualClock`;
6. MG8 carry-forward: Health's window name;
7. plan lesson (C12(b), a guide citation).
**Probe declaration.** No file edited outside the review's own records. No database or settings touched.
