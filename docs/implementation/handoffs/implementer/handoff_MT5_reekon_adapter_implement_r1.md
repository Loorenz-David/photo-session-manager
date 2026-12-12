---
plan: MT5_reekon_adapter
role: implement
round: 1
state: DONE
date: 2026-12-12
actor: pipeline-implementer (Claude Opus 5.5; Codex gpt-6-sol made the first draft of U1–U3, committed U1 and U2, then ran out of usage)
---
# MT5_reekon_adapter — implement r1

## What was built
The app can now talk to the owner's REEKON T1M tape over Bluetooth, and the owner has a terminal command to check it on the real tape.
- **Reading the tape's messages.** A press arrives as a Comm notification. It becomes a measurement (uuid, length in µm, the REL/CENTER/BACK modes), is ignored (the legacy twin, other item types, unknown opcodes), or is reported as unreadable with an exact detail (`opcode=<n> len=<n> hex=<…>`). Every byte fixture is built in code from the SDK facts (S2–S32) and shared with testkit through the `test-fixtures` feature.
- **Recognising the tape.** A scan result with REEKON data becomes a candidate (id as 16 lowercase hex digits, model `T1M 16 ft` / `T1M 25 ft`, battery). A tape in keyboard mode is listed as such and has no id. Firmware text such as `V1.5.0` is compared with 1.5.0.
- **Reconnecting** follows book 10I MC-MT5 (D42) exactly, as a pure policy over time. A fast phase scans up to 60 s. At first sight of the tape: 5 connect attempts (at sight, then after 1, 2, 4 and 8 s), then `The tape would not connect`. After the phase, one 10 s scan each minute. A tape that comes back during those scans starts a new fast phase. **Reconnect tape** restarts at once.
- **The connect sequence** runs in the book's order: connect → services → Serial Number (case-insensitive, trailing NULs trimmed) → firmware → protocol → MTU (logged; a warning below 45) → battery subscribe and read → Comm subscribe → Request Unsynced → `SyncRequested`. On an old firmware or a newer protocol it stops, shows the matching notice, and does not retry until Reconnect tape. Another tape's serial is skipped and scanning goes on. A press sent while the app asks for the tape's memory comes after `SyncRequested`, so it counts as stored and writes nothing.
- **Bluetooth states.** Bluetooth off → `Turn Bluetooth on`. Back on → reconnecting. Denied → the System Settings notice. A disconnect while Bluetooth is off changes nothing.
- **Lazy Bluetooth.** The Bluetooth link, and so the macOS prompt, is made only when a tape is chosen or Settings › Tape scans. A photographer without a tape never sees the prompt.
- **Binding.** `run()` binds the REEKON adapter through `measuring::bind_port(port_kind(...))`. A debug build with `PSM_DEV_TAPE=1` binds the development tape instead. `Info.plist` gains the Bluetooth usage text.
- **The hardware check** `psm-tape-check` runs the production adapter and tape service and prints one time-stamped line per event, then a summary. `build.rs` embeds a minimal Info.plist (`com.psm.tape-check`) into that binary only, so Terminal shows the Bluetooth usage text.

