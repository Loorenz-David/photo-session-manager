---
plan: UCg_tape_attends
role: projection
round: 0
verdict: AMENDMENTS_REQUIRED
date: 2026-12-16
actor: opus (pipeline-projectionist)
---
# Projection of UCg_tape_attends (round 0, plan v2)

The amended plan can be built. The fifteen points from the first projection are folded in correctly, and the
Bluetooth library calls are still described correctly. Three small points are left. First, the plan and the master
plan disagree on whether opening a run in the first minute after launch also makes the app re-read Bluetooth and
forget the tapes it knows. Second, two test rows expect the "Connected" status, but only one of the two test set-ups
ever shows it, and the plan does not say which set-up to use. Third, three rows need a clearer starting point for
counting. None of this needs the owner. The coordinator can fold each point in as a sentence, and then the
implementer prompt can be compiled.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner. Each point is a plan amendment or a delegation, and the book (10I §14) already answers it.

## Decision ledger
| # | Decision point | Classification | Proposed routing |
|---|---|---|---|
| P1 | **Does `attend(true)` run Retry's `power()`/`forget()` when the policy is in a fast phase?** The plan's U2 task 3 says yes, unconditionally ("with a chosen tape, not connected and not stopped first does Retry's `power()` / `forget()`"). Master plan §5 AT.1 limits it to "idle, slow, or a fast phase that ended in `connect_failed`". AT.1 then says "Any other fast phase (failed, or waiting to retry after a sighting) and the slow phase enter the attend phase *as above*", and its v2 sentence repeats only "(a tape chosen, not connected, not stopped)". The book (10I §14) says "nothing when connected or **already searching**". So three readings exist for a fast phase that is still searching, the case that follows every launch and every disconnect. No row observes the difference (the C3/C5(d)/C6 rigs start in the slow phase, and `mt5_c6b` attends before a tape is chosen), so the implementer would choose silently. The choice matters in production. `forget()` empties `BtleplugLink.peers` (`link.rs` 75, 114–119), but in a fast phase waiting after a sighting `Engine.target` still names that peer (`adapter.rs` 409). The next attempt then fails with `DeviceNotFound` and costs one step of the ladder. Retry avoids this because it sets `e.target = None` (`adapter.rs` 369) before `on_reconnect`. | plan gap (plan ↔ master plan) | Make U2 task 3 and AT.1 say one thing. Recommended, because it follows the book's "nothing when already searching": `power()`/`forget()` run on `attend(true)` unless the policy is in a fast phase that is still searching with no sighting. When they run, the adapter also clears `target` (as Retry does). The fast phase still searching keeps AT.1 v2's `Retrieve` + `Status(Searching)` and no new `StartScan`. No new row: a read check in Review mode is enough ("`forget` never runs with `target` set"). |
| P2 | **How the adapter reads the policy's state.** P1 (is a fast phase still searching?) and L13 (skip `Reconnecting` in the `Disconnected` branch while attending) both need the adapter to know the policy's state. `Phase` is private, and §4.2's registry ("exact") names no getter. | free choice | Delegate in writing: either a `pub fn` query on `ReconnectPolicy` (for example `attending()`, `searching()`) or a copy of the flag in `Engine`, at the implementer's choice. Record it under Assumptions. No row. |
| P3 | **C3(a)/C3(b) "final status `Connected`" depends on the rig constructor.** With `ReekonTape::manual` (request memory on), a successful connect sets `last_status = Syncing` and emits `SyncRequested`, never `Status(Connected)` (`adapter.rs` 588–593). It also adds a `write:<PEER>:<COMM>:…` call to the sequence. `mt5_reekon.rs`'s default `Rig::new` uses that constructor (lines 44–57). Only `manual_without_memory` (`Rig::without_memory`, production's shape since D45) reaches `Connected`, and it is the only one of the two that shows the outcome the row names. The C3 rig also needs the manual clock it advances by 60 s, and `Rig::without_memory` builds its own `ManualClock` without returning it, so the copy uses `Rig::built(script, clock, false)`. | plan gap (decidability, one phrase) | Amend the C3/C5(d)/C6 rig start: "`ReekonTape::manual_without_memory` on a `ManualClock` the test keeps (the `Rig::built(script, clock, false)` shape)". C4 and C5(a)–(c) assert no `Connected`, so they may use either constructor. |
| P4 | **Counting origins and rig scope in three rows.** (a) C5(d) "counted … from the trigger", where the input has two triggers. Counting from the `PoweredOff` event adds the `stop_scan` that `reconcile_scan` makes when Bluetooth goes off (`adapter.rs` 278–305, the attend phase was scanning). The row's expected list `[power, forget, retrieve:<SYNC>, start_scan:<BATTERY>]` holds only when counting from the `PoweredOn` event. (b) The C3 rig start ("tape chosen") is stated for all of C3, but C3(d)'s input is "no tape chosen". (c) C6(a) "stepping at every deadline": `ReekonTape` exposes no deadline, and the attend phase with no sighting has none. | plan gap (wording) | (a) C5(d): "calls counted from the `PoweredOn` event". (b) "Rig start for C3(a)–(c), C5(d), C6; C3(d) on a fresh rig, nothing chosen". (c) C6(a): "advancing the manual clock 1 s and stepping, to 300 s" (any fixed cadence ≤ 10 s; one cadence named). |

