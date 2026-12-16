---
plan: UCg_tape_attends
role: implement
round: 1
state: DONE
date: 2026-12-16
actor: claude-opus-5.5 (pipeline-implementer)
---
# Handoff — UCg_tape_attends, implement r1

Gate: the intention reads RATIFIED. `UCf_measuring_opens_and_drawings` Tracker is APPROVED. UCg was NOT_STARTED. Both
projection ledgers (archived, L1–L15 and P1–P4) were read, and the plan folds them in.

## What was built
- **While a measuring run is open, the tape is looked for all the time.** This holds for the Mac popup and the phone
  page alike. When a run opens and the tape is not connected, the adapter first does what Retry does: it re-reads
  Bluetooth and forgets stale handles. Then it asks macOS for a tape the system already holds connected
  (`retrieve_connected([SYNC])`). If macOS returns one, the adapter connects to it directly, and the Serial Number check
  confirms it is the chosen tape. If not, it scans continuously and connects the moment the tape advertises. Failed
  attempts are retried after 1, 2, 4 and 8 s, then every 8 s, for as long as the run is open. While the run is open the
  adapter never shows "Away", "Not found" or "Connect failed". Between attempts it shows **"Searching — press the
  tape's button"**.
- **"Reconnecting…" cannot hang any more.** The adapter bounds every Bluetooth call to 10 s (`STEP_TIMEOUT_MS`): each
  step of the connect sequence and every disconnect, plus scan, retrieve, power and forget. An elapsed bound counts as
  a failed attempt (`tape.step_timeout step=<name>`). A disconnect that hangs still drops the handle.
- **Retry now works after Bluetooth was toggled.** Retry and Bluetooth coming back on both ask the system for the
  power state (`power()`), and its answer replaces the last event. They then forget stale peripheral handles
  (`forget()`), except while a peer is connected. This fixes the case in the evidence where Retry did nothing.