## Tests → criterion rows (32 rows, 8 criteria; each test asserts the row's exact outcome)
| Row | Test | Shape |
|---|---|---|
| C1(a) | `reekon::decode::tests::mt5_c1a_item_fields` | exact `Item` |
| C1(b) | `…::mt5_c1b_signed_position` | exact `Item` (−2500, center only) |
| C1(c) | `…::mt5_c1c_extension` | equals C1(a)'s decode (data_len 40, 6 × 0xFF) |
| C1(d) | `…::mt5_c1d_t1r_mask_ignored` | exact `Item`, no modes |
| C2(a) | `…::mt5_c2a_legacy_ignored` | `Ignored` (opcode 4, 24 zero bytes) |
| C2(b) | `…::mt5_c2b_other_opcodes_ignored` | `Ignored` × 4 (14, 24, 0, 99, consistent data_len) |
| C2(c) | `…::mt5_c2c_malformed` | the four exact `Malformed` strings (L13) |
| C2(d) | `…::mt5_c2d_unsynced_bytes` | exact bytes |
| C3(a) | `reekon::advert::tests::mt5_c3a_manufacturer_and_battery` | exact candidate (and the NUL-padded name, L25) |
| C3(b) | `…::mt5_c3b_reject_wrong_manufacturer` | `T1M 25 ft`; `None` × 4 |
| C3(c) | `…::mt5_c3c_keyboard_mode` | the two exact keyboard candidates (L14); `None` |
| C3(d) | `…::mt5_c3d_firmware_version` | exact `Some/None` × 5 |
| C3(e) | `…::mt5_c3e_uuid_constants` | the seven 128-bit strings |
| C4(a) | `measuring::reconnect::tests::mt5_c4a_five_attempts_then_connect_failed` | exact action trace t+0…t+60 (attempts 3, 4, 6, 10, 18 s; `connect_failed` at 18 s; nothing more) |
| C4(b) | `…::mt5_c4b_fast_phase_then_slow_scans` | exact trace over 10 min, (i) `away`, (ii) `not_found`; slow starts 120, 180, …, 600 s |
| C4(c) | `…::mt5_c4c_reconnect_in_slow_phase_and_keyboard_mode` | exact traces: scans at minutes 2–6, a fast phase at minute 7; `keyboard_mode` once, held to the phase end, ended by an attempt |
| C5(a) | `tape::mt5_reekon::mt5_c5a_connect_sequence` | the whole call list (L7, L8) and the whole sink list |
| C5(b) | `…::mt5_c5b_incompatible_tape_and_serial_mismatch` | per fault: whole call list ending `disconnect`, whole sink list, no call after a second advert; mismatch: `disconnect`, `start_scan`, sink `[Connecting]`, no second connect |
| C5(c) | `…::mt5_c5c_low_mtu_and_unreadable_firmware_are_logged_not_blocking` | WARN line `tape.mtu 23`; line `tape.firmware Vx`; the full sequence completes |
| C5(d) | `…::mt5_c5d_item_sent_during_the_request_comes_after_sync_and_writes_nothing` | sink order ends `sync, item`; with a ready run, width stays empty; a press after the window writes `91` (shows the run was ready) |
| C6(a) | `…::mt5_c6a_legacy_twin_then_item_gives_one_reading` | width `"121"`, depth empty |
| C6(b) | `…::mt5_c6b_disconnect_starts_the_fast_phase_and_keeps_the_run` | tape state `reconnecting`; the only new call is `start_scan`; snapshot `run` equal before/after |
| C6(c) | `…::mt5_c6c_bluetooth_off_on_and_denied` | exact sink and call tails (with L28); denied → `[bluetooth_denied]` only |
| C6(d) | `…::mt5_c6d_battery_notification_and_malformed_message` | sink tail exactly `[Battery(64), Malformed{opcode=13 len=- hex=0d000000220000}]` (the core's note is MT1's, already tested there) |
| C7(a) | `…::mt5_c7a_bluetooth_link_is_made_lazily_and_reused` | factory calls 0 / 1 / 1 (L27) |
| C7(b) | `…::mt5_c7b_development_tape_only_in_a_debug_build` | `Dev`, `Reekon`, `Reekon` |
| C7(c) | `psm-desktop mt_tests::mt5_c7c_info_plist_bluetooth_usage_and_existing_keys` | the plist's exact key/string pairs, in order (L31) |
| C7(d) | `psm-desktop mt_tests::mt5_c7d_startup_without_a_saved_tape_makes_no_bluetooth_link` | `bind_port(Reekon, counting)` + `startup(default)` + 6 worker periods → 0 factory calls (L16) |
| C8(a) | `crates/integrations/tests/tape_check_bin.rs::mt5_c8a_help_lists_the_options` | exit 0; the three flags (L20) |
| C8(b) | `…::mt5_c8b_binary_embeds_the_bluetooth_usage_plist` (macOS) | `<string>com.psm.tape-check</string>` and `<key>NSBluetoothAlwaysUsageDescription</key>` (L19) |
| C8(c) | `reekon::check::tests::mt5_c8c_report_lines` | the four exact strings |
| C8(d) | `reekon::check::tests::mt5_c8d_arguments` | `Err`, `Err`, exact `Ok(CheckArgs{…})` (L22) |

