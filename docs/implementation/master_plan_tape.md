# Measuring tape — master plan (v1, 2026-12-12)

Short on purpose. It adds to `docs/implementation/master_plan.md` (roles, standing rules §3, environment §7),
`master_plan_illustrator.md` (the guide registry §4), `master_plan_settings.md` (the Settings kit §4.1) and
`master_plan_live.md` (the phone server §5), and wins over them on a name listed here. Process: `docs/process/flow.md`
§10 (milestones of units) with the deltas of §3. Planner: Claude Opus 5.5 (`pipeline-planner`), from book
`docs/intention/book/10I_measuring_tape.md` (RATIFIED 2026-12-11, changelog D38–D39; mechanism inventory D40, ratified
2026-12-12 under the owner's delegation). Branch `feature/measuring-tape`, worktree
`~/Desktop/Developer/Photo-Session-Manager-tape`. Running log: `docs/implementation/STATUS_tape.md`. Planning prompt:
`docs/implementation/prompts/reviewer/tape_plan_r1.md`.

## 1. Goal
Build book `10I`: a Bluetooth measuring tape (first device REEKON T1M) fills the Dimension guide's fields (08D) of the
open item through one armed measuring run held by the Mac, driven from a Mac popup and from the phone's Fill item
properties page, with typed entry that always works without a tape. Semantics, contracts MC-MT1…MC-MT14 and the ledger
M-MT1…M-MT9 live in 10I (§Mechanism contracts, §Inventory additions) and chapter 14 (§Measuring tape); plans implement
them **verbatim and cite them**; this file only names things and orders the work. **Where 10I and this file differ, 10I
wins and this file is amended** (charter fold-back rule; a phase plan is never patched into divergence).

**Not in this track:** keyboard mode (only detected); the live blade value ("only if cheap": not planned tonight; a later
correction may add it); other REEKON tools or brands; the rest of the item form on the phone; any write to Shopify (H1);
Save, Confirm, Cancel, Skip or Retake buttons; an explanation line under the reading (owner, 10I §The design).

## 2. Sources of truth
| Content | Where |
|---|---|
| What the track must do; contracts MC-MT1…MC-MT14; owner answers MT1–MT11 | book `10I_measuring_tape.md` (all of it; §Inventory additions win over earlier paragraphs) |
| Measurements M-MT1…M-MT9 | book `14_measurement_ledger.md` §Measuring tape |
| The screens (layout, states, texts, sizes; authority for the popup and the phone page) | `docs/intention/evidence/design/10I_measuring_mac.dc.html`, `10I_measuring_phone.dc.html` (read as text; the "Demo · press tape" button, the "Taken. Press again…" status line, the phone's "One at a time" tweak and its Save/Retake/Skip helpers are **not** built, 10I §The design) |
| REEKON protocol facts S1–S33, hardware probes P1–P9 | `docs/intention/evidence/reekon_t1m.md` (the SDK PDF stays with the owner; never copied) |
| The guide, its sets, lists and count | book `08D` §4, §5.1, §16, §19; `master_plan_illustrator.md` §4–§5 |
| Settings kit and shell | book `08E`; `master_plan_settings.md` §4.1, §5 KT/SH; `apps/desktop/src/components/settings-kit/` |
| Phone page, server, socket, request ids | book `10J`; `master_plan_live.md` §5 PH, SY; `master_plan_corrections.md` §5 RQ |
| One query client per window / phone | book `11` E14 rule 7; `apps/desktop/src/lib/query/` (`readGuard.ts` `CLASSES`, `PHONE_CLASSES`) |
| Names (files, types, commands, events, routes, messages, settings keys, columns, log lines, texts, test stems) | §4 of this file |
| Phase-local tasks, criteria, Review log | `plans/MT1_tape_and_run.md`, `plans/MT2_mac_measuring.md`, `plans/MT3_phone_api.md`, `plans/MT4_phone_measuring.md`, `plans/MT5_reekon_adapter.md` |
| Run order | `docs/implementation/phases_tape.txt` |
| Owner narratives (drafts from planning; the reviewer rewrites each at approval) | `docs/implementation/narratives/MT*.md` |

Fold-back rule: a semantic change amends the book (the orchestrator, with the owner); a name or contract change amends
this file; a phase plan is never patched into divergence.

## 3. Process deltas (flow §10 applies; these add to it)
- **Milestones of units** (flow §10, owner planning prompt): each milestone is one runner phase whose plan holds units of
  at most 8 criteria; one implementer session works the units in order with a `CHECKPOINT (not approved):` commit after
  each unit; one review, one fix budget (flow §5), one narrative per milestone. Strictly sequential: each milestone's
  `depends_on` names the one before; the gate is the **Tracker** line of that plan file. Recorded reason for milestones
  above 8 criteria (charter): the owner asked for milestones; a phase cycle per unit costs more than the work.
- **Implementers** (owner planning prompt; supersedes flow log v1.3 for these two, as ID3 and VA did):
  `implementer: opus` on the screen milestones MT2 and MT4 (owner 2026-12-12: Opus, not Fable); the runner's default (Codex; Claude Opus when Codex is out,
  flow log v1.7) on MT1, MT3, MT5. Reviewer Opus.
- **Projection** off except **MT5** (`projection: yes`): it holds the REEKON byte decoder, whose fixtures are built from
  the SDK's figures (rule 17; the inventory handoff asks for it). Every other external shape is grounded in §7.4.
- **Difficulty** `high`: MT1 (the run service) and MT5 (the BLE adapter). MT2, MT3, MT4 normal.
- **No Bluetooth in any session.** No test, probe, try-out step or command of an implementer, fix or review session
  starts a Bluetooth scan or creates a btleplug `Manager` (a macOS permission prompt would stop the night). The suite
  binds the fake tape (`FakeTape`) and, in MT5, a scripted BLE link (`ScriptedLink`); the REEKON adapter creates its
  central lazily (MC-MT13), so nothing the suite builds creates one. Only the owner's morning hardware check touches the
  real tape.
- **Tests** (flow §4, §4A, §10). One behaviour test per criterion row at its boundary. Rust rows on the production path:
  `TestApp` + `TestTape` (the real `MeasuringRuntime`, `TapeService`, `MeasuringService`, attribute write path, with
  `FakeTape` and the `TestApp`'s `ManualClock`; `TestTape` drives the runtime by `pump()` and `wake()` instead of its
  thread, §4.4). UI rows: vitest + Testing Library, services mocked with `vi.mock('@/services/<module>')` (Mac) or
  `vi.mock('../api')` as the phone tests do. Unit tests only for each plan's **Core mechanisms**. Row ids
  `MT<n>·C<k>(<row>)`, numbered once per milestone across its units; tests named after their row (`mt1_c3a_<slug>`).
  **No test needs Bluetooth, a tape, Shopify or Capture One.** Reviewer notes: `docs/implementation/backlog_tape/<id>.md`
  (new folder, created by the first reviewer that writes one).
- **Layout is not a criterion** (jsdom has no layout engine: `master_plan_settings.md` §3 "Layout rows"). Sizes of the
  design (popup ~1000 × 620, 520 px square, 44/54 px rows, 52 px touch fields, 17 px phone text) are checked by the
  reviewer by reading the CSS against the design file, and by the owner in each Manual try-out.
- **Read guard.** Every new export of `apps/desktop/src/services/*.ts` goes into exactly one class of
  `apps/desktop/src/lib/query/readGuard.ts` `CLASSES` in the same unit (§4.7 names the class); every new export of
  `apps/desktop/src/phone/api.ts` into `PHONE_CLASSES` (§4.8). `cr30_read_guard.test.ts` stays green unchanged.
- **Perimeter** (`master_plan_corrections.md` §3 Perimeter rule applies): a unit's Files list is the expected perimeter;
  compiler-required construction edits (a new struct field in literals, a new enum variant in exhaustive matches) and
  tests that fail only because of a declared addition are allowed and listed under **Deviations** in the handoff.
- **Merging with the Manager track (09D, `feature/manager-integration`).** New code lives in new modules (§4). Shared
  registries this track must touch are edited **append-only, at the end of the list** (the `AppEvent` enum, the `Error`
  enum and its code tables, `SettingsService::set`'s key list, `SettingsSetContext::prepare`'s simple keys,
  `collect_commands!`, `TauriEvents`, `store.rs`'s ensure calls, `crates/testkit/tests/suite/main.rs`, `testkit/src/lib.rs`,
  `readGuard.ts`, `keys.ts`, `reads.ts`, `bridge.ts`, the Health `names` table, the phone `FEATURES`, `wire::error_code`),
  so a merge conflict there is two appended lines. No milestone edits `App::build`'s signature, `App`'s fields or
  `SettingsSetContext`'s fields (the run holder lives outside `App`, §4.4).
- **Data:** no numbered migration; the new columns are added by an idempotent `ensure` step (§4.3), as
  `master_plan_illustrator.md` §3 did.
- **Guide** (flow §7A): each milestone updates `docs/guide/` for what it changes (02 architecture, 04 change impact,
  05 working; 03 when a rule is added), named in its plan's **Guide files**.
- **Narrative drafts.** Planning wrote one per milestone in `docs/implementation/narratives/<id>.md`; the reviewer
  rewrites it at approval from the implemented result (flow §7).
- **Closing gate.** MT1, MT3, MT5 (Rust changed): §7.3 full gate once, at the end. MT2, MT4 (screens): `cd apps/desktop
  && npm run build` · `npm run typecheck` · `npm test`; if a screen milestone must change a Rust file (a declared
  deviation), it runs the full gate.
- **Join:** after MT5 is approved the orchestrator pushes `feature/measuring-tape` and opens the PR; the owner's hardware
  check (M-MT5) is recorded in `evidence/reekon_t1m.md` §Probes before the PR is merged.

## 4. Names (registry; exact)

### 4.1 Core domain and ports (`crates/core/`) — MT1
- `src/domain/tape.rs` (new; `pub mod tape;` in `domain/mod.rs`):
  `TapeModes { relative: bool, center: bool, from_back: bool }` ·
  `ReadingOrigin { Live, Stored }` (serde snake_case) ·
  `Received { mono: std::time::Instant (#[serde(skip)]), wall_ms: i64 }` ·
  `TapeReading { device_id: String, reading_id: String, length_um: i64, modes: TapeModes, received_at: Received, origin: ReadingOrigin }` (MC-MT1) ·
  `TapeItem { device_id: String, tape_uuid: u32, length_um: i64, flags: TapeModes }` ·
  `TapeCandidate { device_id: Option<String>, name: String, model: Option<String>, battery: Option<u8>, keyboard_mode: bool }` (`device_id` `None` only for a keyboard-mode advertiser, MC-MT13) ·
  `TapeStatus` serde `#[serde(tag = "status", rename_all = "snake_case")]`: `Disconnected { reason: DisconnectedReason }`, `Connecting`, `Syncing`, `Connected`, `Reconnecting`, `NeedsAction { reason: NeedsActionReason }` ·
  `DisconnectedReason { NotChosen, Away }` · `NeedsActionReason { BluetoothOff, BluetoothDenied, KeyboardMode, UpdateNeeded, Protocol, NotFound, ConnectFailed }` (both snake_case) ·
  `TapeState { #[serde(flatten)] status: TapeStatus, battery: Option<u8>, name: Option<String>, device_id: Option<String>, note: Option<String>, text: String }` (MC-MT5's whole state; `text` = §4.9's status text, so both screens show one wording) ·
  `TapeSettings { device_id: Option<String>, name: Option<String> }` (`Default` = both `None`) ·
  `TapeEvent { Candidate(TapeCandidate), Status(TapeStatus), Battery(u8), SyncRequested, Item(TapeItem), Malformed { detail: String } }` ·
  `TapeCapabilities { marks_origin: bool }` ·
  consts `SYNC_QUIET_MS: i64 = 2_000`, `DUPLICATE_MEMORY: usize = 4_096`, `REVIEW_PAUSE_MS: i64 = 500`, `PHONE_VIEW_GRACE_MS: i64 = 60_000`.
- `src/ports/tape.rs` (new): `pub type TapeSink = Arc<dyn Fn(TapeEvent) + Send + Sync>;`
  `pub trait TapePort: Send + Sync { fn start(&self, sink: TapeSink); fn use_device(&self, device_id: Option<String>); fn scan(&self, on: bool); fn reconnect(&self); fn capabilities(&self) -> TapeCapabilities; }`
  (MC-MT4: the adapter calls `sink` in order from one thread; it decides nothing about live/stored or repeats).
- `src/domain/measuring.rs` (new): the snapshot of MC-MT11, serde snake_case:
  `MeasuringSnapshot { rev: u64, run: Option<RunView>, closed: Option<Closed> }` ·
  `RunView { run_id: u64, session_id: i64, item_id: i64, header: RunHeader, page: Page, phase: Option<PhaseName>, position: Option<Position>, steps: Vec<StepView>, empty_count: u32, last_write: Option<LastWrite>, notice: Option<Notice>, views: Views }` ·
  `RunHeader { item_type: String, id_line: String }` · `Page { Properties, Dimensions }` ·
  `PhaseName { Ready, Reviewing, AskingCount, AtDone }` (`phase` is `None` while `page = properties`) ·
  `Position { step: u32, entry: Option<u32> }` (`None` at Done and on Properties) ·
  `StepView { index: u32, dimension_id: i64, key: String, label: String, hint: Option<String>, required: bool, kind: StepKind, available: bool, reason: Option<String>, value: Option<String>, entries: Option<Vec<EntryView>>, count: Option<u32>, count_key: Option<String>, drawing: Option<StepDrawing> }` ·
  `StepKind { Decimal, DecimalList, Dimension, Other }` · `EntryView { index: u32, value: Option<String>, beyond_count: bool }` ·
  `StepDrawing { view_id: i64, view_name: String, line_id: i64 }` (**planner addition**, additive to MC-MT11: the first
  line of the effective guide, in view order then line position, whose `dimension_id` is the step's; the design's view
  name in the drawing's corner and the line to highlight and zoom to; `None` when no view draws it) ·
  `LastWrite { step: u32, entry: Option<u32>, value: String, rev: u64 }` ·
  `Notice { id: u64, code: NoticeCode, text: String }` · `NoticeCode { Syncing, Properties, CountNeeded, AtDone, NothingLeft, WriteFailed, Negative, OutOfLimits }` ·
  `Views { mac: bool, phones: Vec<i64> }` · `View { Mac, Phone(i64) }` (a phone by its pairing id) ·
  `Closed { run_id: u64, why: CloseReason }` · `CloseReason { Done, ViewsLeft, SessionSwitched, Rearmed, ItemChanged }`.
- `src/events.rs` (append): `AppEvent::MeasuringChanged { snapshot: crate::domain::measuring::MeasuringSnapshot }`,
  `AppEvent::TapeChanged { state: crate::domain::tape::TapeState }`,
  `AppEvent::TapeCandidatesChanged { candidates: Vec<crate::domain::tape::TapeCandidate> }`.
- `src/error.rs` (append): `Error::RunChanged` (code `run_changed`, text "The measuring changed on another screen"),
  `Error::InvalidNumber` (code `invalid_number`, text "Type a number of 0 or more"),
  `Error::NothingToMeasure` (code `nothing_to_measure`, text "This session has no item to measure").
- `src/domain/dimension_guide.rs`: `GuideDimension.count_key: Option<String>` (`#[serde(default)]`);
  `GuideSetChange.count_key: Option<String>` and `GuideSetChange.count_changed: bool` (both `#[serde(default)]`).

### 4.2 Core mechanisms and services (`crates/core/src/`) — MT1
- `mechanisms/tape.rs` (new): `DuplicateMemory` (`seen(device, uuid) -> bool`, inserts; per device the last
  `DUPLICATE_MEMORY` pairs, oldest out first) · `SyncWindow` (`open(mono)`, `on_item(mono) -> ReadingOrigin`,
  `is_open(now) -> bool`, `end() -> Option<Instant>`; MC-MT4 arithmetic) · `reading_id(device_id, uuid) -> String`
  (`"<device_id>:<uuid as 8 lowercase hex>"`) · `status_text(&TapeStatus) -> &'static str` (§4.9).
- `services/tape.rs` (new): `TapeService` — `new()`, `handle(event, received: Received) -> TapeOutcome`,
  `advance(now: Instant) -> bool`, `set_chosen(&TapeSettings)`, `state() -> TapeState`, `candidates() -> Vec<TapeCandidate>`,
  `next_deadline() -> Option<Instant>`; `TapeOutcome { reading: Option<TapeReading>, state_changed: bool, candidates_changed: bool, negative: bool }`.
- `mechanisms/measuring.rs` (new): `cm_from_um(i64) -> i64` (MC-MT10) · `reading_value(kind, cm, stored: Option<&[String]>, entry) -> serde_json::Value` (MC-MT10 forms) ·
  `typed_number(text) -> Option<String>` (comma → dot, ≥ 0, MC-9 canonical) · `next_empty(...)` (MC-MT7/MT8) ·
  `decide(...) -> Decision` (MC-MT7's 11-row table, first match wins) · `display(stored json, kind) -> Option<String>`.
  Exact signatures are the implementer's; the rows test them through the service except where a plan names a unit test.
- `services/measuring.rs` (new): `MeasuringService` (the run holder; one per process; `new(seed_ms: i64)` seeds `rev` as
  10J SY1: `max(1, seed_ms) × 1000`) with `MeasureCtx<'a> { store: &'a dyn Store, clock: &'a dyn Clock, history: &'a History, integration: Option<&'a str>, item_changed: &'a dyn Fn(i64) }`.
  Methods (each takes `&MeasureCtx`, applies `advance(now)` first, MC-MT7): `attach(view, session_id)`,
  `detach(view, run_id)`, `forget_mac_view()`, `continue_to_dimensions(run_id)`, `back_to_properties(run_id)`,
  `choose(run_id, step, entry)`, `type_value(run_id, step, entry, text)`, `answer_count(run_id, step, count)`,
  `done(run_id)`, `reading(TapeReading)`, `negative()`, `session_changed(session_id)`, `active_changed(Option<i64>)`,
  `phone_sockets(pairing, open: bool)`, `advance(now)`, `snapshot() -> MeasuringSnapshot`, `next_deadline() -> Option<Instant>`.
  Every method that changes the run returns the new snapshot; one emitted snapshot per change (MC-MT11).
- `services/attributes.rs`: `AttributesService::set_value_as(item_id, key, raw, provenance, action: &str) -> Result<Value>`
  — `set_value`'s body with the undo verb as a parameter; `set_value` becomes `set_value_as(…, "Edit")`. The run writes
  with `"Measure"` (a reading), `"Type"` (a typed value), `"Set"` (a count answer) (MC-MT10; only `"Edit"` coalesces,
  `history::coalesces_into`).
- `services/dimension_guide.rs`: `dimension_count_field(id, count_key: Option<&str>, integration: Option<&str>) -> Result<DimensionGuide>`,
  `set_dimension_count_field(set_id, id, count_key: Option<&str>, integration: Option<&str>) -> Result<GuideSetView>`
  (MC-MT9); `dimension_field` / `set_dimension_field` clear count keys when the new field is not a list (MC-MT9);
  `mechanisms/dimension_guide.rs` `effective` applies a set's count change.

### 4.3 Storage and settings (`crates/infra/`) — MT1
- `src/sqlite/ensure.rs`: new `pub fn ensure_tape_columns(conn)` — `has_column` + `ALTER TABLE … ADD COLUMN`:
  `dimension_guide_dimensions.count_key TEXT`, `dimension_guide_set_dimensions.count_key TEXT`,
  `dimension_guide_set_changes.count_key TEXT`, `dimension_guide_set_changes.count_changed INTEGER NOT NULL DEFAULT 0`
  (MC-MT9: `count_changed = 1` with `count_key` NULL = "none in this set"); called in `src/sqlite/store.rs`
  `open_with_default_shape` after `ensure_lines_across_and_sums`. SQL reads/writes in `src/sqlite/guide.rs`.
- `src/settings_file.rs` `Settings`: `#[serde(default)] pub tape: psm_core::domain::tape::TapeSettings` (the slot
  `tape: {device_id, name}` of MC-MT9). `crates/core/src/services/settings.rs` `SettingsService::set` accepts `"tape"`;
  `crates/integrations/src/lib.rs` `SettingsSetContext::prepare` lists `"tape"` among the keys that never rebuild.

### 4.4 Integrations (`crates/integrations/src/`) — MT1, MT3, MT5
- `measuring/mod.rs` (new; `pub mod measuring;` in `lib.rs`): `MeasuringRuntime` — one per process, created **outside
  `App`** with a `HandlesFn` (the type of `phone/server.rs`) that resolves the App's current handles per action, so a
  settings save that rebuilds the App is invisible to it (MC-MT6 "one holder per process, carried across App rebuilds";
  the phone server's pattern). `MeasuringRuntime::start(port: Arc<dyn TapePort>, handles: HandlesFn, clock: Arc<dyn Clock>) -> Arc<Self>`
  (production: one thread that pumps tape events and wakes at `next_deadline()`, MC-MT4/MT7 "one wake the shell
  schedules"); `MeasuringRuntime::manual(…)` (tests: no thread; the test calls `pump()` and `wake()`). The `TapeSink`
  it hands to the port **stamps `received_at` when the adapter emits** (MC-MT4) and queues; `pump()` processes the queue
  in order under the one run lock (MC-MT6 "one lock"). It observes the App's events with `EventHub::observe_carried`
  and **queues** `SessionChanged` / `ActiveSessionChanged` for `pump()` (never takes the run lock inside an emit: the
  run's own writes emit `SessionChanged` while it holds the lock). Methods: `open(view, session_id)`, `leave(view, run_id)`,
  `window_loaded()`, `continue_to_dimensions`, `back_to_properties`, `choose`, `type_value`, `answer_count`, `done`,
  `properties(session_id) -> PropertiesView`, `field_set(run_id, key, value)`, `item_type_set(run_id, item_type)`,
  `snapshot()`, `tape_state()`, `candidates()`, `use_device(TapeSettings)`, `scan(on)`, `reconnect()`,
  `phone_sockets(pairing, open)` (MT3), `pump()`, `wake()`. Emits `AppEvent::MeasuringChanged` / `TapeChanged` /
  `TapeCandidatesChanged` through the current handles' `events`, and sets/clears Health `tape` (MC-MT5).
- `measuring/properties.rs` (new): `PropertiesView { item_type: String, fields: Vec<session_actions::FieldView>, item_types: Vec<String> }`;
  `fields(h, session_id)` and `set(h, session_id, key, value)` (MC-MT12). `session_actions.rs`: `kind_of`, `field_view`,
  `item_of`, `integration` become `pub(crate)`; `set_field`'s write after its key check moves into
  `pub(crate) fn write_field(h, item_id, key, value) -> Result<()>` called by both (same path: provenance human, "Edit",
  `kept.item_changed`).
- `measuring/no_tape.rs` (new): `NoTape` — the port with no device (status `disconnected · not_chosen` for `None`,
  `disconnected · away` for a chosen id); bound when no adapter is (MT1–MT4 production).
- `measuring/dev_tape.rs` (new, whole module `#[cfg(debug_assertions)]`): `DevTape` — `use_device(Some)` → `Status(Connected)`,
  name `Development tape`, `Battery(100)`; `scan(true)` → one `Candidate { device_id: Some("00000000000000d1"), name: "Development tape", model: Some("T1M 16 ft"), battery: Some(100), keyboard_mode: false }`;
  `reconnect()` → `Reconnecting` then `Connected`; `press(length_um, stored)` → `stored`: `SyncRequested` then the item;
  each item a new uuid (a counter from 1). Bound when `PSM_DEV_TAPE=1` in a debug build (MC-MT14).
- `phone/measuring.rs` (new, MT3): the phone routes of §4.6; `PhoneServer::set_measuring(Arc<MeasuringRuntime>)` (a
  `OnceLock` in `Shared`, set once by the desktop after `start`); the socket open/close points of `phone/ws.rs` tell
  the runtime `phone_sockets(pairing, open)` (per pairing it counts open sockets; at 0 it notes the instant, and a
  pairing still at 0 sockets 60 000 ms later is detached by `advance`, MC-MT6); `phone/ws.rs` `AppEventsBridge` maps the two events to
  the messages of §4.6; `phone/wire.rs` `FEATURES` gains `"measuring"` (last) and `error_code` maps §4.1's errors.
- `measuring/reconnect.rs` (new, MT5): `ReconnectPolicy` — the pure policy of MC-MT5 over `Instant`s
  (`FAST_PHASE_MS = 60_000`, `CONNECT_TIMEOUT_MS = 10_000`, `RETRY_MS = [1_000, 2_000, 4_000, 8_000]` (D42),
  `SLOW_EVERY_MS = 60_000`, `SLOW_SCAN_MS = 10_000`).
- `measuring/reekon/` (new, MT5): `mod.rs`, `decode.rs` (`decode(bytes) -> Decoded { Item(TapeItem-like fields), Ignored, Malformed(String) }`,
  `REQUEST_UNSYNCED: [u8; 8] = [5, 0, 0, 0, 0, 0, 0, 0]`), `advert.rs` (`candidate_of(advert) -> Option<TapeCandidate>`,
  `is_keyboard_mode`, `firmware_at_least(text, (1, 5, 0)) -> Option<bool>`), `uuids.rs` (the S7–S9, S21 UUIDs as consts),
  `link.rs` (`BleLink` — our seam over btleplug, §7.4; `BtleplugLink` its implementation; `Advert`), `adapter.rs`
  (`ReekonTape`: `TapePort`; `ReekonTape::new(clock)` lazy, `ReekonTape::manual(link_factory, clock) + step()` for tests).
- `bin/psm_tape_check.rs` (new, MT5) with `[[bin]] name = "psm-tape-check"` in `crates/integrations/Cargo.toml`: the
  owner's hardware check (§MT5 plan); `crates/integrations/build.rs` (new) embeds `crates/integrations/tape_check_Info.plist`
  (new) into that binary only, so macOS shows the Bluetooth usage text when the check runs from Terminal.
- Dependency (MT5): `btleplug = "=0.13.5"` in `crates/integrations/Cargo.toml` (needs the network once, §7.1).

### 4.5 Tauri (`apps/desktop/src-tauri/`) — MT1, MT5
`src/commands/measuring.rs` (new): `MeasuringState(Arc<MeasuringRuntime>)` (managed; plus `#[cfg(debug_assertions)] dev: Option<Arc<DevTape>>`), and:

| Command (Rust) | Service export (TS) · read-guard class · query key |
|---|---|
| `measuring_get() -> MeasuringSnapshot` | `measuringGet` · READ · `qk.measuring()` |
| `measuring_open(session_id) -> MeasuringSnapshot` (Mac view attach; arm or join; a session that is not the active one → `session_changed`) | `measuringOpen` · ACTION |
| `measuring_close(run_id) -> MeasuringSnapshot` (the popup's ×: Mac view detach) | `measuringClose` · ACTION |
| `measuring_window_loaded() -> ()` (MC-MT6: a reloaded window drops an earlier Mac view) | `measuringWindowLoaded` · ACTION |
| `measuring_continue(run_id)` · `measuring_back(run_id)` · `measuring_choose(run_id, step, entry: Option<u32>)` · `measuring_type(run_id, step, entry, text)` · `measuring_count(run_id, step, count: i64)` · `measuring_done(run_id)` — each `-> MeasuringSnapshot` | `measuringContinue` · `measuringBack` · `measuringChoose` · `measuringType` · `measuringCount` · `measuringDone` · ACTION |
| `measuring_properties(session_id) -> PropertiesView` | `measuringProperties` · READ · `qk.measuringProperties(sessionId)` |
| `measuring_field_set(run_id, key, value: Option<Json>) -> PropertiesView` · `measuring_item_type_set(run_id, item_type) -> PropertiesView` | `measuringFieldSet` · `measuringItemTypeSet` · ACTION |
| `tape_get() -> TapeState` | `tapeGet` · READ · `qk.tape()` |
| `tape_candidates() -> Vec<TapeCandidate>` | `tapeCandidates` · READ · `qk.tapeCandidates()` |
| `tape_scan(on: bool)` · `tape_reconnect()` | `tapeScan` · `tapeReconnect` · ACTION |
| `tape_choose(device_id, name) -> TapeState` (saves `tape` then `use_device(Some)`) · `tape_forget() -> TapeState` (saves `{null, null}` then `use_device(None)`) | `tapeChoose` · `tapeForget` · ACTION |
| `tape_dev_press(length_um: i64, stored: bool)` — `#[cfg(debug_assertions)]`, registered only in debug builds | `tapeDevPress` · ACTION (the button calls it only when `import.meta.env.DEV`) |

`src/commands/dimension_guide.rs` (append): `dimension_guide_count_field_set(id, count_key: Option<String>) -> DimensionGuide`,
`dimension_guide_set_count_field_set(set_id, id, count_key: Option<String>) -> GuideSetView` → `services/dimensionGuide.ts`
`dimensionGuideCountFieldSet`, `dimensionGuideSetCountFieldSet` · ACTION.
Events (`TauriEvents`, `src/lib.rs`): `measuring_changed` (payload: the whole snapshot) → `onMeasuringChanged`;
`tape_changed` (the whole state) → `onTapeChanged`; `tape_candidates_changed` (`{candidates}`) → `onTapeCandidatesChanged`
(class EVENT). `src/lib.rs` `run()`: builds the port (`DevTape` when debug and `PSM_DEV_TAPE=1`; else `NoTape` until MT5,
`ReekonTape` from MT5), `MeasuringRuntime::start`, `manage(MeasuringState)`, tells it the saved `tape` setting at start,
and (MT3) `PhoneServer::set_measuring`. Command rows' tests: `src/mt_tests.rs` (new, `#[cfg(test)] mod mt_tests;` in
`lib.rs`). Bindings regenerated (`cargo test -p psm-desktop export_bindings`). MT5: `Info.plist` gains
`NSBluetoothAlwaysUsageDescription` = `Session Manager connects to your Bluetooth measuring tape to fill in dimensions.`

### 4.6 Phone API (`crates/integrations/src/phone/measuring.rs`) — MT3
All under `/api/phone/v1`, paired token as every route; actions through `routes.rs`'s `action` (RQ1–RQ3: the
`X-PSM-Request` id applied once). Errors by `wire::error_code`: `run_changed` 409, `invalid_number` 400,
`nothing_to_measure` 409, `session_changed` 409, `invalid_value` 400.
| Route | Body / query | Answer |
|---|---|---|
| `GET /measuring` | — | the snapshot itself (as `measuring_get`) |
| `GET /tape` | — | the tape state itself (as `tape_get`) |
| `POST /measuring/open` | `{session_id}` | `{measuring: snapshot}` (attach `View::Phone(pairing)`) |
| `POST /measuring/leave` | `{run_id}` | `{measuring: snapshot}` |
| `POST /measuring/continue` · `/back` · `/done` | `{run_id}` | `{measuring: snapshot}` |
| `POST /measuring/choose` | `{run_id, step, entry?}` | `{measuring: snapshot}` |
| `POST /measuring/type` | `{run_id, step, entry?, text}` | `{measuring: snapshot}` |
| `POST /measuring/count` | `{run_id, step, count}` | `{measuring: snapshot}` |
| `GET /measuring/properties` | `?session_id=` | `PropertiesView` |
| `POST /measuring/field` | `{run_id, key, value}` | `{properties: PropertiesView}` |
| `POST /measuring/item_type` | `{run_id, item_type}` | `{properties: PropertiesView}` |
| `POST /tape/reconnect` | — | `{}` |
| `GET /measuring/drawing` | `?view_id=&line_id=` | the image bytes (content type from the file's extension) of the run session's illustration of that view (`IllustratorApi::list` → `render(id, Some(line_id), false)`), else the view's kept reference drawing (`reference_render(view_id, Some(line_id))`); no run → 409 `run_changed`; none, or no illustrator → 404 `not_found` |
| `GET /measuring/lines` | `?view_id=` | `[{line_id, a: {x, y}, b: {x, y}}]` (0..1 of the drawing; from `IllustratorApi::points_get` of the session's illustration of that view, lines with both points; `[]` when none) |
Actions go through `routes.rs` `action_by`, whose `with_session` adds the session feed's `rev` and `session` to the
answer's top level, so an action's snapshot is nested under `measuring` (or `properties`) and never collides with that
`rev`. Socket messages (appended to `AppEventsBridge`): `{"type": "measuring", …snapshot}` and `{"type": "tape", …state}` (whole
state, never a delta, MC-MT11). `hello.features` gains `"measuring"`.

### 4.7 Window frontend (`apps/desktop/src/`) — MT1 (services, keys, bridge), MT2 (screens)
- `services/measuring.ts` (new, MT1): the exports of §4.5 (types `MeasuringSnapshot`, `RunView`, `StepView`,
  `TapeState`, `TapeCandidate`, `MeasuringProperties`); `services/dimensionGuide.ts` the two count-field exports.
- `lib/query/keys.ts` (append): `measuring: () => ['measuring'] as const`, `measuringProperties: (sessionId: number) => ['measuring', 'properties', sessionId] as const`,
  `tape: () => ['tape'] as const`, `tapeCandidates: () => ['tape', 'candidates'] as const`; `reads.ts` the four reads.
- `lib/query/bridge.ts` (append): `measuring_changed` **written** to `qk.measuring()` only when its `rev` is higher than
  the kept one (MC-MT11: a screen keeps the highest `rev`); `tape_changed` and `tape_candidates_changed` written to their
  keys (whole state); `session_changed {session_id}` invalidates `qk.measuringProperties(session_id)` when kept.
- MT2 screens: `features/measuring/` (new): `MeasuringHost.tsx` (mounted once in `App.tsx`; shows the popup while the kept
  snapshot has a run with `views.mac = true`, so the popup follows the Mac view the backend holds), `MeasuringPopup.tsx`,
  `PropertiesStep.tsx`, `DimensionsStep.tsx`, `StepCard.tsx`, `CountQuestion.tsx`, `StepDrawing.tsx`, `TapeMenu.tsx`,
  `TapeButton.tsx`, `measuring.css`; shared pure helpers `lib/measuring/` (new): `typing.ts` (`useTyping(lastWrite)`:
  60 ms a digit), `zoom.ts` (`zoomTo(box, size, margin)`), `words.ts` (§4.9 texts, `doneNote`, `idLine`).
  `features/settings/TapePage.tsx` (new); edits: `features/form/FormDialog.tsx` (the button in the header),
  `features/workspace/DimensionsStrip.tsx` (the button in the heading), `features/settings/dimensions/MeasurementsPage.tsx`
  (Count field), `features/settings/{categories.tsx, SettingsNav.tsx, LegacyPages.tsx}` (category `tape`, label `Tape`,
  after `dimensions`), `features/health/HealthPage.tsx` (`names.tape = 'Measuring tape'`), `App.tsx` (`MeasuringHost`,
  `measuringWindowLoaded()` once at mount).

### 4.8 Phone frontend (`apps/desktop/src/phone/`) — MT4
`api.ts` (append): `measuring` (READ), `tapeState` (READ), `measuringProperties` (READ), `measuringOpen`,
`measuringLeave`, `measuringContinue`, `measuringBack`, `measuringChoose`, `measuringType`, `measuringCount`,
`measuringDone`, `measuringField`, `measuringItemType`, `tapeReconnect` (ACTION), `measuringDrawingUrl`, `measuringLines`
(ON_DEMAND) — each placed in `PHONE_CLASSES`; `query.ts` keys `['measuring']`, `['tape']`, `['measuring', 'properties', id]`;
`socket.ts` `ServerMessage` gains `{type: 'measuring'} & MeasuringSnapshot` and `{type: 'tape'} & TapeState`.
Screens: `components/PropertiesPage.tsx` (rewritten: the Fill item properties page) with `components/measuring/`
(new): `PhoneProperties.tsx`, `PhoneDimensions.tsx`, `PhoneCard.tsx`, `TapeDrawer.tsx`, `PhoneDrawing.tsx`,
`measuring.css`; it reuses `@/lib/measuring/`.

### 4.9 Texts (exact; from 10I and the design)
- Tape status (MC-MT5): `No tape chosen — pick one in Settings › Tape` · `Tape away — press its button, or Reconnect tape` ·
  `Connecting…` · `Loading tape memory…` · `Connected` (screens add ` · also open on the phone` when `views.phones` is
  not empty, on the Mac) · `Reconnecting…` · `Turn Bluetooth on` ·
  `Allow Bluetooth for Session Manager in System Settings › Privacy & Security › Bluetooth` ·
  `Switch the tape to APP in its Bluetooth menu` · `Update the tape in REEKON's app` ·
  `This tape's software is newer than this app understands` · `Not found — is another app connected?` ·
  `The tape would not connect — turn it off and on`. Note: `A tape message could not be read`. Health sentence:
  `Measuring tape: <text>`. Battery: `82%`.
- Notices (MC-MT7, MC-MT10): `Tape memory still loading` · `Continue to measure first` · `How many <label>? Enter the number first` ·
  `Choose a dimension to measure it again` · `Nothing left to measure` · `<label> could not be saved` ·
  `A negative length is not used` · `<label>: <value> is outside the field's limits`.
- Step reasons (unavailable, MC-MT7): `This field is not in the shop` (field_missing) · `Not a field of this item's form` ·
  `Not a length field` · `This field has no cm unit`.
- Undo labels (MC-MT10): `Measure <label>` · `Type <label>` · `Set <count label>`.
- Count question (MC-MT8): `How many <label>?` (label lower-cased as the design's "How many extensions?").
- Done note: Mac `<n> not measured`; phone `<n> not measured · next: session photos`, `Next: session photos` at 0.
- Design words: `Properties`, `These choose how this <item type, lower case> is shot and measured.`, `Continue to measure`,
  `Dimensions`, `<k> of <N> measured`, `<n> of <N>` (card), `Type` + placeholder `cm` (aria `Type a value in cm`), ` cm`,
  `—` (no value), `Done`, `Tape` (Mac menu caps), `Measuring tape` (phone drawer caps), `Status`, `Battery`,
  `Reconnect tape`, aria `Back to properties`, `More options`, `Close`, `One fewer <label>`, `One more <label>`.
- No guide: `No dimensions set for <item type>` (`No dimensions set for this item` with no item type).
- Settings › Tape: page title `Tape`; `Use this tape`; `Forget`; `In keyboard mode — switch it to APP`; model words
  `T1M 16 ft` / `T1M 25 ft`; empty list `No tape found nearby. Wake the tape with a press.` (planner wording, §6).
- Settings › Dimensions › Measurements: `Count field`, option `None`, a missing key `<key> (not in the form)`.
- Count field refusals (MC-MT9): `a count field needs a list measurement` · `the count field must be a whole-number field of this item type`.
- Mac form button: aria-label `Measure with the tape`, visible text `Measure`.

### 4.10 Log lines (never a value of a key, never a secret)
`tape.reading device=<id> uuid=<hex8> um=<n> origin=<live|stored>` · `tape.duplicate device=<id> uuid=<hex8>` (debug) ·
`tape.refused device=<id> uuid=<hex8> um=<n>` · `tape.malformed opcode=<n> len=<n> hex=<≤64 bytes>` ·
`tape.status <status>[ reason=<r>]` · `tape.no_run uuid=<hex8>` · `tape.ignored run=<id> why=<code>` ·
`measuring.write run=<id> step=<i>[ entry=<j>] key=<key> value=<v> verb=<Measure|Type|Set>` ·
`measuring.closed run=<id> why=<reason>` · (MT5) `tape.connect step=<name> ok=<bool>`, `tape.firmware <text>`,
`tape.protocol <n>`, `tape.mtu <n>` (a warning below 45).

### 4.11 Test stems
Rust: `crates/testkit/tests/suite/tape/{mod.rs, mt1_tape.rs, mt1_run.rs, mt1_writes.rs, mt1_settings.rs, mt3_phone.rs,
mt5_reekon.rs}` (one `mod tape;` line in `suite/main.rs`); helpers `crates/testkit/src/{fake_tape.rs, tape.rs}` (MT1),
`fake_ble.rs` (MT5); unit tests of core mechanisms in `crates/core/src/mechanisms/{tape.rs, measuring.rs}`; REEKON decoder
and advert unit tests in `crates/integrations/src/measuring/reekon/{decode.rs, advert.rs}`, the policy's in
`measuring/reconnect.rs`; Tauri command rows `apps/desktop/src-tauri/src/mt_tests.rs`. UI:
`apps/desktop/src/lib/query/__tests__/mt1_bridge.test.ts`; `apps/desktop/src/features/measuring/__tests__/{mt2_button,
mt2_popup, mt2_properties, mt2_dimensions, mt2_drawing}.test.tsx`; `apps/desktop/src/lib/measuring/__tests__/mt2_helpers.test.ts`;
`apps/desktop/src/features/settings/__tests__/{mt2_count_field, mt2_tape_page}.test.tsx`;
`apps/desktop/src/features/health/__tests__/mt2_health.test.tsx`; `apps/desktop/src/features/measuring/__tests__/fixtures.ts`
(snapshot builder); `apps/desktop/src/phone/__tests__/{mt4_properties, mt4_dimensions, mt4_drawer}.test.tsx`; MT5's
check binary `crates/integrations/tests/tape_check_bin.rs` and its byte fixtures
`crates/integrations/src/measuring/reekon/fixtures.rs`.

### 4.12 MT1A — the one activity signal (09D MC-MG9 §1 (d), D41)
- `crates/core/src/ports/activity.rs` (new; `pub mod activity;` in `ports/mod.rs`): `ActivitySource { WindowInput,
  PhoneAction, PhotoCommitted { session_id: i64 }, Edit { session_id: i64 }, TapePress }` · `trait ActivitySignal:
  Send + Sync { fn signal(&self, source: ActivitySource); }`.
- `WorkService` implements it (`services/work/tracker.rs`); its fallible entry `WorkService::activity(source) -> Result<()>`;
  `input()`, `phone_action()`, `photo_committed(s)` stay as thin calls of it.
- `History::set_activity(Arc<dyn ActivitySignal>)` (set in `App::build` after the work tracker); `History::record_held`
  gains `edit: bool`; `Act.not_an_edit` (attributes, `Fill defaults`).
- `psm_integrations::session_actions::edit_signal(h, item_id)`: an edit that records no history step.
- Log line: `work.activity signal not recorded` (warning, with the error and the source).
- Test stem: `crates/testkit/tests/suite/manager/mt1a_activity.rs`.

### 4.11 MTC1 corrections backend
- Core snapshot: `StepView.measured`; separate read `MeasuringDrawings { views: Vec<MeasuringViewDrawing> }`, with `MeasuringDrawingFile { path, sha, width, height }` and `MeasuringPlacedLine { line_id, dimension_id, a, b }`.
- The read uses the existing `IllustratorApi` port beside the illustrator. `AppHandles::measuring_drawings(session_id)` resolves the effective guide and set, reads each ready view example, and asks `lines_on_example` for placed ends. The run is checked at the command/phone edge.
- Mac command: `measuring_drawings_get(run_id)`; phone routes: `GET /api/phone/v1/measuring/drawings` and `GET /api/phone/v1/measuring/view_drawing?run_id&view_id&sha`. The file route uses the sha for its cache rule. `/measuring/drawing` and `/measuring/lines` are retired.
- A list count is the field value, else the run's per-step answer, else the stored nonempty list length. `ReekonTape::new` connects without a memory request; explicit memory and manual modes still request one.

### 4.13 MTC2 Mac corrections
- Core: `MeasuringService::start_over(ctx, run_id)` (refused `invalid_value` "nothing to clear"; undo label `Start over`);
  `AttributesService::clear_values(item_id, keys, label) -> usize` (one undo step). Runtime `MeasuringRuntime::start_over`.
- Mac command `measuring_start_over(run_id) -> MeasuringSnapshot` → `measuringStartOver` (ACTION); the drawings read
  `measuringDrawingsGet(runId)` (READ) · `qk.measuringDrawings(runId)` = `['measuring', 'drawings', runId]` ·
  `reads.measuringDrawings(runId)`. Phone route `POST /api/phone/v1/measuring/start_over` `{run_id}` → `{measuring: snapshot}`.
- `lib/measuring/zoom.ts`: `zoomToLine(line, {width, height}, size)`, `letterbox`, `inFrame`, `contextBox`, consts
  `ZOOM_FILL = 0.86`, `ZOOM_MAX = 2.5`, `ZOOM_END = 0.15`, `ZOOM_ACROSS_LINE = 0.4`, `ZOOM_ACROSS_SIDE = 0.2` (the old
  `zoomTo` stays until the phone moves, MTC3). `lib/measuring/words.ts`: `NOT_MEASURED`, `START_OVER_ENTRY`,
  `START_OVER_QUESTION`, `START_OVER`, `CANCEL`. `StepDrawing.NO_DRAWING`.
- Test stems: `crates/testkit/tests/suite/tape/mtc2_start_over.rs`; `features/measuring/__tests__/{mtc2_drawing,
  mtc2_dimensions}.test.tsx`; `lib/measuring/__tests__/mtc2_zoom.test.ts`; the workspace row `mtc2_c4_…` in
  `features/workspace/__tests__/id3_place_send_keep.test.tsx`.

### 4.14 MTC3 phone corrections (names chosen by the implementer, the plan's delegated choice)
- `apps/desktop/src/lib/measuring/run.ts`: the run's rules shared by both screens — `RunAction` (`choose`, `type`,
  `count`, `continue`, `back`, `done`, `start_over`), `runSubject(runId)` = `measuring:<run_id>`, `predictRun(run, action)`,
  `nextEmpty(steps, position)`, `firstEmpty(steps)`, `hasValue(step)`, `typedNumber(text)`, `MAX_COUNT`.
- `lib/measuring/useRunLane.ts`: `useRunLane(stored, transport)` → `{shown, act}`, `RunLaneTransport`, `addToRunLane(runId, action)`.
- `lib/measuring/drawing.ts`: `drawingTarget(views, step)`, `endsOf(line)` (the phone's copy of the Mac's `StepDrawing` rule).
- Phone `api.ts`: `measuringDrawings` (READ), `measuringViewDrawingUrl` (HELPER), `measuringStartOver` (ACTION);
  `measuringDrawingUrl`, `measuringLines` removed (routes retired by MTC1). `query.ts`: `pk.measuringDrawings(runId)`,
  `useMeasuringDrawings(token, runId)`. `PhoneDrawing.NO_DRAWING`, `STAGE`.
- Mac `features/measuring/runAction.ts`: `sendRunAction(runId, action)`, `macRunTransport(runId)`, `runLaneAction(runId, action)`.
- Test stems: `phone/__tests__/{mtc3_phone, mtc3_drawing}.test.tsx`; `features/measuring/__tests__/mtc3_mac_lane.test.tsx`.

## 5. Contract resolution (MC-MT* → milestone · unit)
The repository has no architecture contract system (`architecture/` absent); the charter's standing rules and flow §4
are the baseline. 10I's contracts are resolved as:
| Contract | Where it is built | Criteria (served) |
|---|---|---|
| MC-MT1 reading | MT1·U1 | MT1·C1–C3 |
| MC-MT2 run acceptance (deepened by MT6–MT8, MT11) | MT1·U2 | MT1·C5–C10 |
| MC-MT3 reading → value (deepened by MT10) | MT1·U3 | MT1·C11 |
| MC-MT4 port, tape service, pipeline | MT1·U1 (port, service, window, memory); MT5·U2 (the adapter only reports) | MT1·C1–C3; MT5·C6 |
| MC-MT5 status, texts, Health, reconnect, Settings › Tape | MT1·U1 (state, texts, Health), MT1·U4 (pick/forget backend, Health after a rebuild), MT2·U1/U3 (menu, page), MT4·U1 (drawer), MT5·U2 (policy, Bluetooth states) | MT1·C4, C16(e), C17; MT2·C4, C12–C13; MT3·C7(c); MT4·C2; MT5·C4–C6 |
| MC-MT6 run life, views, one holder | MT1·U2 (arming, joining, closing, `run_changed`), MT1·U4 (holder across rebuilds, window load), MT3·U1 (phone views, 60 s), MT3·U2 (request ids) | MT1·C5–C6, C16; MT2·C2; MT3·C2, C5–C6; MT4·C1 |
| MC-MT7 steps, order, next empty, pause, acceptance table | MT1·U2 | MT1·C7–C10; screens MT2·C5–C9, MT4·C6–C8 |
| MC-MT8 list steps and count | MT1·U3 | MT1·C13–C14; MT2·C8; MT4·C7(c) |
| MC-MT9 count field setting, tape setting | MT1·U3 (storage, validation), MT1·U4 (tape slot), MT2·U3 (Settings field) | MT1·C15, C17; MT2·C11 |
| MC-MT10 writing a value | MT1·U3 | MT1·C11–C12 |
| MC-MT11 snapshot and delivery | MT1·U4 (Mac event, rev, bridge), MT3·U1 (phone GET and socket), MT2·U2, MT4·U2 (screens keep the highest rev, typing, notices) | MT1·C18; MT3·C1, C3–C4; MT2·C7; MT4·C5 |
| MC-MT12 Properties fields | MT1·U4 (read and write), MT3·U2 (phone routes), MT2·U1, MT4·U1 (screens) | MT1·C19; MT3·C7; MT2·C3; MT4·C3–C4 |
| MC-MT13 REEKON adapter | MT5 | MT5·C1–C8 |
| MC-MT14 fake tape, dev seam | MT1·U1 (fake), MT1·U4 (dev tape, command), MT2·U2 (DEV button), MT5·U3 (port choice) | MT1·C20; MT2·C10; MT5·C7(b) |
| **Ledger** | M-MT1: MT1·C1–C3, C6(e), C8 · M-MT2: MT1·C9–C10 · M-MT3: MT1·C11–C12 · M-MT4: MT1·C4(f), C16; MT5·C4, C6(b) · M-MT5: MT5 Manual try-out (hardware; operational, not a CI row) · M-MT6: MT1·C18; MT3·C1, C3–C4, C6 · M-MT7: MT1·C5(f), C6; MT3·C2(b), C5 · M-MT8: MT5·C1–C3 · M-MT9: MT1·C13–C15 | |
Structurally held (no row until its trigger): a capable adapter (`marks_origin = true`) sends the origin itself and no
window is kept (MC-MT4) — trigger: the first adapter declaring it; the live blade value (MC-MT13 "only if cheap") —
trigger: a correction that plans it.

## 6. Delegated choices decided once (each one sentence in a narrative's "Choices made for you")
- The run holder lives beside the App (as the phone server does), not inside it; a settings save never touches it.
- The tape button sits in the product form's header ("Measure") and in the Dimensions strip's heading; the strip shows
  only when the session has drawings, so the form's button is the one always there.
- The tape button stays usable for a type with no guide: it opens the popup (Properties still useful) and Dimensions
  says `No dimensions set for <type>` with a link to Settings › Dimensions; the button's tooltip says the same.
- The popup shows while the Mac holds a view of the run; the × leaves the run to the phone if one views it.
- Each step's drawing is the session's drawing of the first view that draws its line, with that line highlighted and no
  numbers baked in (the typed value is drawn over it); without one, the view's kept reference drawing; without either
  (no illustrator), a plain square with the view name.
- A Dimension field whose stored unit is not cm shows its number with its unit.
- Settings › Tape sits after Dimensions in the Settings list, and lists nothing until a tape is awake nearby
  (`No tape found nearby. Wake the tape with a press.`).
- The development tape (debug builds with `PSM_DEV_TAPE=1`) appears in Settings › Tape as "Development tape" and the
  popup shows a dashed "Press tape" button in debug builds only.
- The hardware check is a small terminal command (`psm-tape-check`) that uses the same tape code as the app; macOS asks
  the Terminal for Bluetooth the first time.

## 7. Environment (verified on this Mac, 2026-12-12, this worktree at `2be399e0`)
### 7.1 Tools and commands
| What | Command (repo root unless stated) | Measured |
|---|---|---|
| Node | `node --version` | v22.22.3 |
| Rust | `cargo --version` / `rustc --version` | cargo 1.99.1, rustc 1.99.1 |
| Frontend deps | `apps/desktop/node_modules` present (341 entries) | no `npm ci` needed; `@tanstack/react-query` ^5.108.7, `radix-ui` 1.8.1, `motion` 14.6.0, `lucide-react` 1.61.0, `vitest` 5.0.5 |
| Build dir | `.cargo/config.toml` `target-dir = "apps/desktop/src-tauri/target"` | 8.4 GB, warm (built 2026-12-12 06:41) |
| Behaviour tests, one stem | `cargo test -p psm-testkit --test suite -- cr34_decimal_list::` | 7 passed in 0.84 s; 1 s wall (warm); this track: `-- tape::` |
| UI tests (phone, query, workspace) | `cd apps/desktop && npx vitest run src/phone src/lib/query src/features/workspace` | 90 files, 761 tests, all passed, 9 s |
| UI tests, this track | `cd apps/desktop && npx vitest run src/features/measuring src/lib/measuring src/features/settings src/phone` | — |
| btleplug | `~/.cargo/registry/src/*/btleplug-0.13.5` present; a scratch crate (`/tmp/psm_btle_probe`, outside the repo) resolved `btleplug = "=0.13.5"` with 90 packages **online**; `--offline` fails (`bluez-async`, a Linux-only dependency, is not in the local index) | MT5 needs the network once for `Cargo.lock` |
| Bindings | `cd apps/desktop && npm run build && cd ../.. && cargo test -p psm-desktop export_bindings` | regenerates `apps/desktop/src/services/bindings.ts` |
| Dev app on scratch data with the development tape | `cd apps/desktop && PSM_DEV_TAPE=1 PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev` | — |
| Hardware check (owner, MT5) | `cargo run -p psm-integrations --bin psm-tape-check -- --seconds 120` | never run by a session |

### 7.2 Rules
One cargo command at a time, never in the background, never piped into `head` (flow §4A). The full Rust suite is about
9 minutes warm; it runs once per Rust milestone (§7.3). No session starts a Bluetooth scan (§3).

### 7.3 Closing gate (MT1, MT3, MT5), once, one command after the other
`cd apps/desktop && npm run build` · `cargo test --workspace --no-fail-fast` · `cargo clippy --workspace --all-targets -- -D warnings` ·
`cargo fmt --all -- --check` · `cd apps/desktop && npm run typecheck` · `npm test`. MT2, MT4: §3 Closing gate. If one
command exceeds 10 minutes, it may be run per crate; the handoff lists each run. If reality disagrees with this table,
the session updates it.

### 7.4 External shapes grounded for this track (charter rule 17)
- **btleplug 0.13.5** (`~/.cargo/registry/src/*/btleplug-0.13.5`, read 2026-12-12): `CentralEvent` (`src/api/mod.rs`
  481–511: `DeviceDiscovered`, `DeviceUpdated`, `DeviceConnected`, `DeviceDisconnected`, `ManufacturerDataAdvertisement
  { id, manufacturer_data: HashMap<u16, Vec<u8>> }`, `ServiceDataAdvertisement { id, service_data: HashMap<Uuid, Vec<u8>> }`,
  `ServicesAdvertisement { id, services: Vec<Uuid> }`, `RssiUpdate`, `StateUpdate(CentralState)`); `CentralState { Unknown,
  PoweredOn, PoweredOff }` (466–473); `ScanFilter { services: Vec<Uuid> }` (214–219); `ValueNotification { uuid,
  service_uuid, value: Vec<u8> }` (89–98); `PeripheralProperties` `local_name`, `manufacturer_data`, `service_data`,
  `services` (184–208); `Peripheral::{mtu, properties, connect, discover_services, read, write, subscribe,
  notifications}` (337–416); `Error::PermissionDenied` (`src/lib.rs` ~118) returned by `run_corebluetooth_thread` when
  authorization is neither `AllowedAlways` nor `NotDetermined` (`src/corebluetooth/internal.rs` 2015–2025: the prompt
  shows at the first creation); manufacturer data split into `u16` company id (little-endian) and the rest
  (`src/corebluetooth/central_delegate.rs` 456–465: the id is **removed** from the bytes); scans with duplicates allowed
  (`internal.rs` 1940–1958); `mtu()` = `maximumWriteValueLength + 3` (`internal.rs` 52–66). The `BleLink` seam (§4.4)
  carries exactly these shapes; `ScriptedLink` fakes only shapes they can produce.
- **REEKON T1M bytes:** `evidence/reekon_t1m.md` S2, S12–S16, S24–S27, S31–S32 (fixtures of MT5·C1–C3 are built byte by
  byte from those figures; projection checks them).
- **Phone request ids, turns and 409s:** `crates/integrations/src/phone/{routes.rs (action, action_by, request_of),
  requests.rs, wire.rs (error_code, FEATURES)}` as they are today.

## 8. Tracker and milestones
Each plan file's **Tracker** line is that milestone's row (sessions change only that line). Current: all five
`NOT_STARTED` (2026-12-12). Counts derived from the plan files (`grep -cE '^\| MT[0-9]·C[0-9]+\([a-z]\)'` for rows;
distinct `MT<n>·C<k>` for criteria), 2026-12-12:
| Id | Builds | Units | Criteria | Rows | Implementer | Difficulty | Projection | depends_on | Useful on its own |
|---|---|---|---|---|---|---|---|---|---|
| `MT1_tape_and_run` | tape port and service, fake tape, the run, writes, lists, count field, tape setting, Mac commands and events, development tape | 4 | 20 | 95 | default | high | no | — (10I RATIFIED, D40) | no screen yet; the backend the rest stands on |
| `MT2_mac_measuring` | tape button, the popup (Properties → Dimensions) built to the design, the ⋯ menu, Settings › Dimensions count field, Settings › Tape, Health | 3 | 13 | 42 | opus | normal | no | MT1 | **yes: measure on the Mac by typing, and with the development tape** |
| `MT3_phone_api` | the phone routes, socket messages, phone views (60 s), request ids, the phone's Properties and drawing | 2 | 8 | 25 | default | normal | no | MT2 | no new screen |
| `MT4_phone_measuring` | the phone's Fill item properties page: Properties and Dimensions to the design, keypad, drawer | 2 | 8 | 25 | opus | normal | no | MT3 | **yes: measure from the phone** |
| `MT5_reekon_adapter` | the REEKON T1M adapter (decoder, adverts, connect, reconnect, battery, keyboard mode, Info.plist) and the hardware check | 3 | 8 | 31 | default | high | **yes** | MT4 | **yes: the real tape (owner's hardware check, M-MT5)** |
| **Total** | | **14** | **57** | **218** | | | | | |

## 9. Sequencing
`MT1_tape_and_run` → `MT2_mac_measuring` → `MT3_phone_api` → `MT4_phone_measuring` → `MT5_reekon_adapter`, strictly. The
owner's suggested cut is kept. Reason for the adapter last: it is the one milestone with a projection gate, which stops
the runner for the orchestrator whenever the projection asks for amendments; placed last, such a stop never holds up
the phone work. A run that stops: after MT1, nothing new on screen (the backend and its tests); after MT2, the Mac popup
with typed entry, the development tape in debug builds, both Settings pages; after MT3, nothing new on screen; after MT4,
the phone page; after MT5, the real tape. Typed entry with no tape works from MT2 on.

## 10. Log
- **v1 (2026-12-12, planner).** Created from 10I (RATIFIED, D40) and `prompts/reviewer/tape_plan_r1.md`. Planning
  findings beyond the book: the run holder is kept outside `App` with a per-action `HandlesFn` (the phone server's
  pattern) so no `App`/`SettingsSetContext` field changes and an App rebuild is invisible (MC-MT6); the event observer
  must queue, not lock (the run's own write emits `SessionChanged` inside the lock); `received_at` is stamped at the sink
  so "before arming / before ready" (MC-MT7 rows 3, 10) is decidable with `ManualClock`; MC-MT11's step gains `drawing`
  (additive) so both screens can show the view name and highlight the line; the phone needs two drawing routes (it cannot
  read the Mac's files); a phone action's answer nests the snapshot under `measuring` because `routes.rs`
  `with_session` writes its own `rev` at the top level; Health is per App (`App::build` makes a new `HealthService`),
  so the runtime re-applies the `tape` entry after a rebuild; `btleplug` resolves only online; 09D (approved on its
  branch) touched the same registries, so edits there are append-only.
- 2026-12-12 (orchestrator): corrections batch after the owner's hardware check and use of the build (D45, D46): plans `MTC1_corrections_backend` (default), `MTC2_mac_corrections` (opus), `MTC3_phone_corrections` (opus), one unit each, in that order; registry sections "MTC1"…"MTC3" are added by their implementers in §4.