The first projection's L9–L15 are recorded as delegations in plan v2 and need no further routing.

## Reality checks (plan v2 against the tree at `9dae18c4`, which includes UCf)
- **Gates:** intention `RATIFIED` (2026-10-24). `UCf_measuring_opens_and_drawings` Tracker is `APPROVED`. No upstream
  handoff for this phase is in `OWNER_DECISIONS_PENDING`. The first projection is archived
  (`archive/UCg_tape_attends_20261216-091451/`), and its L1–L15 appear in plan v2 and in master plan §5 AT, §12 v2.
- **Paths:** every Files path exists or is marked new. `ucg_attend.rs`, `ucg_runtime.rs` and both
  `ucg_searching.test.tsx` are absent. `tape/mod.rs` lists `ucf_*` and no `ucg_*`. The guide files and both
  evidence docs exist.
- **Citations** hold within a few lines after UCf: `adapter.rs` Engine 85–109, `status` 229, `command` 310–375 (the
  Reconnect early return 356), `event` 385–489, `sequence` 491–563, `impl TapePort` 645. `measuring/mod.rs` `manual` 87,
  `start` 120, `health` 189, `wake` 289. `camera/runtime.rs` `set_sleep_inhibitor` 397. `lib.rs` runtime start 3863.
- **Trait implementers:** `TapePort` is implemented by `ReekonTape`, `DevTape`, `NoTape` and `FakeTape`, and `BleLink`
  by `BtleplugLink` and `ScriptedLink`. All are in the Files lists. No other implementer exists.
- **Existing `FakeTape` call assertions** (`mt1_settings.rs` 175 exact list, no run open; `mt3_phone.rs` 576 and
  `mt_tests.rs` 144/158 `.last()`) are unaffected by `Attend(..)`.
- **The declared re-derivations are correct on paper.** `mt5_c6b`: `run_rig` opens the run before `use_device`. The
  remembered flag makes `Use` enter the attend phase. The disconnect then gives `[retrieve:<SYNC>,
  start_scan:<BATTERY>]` and `Searching` (with L13). `mt5_c6c` (no run): `PoweredOn` after `PoweredOff` gives
  `[power, forget, start_scan:<BATTERY>]`, and its events stay `[…BluetoothOff, Reconnecting]`. The other `run_rig`
  tests (`mtc1_c4b`, `mt5_c5d`, `mt5_c6a`) now call `retrieve:<SYNC>` before connecting but assert only the stored
  values or the final `Connected`, so they stay green unchanged.