No test outside these rows was added. The C4 rows are also the core-mechanism unit tests of `ReconnectPolicy`.

## Assumptions (delegated choices and open details, smallest option)
1. **Async style:** `BleLink` uses `async_trait`. `events()` hands over, without waiting, what arrived since the last call. Production `ReekonTape` runs a worker thread that steps every 50 ms *inside* a current-thread tokio runtime (`tokio::time::sleep` between steps). This matters: btleplug's CoreBluetooth adapter forwards events from a `tokio::task::spawn`ed task (`corebluetooth/adapter.rs:59`), which only runs while that runtime is driven. Codex's draft slept outside the runtime, so on the real tape no advert would ever have arrived.
2. **Commands never wait on Bluetooth.** `use_device` / `scan` / `reconnect` go to a queue with its own lock, and the sink and connection info have their own locks too. A 10 s connect attempt never blocks a Tauri command.
3. `PeerId` = btleplug's `PeripheralId` as a string. `ScriptedLink` uses `peer-1`.
4. **Policy API (L5):** `PolicyAction { StartScan, StopScan, Connect, Status(TapeStatus), Wait }`, plus `next_deadline()`, `wants_scan()`, `stop()` and `on_serial_mismatch(now)`, alongside the plan's methods.
5. **A returning tape reconnects by itself.** A sighting during the slow phase starts a new fast phase whose first attempt is that sighting ("a returning tape is found within a minute", MC-MT5; needed for probe P7). After `connect_failed` the slow scans continue, so turning the tape off and on (the notice's advice) reconnects. There are still at most 5 attempts per fast phase.
6. **Serial mismatch:** the attempt does not count, the fast phase scans on, and that peer is skipped until the next choice or Reconnect tape (the plan says "for the rest of the phase"; skipping it a little longer is the smaller rule).
7. **Statuses are deduplicated** by the adapter (the same status twice in a row is sent once; `SyncRequested` counts as `syncing`). Battery is sent only when it changes. `keyboard_mode` is shown once per phase, and an attempt shows the phase's own status again (`Connecting…` for a fresh choice, else `Reconnecting…`).
8. **Bluetooth off** shows `Turn Bluetooth on` only when a tape is chosen. A photographer without a tape gets no notice and no Health entry. `PoweredOn` after `Unknown` (the first-time prompt) restarts the fast phase without a status change, because a scan started while the state was unknown is dropped by macOS.
9. **Link creation fails without a denial** (for example no adapter): logged as `tape.link error=…`. The policy runs on without a link, so the phase ends `not_found`. The factory is retried only on the next command, never on every poll, which avoids a burst of Bluetooth prompts or threads.
10. **Reconnect tape while connected** drops the connection and starts a fast phase.
11. **L29:** any other link error in the sequence, or a Protocol Version shorter than 4 bytes, means disconnect + `on_connect_failed(attempt start)`.
12. **L15:** an advert with REEKON data and no name is named by its model words.
13. **L21:** `pub mod check` lives in the lib (`parse_args`, `line`, `summary`). Connection facts come through `ReekonTape::connection_info()`. The `tape …` line appends `serial "<raw>"` (L12: the raw serial, NULs visible) and prints `battery -` when unknown. The check also prints `refused uuid=… (negative)` for a negative item, and lists keyboard-mode advertisers when scanning without `--device`. With several tapes found it asks for `--device`.
14. **Logs:** `tape.firmware <text>` is logged at info on every connect (probe P1) and as a warning when below 1.5.0 or unreadable. `tape.connect step=<name> ok=<bool>` is logged per step. `tape.protocol <n>` and `tape.mtu <n>` are logged (a warning below 45). The check binary installs no log subscriber: its lines come from events, and adding `tracing-subscriber` to `psm-integrations` was outside the perimeter.
15. **L32:** the run rows build `MeasuringRuntime::manual(ReekonTape, …)` on the `table()` app in `mt5_reekon.rs`. `testkit/src/tape.rs` is unchanged.
16. C7(d) waits six worker periods (300 ms), because `bind_port`'s adapter runs on its own thread. A wrong implementation would have called the factory within one period.
17. C7(c) reads the plist as text with a tiny key/string pair reader; no plist crate was added.

## Deviations
- **Revised U1/U2 after their checkpoints.** Codex's U1 (`aeb1cab2`) and U2 (`d78e47d8`) had defects. They are fixed in `2f85bc8e` (U1 files) and `065d6e9d` (U2 files together with U3, because `adapter.rs`, `link.rs`, `mt5_reekon.rs`, `reekon/mod.rs` and `Cargo.toml` carry both units' work and interactive staging is unavailable). What changed:
  - the C2(c), C3(c) and C5–C6 assertions were `contains`/`starts_with` and are now exact;
  - the policy never reconnected a tape that returned in the slow phase;
  - a serial mismatch stopped all scanning;
  - a keyboard-mode advertiser re-emitted its status on every advert;
  - advert battery was emitted only in the wrong branch;
  - a denied factory would have been retried every 50 ms;
  - the production worker starved btleplug's tasks;
  - C5(d)'s run half could pass for a reason other than "stored", now shown by a later live write;
  - C6(b) did not check the run, now it does;
  - C5(c) did not check logs, now it does.
