---
phase: MT5_reekon_adapter
title: The REEKON T1M Bluetooth adapter — the byte decoder and the advert reader on fixtures built from the SDK's figures, the reconnect policy over the clock, the connect sequence and runtime events on a scripted Bluetooth link, lazy Bluetooth, the macOS usage text, binding the adapter in the app, and the owner's hardware check command
difficulty: high
projection: done
depends_on: [MT4_phone_measuring]
blocked_on: none
---
# MT5 — The REEKON T1M adapter (book `10I` MC-MT4, MC-MT5, MC-MT13; evidence `reekon_t1m.md` S1–S33, P1–P9)

**Tracker:** APPROVED 2026-12-12 (opus) — review r1: APPROVED_WITH_NOTES. Perimeter = the declared paths (`e1ee21f8..313eabb6`, 30 files); reviewer run on code tree `313eabb6`: `tape::` 125/125, `psm-integrations` all green (lib 191, `tape_check_bin` 2/2), `psm-desktop mt_tests` 6/6, clippy, fmt, typecheck green; 32/32 rows hold at their boundaries; no assumption contradicts 10I; H1–H8 hold; no test reaches btleplug; 5 backlog notes. M-MT5 (hardware check) is the owner's.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of `plans/MT4_phone_measuring.md`. `projection: yes`: a projection session reads this plan first and
anything other than `PROJECTED_CLEAN` stops the runner for the orchestrator.)

## Goal
`master_plan_tape.md` §4.4 (`measuring/reconnect.rs`, `measuring/reekon/`, `bin/psm_tape_check.rs`), §4.5 (binding,
Info.plist), §7.4 (btleplug shapes). After this milestone the app talks to the owner's T1M; the owner confirms it in
the morning with the hardware check (M-MT5, operational, not a CI row).
**Not here:** the live blade value (only if cheap; not planned); keyboard-mode bridging; other REEKON tools; anything
in the run (MT1 owns it: the adapter only reports, MC-MT4).

## How to work this plan (flow.md §10, master_plan_tape.md §3)
One runner phase of 3 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `MT5·C<n>(<row>)`. Tests named after their row.
- **Open details:** book `10I` MC-MT4, MC-MT5, MC-MT13; `evidence/reekon_t1m.md` S1–S33 (the SDK PDF is not in the
  repository and is never needed: the S-facts are the source); `master_plan_tape.md` §4.4, §7.4; the btleplug 0.13.5
  source in `~/.cargo/registry/src/*/btleplug-0.13.5`; then the smallest option. Record each under **Assumptions**.
- **NO BLUETOOTH, EVER, IN THIS SESSION** (§3). No test, command or try-out of this session creates a btleplug
  `Manager`, starts a scan or runs `psm-tape-check` beyond `--help`. Every adapter row runs on `ScriptedLink`
  (`crates/testkit/src/fake_ble.rs`, new) through the `BleLink` seam; the decoder and advert rows on byte fixtures. The
  btleplug implementation `BtleplugLink` is exercised only by the owner's hardware check.
- **Fixtures** (`crates/integrations/src/measuring/reekon/fixtures.rs`, `#[cfg(test)]`, and reused by testkit through
  a `pub mod fixtures` behind a `test-fixtures` feature if needed): each built **byte by byte in code** from the S-facts
  with a comment naming the fact (S2, S12, S15, S16, S24, S26, S27, S31, S32), never captured from a device, never
  hand-typed hex without that derivation.
- **The dependency:** add `btleplug = "=0.13.5"` to `crates/integrations/Cargo.toml`. Resolving it needs the network
  once (`master_plan_tape.md` §7.1: `--offline` fails on `bluez-async`). If cargo cannot reach the registry, stop with
  `STATE: BLOCKED` naming this; do not vendor or patch.
- **Test homes:** unit tests in `measuring/reekon/{decode.rs, advert.rs}` and `measuring/reconnect.rs`; adapter rows on
  `ScriptedLink` in `crates/testkit/tests/suite/tape/mt5_reekon.rs` (new; `mod` line in `tape/mod.rs`); the check
  binary rows in `crates/integrations/tests/tape_check_bin.rs` (new; uses `env!("CARGO_BIN_EXE_psm-tape-check")`).
- §3's Perimeter rule applies. **Declared additions:** `Cargo.lock`; a test that asserts the exact binding of the tape
  port in `run()` (none today).
- **Reviewer notes** go to `docs/implementation/backlog_tape/MT5_reekon_adapter.md`.
- **Implementer:** the runner default (Codex; Claude Opus when Codex is out). The plan sets no `implementer:` key.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The decoder, the Request Unsynced bytes, the advert reader, keyboard mode, the firmware parse (pure, on SDK fixtures) | 3 | 13 | yes (integrations) |
| U2 | `ReconnectPolicy` (pure, over the clock); `BleLink`, `ScriptedLink`, `ReekonTape` (connect sequence, notifications, disconnects, Bluetooth state, battery) | 3 | 10 | yes (integrations, testkit) |
| U3 | Lazy Bluetooth, `BtleplugLink`, binding in `run()`, Info.plist, the hardware check binary; guide | 2 | 8 | yes (integrations, desktop, guide) |
| **Total** | | **8** | **31** | |