- **C3(a)'s "no `start_scan` before connect"** follows from the adapter as it stands. `PolicyAction::StartScan`/
  `StopScan` are no-ops in `step_async` (`adapter.rs` 632). Scanning follows `policy.wants_scan()` through
  `reconcile_scan` after each action. So an attend `on_seen` that stops scanning, as the fast phase's does, executed
  inside the `Retrieve` arm, leaves no scan to start. No amendment is needed.
- **btleplug 0.13.5 (rule 17)** was re-read in the installed source: `RetrievePeripheralsOptions` (`api/mod.rs` 230, plain
  struct, literal construction works), `retrieve_peripherals` 546 / CoreBluetooth 188, `clear_peripherals` 567 / 228,
  `adapter_state` 598 / 255. All match §7.3. Plan U2 task 2's "each also lands in the peers map" is required, because
  `BtleplugLink::peripheral` resolves only from that map (`link.rs` 114–119).
- **Residual external risk (no amendment):** whether macOS returns the T1M from
  `retrieveConnectedPeripheralsWithServices([SYNC])` depends on the OS knowing that service for a peripheral it holds.
  Only the owner's try-out step 4 can observe it. The suite cannot (rule 9). The narrative should keep step 4 as the
  check for it.
- **Counts:** 8 criteria and 29 rows (U1 8+2, U2 4+3+4+2, U3 4+2) match the table and master plan §11.

## Criteria decidability (test writable now with one exact outcome? fixture producible?)
| Row | Writable | Producible | Note |
|---|---|---|---|
| C1(a) | yes | yes (pure) | Choose `t` outside a slow scan, for example at the fast end (60 s); inside one, AT.1 pushes no `StartScan`. |
| C1(b) | yes | yes | The exact filtered list follows from the chosen set-up (an entry `Searching` before `Connect` at 0 and one after 39). |
| C1(c)–(h) | yes | yes | C1(c) needs a custom loop to read `wants_scan()` at each `Wait`. |
| C2(a), (b) | yes | yes | Internally tagged enum + `flatten`. A unit variant round-trips. |
| C3(a), (b) | **after P3** | yes | `Connected` needs the without-memory constructor. |
| C3(c) | yes | yes | Set `reads[SERIAL_NUMBER]` to OTHER's id. `on_serial_mismatch`'s attend branch must re-show `Searching` and rescan. |
| C3(d) | yes (after P4(b) wording) | yes | — |
| C4(a)–(c) | yes | yes | A hang is a never-completing future. The 50 ms bound runs on the manual runtime's real timer (`enable_all`). `ScriptedLink` must not hold its `std::sync::Mutex` guard across the pending await (`async_trait` futures are `Send`). |
| C5(a)–(c) | yes | yes | Slice the calls from the Retry. |
| C5(d) | **after P4(a)** | yes | — |
| C6(a) | **after P4(c)** | yes | — |
| C6(b) | yes | yes | — |
| C7(a)–(d) | yes | yes | C7(d) also passes at `bbd5adc9`. It is a regression guard on Health (D-R5). |
| C8(a), (b) | yes | yes | A regression guard plus the Review-mode read check (L7, accepted in v2). |

**Trace check:** every row cites 10I §14/§15, an AT/AW clause, D-R5/D-R6 or MC-MT5/MC-MT13. Every AT.1–AT.6 and AW
clause is served by at least one row. No row is untraced. P1 adds no row.

## Write perimeter
This handoff file only. No plan, master-plan, intention, code or tracker edit. No commit.

## Appendix (non-authoritative; discard): paper skeleton notes
Policy: `attending: bool` survives `stop()`. `Phase::Attend { attempt_k }` carries `connect_at`. Its `next_deadline` is
`connect_at` or `None`. `set_attending(false)` from Attend gives `Slow { anchor: now, k: 1 }`, `stop_scanning`, and the
status by `ever_seen`. Adapter: `Command::Attend(bool)`. A `PolicyAction::Retrieve` arm in `step_async` calls
`retrieve_connected`, then filters `ignored`, sets `target`, and calls `on_seen`. A `bounded(step, fut)` helper wraps
the `sequence` calls and each `disconnect`, `drop_peer`'s included.
