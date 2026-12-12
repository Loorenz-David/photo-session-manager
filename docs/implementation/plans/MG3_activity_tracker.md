---
phase: MG3_activity_tracker
title: The activity tracker — the tracked session (window and phone), idle (input, phone, photos, lock, sleep), published? (with the write-once shop-pictures fact), the desired value D, one sender (sequence, coalescing, takeOver causes, retry identity, the 60 s takeover window), heartbeats, every answer of 09D §6.4 with its latches and fallbacks, accepted task work, the photographer change, launch and quit, and the window's two reports
difficulty: high
projection: no
depends_on: [MG2_settings_page]
blocked_on: none
---
# MG3 — The activity tracker (book `09D` §6.1–§6.6, MC-MG1–MC-MG3, MC-MG5, MC-MG8–MC-MG11, MC-MG13 §1–§2; M-MG1, M-MG3, M-MG4, M-MG5, M-MG8–M-MG10)

**Tracker:** APPROVED (2026-12-12, opus, review r1 APPROVED_WITH_NOTES: perimeter = the declared paths over `d816d82f^..7a4d17f1` (U1–U4 + close; `session_delete.rs` disclosed); Review mode green (`manager::` 91, core `work` 10, h1/h3/cr23/a17/p01/cr32 118, vitest 8 files / 47); implementer's full-suite stamp stands; all 68 rows have a boundary test that fails on a wrong outcome; no timer in `services/work/`, `takeOver` only from causes, no `active_session_id`, launch/quit never wake, no body or key logged; H1–H8 hold; no assumption contradicts 09D; 1 owner card (crash relaunch stays superseded); 5 backlog notes in `backlog_manager/MG3_activity_tracker.md`; handoff_MG3_activity_tracker_review_r1.md)

> **Resume note (orchestrator, 2026-12-12).** The first implement session was cut off by a usage limit
> during Unit 4. Units 1–3 are done and checkpointed: U1 `d816d82f`, U2 `85acf1c5`, U3 `5a0508fe`
> (list these in the handoff). Unit 4 is partly written and uncommitted in the working tree: read
> `git status` / `git diff`, keep what is right, finish Unit 4, checkpoint it, then close the phase
> as usual. Do not redo Units 1–3.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
Manager learns, moment to moment, what the photographer works on: one desired value D (MC-MG11 §1) derived from the
tracked session (MC-MG8), idle (MC-MG9), published? (MC-MG10) and the settings; one sender that turns changes of D into
`set`s with the right sequence and `takeOver`, keeps heartbeats, handles every answer of §6.4 (latches, fallbacks, Off),
records accepted task work (MC-MG13 §1–§2), changes photographer as a pair, reconciles at launch and says nothing at
quit. The window reports its capture target and the photographer's input (WR). No indicator yet (MG5); the state is
readable through `work_state`.
**Interim until MG4:** an `Asleep` answer is handled like an "other 5xx" (the MC-MG11 §6 schedule while D is unchanged;
heartbeats dropped); MG4 replaces this with the wake flow and declares the re-derivation of MG3·C9(d).
**Not here:** the wake flow (MG4); the indicator (MG5); the outbox and the `ended · completed` that follows a
completion from this Mac (MG7 sends it; this milestone handles the answer); search, pick, correction (MG6).

## How to work this plan (flow.md §10, master_plan_manager.md §3)
One runner phase of 4 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `MG3·C<n>(<row>)`. Tests are named after their row (`mg3_c7a_<slug>`).
- **Open details:** book `09D` §6, §10A MC-MG8–MC-MG11, MC-MG13; contract §6.1–§6.8 (and §9 scenarios); evidence
  `manager_api.md` probes P1, P3, P4; `master_plan_manager.md` §4, §5 TK, AD, ST, WR, §6; then the smallest option.
  Record each under **Assumptions** in the Review log.
- §3's Perimeter rule applies. Existing suites stay green unchanged, except these **declared additions**:
  `crates/core/src/ports/store.rs` `set_remote_record` gains `first_read: bool` (its one production caller is
  `RemoteService::read_record` (`remote.rs` ~1106), reached from `ensure_record` → `true` and `refresh` → `false`; the
  test call sites `h1_remote_record.rs` ~230, `h2_row_pictures.rs` ~346, `cr1_session_row.rs` ~78 gain `false`, which
  keeps their meaning);
  `crates/testkit/tests/suite/p01_storage_identity.rs`' table list gains `item_retention.shop_pictures_at` and the
  table `work_items` (columns of §4.4); `crates/testkit/tests/suite/cr32_query_plans.rs` passes with the new SQL (an
  index or an `ALLOWED` entry with its reason); `crates/integrations/src/quit.rs` `app_steps` gains `"work"`, and any
  test listing the steps gains it; `apps/desktop/src-tauri/src/lib.rs` `collect_commands!` gains the MG3 commands.
- **Never in the suite:** the network, production Manager. The fake's model (AD.6) answers activity calls unless a row
  scripts answers. All time is `ManualClock` (`TestApp::tick(ms)`).
- **Test homes:** pure rows in `crates/core/src/mechanisms/work.rs`' tests; `TestApp` rows in
  `crates/testkit/tests/suite/manager/{mg3_inputs.rs, mg3_sender.rs, mg3_answers.rs, mg3_lifecycle.rs}`; window rows in
  `apps/desktop/src/features/manager/__tests__/{mg3_target_report.test.tsx, mg3_input.test.ts}` and
  `apps/desktop/src/lib/query/__tests__/mg3_bridge.test.ts`.
- **Reviewer notes** go to `docs/implementation/backlog_manager/MG3_activity_tracker.md`.
- **Implementer:** the runner default (Codex; Claude Opus when Codex is out). The plan sets no `implementer:` key.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Inputs and D: tracked session, idle, published? and the shop-pictures fact, Off | 5 | 17 | yes (core, infra, integrations) |
| U2 | The sender: one at a time, sequence, coalescing, causes, retry, takeover window, heartbeats | 6 | 17 | yes (core) |
| U3 | Answers: reconcile, ended reasons, latches, fallbacks, Off answers, accepted task work, photographer change | 7 | 19 | yes (core, infra) |
| U4 | Launch, quit, the lanes, phone hooks, window reports, Manager-off, commands, events, guide | 7 | 15 | yes (integrations, desktop, window, guide) |
| **Total** | | **25** | **68** | |

## Read first (whole milestone)
- `master_plan_manager.md` §4.1–§4.7, §5 TK, AD.4, AD.6, ST, WR, §6 D3, D6, D7.
- Book `09D` §6.1–§6.6, §10A MC-MG8–MC-MG11, MC-MG13 §1–§2, R-MG1–R-MG4, R-MG7; ledger M-MG1, M-MG3, M-MG4, M-MG8–M-MG10.
- Code: `crates/core/src/services/{remote.rs (ensure_record ~514, read_record ~1072, refresh, state()), publish.rs
  (the success commit ~1235), sessions.rs, work/mod.rs (MG1)}`; `crates/core/src/domain/remote.rs` (`RemoteState`
  ~70); `crates/core/src/ports/store.rs` (`set_remote_record` ~717, `complete_publish_item` ~640, `item_link`);
  `crates/infra/src/sqlite/{store.rs (set_remote_record ~4831, complete_publish_item ~4502, open_with_default_shape
  ~99), ensure.rs (ensure_retention_columns, has_column), session_delete.rs (delete_session_rows ~145)}`;
  `crates/core/src/events.rs` (`PhotoAdded`, `PhoneOpenedSession`); `crates/integrations/src/{lib.rs (EventHub ~1648,
  the conversations lane thread, shutdown, BACKGROUND_JOIN_BOUND), session_actions.rs (open, leave, finish, start,
  tell_the_mac), phone/routes.rs (action ~364, action_by ~391, capture ~745), quit.rs (app_steps ~134, QuitStep)}`;
  `apps/desktop/src/App.tsx` (`useCaptureTarget` ~103, the follow branch, `captureTarget(nav)` ~223);
  `apps/desktop/src/features/conversations/visit.ts` (`captureTarget` ~76); `apps/desktop/src/features/shell/
  usePhoneFollow.ts`.
- Tests to copy from: `crates/testkit/tests/suite/{c1_conversations_connection.rs, h1_remote_record.rs, h3_bring_back.rs,
  cr23_session_actions.rs, a17_delete_session.rs}`.

## What planning found (verified, 2026-12-11)
- `Store::active_session_id` does not move for archived or shop-only items and moves only after Capture One accepted
  the switch (MC-MG8 §2): the tracker keeps its own tracked session from the window's reports and the phone's actions.
- The window's capture target is a session id (`captureTarget(nav)`); a remote item opens as a session that is not
  activated (`activatable`); the follow branch in `useCaptureTarget` (`marked.target === target`) is where a follow is
  recognised (WR.1).
- `set_remote_record` is shared by the first-open read and Refresh; only the first may set the fact (ST.2), hence
  `first_read`.
- The phone's non-read requests go through `action` / `action_by`, except the capture route (~745), which needs its own
  call (D6).
- `quit.rs` runs steps in parallel threads within `QUIT_CLEAN_MS` (4 000 ms): a `"work"` step bounded at 2 s fits.
- The fake's model replays probe P1 (late takeover retry from a superseded instance → applied), P3 (heartbeat after a
  leave → `ended` with `ended: null`), P4 (non-owner launch `set` → 409 `INSTANCE_SUPERSEDED`).

