# Manager: finding items and the photographer's time — master plan (v1, 2026-12-11)

Short on purpose. It adds to `docs/implementation/master_plan.md` (roles, standing rules §3, environment §7) and wins
over it on a name listed here. Process: `docs/process/flow.md` §10 (milestones of units) with the deltas of §3. Planner:
Claude Opus 5.5 (`pipeline-planner`), from book `docs/intention/book/09D_manager_items_and_time.md` (RATIFIED
2026-12-11, changelog E31; inventory §10A E32–E33, R48). Branch `feature/manager-integration`, worktree
`../Photo-Session-Manager-manager`. Running log: `docs/implementation/STATUS_manager.md` (the orchestrator's).
Planning prompt: `docs/implementation/prompts/reviewer/manager_plan_r1.md`.

## 1. Goal
Build book `09D`: **Settings → Manager** (address, wake address, key, Test connection, photographers, the pause reason,
on/off, idle minutes; §4) and the header's **"Who's shooting?"** picker (card 1); the **activity tracker** that tells
Manager, moment to moment, what the photographer works on (§6, MC-MG8–MC-MG11); the **wake flow** for a sleeping Manager
(§6.7, MC-MG15); the header **time indicator** (§6.4); **finding items in Manager** in the New session search and
picking one (§5, MC-MG14); the durable **completion outbox** after every successful publish (§7, MC-MG12, MC-MG13);
**"Time on this item was wrong…"** (§8); and a **live check against a local Manager** (§14, §14.1). Photography never
depends on Manager (§1, M-MG5). Semantics live in 09D. **Where 09D and this file differ, 09D wins and this file is
amended** (charter fold-back rule; a phase plan is never patched into divergence).

**Not in this track** (09D §11): Central Domain as a supplier; writing Manager's upholstery into a form field;
backfill of completions for items published before this track; any time computed or shown from our clock; Manager's
task or step states in the UI; the measuring tape and shooting templates (untouched). From the "only if cheap" column:
the **Health row** for held completions ships (one `HealthService::set`, MG7); the **item status line** in the session
header and the **category → item type mapping table** do not (recorded in §6 D9; the owner can ask for them later).
The phone's item search **does** gain "In Manager" (owner 2026-12-11, 09D §5, E35): MG6·U4 (routes, the shared pick in `start`) and MG8·U3 (the phone's group). No category mapping table: Manager's categories are the shop's product types (09D §5).

