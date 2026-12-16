---
phase: UCg_tape_attends
title: Usage correction UC20 — while a measuring run is open the tape adapter attends (retrieves an already-connected tape, scans continuously, retries 1-2-4-8 s then every 8 s, never gives up, shows "Searching — press the tape's button"); every Bluetooth step is time-bounded; Retry re-reads Bluetooth and forgets stale handles; the Mac stays awake while a run is open
difficulty: high
projection: done (r0 twice, 2026-12-16; v3 folds the second round)
depends_on: [UCf_measuring_opens_and_drawings]
blocked_on: none
---
# UCg — The tape attends while measuring (book `10I` §Corrections after a work day 14–16; E43; correction UC20)

**Tracker:** APPROVED (2026-12-16, opus, review r1: APPROVED_WITH_NOTES — 29 rows verified at their boundaries; review-mode checks green; H1–H8 hold; notes N1–N3 in the lane backlog)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of `plans/UCf_measuring_opens_and_drawings.md`.)

## Goal
While a measuring run is open (Mac or phone), the tape adapter **attends**: it first asks the system for a tape that is
already connected to this Mac (`retrieve_peripherals` on the tape's sync service), else scans continuously; it retries a
reachable tape at 1, 2, 4, 8 s and then every 8 s for as long as the run is open, never ending in "away", "not found"
or "connect failed", and shows **"Searching — press the tape's button"** between attempts. Every Bluetooth step of a
connect and every disconnect is bounded (10 s), so "Reconnecting…" can no longer hang. Retry and Bluetooth coming back
re-read the system's Bluetooth state and forget stale handles (the latent no-op of the evidence). The Mac holds an
idle-sleep assertion while a run is open and releases it when the last run closes. When no run is open, the tape
behaves exactly as at `bbd5adc9` (MC-MT5).
**Not here:** the measuring page's opening and drawings (UCf); any new screen (the screens already show the status
`text`; only the dot's colour selector learns the new status); the tape's memory sync, readings and ⇧ (unchanged). The
hardware check (`10I` §16) is the owner's, in the Manual try-out — never a criterion, never run by a session.

## How to work this plan (flow.md §10, master_plan_uc_review.md §3)
One runner phase of 3 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `UCg·C<n>(<row>)`. Tests are named after their row (`ucg_c3a_<slug>`).
- **Open details:** book `10I` §Corrections after a work day 14–16 (verbatim), MC-MT5 (the policy it extends), MC-MT13
  (the connect sequence, the Serial Number check); `master_plan_uc_review.md` §4.2 (names), §5 AT and AW, §6 D-R5, D-R6,
  §7.3 (btleplug 0.13.5 shapes, grounded); then the smallest option. Record each under **Assumptions** in the Review
  log.
- **Projection** (`projection: yes`): a reviewer projects this plan before the implementer starts (master plan §3);
  read its ledger if one exists under `docs/implementation/handoffs/reviewer/` for this phase.
- **No Bluetooth.** No test, probe or command starts a scan or creates a btleplug `Manager`. Tests bind `FakeTape`
  (runtime rows) and `ScriptedLink` (adapter rows). `BtleplugLink`'s three new methods are covered by compiling and by
  the owner's hardware check; they get no suite row (as `BtleplugLink` today).
- **Declared re-derivations** (master plan §8; listed in the handoff with old and new outcome):
  `crates/testkit/tests/suite/tape/mt5_reekon.rs` `mt5_c6b_disconnect_starts_the_fast_phase_and_keeps_the_run` (a run is
  open, so the adapter attends: status `Reconnecting` → `Searching`; calls after the disconnect `[start_scan:<BATTERY>]`
  → `[retrieve:<SYNC>, start_scan:<BATTERY>]`); `mt5_c6c_bluetooth_off_on_and_denied` (calls after `PoweredOn`
  `[start_scan:<BATTERY>]` → `[power, forget, start_scan:<BATTERY>]`). Any other `mt5_*` test whose rig has a run open
  and that fails only because the adapter now attends is re-derived the same way, listed with old and new outcome.
- **Must stay green unchanged:** the policy unit tests `mt5_c4a`, `mt5_c4b`, `mt5_c4c` (not attending: MC-MT5's
  schedule, unchanged); every `mt5_*` rig without a run; every `tape::mt1_*`, `tape::mt3_phone`, `tape::mtc*` row; every
  `camera::*` sleep row (the camera keeps its own inhibitor).
- **Test homes:** C1 unit tests in `crates/integrations/src/measuring/reconnect.rs`; C2 unit tests in
  `crates/core/src/mechanisms/tape.rs`; C3–C6 in `crates/testkit/tests/suite/tape/ucg_attend.rs` (new; the `mt5_reekon.rs`
  `Rig` / `run_rig` patterns, copied — not imported, they are private); C7 in `crates/testkit/tests/suite/tape/
  ucg_runtime.rs` (new); `tape/mod.rs` gains both; C8 in `apps/desktop/src/features/measuring/__tests__/
  ucg_searching.test.tsx` and `apps/desktop/src/phone/__tests__/ucg_searching.test.tsx` (new).
- **Hangs in tests:** a scripted hang (`Script.hang`) never completes; the adapter's bound must end it. Rows that use a
  hang set `ReekonTape::set_step_timeout_ms(50)` first so the suite stays fast (real time; the policy's schedule stays on
  the manual clock).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The policy's attend mode and the `searching` status (pure) | 2 | 10 | yes (core, integrations) |
| U2 | The adapter: retrieve, attend scan, step bounds, Retry re-reads power and forgets; the link's three methods; the scripted link | 4 | 13 | yes (integrations, testkit) |
| U3 | The runtime follows open runs (attend, stay awake); both screens' dot; guide | 2 | 6 | yes (integrations, desktop, testkit, guide) |
| **Total** | | **8** | **29** | |

## Read first (whole milestone)
- Book `10I_measuring_tape.md` §Corrections after a work day 14, 15, 16; MC-MT5 (reconnect policy, the fast and slow
  phases, statuses), MC-MT13 (connect sequence, Serial Number), MC-MT6 (runs open on Mac and phone); changelog E43.
- `master_plan_uc_review.md` §3, §4.2, §5 AT, AW, §6, §7.3, §8; `master_plan_tape.md` §3 (no Bluetooth in sessions).
- Evidence: `docs/intention/evidence/usage_2026-12-15.md` §Tape (the day's log: "Reconnecting…" that never ended, Retry
  that did nothing after Bluetooth off/on, the tape connected to macOS but not to the app, the Mac sleeping in a run);
  `docs/intention/evidence/reekon_t1m.md` (S-facts, probes).
- Code: `crates/integrations/src/measuring/reconnect.rs` (whole file: `ReconnectPolicy`, `Phase`, `PolicyAction`,
  constants, `next`, `next_deadline`, unit tests and their `trace` helper); `crates/integrations/src/measuring/reekon/
  adapter.rs` (`Engine` ~90–130, `status` ~229, `command` ~250–380 incl. the Reconnect branch that returns early on
  `PoweredOff`, `event` ~400–460, `sequence` ~490–560, `connect`, `step_async`, `impl TapePort` ~645, `manual` ~143);
  `crates/integrations/src/measuring/reekon/link.rs` (`BleLink`, `LinkState`, `LinkError`, `BtleplugLink`);
  `crates/integrations/src/measuring/reekon/uuids.rs` (`SYNC`, `BATTERY_SERVICE`); `crates/core/src/ports/tape.rs`
  (`TapePort`); `crates/core/src/domain/tape.rs` (`TapeStatus`, `TapeState`); `crates/core/src/mechanisms/tape.rs`
  (`status_text` ~69); `crates/integrations/src/measuring/mod.rs` (`MeasuringRuntime`, `manual` ~83, `start` ~116,
  `health` ~188, the action methods, `wake`); `crates/integrations/src/measuring/dev_tape.rs`, `no_tape.rs`;
  `crates/infra/src/sleep.rs` (`IokitSleepInhibitor`); `crates/core/src/ports/system.rs` (`SleepInhibitor`);
  `crates/integrations/src/camera/runtime.rs` ~397 (`set_sleep_inhibitor`, the pattern);
  `apps/desktop/src-tauri/src/commands/measuring.rs` (`TapeStatusDto` ~234); `apps/desktop/src-tauri/src/lib.rs` ~3862
  (the production runtime start).
- Tests and fakes: `crates/testkit/src/fake_ble.rs` (`Script`, `ScriptedLink`), `crates/testkit/src/fake_tape.rs`
  (`FakeTape`, `TapeCall`), `crates/testkit/src/fake_sleep.rs` (`FakeSleepInhibitor::held`, `holds`),
  `crates/testkit/src/tape.rs` (`TestTape`), `crates/testkit/tests/suite/tape/mt5_reekon.rs` (`Rig`, `run_rig`,
  `mt5_c6b`, `mt5_c6c`).
- btleplug 0.13.5 installed source (master plan §7.3 lists the files and lines).

## What planning found (verified 2026-12-16, HEAD `bbd5adc9`)
- The adapter's Reconnect branch returns at once when the last power event was `PoweredOff`; a `PoweredOn` that the
  system never re-sent (Bluetooth toggled while the app slept) leaves Retry doing nothing — the evidence's "Retry did
  nothing".
- Only the connect step has a timeout (`connect_with_timeout`); `discover`, `read`, `subscribe`, `write_with_response`
  and `disconnect` can wait forever on CoreBluetooth — the evidence's endless "Reconnecting…".
- A tape that macOS already holds connected never advertises, so a scan never sees it; btleplug 0.13.5's
  `retrieve_peripherals` (services filter) is the system call that returns it. A retrieved peripheral has no advert, so
  the Serial Number check of the connect sequence is what confirms it is the chosen tape.
- `clear_peripherals` on CoreBluetooth disconnects still-connected peripherals silently, hence "forget only when not
  connected".
- The measuring runtime holds no sleep inhibitor; the camera's inhibitor is held only while the camera works.

## Unit 1 — The policy's attend mode, the `searching` status

**Unit id:** `UCg·U1` · **Rows:** UCg·C1–C2 · **Changes app files:** yes

### Goal
`ReconnectPolicy` learns attending (AT.1–AT.4 as policy inputs and outputs) and `TapeStatus::Searching` exists with its
text, without changing a single action of the non-attending schedule.

### Files
Edited: `crates/integrations/src/measuring/reconnect.rs` (`set_attending`, `Phase::Attend`, `PolicyAction::Retrieve`,
`ATTEND_RETRY_MS`, `ATTEND_RETRY_EVERY_MS`, `on_disconnect`/`on_seen`/`on_connect_failed`/`on_serial_mismatch`/
`next_deadline`/`next` attend branches), `crates/core/src/domain/tape.rs` (`Searching`), `crates/core/src/mechanisms/
tape.rs` (`status_text`), `apps/desktop/src-tauri/src/commands/measuring.rs` (`TapeStatusDto::Searching`), every
exhaustive match the compiler names.

### Core mechanisms (the only place unit tests are allowed)
- `ReconnectPolicy` attend mode (AT.1–AT.4) — C1.
- `status_text(Searching)`, the wire name — C2.

### Ordered tasks
1. `TapeStatus::Searching` (serde `searching`), `status_text` per §4.2, `TapeStatusDto` mapping.
2. `set_attending(on, now)`: on → per AT.1 (from Idle-with-target, Slow, or a Fast that already failed: enter
   `Phase::Attend`, push `Retrieve`, then `Status(Searching)` and `StartScan` unless scanning; from a Fast still looking:
   become Attend with `Retrieve` and `Status(Searching)`, no new `StartScan`); Idle → record only; Connected → remember
   only. Entering Attend restarts k at 0 and clears a pending attempt (L10). The flag survives `stop()`; `on_reconnect`
   and `on_disconnect` while it is set enter Attend (master plan AT.1, v2). Off → per AT.4 (Attend →
   `Slow { anchor: now, k: 1 }`, `StopScan`, the away/not_found status by `ever_seen`); Connected → remember only.
   The policy does not know whether a tape is chosen: the adapter calls `set_attending(on)` on every `attend(on)`; with
   no tape chosen the policy is `Idle` and only records the flag.
3. Attend branches: `on_disconnect` and `on_reconnect` while attending → Attend (as step 2's entry); `on_seen` → an attempt now if none is
   due; `on_connect_failed` → the next attempt due per AT.2 (k-th failure → `ATTEND_RETRY_MS[min(k,4)−1]`, then
   `ATTEND_RETRY_EVERY_MS`), `Status(Searching)`, scan again while waiting (also when Attend is entered from a fast phase
   waiting after a sighting, L11); never a `ConnectFailed`/`NotFound`/`Away`
   status; `next_deadline` covers the attempt due.
4. Keep every non-attending path byte-for-byte; the `mt5_c4*` unit tests must pass unchanged.

### Criteria (2 criteria, 10 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| UCg·C1(a) | `ReconnectPolicy` (unit; the file's `trace` helper) | a slow phase (fast phase ended unseen); `set_attending(true, t)` | actions at `t`: `Retrieve`, `Status(Searching)`, `StartScan`; then `Wait` | 10I §14 "first ask the system for a connected tape, else scan continuously"; AT.1 |
| UCg·C1(b) | the same | attending, a sighting at 0 s, every attempt failing (`on_connect_failed` at its start), traced 0–40 s | `Connect` at 0, 1, 3, 7, 15, 23, 31, 39 s exactly (filter the trace to `Connect` and `Status`); between attempts `Status(Searching)` (once per wait, no repeats); no other status | 10I §14 "1, 2, 4, 8 s, then every 8 s"; AT.2 |
| UCg·C1(c) | the same | as C1(b), traced to 300 s | `Connect` every 8 s to the end; never `Status(NeedsAction{ConnectFailed})`, `Status(NeedsAction{NotFound})`, `Status(Disconnected{Away})`; `wants_scan()` true at every wait | 10I §14 "never gives up while a run is open"; D-R6 |
| UCg·C1(d) | the same | a fast phase at 5 s, still scanning, no sighting; `set_attending(true)` | `Retrieve`, `Status(Searching)` — no second `StartScan` | AT.1 (v2, L1) "becomes the attend phase without restarting its scan"; 10I §14 "it first asks the system" |
| UCg·C1(e) | the same | `on_connected`; `set_attending(true)`; then `on_disconnect(t)` | nothing at `set_attending`; at the disconnect: `Retrieve`, `Status(Searching)`, `StartScan` | AT.1 "Connected → nothing", AT.3 |
| UCg·C1(f) | the same | attending, never seen; `set_attending(false, t)` at 20 s | `StopScan`, `Status(NeedsAction{NotFound})`; next `StartScan` at `t + 60 s` (and not before) | AT.4 |
| UCg·C1(g) | the same | attending, seen once, an attempt failed; `set_attending(false, t)` | `StopScan`, `Status(Disconnected{Away})`; next `StartScan` at `t + 60 s` | AT.4 |
| UCg·C1(h) | the same | not attending: the `mt5_c4a` input (a disconnect, every attempt failing) | the exact action trace `mt5_c4a` asserts (the test runs unchanged and passes) | 10I §14 "when no run is open, as before"; MC-MT5 |
| UCg·C2(a) | `status_text` (unit) | `TapeStatus::Searching` | `"Searching — press the tape's button"` | 10I §14 (the book's words) |
| UCg·C2(b) | serde (unit) | `TapeState` with status `Searching` serialised | JSON `"status":"searching"`; it deserialises back to `Searching` | D-R5, MC-MT5 wire names |

### Unit test commands
`cargo test -p psm-integrations --lib measuring::reconnect` · `cargo test -p psm-core mechanisms::tape`

## Unit 2 — The adapter attends

**Unit id:** `UCg·U2` · **Rows:** UCg·C3–C6 · **Changes app files:** yes

### Goal
`ReekonTape` implements `TapePort::attend` over the policy, the link's `retrieve_connected`, bounded steps, and Retry /
`PoweredOn` re-reading the power and forgetting stale handles.

### Files
Edited: `crates/core/src/ports/tape.rs` (`attend`), `crates/integrations/src/measuring/reekon/link.rs`
(`retrieve_connected`, `power`, `forget`; `BtleplugLink` implementations per §7.3), `crates/integrations/src/measuring/
reekon/adapter.rs` (`Command::Attend(bool)` or equivalent; `PolicyAction::Retrieve` handling; `STEP_TIMEOUT_MS`,
`set_step_timeout_ms`; the Reconnect and `PoweredOn` branches), `crates/integrations/src/measuring/dev_tape.rs`,
`crates/integrations/src/measuring/no_tape.rs` (`attend`: nothing), `crates/testkit/src/fake_ble.rs` (`Script.retrieved`,
`power`, `hang`; recorded `retrieve:`, `power`, `forget`), `crates/testkit/src/fake_tape.rs` (`TapeCall::Attend`), new
`crates/testkit/tests/suite/tape/ucg_attend.rs`, `crates/testkit/tests/suite/tape/mod.rs`, the declared `mt5_reekon.rs`
re-derivations.

### Core mechanisms
None new (the adapter's rows are behaviour rows over `ScriptedLink`).

### Ordered tasks
1. `TapePort::attend(on)`; `FakeTape` records it; DevTape/NoTape ignore it.
2. `BleLink::retrieve_connected`, `power`, `forget`; `BtleplugLink`: `retrieve_peripherals(RetrievePeripheralsOptions {
   identifiers: None, services: Some(services) })` → their ids (each also lands in the peers map, as a scanned one);
   `adapter_state()` → `LinkState`; `clear_peripherals()` and an emptied peers map. `ScriptedLink` per §4.2.
3. Adapter: `attend(on)` → only when a tape is chosen and the engine is not stopped by `update_needed`/`protocol`;
   `attend(true)` with a chosen tape, not connected, not stopped and the policy not in a fast phase still searching
   with no sighting (v3, P1) first does Retry's `power()` / `forget()` and clears `target` as Retry does (AT.1,
   AT.6; `PoweredOff` → `bluetooth_off` and the policy only records the flag), then `policy.set_attending(on, now)`;
   with no tape chosen it only calls `policy.set_attending(on, now)` (no link call). `Use(Some)`, Reconnect and
   `PoweredOn` call `on_reconnect` as today, which attends when the flag is set (AT.1 v2). While attending the
   `Disconnected` branch skips `Reconnecting` (L13). Retrieved peers in `ignored` are skipped; the first remaining
   peer becomes the target; one retrieve tries one peer (L12); `Retrieve` → `link.retrieve_connected(vec![SYNC])`; the first returned peer becomes the
   target and `policy.on_seen(now)` (a retrieved peer is a sighting); none → nothing (the policy's scan follows). Log
   `tape.attend on=`, `tape.retrieve found=`.
4. Wrap every link call of `sequence` and every `disconnect` in `tokio::time::timeout(step_timeout)`; elapsed → a
   failed attempt (`LinkError::TimedOut`), log `tape.step_timeout step=<name>`; an elapsed `disconnect` drops the peer
   handle as disconnected.
5. Reconnect command and `PoweredOn` after `PoweredOff` per AT.6 (`power()` first; `forget()` only when no peer is
   connected — that test is taken **before** Retry's `drop_peer`, L6). Bounding `retrieve_connected`, `power`,
   `forget`, `start_scan`, `stop_scan` too is the implementer's choice (L9).
6. Re-derive `mt5_c6b` / `mt5_c6c` (and only what §How to work allows); run the unit commands.

### Criteria (4 criteria, 13 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| UCg·C3(a) | `ReekonTape` over `ScriptedLink` (`ucg_attend.rs`). **Rig start for C3(a)–(c), C5(d), C6 (L4, P3, P4):** `ReekonTape::manual_without_memory` on a `ManualClock` the test keeps (the `Rig::built(script, clock, false)` shape); tape chosen (`use_device`, `step`), clock +60 s and `step` (the fast phase ended unseen: `NotFound`, scan stopped); Bluetooth on (`Script.power` unset = on). Calls and events are counted from `attend(true)` (C3, C6) or from the trigger (C5; for C5(d) from the `PoweredOn` event). C3(d) uses a fresh rig with nothing chosen | `Script.retrieved = [PEER]` (the chosen tape, serial matching); `attend(true)`; step | calls start `power`, `forget`, `retrieve:<SYNC>`, then the connect sequence to `PEER` (no `start_scan` before it); final status `Connected` | 10I §14 "on the run's open … exactly what Retry does", "first asks the system for a tape it still holds connected"; AT.1 |
| UCg·C3(b) | the same | `retrieved = []`; `attend(true)`; step | calls `[power, forget, retrieve:<SYNC>, start_scan:<BATTERY>]`; status `Searching`; then an advert of the chosen tape → the connect sequence starts at once; `Connected` | AT.1, AT.2 |
| UCg·C3(c) | the same | `retrieved = [OTHER]` whose Serial Number is not the chosen device id | the attempt ends as a serial mismatch; `OTHER` is ignored; `start_scan:<BATTERY>` follows; status `Searching`; never `Connected` to `OTHER` | MC-MT13 (Serial Number), §7.3 "no advert" |
| UCg·C3(d) | the same | no tape chosen; `attend(true)` | no link call; status unchanged | AT.1 "no chosen tape → nothing" |
| UCg·C4(a) | the same, `set_step_timeout_ms(50)` | attending; the tape seen; `Script.hang = "discover"` | the attempt ends after the bound (calls show `discover` then the next attempt's `connect` after the 1 s wait on the manual clock, as a subsequence); the status after the elapsed attempt is `Searching` | 10I §14 "every Bluetooth step is time-bounded"; AT.5 |
| UCg·C4(b) | the same | not attending; connected; `hang = "disconnect"`; Use another tape NEW (a second peer id and device id via `fixtures::tape_advert`); before NEW's attempt set `reads[SERIAL_NUMBER]` to NEW's device id and push NEW's advert after the `Use` (L5) | `disconnect:<PEER>` recorded once; after the bound the handle is dropped and NEW's attempt starts (`connect:<NEW>` recorded) | AT.5 |
| UCg·C4(c) | the same, not attending | `hang = "subscribe"`, tape seen | the attempt fails after the bound and the MC-MT5 fast schedule continues (next `connect` after 1 s) | AT.5 applies always |
| UCg·C5(a) | the same, not attending | `PoweredOff` event; then the system (script `power = PoweredOn`) without a `PoweredOn` event; Retry | calls `[power, forget, start_scan:<BATTERY>]`; status `Reconnecting` | 10I §14 "Retry re-reads Bluetooth and forgets stale handles"; AT.6 (the evidence's no-op) |
| UCg·C5(b) | the same | `PoweredOff`; `power = PoweredOff`; Retry | calls `[power]`; status `NeedsAction{BluetoothOff}` | AT.6 |
| UCg·C5(c) | the same | connected; Retry | no `forget` in the calls | AT.6 "not while a peer is connected", §7.3 |
| UCg·C5(d) | the same, attending | `PoweredOff`, then a `PoweredOn` event | calls `[power, forget, retrieve:<SYNC>, start_scan:<BATTERY>]`; status `Searching` | AT.6 + AT.1 |
| UCg·C6(a) | the same, attending, the tape never seen | advance the manual clock 1 s and step, repeated to 300 s (P4) | status stays `Searching`; no `Disconnected{Away}`, `NeedsAction{NotFound}` or `NeedsAction{ConnectFailed}` event; `start_scan` recorded once and no `stop_scan` | 10I §14 "never gives up"; D-R6 |
| UCg·C6(b) | the same | then `attend(false)` | `stop_scan:` recorded; status `NeedsAction{NotFound}`; 60 s later one 10 s scan | AT.4, MC-MT5 slow phase |

### Unit test commands
`cargo test -p psm-testkit --test suite -- tape::ucg_attend` · `cargo test -p psm-testkit --test suite -- tape::mt5_` ·
`cargo test -p psm-integrations --lib measuring::`

## Unit 3 — The runtime follows runs; the screens

**Unit id:** `UCg·U3` · **Rows:** UCg·C7–C8 · **Changes app files:** yes

### Goal
`MeasuringRuntime` tells the port to attend and holds the Mac awake exactly while a run is open; both screens show the
new status with the muted dot.

### Files
Edited: `crates/integrations/src/measuring/mod.rs` (AW; `set_sleep_inhibitor`; `manual` binds a no-op inhibitor, `start`
binds `IokitSleepInhibitor`; `psm-infra` is already a dependency), `crates/testkit/src/tape.rs` (`TestTape.sleep`), new `crates/testkit/tests/suite/
tape/ucg_runtime.rs`, `apps/desktop/src/features/measuring/measuring.css`, `apps/desktop/src/phone/components/measuring/
measuring.css`, new `apps/desktop/src/features/measuring/__tests__/ucg_searching.test.tsx`, new
`apps/desktop/src/phone/__tests__/ucg_searching.test.tsx`, `apps/desktop/src/services/bindings.ts` (regenerated), guide
files.

### Core mechanisms
None new.

### Ordered tasks
1. AW: after each runtime action and `wake`, compare `service.run_id().is_some()` with the last told state; on change
   call `port.attend(..)` and hold/release the inhibitor (reason "Measuring with the tape"); log `measuring.sleep
   hold|release`.
2. `TestTape::start` / `start_following` bind a `FakeSleepInhibitor` into `sleep`.
3. CSS: add `[data-status='searching']` to the muted dot selectors on both screens.
4. Regenerate bindings; guide rows; unit commands; closing gate. If `SleepInhibitor::hold` fails, log
   `measuring.sleep hold error=…` and continue (L14).

### Criteria (2 criteria, 6 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| UCg·C7(a) | `MeasuringRuntime` with `FakeTape` and `FakeSleepInhibitor` (`ucg_runtime.rs`, `TestTape`) | open a run | `fake.calls()` ends with `Attend(true)`; `sleep.held()` = `Some("Measuring with the tape")`; `sleep.holds()` = 1 | 10I §14 "while a run is open", §15 "the Mac stays awake"; AW |
| UCg·C7(b) | the same | then `done(run_id)` | `Attend(false)` recorded once; `sleep.held()` = `None` | AW |
| UCg·C7(c) | the same | open item A, then the rearm route of `mt1_run.rs` `mt1_c5f` (same session, the item swapped without an event, then `open`: A's run closes and B's opens in one action); then the phone joins B (L8) | no `Attend` call after the first; `sleep.holds()` still 1 | AW "a rearm calls nothing" |
| UCg·C7(d) | the same | the fake tape reports status `Searching` during a run | the app's health has no `tape` entry (only `NeedsAction` sets it, as at `bbd5adc9`) | D-R5 |
| UCg·C8(a) | Mac `TapeMenu.tsx` (`vi.mock('@/services/measuring')`) | tape state `{status: 'searching', text: "Searching — press the tape's button"}` | the menu shows that text; its `.mt-menu-dot` has `data-status="searching"` | 10I §14 "both screens show the words" (C8 is a regression guard for the new wire value, exercised with the regenerated `bindings.ts` by `npm run typecheck`, L7) |
| UCg·C8(b) | phone `TapeDrawer.tsx` (`vi.mock('../api')` or the fake-Mac harness of `mt4_drawer.test.tsx`, implementer's choice, L15) | the same state over the phone's tape message | `tape-status` shows the same text; `.pm-dot` has `data-status="searching"` | 10I §14 |

### Unit test commands
`cargo test -p psm-testkit --test suite -- tape::` · `cargo test -p psm-desktop --lib` ·
`cd apps/desktop && npx vitest run src/features/measuring src/phone` · `npm run typecheck`

## Closing gate (once, after the last unit; master_plan_uc_review.md §7.2)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace --no-fail-fast` · `cargo clippy --workspace --all-targets -- -D warnings` ·
`cargo fmt --all -- --check` · `npm run typecheck` · `npm test`.

## Guide files (flow §7A)
- `docs/guide/01_product.md` the measuring-tape row: while measuring, the tape is looked for continuously and taken at
  once when already connected; "Searching — press the tape's button"; the Mac stays awake during a run.
- `docs/guide/02_architecture.md` §Measuring tape: the attend mode (`TapePort::attend`, `PolicyAction::Retrieve`,
  `ATTEND_RETRY_MS`), `STEP_TIMEOUT_MS`, Retry's `power`/`forget`, the runtime's sleep inhibitor.
- `docs/guide/03_rules_and_principles.md` §Measuring tape rules: "every Bluetooth step is time-bounded"; "the adapter
  never gives up while a run is open".
- `docs/guide/04_change_impact.md` (append): "Change `ReconnectPolicy` → also `ucg_attend.rs`, the `mt5_c4*` traces,
  and the owner's hardware check (10I §16)"; "Upgrade btleplug → re-ground `retrieve_peripherals`, `clear_peripherals`,
  `adapter_state` (master_plan_uc_review §7.3)".

## Review mode
The reviewer runs, once: `cargo test -p psm-integrations --lib measuring::reconnect` · `cargo test -p psm-core
mechanisms::tape` · `cargo test -p psm-testkit --test suite -- tape::` · `cd apps/desktop && npx vitest run
src/features/measuring src/phone`. The implementer's closing stamp stands. Also check by reading: the non-attending
paths of `reconnect.rs` are unchanged (diff); every `sequence` link call and `disconnect` sits inside the bound;
`forget` is never called with a connected peer nor with `target` set (P1); the two `[data-status='searching']` dot selectors are present (L7); `BtleplugLink`'s calls match §7.3's signatures; no test creates a
btleplug `Manager`.

## Manual try-out (the narrative is built from this)
This is the hardware check of `10I` §16, with the real tape, on the dev Mac (build from this worktree: `cd apps/desktop
&& PSM_DATA_DIR=$HOME/psm-uc-review-dev npm run tauri -- dev`, the tape chosen in Settings › Measuring tape):
1. Open Measure on an item with the tape off: the status reads "Searching — press the tape's button" and stays so.
   Press the tape's button: it connects within a few seconds; measure one dimension.
2. Walk away with the tape (or switch it off) for a minute, come back and press the button: it reconnects by itself;
   the page never says "Connect failed" or "Away" while it is open.
3. Turn Bluetooth off and on in the Mac's menu bar, then choose Retry: the tape comes back (no endless
   "Reconnecting…").
4. With the tape connected in macOS's Bluetooth settings but the app restarted, open Measure: the app takes the tape at
   once without a button press.
5. Leave the measuring page open for longer than the Mac's sleep time: the Mac stays awake. Close the page: it sleeps as
   usual again.
6. Close Measure and wait: after a minute the tape status reads "Away" or "Not found" as before.
Record what you saw (pass or what happened) in `docs/intention/evidence/reekon_t1m.md` §Probes, dated.

## Plan log
- **v2 (2026-12-16, orchestrator).** Projection r0 (`handoff_UCg_tape_attends_projection_r0.md`) amendments L1–L15
  folded in: C1(b) adds 39 s; C1(d) retrieves; one rig start for C3/C5(d)/C6; C4(b) fixture; C5(c) order; C7 wording
  and rearm route; C8 kept as a regression guard plus a read check; L9–L15 delegated as stated.

- **v3 (2026-12-16, orchestrator).** Projection r0 on v2: P1 (no `power`/`forget` in a fast phase still searching;
  clear `target` when they run), P2 delegated, P3 rig constructor, P4 counting origins and C6(a) cadence. Projection
  is not run a third time: the second round said the plan can be built and its four points are folded in verbatim.

## Review log

### 2026-12-16 · implement r1 (Claude Opus 5.5, `pipeline-implementer`; checkpoints U1 `9eb4b5d2`, U2 `d9234b25`, U3 `8b795e15`)
**Built.** U1: `TapeStatus::Searching` (wire `searching`, text "Searching — press the tape's button"),
`TapeStatusDto::Searching`; `ReconnectPolicy` gains `attending` (kept across `stop()`), `Phase::Attend`,
`PolicyAction::Retrieve`, `ATTEND_RETRY_MS`, `ATTEND_RETRY_EVERY_MS`, `set_attending`, and the attend branches of
`on_disconnect`, `on_reconnect`, `on_seen`, `on_connect_failed`, `on_serial_mismatch`, `next_deadline`, `next`; every
non-attending path is unchanged (`mt5_c4a/b/c` pass untouched). U2: `TapePort::attend` (DevTape/NoTape nothing, FakeTape
`TapeCall::Attend`); `BleLink::retrieve_connected`/`power`/`forget` (`BtleplugLink`: `retrieve_peripherals` with a
services selector, each peer into the peers map; `adapter_state`; `clear_peripherals` + emptied peers and notification
maps); `ReekonTape`: `Command::Attend`, the `Retrieve` arm, `STEP_TIMEOUT_MS` + `set_step_timeout_ms`, a `bounded` helper
around every link call of `sequence`, every `disconnect`, and also scan/retrieve/power/forget (L9); Retry and `PoweredOn`
after `PoweredOff` re-read `power()` and `forget()` (not while connected, tested before Retry drops the peer);
`ScriptedLink` `retrieved`/`power`/`hang`. U3: `MeasuringRuntime::follow_runs` (inside `with_ctx` after every action,
and in `wake`), `set_sleep_inhibitor` (`manual`: a no-op inhibitor; `start`: `IokitSleepInhibitor`), `TestTape.sleep`;
the two `[data-status='searching']` dot selectors; bindings regenerated; guide 01–04.
**Assumptions.** (1) P2: the adapter reads the policy through two `pub fn` queries, `attending()` and `fast_searching()`
(a fast phase still scanning with no sighting, no failure, no attempt). (2) `attend(true)` when the policy is already
attending does nothing more (the book's "nothing when … already searching"). (3) `attend(true)` when the last event said
Bluetooth off but `power()` says on: the flag is set and the policy enters the attend phase at once (`on_reconnect`),
"exactly what Retry does"; `power()` saying off shows `bluetooth_off` and only records the flag. (4) `attend(true)`
clears `denied` and retries the link like Retry; it does not clear `ignored` (not named in AT.1). (5) AT.6 on a
`PoweredOn` event runs only while the adapter is looking for a chosen tape (no `power`/`forget` with no tape chosen).
(6) In the attend phase the scan of a wait stops just before the attempt (`StopScan` then `Connect`, as the fast phase
at a sighting). (7) L13 only: while attending the `Disconnected` branch skips `Reconnecting`; Retry and `PoweredOn` still
show `Reconnecting` before the policy's `Searching` (same step). (8) L10/L11/L12/L14/L15 as delegated: k restarts at
attend entry; the scan runs during every wait; one retrieved peer per retrieve, ignored ones skipped; a failed sleep
hold is logged `measuring.sleep hold error=…`; the phone C8 test uses the fake-Mac harness. (9) A missing `power()`
answer (error or bound) keeps the last event's state.
**Deviations.** (a) U1 added a no-op `PolicyAction::Retrieve` arm to `adapter.rs` (compiler-required; U2 replaced it).
(b) The declared `mt5_c6b` re-derivation landed in U3, not U2: its new outcome needs the runtime to tell the port that
a run is open (U3), so in U2 it still passed with its old outcome. `mt5_c6c` was re-derived in U2 as declared. No other
`mt5_*` test changed. (c) The C1(h) row has its own test `ucg_c1h_…` (the `mt5_c4a` input after attending was set and
cleared while connected, the same exact trace) besides `mt5_c4a` unchanged.

### 2026-12-16 · review r1 (Opus 5.5, `pipeline-reviewer`) — APPROVED_WITH_NOTES
**Perimeter.** `git diff --stat 9eb4b5d2^ 751d2c77` = the 27 declared paths exactly (U1–U3 + closing); nothing extra
or missing.
**Checks (Review mode, once, one after the other).** `cargo test -p psm-integrations --lib measuring::reconnect` 11
passed · `cargo test -p psm-core mechanisms::tape` 5 passed · `cargo test -p psm-testkit --test suite -- tape::` 174
passed · `npx vitest run src/features/measuring src/phone` 67 files / 580 passed. The implementer's closing stamp
(workspace 4701, clippy, fmt, typecheck, npm test 2356) stands.
**Verified correct.** Non-attending paths of `reconnect.rs` unchanged (every change is an `attending` /
`Phase::Attend` branch; `mt5_c4a/b/c` untouched and green). AT.1: `enter_attend` resets k, drops a pending attempt,
pushes `Retrieve`, `Searching`, `StartScan` unless scanning; `fast_searching()` gates the Retry-like re-read (v3 P1).
AT.2 schedule 0/1/3/7/15/23/…/8 s, scan during every wait, never away/not_found/connect_failed (C1(b)(c), C6(a)).
AT.4 slow phase anchored at `now`, status by `ever_seen` (C1(f)(g), C6(b)). AT.5: `bounded()` wraps every
`sequence` step (macro), every `disconnect` (drop_peer, Fault, Mismatch, Failed) and scan/retrieve/power/forget;
a hung disconnect still takes the peer (`e.peer.take()` before the call). AT.6: `power()` replaces the last event;
`forget()` returns early while a peer is connected and clears `target` (P1), and Retry samples `connected` before
`drop_peer` (L6). `BtleplugLink` uses `retrieve_peripherals(RetrievePeripheralsOptions { identifiers: None, services:
Some(..) })`, `adapter_state()`, `clear_peripherals()` per §7.3; no test creates a btleplug `Manager`. AW: `follow_runs`
runs after every `with_ctx` action (even a failing one) and in `wake`; rearm and phone join call nothing (C7(c)).
Health is set only by `NeedsAction` (C7(d)). Both `[data-status='searching']` selectors present. Every row's test
asserts the exact outcome at the row's boundary and fails on a wrong one; no test is implementation-coupled.
Re-derivations of `mt5_c6b` / `mt5_c6c` exactly as declared. Assumptions 1–10 are within AT/AW; none contradicts
10I §14–15. H1–H8 hold (core gains only the generic `Searching` and `attend`; the Tauri change is a DTO variant).
**Notes** (lane backlog `backlog_uc_review/UCg_tape_attends.md`): N1 Retry/Bluetooth-back during a run emits
`Reconnecting` then `Searching` in one step; N2 the system is asked for a connected tape only on entering the attend
phase; N3 the closing full suite ran detached (flow §4A says never in the background; disclosed, one cargo at a time).
