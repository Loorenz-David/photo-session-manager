---
phase: MT1_tape_and_run
title: The tape and the measuring run, backend — tape port, tape service (repeats, sync window, statuses, Health), the fake tape, the one measuring run (views, arming, closing, steps, the acceptance table, the review pause, choosing, typing, Done), writing values (forms, rounding, undo verbs, limits), list steps and their count, the count field setting, the tape setting, the run holder across App rebuilds, the Mac commands and events, the development tape
difficulty: high
projection: no
depends_on: []
blocked_on: none
---
# MT1 — The tape and the measuring run (book `10I` MC-MT1…MC-MT12, MC-MT14; backend)

**Tracker:** APPROVED 2026-12-12 (opus, re-review r2, APPROVED_WITH_NOTES) — B1-1 and B2-1 resolved; no MUST; notes N1–N10 in `backlog_tape/MT1_tape_and_run.md`

(This line is the milestone's tracker row. Sessions change only this line of this file. MT1 depends on 10I being
RATIFIED with its inventory ratified: header "RATIFIED 2026-12-11 … inventory done 2026-12-12 (D40)".)

## Goal
The whole measuring backend, proven with the fake tape on the production path: `master_plan_tape.md` §4.1–§4.5, §4.7
(services, keys, bridge only). Nothing new on screen; MT2 builds the Mac popup on these commands.
**Not here:** any screen (MT2, MT4); phone routes and phone views (MT3: the service accepts `View::Phone` but nothing
attaches one yet); the REEKON adapter and the reconnect policy (MT5); Bluetooth of any kind.

## How to work this plan (flow.md §10, master_plan_tape.md §3)
One runner phase of 4 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `MT1·C<n>(<row>)`. Tests are named after their row (`mt1_c9b_pause_499_then_500`).
- **Open details:** book `10I` §Inventory additions (MC-MT4…MC-MT12, MC-MT14), MC-MT1…MC-MT3; `08D` §4, §5.1, §16;
  `05A` MC-9; MC-30 (history); `master_plan_tape.md` §4, §6; then the smallest option. Record each under
  **Assumptions** in the Review log.
- **Test homes:** `crates/testkit/tests/suite/tape/{mod.rs, mt1_tape.rs, mt1_run.rs, mt1_writes.rs, mt1_settings.rs}`
  (one `mod tape;` line appended to `crates/testkit/tests/suite/main.rs`); the command rows in
  `apps/desktop/src-tauri/src/mt_tests.rs` (new; `#[cfg(test)] mod mt_tests;` in `src/lib.rs`); the window rows in
  `apps/desktop/src/lib/query/__tests__/mt1_bridge.test.ts`; unit tests of the core mechanisms in their files.
- **The harness** (U1 builds it): `crates/testkit/src/fake_tape.rs` `FakeTape` implements `TapePort` (MC-MT14):
  `item(device_id, uuid, length_um)`, `item_with(device_id, uuid, length_um, TapeModes)`, `sync()`
  (`SyncRequested`), `status(TapeStatus)`, `battery(u8)`, `malformed(detail)`, `candidate(TapeCandidate)`,
  `burst(device_id, first_uuid, n, length_um, gap_ms, &ManualClock)` (n items, the clock advanced `gap_ms` between
  them), and `calls() -> Vec<TapeCall>` (`UseDevice(Option<String>)`, `Scan(bool)`, `Reconnect`).
  `crates/testkit/src/tape.rs` `TestTape::start(&a)` (a `MeasuringRuntime::manual` over `a.app.handles()` with a
  `FakeTape` and `a.clock`), `TestTape::start_following(&a, Arc<Mutex<AppHandles>>)` (as `TestPhone::start_following`:
  the test stores the rebuilt App's handles there), `t.fake`, `t.runtime`, `t.press(uuid, length_um)` (fake item, then
  `pump()`), `t.pump()`, `t.wake()`, `t.events()` (the `MeasuringChanged`/`TapeChanged` events heard on the App's hub,
  in order), `t.snapshot()`. The default device id in tests is `"a1b2c3d4e5f60708"`.
- **Pump semantics (the only way rows 3 and 10 are decidable):** the sink stamps `received_at` from the clock when the
  adapter emits; nothing is processed until `pump()`; commands never drain the queue. A test that emits, then advances
  the clock and opens or chooses, then pumps, has a reading received before arming / before ready.
- **Fixtures:** a guide built through the existing services in the test (as `cr34_decimal_list.rs` builds item type
  `table` with `decimal` and `decimal_list` fields and a guide): item type `table`; form fields `width` (decimal, cm),
  `depth` (decimal, cm), `height` (decimal, cm), `extension_lengths` (decimal_list, label "Extension lengths"),
  `extensions` (integer, label "Extension count", min 0), `legacy_size` (dimension with units incl. cm), `material`
  (text); guide dimensions Width, Depth, Height, Extensions (field `extension_lengths`, count field `extensions`), in
  that order. Undo labels use the field's label ("Measure Extension lengths", "Set Extension count"); notices and the
  count question use the guide dimension's label ("How many Extensions? …"). Builders in `tape/mod.rs`.
- §3's Perimeter rule applies. **Declared additions** (each listed in the handoff): every `GuideDimension { … }` literal
  gains `count_key: None` and every `GuideSetChange { … }` literal `count_key: None, count_changed: false` (or
  `..Default::default()` where a `Default` exists); `crates/testkit/tests/suite/p01_storage_identity.rs` (if it lists
  columns) gains the new columns; `apps/desktop/src-tauri/src/lib.rs` test lists of commands (the `id2_c29c` pattern)
  gain the §4.5 commands; a test asserting the exact `FEATURES` or `Error` code list gains the appended entries.
- **Never in the suite:** Bluetooth, a tape, the network, Shopify, Capture One.
- **Reviewer notes** go to `docs/implementation/backlog_tape/MT1_tape_and_run.md`.
- **Implementer:** the runner default (Codex; Claude Opus when Codex is out). The plan sets no `implementer:` key.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Tape domain, port, mechanisms, `TapeService`; `FakeTape`, `TestTape`; Health and the tape event | 4 | 18 | yes (core, testkit) |
| U2 | The run: domain, `MeasuringService` (views, arming, closing, steps, order, acceptance table, pause, choose, type, Done); `MeasuringRuntime` (pump, wake, observer) | 6 | 36 | yes (core, integrations, testkit) |
| U3 | Writing: value forms, `set_value_as`, limits, undo verbs; list steps and the count; the count field setting and its storage | 5 | 21 | yes (core, infra) |
| U4 | Holder across rebuilds, the tape setting, Properties read/write, Mac commands, events, bindings, window services/keys/bridge, development tape, guide | 5 | 20 | yes (core, infra, integrations, desktop, window services) |
| **Total** | | **20** | **95** | |