## Unit 1 — Inputs and D

**Unit id:** `MG3·U1` · **Rows:** MG3·C1–C5 · **Changes app files:** yes

### Goal
`WorkService` holds the tracked session (MC-MG8), `last_activity` and idle (MC-MG9), computes published? from local
facts (MC-MG10) and D (MC-MG11 §1, Off and Nothing; Task and Published by published?). The shop-pictures fact is stored
and backfilled (ST.2, §4.4).

### Files
New: `crates/core/src/services/work/tracker.rs` (inputs part), `crates/testkit/tests/suite/manager/mg3_inputs.rs`.
Edited: `crates/core/src/{mechanisms/work.rs (published, desired), services/work/mod.rs, services/remote.rs,
ports/store.rs (work_facts, set_remote_record)}`,
`crates/infra/src/sqlite/{ensure.rs (ensure_work_tables: shop_pictures_at + backfill, work_items), store.rs}`, the
store fakes that implement `set_remote_record`.

### Core mechanisms
- `mechanisms::work::published(facts)` and `desired(inputs)` — pure; C3(a), C5.
- Idle by `mono` against `idle_minutes` (TK.1) — C2.
- The write-once fact (ST.2) and its backfill (§4.4) — C4.

### Ordered tasks
1. Storage: `ensure_work_tables` (column, backfill, `work_items`); `work_facts(session_id)` (one query; an index if
   cr32 asks).
2. `set_remote_record(…, first_read)`; `ensure_record` passes `true`.
3. Tracker inputs: `target(session_id: Option<i64>, cause)` (window: `Cause::Window`; phone: `Cause::Phone`),
   `input()` / `phone_action()` / `photo_committed(session_id)` (refresh `last_activity`; leaving idle is
   `Cause::LeftIdle`), `idle_now()`. A tracked session whose row is gone (deleted through
   `services/storage/session_delete.rs` ~207) is found by `work_facts` returning `None`: the tracked session becomes
   none with `Cause::Deleted` (no hook into the delete path). Idle starts true.
4. D recomputed on each input call and each tick (facts read with `work_facts`).
5. Tests C1–C5.