---

## U1 — Decoder and advert (the projection's focus)

**Files:** `crates/integrations/Cargo.toml` (btleplug), `Cargo.lock`, `crates/integrations/src/measuring/reekon/{mod.rs,
decode.rs, advert.rs, uuids.rs, fixtures.rs}` (new), `crates/integrations/src/measuring/mod.rs` (`pub mod reekon;`).

**Core mechanisms (named; unit-tested on fixtures):** `decode(bytes) -> Decoded` — message = opcode u32 LE ‖ data_len
u32 LE ‖ data (S12, S25); `len < 8` or `data_len ≠ len − 8` → `Malformed`; opcode 13 → `data_len < 34` or
`data[0] ≠ 1` → `Malformed`, else `uuid = u32 LE @1`, `length_um = i32 LE @8` (as i64), `flags = u16 LE @16` with REL
0x0001, CENTER 0x0002, MEASURE BACK 0x0004 (S15, S16, S26, S27 item masks); opcode 4 → `Ignored` (S14); opcodes 14–24
and any other → `Ignored` (S12, S13). `candidate_of(advert) -> Option<TapeCandidate>` — manufacturer data of company
0x0DF4 (the id already removed by btleplug, §7.4) with ≥ 9 bytes, `device_type = bytes[0] ∈ {2, 3}`, `device_id =
bytes[1..9]` reversed as 16 lowercase hex digits (S2, S4, S31); model `T1M 16 ft` / `T1M 25 ft` (S3); battery = the
service data of UUID `0000180f-0000-1000-8000-00805f9b34fb` byte 0 (S2). `is_keyboard_mode(name, services)` — the name
with trailing `0x00` trimmed ends in ` [HID]`, or services contain `0x1812` (as its 128-bit form) **and** the name
starts with `REEKON` (S5, S28, MC-MT13). `firmware_at_least("V1.5.0", (1,5,0))` — `V` then three dot-separated
integers; anything else → `None` (logged, continue).