---

## U1 — Tape port, tape service, the fake tape

**Goal:** `master_plan_tape.md` §4.1 (tape part), §4.2 (`mechanisms/tape.rs`, `services/tape.rs`), MC-MT1, MC-MT4,
MC-MT5 (status, texts, Health, battery — not the reconnect policy), MC-MT14 (fake).

**Files:** `crates/core/src/domain/tape.rs` (new), `crates/core/src/domain/mod.rs`, `crates/core/src/ports/tape.rs`
(new), `crates/core/src/ports/mod.rs`, `crates/core/src/mechanisms/tape.rs` (new), `crates/core/src/mechanisms/mod.rs`,
`crates/core/src/services/tape.rs` (new), `crates/core/src/services/mod.rs`, `crates/core/src/events.rs` (append
`TapeChanged`, `TapeCandidatesChanged`), `crates/testkit/src/fake_tape.rs` (new), `crates/testkit/src/tape.rs` (new;
completed in U2), `crates/testkit/src/lib.rs`, `crates/testkit/tests/suite/tape/{mod.rs, mt1_tape.rs}` (new),
`crates/testkit/tests/suite/main.rs`.

**Core mechanisms (unit-tested in their file):** `DuplicateMemory` (bound 4 096, oldest out first, per device);
`SyncWindow` arithmetic (open at `mono`, extend to `item.mono + 2000`, `stored` iff `mono < end`); `reading_id` format;
`status_text` over all 13 status/reason pairs (the table of MC-MT5, exact strings of `master_plan_tape.md` §4.9).