## 2. Sources of truth
| Content | Where |
|---|---|
| What the track must do (§1–§9), contracts MC-MG1…MC-MG16, resolutions R-MG1…R-MG9, ledger M-MG1…M-MG12, scope §11, scenario items §14.1 | book `09D` |
| Manager's API (the authority on calls, fields, codes) | `docs/integration-manager-application/SESSION_MANAGER_INTEGRATION_v2_20261211.md` ("contract §n"; never edited) |
| Waking Manager, `X-Beyo-Activity`, always-awake hours, the status body, its test table | `docs/integration-manager-application/SESSION_MANAGER_WAKE_AND_ACTIVITY_v1_20261211.md` ("wake §n") |
| A day in the studio (explanatory) | `docs/integration-manager-application/SESSION_MANAGER_INTEGRATION_STORY_20261211.md` |
| Live answers already observed (read-only production check; local simulator 55/55; probes P1–P4) | `docs/intention/evidence/manager_api.md` |
| Manager's own code (read-only; never edited, staged or committed) | `~/Desktop/Developer/BeyoApps_2025/ManagerBeyo-app/backend/app/` (`scripts/session_manager_simulator.py`; `beyo_manager/services/commands/photography_activity/`) |
| The Settings kit and shell (parts, tokens, the shell's category list) | `apps/desktop/src/components/settings-kit/` (`index.ts`, `kit.css`), `apps/desktop/src/styles/tokens.css`; book `08E`; `master_plan_settings.md` §4.1, §5 KT, SH |
| One query client for the window | book `11` rule 7 (E14); `apps/desktop/src/lib/query/{keys.ts, reads.ts, readGuard.ts, bridge.ts}` |
| The capture target, visits, the phone's actions | book `09B` MC-C3.2; `10J`, CR23 MF1–MF4; guide `02_architecture.md` §Capture target switches |
| Publish, remote items, bring back | book `07`, `10H` MC-H3.1–MC-H3.6, `08B` MC-A10; guide `02_architecture.md` §Publish, §Remote items |
| Exact rules this plan adds (threads, adapter mapping, storage, the wake join, the window report) | §5 of this file |
| Names (files, types, commands, DTOs, tables, settings keys, events, log lines, test stems, texts) | §4 of this file |
| Phase-local tasks, criteria, Review log | `plans/MG1_connection.md` … `plans/MG9_live_check.md` |
| Run order | `docs/implementation/phases_manager.txt` |
| Owner narratives (drafts from planning; the reviewer rewrites each at approval) | `docs/implementation/narratives/MG*.md` |

Fold-back rule: a semantic change amends the book (the orchestrator, with the owner); a name or contract change amends
this file; a phase plan is never patched into divergence.

## 3. Process deltas (flow §10 applies; these add to it)
- **Milestones of units** (flow §10): one implementer session per milestone works its units in order, a
  `CHECKPOINT (not approved):` commit of that unit's paths after each; one review, one fix budget (flow §5), one
  narrative per milestone. Every unit has at most 8 criteria. Strictly sequential: each milestone's `depends_on` is
  the one before, APPROVED (gate = the **Tracker** line of that plan file).
- **The cut** (owner's suggestion, changed with reasons): (1) the suggested "ports, adapter, Settings storage" stays
  as MG1 and **gains the local-Manager launcher**, so every later try-out runs against a local Manager (the owner asked
  for a try-out per milestone "against the local Manager"); the suggested last milestone keeps the scripted live check
  and the readback (MG9). (2) Settings page and picker = MG2 (fable). (3) The suggested "activity tracker + wake flow"
  is **split** into MG3 (tracker) and MG4 (wake): together they exceed one review's attention (over 40 rows of
  silent-failure rules); MG3 handles "asleep" as an ordinary retry until MG4 replaces it (stated in MG3). (4) The
  suggested "indicator, search group and pick, correction" mixes backend and screens: split by the owner's rule into
  MG5 (indicator, fable), MG6 (search, pick and correction backend), MG8 (search group and correction screens, fable).
  (5) Outbox = MG7. (6) Live check = MG9. Nine milestones; each leaves something usable (§9).
- **Implementers:** `implementer: fable` on MG2, MG5, MG8 (screens); the runner default (Codex; Claude Opus when Codex
  is out) on MG1, MG3, MG4, MG6, MG7, MG9. MG3 also adds two small window hooks without any visual (the target report
  and the input signal, MC-MG8 §3, MC-MG9 §1 (a)): plumbing that MG3's tracker needs to work at all, tested by vitest;
  no rendering changes.
- **Projection off** (`projection: no`, owner). `difficulty: high` on MG3, MG4, MG7 (silent-failure mechanisms:
  desired state, sequence, takeOver, latches; the shared wake; the outbox in the publish transaction).
- **Tests** (flow §4): one behaviour test per criterion row at its boundary. Rust rows on `TestApp` in
  `crates/testkit/tests/suite/manager/` (new folder, one `mod manager;` line in `suite/main.rs` and a `mod.rs`), pure
  rows in the crate's own unit tests, window rows in vitest. The **fake Manager** is HTTP-level (§5 AD.6): it sits
  behind the adapter's `ManagerHttp` trait, so every row runs the real adapter (envelope, codes, headers, key) and only
  the wire is fake. Time, the 60 s rhythm, the 15 minutes and Stockholm's hours run on `ManualClock`. **No test calls
  production Manager, its wake service or Shopify**; the live check (MG9) runs only against the local Manager and only
  when its launcher is up (it is not part of `cargo test --workspace`).
- **Perimeter rule** (as `master_plan_corrections.md` §3): a session edits only the files its plan lists, plus the
  declared additions its plan names; an existing test changes only where its plan declares a re-derivation.
- **Persistence by ensure step, not a numbered migration.** `ensure_work_tables` (§4.4) beside the other `ensure_*`
  steps. Reason: the measuring-tape branch (`feature/measuring-tape`) builds in parallel and either branch taking
  `024_*.sql` would collide at merge; ensure steps are idempotent and order-free (`ensure_retention_columns` is the
  pattern).
- **Guide** (flow §7A): every milestone updates `docs/guide/02_architecture.md` and `04_change_impact.md`, and
  `03_rules_and_principles.md` when it adds a rule; each plan names the sections.
- **Manual try-out**: each plan ends with plain steps the owner follows on the dev app against the local Manager
  (`tools/manager_local/run.sh up`, MG1·U4), with scratch data (`PSM_DATA_DIR=$HOME/psm-manager-dev`). Production
  Manager is never written by a try-out: the try-outs set **both** addresses to the local launcher's (§8).
- **Security** (charter rule 8; 09D MC-MG16): the key is never written to a document, a log, a test fixture, an event,
  `settings.json` or an error text; worker ids, usernames and item data of production are never recorded in this
  repository (public). Fixtures use made-up values (§4.8).

## 4. Names (registry; exact)

### 4.1 Core (`crates/core/`; no Manager word, id prefix or contract code: H7)
- `src/domain/work.rs` (new; `pub mod work;` in `domain/mod.rs`):
  - `pub const KEY_ACCOUNT: &str = "work-tracker-api-key";` (Keychain account, under the app's service as
    `conversation::KEY_ACCOUNT` is).
  - `WorkSettings { enabled: bool, server: String, wake_server: String, photographers: Vec<Photographer>,
    current: Option<String> /* worker id */, pause_reason: Option<PauseReasonChoice>, idle_minutes: u32 }`;
    `Photographer { worker_id: String, username: String }`; `PauseReasonChoice { id: String, name: String }`;
    `IDLE_MINUTES_DEFAULT = 10`, `IDLE_MINUTES_MIN = 1`, `IDLE_MINUTES_MAX = 120`. The prefilled addresses (09D §4)
    are the adapter's (`integrations/src/work/manager/address.rs` `DEFAULT_SERVER =
    "https://api-manager.beyoworkaroundtheclock.com"`, `DEFAULT_WAKE_SERVER =
    "https://manager.beyoworkaroundtheclock.com"`); the slot fills them when absent. Core never holds a contract
    identifier (MG1·C4(c)); user-facing texts may name Manager (as `mechanisms/backoff.rs` names Capture One).
  - `ItemRef { supplier_id: Option<String>, barcode: Option<String>, sku: Option<String> }` (the adapter names them
    `itemId`, `articleNumber`, `sku`).
  - `WorkKind { Task, Published }`; `Activity { kind: WorkKind, item: Option<ItemRef>, description: Option<String> }`
    (`Published` with `item: None` is published-item work without an item, MC-MG11 §1).
  - `Desired { Off(OffReason), Nothing, Task { session_id, item: ItemRef }, Published { session_id, item: ItemRef },
    PublishedUnlinked { session_id, description: String } }`; `OffReason { Disabled, NotConfigured, KeyRefused,
    WorkerRefused, ReasonRefused, InvalidRequest }`.
  - `Intent { Set, Heartbeat }`; `ActivityRequest { instance_id, sequence: u64, intent, take_over: bool,
    session_ref: Option<String>, observed_at_ms: i64, activity: Option<Activity>, worker_id: String }`.
  - `Applied { Started, Resumed, Switched, Paused, Unchanged, StaleIgnored, Ended }`; `EndedReason { ConnectionLost,
    ChangedInManager, Completed }`; `CurrentActivity { kind: WorkKind, supplier_id: Option<String>,
    work_ref: Option<String>, session_ref: Option<String> }`; `ActivityState { owner_instance_id: Option<String>,
    current: Option<CurrentActivity>, ended: Option<EndedReason> }`; `ActivityAnswer { applied: Applied,
    state: ActivityState }`.
  - `CallKind { User, Background }` (the activity header, MC-MG16).
  - `WorkError { Refused, NotDeployed, Asleep, Server(u16), Rejected { status: u16, refusal: Refusal }, BadReply(String),
    NotConfigured }`; `Refusal { WorkerUnknown, WorkerNotAllowed, ReasonInvalid, ItemUnknown, ItemUnclear, NoTask,
    Superseded, RefMismatch, StepNotOpen, NoRecordedTime, InvalidRequest, Other(String) }` (§5 AD.3).
  - `StepStatus { Open, Addable, Unavailable }`; `StepState { Pending, Working, Paused }`; `ItemStatus { status:
    StepStatus, step_state: Option<StepState>, work_ref: Option<String>, completed_before: bool }`.
  - `CompletionRequest { worker_id, item: ItemRef, work_ref: Option<String>, mark_inaccurate: bool, instance_id,
    session_ref }`; `CompletionAnswer { already: bool, work_ref: Option<String>, marked: bool }`;
    `MarkRequest { worker_id, item: ItemRef, work_ref: Option<String> }`; `MarkAnswer { already: bool,
    work_ref: Option<String> }`.
  - `SupplierHit { supplier_id: String, sku: Option<String>, barcode: Option<String>, category: Option<String>,
    upholstery: Option<Upholstery>, preview: Option<PreviewRef> }`; `Upholstery { name: String, code: Option<String>,
    swatch_url: Option<String> }`; `PreviewRef { url: String }`; `SupplierPage { hits: Vec<SupplierHit>,
    truncated: bool }`.
  - `WakeStatus { Ready, Starting { phase: Option<WakePhase>, retry_after_s: u32 }, Sleeping, Failed {
    needs_operator: bool }, Unknown }`; `WakePhase { Database, Server, Application, HealthCheck }`;
    `WakeError { RateLimited, Unavailable, Refused(u16) }`.
  - What the indicator shows (§4.6 `WorkStateDto` mirrors it; 13 kinds): `TrackerState { Off(OffReason), Idle,
    Tracking { sku: String, kind: WorkKind, note: Option<TrackNote> }, Resumed, StoppedInManager, Superseded, Offline,
    NotReady, Waking { phase: Option<WakePhase> }, WakeFailed { needs_operator: bool }, WakeTooLong, WakeRefused,
    Unavailable }`; `TrackNote { NoTask, CannotTell }`. `Idle` (idle, or no tracked item) shows no text.
- `src/ports/work.rs` (new; `pub mod work;` in `ports/mod.rs`):
  - `trait WorkTracker: Send + Sync` — `put_activity(&self, req: &ActivityRequest, kind: CallKind) ->
    Result<ActivityAnswer, WorkError>`; `read_activity(&self, worker_id: &str, kind: CallKind) ->
    Result<ActivityState, WorkError>`; `complete(&self, req: &CompletionRequest) -> Result<CompletionAnswer,
    WorkError>` (always `background`); `mark_inaccurate(&self, req: &MarkRequest, kind: CallKind) ->
    Result<MarkAnswer, WorkError>`; `item_status(&self, item: &ItemRef, kind: CallKind) -> Result<ItemStatus,
    WorkError>`; `workers(&self, kind: CallKind) -> Result<Vec<Photographer>, WorkError>`; `pause_reasons(&self,
    worker_id: &str, kind: CallKind) -> Result<Vec<PauseReasonChoice>, WorkError>`; `wake(&self) ->
    Result<WakeStatus, WakeError>`; `wake_status(&self) -> Result<WakeStatus, WakeError>`; `awake_hours(&self,
    now_ms: i64) -> AwakeHours` (`AwakeHours { inside: bool, next_start_ms: i64 }`; Stockholm lives in the adapter).
  - `trait ItemSupplier: Send + Sync` — `search(&self, text: &str) -> Result<SupplierPage, WorkError>`;
    `preview(&self, preview: &PreviewRef) -> Result<Vec<u8>, WorkError>` (bytes in memory, never disk).
  - `trait WorkSettingsSlot: Send + Sync` — `read(&self) -> Option<serde_json::Value>`; `write(&self, settings:
    &WorkSettings) -> Result<()>` (the `ConversationSettingsSlot` pattern).
  - `trait PublishWork: Send + Sync` — `frozen_worker(&self) -> Option<String>` (the photographer to freeze into a
    confirmed publish item); `completion_wanted(&self) -> bool` (switch on and a key stored, MC-MG12 §2);
    `completion_ref(&self, item_id: i64) -> Result<CompletionRow>` (builds the row's item reference, stored
    `work_ref` and `untracked` at the commit, MC-MG13 §3). Set on `PublishService` through a `OnceLock` setter
    `set_work(Arc<dyn PublishWork>)` (as `set_drawings`).
- `src/mechanisms/work.rs` (new; pure; `pub mod work;` in `mechanisms/mod.rs`): `published(facts: &PublishedFacts) ->
  Published` (`Published { Yes, No, Pending }`; MC-MG10); `desired(inputs: &DesiredInputs) -> Desired` (MC-MG11 §1);
  `item_ref(sku: &str, barcode: Option<&str>, supplier_id: Option<&str>) -> ItemRef` (MC-MG14 §1);
  `unlinked_description(barcode: Option<&str>, sku: &str) -> String` (`photographing <barcode, else sku>`);
  `fold(hits: &[SupplierHit], mac: &[FoldRow], shop: &[FoldRow]) -> FoldResult` (MC-MG14 §2);
  `set_retry_delay_s(attempt: u32) -> u32` (1, 2, 4, 8, 16, 30, 30 …; MC-MG11 §6); `outbox_backoff_ms(attempt: u32)
  -> i64` (1 000 doubling, cap 600 000; MC-MG12 §5); `mark_wanted(status: &ItemStatus, untracked: bool) -> bool`
  (MC-MG13 §3); `search_text(text: &str) -> Option<&str>` (trimmed, 3…128 chars, MC-MG14 §4).
- `src/services/work/` (new folder; `pub mod work;` in `services/mod.rs`): `mod.rs` (`WorkService`: settings, key,
  Test connection, lists, photographer; owns the parts below), `tracker.rs` (inputs, D, the sender, answers,
  heartbeats, latches, launch and quit; MG3), `wake.rs` (`WakeFlow`, MG4), `supplier.rs` (search, pick, preview;
  MG6), `correction.rs` (MG6), `outbox.rs` (MG7). Every part is **tick-driven** (§5 TK).
- `src/events.rs`: `AppEvent::WorkChanged` (the tracker view, the settings, held rows or a correction changed) and
  `AppEvent::WorkSearchReady { query: String }` (a search that waited for a wake has its answer). Each with its
  `TauriEvents` match arm (`work_changed`, `work_search_ready`).

### 4.2 Integrations (`crates/integrations/src/work/`, new folder; `pub mod work;` in `lib.rs`)
- `work/mod.rs`: `WorkRuntime` (created once per process in `open_with_adapter_bind`, `bind`-ed on every `App::build`,
  owns the `instance_id` and the two threads, §5 TK.2); `SettingsFileSlot` over the `work_tracker` slot of
  `settings.json`; `build_work(parts) -> Arc<WorkService>`; `with_test_manager(paths, transport)` (the
  `with_test_conversations` pattern: a registry keyed by data folder).
- `work/manager/mod.rs` (the Manager adapter: `ManagerAdapter` implements `WorkTracker` and `ItemSupplier`),
  `work/manager/transport.rs` (`trait ManagerHttp: Send + Sync { fn send(&self, req: HttpCall) -> Result<HttpReply,
  NetError> }`, `HttpCall { method, url, headers: Vec<(String, String)>, body: Option<Vec<u8>>, timeout_s: u32 }`,
  `ReqwestManager` (private thread + tokio runtime as `beyo_pricing::transport::ReqwestPricing`;
  `redirect::Policy::none()`; 15 s total timeout), `NoTransport`), `work/manager/wire.rs` (serde shapes of the
  contract; the only place contract field names and codes exist), `work/manager/hours.rs` (Stockholm's always-awake
  hours with `chrono-tz`), `work/manager/address.rs` (`checked_server`: https, or http to a loopback host; no path,
  query or credentials; §5 AD.1).
- `crates/integrations/Cargo.toml`: `chrono-tz = "0.10"` (already in `Cargo.lock` through `psm-research`; no new crate).
- Hooks: `phone/routes.rs` (`action`, `action_by` and the capture route: an activity signal, MC-MG9 §1 (b));
  `session_actions.rs` (`open`, `leave`, `finish`, `start` from the phone: the tracked session, MC-MG8 §1);
  `lib.rs` (`App` field `work: Arc<WorkService>`, `Lanes` field `work: Arc<WorkRuntime>`, `shutdown`);
  `quit.rs` (`app_steps` gains the step `"work"`, MC-MG11 §10).

### 4.3 Desktop (`apps/desktop/src-tauri/`)
- `src/commands/work.rs` (new; thin, H8), registered in `lib.rs` `collect_commands!`.
- `src/screen_lock.rs` (new, beside `lib.rs`; macOS observers for `com.apple.screenIsLocked`
  (`NSDistributedNotificationCenter`) and `NSWorkspaceWillSleepNotification` (`NSWorkspace.notificationCenter`), each
  calling `WorkService::idle_now`; `objc2-foundation` features `NSDistributedNotificationCenter`, `NSNotification`;
  `objc2-app-kit` feature `NSWorkspace`; `block2`; all already in `Cargo.lock`, added as direct dependencies of
  `apps/desktop/src-tauri/Cargo.toml` under the macOS target).

### 4.4 Storage (`crates/infra/src/sqlite/ensure.rs`, new fn `ensure_work_tables(conn)`, called in `store.rs`
`open_with_default_shape` after `ensure_retention_columns`)
- `item_retention.shop_pictures_at INTEGER` (nullable; MG3). Added with `has_column`; **in the same step that adds
  the column**, the backfill (MC-MG10 (c)): `UPDATE item_retention SET shop_pictures_at = remote_checked_at WHERE
  remote_checked_at IS NOT NULL AND item_id IN (SELECT id FROM items WHERE origin='linked') AND EXISTS (SELECT 1 FROM
  archived_images a WHERE a.item_id = item_retention.item_id)`. Runs once (only when the column was just added).
- `publish_items.frozen_worker TEXT` (nullable; MG7).
- `work_items(item_id INTEGER PRIMARY KEY, task_first_at INTEGER, task_last_at INTEGER, work_ref TEXT,
  work_ref_at INTEGER)` (MG3; MC-MG13 §1–§2).
- `work_completions(id INTEGER PRIMARY KEY AUTOINCREMENT, session_id INTEGER, item_id INTEGER, session_ref TEXT NOT
  NULL, worker_id TEXT NOT NULL, item_ref TEXT NOT NULL /* JSON of ItemRef */, work_ref TEXT, untracked INTEGER NOT
  NULL, state TEXT NOT NULL /* pending|held|final */, attempts INTEGER NOT NULL DEFAULT 0, next_at INTEGER NOT NULL,
  held_reason TEXT, result TEXT, final_at INTEGER, created_at INTEGER NOT NULL)`; indexes
  `work_completions_due ON work_completions(state, id)`, `work_completions_final ON work_completions(state, final_at)`
  (MG7; MC-MG12 §3).
- Store port (`crates/core/src/ports/store.rs`) additions: `work_facts(session_id) -> Result<Option<WorkFacts>>`
  (item id, sku, barcode, `manager` link, `origin`, `published_at`, `cleared_at`, `restored_at`, `shop_pictures_at`,
  remote state known?; one query, MG3); `set_remote_record(item_id, images, checked_at, first_read: bool)` (gains
  `first_read`; `RemoteService::ensure_record` passes `true`, `refresh` `false`; MG3); `work_item(item_id)`,
  `record_task_work(item_id, at, work_ref)`, `set_work_ref(item_id, work_ref, at)` (MG3); `complete_publish_item(
  item_id, at, text, completion: Option<&NewCompletion>)` (gains the row, MG7); `work_completion_due(now)`,
  `work_completion_update(…)`, `work_completions_release_held()`, `work_completions_held()`,
  `work_completions_prune(before)` (MG7). `StoreTx::insert_publish_item` carries `frozen_worker` (MG7).
- `crates/infra/src/sqlite/session_delete.rs` `delete_session_rows`: deletes the `work_items` row of the session's
  item; deletes `final` `work_completions` rows of the session; **detaches** `pending` and `held` rows of the session
  (`session_id`, `item_id` set to NULL; `session_ref` and `item_ref` kept): a completion is still owed to Manager after
  a local delete (§5 ST.3).

### 4.5 Settings (`settings.json`)
- Slot `work_tracker` (new `pub work_tracker: Option<serde_json::Value>` in `crates/infra/src/settings_file.rs`
  `Settings`): `{ "enabled": bool, "server": string, "wake_server": string, "photographers": [{ "worker_id",
  "username" }], "current": string|null, "pause_reason": { "id", "name" }|null, "idle_minutes": int }`. Never the key.
  Excluded from `App::build`'s rebuild diff (as `conversations`): a save never rebuilds the app.

### 4.6 Commands, DTOs, services, reads (`apps/desktop/src-tauri/src/commands/work.rs`; `apps/desktop/src/services/work.ts`, new)
| Command | DTO in → out | TS export | Read-guard class | Query key | Milestone |
|---|---|---|---|---|---|
| `work_settings_get` | → `WorkSettingsDto` (the settings of §4.5, `key_stored: bool`, `status: WorkConnectionDto { connection: not_connected\|configured\|connected\|key_refused\|not_ready\|waking\|network, detail, off: Option<off reason>, wake_refused: bool }`, `held: Vec<HeldRowDto { sku, reason }>`) | `workSettingsGet` | READ | `['work','settings']` | MG1 (off MG3, wake MG4, held MG7) |
| `work_settings_save` | `WorkSettingsPatch` → `WorkSettingsDto` | `workSettingsSave` | ACTION | — | MG1 |
| `work_key_set` | `key: String` → `WorkSettingsDto` | `workKeySet` | ACTION | — | MG1 |
| `work_key_clear` | → `WorkSettingsDto` | `workKeyClear` | ACTION | — | MG1 |
| `work_test` | → `WorkTestDto` (`result`: `connected`\|`key_refused`\|`not_ready`\|`waking`\|`network`, `detail`) | `workTest` | ON_DEMAND | — | MG1 (waking MG4) |
| `work_workers` | → `Vec<PhotographerDto>` | `workWorkers` | ON_DEMAND | — | MG1 |
| `work_pause_reasons` | `worker_id` → `Vec<PauseReasonDto>` | `workPauseReasons` | ON_DEMAND | — | MG1 |
| `work_photographer_set` | `worker_id: Option<String>` → `WorkSettingsDto` | `workPhotographerSet` | ACTION | — | MG1 (the pair MG3) |
| `work_state` | → `WorkStateDto` (`state`, `sku`, `kind`, `note`, `phase`, `needs_operator`, `photographer`) | `workState` | READ | `['work','state']` | MG3 (wake fields MG4) |
| `work_target_report` | `session_id: Option<i64>` → `()` | `workTargetReport` | ACTION | — | MG3 |
| `work_input` | → `()` | `workInput` | ACTION | — | MG3 |
| `work_continue` | → `()` (Continue and Track here: one command; the latch decides, MC-MG11 §8) | `workContinue` | ACTION | — | MG3 |
| `work_wake_retry` | → `()` | `workWakeRetry` | ACTION | — | MG4 |
| `work_test_stop` | → `()` (Test connection's page closed: it stops waiting in a wake) | `workTestStop` | ACTION | — | MG4 |
| `items_search_supplier` | `query: String` → `SupplierSearchDto` (`state`: `hits`\|`waking`\|`unavailable`\|`off`, `hits` (`supplier_id`, `sku`, `barcode`, `category`, `upholstery {name, code}`, `has_preview`, `has_swatch`, `proposed_type`), `truncated`, `phase`; never a URL) | `searchItemsSupplier` | ON_DEMAND | — | MG6 |
| `items_search_supplier_stop` | → `()` | `searchItemsSupplierStop` | ACTION | — | MG6 |
| `items_supplier_fold` | `FoldInput { hits, mac: [{key, sku, barcode}], shop: [{key, sku, barcode}] }` → `FoldDto { folded: [{row_key, supplier_id}], left: [supplier_id] }` (pure, no I/O) | `foldItemsSupplier` | ON_DEMAND | — | MG6 |
| `items_supplier_image` | `query, supplier_id, which: "preview"\|"swatch"` → `Option<String>` (a `data:` URL) | `itemsSupplierImage` | ON_DEMAND | — | MG6 |
| `item_pick_supplier` | `SupplierPickInput { supplier_id, folded: none\|mac(item_id)\|shop(external_id), sku, title, item_type, barcode }` → `ItemDto` | `itemPickSupplier` | ACTION | — | MG6 |
| `work_item` | `session_id` → `WorkItemDto` (`correctable: bool`) | `workItem` | READ | `['work','item',sessionId]` | MG6 |
| `work_correct` | `session_id` → `CorrectionDto` (`state`: `done`\|`no_time`\|`waking`\|`failed`\|`idle`, `phase`) | `workCorrect` | ACTION | — | MG6 |
| `work_correction_get` | `session_id` → `CorrectionDto` | `workCorrectionGet` | ON_DEMAND | — | MG6 |
| `work_correction_stop` | `session_id` → `()` | `workCorrectionStop` | ACTION | — | MG6 |
- `services/events.ts`: `onWorkChanged`, `onWorkSearchReady` (EVENT). `lib/query/bridge.ts`: `work_changed` →
  invalidate the `['work']` prefix; `work_search_ready` → the asking dialog re-asks (`searchItemsSupplier` is
  ON_DEMAND, not kept).
- Bindings regenerate (`cargo test -p psm-desktop export_bindings`); every new export lands in `CLASSES`.

### 4.7 Log lines (never a key, never a body)
`work.settings saved enabled=<bool> photographers=<n>` · `work.key set` / `work.key cleared` ·
`work.call <route> kind=<user|background> status=<code|asleep|net> ms=<n>` (route = the path template, never the
query or ids) · `work.set seq=<n> take_over=<bool> activity=<nothing|task|published|unlinked> causes=<list>` ·
`work.heartbeat seq=<n>` · `work.answer seq=<n> applied=<…>|refusal=<…>` · `work.off reason=<…>` (once per cause) ·
`work.request_shape <field list>` (an `INVALID_REQUEST`: field names only, MC-MG11 §1) · `work.item_unclear
item_id=<local id>` (owner to fix the identifiers) · `work.link_kept item_id=<n>` (MC-MG14 §3) ·
`work.wake start` / `work.wake status state=<…> phase=<…>` / `work.wake end outcome=<ready|failed|too_long|refused|
unknown|nobody>` · `work.outbox row=<id> attempt=<n> outcome=<…> mark=<bool>` · `work.outbox held row=<id>
reason=<…>` · `work.quit sent=<bool> ms=<n>`.

### 4.8 Test stems and fixtures
- Suite folder `crates/testkit/tests/suite/manager/` (new): `mg1_adapter.rs`, `mg1_settings.rs`, `mg3_inputs.rs`,
  `mg3_sender.rs`, `mg3_answers.rs`, `mg3_lifecycle.rs`, `mg4_wake.rs`, `mg4_joiners.rs`, `mg6_search.rs`,
  `mg6_pick.rs`, `mg6_correction.rs`, `mg7_row.rs`, `mg7_sender.rs`, `mg7_hours.rs`; `mod.rs` lists them.
- Tests are named `mg<n>_c<k><row>_<slug>` after their row (`MG3·C4(b)` → `mg3_c4b_…`).
- The fake: `crates/testkit/src/fake_manager.rs` (new; §5 AD.6), constants in it: `MANAGER_KEY = "mk-test-1"`,
  `WORKER_A = "wrk-a"` (username `photographer-a`), `WORKER_B = "wrk-b"` (`photographer-b`), `REASON =
  "rsn-photos"` (name `Product photos`), `SERVER = "https://manager.test"`, `WAKE = "https://wake.test"` (made-up).
- `TestApp::with_manager()` (new constructor): the fake shop (as `with_pricing`) and the fake Manager on
  `SERVER`/`WAKE`, `MANAGER_KEY` accepted, no key saved, `settings.json`'s `work_tracker` absent. `TestApp::tick` also
  ticks the work service's two lanes. MG9 adds a way to pass any `ManagerHttp` (the real transport for the live run).
- Window tests: `apps/desktop/src/features/manager/__tests__/mg<n>_*.test.tsx`,
  `apps/desktop/src/components/settings-kit/__tests__/mg2_kit.test.tsx`, `apps/desktop/src/lib/query/__tests__/
  mg3_bridge.test.ts`.

### 4.9 Texts (exact; UI and refusals)
- **Settings → Manager** (category label `Manager`, after `Pricing`): page title `Manager`; fields `Server address`,
  `Wake address`, `API key`, `Photographers`, `Published-item work is booked as`, `Time tracking`, `Idle pause after`
  (suffix `minutes`); buttons `Test connection`, `Add photographer`, `Remove`, `Replace key`, `Remove key`; connection
  pill: `Not connected` (no key), `Connected`, `Key refused`, `Manager is not ready yet`, `Starting Manager…`,
  `Network error: <detail>`; off reasons on the page: `Manager refused the key`, `Manager does not know this
  photographer`, `This photographer is not in Photography in Manager`, `Manager refused the pause reason`, `Manager
  refused a request (logged)`; the switch's hint while it cannot be on: `Needs a key, a photographer and a pause
  reason`; address refusal: `Use an https address (http only for this Mac)`. Lists while Manager sleeps: `Manager is
  asleep · Test connection wakes it`.
- **Refusals from the settings commands** (core `InvalidValue` texts): `Idle pause after must be 1 to 120 minutes` ·
  `Use an https address (http only for this Mac)` · `Unknown photographer` · `Needs a key, a photographer and a pause
  reason` · lists without a key `Not connected` · lists asleep `Manager is asleep · Test connection wakes it` · Test
  connection's network detail `Manager did not answer` (and, after a failed wake, `Manager couldn't start`). Settings'
  status when the wake address was refused: `The wake address was refused (<status>)`.
- **Header**: picker label `Who's shooting?`; picker empty choice `Nobody`.
- **Indicator** (09D §6.4, §6.7; wake §3.4): `Tracking · <SKU>` · `Tracking · <SKU> · published` ·
  `Tracking resumed` (4 s, then the state) · `Tracking was stopped in Manager` + action `Continue` ·
  `Continued on another device` + action `Track here` · `Tracking · <SKU> · no Photography task` ·
  `Tracking · <SKU> · Manager can't tell which item` · `Time tracking unavailable` + action `Settings` (Off by a
  refusal, and a refused wake address) · `Time tracking offline` · `Manager is not ready yet` · `Starting Manager…
  time tracking starts when it is ready` with the phase below it: `Starting the database` · `Starting the server` ·
  `Starting Manager` · `Final checks` · `Starting…` · `Manager couldn't start` + action `Try again` (with
  `needs_operator`, the line `contact the Manager admin`) · `Manager is taking too long to start` · `Manager unavailable` · `Time tracking off` (Off for missing
  configuration or switched off; the indicator links to Settings → Manager). Idle or no tracked item: no text.
- **Search** (09D §5): group `In Manager`; `More in Manager: type more`; `Nothing in Manager`; `Manager unavailable`;
  folded row suffix `· in Manager`; while waking `Starting Manager…`.
- **Correction** (09D §8): menu item `Time on this item was wrong…`; dialog title `Time on this item was wrong?`; body
  `Manager will stop using the photography time it recorded for <SKU> and use the typical time instead. This can't be
  undone.`; buttons `Mark time as wrong`, `Cancel`; answers `Manager will use the typical time` · `Manager has no time
  for this item` · while waking `Starting Manager…` · failure `Manager unavailable`.
- **Held completions** (Settings → Manager; MC-MG12 §7): section `Completions waiting`; row `<SKU> · <reason>`;
  reasons `key_refused` → `Manager refused the key` · `invalid_request` → `Manager refused the request` ·
  `worker_unknown` → `Manager does not know this photographer` · `worker_not_allowed` → `This photographer is not in
  Photography in Manager` · `item_unclear` → `Manager can't tell which item` · `not_deployed` → `Manager is not ready
  yet`; footnote `Saving this page sends them again.` Health item code `work_completions_held` (Health's name `Manager
  completions`), detail `<n> completion(s) to Manager waiting · Settings → Manager`.

## 5. Contracts this plan adds (the book's MC-MG8…MC-MG16 stand; these only fill what the book leaves to planning)

### TK — Threads and ticks
1. Every part of `WorkService` advances only in `tick(now_ms, mono)` calls and in its input methods; no part sleeps or
   owns a timer. All waits (60 s heartbeat, retry delays, 15 minutes, outbox `next_at`, Stockholm's next start) are
   instants compared at tick time against `Clock::mono()` (rhythms, the 15 minutes, the 60 s takeover window) or
   `Clock::now_ms()` (outbox `next_at`, Stockholm hours, `observedAt`).
2. `WorkRuntime` runs **two lanes**, each a thread started only when `run_startup` (as conversations): the **activity
   lane** (tracker + wake + supplier waits + correction; tick every 250 ms) and the **outbox lane** (tick every 1 s).
   Two lanes so an outbox delivery's 15 s timeout never delays a `set` (09D §1: photography never waits). Calls are
   synchronous inside a lane; each lane has at most one call in flight. Tests call `tick` directly (`TestApp::tick`).
3. Input methods (`target(…)`, `input()`, `idle_now()`, `continue_here()`, `photographer(…)`, settings saves) only
   record inputs and recompute D; the lane's next tick sends. A command never waits on Manager (M-MG5).
4. `WorkRuntime` survives `App::build` rebuilds (it lives in `Lanes`); `instance_id = "psm-" + uuid v4`, made when the
   process opens (`kill_and_restart` / `restart_with_startup` in tests = a new instance; `bind` after a settings rebuild keeps it).

### AD — The adapter
1. **Addresses.** `checked_server(text)`: trimmed; scheme `https`, or `http` only when the host is `localhost`,
   `127.0.0.1` or `[::1]`; no path other than `/`, no query, no user info; stored without a trailing `/`. API calls go
   to `<server>/api/v1/<path>`; wake calls to `<wake_server>/system/wake` and `/system/status`. *Planning resolution
   (not an owner card):* 09D §4 says "https only"; the owner's own route for live writes is a local Manager (§14),
   which serves `http://127.0.0.1`. Loopback http keeps the key on this Mac; production stays https. Proposed fold-back
   to 09D §4 for the orchestrator.
2. **Headers.** Every API call: `X-API-KEY: <key>` (read through the redacting secrets, §4.2), `X-Beyo-Activity:
   user|background` per MC-MG16 (always explicit), `Accept: application/json`. Wake calls: no key, no
   `X-Beyo-Activity`. The key is attached only when the call's URL starts with the configured server address; the
   transport never follows a redirect (`Policy::none()`): a 3xx is `BadReply("redirect")`.
3. **Answers → core.** 200 with `{"ok": true, "data": …}` → the data. 401 → `Refused`. 404 whose body is
   `{"detail": "Not Found"}` (no `ok`) → `NotDeployed`. 404/409/422 with `{"ok": false, "error": "CODE: message"}` →
   `Rejected { status, refusal }`, the code being the text before the first `:` mapped: `WORKER_NOT_FOUND` →
   `WorkerUnknown`, `WORKER_NOT_PHOTOGRAPHER` → `WorkerNotAllowed`, `PAUSE_REASON_INVALID` → `ReasonInvalid`,
   `ITEM_NOT_FOUND` → `ItemUnknown`, `ITEM_REF_CONFLICT` and `ITEM_AMBIGUOUS` → `ItemUnclear`, `NO_PHOTOGRAPHY_TASK` →
   `NoTask`, `INSTANCE_SUPERSEDED` → `Superseded`, `PHOTOGRAPHY_REF_MISMATCH` → `RefMismatch`, `STEP_NOT_OPEN` →
   `StepNotOpen`, `NO_RECORDED_TIME` → `NoRecordedTime`, `INVALID_REQUEST` → `InvalidRequest`, any other →
   `Other(code)`. A 422 without the envelope (FastAPI's `{"detail": [...]}`, Manager
   `routers/http/validation_logging.py`) → `Rejected { 422, InvalidRequest }`. 502/503/504 (body not read), a
   connection error, or the 15 s timeout → `Asleep`. Any other 5xx → `Server(status)`. Anything else, or a 200 body
   that does not parse → `BadReply`.
4. **Bodies.** Activity: `instanceId`, `sequence`, `intent`, `takeOver`, `sessionRef` (the session id in decimal,
   e.g. `"42"`), `observedAt` (RFC 3339 UTC with milliseconds), `activity` (`null`, or `kind` `photography_task` with
   `item`; or `non_task` with `pauseReasonId`, `item` when known, `description` when unlinked). `ItemRef` keys are sent
   only when present (MC-MG14 §1). The serialised bytes of a request are built once and kept for its retries (MC-MG11
   §5).
5. **Wake service.** `POST /system/wake`, `GET /system/status`: 200 with `version` 1 → `WakeStatus` by `state`
   (`READY`, `STARTING` with `phase` and `retry_after_seconds`, `SLEEPING`, `FAILED` with `needs_operator`); a version
   other than 1, or an unknown `state` → `Unknown`; 429, 5xx, connection error or timeout → `WakeError::RateLimited`
   (all "wait 5 s and continue", wake §3.5); 403/404 → `WakeError::Refused(status)`; anything else → `Unavailable`.
6. **The fake** (`crates/testkit/src/fake_manager.rs`): implements `ManagerHttp`. Records every call as
   `FakeCall { method, host, path, query, activity_header: Option<String>, key_sent: bool, body: Option<Json> }`
   (never the key's value). Answers, per route, from a script queue first (`script(route, answers)`, each answer a
   status and a raw body, or `Hang` = a timeout, or `Refuse` = a connection error), else from a small **model**: the
   workers and reasons of §4.8; an activity per worker (`owner_instance_id`, `last_sequence`, `current`, `ended`)
   applying contract §6.2 and §6.6 with the observed quirks (a `takeOver` retry from a superseded instance is applied
   as a fresh takeover, probe P1; a heartbeat after a leave answers `ended` with `ended: null`, probe P3; a non-owner
   `set` without `takeOver` → 409 `INSTANCE_SUPERSEDED`, probe P4); items `PSMT-01…05` (article numbers
   `PSMA-01…05`, ids `itm_1…itm_5`) mirroring §14.1's five behaviours (status, complete, mark; made-up test values,
   the same names as the local seed); a search over them by prefix; image bytes on `https://img.test/…` when scripted. Wake routes answer only from the script (no
   model). Helpers: `calls()`, `calls_to(route)`, `set_current(worker, …)` (a change made "in Manager"), `end(worker,
   reason)`.

### ST — Storage rules
1. `work_items` rows are written only by the tracker (accepted task work, stored `work_ref`) and by the outbox and the
   correction (stored `work_ref`); never cleared except with the item's session (ST.3).
2. The shop-pictures fact is written only by `set_remote_record` with `first_read = true`, for an `origin = linked`
   item, when the images are not empty and the fact is NULL, in the same transaction (MC-MG10 (c)).
3. Deleting a session: §4.4's three rules. A detached row is still delivered; its 200 stores no `work_ref` (no item).

### WJ — The wake join (MC-MG15's mechanics)
1. `WakeFlow` is one value inside `WorkService` (one per app). A caller that got `Asleep` and may wake calls
   `join(Joiner)`; `Joiner { Set(seq), Heartbeat, Search(query), Test, Correction(session_id) }`. Joining starts the
   flow if none runs and none is barred (MC-MG15 §4).
2. Each tick: drop joiners no longer waiting (MC-MG15 §2); none left → the flow ends `nobody`. Otherwise follow the
   status machine (wake §3.5): `POST /system/wake` once at start; `GET /system/status` when `retry_after_s` has passed;
   `SLEEPING` → `POST /system/wake` again; `READY` → every joiner is re-sent with its same bytes, up to 3 times 3 s
   apart while it gets 502/503/504 (none of these starts a wake); `FAILED` → end `failed` (barred until Try again);
   `RateLimited` → next check in 5 s; `Refused` → end `refused` (settings error); `Unknown` → end `unknown`; 15 minutes
   of `mono` since the first wake → end `too_long`.
3. Any non-asleep answer to any Manager call of this app, and `READY`, also release the outbox's asleep wait (MC-MG12
   §6 (a)): `WorkService` keeps `last_awake_mono`, which the outbox lane reads.