### Criteria (5 criteria, 17 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MG3·C1(a) | the window's target | configured `TestApp::with_manager()` (key, `wrk-a` current, reason, enabled); session S7 for local item `PSMT-01`; `work.target(Some(S7), Window)`; `work.input()` | D = `Task { S7, sku PSMT-01 }` | MC-MG8 §1 |
| MG3·C1(b) | an archived item on screen | S8's item archived (`cleared_at` set); `target(Some(S8), Window)`; input | D = `Published { S8 }` while `store.active_session_id()` is unchanged | MC-MG8 §2, R-MG1, M-MG8 |
| MG3·C1(c) | arrival order | `target(S7, Window)`; phone `open` S8 (`session_actions::open`, origin Phone); then `target(S7, Window)` | tracked S8 after the phone, S7 after the last report | MC-MG8 §1, §3 |
| MG3·C1(d) | no item | `target(Some(1))` (Unassigned); a session whose item is none; `target(None)` | D = `Nothing` each | MC-MG8 §1 |
| MG3·C1(e) | deleting the tracked session | tracked S7; delete S7 (the app's session delete, as `a17_delete_session.rs` does) then one tick | D = `Nothing`; the cause recorded is `Deleted` | MC-MG8 §4 |
| MG3·C2(a) | launch starts idle | fresh process, configured, `target(S7)` reported, no input | D = `Nothing` | MC-MG9 §4, R-MG2, M-MG8 |
| MG3·C2(b) | idle by the timer | `idle_minutes` 10; input at t0; tick to t0 + 9 min 59 s; then t0 + 10 min | `Task` at 9:59; `Nothing` at 10:00 | MC-MG9 §2 |
| MG3·C2(c) | lock or sleep | tracking S7; `idle_now()`; tick 1 s; then `input()` | `Nothing` at once, still `Nothing` after (unlock does not clear); `Task` after the input | MC-MG9 §2 |
| MG3·C2(d) | other signals | idle; a phone action (`phone_action()`); idle again; a photo committed to S7's item (captured the way `a10_arrival_and_published_changes.rs` does); idle again; a photo into S9 | `Task` after the phone action and after S7's photo; still `Nothing` after S9's photo | MC-MG9 §1 (b)(c) |
| MG3·C3(a) | published? rule | `published` over: `published_at` set; `cleared_at`; `restored_at`; fact set; none (local); linked with remote state `Unknown` and the first read queued; the same read failed | `Yes`, `Yes`, `Yes`, `Yes`, `No`, `Pending`, `Yes` | MC-MG10, R-MG3, M-MG9 |
| MG3·C3(b) | recomputed on the publish commit | tracking S7 (`Task`); a publish of S7 succeeds (`FakeCommerce`, `TestApp::tick` until done) | D becomes `Published { S7 }`; the cause is not a photographer action | MC-MG10, MC-MG11 §4 |
| MG3·C3(c) | Pending reports nothing, then corrects | an adopted item, first read held in the fake commerce; tracked | D = `Nothing`; release the read with 2 pictures → `Published`; with 0 pictures instead → `Task` | MC-MG10, R-MG3 |
| MG3·C4(a) | the fact is written on the first read only | linked item: `ensure_record` with 2 pictures; another linked item with 0; a local item | `shop_pictures_at` = the read's `checked_at`; NULL; NULL | MC-MG10 (c), ST.2 |
| MG3·C4(b) | the fact is never cleared | item with the fact: Refresh from Shopify returning 0 pictures; bring back; clearing (10F); SKU edit | `shop_pictures_at` unchanged after each; published? stays `Yes` | MC-MG10 (c), M-MG9 |
| MG3·C4(c) | backfill once | a database file made without the column (`ALTER TABLE item_retention DROP COLUMN shop_pictures_at` in the test, then reopen) holding: linked + `remote_checked_at` + one `archived_images` row; linked + checked + none; local + checked + one | fact set to `remote_checked_at` for the first only; reopening again changes nothing | MC-MG10 (c) backfill |
| MG3·C5(a) | Off | the switch off; no key; no `current`; no pause reason (each alone, rest configured) | D = `Off(Disabled)`, `Off(NotConfigured)` ×3; the fake records no activity call | MC-MG11 §1 |
| MG3·C5(b) | item reference built now | tracked S7 (`sku` ` PSMT-01 `, barcode empty, `manager` link `itm_1`) | the next `set` body's `item` is `{"itemId":"itm_1","sku":"PSMT-01"}` | MC-MG14 §1 |

### Unit test commands
`cargo test -p psm-core --lib work` · `cargo test -p psm-testkit --test suite -- manager::mg3_inputs::`

## Unit 2 — The sender

**Unit id:** `MG3·U2` · **Rows:** MG3·C6–C11 · **Changes app files:** yes

### Goal
MC-MG11 §2–§7: one activity request in flight; sequence per instance from 1; coalescing without a timer; `takeOver`
from the folded causes; retries of stored bytes; the 60 s takeover window; heartbeats 60 s after the last request.

### Files
Edited: `crates/core/src/services/work/tracker.rs` (sender part). New: `crates/testkit/tests/suite/manager/
mg3_sender.rs`.

### Core mechanisms
- `Sender` state: `in_flight: Option<Pending>` (`Pending { seq, bytes, activity, take_over, built_mono, retry_at,
  attempt }`), `last_built_activity`, `causes: BTreeSet<Cause>`, `next_seq`, `applied`, `last_sent_mono`. A tick sends
  at most one request. Causes of D changes accumulate until a `set` is built; `take_over` = any photographer cause in
  the set (MC-MG11 §4). C6–C11.

### Ordered tasks
1. `Cause` enum (§4 list: `Window`, `Phone`, `LeftIdle`, `Continue`, `Photographer`, `Deleted`, `SwitchOff` →
   photographer; `Launch`, `Published`, `FirstRead`, `Recovery`, `WentIdle`, `Settings` → not).
2. Build, send, coalesce, retry (5xx other than 502/503/504; interim: `Asleep` too), takeover window, heartbeats.
3. Tests C6–C11 (the fake's model unless scripted).

### Criteria (6 criteria, 17 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MG3·C6(a) | the scripted day | configured; input; open A (`target(A)`), tick; switch B, tick; back to A, tick; publish A (tick until done), tick; 3 min of ticks with input every 30 s; Sessions page (`target(None)`), tick; quit | the fake's activity calls, in order: `set` Task A (`takeOver` true), `set` Task B (true), `set` Task A (true), `set` Published A (false), heartbeats only (3, one per 60 s), `set` nothing (true), the quit adds none (applied is null); no `set` nothing between two items; sequences 1, 2, 3 … strictly increasing | M-MG1, MC-MG1, MC-MG11 §2 |
| MG3·C6(b) | one in flight | `set` A scripted `Hang` (15 s); during it `target(B)`; tick 1 s steps until the timeout | no second activity call leaves before A's call returns | MC-MG11 §2 |
| MG3·C7(a) | A → B → A | `set` B in flight (scripted to answer after the test's step); while in flight `target(A)`; B answers 200 | exactly one more `set`, naming A | MC-MG11 §3, M-MG1 |
| MG3·C7(b) | several changes | while `set` A in flight: `target(B)`, `target(C)`; A answers | one more `set`, naming C (none naming B) | MC-MG11 §3 |
| MG3·C7(c) | back to the value in flight | while `set` B in flight: `target(A)`, `target(B)`; B answers | no further `set` | MC-MG11 §3 |
| MG3·C8(a) | photographer causes | each alone, from a state where D differs: window target; phone open; leaving idle; deleting the tracked session; switching tracking off | `takeOver: true` on the `set` each causes | MC-MG11 §4, M-MG3 |
| MG3·C8(b) | automatic causes | launch `set`; a publish commit making D `Published`; going idle; a first-read result (C3(c)); a save of `idle_minutes` | `takeOver: false` on each `set` | MC-MG11 §4, M-MG3 |
| MG3·C8(c) | folded causes | while a `set` is in flight: a publish commit (D → Published A) and `target(B)` | the next `set` names B with `takeOver: true` | MC-MG11 §4 |
| MG3·C9(a) | retry identity | `set` A answered 500, then 200 | the second call's body bytes equal the first's (same `sequence`, `takeOver`, `observedAt`, `activity`); sent 1 s after the answer | MC-MG11 §5, M-MG3 |
| MG3·C9(b) | the schedule | `set` A answered 500 six times | retries at +1, +2, +4, +8, +16, +30 s (ticks of 1 s) | MC-MG11 §6 |
| MG3·C9(c) | a newer `set` drops the retry | `set` A answered 500; before its retry `target(B)` | the next call is a new `set` B (next sequence); A is never sent again | MC-MG11 §3, M-MG3 |
| MG3·C9(d) | interim: asleep is retried | `set` A answered 503 then 200 | retried after 1 s with the same bytes; no call to `wake.test` | MG3 interim (MG4 re-derives) |
| MG3·C10(a) | the takeover window | `set` A (`takeOver` true) built at t0, answered 500 repeatedly | retries at +1 … +31 s carry `takeOver: true`; no retry of that sequence after t0 + 60 s; instead a new `set` (new sequence) naming A with `takeOver: false` | MC-MG11 §5, R-MG4, M-MG3 |
| MG3·C11(a) | heartbeat rhythm | `set` A answered 200 `started` at t0; ticks to t0 + 59 s, then 60 s | no call at 59 s; at 60 s a `heartbeat` (next sequence, `takeOver` false, the applied activity) | MC-MG11 §7, §6.3 |
| MG3·C11(b) | a failed heartbeat is dropped | heartbeat at t1 answered 500 | no retry of it; the next heartbeat at t1 + 60 s with a new sequence | MC-MG11 §7, contract §6.5 |
| MG3·C11(c) | none without an applied activity | `set` nothing answered `paused`; 5 min of ticks | no call | MC-MG11 §7, wake §5 "an hour" (in part) |
| MG3·C11(d) | recovery from a heartbeat | heartbeat answered 200 with `current` another item (changed in Manager without `ended`); another time `applied: "ended"` with `ended: null` (probe P3) | each followed by a `set` naming D with `takeOver: false` (D not nothing); with D nothing, no `set` | MC-MG11 §7 |

### Unit test commands
`cargo test -p psm-testkit --test suite -- manager::mg3_sender::`

## Unit 3 — Answers

**Unit id:** `MG3·U3` · **Rows:** MG3·C12–C18 · **Changes app files:** yes

### Goal
Each answer of §6.4 leads to its next call (or none) and its `TrackerState` (§4.1); latches (MC-MG11 §8), fallbacks
(§1), Off answers; accepted task work and the stored `work_ref` (MC-MG13 §1–§2); the photographer change pair (§9) and
switching off (§1).

### Files
Edited: `crates/core/src/services/work/tracker.rs` (answers part), `crates/core/src/ports/store.rs` (`work_item`,
`record_task_work`, `set_work_ref`), `crates/infra/src/sqlite/store.rs`. New: `crates/testkit/tests/suite/manager/
mg3_answers.rs`.

### Core mechanisms
- The answer table (§6.4) as one `match` over `Result<ActivityAnswer, WorkError>` → (next step, `TrackerState`) — C12–C16.
- Fallback memory per (item id, item reference) (MC-MG11 §1) — C15. `ended · completed` remembers `Published` for the
  item the same way (09D §6.4).
- Accepted task work (MC-MG13 §1) — C17.

### Ordered tasks
1. The answer match; `TrackerState` updates emit `AppEvent::WorkChanged` only when the state changes.
2. Latches and their clearing causes (`Continue`, window/phone target change, `Photographer`).
3. Off answers: set the Off reason (kept until the next save of the Manager settings, D7); log once per cause.
4. `record_task_work`, `set_work_ref`.
5. Photographer change; switching off.
6. Tests C12–C18.

### Criteria (7 criteria, 19 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MG3·C12(a) | tracking shown | `set` Task `PSMT-01` answered `started`; later D Published answered `switched` | `work_state` → `Tracking` sku `PSMT-01` kind task; then kind published | 09D §6.4 |
| MG3·C12(b) | `stale_ignored` | a `set` answered `stale_ignored` with `current` equal to D; another time with `current` naming another item | first: no further call; second: one `set` naming D (`takeOver` false) | 09D §6.4, wake §5 row 2 |
| MG3·C13(a) | `ended · connection_lost` | heartbeat answered `ended` with `ended.reason` `connection_lost` | state `Resumed`; one `set` naming D with `takeOver: false` | 09D §6.4 |
| MG3·C13(b) | `ended · changed_in_manager` holds | heartbeat answered `ended` · `changed_in_manager`; then 10 min of ticks with input every minute, an idle pause and its end, and a publish commit | state `StoppedInManager`; zero activity calls during all of it | MC-MG11 §8, R-MG7, M-MG4, M-MG10 |
| MG3·C13(c) | Continue clears it | then `work_continue()` | one `set` naming D with `takeOver: true`; state follows its answer | MC-MG11 §8 |
| MG3·C13(d) | `ended · completed` | tracking Task S7; heartbeat answered `ended` · `completed` (a completion made elsewhere) | one `set` naming S7's item as published-item work with every identifier, `takeOver: false` | 09D §6.4 |
| MG3·C14(a) | superseded | `set` answered 409 `INSTANCE_SUPERSEDED` | state `Superseded`; no heartbeat or `set` for 5 min of ticks with input | MC-MG11 §8, 09D §6.4 |
| MG3·C14(b) | what clears superseded | separately: `work_continue()` (Track here); `target(B)`; the photographer changed; leaving idle (not clearing) | a `set` with `takeOver: true` for the first three; none for leaving idle | MC-MG11 §8, R-MG7, M-MG10 |
| MG3·C15(a) | no task | Task `PSMT-04` answered 409 `NO_PHOTOGRAPHY_TASK` (and, separately, 404 `ITEM_NOT_FOUND`) | the next call is a `set` (new sequence, same `takeOver` as the refused one) of `non_task` with `pauseReasonId` and every identifier of the item; state `Tracking` with note `NoTask` | 09D §6.4, contract §6.3 step 2, scenario 12 |
| MG3·C15(b) | can't tell which item | Task answered 409 `ITEM_REF_CONFLICT` (and, separately, `ITEM_AMBIGUOUS`) for an item with barcode `PSMA-02` | a `set` of `non_task` **without** `item`, `description` `photographing PSMA-02`; state note `CannotTell`; log line `work.item_unclear` | 09D §6.4, MC-MG11 §1 |
| MG3·C15(c) | fallback forgotten | after C15(a) the item's SKU is edited; another time the app restarts | the next `set` for the item is task work again | MC-MG11 §1 |
| MG3·C16(a) | key refused | any activity call answered 401 | state `Off(KeyRefused)`; log `work.off reason=key_refused` once; no further activity call on target changes; after `work_settings_save` (any field) the next change sends | 09D §4, MC-MG11 §1, contract §3 |
| MG3·C16(b) | worker and request refusals | 404 `WORKER_NOT_FOUND`; 422 `WORKER_NOT_PHOTOGRAPHER`; 422 `PAUSE_REASON_INVALID`; 422 `INVALID_REQUEST` | `Off` with `WorkerRefused`, `WorkerRefused`, `ReasonRefused`, `InvalidRequest`; the last logs `work.request_shape` with field names only | MC-MG11 §1 |
| MG3·C16(c) | not deployed | a `set` answered 404 `{"detail":"Not Found"}`; 5 min of ticks; then `target(B)` | state `NotReady`; no call during the 5 min; one `set` after the change | 09D §6.4 |
| MG3·C17(a) | accepted task work | `set` Task S7 answered 200 with `ownerInstanceId` = this instance, `current.kind` `photography_task`, `sessionRef` `"7"`, `photographyRef` `tsp_1`; a heartbeat accepted the same way 60 s later | `work_items` row of S7's item: `task_first_at` = the first answer's time, `task_last_at` = the heartbeat's, `work_ref` `tsp_1`; survives `TestApp::kill_and_restart` | MC-MG13 §1–§2, M-MG11 |
| MG3·C17(b) | what records nothing | 200 with `ownerInstanceId` another instance; 200 whose `current.sessionRef` is `"9"`; 200 with `current.kind` `non_task`; a 409 | no `work_items` row written by any | MC-MG13 §1, M-MG11 |
| MG3·C18(a) | photographer change pair | applied Task S7 for `wrk-a`; `work_photographer_set(Some("wrk-b"))` | calls: `set` nothing to `/workers/wrk-a/activity` (`takeOver` true), then after its answer `set` Task S7 to `/workers/wrk-b/activity` (`takeOver` true); later heartbeats go to `wrk-b` only | MC-MG11 §9 |
| MG3·C18(b) | nothing reported before | the same with nothing ever reported for `wrk-a` | only the `wrk-b` `set` | MC-MG11 §9 |
| MG3·C18(c) | switching off | applied Task S7; `work_settings_save({ enabled: false })` | one `set` nothing for `wrk-a` with `takeOver: true`; then no call for 5 min of ticks with input | MC-MG11 §1 |

### Unit test commands
`cargo test -p psm-testkit --test suite -- manager::mg3_answers::`

## Unit 4 — Launch, quit, lanes, hooks, the window's reports

**Unit id:** `MG3·U4` · **Rows:** MG3·C19–C25 · **Changes app files:** yes

### Goal
The launch reconciliation (§6.5), the quit `set` (MC-MG11 §10), the activity lane (TK.2), the phone hooks (D6,
MC-MG8 §1), the lock/sleep observers (§4.3), the window's target report and input signal (WR), `work_state`, events,
bindings, and proof that Manager off changes nothing else (M-MG5).

### Files
New: `apps/desktop/src-tauri/src/screen_lock.rs`, `apps/desktop/src/features/manager/useWorkInput.ts`,
`apps/desktop/src/features/manager/__tests__/{mg3_target_report.test.tsx, mg3_input.test.ts}`,
`apps/desktop/src/lib/query/__tests__/mg3_bridge.test.ts`, `crates/testkit/tests/suite/manager/mg3_lifecycle.rs`.
Edited: `crates/integrations/src/{work/mod.rs (WorkRuntime lane thread), lib.rs (start, shutdown, EventHub observer for
PhotoAdded), quit.rs, session_actions.rs, phone/routes.rs}`, `crates/core/src/services/work/{mod.rs, tracker.rs}`,
`apps/desktop/src-tauri/{Cargo.toml, src/lib.rs, src/commands/work.rs}`, `apps/desktop/src/{App.tsx, services/work.ts,
services/events.ts, services/bindings.ts (generated), lib/query/{keys.ts, reads.ts, bridge.ts, readGuard.ts}}`, guide
files below.

### Core mechanisms
- Launch: `GET` activity (`user`, never waking), then one `set` of D (`Launch`, `takeOver` false), never waking — C19.
- Quit: abandon retries and heartbeats; one `set` nothing with a 2 s deadline if applied is not null and no latch — C20.
- WR.1, WR.2 — C21, C22.

### Ordered tasks
1. Launch reconciliation in `WorkService::start` (called once per process by `open_with_adapter_bind` after the
   window's first report or after 5 s, whichever is first, so the launch `set` names D; D is `Nothing` anyway since
   idle starts true).
2. Activity lane thread (250 ms, only when `run_startup`), joined in `shutdown` within `BACKGROUND_JOIN_BOUND`.
3. Quit step `"work"`: `WorkService::quit(deadline_ms = 2000)`.
4. Hooks: `session_actions::{open, leave, finish, start}` with origin Phone → `work.target(…, Phone)`; `action` /
   `action_by` and the capture route → `work.phone_action()` for non-GET routes; EventHub observer: `PhotoAdded` →
   `work.photo_committed(session_id)`; `screen_lock.rs` observers → `work.idle_now()` (installed once in the desktop
   setup).
5. Commands `work_state`, `work_target_report`, `work_input`, `work_continue`; services; `CLASSES`; bindings;
   bridge `work_changed` → invalidate `['work']`.
6. Window: WR.1 in `useCaptureTarget`; `useWorkInput` mounted once in `App.tsx`.
7. Tests C19–C25; guide.

### Criteria (7 criteria, 15 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MG3·C19(a) | launch reconciliation | configured app restarted; fake activity for `wrk-a` holds a `current` left by the previous instance | calls: `GET /workers/wrk-a/activity` (`user`), then `set` with `activity: null`, `takeOver: false`, sequence 1 of a new `instanceId` | 09D §6.5, MC-MG8 §5, M-MG3 |
| MG3·C19(b) | launch never wakes | the `GET` answered 503 | no `set` at launch; no call to `wake.test`; the first photographer-caused `set` is sent normally | 09D §6.5, MC-MG15 §1 |
| MG3·C19(c) | another Mac owns it | the launch `set` answered 409 `INSTANCE_SUPERSEDED` (probe P4) | state `Superseded`; no retry | 09D §6.5, §6.6 |
| MG3·C20(a) | quit says nothing | applied Task S7; `WorkService::quit(2000)` | one `set` `activity: null`, `takeOver: false`, `user`; returns after its answer | MC-MG11 §10, M-MG10 |
| MG3·C20(b) | quit is bounded and quiet | applied Task, the `set` scripted `Hang`; separately applied null; separately a latch holds | first returns within 2 000 ms of mono (a test transport that blocks; measured) and no retry follows; second and third send nothing | MC-MG11 §10, M-MG10 |
| MG3·C20(c) | the quit step | `quit::app_steps(…)` | contains a step named `work` | MC-MG11 §10, guide §Process lifetime |
| MG3·C21(a) | the window reports its target | render the App's capture hook (as the CR23 tests do) and move: session 7 → Sessions page → session 1 → a remote (archived) session 8 | `workTargetReport` called with `7`, `null`, `null`, `8` (the last although `sessionActivate` is not called) | WR.1, MC-MG8 §3 |
| MG3·C21(b) | a follow is not reported | the phone opens session 9 (`phone_opened_session` event; the window follows) | `workTargetReport` not called for 9 | WR.1, MC-MG8 §3 |
| MG3·C22(a) | input signals | `keydown`; 10 more `keydown`/`pointerdown`/`wheel` within 15 s; one at 15.1 s | `workInput` called once, then once more at 15.1 s | WR.2, MC-MG9 §1 (a) |
| MG3·C23(a) | phone hooks | phone `POST …/sessions/{S7}/open`; `GET …/session` | `open`: tracked S7 and `last_activity` refreshed; the `GET` refreshes nothing | MC-MG8 §1, D6 |
| MG3·C23(b) | a photo from the camera | a photo arrives in the tracked session through the arrival path (`TestApp` capture helper) | `last_activity` refreshed (an idle tracker leaves idle with `takeOver: true`) | MC-MG9 §1 (c) |
| MG3·C24(a) | Manager off changes nothing else | for each of: no key; every Manager call 401; 404 `Not Found`; `Refuse` (no network) — capture a photo into S7, `items_search("PSMT")`, publish S7 | outcomes equal to the same steps on `TestApp::new()` (photo rows, search hits, publish result) | M-MG5, 09D §1 |
| MG3·C24(b) | nothing waits on Manager | the fake's transport blocks 2 s per call (a test transport); `work_target_report`, `work_input`, `work_continue` from the command layer | each returns in under 50 ms | M-MG5, TK.3 |
| MG3·C25(a) | state and event | a `set` answered `started`; then an `unchanged` heartbeat | one `work_changed` event after the first (state `Tracking`), none after the heartbeat; `work_state` returns the DTO of §4.6 | 09D §6.4, §4.6 |
| MG3·C25(b) | the bridge | `work_changed` arrives | the window re-reads every kept `['work', …]` query once | §4.6, book 11 rule 7 |

### Unit test commands
`cargo test -p psm-testkit --test suite -- manager::mg3_lifecycle::` · `cargo test -p psm-integrations --lib quit` ·
`cargo test -p psm-desktop --lib` · `cd apps/desktop && npm run build && cd ../.. && cargo test -p psm-desktop
export_bindings` · `cd apps/desktop && npx vitest run src/features/manager src/lib/query src/features/shell` ·
`npm run typecheck`

## Closing gate (once, after the last unit; master_plan_manager.md §8)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` ·
`cd apps/desktop && npm run typecheck` · `npm test`.

## Guide files (flow §7A)
- `docs/guide/02_architecture.md` §Manager: the tracker (inputs, D, the sender, answers, latches), the activity lane;
  §Capture target switches: the window's target report (not for a follow); §Quit and process lifetime: the `work`
  step; §Remote items: the shop-pictures fact; §Persistence: `shop_pictures_at`, `work_items`.
- `docs/guide/03_rules_and_principles.md` §Hard constraints: time follows the screen, not the camera target; one
  activity sender, no debounce timer; `takeOver` only from photographer actions; launch and quit never wake; the
  shop-pictures fact is write-once.
- `docs/guide/04_change_impact.md`: a new row **The tracked session / idle / published? ↔** `useCaptureTarget`'s report,
  the phone's actions, `PhotoAdded`, the publish commit, the first-open read, bring back; what breaks: time on the wrong
  item, lunch booked; tests `manager::mg3_*`. §Persistence: `item_retention.shop_pictures_at` (write-once),
  `work_items`, `session_delete`. §Process lifetime: the `work` quit step.

## Review mode
The reviewer runs, once: `cargo test -p psm-testkit --test suite -- manager::` · `cargo test -p psm-core --lib work` ·
`cargo test -p psm-testkit --test suite -- h1_remote_record h3_bring_back cr23_session_actions a17_delete_session
p01_storage_identity cr32_query_plans` · `cd apps/desktop && npx vitest run src/features/manager src/lib/query`. The
implementer's full-suite stamp stands. Also check by reading: no `sleep`, timer or debounce in `services/work/`; every
`take_over` value comes from the cause set; `Store::active_session_id` is not read by the tracker; the launch and quit
paths never call `join` or the wake port; no log line prints a body or the key.

## Manual try-out (the narrative is built from this)
With the local Manager up (`tools/manager_local/run.sh up`) and the dev app configured as in MG2 (addresses
`http://127.0.0.1:8765` / `http://127.0.0.1:8766`, key, `psm-test` and `psm-test-2`, **Product photos**, Time tracking
on, **Who's shooting?** = `psm-test`):
1. New session for `PSMT-01` (type it as a new local item with barcode `PSMA-01`). Click anywhere in the window. In a
   second Terminal: `tools/manager_local/run.sh read PSMT-01` — its Photography step is **working** for `psm-test`.
2. Go back to the Sessions page; `read PSMT-01` again — the step is **paused**.
3. Open the session again, then don't touch the Mac for 11 minutes (or set **Idle pause after** to 1 minute first):
   `read` shows it paused; touch the window: working again.
4. Make a session for `PSMT-04` (no task in Manager): `read PSMT-04` shows the time booked as **Product photos**.
5. Switch **Who's shooting?** to `psm-test-2` while `PSMT-01` is open: `read PSMT-01` shows `psm-test` paused and
   `psm-test-2` working.
6. Quit the app with Cmd-Q: `read` shows nothing running.

## Review log

### 2026-12-12 — implement r1 (Claude Opus via the runner; resumed after a usage-limit cut-off during U4)
**Built.** U1 inputs and D (the tracked session from the window's reports and the phone's actions, idle by `mono`,
published? from local facts, the write-once `shop_pictures_at` with its one-time backfill, `work_items`); U2 the sender
(one request in flight, one sequence per instance, coalescing without a timer, `takeOver` from the folded causes,
retries of the stored request, the 60 s takeover window, heartbeats); U3 every answer of 09D §6.4 (latches, fallbacks,
Off answers, accepted task work, the photographer pair, switching off); U4 launch reconciliation, the `work` quit step,
the activity lane (250 ms, `run_startup` only), the phone hooks, the screen-lock/sleep observers, `work_state` /
`work_target_report` / `work_input` / `work_continue`, WR.1 in `useCaptureTarget`, `useWorkInput`, the guide.
**Assumptions.** (1) The launch reconciliation runs as the activity lane's first tick after the window's first report
or 5 s from the tracker's creation (the tracker's per-process memory holds `launched`), instead of a separate
`WorkService::start` call from `open_with_adapter_bind`; same outcome, one place that sends. (2) The activity lane is a
per-App thread (started in `App::build` with `run_startup`, joined within `BACKGROUND_JOIN_BOUND` in `shutdown`, like
the conversations lane); the tracker's own lane lock keeps two Apps' threads from interleaving across a rebuild. (3) The
quit `set` waits for a lane call already in flight (one request in flight, MC-MG11 §2), still bounded by the 2 s deadline.
(4) C24(a)'s comparison app is `TestApp::with_fake_shop()` (the base of `with_manager()`; `TestApp::new()` has no shop
to publish to), and the steps run publish → capture → search (the publish helper renders only its own Main photo).
(5) C25(a) is tested at the command layer (`commands/work.rs`, the IPC), which shows both the event count and
`work_state`'s DTO. (6) `ended · completed` is remembered like a fallback (per item and item reference) so the next
`set` names the item as published-item work.
**Deviations.** `crates/infra/src/sqlite/session_delete.rs` (not in the plan's file lists): `work_items` added to the
item tables deleted with the session's item, as `master_plan_manager.md` §4.4 requires; without it a deleted session left
a `work_items` row naming a deleted item id. `mg3_answers.rs` exposes three helpers (`refusal`, `tracking_a`,
`stopped_in_manager`) to `mg3_lifecycle.rs`.
**Closing gate fixes.** The full suite found `p50…c5e_no_support_does_not_read_keychain_secrets` red since U1 (every
`TestApp::tick` runs the tracker, which read the Keychain to learn whether a key is stored): the key's presence is now
read only when it decides something (a photographer and a pause reason are set, or a `set` nothing is owed), so an app
without Manager settings never reads the Keychain. Clippy: `Step::Send` boxed; four test type aliases.
**Stamp.** `npm run build` ✓ · `cargo test --workspace` 1 failure (p50 c5e, above) → fixed, `manager::` + `p50…` re-run
green (113) · `cargo clippy --workspace --all-targets -- -D warnings` ✓ · `cargo fmt --all -- --check` ✓ ·
`npm run typecheck` ✓ · `npm test` 301 files / 2153 tests ✓.

### 2026-12-12 — review r1 (opus, pipeline-reviewer): APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED; U1 `d816d82f`, U2 `85acf1c5`, U3 `5a0508fe`, U4 `97bad952`, close `7a4d17f1` all in
`git log`; working tree clean.
**Perimeter.** `git diff --stat d816d82f^ 7a4d17f1` = the handoff's declared list (plus the runner's prompt/state files).
`session_delete.rs` is the disclosed deviation (`work_items` deleted with the item, master plan §4.4); `events.ts`
unchanged as disclosed. No extra or missing path.
**Checks (Review mode, once each, in order).** `cargo test -p psm-testkit --test suite -- manager::` 91 ✓ ·
`cargo test -p psm-core --lib work` 10 ✓ · `… -- h1_remote_record h3_bring_back cr23_session_actions a17_delete_session
p01_storage_identity cr32_query_plans` 118 ✓ · `npx vitest run src/features/manager src/lib/query` 8 files / 47 ✓. The
implementer's full-suite, clippy, fmt, typecheck and `npm test` stamp stands (tree unchanged since `7a4d17f1`).
**Verified correct (by reading the code, then its test).**
- D (`mechanisms::work::desired`, `published`): Off before everything; Nothing for no item, idle or Pending; fallbacks
  per (item id, item reference) so a SKU edit or a relaunch forgets them (C15(c)); C3(a) table asserted exactly.
- Inputs: tracked session from the window's reports and phone `open`/`leave`/`finish`/`start` (`tell_the_mac`, origin
  Phone only) in arrival order; a gone session row → none with `Deleted`; idle by `mono`, lock/sleep forced until the
  next signal; photo signal only for the tracked item; `Store::active_session_id` never read by the tracker.
- Shop-pictures fact: set only with `first_read` (from `ensure_record`), for `origin = linked` with ≥ 1 picture, `IS
  NULL` guard (write-once); backfill inside the column-adding step only; Refresh passes `false`.
- Sender: one request per tick under the lane lock, the memory lock released during the call (C24(b) holds); sequence
  taken at build; coalescing compares with the last `set` built (A → B → A ends naming A; back to the in-flight value
  sends nothing); `takeOver` = any photographer cause in the folded set, the fallback carrying the refused one's,
  forced `false` for launch and the takeover-window replacement, `true` for a latch-clearing `set` and the farewell;
  retries resend the stored request (same bytes) at 1, 2, 4, 8, 16, 30 s, dropped when D moves; 60 s takeover window;
  heartbeats 60 s after the last send, only with an applied activity and no pending `set` or latch; a failed heartbeat
  is dropped.
- Answers (09D §6.4): reconcile to `current`; `stale_ignored` resends only when D differs; `connection_lost` →
  Resumed + recovery; `changed_in_manager` / `INSTANCE_SUPERSEDED` latch, cleared only by Window, Phone, Continue or
  Photographer causes (not leaving idle, not a publish); `completed` → published-item work; `NO_PHOTOGRAPHY_TASK` /
  `ITEM_NOT_FOUND` and `ITEM_REF_CONFLICT` / `ITEM_AMBIGUOUS` fallbacks; 401 / worker / reason / `INVALID_REQUEST` → Off
  until the next save, logged once; `Not Found` → NotReady, no timer; accepted task work only for this instance, kind
  task and the request's own `sessionRef`.
- Launch: GET (`user`) then one `set` of D with `takeOver: false`, after the window's first report or 5 s; a failed GET
  sends nothing and never wakes. Quit: abandons retries, one `set` nothing (`takeOver: false`) only with an applied
  activity and no latch, bounded by 2 s; `work` quit step present.
- Window: `useCaptureTarget` reports before the activatable gate and not on a follow; `useWorkInput` leading edge, 15 s.
- Logs carry sequences, labels and field names only; no body, no key. No `sleep`/timer/debounce in `services/work/`
  (the quit's `recv_timeout` is its 2 s deadline). H1–H8 hold (core names no Manager wire words; commands thin).
- Every row's test asserts the exact outcome at the row's boundary (exact call shapes, bodies, sequences, states, rows)
  and would fail on a wrong one; none asserts the fixture or accepts several outcomes.
**Assumptions.** None contradicts 09D. Assumption 8 (a quick relaunch after a crash is refused as superseded) follows
09D §6.5 and MC-MG11 §8 literally, but shows that §6.5's "a `current` left from a crash is thereby stopped" does not
hold on the same Mac (probe P4): owner card in the review handoff.
**Notes** (5, `backlog_manager/MG3_activity_tracker.md`): crash relaunch stays superseded (card); search window input
is not a signal (plan WR.2 narrower than MC-MG9 §1 (a)); quit `set` waits behind an in-flight call; MG2's pill note
still open (→ MG5); `set_work_ref` has no production caller yet (→ MG7).
**Lessons for the plans.** WR.2 should have named every window that renders the app's own pages (MC-MG9 §1 (a) "any
window"). A plan that cites a probe whose answer contradicts a book sentence (P4 vs 09D §6.5) should carry the
contradiction to the owner before implementation.