**Criteria**
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MT5·C1(a) | `decode` | fixture `tape_item(uuid 0x12345678, position 1 203 500, flags REL\|BACK)`: `0D 00 00 00` ‖ `22 00 00 00` ‖ 34 data bytes with `data[0] = 1`, uuid LE at 1, position LE at 8, flags `05 00` at 16, the rest 0 | `Item { tape_uuid: 0x12345678, length_um: 1203500, flags: {relative: true, center: false, from_back: true} }` | MC-MT13, M-MT8 |
| MT5·C1(b) | `decode` | the same with position −2 500 (two's complement) and flags `02 00` | `length_um = -2500` (refused later by the tape service, MC-MT4), `center: true` only | MC-MT13, M-MT8 |
| MT5·C1(c) | `decode` | a tape item with `data_len = 40` (6 trailing bytes 0xFF) | the same item as C1(a): bytes after 34 ignored | MC-MT13 (S26) |
| MT5·C1(d) | `decode` | flags `08 00` (a T1R-only bit, S16) on a tape item | no mode set (`relative`, `center`, `from_back` all false) | S16, S27 |
| MT5·C2(a) | `decode` | a legacy message (opcode 4, data_len 24, 24 bytes) | `Ignored` (no item, no `Malformed`) | MC-MT13 (S14), M-MT8 |
| MT5·C2(b) | `decode` | opcodes 14, 24, 0, 99, each with a consistent `data_len` | `Ignored` each | MC-MT13, M-MT8 |
| MT5·C2(c) | `decode` | 7 bytes; `0D 00 00 00 ‖ 22 00 00 00` + 33 bytes; opcode 13 with `data_len 33`; opcode 13 with `data[0] = 2` | `Malformed` each, with a detail naming the reason | MC-MT13, M-MT8 |
| MT5·C2(d) | `REQUEST_UNSYNCED` | — | exactly `[0x05, 0, 0, 0, 0, 0, 0, 0]` | MC-MT13 (S24) |
| MT5·C3(a) | `candidate_of` | manufacturer `{0x0DF4: [0x02, 0x08, 0x07, 0x06, 0x05, 0x04, 0x03, 0x02, 0x01]}`, service data 0x180F `[0x52]`, name `REEKON T1M` + six `0x00` | `TapeCandidate { device_id: Some("0102030405060708"), name: "REEKON T1M", model: Some("T1M 16 ft"), battery: Some(82), keyboard_mode: false }` | MC-MT13, M-MT8 |
| MT5·C3(b) | `candidate_of` | the same with `device_type` 3; with 8 bytes; with type 1; with type 5; under company 0x004C | `T1M 25 ft`; `None`; `None`; `None`; `None` | MC-MT13 (S3, S31), M-MT8 |
| MT5·C3(c) | `is_keyboard_mode` / `candidate_of` | name `REEKON T1M [HID]` + `0x00`s, no manufacturer data; name `REEKON T1M`, services `[0x1812]`; name `Magic Keyboard`, services `[0x1812]` | keyboard candidate (`device_id: None`, `keyboard_mode: true`, name trimmed); keyboard candidate; `None` (not a tape) | MC-MT13 (S5, S28) |
| MT5·C3(d) | `firmware_at_least` | `"V1.5.0"`, `"V1.10.0"`, `"V1.4.9"`, `"1.5"`, `""` | `Some(true)`, `Some(true)`, `Some(false)`, `None`, `None` | MC-MT13 |
| MT5·C3(e) | `uuids.rs` | the constants | Sync `43744f76-de4d-4b05-a14a-0c133a785d8e`, Comm `6f0b2d1e-99e2-4ef4-bfab-70a5f3890f32`, Protocol Version `2731f0a6-c56c-4da8-85bd-a586145ad952`, Battery service 0x180F, Battery Level 0x2A19, Serial Number 0x2A25, Firmware Revision 0x2A26 (128-bit forms) | S7, S9, S21 |

**Unit test commands:** `cargo test -p psm-integrations reekon`

---

## U2 — Reconnect policy, the link seam, the adapter

**Files:** `crates/integrations/src/measuring/reconnect.rs` (new), `crates/integrations/src/measuring/reekon/{link.rs,
adapter.rs}` (new; `link.rs` holds the `BleLink` trait, `LinkEvent`, `Advert`, and — in U3 — `BtleplugLink`),
`crates/testkit/src/fake_ble.rs` (new), `crates/testkit/src/lib.rs`, `crates/testkit/tests/suite/tape/{mod.rs,
mt5_reekon.rs}`.

**The seam (exact; only shapes btleplug 0.13.5 produces, §7.4):** `LinkEvent { Advert(Advert), State(LinkState),
Disconnected(PeerId), Notification { peer, characteristic: Uuid, value: Vec<u8> } }`; `Advert { peer: PeerId,
local_name: Option<String>, manufacturer: HashMap<u16, Vec<u8>>, service_data: HashMap<Uuid, Vec<u8>>, services:
Vec<Uuid> }`; `LinkState { Unknown, PoweredOn, PoweredOff }`; `LinkError { PermissionDenied, NotConnected, TimedOut,
DeviceNotFound, Other(String) }`. `BleLink` (async; the implementer picks `async_trait` or boxed futures):
`events()`, `start_scan(services: Vec<Uuid>)`, `stop_scan()`, `connect(peer, timeout_ms)`, `discover(peer) ->
Vec<Uuid>` (service UUIDs), `read(peer, characteristic) -> Vec<u8>`, `write_with_response(peer, characteristic,
bytes)`, `subscribe(peer, characteristic)`, `mtu(peer) -> u16`, `disconnect(peer)`. `ScriptedLink` answers each call
from a script and records the calls in order; a test pushes `LinkEvent`s.

**`ReekonTape`** implements `TapePort`. `ReekonTape::manual(link_factory, clock)` (tests: `step()` processes pushed
link events and due policy deadlines on the calling thread) and `ReekonTape::new(clock)` (production: its own thread
with a current-thread tokio runtime; the factory makes a `BtleplugLink`). Per chosen device it runs: the reconnect
policy; at first sight of the chosen `device_id` the connect sequence (MC-MT13, exactly): connect (10 s) → discover →
Sync service absent → `update_needed` → read Serial Number ≠ device_id → disconnect, treat as not seen → read Firmware
Revision below 1.5.0 → `update_needed` (unparsable → log `tape.firmware`, continue) → read Protocol Version (u32 LE)
≠ 3 → `protocol` → log `tape.mtu <n>` (a warning below 45, never blocking) → subscribe Battery Level → subscribe Comm →
write `REQUEST_UNSYNCED` with response → emit `SyncRequested` (the core sets `syncing`). Then: Comm notifications →
`decode` → `Item` / dropped / `Malformed`; Battery Level read once and notified → `Battery(n)`; adverts while scanning
→ `Candidate`s (Settings › Tape) and battery.

**Core mechanisms:** `ReconnectPolicy` (pure; `on_disconnect(now)`, `on_reconnect(now)`, `on_seen(now)`,
`on_connect_failed(now)`, `on_connected()`, `on_keyboard_seen()`, `next(now) -> PolicyAction`) — unit tests over
`Instant`s, no clock port needed for the pure part; the adapter feeds it `clock.mono()`.

**Criteria**
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MT5·C4(a) | `ReconnectPolicy` | a disconnect at t; the tape seen at t + 3 s; every connect attempt fails | attempts at t+3 s, then 1, 2, 4, 8, 16 s after each failure; after the 5th failure → `needs_action · connect_failed`; no 6th attempt in the fast phase | MC-MT5, M-MT4 |
| MT5·C4(b) | `ReconnectPolicy` | a disconnect at t; the tape never seen; (i) seen once earlier in the process, (ii) never seen since start | scanning (service filter 0x180F) from t to t + 60 s, then (i) `disconnected · away`, (ii) `needs_action · not_found`; then one 10 s scan starting every 60 s | MC-MT5, M-MT4 |
| MT5·C4(c) | `ReconnectPolicy` | 10 minutes in the slow phase; `on_reconnect` at minute 7; a keyboard-mode advertiser seen in a phase | ≤ 1 scan start per 60 s before minute 7; a fast phase at once at minute 7; status `needs_action · keyboard_mode` while the keyboard advertiser is seen | MC-MT5, M-MT4 |
| MT5·C5(a) | `ReekonTape` on `ScriptedLink` (all answers good: serial = device id, firmware `V1.5.0`, protocol `03 00 00 00`, mtu 185, battery `[0x52]`) | `use_device(Some(id))`; push an `Advert` of that id | link calls in this order: `start_scan([0x180F])`, `connect`, `discover`, `read(Serial)`, `read(Firmware)`, `read(Protocol)`, `mtu`, `subscribe(BatteryLevel)`, `subscribe(Comm)`, `write_with_response(Comm, 05 00 00 00 00 00 00 00)`; sink events `Status(Connecting)`, `Battery(82)`, `SyncRequested` (the core then shows `syncing`, MT1) | MC-MT13 connect sequence |
| MT5·C5(b) | same, one fault each (four runs) | no Sync service; firmware `V1.4.0`; protocol `04 00 00 00`; serial ≠ device id | `NeedsAction{update_needed}`; `NeedsAction{update_needed}`; `NeedsAction{protocol}`; `disconnect` called, no status change, the policy keeps scanning | MC-MT13, MC-MT5 |
| MT5·C5(c) | same, mtu 23; firmware `Vx` | — | log `tape.mtu 23` as a warning and the sequence completes; log `tape.firmware Vx` and the sequence completes | MC-MT13 |
| MT5·C6(a) | a connected `ReekonTape` behind a `TestTape`-style runtime (`MeasuringRuntime::manual` with this port) and a run in `ready(width)` after the sync window closed | push Comm notifications: legacy opcode 4 for uuid 7, then the tape item 13 for uuid 7 (1 203 500) | exactly one reading; `width = "121"` | MC-MT13 (S14), M-MT1, M-MT8 |
| MT5·C6(b) | connected | push `Disconnected(peer)` | `Status(Reconnecting)` and the fast phase starts (`start_scan`); the run is unchanged | MC-MT5, M-MT4 |
| MT5·C6(c) | the link | push `State(PoweredOff)`; then `State(PoweredOn)`; and (another run) the factory fails `PermissionDenied` | `NeedsAction{bluetooth_off}`; then a fast phase; `NeedsAction{bluetooth_denied}` | MC-MT5 |
| MT5·C6(d) | connected | a Battery Level notification `[0x40]`; a Comm notification of 7 bytes | `Battery(64)`; `Malformed{…}` (the core's note shows) | MC-MT5, MC-MT4 |

**Unit test commands:** `cargo test -p psm-integrations reconnect` · `cargo test -p psm-testkit --test suite -- tape::mt5_reekon::`

---

## U3 — Lazy Bluetooth, binding, Info.plist, the hardware check

**Files:** `crates/integrations/src/measuring/reekon/link.rs` (`BtleplugLink`), `crates/integrations/src/measuring/mod.rs`
(`port_kind`), `apps/desktop/src-tauri/src/lib.rs` (`run()` binds `ReekonTape::new` unless the development tape is
chosen), `apps/desktop/src-tauri/Info.plist`, `crates/integrations/src/bin/psm_tape_check.rs` (new),
`crates/integrations/Cargo.toml` (`[[bin]] name = "psm-tape-check" path = "src/bin/psm_tape_check.rs"`),
`crates/integrations/build.rs` (new: embeds a minimal Info.plist into **only** the check binary with
`cargo:rustc-link-arg-bin=psm-tape-check=-Wl,-sectcreate,__TEXT,__info_plist,<path>` on macOS, so the Terminal-run
check has the Bluetooth usage text), `crates/integrations/tape_check_Info.plist` (new: `CFBundleIdentifier`
`com.psm.tape-check`, `NSBluetoothAlwaysUsageDescription` as the app's), `crates/integrations/tests/tape_check_bin.rs`
(new), `crates/testkit/tests/suite/tape/mt5_reekon.rs`, `docs/guide/{02_architecture.md, 03_rules_and_principles.md,
04_change_impact.md, 05_working.md}`.

**The check binary (exact behaviour):** `psm-tape-check [--device <16 hex>] [--seconds <N, default 120>] [--no-request]
[--help]`. Without `--device` it uses the tape saved in the app's settings (`PSM_DATA_DIR` or the app's default data
dir), else scans 15 s and lists candidates (one line each) and uses the only one, or asks to rerun with `--device`.
It runs the production `ReekonTape` (with `--no-request` skipping only the Request Unsynced write, for probe P3) and the
production `TapeService` (no run, no database writes), and prints, with a local time stamp `HH:MM:SS.mmm` on each line:
`tape <device_id> "<name>" firmware <text> protocol <n> mtu <n> battery <n>%` once connected;
`reading uuid=<hex8> um=<n> cm=<n> origin=<live|stored>` for each reading (cm by `cm_from_um`);
`repeat uuid=<hex8>` for a dropped repeat; `status <text>` for each status change; `malformed <detail>`; and at the end
`summary: readings <n> (live <n>, stored <n>), repeats <n>, malformed <n>, disconnects <n>, reconnects <n> (longest <s> s)`.
The formatting is a pure function (`check_report::line(event)`, `check_report::summary(counts)`) unit-tested.

**Criteria**
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MT5·C7(a) | `ReekonTape::manual` with a counting factory | `start`, `use_device(None)`, `scan(false)`; then `scan(true)`; then `use_device(Some(id))` | factory calls: 0; then 1; still 1 (the link is reused) | MC-MT13 lazy Bluetooth |
| MT5·C7(b) | `measuring::port_kind(debug_build, env)` (the function `run()` uses) | `(true, PSM_DEV_TAPE=1)`; `(true, unset)`; `(false, PSM_DEV_TAPE=1)` | `Dev`; `Reekon`; `Reekon` (a release build has no development tape) | MC-MT14, §4.5 |
| MT5·C7(c) | `apps/desktop/src-tauri/Info.plist` (read by a Rust test in `mt_tests.rs`) | — | key `NSBluetoothAlwaysUsageDescription` with the string `Session Manager connects to your Bluetooth measuring tape to fill in dimensions.`; the existing keys unchanged | MC-MT13 macOS |
| MT5·C7(d) | `run()`'s startup with `ReekonTape` and no saved tape (`mt_tests.rs`, counting factory) | start the app state | no factory call (no Bluetooth prompt for a photographer without a tape) | MC-MT13 |
| MT5·C8(a) | `CARGO_BIN_EXE_psm-tape-check --help` | run | exit 0; usage lists `--device`, `--seconds`, `--no-request`; no Bluetooth (the help path returns before any link is made) | §4.4 |
| MT5·C8(b) | the check binary's bytes | read the file | contain `NSBluetoothAlwaysUsageDescription` (the embedded Info.plist) | U3 build.rs |
| MT5·C8(c) | `check_report::line` / `summary` | a reading (uuid 0x2a, 1 203 500, stored), a repeat, a status `Reconnecting…`, counts (12, 10, 2, 1, 0, 1, 1, 14.2 s) | `reading uuid=0000002a um=1203500 cm=121 origin=stored`; `repeat uuid=0000002a`; `status Reconnecting…`; `summary: readings 12 (live 10, stored 2), repeats 1, malformed 0, disconnects 1, reconnects 1 (longest 14.2 s)` | M-MT5 support |
| MT5·C8(d) | argument parsing | `--device ABC`; `--seconds 0`; `--device 0102030405060708 --seconds 30` | refused (16 lowercase hex needed); refused (≥ 1); accepted | §4.4 |

**Unit test commands:** `cargo test -p psm-integrations` · `cargo test -p psm-testkit --test suite -- tape::mt5_reekon::` ·
`cargo test -p psm-desktop mt_tests`

---

## Projection amendments (round 0 → orchestrator, 2026-12-12) — these override any conflicting text above and `master_plan_tape.md` §4.4/§4.10
Source: `docs/implementation/handoffs/reviewer/handoff_MT5_reekon_adapter_projection_r0.md` (ledger L1–L32). Each
recommendation there is adopted as written unless stated otherwise here. Criteria stay **8**; rows become **32** (C5(d)
added; U2 has 11).

**Reconnect policy (U2, C4):**
- **L1** 5 connect attempts in all: the first at sight, then retries after 1, 2, 4, 8 s; `connect_failed` at once on
  the 5th failure. `RETRY_MS = [1_000, 2_000, 4_000, 8_000]` (book 10I MC-MT5 amended, D42). C4(a) reads accordingly.
- **L2** A failure is reported at the attempt's instant (`on_connect_failed(now)` with now = the attempt's start), so
  with the tape seen at t+3 s the attempts are at t+3, t+4, t+6, t+10, t+18 and `connect_failed` at t+18. No attempt
  starts at or after phase start + 60 s; a phase that saw the tape and ends unconnected ends in `connect_failed`.
- **L3** Slow scans start at `fast_end + k × 60 s` (k ≥ 1), each 10 s; C4(b) lists the exact start instants over 10
  minutes.
- **L4** `on_keyboard_seen(now)`. `keyboard_mode` holds from the sighting until the next connect attempt or the next
  phase start; a phase that saw only a keyboard-mode advertiser ends in `keyboard_mode`. C4(c) asserts the exact scan
  start instants (minutes 1–6, then a fast phase at 7).
- **L28** While Bluetooth is powered off, `Disconnected` changes no status and starts no phase; `PoweredOn` starts a
  fast phase only when a tape is chosen and not connected.

**The link and the adapter (U2, C5, C6):**
- **L6** `use_device(Some)` starts a fast phase and emits `Status(Connecting)` once, at that moment. After a
  disconnect, `Reconnecting` holds through the connect until `SyncRequested` (no `Connecting`). C5(a)'s sink list is the
  **whole** sequence.
- **L7** The advert in C5(a) carries no service data. Connect order: `…, mtu, subscribe(BatteryLevel),
  read(BatteryLevel), subscribe(Comm), write_with_response(…)`. `Candidate` events only while `scan(true)` is on;
  advert battery → `Battery(n)` only for the chosen device while it is not connected.
- **L8** The link scans while (Settings scan on) OR (the policy wants a scan). At the first sighting of the chosen
  device `stop_scan()` comes before `connect` unless the Settings scan is on; C5(a)'s order includes it.
- **L9 (silent-failure risk, M-MT1)** Comm notifications received before `SyncRequested` is emitted are held and
  emitted right after it (inside the sync window, so `stored`). **New row C5(d):** the scripted `write_with_response`
  answer pushes one Comm tape item → the sink order ends `…, SyncRequested, Item(…)`, and with a run armed on a ready
  step that item writes nothing.
- **L10** On `update_needed` / `protocol` the adapter disconnects and makes no further `start_scan`/`connect` until
  `reconnect()` or `use_device`; C5(b) asserts `disconnect` called and no later `connect` after a second pushed advert.
- **L11** Serial mismatch: that peer is ignored for the rest of the phase; after the disconnect no new status event; a
  second advert of the same peer gives no second `connect` (C5(b)).
- **L12 (real tape never connecting)** Serial Number and Firmware Revision are decoded as UTF-8 with trailing `0x00`
  and whitespace trimmed; the serial is compared **case-insensitively**. C5(a) scripts the serial as uppercase
  `A1B2C3D4E5F60708` against testkit's `DEVICE` `a1b2c3d4e5f60708`. The hardware check's `tape …` line prints the raw
  serial.
- **L13** `Malformed` detail is exactly `opcode=<n> len=<data_len> hex=<≤64 bytes, lowercase>`, `-` for a field the
  bytes do not hold (no `why=` suffix); C2(c) lists the four exact strings; §4.10's log line is the same text.
- **L14** C3(c): case 1 `TapeCandidate { device_id: None, name: "REEKON T1M [HID]", model: None, battery: None,
  keyboard_mode: true }`; case 2 `name: "REEKON T1M"`.
- **L25** C3(a) uses the NUL-free name `REEKON T1M` as the production shape; the NUL-padded variant may stay as an
  extra input of the same row.
- **L26** C6(a): the legacy message is opcode 4, data_len 24, 24 zero bytes (the decoder never reads its body); the
  outcome is `width = "121"` and `depth` still empty.

**Binding, Info.plist, the check (U3, C7, C8):**
- **L16** Extract the binding `run()` uses: `measuring::bind_port(kind, factory, clock) -> Arc<dyn TapePort>`.
  C7(d) = `bind_port(Reekon, counting, clock)` + `MeasuringRuntime::manual` + `measuring::startup(&rt,
  TapeSettings::default())` → 0 factory calls.
- **L17** The registry name is `ReekonTape::manual(link_factory, clock)` with `step()` (master plan §4.4 follows).
- **L18** U3 Files add `apps/desktop/src-tauri/src/mt_tests.rs`; U2 Files add `crates/testkit/Cargo.toml` (and
  `crates/testkit/src/tape.rs` if L32's second option is taken).
- **L19** C8(b) asserts `com.psm.tape-check` or the XML `<key>NSBluetoothAlwaysUsageDescription</key>`;
  `#[cfg(target_os = "macos")]`.
- **L20** C8(a): exit 0 and the usage lists the three flags (help returning before any link is a reading check).
- **L22** `check::parse_args(&[&str]) -> Result<CheckArgs, String>`; C8(d) asserts `Err`, `Err`, `Ok(CheckArgs{device:
  Some("0102030405060708"), seconds: 30, no_request: false})`.
- **L23** `BtleplugLink`: after creating the adapter, call `adapter.adapter_state()` once and emit `LinkEvent::State(..)`
  before anything else.
- **L24** The factory calls `manager.adapters()` (where `PermissionDenied` arises). A first-time deny shows
  `bluetooth_denied` only after a restart (10I MC-MT5, D42; evidence P8). No CI row.
- **L27** C7(a): the test calls `step()` after each command; counts 0 / 1 / 1.
- **L30** Retrace: C1(d), C3(e) → MC-MT13, M-MT8; C8(a)–(d) → MC-MT13 and M-MT5.
- **L31** C7(c) names the existing keys `NSAppleEventsUsageDescription` and `NSLocalNetworkUsageDescription` with their
  current strings, unchanged.

**Added to Delegated choices:** L5 (`PolicyAction` shape and a next-deadline accessor; C4 rows assert through it), L15
(an advert with REEKON data but no name → the model words, e.g. `T1M 16 ft`), L21 (`pub mod check` under
`measuring/reekon/` in the lib; an inherent `ReekonTape` accessor for firmware/protocol/MTU), L29 (other link errors in
the connect sequence → disconnect + `on_connect_failed(now)`), L32 (C6 harness: either option, recorded).

## Files expected to change
As each unit lists.

## Delegated choices (implementer decides; record under Assumptions)
- Async style of `BleLink` and how `ReekonTape`'s thread waits for link events and policy deadlines together.
- `PeerId` (btleplug's `PeripheralId` wrapped, a string in `ScriptedLink`).
- Log levels besides §4.10's.
- How the check binary finds the app's settings file (`AppPaths` as the app does).

## Manual try-out (owner; the work Mac and the T1M, about 20 minutes) — this is the hardware check, M-MT5
Before: charge the tape. In the tape's Bluetooth menu choose **APP** (not keyboard).
1. In Terminal: `cd ~/Desktop/Developer/Photo-Session-Manager-tape`
2. `cargo run -p psm-integrations --bin psm-tape-check -- --seconds 30` and press the tape's button once. macOS asks
   whether Terminal may use Bluetooth: allow it. The tape is listed with its id; rerun with `--device <that id>` if
   asked. The `tape …` line shows its firmware (P1), protocol and MTU (P2).
3. Run `cargo run -p psm-integrations --bin psm-tape-check -- --device <id> --seconds 300`. Then:
   a. press 20 times, with different lengths: 20 `reading … origin=live` lines, each cm equal to the display rounded up
      to whole cm (P2, P5, P9);
   b. leave it 5 minutes untouched, then press: no `status` line in between, and the reading arrives (P6);
   c. switch the tape off, wait 2 minutes, switch it on and press: `status Reconnecting…` then `status Connected`
      (P7).
4. Save about 50 readings on the tape with the app closed (unconnected), power-cycle it, run the check again: those
   readings come as `origin=stored` and the summary counts them under stored (P4).
5. `cargo run -p psm-integrations --bin psm-tape-check -- --device <id> --no-request --seconds 60`, press 5 times:
   note whether 5 readings arrive (P3).
6. The app: `cd apps/desktop && PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev` (without `PSM_DEV_TAPE`).
   Settings › Tape lists the tape; **Use this tape**. macOS asks for Bluetooth for Session Manager: allow. Open the
   measuring popup and press: the value lands in the card (P8: note whether macOS asked again for a re-signed build).
7. Send the printed lines (or a photo of them) to the orchestrator; they are recorded in
   `docs/intention/evidence/reekon_t1m.md` §Probes as the M-MT5 result. If anything differs, that is a correction, not a
   failure of tonight's build.

## Closing gate
`master_plan_tape.md` §7.3, once, in order — with no Bluetooth: the suite binds `ScriptedLink`; `psm-tape-check` is run
only with `--help`.

## Guide files
`docs/guide/02_architecture.md` (the REEKON adapter behind `BleLink`; lazy Bluetooth; the check binary),
`03_rules_and_principles.md` (byte fixtures are derived from the SDK facts in code; no session runs Bluetooth),
`04_change_impact.md` (btleplug upgrade → `BleLink` shapes and §7.4 re-read; Info.plist), `05_working.md` (how to run the
hardware check).

## Review log
- **2026-12-12 implement r1 (Claude Opus 5.5, pipeline-implementer; handoff
  `handoffs/implementer/handoff_MT5_reekon_adapter_implement_r1.md`).** Codex (gpt-6-sol) built a first draft of U1–U3,
  committed U1 (`aeb1cab2`) and U2 (`d78e47d8`), and ran out of usage mid-U3. This session reviewed every row against the
  plan and its amendments, revised U1 (`2f85bc8e`) and U2 with U3 (`065d6e9d`), and closed the gate.
  - **Built:** `decode` / `REQUEST_UNSYNCED` / `candidate_of` / `is_keyboard_mode` / `firmware_at_least` on byte fixtures
    derived from S-facts (`reekon/fixtures.rs`, shared with testkit by the `test-fixtures` feature); `ReconnectPolicy`
    (exact MC-MT5/D42: 5 attempts at sight +1, 2, 4, 8 s, phase-end statuses, slow scans at `fast_end + k×60 s`,
    `keyboard_mode` once per phase); `BleLink` / `BtleplugLink` (first state reported, L23); `ReekonTape` (`manual` +
    `step()`, `new` / `started` with a worker); `ScriptedLink`; `measuring::{PortKind, port_kind, bind_port}` used by
    `run()`; Info.plist usage text; `psm-tape-check` with `reekon/check.rs` and its embedded plist.
  - **Defects found in the draft and fixed:** the production worker slept outside its tokio runtime, so btleplug's
    spawned event task (`corebluetooth/adapter.rs:59`) would never have run and no advert would have arrived from the
    real tape; a tape returning in the slow phase was never reconnected (P7); a serial mismatch stopped scanning for
    good; the keyboard status was re-sent on every advert; advert battery was sent in the wrong branch; a denied
    factory would be retried every 50 ms; commands shared the engine lock with a 10 s connect (UI could block); several
    rows asserted `contains` instead of the exact outcome; C5(c) checked no log; C6(b) checked no run.
  - **Judgment calls** (each in the handoff's Assumptions): a slow-phase sighting starts a new fast phase; the slow
    scans continue after `connect_failed`; a mismatched peer is skipped until the next choice / Reconnect tape; the
    adapter deduplicates consecutive equal statuses and battery values; `bluetooth_off` only with a tape chosen;
    `PoweredOn` after `Unknown` restarts the phase silently; a non-denial link failure lets the phase end `not_found`;
    Reconnect tape while connected drops and reconnects; L29 errors → a failed attempt; the check line appends
    `serial "<raw>"`.
  - **Deviations:** `ReekonTape::started` and `with_no_request` added beside `new` / `manual`; `pub mod fake_ble;` sits
    alphabetically in `testkit/src/lib.rs` (rustfmt sorts `mod` lines, so an appended line fails the fmt gate); U2's
    and U3's shared files are in one checkpoint (no interactive staging).
  - **For the reviewer:** the check binary prints no `tape.*` log lines (no subscriber; `tracing-subscriber` is not a
    dependency of `psm-integrations`); the hardware facts stay UNPROBED until the owner's check (M-MT5).
- **2026-12-12 — review r1 (opus): APPROVED_WITH_NOTES.** Handoff
  `handoffs/reviewer/handoff_MT5_reekon_adapter_review_r1.md`.
  - **Perimeter:** `git diff --stat e1ee21f8 313eabb6` = 30 paths, exactly the handoff's declared files (U1–U3 Files,
    L18 additions `mt_tests.rs` and `testkit/Cargo.toml`, the declared `Cargo.lock`, the guide, plan and handoff). The
    declared deviations are `started`/`with_no_request`, the sorted `pub mod fake_ble;`, the `test-fixtures` feature
    and `async-trait`. Checkpoints `aeb1cab2`, `d78e47d8`, `2f85bc8e`, `065d6e9d`, `313eabb6` are in `git log`.
  - **Gate (reviewer, code tree `313eabb6`, clean; HEAD `2e52571f` adds only the prompt):** `cargo test -p psm-testkit
    --test suite -- tape::` 125/125 · `cargo test -p psm-integrations` green (lib 191 incl. the 18 MT5 unit rows,
    `tape_check_bin` 2/2) · `cargo test -p psm-desktop mt_tests` 6/6 · clippy `-D warnings` · fmt · `npm run
    typecheck` all green. The implementer's full suite (4579/0) is on `065d6e9d`. Its closing commit changed only
    `adapter.rs` (the engine lock), `psm_tape_check.rs` and `mt5_reekon.rs`, all re-run above, so the stamp stands.
  - **Rows:** all 32 read against the production code and their tests; each test asserts the row's exact outcome at
    its boundary and would fail on a wrong one. C1–C3 fixtures are derived in code from S2/S12–S16/S24–S27/S31–S32,
    and the C2(c) hex strings were checked by hand. The C4 traces match D42 (attempts t+3/4/6/10/18, `connect_failed`
    at 18; slow scans at `fast_end + k×60 s`). C5(a) is the whole call and sink list (L7, L8, L12 uppercase serial).
    C5(d) fails if L9 is undone: an item emitted before `SyncRequested` would be live and write 121. C7(d) fails on an
    eager factory. C8(b)'s needles exist only in the embedded plist (grep).
  - **Constraints:** H1–H8 hold (REEKON code only in `psm-integrations`, `run()` thin, nothing written to a platform).
    No test reaches btleplug: `btleplug_factory`/`ReekonTape::new` are referenced only by `run()` and the check
    binary, and the check binary is run with `--help` only. A release build binds the REEKON adapter, never `DevTape`
    (the `cfg` was read).
  - **Assumptions:** none contradicts 10I. A5 (a slow-phase sighting starts a new fast phase; slow scans go on after
    `connect_failed`) is what MC-MT5's "a returning tape is found within a minute" needs, and stays within M-MT4's
    bound.
  - **Notes:** N1–N5 in `backlog_tape/MT5_reekon_adapter.md` (a press lost in the same poll as a drop; no log lines
    in the check; a dev data folder with the development tape chosen asks for Bluetooth; "Reconnecting…" after
    Bluetooth on for a fresh choice; the mismatch skip lasts until the next choice).