**Ordered tasks:** 1. domain and port types (serde as §4.1). 2. the mechanisms with their unit tests. 3. `TapeService`
(`handle` in MC-MT4's order: stamp is given; negative → `tape.refused` and `negative = true`; duplicate → dropped
(debug log); else memory, reading with origin by the window; `Status`/`Battery`/`Candidate`/`Malformed` update the
state and `note`; `advance(now)` closes the window and sets `connected`). 4. `FakeTape`, a first `TestTape` that pumps
into `TapeService` only (U2 puts the run behind it). 5. Health and `TapeChanged` (emitted by the runtime in U2; in U1
asserted through `TestTape`'s state reads, the events from U2 on — rows (d) of C4 run green at the end of U2).

**Criteria**
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MT1·C1(a) | `TestTape` (tape service) | no sync; `item("a1b2c3d4e5f60708", 0x2a, 1_203_500)` with flags REL\|BACK | one reading: `reading_id = "a1b2c3d4e5f60708:0000002a"`, `length_um = 1203500`, `modes = {relative: true, center: false, from_back: true}`, `origin = live`, `received_at.wall_ms` = the clock's `now_ms` at the emit | MC-MT1, MC-MT4 |
| MT1·C1(b) | `TestTape` | the same `(device, 0x2a)` again; then `status(Reconnecting)`, `status(Connected)`, the same pair again | no reading either time; log `tape.duplicate` at debug | MC-MT4, M-MT1 |
| MT1·C1(c) | `TestTape` | uuids 1…4 097 on one device, then uuid 1 again, then uuid 4 097 again | uuid 1 gives a reading (it left the memory, the oldest, when the 4 097th entered); uuid 4 097 gives none | MC-MT4 (4 096 bound) |
| MT1·C1(d) | `TestTape` | `(dev A, 7)` then `(dev B, 7)` | two readings (memory is per device) | MC-MT4 |
| MT1·C2(a) | `TestTape`, `ManualClock` | `sync()`; `item(…, 1, 500_000)` at +0 | reading `origin = stored`; tape state `status = syncing`, text `Loading tape memory…` | MC-MT4, M-MT1 |
| MT1·C2(b) | `TestTape`, `ManualClock` | after C2(a)'s item: advance 1 999, `item(…, 2, …)`; advance 1 999 from it, `item(…, 3, …)`; advance 2 000 from it, `item(…, 4, …)` | items 2 and 3 `stored` (each moved the end); item 4 `live`; state `connected` from the `advance` that closed the window | MC-MT4, M-MT1 |
| MT1·C2(c) | `TestTape`, `ManualClock` | `sync()`, nothing more; advance 1 999 then `wake()`; advance 1 then `wake()` | `syncing` after the first; `connected` after the second (end = sync + 2 000) | MC-MT4 |
| MT1·C2(d) | `TestTape`, `ManualClock`, a run in `ready` on `width` (U2) | `sync()`; `burst(dev, 100, 1000, 900_000, 1)` (1 000 items, 1 ms apart); advance 1 999 after the last, `item(…, 5000, …)`; advance 2 000, `item(…, 5001, 1_000_000)` | the 1 000 burst readings and item 5000 are `stored`: no attribute of the item changed; item 5001 writes `width = "100"` | MC-MT4, MC-MT7 row 2, M-MT1 |
| MT1·C2(e) | `TestTape` | `sync()`; a repeat of an already-seen pair and a negative item arrive at +1 500 | both extend the window (end = their mono + 2 000); neither gives a reading | MC-MT4 ("repeats and refused ones included") |
| MT1·C3(a) | `TestTape`, a run open (U2) | `item(…, 9, -1)` | no reading; log `tape.refused device=a1b2c3d4e5f60708 uuid=00000009 um=-1`; the run's snapshot gets notice `{code: negative, text: "A negative length is not used"}`; no attribute changed | MC-MT4, MC-MT7, M-MT1 |
| MT1·C3(b) | `TestTape` | `malformed("opcode 13 len 20")` | no reading; log `tape.malformed …`; tape state `note = "A tape message could not be read"`; no run notice | MC-MT4 |
| MT1·C3(c) | `TestTape` | after C3(b), a good item | `note` back to `null` | MC-MT4 |
| MT1·C4(a) | `TestTape` (tape state) | `status(s)` for each of the 13 status/reason pairs of MC-MT5 | state `{status, reason?}` serialised as §4.1 and `text` exactly the table's string (§4.9) | MC-MT5 |
| MT1·C4(b) | `TestTape`, `a.app.health_check()` | `status(NeedsAction{bluetooth_off})` | Health has code `tape`, sentence `Measuring tape: Turn Bluetooth on` | MC-MT5 |
| MT1·C4(c) | `TestTape`, Health | then `status(Connected)`; again `NeedsAction{not_found}`, then `use_device(None)` (forget, U4 path) | `tape` cleared after `Connected`; set again, then cleared on forget | MC-MT5 |
| MT1·C4(d) | `TestTape`, `t.events()` | `status(Connecting)`, `status(Connecting)`, `battery(82)` | exactly two `TapeChanged` (the repeat changes nothing), each the whole state; the second has `battery = 82` | MC-MT5, MC-MT11 |
| MT1·C4(e) | `TestTape` | `candidate({device_id: Some("0011…"), name: "T1M", model: Some("T1M 16 ft"), battery: Some(70)})`, then a keyboard-mode candidate (`device_id: None`, `keyboard_mode: true`) | `t.runtime.candidates()` lists both (no duplicate on a repeat of the same id); one `TapeCandidatesChanged` per change | MC-MT4, MC-MT5 |
| MT1·C4(f) | `TestTape` | `status(Connected)`, the tape sleeps (no event for 10 minutes: advance 600 000, `wake()`) | status stays `connected`; no event | MC-MT5 (sleep is not a disconnect), M-MT4 |

**Unit test commands:** `cargo test -p psm-core tape` · `cargo test -p psm-testkit --test suite -- tape::mt1_tape::`

---

## U2 — The measuring run

**Goal:** `master_plan_tape.md` §4.1 (measuring part), §4.2 (`mechanisms/measuring.rs` order/acceptance parts,
`services/measuring.rs`), §4.4 (`MeasuringRuntime`: pump, wake, observer); MC-MT2, MC-MT6 (Mac view; phone views in
MT3), MC-MT7, MC-MT11 (rev, one snapshot per change).

**Files:** `crates/core/src/domain/measuring.rs` (new), `crates/core/src/mechanisms/measuring.rs` (new),
`crates/core/src/services/measuring.rs` (new), the three `mod.rs`, `crates/core/src/error.rs` (append three errors and
their codes), `crates/core/src/events.rs` (append `MeasuringChanged`), `crates/integrations/src/measuring/mod.rs`
(new), `crates/integrations/src/measuring/no_tape.rs` (new), `crates/integrations/src/lib.rs` (`pub mod measuring;`),
`crates/integrations/src/session_actions.rs` (helpers `pub(crate)`, `write_field` extracted — no behaviour change),
`crates/testkit/src/tape.rs`, `crates/testkit/tests/suite/tape/mt1_run.rs` (new).

**Core mechanisms:** `next_empty` (own list's later missing entries first, then the first later available step
without a value; no wrap); `decide` (the 11 rows, first match wins); the review pause comparison (`now ≥ until`).
Unit tests in `mechanisms/measuring.rs` over plain step tables. The **hazard** to keep: the runtime's event observer
only queues; the run's own write emits `SessionChanged` while the run lock is held.

**Ordered tasks:** 1. snapshot types (§4.1), errors. 2. `next_empty`, `decide` + unit tests. 3. `MeasuringService`:
attach/detach, arming (Properties when MC-MT12 gives a field — U4 completes the field list; until then the service
asks a `has_properties(item)` callback the runtime implements with `session_actions::fields`), order on entering
Dimensions from `DimensionGuideService::for_session`, availability, has-a-value, phases, `advance`, the table, choose,
type (the U3 write is a stub returning `Ok` in U2 if U3's `set_value_as` is not there yet — U2's write rows run green
at the end of U3), Done, closing, `rev` seeded `max(1, now_ms) × 1000`. 4. `MeasuringRuntime::manual` and `start` (thread:
pump on each event; wake at `min(tape.next_deadline, run.next_deadline)`), the sink stamp, `observe_carried` queuing
`SessionChanged`/`ActiveSessionChanged`. 5. `NoTape`. 6. `TestTape` completed.

**Criteria**
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MT1·C5(a) | `t.runtime.open(Mac, s)`, `s` the active session of a `table` item whose rule has a condition key in the form | open | snapshot `run = {page: properties, phase: null, position: null, views: {mac: true, phones: []}, header: {item_type: "table", id_line: <sku>}}`, `run_id = 1`, `rev` > the seed | MC-MT6, MC-MT11, MC-MT12 |
| MT1·C5(b) | `open(Mac, s)`, an item with no Properties field (no rule, no count field) and a guide | open | `page = dimensions`, `phase = ready`, `position = {step: 0}` (first available without a value), steps in guide order | MC-MT6, MC-MT7 |
| MT1·C5(c) | `open(Mac, s)` twice (the second after `continue_to_dimensions` and one reading) | open again | same `run_id`, page, position and values (joined, not re-armed) | MC-MT6 |
| MT1·C5(d) | `open(Mac, s)` with no item on `s` (Unassigned) | open | `Err(NothingToMeasure)` (code `nothing_to_measure`); no run; no event | MC-MT6 |
| MT1·C5(e) | `open(Mac, s2)`, `s2` not the active session | open | `Err(SessionChanged)` (code `session_changed`); no run | MC-MT6, §4.5 |
| MT1·C5(f) | a run on item X of `s`; the session's item rewritten to Y by SQL on `a.app.paths.db()` **with no event**; `open(Mac, s)` | open | snapshot `closed = {run_id: 1, why: rearmed}` emitted, then a new run `run_id = 2` on Y | MC-MT6, M-MT7 |
| MT1·C6(a) | a run on Dimensions | `done(run_id)` | one snapshot `{run: null, closed: {run_id, why: done}}`; log `measuring.closed run=1 why=done` | MC-MT6, M-MT7 |
| MT1·C6(b) | a run viewed by the Mac only | `leave(Mac, run_id)` | `closed.why = views_left` | MC-MT6, M-MT7 |
| MT1·C6(c) | a run on `s`; another session made active (`session_switch::open`), `pump()` | — | `closed.why = session_switched` | MC-MT6, M-MT7 |
| MT1·C6(d) | a run on item X of `s`; the session's item set to Y by SQL, then `SessionChanged{s}` emitted on `a.app.handles().events`; `pump()` | — | `closed.why = item_changed`; deleting the item instead (SQL) and emitting gives the same | MC-MT6, M-MT7 |
| MT1·C6(e) | after C6(a) | `t.press(77, 1_000_000)`; `choose(old_run_id, 0, None)` | the reading writes nothing (log `tape.no_run uuid=0000004d`); the action → `Err(RunChanged)` (code `run_changed`), no snapshot | MC-MT6, MC-MT7 row 1, M-MT1, M-MT7 |
| MT1·C6(f) | a run `run_id = 2` (after a rearm) | `type_value(1, 0, None, "40")` | `Err(RunChanged)`; nothing written; `rev` unchanged | MC-MT6, M-MT6 |
| MT1·C7(a) | a session whose set in use (08D §16) differs from the Original (it leaves out `depth`) | enter Dimensions | steps are the set's effective guide (no `depth`), guide order, `dimension_id`, `key`, `label`, `hint`, `required` as the guide | MC-MT7 |
| MT1·C7(b) | four guide dimensions made unavailable: `field_missing`; field not an active definition; field `material` (text); a Dimension field whose units lack `cm` | enter Dimensions | each `available = false` with `reason` exactly §4.9's step reasons; none is ever `position`; `next_empty` skips them | MC-MT7 |
| MT1·C7(c) | `width` stored invalid (`valid = false`), `depth` valid | enter Dimensions | position = `width` (invalid counts as empty); `depth` has a value | MC-MT7 |
| MT1·C7(d) | on Dimensions, a guide dimension added in Settings (service call) | next snapshot; then `back_to_properties`, `continue_to_dimensions` | steps unchanged until Back; after Continue the new step is there | MC-MT7 |
| MT1·C7(e) | on Dimensions at `depth`, `width` changed by `a.attributes(..).set_value` and `SessionChanged` emitted; `pump()` | — | the snapshot shows the new `width` value; position still `depth`; emitted once (content changed) — a second `SessionChanged` with nothing changed emits nothing | MC-MT7, MC-MT11 |
| MT1·C8(a) | no run | `t.press(1, 1_000_000)` | no attribute of any item changed; log `tape.no_run` | MC-MT7 row 1, M-MT1 |
| MT1·C8(b) | a run in `ready(width)`; `sync()` | an item at +10 | ignored (stored); notice `{code: syncing, text: "Tape memory still loading"}`; nothing written | row 2, M-MT1 |
| MT1·C8(c) | an item emitted at t0; advance 5; `open(Mac, s)` (straight to Dimensions); `pump()` | — | ignored, logged `tape.ignored run=1 why=before_arming`; no notice; nothing written | row 3, M-MT1 |
| MT1·C8(d) | a run on Properties | `t.press(…)` | ignored; notice `{properties, "Continue to measure first"}` | row 4, M-MT1 |
| MT1·C8(e) | a run in `asking_count(extension_lengths)` | `t.press(…)` | ignored; notice `{count_needed, "How many Extensions? Enter the number first"}` (U3 brings the run there; the label is the step's) | row 5, M-MT1 |
| MT1·C8(f) | a run `at_done` | `t.press(…)` | ignored; notice `{at_done, "Choose a dimension to measure it again"}` | row 6, M-MT1 |
| MT1·C8(g) | `ready(width)`; an item emitted at t0; advance 5; `choose(run, 1, None)` (depth, `ready_since = t0+5`); `pump()` | — | ignored, logged `why=before_ready`; nothing written | row 10, M-MT1 |
| MT1·C9(a) | `ready(width)` | `t.press(1, 1_203_500)` | `width = "121"`; snapshot `phase = reviewing`, `position = {step: 0}`, `last_write = {step: 0, value: "121", rev}`; log `measuring.write run=1 step=0 key=width value=121 verb=Measure` | row 11, M-MT2 |
| MT1·C9(b) | after C9(a) | advance 499, `wake()`; advance 1, `wake()` | still `reviewing` at step 0; then `ready` at step 1 (`depth`) | MC-MT7 pause, M-MT2 |
| MT1·C9(c) | after C9(a), advance 300 | `t.press(2, 455_000)` | `depth = "46"`, `width` still `"121"`; `reviewing(depth)` with `until` = this reading + 500 | row 9, M-MT2 |
| MT1·C9(d) | `reviewing(height)`, every later available step has a value | `t.press(…)` | nothing written; `phase = at_done`; notice `{nothing_left, "Nothing left to measure"}` | row 7, M-MT2 |
| MT1·C9(e) | `reviewing(height)`, next-empty is `extension_lengths` with count unknown | `t.press(…)` | nothing written; `phase = asking_count`, position the list step; notice `count_needed` | row 8, M-MT2 |
| MT1·C9(f) | steps width (value), depth (empty, unavailable), height (empty); `ready(width)` chosen | press, advance 500, `wake()` | `width` rewritten; position moves to `height` (forward, skipping the value-less unavailable step and never wrapping to an earlier empty step) | MC-MT7 next-empty, M-MT2 |
| MT1·C10(a) | `reviewing(depth)`; `choose(run, 0, None)` | — | `phase = ready`, position `width`, nothing written, no history step; a following press writes `width` (Retake) | choosing, M-MT2 |
| MT1·C10(b) | `ready(width)` | `type_value(run, 1, None, "45,5")` | `depth = "45.5"` (not rounded); `phase = reviewing(depth)`; undo label `Type Depth` | typed values, MC-MT10 |
| MT1·C10(c) | `ready(width)` | `type_value(…, "abc")`, `"-1"`, `""` | each `Err(InvalidNumber)` (code `invalid_number`); nothing written; `rev` unchanged | typed values |
| MT1·C10(d) | width and height valued, depth empty, list with count 2 and one entry | `done(run)` | `closed.why = done`; the Done note value `empty_count = 2` in the last open snapshot (entries count once per step) | Done |
| MT1·C10(e) | `ready(width)`; the `width` definition removed from the item type's form after entering Dimensions | `t.press(…)` | nothing written; `width` `available = false`, reason `Not a field of this item's form`; position moves to next-empty; notice `{write_failed, "Width could not be saved"}` | MC-MT7 write failure |
| MT1·C10(f) | `width = "121"` stored; `choose(width)` | `t.press(…, 1_203_500)` | no new history step (equal value, M16); the run moves as after a write (`reviewing(width)`) | MC-MT10 |

**Unit test commands:** `cargo test -p psm-core measuring` · `cargo test -p psm-testkit --test suite -- tape::mt1_run::`

---

## U3 — Writing values, list steps, the count field

**Goal:** `master_plan_tape.md` §4.2 (`set_value_as`, value forms, count field service), §4.3 (storage); MC-MT3,
MC-MT8, MC-MT9 (count field), MC-MT10.

**Files:** `crates/core/src/services/attributes.rs` (`set_value_as`), `crates/core/src/mechanisms/measuring.rs`
(forms), `crates/core/src/services/measuring.rs` (write path, lists, asking), `crates/core/src/domain/dimension_guide.rs`
(`count_key`, `count_changed`), `crates/core/src/services/dimension_guide.rs`, `crates/core/src/mechanisms/dimension_guide.rs`,
`crates/core/src/ports/store.rs` (if the guide store trait needs the column), `crates/infra/src/sqlite/ensure.rs`,
`crates/infra/src/sqlite/store.rs`, `crates/infra/src/sqlite/guide.rs`, `crates/testkit/tests/suite/tape/mt1_writes.rs`
(new).

**Core mechanisms:** `cm_from_um` (`(um + 9_999) / 10_000`, `i64`); `reading_value` per kind (decimal string, list with
entry i replaced or appended, never past `|L|+1`; Dimension `{"value", "unit": "cm"}`); `typed_number` (comma → dot,
≥ 0, MC-9 canonical). Unit tests in `mechanisms/measuring.rs` (1 203 500 → 121; 1 200 000 → 120; 1 → 1; 0 → 0;
`"45,5"` → `"45.5"`; `"1e3"`, `"-0.1"` refused).

**Ordered tasks:** 1. `set_value_as` (label `"{verb} {label}"`, `set_value` delegates with `"Edit"`; history's
coalescing untouched). 2. The run's write: through `AttributesService::new(store, clock, integration).with_history(history)`,
`Provenance::Human`, then `item_changed(item_id)`; `out_of_limits` from the stored `valid = false`; equal value → no step.
3. List steps: count read per visit; asking; entries; beyond-count display. 4. Storage: `ensure_tape_columns`, guide SQL
reads/writes of `count_key`, set changes. 5. `dimension_count_field`, `set_dimension_count_field`, clearing on a field
change to a non-list.

**Criteria**
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MT1·C11(a) | `ready(width)` (decimal) | presses of 1 203 500, 1 200 000, 1, 0 µm, each after choosing `width` | stored `width` = `"121"`, `"120"`, `"1"`, `"0"` (JSON strings), provenance `human` | MC-MT3, MC-MT10, M-MT3 |
| MT1·C11(b) | a guide with one more dimension on `legacy_size` (Dimension, units incl. cm); `ready(legacy_size)` | press 1 203 500 | stored `{"value": "121", "unit": "cm"}`; the step's display value `"121"` | MC-MT10, M-MT3 |
| MT1·C11(c) | `TestApp::with_fake_shop()`, a linked item | three presses and one typed value | `a.fake_shop().mutation_ops()` unchanged; the published session becomes dirty as any attribute edit does | MC-MT10 (nothing for the shop), M-MT3 |
| MT1·C11(d) | `width` definition with `max = 100` | press 1 203 500 | stored `"121"` with `valid = false`; the step has no value (`position` can return to it); the run moves on; notice `{out_of_limits, "Width: 121 is outside the field's limits"}` | MC-MT10 |
| MT1·C12(a) | list `extension_lengths` count 3, empty | two presses (second inside the pause) | two history steps `Measure Extension lengths` (not merged); undo once restores the list to one entry | MC-MT10, M-MT3, M-MT9 |
| MT1·C12(b) | after a press on `width` and a move to `depth` | `a.history().undo(session)` | `width` back to its previous value; the run's position stays `depth`; `width` shows empty and is not revisited by itself (next-empty from `depth`) | MC-MT7 undo, M-MT3 |
| MT1·C12(c) | a reading, a typed value and a count answer | read the history labels | exactly `Measure Width`, `Type Depth`, `Set Extension count`; the Mac form's two consecutive edits of one key still merge into one `Edit` step (unchanged) | MC-MT10, M-MT3 |
| MT1·C13(a) | `extensions = 3` (count field), list empty | enter the list step, press 600 000 ×3 (each after the pause) | entries 1, 2, 3 written in order (`["60"]`, `["60","60"]`, `["60","60","60"]`); then the next empty step | MC-MT8, M-MT9 |
| MT1·C13(b) | `extensions = 3`, list `["60"]` | `choose(run, list, Some(3))` | position `{step: list, entry: 2}` (the first missing, no gap); a press writes `["60","70"]` | MC-MT8, M-MT9 |
| MT1·C13(c) | `extensions = 3`, list `["60","61","62"]` | `choose(run, list, Some(2))`; press 700 000 | `["60","70","62"]` (replace) | MC-MT8, M-MT9 |
| MT1·C13(d) | `extensions = 1`, list `["60","61","62"]` | enter the step | `entries = [{1, "60", beyond_count: false}, {2, "61", true}, {3, "62", true}]`; the step has a value; no press ever writes entries 2–3 | MC-MT8, M-MT9 |
| MT1·C13(e) | the list step current with count 2 read; `extensions` set to 4 elsewhere (`session_actions` write) | two presses | the step keeps count 2 (two entries, then the next step); choosing the step again reads 4 | MC-MT8 (one count per visit) |
| MT1·C14(a) | `extensions` empty, list `["60","61"]` | enter the list step | `phase = asking_count`, the step's `count = 2` (prefill, the stored length); `position = {step: list}` | MC-MT8 |
| MT1·C14(b) | `asking_count` | `answer_count(run, list, 3)` | `extensions = "3"` written, history `Set Extension count`; `phase = ready`, position entry 3 | MC-MT8, MC-MT10, M-MT9 |
| MT1·C14(c) | `asking_count`, a list dimension with **no** count field | `answer_count(run, list, 2)` | nothing written to any field; the run keeps 2 for this step; `ready` on entry 1 | MC-MT8 |
| MT1·C14(d) | `asking_count` | `answer_count(…, 0)`; on another run `answer_count(…, 100)`; with `extensions` `max = 5`, `answer_count(…, 6)` | 0 → the step has a value, the run moves to next-empty; 100 and 6 → `Err(InvalidNumber)`, nothing changes | MC-MT8 |
| MT1·C15(a) | `DimensionGuideService::dimension_count_field(list_dim, Some("extensions"), None)` | call | saved; `get("table")` dimension carries `count_key = "extensions"`; `for_session` likewise | MC-MT9, M-MT9 |
| MT1·C15(b) | count field on `width` (decimal); on the list with `material` (text) and with `nope` (no definition) | calls | `Err(InvalidValue)` with reasons `a count field needs a list measurement` and `the count field must be a whole-number field of this item type`; nothing saved | MC-MT9, M-MT9 |
| MT1·C15(c) | a set `B`; `set_dimension_count_field(B, list_dim, None)` | call; read Original and set | the set's effective guide has `count_key = null` and the change is `changed`; the Original keeps `extensions`; bringing the dimension back deletes the set's row (count change included) | MC-MT9, M-MT9 |
| MT1·C15(d) | the list dimension's field changed to `width` (decimal) via `dimension_field` | call | `count_key` cleared in the Original and in every set, one transaction | MC-MT9 |
| MT1·C15(e) | the store reopened twice (`kill_and_restart`) | — | the four columns exist once (`ensure_tape_columns` idempotent); values kept | MC-MT9 |

**Unit test commands:** `cargo test -p psm-core measuring` · `cargo test -p psm-testkit --test suite -- tape::mt1_writes::`

---

## U4 — Holder, settings, Properties, commands, events, development tape

**Goal:** `master_plan_tape.md` §4.3 (`Settings.tape`), §4.4 (`properties.rs`, `dev_tape.rs`, runtime command
surface, Health re-applied after a rebuild), §4.5 (commands, events, startup), §4.7 (services, keys, bridge);
MC-MT6 (holder), MC-MT9 (tape setting), MC-MT11 (Mac), MC-MT12, MC-MT14 (seam).

**Files:** `crates/infra/src/settings_file.rs`, `crates/core/src/services/settings.rs` (allow `"tape"`),
`crates/integrations/src/lib.rs` (`"tape"` in `prepare`'s simple keys), `crates/integrations/src/measuring/{mod.rs,
properties.rs (new), dev_tape.rs (new)}`, `crates/integrations/src/session_actions.rs` (count keys accepted through
`write_field` only from `measuring::properties`), `apps/desktop/src-tauri/src/commands/measuring.rs` (new),
`apps/desktop/src-tauri/src/commands/dimension_guide.rs`, `apps/desktop/src-tauri/src/commands/mod.rs`,
`apps/desktop/src-tauri/src/lib.rs` (`collect_commands!`, `TauriEvents`, `run()`), `apps/desktop/src-tauri/src/mt_tests.rs`
(new), `apps/desktop/src/services/bindings.ts` (generated), `apps/desktop/src/services/measuring.ts` (new),
`apps/desktop/src/services/dimensionGuide.ts`, `apps/desktop/src/lib/query/{keys.ts, reads.ts, bridge.ts,
readGuard.ts}`, `apps/desktop/src/lib/query/__tests__/mt1_bridge.test.ts` (new),
`crates/testkit/tests/suite/tape/mt1_settings.rs` (new), `docs/guide/{02_architecture.md, 03_rules_and_principles.md,
04_change_impact.md, 05_working.md}`.

**Core mechanisms:** none new (wiring).

**Ordered tasks:** 1. settings slot and simple key. 2. `properties.rs` (fields (1) ∪ (2), item type choice, header) and
the count-key extension of the write. 3. Runtime surface + Health re-application: on every `pump`/`wake` the runtime
compares the current handles' `health` `Arc` with the one it last set and re-applies `tape` (an App rebuild creates a
new `HealthService`, `crates/integrations/src/lib.rs` `App::build`); while the status is `needs_action` the production
thread wakes at least once a second for this. 4. Commands and events (§4.5), `run()` wiring (port choice, saved tape
told at start), `mt_tests.rs`. 5. Bindings; `services/measuring.ts`, read-guard classes, keys, reads, bridge. 6.
`DevTape` behind `#[cfg(debug_assertions)]` and `PSM_DEV_TAPE=1`; `tape_dev_press` registered only in debug. 7. Guide.

**Criteria**
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MT1·C16(a) | `TestTape::start_following`, a run on Dimensions at `depth` with `width = "121"` | `a.settings_set(json!({"sku_prefix": "TB"}))` (rebuilds the App); the test stores the new handles; `t.press(…, 455_000)` | the snapshot after the rebuild has the same `run_id`, page, position and values; the press writes `depth = "46"` through the **new** App's store (read back via the new handles); the history step is in the new App's history | MC-MT6, M-MT4 |
| MT1·C16(b) | a run at `depth` | `status(Reconnecting)`, `status(Disconnected{away})`, `sync()` + advance 2 000 + `wake()`, `status(Connected)` | run's item, page, position and values unchanged; no `MeasuringChanged` caused by any of them | MC-MT6, M-MT4 |
| MT1·C16(c) | the production port `NoTape` (no tape chosen; state `disconnected · not_chosen`) bound in `MeasuringRuntime::manual` | open, Continue, `type_value(run, 0, None, "88")` | `width = "88"`; tape state text `No tape chosen — pick one in Settings › Tape` | MC-MT6, M-MT4 |
| MT1·C16(d) | a run viewed by the Mac only | `window_loaded()` | `closed.why = views_left` (a reload drops the earlier Mac view) | MC-MT6 |
| MT1·C16(e) | status `needs_action · bluetooth_off`; the App rebuilt (C16(a)'s save); `wake()` | `health_check()` on the new App | Health lists `tape` with `Measuring tape: Turn Bluetooth on` | MC-MT5, MC-MT6 |
| MT1·C17(a) | `a.settings_set(json!({"tape": {"device_id": "a1b2c3d4e5f60708", "name": "T1M"}}))` | save | `settings.json` holds the slot; the App is **not** rebuilt (the `handles().store` `Arc` is the same before and after) | MC-MT9 |
| MT1·C17(b) | command `tape_choose("a1b2c3d4e5f60708", "T1M")` (`mt_tests.rs`, `MeasuringState` over a `FakeTape`) | invoke | the slot saved; `FakeTape::calls()` ends with `UseDevice(Some("a1b2c3d4e5f60708"))`; answer is the tape state | MC-MT5, MC-MT9 |
| MT1·C17(c) | `tape_forget()` after C17(b) with status `needs_action · not_found` | invoke | slot `{device_id: null, name: null}`; call `UseDevice(None)`; Health `tape` cleared (the port then reports `disconnected · not_chosen`) | MC-MT5 |
| MT1·C17(d) | `run()`'s startup wiring (`measuring::startup(port, settings)` the shared function it calls) with a saved slot; with none | start | `UseDevice(Some(id))` once; with none, no call | MC-MT9 |
| MT1·C18(a) | `t.events()`, from open through Continue, two presses, a choose, Done | — | one `MeasuringChanged` per change; each the whole snapshot; `rev` strictly increasing, the first > `max(1, now_ms) × 1000` at start | MC-MT11, M-MT6 |
| MT1·C18(b) | `measuring_get` command after C18(a)'s third event | invoke | equals that event's snapshot | MC-MT11, M-MT6 |
| MT1·C18(c) | the window bridge (`mt1_bridge.test.ts`) | `measuring_changed` with rev 5, then rev 4, then rev 6 | the kept `qk.measuring()` is rev 5, still 5, then 6; `tape_changed` writes `qk.tape()` whole | MC-MT11 |
| MT1·C19(a) | `measuring_properties(s)` (command) for a `table` item whose rule keys `shape`, `material` and list `extension_lengths` with count field `extensions` (not a rule key) | invoke | `fields` = the rule keys in rule order that the form has, then `extensions` (kind `integer`); `item_type = "table"`; `item_types` the picker's list | MC-MT12 |
| MT1·C19(b) | `measuring_field_set(run, "extensions", 2)`; `measuring_field_set(run, "price", …)` | invoke | `extensions = "2"`, history step `Edit Extension count`, the Mac form's change notice made; `price` → `Err(InvalidValue)` | MC-MT12 |
| MT1·C19(c) | a session whose item has no item type | `measuring_properties`; `measuring_item_type_set(run, "table")` | `fields = []`, `item_type = ""`; after the set, `ItemsService::set_type` applied and the fields are `table`'s | MC-MT12 |
| MT1·C19(d) | an item with no SKU and barcode `"4006381333931"` | open | `header.id_line = "4006381333931"`; with a SKU, the SKU | MC-MT12 |
| MT1·C20(a) | `mt_tests.rs` over `mock_builder()` | invoke each §4.5 command once on a fresh state | each answers its declared type (no panic); `measuring_open` on a missing session → `session_changed`; the commands are in `specta_builder()`'s list | §4.5 |
| MT1·C20(b) | debug build, `MeasuringState` with a `DevTape` | `tape_dev_press(1_203_500, false)` on a run in `ready(width)` | `width = "121"`; `tape_dev_press(…, true)` sends `SyncRequested` first: ignored as stored | MC-MT14 |
| MT1·C20(c) | `DevTape` | `use_device(Some(id))`; `scan(true)`; `reconnect()` | state `connected`, name `Development tape`, battery 100; one candidate `Development tape` (`00000000000000d1`, `T1M 16 ft`); `reconnecting` then `connected` | MC-MT14, §4.4 |
| MT1·C20(d) | `cr30_read_guard.test.ts` (unchanged) | run | green with every new export of `services/measuring.ts` and `dimensionGuide.ts` in its class | §3 Read guard |

**Unit test commands:** `cargo test -p psm-testkit --test suite -- tape::` · `cargo test -p psm-desktop mt_tests` ·
`cd apps/desktop && npm run build && cd ../.. && cargo test -p psm-desktop export_bindings` ·
`cd apps/desktop && npx vitest run src/lib/query`

---

## Files expected to change
As each unit lists. New: everything marked new in §4 of `master_plan_tape.md` for MT1. Edited: `crates/core/src/{events.rs,
error.rs, domain/mod.rs, domain/dimension_guide.rs, ports/mod.rs, mechanisms/mod.rs, mechanisms/dimension_guide.rs,
services/mod.rs, services/attributes.rs, services/dimension_guide.rs, services/settings.rs}`, `crates/infra/src/{settings_file.rs,
sqlite/ensure.rs, sqlite/store.rs, sqlite/guide.rs}`, `crates/integrations/src/{lib.rs, session_actions.rs}`,
`crates/testkit/src/lib.rs`, `crates/testkit/tests/suite/main.rs`, `apps/desktop/src-tauri/src/{lib.rs, commands/mod.rs,
commands/dimension_guide.rs}`, `apps/desktop/src/services/{bindings.ts, dimensionGuide.ts}`,
`apps/desktop/src/lib/query/{keys.ts, reads.ts, bridge.ts, readGuard.ts}`, the guide files.

## Delegated choices (implementer decides; record under Assumptions)
- The internal shape of `MeasuringService` (state enum, how steps are cached) and the exact signatures of the
  mechanisms, as long as §4's public names hold.
- How the runtime's thread waits (a `Condvar` with timeout or a channel `recv_timeout`) — never a busy loop.
- The `has_properties` callback shape between core and integrations (U2), removed or kept after U4.
- Log levels besides those §4.10 names.
- The notice `id` sequence (any strictly increasing `u64`).

## Manual try-out (owner; on this Mac, about 5 minutes)
Nothing new on screen yet. To see the backend work:
1. `cd ~/Desktop/Developer/Photo-Session-Manager-tape`
2. `cargo test -p psm-testkit --test suite -- tape::` — every line ends `ok` (about 90 tests).
3. `cargo test -p psm-testkit --test suite -- tape::mt1_tape::mt1_c2d` — the 1 000-reading memory burst fills nothing.

## Closing gate
`master_plan_tape.md` §7.3, once, in order. Bindings regenerated and committed. The handoff names every declared
addition used.

## Guide files
`docs/guide/02_architecture.md` (a "Measuring tape" section: port, tape service, run holder outside `App`, pump/wake,
snapshot, events), `03_rules_and_principles.md` (rule: no test or session starts a Bluetooth scan or creates a BLE
manager; the run holder's observer queues, never locks), `04_change_impact.md` (changing the guide's dimension shape →
`count_key` literals; changing `set_value` → `set_value_as`; adding an App handle → the runtime resolves per action),
`05_working.md` (`PSM_DEV_TAPE=1`, the tape test stem).

## Review log
- **2026-12-12 · implement r1 (codex, then the Opus relaunch after codex's capacity limit).** Built: U1 tape service
  (port, duplicate memory, sync window, live/stored readings, status text, Health `tape`); U2 the measuring run
  (`MeasuringService`, mechanisms next-empty / acceptance table / review pause / forms, the count question, undo
  verbs Measure/Type/Set, notices, whole revisioned snapshot, close reasons); U3 `MeasuringRuntime` outside `App`
  (per-action handles, queued session events, pump/wake, Health re-applied after a rebuild), `NoTape`, `DevTape`
  (`PSM_DEV_TAPE=1`, debug only), Properties (rule keys + count field, item type set); U4 the guide's count field
  (`count_key` on dimensions and set changes, `dimension_count_field`, `set_dimension_count_field`, clearing on a
  field change), the tape settings slot, the §4.5 commands (all `pub async fn`, typed DTO answers in the bindings),
  events, the window bridge and its query keys. Tests: one per C1–C20 row in `tape::` (89), `mt_tests.rs` (C17(b,c),
  C18(b), C20(a,b)), `mt1_bridge.test.ts` (C18(c)); unit tests for the measuring mechanisms (5).
  Assumptions: `has_properties` callback kept (delegated); an untyped item arms on Properties (so the type can be
  chosen); the pump continues past one failed input and returns the first error; `wake` advances the run only at a
  deadline; a failed measured write becomes notice `write_failed` and the run moves on; `TestTape` keeps a shadow
  `TapeService` for U1's reading rows; C19(a)–(c) asserted at the runtime the commands call (C20(a) covers the
  command layer). Deviations: `set_value_as` checks a Decimal field's min/max for Measure/Type (MC-MT10 assumes
  `set_value` already does; codebase MC-9 checks only list entries — fold-back candidate); C15(a) passes
  `Some("shopify")` (with `None` there is no form, so the count field is refused); C11(c) per MC-6 a measured write
  and a form edit both leave `change_seq`, so the test asserts equality with a form edit rather than "dirty";
  `TestTape::start_following` takes `Arc<Mutex<TestApp>>`; codex's extra `SessionChanged` on an item write removed
  (not in the contract); `tape_scan`/`tape_reconnect` answer `Result<(), _>` (async commands with `State` must);
  registry entries appended at list ends (§3). Declared additions used: `count_key: None` in the research crates'
  `GuideDimension` literals; `p01_storage_identity` columns; `id2_c29c` command list; the same column lists in
  `ic2_sets` / `id2_guide` (same kind as p01's, not named in the plan).
- **2026-12-12 · review r1 (opus) — CHANGES_REQUESTED.** Gate: tracker IMPLEMENTED, checkpoints `50679e3f`,
  `dcffa51e`, `6c9849d7` in `git log`; committed paths equal the declared perimeter (declared additions included).
  Closing gate §7.3 re-run on `dc2c84ac` (tree = `6c9849d7` + the review prompt): `npm run build` 0 · `cargo test
  --workspace --no-fail-fast` 0 (suite 2418, psm-core 303, psm-desktop 157, integrations 171, research 704/136/34) ·
  clippy `-D warnings` 0 · fmt 0 · typecheck 0 · `npm test` 296 files / 2126 tests. Verified correct: MC-MT4 order
  (negative → duplicate → reading; repeats and refused items move the window), the 4 096 per-device memory, the sync
  window arithmetic (1 999 stored, 2 000 live), the 11-row acceptance table and its first-match order, the 500 ms pause,
  next-empty forward without wrap and own-list-first, arming/joining/rearming and the five close reasons, `run_changed`
  on stale ids, value forms and `ceil` rounding, undo verbs that never coalesce, list entries contiguous and beyond-count
  kept, one count per visit, the count question (prefill, write, 0…99 and the field's min/max), the count field's
  storage/validation/set override/clearing, the holder across App rebuilds (writes through the new handles, Health
  re-applied), the tape slot without rebuild, the commands (thin, async, DTO JSON equal to the core types), the window
  bridge, `DevTape`/`tape_dev_press` behind `cfg(debug_assertions)`, H1–H8 (no shop call, no Bluetooth dependency).
  **B1-1 (route production):** `MeasuringService::type_value` writes the requested `(step, entry)` instead of the
  position `choose` settled on; probe: count 3, stored `["60"]`, `type_value(run, 3, None, "70")` stored `["70"]`
  (entry 1 overwritten), `type_value(run, 3, Some(3), "71")` → `invalid_value` (MC-MT7 typed values, MC-MT8 no gaps).
  **B2-1 (route production):** `TestTape::state()` reads a second `TapeService` the harness feeds and `TestTape::wake()`
  advances it itself, so C2(a)/(b)/(c)/(e), C3(b)/(c), C4(a)/(f) cannot fail if the runtime's tape state is wrong
  (flow §5 B2, "asserts the fixture"). Notes N1–N8 in `backlog_tape/MT1_tape_and_run.md`. Probe declaration:
  `crates/testkit/tests/suite/tape/mt1_writes.rs` had one temporary test appended and was restored byte-identical
  (shasum checked); no production file touched.
- **2026-12-12 · fix 1 (opus).** B1-1: `MeasuringService::type_value` writes to `run.position` after `choose` (the
  requested `Position` only as a fallback), so a list value with no entry or a later entry fills the first missing
  entry; test `mt1_b1_1_a_typed_list_value_fills_the_first_missing_entry` (count 3, `["60"]`: `None` → `["60","70"]`,
  `Some(3)` → `["60","71"]`). B2-1: `TestTape::state()` returns `runtime.tape_state()`, `TestTape::wake()` only wakes
  the runtime; the copy stays for `readings()`; the unused `clock` field removed; C4(e) asserts
  `t.runtime.candidates()` (was the copy's, same defect, plan row names the runtime). Gate §7.3 (cargo tests per crate:
  testkit, then the rest): build 0 · testkit 2419 · other crates green (psm-research-tool `u3_report_and_replay` a22_c3a
  / a22_c4b failed once under the parallel workspace run, green on both reruns, untouched code) · clippy 0 · fmt 0 ·
  typecheck 0 · `npm test` 296 / 2126.
- **2026-12-12 · re-review r2 (opus) — APPROVED_WITH_NOTES.** Perimeter: `678a2365` touches only the six allowed files
  (C4(e)'s one-line assertion change is the declared, plan-conforming B2-1 follow-on). B1-1 resolved: `type_value`
  writes to `run.position` after `choose` (list: `min(requested|first_missing, first_missing)`; stored entry kept →
  replace; full list and non-list unchanged); test `mt1_b1_1_…` asserts the exact stored lists at `t.runtime` and
  bites on the r1 wrong outcomes. B2-1 resolved: `TestTape::state()` = `runtime.tape_state()`, `wake()` only wakes the
  runtime; C2(c) now reddens if the runtime stops advancing its tape service. Checks on `f6161ae1` (clean): `tape::` 90 ·
  psm-core 303 · psm-integrations 171 · clippy 0 · fmt 0 · typecheck 0; full testkit not re-run (all `TestTape` /
  `type_value` users covered; implementer stamp 2419 on the same production tree). Triage: nothing blocking, no MUST.
  New notes N9 (fix handoff misstates the `asking_count` write position: it is the requested entry, not entry 1;
  unchanged behaviour, joins N3) and N10 (`psm-research-tool` a22_c3a/a22_c4b flaky under parallel load). No probes.