- **The Mac stays awake while a run is open.** The measuring runtime holds its own idle-sleep assertion ("Measuring
  with the tape") from the first run's open to the last run's close. It tells the port `attend(true/false)` at the
  same two moments. A rearm, or a phone joining, calls nothing.
- **When the last run closes, the tape behaves as before.** It goes back to the slow phase (one 10 s scan a minute)
  and shows "Away" or "Not found". With no run open, every step of MC-MT5 is unchanged.
- **Both screens show the new status with the muted dot.** It sets no Health entry.
- Names, exactly as the registry (§4.2) gives them:
  - core: `TapeStatus::Searching`, `TapeStatusDto::Searching`, `TapePort::attend`, `TapeCall::Attend`;
  - policy: `ReconnectPolicy::set_attending`, `PolicyAction::Retrieve`, `Phase::Attend`, `ATTEND_RETRY_MS`,
    `ATTEND_RETRY_EVERY_MS`;
  - link: `BleLink::retrieve_connected` / `power` / `forget`;
  - adapter: `STEP_TIMEOUT_MS`, `ReekonTape::set_step_timeout_ms`;
  - runtime: `MeasuringRuntime::set_sleep_inhibitor`, `TestTape.sleep`;
  - `Script.retrieved` / `power` / `hang`.

## Tests → criterion rows
| Row | Test |
|---|---|
| UCg·C1(a) | `crates/integrations/src/measuring/reconnect.rs` `ucg_c1a_slow_phase_attends_retrieve_then_scan` |
| UCg·C1(b) | `reconnect.rs` `ucg_c1b_attempts_at_1_2_4_8_then_every_8_seconds` |
| UCg·C1(c) | `reconnect.rs` `ucg_c1c_never_gives_up_and_scans_while_waiting` |
| UCg·C1(d) | `reconnect.rs` `ucg_c1d_fast_phase_still_scanning_retrieves_without_a_second_scan` |
| UCg·C1(e) | `reconnect.rs` `ucg_c1e_connected_only_remembers_then_a_disconnect_attends` |
| UCg·C1(f) | `reconnect.rs` `ucg_c1f_attend_off_never_seen_is_not_found_then_slow_scans` |
| UCg·C1(g) | `reconnect.rs` `ucg_c1g_attend_off_after_a_sighting_is_away_then_slow_scans` |
| UCg·C1(h) | `reconnect.rs` `mt5_c4a_five_attempts_then_connect_failed` (unchanged, passes) and `ucg_c1h_not_attending_keeps_the_mt5_schedule` |
| UCg·C2(a) | `crates/core/src/mechanisms/tape.rs` `ucg_c2a_searching_text` |
| UCg·C2(b) | `mechanisms/tape.rs` `ucg_c2b_searching_wire_name` |
| UCg·C3(a) | `crates/testkit/tests/suite/tape/ucg_attend.rs` `ucg_c3a_attend_takes_the_tape_the_system_holds_connected` |
| UCg·C3(b) | `ucg_attend.rs` `ucg_c3b_attend_with_nothing_held_scans_then_connects_at_sight` |
| UCg·C3(c) | `ucg_attend.rs` `ucg_c3c_a_held_tape_with_another_serial_is_ignored` |
| UCg·C3(d) | `ucg_attend.rs` `ucg_c3d_no_tape_chosen_attend_does_nothing` |
| UCg·C4(a) | `ucg_attend.rs` `ucg_c4a_a_hanging_discover_ends_after_the_bound_and_searching_retries` |
| UCg·C4(b) | `ucg_attend.rs` `ucg_c4b_a_hanging_disconnect_drops_the_handle_and_the_new_tape_connects` |
| UCg·C4(c) | `ucg_attend.rs` `ucg_c4c_a_hanging_subscribe_fails_the_attempt_and_the_fast_schedule_continues` |
| UCg·C5(a) | `ucg_attend.rs` `ucg_c5a_retry_rereads_bluetooth_after_a_missed_powered_on` |
| UCg·C5(b) | `ucg_attend.rs` `ucg_c5b_retry_with_bluetooth_still_off_only_reads_power` |
| UCg·C5(c) | `ucg_attend.rs` `ucg_c5c_retry_while_connected_forgets_nothing` |
| UCg·C5(d) | `ucg_attend.rs` `ucg_c5d_bluetooth_back_on_while_attending_rereads_forgets_and_retrieves` |
| UCg·C6(a) | `ucg_attend.rs` `ucg_c6a_attending_never_gives_up` |
| UCg·C6(b) | `ucg_attend.rs` `ucg_c6b_attend_off_returns_to_the_slow_phase` |
| UCg·C7(a) | `crates/testkit/tests/suite/tape/ucg_runtime.rs` `ucg_c7a_opening_a_run_attends_and_holds_the_mac_awake` |
| UCg·C7(b) | `ucg_runtime.rs` `ucg_c7b_done_stops_attending_and_releases` |
| UCg·C7(c) | `ucg_runtime.rs` `ucg_c7c_a_rearm_and_a_phone_joining_call_nothing` |
| UCg·C7(d) | `ucg_runtime.rs` `ucg_c7d_searching_sets_no_health_entry` |
| UCg·C8(a) | `apps/desktop/src/features/measuring/__tests__/ucg_searching.test.tsx` `ucg_c8a_the_menu_shows_searching_with_its_dot` |
| UCg·C8(b) | `apps/desktop/src/phone/__tests__/ucg_searching.test.tsx` `ucg_c8b_the_drawer_shows_searching_with_its_dot` |

The C3–C6 rigs start as plan v3 says. They use `ReekonTape::manual_without_memory` on a `ManualClock` the test keeps.
The tape is chosen, the clock moves on 60 s, and the fast phase ends unseen (`NotFound`, scan stopped). Calls are
counted from `attend(true)` (C3, C6) or from the trigger (C5; C5(d) from the `PoweredOn` event). C3(d) uses a fresh rig
with nothing chosen. Every row that uses a hang first sets `set_step_timeout_ms(50)`. No test creates a btleplug
`Manager`.

**Declared re-derivations (old → new):**
- `mt5_reekon.rs` `mt5_c6b_disconnect_starts_the_fast_phase_and_keeps_the_run`:
  - status: `Reconnecting` → `Searching`;
  - calls after the disconnect: `[start_scan:<BATTERY>]` → `[retrieve:<SYNC>, start_scan:<BATTERY>]`;
  - the run is unchanged.
- `mt5_reekon.rs` `mt5_c6c_bluetooth_off_on_and_denied`:
  - calls after `PoweredOn`: `[start_scan:<BATTERY>]` → `[power, forget, start_scan:<BATTERY>]`;
  - its events are unchanged (`[…BluetoothOff, Reconnecting]`).

No other `mt5_*`, `mt1_*`, `mt3_phone`, `mtc*` or `camera::*` test changed, and all of them pass.

## Assumptions
1. **How the adapter reads the policy (P2).** Two `pub fn` queries on `ReconnectPolicy`: `attending()` and
   `fast_searching()`. The second means a fast phase still scanning, with no sighting, no failure and no attempt.
2. **`attend(true)` while already attending** does nothing more (10I §14: "nothing when … already searching").
3. **`attend(true)` when the last event said Bluetooth off.**
   - If `power()` answers *on*, the flag is set and the policy enters the attend phase at once (`on_reconnect`).
     This is "exactly what Retry does".
   - If `power()` answers *off*, `bluetooth_off` stays shown and the policy only records the flag.
4. **`attend(true)` and the link.** Like Retry, it clears `denied` and tries the link again. It does not clear the
   `ignored` peers (AT.1 does not name them).
5. **AT.6 on a `PoweredOn` event** (`power()`, then `forget()`) runs only while the adapter is looking for a chosen
   tape. With no tape chosen there is no `power` or `forget` call.
6. **Scanning around an attempt.** In the attend phase, the scan of a wait stops just before the attempt
   (`StopScan`, then `Connect`), as the fast phase does at a sighting. The scan restarts after a failure.
7. **When `Reconnecting` is skipped (L13).** Only the `Disconnected` branch skips it while attending. Retry and
   `PoweredOn` still emit `Reconnecting` before the policy's `Searching` in the same step, so the final status is
   `Searching`.
8. **The remaining delegations (L9–L15), decided as stated:**
   - every link call is bounded (L9);
   - k restarts when the attend phase begins, and a pending attempt is dropped (L10);
   - the scan runs during every wait (L11);
   - one retrieved peer per retrieve, ignored peers skipped (L12);
   - a failed sleep hold is logged `measuring.sleep hold error=…` and measuring goes on (L14);
   - the phone C8 test uses the fake-Mac harness (L15).
9. **No answer from `power()`** (an error or an elapsed bound): the last event's state stands.
10. **Where the runtime checks for open runs.** `MeasuringRuntime::follow_runs` runs inside `with_ctx`, after the
    action and even when it fails, and again in `wake`. Every run change goes through `with_ctx`, so this covers
    every action and `pump`.

## Deviations
- **A no-op arm in U1.** U1 added a no-op `PolicyAction::Retrieve` arm in `adapter.rs`. The compiler required it, and
  U2 replaced it.
- **The `mt5_c6b` re-derivation landed in U3, not U2.** Its new outcome needs the runtime to tell the port that a run
  is open, and that is U3's work. In U2 it still passed with its old outcome. `mt5_c6c` was re-derived in U2, as
  declared.
- **Row C1(h) has its own unit test as well.** `ucg_c1h_…` sets and clears attending while connected, then checks the
  exact `mt5_c4a` trace. `mt5_c4a` itself is unchanged.
- **Compiler-required edits** (Perimeter rule): the trait method in `DevTape`, `NoTape` and `FakeTape`, and the
  `TestTape` struct literals.
- **The tracker actor.** It is written as `opus (pipeline-implementer)`, not `codex` as the prompt template says,
  because this session ran on Claude Opus.
- **The full suite ran detached.** `cargo test --workspace` ran with the shell's background option, writing to a log
  and waited on to the end, because it is longer than a foreground call may last. No other cargo command ran
  meanwhile.
- **A separate closing checkpoint.** rustfmt reflowed four of my own files after the U3 checkpoint, so a fourth
  checkpoint (`751d2c77`) holds those fixes together with the tracker line and the Review log.

## Files changed
Write perimeter. All code is committed in the checkpoints below. The runner commits this handoff file.
- **Unit 1:**
  - `crates/core/src/domain/tape.rs`
  - `crates/core/src/mechanisms/tape.rs`
  - `crates/integrations/src/measuring/reconnect.rs`
  - `crates/integrations/src/measuring/reekon/adapter.rs` (the no-op arm)
  - `apps/desktop/src-tauri/src/commands/measuring.rs`
- **Unit 2:**
  - `crates/core/src/ports/tape.rs`
  - `crates/integrations/src/measuring/reekon/link.rs`
  - `crates/integrations/src/measuring/reekon/adapter.rs`
  - `crates/integrations/src/measuring/dev_tape.rs`
  - `crates/integrations/src/measuring/no_tape.rs`
  - `crates/testkit/src/fake_ble.rs`
  - `crates/testkit/src/fake_tape.rs`
  - `crates/testkit/tests/suite/tape/ucg_attend.rs` (new)
  - `crates/testkit/tests/suite/tape/mod.rs`
  - `crates/testkit/tests/suite/tape/mt5_reekon.rs` (`mt5_c6c`)
- **Unit 3:**
  - `crates/integrations/src/measuring/mod.rs`
  - `crates/testkit/src/tape.rs`
  - `crates/testkit/tests/suite/tape/ucg_runtime.rs` (new)
  - `crates/testkit/tests/suite/tape/mod.rs`
  - `crates/testkit/tests/suite/tape/mt5_reekon.rs` (`mt5_c6b`)
  - `apps/desktop/src/features/measuring/measuring.css`
  - `apps/desktop/src/phone/components/measuring/measuring.css`
  - `apps/desktop/src/features/measuring/__tests__/ucg_searching.test.tsx` (new)
  - `apps/desktop/src/phone/__tests__/ucg_searching.test.tsx` (new)
  - `apps/desktop/src/services/bindings.ts` (regenerated: `TapeStatusDto` gains `"searching"`)
  - `docs/guide/01_product.md`
  - `docs/guide/02_architecture.md`
  - `docs/guide/03_rules_and_principles.md`
  - `docs/guide/04_change_impact.md`
- **Closing:**
  - rustfmt of `domain/tape.rs`, `fake_ble.rs`, `mt5_reekon.rs` and `ucg_attend.rs`
  - `docs/implementation/plans/UCg_tape_attends.md` (the Tracker line and the Review log entry only)
- **This handoff:** `docs/implementation/handoffs/implementer/handoff_UCg_tape_attends_implement_r1.md`
- **Not touched:** other roles' prompts and handoffs, the intention, the master plans, and the tracker rows of other
  phases. There are no mutation-probe files and no archgraph delta.

## Checkpoint SHA
| Unit | Checkpoint | Unit test commands (all green) |
|---|---|---|
| U1 | `9eb4b5d2` | `cargo test -p psm-integrations --lib measuring::reconnect` (11 passed) · `cargo test -p psm-core mechanisms::tape` (5 passed) |
| U2 | `d9234b25` | `cargo test -p psm-testkit --test suite -- tape::ucg_attend` (13) · `-- tape::mt5_` (12) · `cargo test -p psm-integrations --lib measuring::` (26) |
| U3 | `8b795e15` | `cargo test -p psm-testkit --test suite -- tape::` (174) · `cargo test -p psm-desktop --lib` (164) · `npx vitest run src/features/measuring src/phone` (67 files, 580 tests) · `npm run typecheck` |
| Closing | `751d2c77` | rustfmt, the tracker line and the Review log |

## Stamp
Closing gate, run once, one command after the other (2026-12-16):
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ok (the usual chunk-size notice) |
| `cargo test --workspace --no-fail-fast` | exit 0: 4701 passed, 0 failed, 0 ignored (behaviour suite 2779 passed in 461 s) |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | 4 of my files needed reflowing; `cargo fmt --all` applied, re-check clean (`751d2c77`) |
| `cd apps/desktop && npm run typecheck` | clean |
| `npm test` | 334 files, 2356 tests passed |

There were no pre-existing failures.

## Manual try-out
This is the owner's hardware check (`10I` §16), with the real tape on the dev Mac. Build from this worktree:
`cd apps/desktop && PSM_DATA_DIR=$HOME/psm-uc-review-dev npm run tauri -- dev`, with the tape chosen in Settings ›
Measuring tape.
1. Open Measure on an item with the tape off. The ⋯ menu's status reads "Searching — press the tape's button" and
   stays so. Press the tape's button: it connects within a few seconds. Measure one dimension.
2. Walk away with the tape, or switch it off, for a minute. Come back and press the button: it reconnects by itself.
   While Measure is open the menu never says "Connect failed" or "Away".
3. Turn Bluetooth off and on in the Mac's menu bar, then choose Reconnect tape. The tape comes back, and
   "Reconnecting…" does not go on forever.
4. With the tape connected in macOS's Bluetooth settings, restart the app and open Measure. The app takes the tape at
   once, without a button press. This is the only check of whether macOS returns the T1M for its Sync service.
5. Leave the measuring page open for longer than the Mac's sleep time: the Mac stays awake. Close the page: it sleeps
   as usual again.
6. Close Measure and wait. After about a minute the status reads "Away" or "Not found", as before.

Record what you saw (pass, or what happened) in `docs/intention/evidence/reekon_t1m.md` §Probes, with the date.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