- `ReekonTape::started(factory, clock)` (used by `bind_port`) and `ReekonTape::with_no_request(clock)` (the check's `--no-request`) are added beside the registry's `new` / `manual`.
- `crates/testkit/src/lib.rs`: `pub mod fake_ble;` sits in alphabetical order, not appended at the end (master plan §3). `cargo fmt` sorts consecutive `mod` lines, so an appended line fails the fmt gate.
- `psm-integrations` gains a `test-fixtures` feature, enabled by testkit's dependency, and a dependency on `async-trait` (U2, Codex).

## Files changed (write perimeter, this phase: `e1ee21f8..HEAD`)
- `Cargo.lock` (btleplug 0.13.5 and its tree, async-trait; U1/U2 commits)
- `crates/integrations/Cargo.toml` (btleplug, async-trait, `[[bin]] psm-tape-check`, `build = "build.rs"`, feature `test-fixtures`)
- `crates/integrations/build.rs`, `crates/integrations/tape_check_Info.plist` (new)
- `crates/integrations/src/measuring/mod.rs` (`pub mod reconnect; pub mod reekon;`, `PortKind`, `port_kind`, `bind_port`)
- `crates/integrations/src/measuring/reconnect.rs` (new)
- `crates/integrations/src/measuring/reekon/{mod.rs, decode.rs, advert.rs, uuids.rs, fixtures.rs, link.rs, adapter.rs, check.rs}` (new)
- `crates/integrations/src/bin/psm_tape_check.rs` (new), `crates/integrations/tests/tape_check_bin.rs` (new)
- `crates/testkit/Cargo.toml` (async-trait, uuid, the `test-fixtures` feature), `crates/testkit/src/lib.rs` (`pub mod fake_ble;`), `crates/testkit/src/fake_ble.rs` (new)
- `crates/testkit/tests/suite/tape/mod.rs` (`mod mt5_reekon;`), `crates/testkit/tests/suite/tape/mt5_reekon.rs` (new)
- `apps/desktop/src-tauri/src/lib.rs` (`run()` binds through `bind_port`), `apps/desktop/src-tauri/Info.plist`, `apps/desktop/src-tauri/src/mt_tests.rs` (C7(c), C7(d))
- `docs/guide/{02_architecture.md, 03_rules_and_principles.md, 04_change_impact.md, 05_working.md}`
- `docs/implementation/plans/MT5_reekon_adapter.md` (Tracker line, Review log), this handoff
- Mutation-probe files: none (no mutation regime, flow §4). No archgraph in this repository.

## Checkpoint SHA
In order: U1 `aeb1cab2` (Codex) · U2 `d78e47d8` (Codex) · U1 revisions `2f85bc8e` · U2 revisions + U3 `065d6e9d` · closing (tracker, Review log, handoff) — the commit that contains this file.

## Stamp
Closing gate (`master_plan_tape.md` §7.3), once, in order, on this Mac; no Bluetooth (`psm-tape-check` only with `--help`):
| Command | Tree | Result |
|---|---|---|
| `cd apps/desktop && npm run build` | `065d6e9d` | green (chunk-size warning only, as before) |
| `cargo test --workspace --no-fail-fast` | `065d6e9d` | **4579 passed, 0 failed, 0 ignored**, 10 min 47 s wall |
| `cargo clippy --workspace --all-targets -- -D warnings` | `065d6e9d` → red: 4 lints in this phase's files (`collapsible_if` × 2, `await_holding_lock` on the engine, `type_complexity` in C5(b)'s cases) | fixed (the engine lock became `tokio::sync::Mutex`, held only by `step`; let-chains; a `Fault` alias); re-run: **green** |
| `cargo fmt --all -- --check` | after the fixes | green |
| `cd apps/desktop && npm run typecheck` | after the fixes | green |
| `npm test` | after the fixes | **320 files, 2283 passed** |