4. **A `set` naming nothing never joins a flow** (it got `Asleep`, or it replaces a waiting `set`): a sleeping
   Manager has already stopped all time (its sweeper; 09D §6.5's reasoning for the launch). The applied activity
   becomes null and the request is done; with nobody else waiting the flow ends (09D §6.7 "the flow stops when nobody
   waits (session left …)").
5. **Replacement.** While a `set` waits in a flow, a change of D builds the new `set` at once (new sequence) and it
   waits in the old one's place (09D §6.7 "a newer `set` replaces an older waiting one"); MC-MG11 §3's coalescing
   applies to a `set` in flight or waiting for a retry.

### WR — The window's two reports (MC-MG8 §3, MC-MG9 §1 (a))
1. `useCaptureTarget` (`apps/desktop/src/App.tsx`) calls `workTargetReport(target)` on every change of its
   `sessionId` argument **that is not a follow** (the branch where `marked.target === target` reports nothing), before
   the activatable gate, so archived and shop-only items are reported; session 1 and `undefined` are reported as
   `null`. The first value after mount is reported too (launch, MC-MG8 §5).
2. `useWorkInput` (new, `apps/desktop/src/features/manager/useWorkInput.ts`, mounted once in `App.tsx`): one
   capture-phase listener each for `keydown`, `pointerdown`, `wheel` on `window`; calls `workInput()` at once, then at
   most once per 15 000 ms (leading edge).

## 6. Delegated choices decided once (each one sentence in a narrative's "Choices made for you")
- **D1** Loopback http allowed for the server and wake addresses (AD.1) so the local Manager can be used; production
  stays https.
- **D2** The local launcher's key is made once and kept in `~/.psm-local-manager/` (outside the repo), so the owner
  pastes it into Settings → Manager once; the launcher prints the file path, never the key.
- **D3** Continue and Track here are one backend command; the latch held decides which one it is.
- **D4** With no key the indicator shows `Time tracking off`, a link to Settings → Manager (M-MG5 "the indicator says
  why tracking is off"); idle or no session shows nothing.
- **D5** "Tracking resumed" shows for 4 s, then the current state.
- **D6** Every non-read phone request (every POST under `/api/phone/v1/`) counts as an activity signal; reads,
  previews and live-view frames never (MC-MG9 §1 (b) lists the actions; the other POSTs, e.g. focus or moving a
  photo, are a photographer at work too).
- **D7** The header photographer picker is a save of the Manager settings: it clears an Off latch and releases held
  rows, as a save of the page does.
- **D8** The shop's search stays on the commerce port; the item supplier has one adapter (Manager). Moving the shop
  behind the supplier would touch the shop search's tested behaviour for no gain now.
- **D9** "Only if cheap" (09D §11): the Health row ships (MG7); the item status line and the category mapping table do
  not.
- **D10** Correction answers other than `marked`/`already_marked`/`NO_RECORDED_TIME`/`NO_PHOTOGRAPHY_TASK` show
  `Manager unavailable` and are logged.
- **D11** A search that waited for a wake answers through `work_search_ready`; the box shows `Starting Manager…` in the
  group meanwhile.
- **D12** Two lanes (activity, outbox) so a slow outbox call never delays a `set` (TK.2).

## 7. Tracker and milestones
Each plan file's **Tracker** line is that milestone's row (sessions change only that line). Current: all nine
`NOT_STARTED` (2026-12-11). Counts derived from the plan files (`grep -cE '^\| MG[0-9]+·C[0-9]+\([a-z]\)'` for rows;
distinct `MG…·C<n>` for criteria), 2026-12-11:
| Id | Builds | Units | Criteria | Rows | Implementer | Difficulty | depends_on | Useful on its own |
|---|---|---|---|---|---|---|---|---|
| `MG1_connection` | ports, adapter, fake, settings + key, Settings commands, local launcher | 4 | 18 | 48 | default | normal | — | the local Manager starts; the backend talks to it (no screen yet) |
| `MG2_settings_page` | Settings → Manager, kit status pill + secret field, "Who's shooting?" | 3 | 10 | 24 | fable | normal | MG1 | connect, test, pick photographers and the reason |
| `MG3_activity_tracker` | tracked session, idle, published?, the sender, answers, latches, launch/quit, window reports | 4 | 25 | 68 | default | high | MG2 | Manager books the photographer's time (asleep = retry) |
| `MG4_wake_flow` | one shared wake flow, joiners, Try again, no night knocking | 2 | 13 | 30 | default | high | MG3 | a sleeping Manager is woken |
| `MG5_time_indicator` | the header indicator, every state and phase, Continue / Track here / Try again | 2 | 8 | 20 | fable | normal | MG4 | the photographer sees the tracking state |
| `MG6_manager_search` | supplier search with wake, fold, pick, images in memory, correction backend | 3 | 14 | 36 | default | normal | MG5 | no screen change |
| `MG7_completion_outbox` | the row in the publish commit, the sender, status read and mark, Stockholm hours, held rows | 3 | 20 | 48 | default | high | MG6 | Manager hears of every publish |
| `MG8_search_and_correction_screens` | "In Manager" group, pick, correction dialog, held rows | 2 | 9 | 23 | fable | normal | MG7 | find pieces in Manager; correct a wrong time |
| `MG9_live_check` | the scripted run against the local Manager and its readback | 1 | 6 | 15 | default | normal | MG8 | the end-to-end evidence |
| **Total** | | **24** | **123** | **312** | | | | |

## 8. Environment (verified on this Mac, 2026-12-11, this worktree, HEAD `78c47a0a`)
| What | Command (repo root unless stated) | Measured |
|---|---|---|
| Manager's local Postgres and Redis | `docker ps` | `app-postgres-1` healthy on `0.0.0.0:5433`, `app-redis-1` healthy on `0.0.0.0:6380` |
| Manager's Python | `~/Desktop/Developer/BeyoApps_2025/ManagerBeyo-app/backend/app/.venv/bin/python` | present; Manager's `app/.env` points at `localhost:5433` / `localhost:6380` |
| Manager's simulator, once | `cd ~/Desktop/Developer/BeyoApps_2025/ManagerBeyo-app/backend/app && .venv/bin/python -m scripts.session_manager_simulator --only canonical_flow` | **12 passed, 0 failed**, ≈ 5 s; server on `http://127.0.0.1:<free port>/api/v1`; its database dropped afterwards; Manager's `git status --short` empty (HEAD `944cb02c`) |
| The simulator's reusable parts (read, not run separately) | `scripts/session_manager_simulator.py` | `SIM_DB` (module global, read at call time), `_configure_environment()` (refuses a non-localhost `DATABASE_URL`; sets its own DB, key, Redis prefix, `SLEEP_MODE_ENABLED=false`), `_recreate_database`, `_drop_database`, `_migrate`, `Processes`, `_seed` (the pattern for our seed), `_step_states`, `_task_state`, `_open_declaration`, `_working_records`, `_last_heartbeat`; workers `beyo_manager.workers.{recurring_scheduler_runner, task_router_process, tasks_worker}` started with `-m`; importable without editing Manager (the inventory's probe script imported it) |
| Local launcher (MG1·U4) | `tools/manager_local/run.sh up` / `read` / `sleep` / `key` | — (built in MG1) |
| Rust | not run by planning | the suite's measured values in `master_plan_illustrator.md` §8 stand (one stem ≈ 13 s incl. build; full suite ≈ 9 min warm); one cargo at a time (flow §4A) |
| Behaviour tests, one stem | `cargo test -p psm-testkit --test suite -- manager::mg3_sender::` | per §4.8 |
| Bindings | `cd apps/desktop && npm run build && cd ../.. && cargo test -p psm-desktop export_bindings` | regenerates `apps/desktop/src/services/bindings.ts` |
| UI tests | `cd apps/desktop && npx vitest run src/features/manager src/components/settings-kit src/lib/query` | — |
| Dev app on scratch data (try-outs) | `cd apps/desktop && PSM_DATA_DIR=$HOME/psm-manager-dev npm run tauri -- dev` | — (the Keychain is shared with the installed app; §3 Security) |
Closing gate of every backend milestone (MG1, MG3, MG4, MG6, MG7, MG9), once, one command after the other, never in
the background, never piped into `head`: `cd apps/desktop && npm run build` · `cargo test --workspace` ·
`cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` · `cd apps/desktop && npm run
typecheck` · `npm test`. Of the screen milestones (MG2, MG5, MG8): `cd apps/desktop && npm run build` · `npm run
typecheck` · `npm test` · and `cargo test -p psm-desktop --lib` if a Rust file changed. If reality disagrees with this
table, the session updates it.

## 9. Sequencing
`MG1_connection` → `MG2_settings_page` → `MG3_activity_tracker` → `MG4_wake_flow` → `MG5_time_indicator` →
`MG6_manager_search` → `MG7_completion_outbox` → `MG8_search_and_correction_screens` → `MG9_live_check`, strictly.
MG1 needs a green baseline on this branch. A run that stops: after MG1, the local Manager starts and the backend can
reach it (no screen change; tracking cannot be switched on without a page); after MG2, Settings → Manager connects and
lists photographers and reasons, the header names who's shooting; after MG3, Manager books time for what is on screen
(a sleeping Manager is retried, not woken); after MG4, a sleeping Manager is woken; after MG5, the header shows the
state; after MG6, nothing new on screen; after MG7, every publish tells Manager; after MG8, Manager's pieces are found
and picked in New session, and a wrong time can be corrected; after MG9, the end-to-end evidence. Manager off (no key,
refused, not deployed, no network) never changes the app's other behaviour at any stop (M-MG5; each backend milestone
has a row for it).

**Contract resolution** (where each contract is carried out; every MC-MG and M-MG has a home):
| Contract / measure | Milestone · unit |
|---|---|
| MC-MG1, MC-MG2, MC-MG3, MC-MG11 | MG3·U2–U3 (sender, answers), U4 (quit); asleep MG4 |
| MC-MG4, MC-MG12 | MG7·U1–U3 |
| MC-MG5, MC-MG10 | MG3·U1 |
| MC-MG6, MC-MG14 | MG1·U1 (`item_ref`), MG6·U1–U2 |
| MC-MG7, MC-MG15 | MG4·U1–U2; search joiner MG6·U1; correction joiner MG6·U3; outbox never MG7·U3 |
| MC-MG8, MC-MG9 | MG3·U1, U4 (window reports, lock/sleep) |
| MC-MG13 | MG3·U3 (accepted task work, stored ref), MG7·U2 (status read, mark), MG6·U3 (correction) |
| MC-MG16 | MG1·U2 (headers, key, timeout, redirects), each call's milestone (its header row) |
| M-MG1 | MG3·U2 (scripted day on the fake), MG9 (live) |
| M-MG2 | MG7·U1–U2, MG9 (live probe) |
| M-MG3 | MG3·U2 |
| M-MG4 | MG3·U3, MG5 (states), MG9 (live) |
| M-MG5 | MG3·U4 (no key / 401 / 404 / no network: capture, search, publish unchanged), MG6·U1, MG7·U1 |
| M-MG6 | MG6·U1–U2, MG8·U1 |
| M-MG7 | MG4·U1–U2 (wake §5's 13 rows: 12 there; row 3's search half MG6·C3(b); the outbox row MG7·C13(b)) |
| M-MG8 | MG3·U1 |
| M-MG9 | MG3·U1 |
| M-MG10 | MG3·U2–U4 |
| M-MG11 | MG7·U1–U3, MG3·U3 |
| M-MG12 | MG1·U1–U2, MG6·U1–U2 |

## 10. Log
- v1 2026-12-11 — planned from 09D (RATIFIED, inventory E32–E33). Nine milestones; launcher moved into MG1; tracker and
  wake split; loopback http (AD.1) proposed as a fold-back to 09D §4.

## 11. The phone's Manager search (owner 2026-12-11, 09D §5, E35) — MG6·U4, MG8·U3
Names (exact; new):
- `GET /api/phone/v1/items/search/manager?q=` → `{ state: "hits"|"waking"|"unavailable"|"off", items: PhoneSupplierHit[],
  truncated, phase }`; `PhoneSupplierHit = { kind: "manager", supplier_id, sku, barcode, category, upholstery: {name, code}|null,
  proposed_type, folded: null | {kind: "item", item_id} | {kind: "shop", external_id} }`. It calls the same
  `WorkService` search as `items_search_supplier` (header `user`, joins a wake) and the same `fold` against the phone's
  own Mac and shop answers for that query (`session_actions::search_items` / `search_shop`); never a URL.
- `GET /api/phone/v1/items/search/manager/image?q=&supplier_id=&which=preview|swatch` → `{ data_url: string|null }`
  (`items_supplier_image`'s bytes, from memory).
- `StartFrom::Supplier { supplier_id, folded, sku, title, item_type, barcode }` (serde `kind: "supplier"`) in
  `session_actions::start`: runs the MG6·U2 pick (`item_pick_supplier`'s service) and then `start`'s usual session
  step; a pick refusal answers as `start` refuses today (05B texts, `sku_collision` / `sku_in_shop`).
- Phone `api.ts`: `searchManager(token, q, signal)`, `managerImage(token, q, supplier_id, which)`; `StartFrom` gains
  `{ kind: 'supplier', … }`; `ItemHit`-like rows rendered by `apps/desktop/src/phone/components/ManagerGroup.tsx` (new)
  inside `SessionsScreen.tsx`'s start list.
- Waking on the phone: the route answers `waking` with `phase`; the phone asks the same route again every 3 s while the
  box still holds that text and the answer is `waking` (a call to this Mac only: a waiting search joins the one wake
  flow and sends nothing to Manager, MC-MG15); a phone search counts as "still waiting" (MC-MG15 §2) while it was
  asked within the last 10 s.
- Texts: as §4.9's Mac group (`In Manager`, `More in Manager: type more`, `Nothing in Manager`, `Manager unavailable`,
  `Starting Manager…`, `· in Manager`).


## 12. Corrections MGC1–MGC4 (owner 2026-12-12; 09D E36–E37, §15 entries 10–11, card MG3-1 (b))
Planned 2026-12-12 from `docs/implementation/corrections_manager.md` (MGC1–MGC4) and 09D (RATIFIED; E36, E37 and the
owner's dot amendment, commit `5783af27`). §1–§11 stand; this section only adds. Ids are listed in
`docs/implementation/phases_manager_corrections.txt`.

### 12.1 Process (flow §10; §3 applies)
- Two milestones, one runner phase each, strictly sequential; units of at most 8 criteria; a `CHECKPOINT (not
  approved):` commit per unit; one review, one fix budget and one narrative each.
- **Order (D13):** the screen milestone first, the backend second. The hit shape can shrink only once no screen reads
  `upholstery` or `has_swatch`; the other order would make the backend session edit screens. The owner also started
  the track with the header (MGC4).
- `MGCa_header_avatar_and_cards`: `implementer: fable`, `difficulty: normal`. Look: minimal and modern, kit parts only,
  no Claude Design.
- `MGCb_relaunch_and_hit_shape`: the runner's default implementer, `difficulty: high` (MGC2 must never take over
  another Mac's or an older launch's activity).
- Closing gates as §8: MGCa is a screen milestone, MGCb a backend milestone.

| Id | Builds | Units | Criteria | Rows | Implementer | Difficulty | depends_on | Useful on its own |
|---|---|---|---|---|---|---|---|---|
| `MGCa_header_avatar_and_cards` | kit `Avatar` (with its dot) and `Menu` additions; the header avatar and its panel; Manager's hits on the shop's card (Mac, phone); the switch's note | 3 | 12 | 51 | fable | normal | `MG9_live_check` | a quiet header; one kind of card in the search; the switch says what is missing |
| `MGCb_relaunch_and_hit_shape` | the launch keeps its instance and takes back only its own leftover; the hit shape without upholstery or swatch; the single photographer | 2 | 8 | 25 | default | high | `MGCa_header_avatar_and_cards` | no lost minutes after a crash; one photographer needs no choice |
| **Total** | | **5** | **20** | **76** | | | | |

Counts derived from the plan files (`grep -cE '^\| MGC[ab]·C[0-9]+\([a-z]\)'` for rows; distinct `MGC…·C<n>` for
criteria), 2026-12-12.

### 12.2 Names (registry; exact; new unless marked)
Window (`apps/desktop/src/`):
- `components/settings-kit/Avatar.tsx`: `Avatar({ name: string | null; dot?: boolean })`; classes `sk-avatar`,
  `sk-avatar-dot`; exported from `components/settings-kit/index.ts`.
- `components/settings-kit/Menu.tsx` (edited): `MenuProps.header?: ReactNode`; `MenuItem.checked?: boolean`,
  `MenuItem.heading?: string`, `MenuItem.separatorBefore?: boolean`; class `sk-menu-header` (KT-A).
- `features/manager/ManagerAvatar.tsx`, `features/manager/useTrackerView.ts`; `needsAttention(state, held)` and
  `switchNote(settings)` in `features/manager/texts.ts`.
- `features/sessions/ResultCard.tsx`: `ResultCard({ value, onSelect, disabled, busy, thumb, title, line })`,
  `resultLine({ sku, type, where, barcode, typed, folded })`; `features/sessions/ResultThumb.tsx` (edited) exports
  `Thumb({ src, letter })`.
- `phone/components/ItemRow.tsx`: `ItemRow({ sku, title, meta, inManager, picture?, disabled?, testId?, onTap })`
  (moved out of `SessionsScreen.tsx`).
- Removed: `features/manager/PhotographerPicker.tsx`, `features/manager/TimeIndicator.tsx`; phone `ManagerHit.upholstery`;
  `managerImage`'s `'swatch'`.

Core, storage, integrations, desktop:
- Table `work_instance (id INTEGER PRIMARY KEY CHECK (id = 1), instance_id TEXT NOT NULL, launched_at INTEGER NOT
  NULL)`, created in `ensure_work_tables` (`crates/infra/src/sqlite/ensure.rs`).
- `Store::swap_work_instance(&self, instance_id: &str, at: i64) -> Result<Option<String>>` (`crates/core/src/ports/
  store.rs`; body in `crates/infra/src/sqlite/store.rs`).
- `mechanisms::work::launch_take_over(state: &ActivityState, previous: Option<&str>) -> bool`;
  `mechanisms::work::shooting(settings: &WorkSettings) -> Option<String>` (`crates/core/src/mechanisms/work.rs`).
- Removed: `domain::work::Upholstery`, `SupplierHit.upholstery`; `services::work::UpholsteryView`,
  `SupplierHitView.upholstery`, `SupplierHitView.has_swatch`, `ImageKind::Swatch`; desktop `SupplierUpholsteryDto`,
  `SupplierHitDto.upholstery`, `SupplierHitDto.has_swatch`, `SupplierImageDto::Swatch`; the phone hit's `upholstery`
  and `which=swatch` (§11's shapes are superseded by HS below).
- Testkit: `TestApp::with_shared_manager(fake: Arc<FakeManager>)` (`crates/testkit/src/test_app.rs`).

Log lines (§4.7's rules: never a key, never a body): `work.launch own_leftover=<true|false>`;
`work.launch previous=unreadable`.

Test stems: `crates/testkit/tests/suite/manager/{mgcb_relaunch.rs, mgcb_shape.rs}`; window
`components/settings-kit/__tests__/mgca_kit.test.tsx`, `features/manager/__tests__/{mgca_avatar, mgca_cards,
mgca_switch_note}.test.tsx`, `phone/__tests__/mgca_phone_cards.test.tsx`. Fixtures: §4.8's (`wrk-a` /
`photographer-a`, `wrk-b` / `photographer-b`, `rsn-photos`); instance ids `psm-another`, `psm-old` for the other Mac.

Texts (exact; §4.9's stay unless replaced here):
- Avatar trigger's accessible name: `Who's shooting: <username>`; nobody chosen: `Who's shooting?`; with the dot,
  ` · Time tracking needs attention` appended.
- Panel: label `Who's shooting?` (§4.9 `picker`), `Nobody` (§4.9), `Manager settings`; held line `1 completion waiting`
  / `<n> completions waiting`; state words, tones and action labels: §4.9 / `stateView` unchanged.
- Cards: `in Manager` (Mac `SEARCH.where`; phone `TEXT.managerWhere`).
- Switch note: `Needs ` + the missing of `a key`, `a photographer`, `a pause reason` (one: `X`; two: `X and Y`; three:
  `X, Y and Z`); `Choose who's shooting in the header`; the two joined by ` · `.
- Removed from use: the header's `Who's shooting?` button text and the header pill; `TEXTS.switchNeeds` as a fixed
  sentence (its three-part value is now one case of the note).

### 12.3 Contracts (plans implement them verbatim)
- **KT-A — kit additions.** `Avatar`: a round `span.sk-avatar`, `aria-hidden`; text = the first grapheme of the trimmed
  name, upper-cased; an empty or missing name shows an inline person-mark `svg`; `dot` adds one `span.sk-avatar-dot`.
  `Menu`: `header` renders a non-item block before the first item (never focused by the arrow keys); `checked` makes
  the item a checkbox item (`menuitemcheckbox`, `aria-checked`); `heading` puts a label before the item (after a
  separator unless it is the first entry); `separatorBefore` puts a separator before it. Existing callers render
  exactly as before. Kit classes and tokens only; no inline style; no new colour.
- **AV — the avatar and its panel (09D §6.4, E37).** One `ManagerAvatar` per header, the last element of the header's
  action area (Sessions page after `New session`; a session after the ⋯ menu; Unassigned after `Assign product`, D17);
  nothing else in the header changes. Shown iff a key is stored. Panel, in order: the header block (the state's kit
  `StatusPill` with `stateView`'s words, tone and detail, no button; then the held line when completions wait; no block
  when idle and none wait); the state's action as the first item (`Continue` / `Track here` → `workContinue`; `Try
  again` → `workWakeRetry`; D19); `Who's shooting?` over the listed photographers, the current one checked, then
  `Nobody` when two or more are listed (D18); `Manager settings` → `openSettingsSection('manager')` (D16). Picking: as
  MG2's picker (D7). The 4 s resumed rule (D5) in `useTrackerView`, one effect owning its timer. The window never
  computes time.
- **DOT — the dot (09D §6.4 as amended 2026-12-12).** `needsAttention` is true exactly when: the state is `off` with a
  `note` other than `null`, `disabled`, `not_configured` (Manager refused: `key_refused`, `worker_refused`,
  `reason_refused`, `invalid_request`); or `wake_refused`; or `offline`, `wake_failed`, `wake_too_long`, `unavailable`
  (Manager unreachable, the wake failed or gave up); or at least one completion is held. Never for off by choice,
  `waking`, `idle`, `superseded`; and (D24) not for `tracking` (any note), `resumed`, `stopped_in_manager`,
  `not_ready`.
- **SC — the same card (09D §5, E36).** Mac: every result row of the New session search, Manager's included, is a
  `ResultCard`; a Manager hit's title is `sku ?? barcode` (D20), its line `resultLine` with `where` = `in Manager`
  (shop rows keep `in the shop` / `local item`, byte-identical), its picture Manager's preview (else the first letter
  of the proposed type, else of the title). Phone: Manager's rows are `ItemRow`s with `sku` = title = `sku ?? barcode`,
  `meta` = `in Manager`, `picture` = the preview cover. No category, upholstery or swatch on either.
- **SN — the switch's note (09D §4, E37).** `switchNote(settings)` = the `Needs …` part over what is missing (key
  stored; at least one photographer listed; a pause reason) and `Choose who's shooting in the header` when at least one
  photographer is listed and `current` is null; joined by ` · `; `null` when the switch may turn on. It is shown beside
  the switch and is the switch's `title`.
- **TK-L — the launch takes back only its own leftover (09D §6.5, E36; card MG3-1 (b)).** First thing in `launch()`:
  `previous = swap_work_instance(this instance, now)` (an error: logged, `previous = None`). After an `Ok` launch `GET`:
  `takeOver = launch_take_over(&state, previous)` = `state.current` is some and `previous` is some, non-empty and equal
  to `state.owner_instance_id`. The launch `set` still names §6.1's state (normally nothing, R-MG2) and still never
  wakes Manager; a failed `GET` still sends nothing. "Previous" means the id recorded by the last launch
  reconciliation on this Mac's database (D14); it lives in the database, not `settings.json` (D15). No other
  `takeOver` cause changes (MC-MG11 §4).
- **HS — the hit shape (09D §5, E36: upholstery is neither shown nor stored).** A hit carries `supplier_id`, `sku`,
  `barcode`, `category`, `has_preview`, `proposed_type` (the phone's adds `kind` and `folded`, no `has_preview`); the
  only image is the preview (`which=preview`); the wire tolerates Manager's `upholstery` and ignores it (D23).
- **SP — the single photographer (09D §4, E37).** `shooting(settings)` = `current` when listed; else the only listed
  photographer when exactly one is listed; else none. `WorkService::config()` applies it (every reader, the tracker and
  the frozen worker included) and `save_with` applies it after the patch, before the switch's precondition, so it is
  stored.

### 12.4 Delegated choices (each one sentence in a narrative's "Choices made for you")
- **D13** The screen milestone comes before the backend one, so the window stops reading upholstery before the backend
  stops sending it.
- **D14** "This Mac's previous instance" is the instance whose launch reconciliation ran last on this database; a launch
  that never ran (tracking off all along) sent nothing and so records nothing.
- **D15** The previous instance id is kept in the app's database (`work_instance`), written in one transaction before
  this launch's first request; an unreadable value means no take-over.
- **D16** The panel's `Manager settings` item replaces the old pill's `Settings` button and `Time tracking off` link.
- **D17** In the Unassigned session, which has no ⋯ menu, the avatar sits after `Assign product`, still right-most.
- **D18** `Nobody` is offered only when two or more photographers are listed; with none, the panel has no photographer
  section.
- **D19** The state's action (Continue, Track here, Try again) is the panel's first menu item, so the keyboard reaches
  it like any other item.
- **D20** A Manager hit's card is titled by its SKU (else its article number), the name the item gets when picked.
- **D21** Held completions show as a count in the panel; their list stays in Settings → Manager.
- **D22** The avatar's trigger has no button frame; how the kit's `Menu` shows a bare trigger is the kit's generic
  choice.
- **D23** The hit keeps `category` (the proposed type comes from it); only upholstery and the swatch go, and the fake
  Manager keeps sending Manager's real shape.
- **D24** The dot follows the book's list; states it names neither way (stopped in Manager, not ready yet, a tracking
  note) get no dot because they are not tracking failures and the panel names them.

### 12.5 Declared re-derivations (old → new; each plan lists them)
- MGCa: `mg2_picker.test.tsx`, `mg5_header.test.tsx`, `mg5_indicator.test.tsx` deleted with the components they test;
  their outcomes move to MGCa·C3–C9. `mg8_search_group.test.tsx` and `mg8_phone_manager.test.tsx`: Manager row texts
  and images per SC (swatch gone; `mg8_c13b` keeps its DOM half).
- MGCb: `mg3_c19a` launch `takeOver` `false` → `true` (the own-leftover case); `mg1_c11b` slot `current` `null` →
  `"wrk-a"`; `mg6_*` hit expectations without `upholstery`/`has_swatch`; `mg6_c10d` deleted; the window's typed hit
  fixtures (type-only).

### 12.6 Sequencing and contract resolution
`MG9_live_check` (APPROVED) → `MGCa_header_avatar_and_cards` → `MGCb_relaunch_and_hit_shape`, strictly. A run that
stops after MGCa leaves a working app: the quiet header and the same cards, the backend still sending (and the window
ignoring) upholstery, a crash relaunch still latched as before, a single photographer still to be picked once.
| Correction / contract | Milestone · unit |
|---|---|
| MGC1 (E36) — SC | MGCa·U3 (C10, C11) |
| MGC1 (E36) — HS | MGCb·U2 (C6, C7) |
| MGC2 (E36, card MG3-1 (b)) — TK-L | MGCb·U1 (C1–C4 on the fake; C5 live) |
| MGC3 (E37) — SN | MGCa·U3 (C12) |
| MGC3 (E37) — SP | MGCb·U2 (C8) |
| MGC4 (E37) — KT-A | MGCa·U1 (C1, C2) |
| MGC4 (E37) — AV, DOT | MGCa·U2 (C3–C9) |

### 12.7 Fold-back notes (for the orchestrator; planning edits no book text)
- 09D MC-MG3, MC-MG11 §4 and M-MG3 still say the launch `set` never carries `takeOver: true`; §6.5 (E36) now makes one
  exception (this Mac's own previous instance). Proposed: each cites §6.5's crash-relaunch exception.
- §11 above lists the phone hit with `upholstery` and `which=preview|swatch`; HS supersedes both from MGCb on.
- §6 D4 (the indicator's `Time tracking off` link) is carried by the panel's words and its `Manager settings` item (D16).

### 12.8 Log
- v2 2026-12-12 — corrections MGC1–MGC4 planned: two milestones (MGCa screens, Fable; MGCb backend, high), 5 units,
  20 criteria, 76 rows; 0 owner cards.

## 13. Correction MGC5 — the house SKU (owner 2026-12-14; 05B MC-22 amended, 09D §5, §15 entry 13, E38)
Planned 2026-12-14 from `docs/implementation/corrections_manager.md` row MGC5, book `05B` §"MC-22 amended — the house
SKU" and `09D` §5 (RATIFIED; E38, commit `d8271ba6`). Branch `feature/manager-sku`, worktree
`~/Desktop/Developer/Photo-Session-Manager-sku` (from `origin/main` `8830853b`). §1–§12 stand; this section only adds.
Ids are listed in `docs/implementation/phases_manager_corrections.txt`. Planning prompt:
`docs/implementation/prompts/reviewer/manager_sku_plan_r1.md`.

### 13.1 Process (flow §10; §3 and §12.1 apply)
- Two milestones, one runner phase each, strictly sequential; units of at most 8 criteria; a `CHECKPOINT (not
  approved):` commit per unit; one review, one fix budget and one narrative each. No projection (`projection: no`).
- **Order:** the backend first (`MGCc_house_sku`: the rule, the probe, the command and the route, so the screens have
  something to call), then the screens (`MGCd_sku_box_follows_type`, `implementer: fable`). MGCc keeps every window
  call site compiling (`nextSku(itemType = '')`), so the app between the two behaves as today.
- `MGCc_house_sku`: the runner's default implementer, `difficulty: normal` (pure rules with enumerated rows; the one
  silent-failure risk, the probe joining a wake, is pinned by C9). `MGCd_sku_box_follows_type`: `implementer: fable`
  (owner, this correction's prompt), `difficulty: normal`. No Claude Design: the existing SKU box and sheet styles.
- Closing gates as §8: MGCc is a backend milestone, MGCd a screen milestone. MGCc's live row (C11) runs through
  `tools/manager_local/run.sh live`; if the implementer's sandbox cannot start the local Manager, the orchestrator
  runs it before review (as MG9, MGCb).

| Id | Builds | Units | Criteria | Rows | Implementer | Difficulty | depends_on | Useful on its own |
|---|---|---|---|---|---|---|---|---|
| `MGCc_house_sku` | the 27-row house prefix table, day code and number rule in core; the proposal over this Mac's items, the shop and Manager (`sku=` lookup, never waking); `items_next_sku(item_type)`, `GET /items/sku`; bindings; live row | 2 | 11 | 42 | default | normal | `MGCb_relaunch_and_hit_shape` | the proposal exists behind the command and the phone route (screens unchanged) |
| `MGCd_sku_box_follows_type` | the Mac's SKU box follows the type; the phone's editable, required SKU box that follows the type; "New item" and Manager hits always startable on the phone | 2 | 8 | 30 | fable | normal | `MGCc_house_sku` | MGC5 complete: Manager hits start on the phone; new SKUs as Manager makes them |
| **Total** | | **4** | **19** | **72** | | | | |

Counts derived from the plan files (`grep -cE '^\| MGC[cd]·C[0-9]+\([a-z]\)'` for rows; distinct `MGC…·C<n>` for
criteria), 2026-12-14.

### 13.2 Names (registry; exact; new unless marked)
Core (`crates/core/`; no Manager word, id or contract code: H7):
- `src/mechanisms/house_sku.rs` (`pub mod house_sku;` in `mechanisms/mod.rs`): `pub const HOUSE_SKU_PREFIXES: [(&str,
  &str); 27]` (item type, prefix; 05B's order); `pub const CANDIDATES: u64 = 50`; `pub fn house_prefix(item_type: &str)
  -> Option<&'static str>`; `pub fn day_code(day: chrono::NaiveDate) -> String`; `pub fn house_number(sku: &str,
  prefix: &str, day: &str) -> Option<u64>`; `pub fn house_sku(prefix: &str, n: u64, day: &str) -> String`.
- `ItemsService::propose_sku(&self, item_type: &str, sku_prefix: Option<&str>, supplier: &dyn Fn(&str) ->
  Option<bool>) -> Result<Option<String>>` (`src/services/items.rs`). `ItemsService::next_sku` unchanged (the fallback).
- `ItemSupplier::find_sku(&self, sku: &str) -> std::result::Result<bool, WorkError>` (`src/ports/work.rs`); implemented
  by `AwakeWatch` (`src/services/work/wake.rs`).
- `WorkService::holds_sku(&self, sku: &str) -> Option<bool>` (`src/services/work/supplier.rs`): `Some(true)` held,
  `Some(false)` free, `None` skip this source.

Integrations, desktop, window:
- `ManagerAdapter::find_sku` (`crates/integrations/src/work/manager/mod.rs`).
- `session_actions::next_sku(h: &AppHandles, item_type: &str) -> Result<Option<String>>` (signature changed).
- Phone route `GET /api/phone/v1/items/sku?item_type=<type>` → `{ "sku": string | null }`, handler `items_sku`
  (`crates/integrations/src/phone/routes.rs`); `GET /api/phone/v1/items/new` unchanged (its `sku` is the no-type
  proposal).
- Command `items_next_sku(item_type: String) -> Option<String>` (`apps/desktop/src-tauri/src/commands/items.rs`); TS
  `nextSku(itemType = ''): Promise<string | null>` (`apps/desktop/src/services/items.ts`; ON_DEMAND as before).
- Phone: `proposeSku(token: string, itemType: string, signal?: AbortSignal)` (`apps/desktop/src/phone/api.ts`;
  `PHONE_CLASSES` ON_DEMAND); `SKU_FOLLOW_MS = 250` (`phone/components/NewItemSheet.tsx`); `NewItemSheet` props `sku:
  string | null`, `follows: boolean`, `propose: (itemType: string) => Promise<string | null>`, `onStart(item_type:
  string, sku: string)`; `NO_FACTS = { sku: null, types: [], types_failed: true }` (`SessionsScreen.tsx`); removed:
  `ManagerGroup`'s `canStart` prop, `SessionsScreen`'s `skuOf`.
- Texts (exact): phone `TEXT.skuPlaceholder = 'Required'` (the Mac's placeholder); the phone's heading without a
  proposal is `TEXT.newItem` (`New item`), with one `newItemHeading(sku)` (`New item · <SKU>`, unchanged). No new Mac
  text; the refusals at create are 05B's, unchanged.
- Log lines: none new (the probe logs as every call: `work.call session-manager/items/search kind=user status=…`; the
  query is never logged, §4.7).
- Test stems: `crates/testkit/tests/suite/manager/{mgcc_house_sku.rs, mgcc_probe.rs}`; unit tests in
  `crates/core/src/mechanisms/house_sku.rs`; `crates/testkit/examples/manager_live.rs` row `MGCc·C11(a)`; window
  `features/sessions/__tests__/mgcd_sku_box.test.tsx`, `phone/__tests__/mgcd_phone_sku.test.tsx`. Fixture constants
  `DAY_MS = 1_797_249_600_000` (2026-12-14T12:00:00Z, `141226`), `NEXT_DAY_MS = 1_797_336_000_000` (`151226`).

### 13.3 Contracts (plans implement them verbatim)
- **HS-1 — the table (05B House SKU 1).** `HOUSE_SKU_PREFIXES` holds exactly 05B's 27 pairs. `house_prefix(t)`: the
  first pair whose type equals `t.trim()` under `to_lowercase()` on both sides; else `None`.
- **HS-2 — day and number (05B House SKU 2–3).** `day_code(d)` = `d.format("%d%m%y")`. `house_sku(p, n, day)` =
  `format!("{p}{n}-{day}")`. `house_number(sku, p, day)`: `s = sku.trim()`; the first `p.len()` bytes of `s` equal `p`
  ignoring ASCII case (and are a char boundary); the rest ends with `day`; strip `day`, then at most one trailing `-`;
  what is left is non-empty, ASCII digits only, and parses as `u64` → `Some(n)`; anything else → `None`.
- **HS-3 — the proposal (05B House SKU 1–5).** `propose_sku(type, sku_prefix, supplier)`:
  1. no house prefix → `self.next_sku(sku_prefix)` (today's rule, unchanged; D31);
  2. `day` = `day_code` of the local date of `clock.now_ms()` (`chrono::DateTime::from_timestamp_millis(ms)` with
     `chrono::Local`; D32);
  3. `largest` = the maximum `house_number` over the items read, in one transaction, by `tx.items_by_sku_range(v + "0",
     v + ":")` for every ASCII-letter-case variant `v` of the prefix (≤ 8 for the table; no new SQL; D33), else 0;
     `N = largest + 1` (`checked_add`; overflow → `InvalidValue("SKU sequence exhausted")` as `next_sku`);
  4. for `k` in `0..CANDIDATES`: `c = house_sku(prefix, N + k, day)`; if the shop is configured and still asked:
     `item_search(c)` non-empty → held, next `k`; an error → the shop is not asked again (this proposal). If the shop
     does not hold `c` and Manager is still asked: `supplier(c)` = `Some(true)` → held, next `k`; `None` → Manager is
     not asked again. Otherwise `c` is the proposal (D27);
  5. all `CANDIDATES` held → `house_sku(prefix, N, day)` (D30). The proposal never fails because of the shop or Manager.
- **HS-4 — Manager's lookup (contract §5.1).** `ManagerAdapter::find_sku(sku)`: `t = sku.trim()`; outside 3…128
  characters → `Ok(false)` with no call; else one `GET <server>/api/v1/session-manager/items/search?sku=<t>` (only that
  parameter, `wire::query`), `X-Beyo-Activity: user`, the key, the 15 s timeout (the adapter's `call`); the page parsed
  by `wire::search`; `Ok(true)` iff a hit's `sku`, trimmed, equals `t` under `to_lowercase()`. Errors are the adapter's
  (AD.3). `AwakeWatch::find_sku` = `self.seen(self.supplier.find_sku(sku))` (WJ.3: a non-asleep answer still releases
  the outbox's wait).
- **HS-5 — the probe never waits (05B House SKU 4; 09D §6.7, MC-MG15 §1).** `WorkService::holds_sku(sku)`: no key
  stored → `None`, no call; a wake flow running (`inner.wake.running()`) → `None`, no call (D28); else the call, made
  without holding the service's lock: `Ok(b)` → `Some(b)`; `Err(Refused)` → tracking Off `KeyRefused` exactly as the
  search's 401 branch (`answer_off`, `recompute`, `settle`; 09D §4; D29) and `None`; any other error → `None`. It never
  calls `wake.join` or `wake.lift`, never reads or writes `inner.search`, never emits `WorkSearchReady`.
- **HS-6 — one shared action (05B "every new item … Mac and phone"; 09D §5).** `session_actions::next_sku(h, t)` =
  `items(h).propose_sku(t, h.settings.sku_prefix.as_deref(), &|sku| h.work.holds_sku(sku))`. The Mac's
  `items_next_sku(item_type)` and the phone's `GET /items/sku?item_type=` (absent = `""`) call it; `GET /items/new`
  calls it with `""`. The phone route is a read: a token is required as for the other reads; no activity signal (D6).
- **FT — the box follows the type (05B Where it shows; 09D §5).**
  1. Each new-item box has a value and a `typed` flag. Any change the photographer makes in the box (clearing
     included) sets `typed`. `typed` is reset when the Mac dialog opens, when a Manager hit or the Create row is
     chosen, and when a phone sheet opens.
  2. `follows` = not `typed` and the start has no SKU of its own (a Manager hit with `sku`). While it follows, the
     **settled** type (unchanged for 250 ms: Mac `SKU_CHECK_DEBOUNCE_MS`, phone `SKU_FOLLOW_MS`) is asked (Mac
     `nextSku(type)`, phone `proposeSku(token, type)`); an answer is applied only if it answers the latest ask and
     `typed` is still false: value = answer, or empty for `null` (D35).
  3. Start: the Mac asks for `''` when the dialog opens (the type is empty). A phone sheet starts from the hit's own SKU,
     else the facts' `sku` (else empty), and asks when it opens only if it follows and its type is not empty (a hit's
     proposed type).
  4. What is sent is the trimmed value; an empty or blank value cannot be started (Mac `canCreate`, phone `Start
     shooting` disabled).
  5. A failed read, or an answer whose `sku` is neither a string nor `null`, leaves the value as it is and shows
     nothing (D37).
  6. Phone only: "New item" is offered whenever the facts are known (`fresh !== null`); Manager rows are never
     disabled; a refused facts read sets `NO_FACTS` (D38) and still calls `onError`.

### 13.4 Delegated choices (each one sentence in a narrative's "Choices made for you")
- **D25** The proposal for a type is its own call (`items_next_sku(item_type)`, phone `GET /items/sku`); `GET /items/new`
  stays as it is, so the shop's types are not read again at each type change.
- **D26** Manager is asked with `sku=` (contract §5.1) and holds a candidate only on an exact match ignoring case; the
  call carries `user` (a photographer's dialog asks it) and never wakes Manager.
- **D27** For each candidate the shop is asked first and Manager only when the shop does not hold it.
- **D28** While Manager is being woken (a flow runs), it is not asked at all: it is known asleep.
- **D29** A key refused during a proposal turns tracking off, as any refusal of the key does.
- **D30** When 50 numbers in a row are held, the proposal is the first one, and creating it is refused visibly, as the
  earlier proposal did.
- **D31** A type without a house prefix gets exactly the earlier `<sku_prefix>-<NNNN>` proposal (shop-checked, as
  before), and none without a prefix.
- **D32** "Today" is this Mac's local calendar day; the tests fix the clock at noon UTC.
- **D33** Counting reads only the items whose SKU starts with the prefix in any letter case (through the existing SKU
  index, no new query).
- **D34** Stored SKUs are compared trimmed, as Manager's own count does.
- **D35** The box asks again once the type has stopped changing for a quarter of a second, and only the answer for the
  type chosen last is used.
- **D36** Once the photographer types in the box (clearing it too), it stops following until the dialog or sheet is
  opened again or another start (a Manager card, Create, New item) is chosen.
- **D37** If the proposal cannot be read, the box keeps what it shows and no message appears.
- **D38** On the phone, if the Mac cannot give the New item facts, the sheet still opens, with an empty SKU box and a
  typed type.
- **D39** The house prefix is found ignoring the type's letter case (the book), while Manager's own lookup is
  case-sensitive; for the shop's types, which are Manager's category names, both give the same prefix.

### 13.5 Declared re-derivations (old → new; each plan lists them)
- MGCc: `mg6_pick.rs` `mg6_c9c_no_sku_in_manager` — `session_actions::next_sku(&h)` → `next_sku(&h, "")`; outcome
  unchanged. Stay green unchanged: `p07 c5e_next_sku_…`, `p13 c9g_next_sku_…`, `cr24_c4a`, `cr24_c4b` (the fallback and
  `GET /items/new` are today's), `cr32_query_plans` (no new SQL).
- MGCd: `mg8_search_group.test.tsx` `mg8_c4b` (the second `nextSku` call carries `'Chair'` and comes after the settle
  delay); `mgca_phone_cards.test.tsx` `mgca_c11b` (the no-SKU hit enabled; renamed `…_still_starts`) and `mgca_c11c` (SKU
  read from the box); `cr24_start_session.test.tsx` `cr24_c10a` (SKU read from the box); `mg8_phone_manager.test.tsx`
  `mg8_c12a`, `mg8_c12b` (SKU read from the box). Posted bodies unchanged.

### 13.6 Sequencing and contract resolution
`MGCb_relaunch_and_hit_shape` (APPROVED) → `MGCc_house_sku` → `MGCd_sku_box_follows_type`, strictly. A run that stops
after MGCc leaves the app as today on screen (the Mac asks the no-type proposal, which is the earlier one; the phone
still needs a proposal for a Manager hit), with the house SKU reachable through the command and `GET /items/sku`.
| Book rule | Milestone · rows |
|---|---|
| 05B House SKU 1 (table, lookup) | MGCc·C1, C4(d) |
| 05B House SKU 2 (day) | MGCc·C2, C4(c) |
| 05B House SKU 3 (number) | MGCc·C3, C4 |
| 05B House SKU 4 (free elsewhere): the shop | MGCc·C6 |
| 05B House SKU 4: Manager, never waiting (09D §6.7, MC-MG15 §1, MC-MG16) | MGCc·C7–C9, C11 |
| 05B House SKU 5 (fallback, none) | MGCc·C5, C10(a)(c); MGCd·C1(d), C8(b) |
| 05B M29 addendum | MGCc·C4, C6, C8 |
| 05B Where it shows — the Mac | MGCd·C1–C5 |
| 05B Where it shows — the phone; 09D §5 phone bullet | MGCd·C6–C8 |
| 09D §5 pick bullet (a hit without a SKU) | MGCd·C4(a), C8(e) |
| 09D §5 "one shared action" | MGCc·C10 |
| 09D §4 (a 401) | MGCc·C9(f) |

### 13.7 Fold-back notes (for the orchestrator; planning edits no book text)
- 09D MC-MG16's table has no row for the SKU proposal's lookup. Proposed: "item lookup by `sku` for a SKU proposal |
  `user` | no" (05B House SKU 4 already says it never waits for a wake).
- 05B House SKU 4 "not asked again for this proposal": D28 reads "asleep" as also covering "a wake flow is running";
  proposed wording for the book if the owner agrees.
- §11's phone routes gain `GET /api/phone/v1/items/sku` (HS-6).

### 13.8 Log
- v3 2026-12-14 — correction MGC5 planned: two milestones (MGCc backend, default implementer; MGCd screens, fable), 4
  units, 19 criteria, 72 rows; 0 owner cards.