After the clippy fixes only the touched test files were run again (flow §4A): `cargo test -p psm-testkit --test suite -- tape::mt5_reekon::` 10/10 · `cargo test -p psm-integrations --lib -- reekon reconnect` 18/18 · `cargo test -p psm-integrations --test tape_check_bin` 2/2 · `cargo test -p psm-desktop mt_tests` 6/6. Pre-existing failures: none. The fixes are in the closing commit.

## Manual try-out (the owner, the work Mac and the T1M, about 20 minutes: the hardware check M-MT5)
Before: charge the tape and choose **APP** in its Bluetooth menu (not keyboard).
1. In Terminal: `cd ~/Desktop/Developer/Photo-Session-Manager-tape`
2. `cargo run -p psm-integrations --bin psm-tape-check -- --seconds 30`, then press the tape's button once. Allow Terminal to use Bluetooth when macOS asks. The tape is listed with its id. Without a saved tape the check uses the only tape it finds; rerun with `--device <that id>` if it asks. The `tape …` line shows firmware (P1), protocol and MTU (P2), and the raw serial.
3. `cargo run -p psm-integrations --bin psm-tape-check -- --device <id> --seconds 300`, then:
   a. press 20 times at different lengths: 20 `reading … origin=live` lines, each cm equal to the display rounded up;
   b. leave the tape 5 minutes, then press: no `status` line in between, and the reading arrives (P6);
   c. switch the tape off, wait 2 minutes, switch it on and press: `status Reconnecting…`, then `status Loading tape memory…`, then `status Connected` (P7).
4. Save about 50 readings on the tape with the app closed, power-cycle it, and run the check again: those readings come as `origin=stored` and are counted under stored (P4).
5. `cargo run -p psm-integrations --bin psm-tape-check -- --device <id> --no-request --seconds 60`, then press 5 times: note whether 5 readings arrive (P3).
6. The app: `cd apps/desktop && PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev` (without `PSM_DEV_TAPE`). Settings › Tape lists the tape → **Use this tape**, and allow Bluetooth for Session Manager. Open the measuring popup and press: the value lands in the card (P8: note whether macOS asked again).
7. Send the printed lines to the orchestrator for `evidence/reekon_t1m.md` §Probes.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
