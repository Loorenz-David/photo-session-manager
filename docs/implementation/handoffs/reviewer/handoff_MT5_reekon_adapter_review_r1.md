---
plan: MT5_reekon_adapter
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-12
actor: opus
---
# Review — MT5_reekon_adapter, round 1

**Verdict: APPROVED_WITH_NOTES.** The REEKON T1M adapter is built as book 10I (MC-MT4, MC-MT5, MC-MT13, MC-MT14) and
the amended plan say. That covers the decoder and advert reader on SDK-derived fixtures, the reconnect policy (D42),
the connect sequence and runtime events on `ScriptedLink`, lazy Bluetooth, `bind_port` in `run()`, the Info.plist text
and the hardware check binary. All 32 rows are proven at their boundaries. The reviewer's checks are green, and no
test reaches btleplug. There is no blocking finding, and 5 notes are in
`docs/implementation/backlog_tape/MT5_reekon_adapter.md`. M-MT5 (the hardware check) is operational and is the owner's.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Gate
- The Tracker line read `IMPLEMENTED 2026-12-12 (claude-opus; …)`.
- Checkpoints `aeb1cab2` (U1), `d78e47d8` (U2), `2f85bc8e` (U1 rev), `065d6e9d` (U2 rev + U3) and `313eabb6`
  (closing) are all in `git log`.
- Intention RATIFIED. The gate passed.

## Verified correct
- **Perimeter.** `git diff --stat e1ee21f8 313eabb6` lists 30 paths, exactly the handoff's declared files:
  - U1–U3 Files;
  - the L18 additions `apps/desktop/src-tauri/src/mt_tests.rs` and `crates/testkit/Cargo.toml`;
  - the declared `Cargo.lock`;
  - the four guide files, the plan and the handoff.

  Declared deviations: `ReekonTape::started` / `with_no_request`, the sorted `pub mod fake_ble;`, the `test-fixtures`
  feature and `async-trait`. No extra or missing path. HEAD `2e52571f` adds only the review prompt, and the tree was
  clean.
- **Checks (reviewer, code tree `313eabb6`; one cargo command at a time).**

  | Command | Result |
  |---|---|
  | `cargo test -p psm-testkit --test suite -- tape::` | 125/125 |
  | `cargo test -p psm-integrations` | lib 191 incl. the 18 MT5 unit rows; `tape_check_bin` 2/2 |
  | `cargo test -p psm-desktop mt_tests` | 6/6 |
  | `cargo clippy --workspace --all-targets -- -D warnings` | green |
  | `cargo fmt --all -- --check` | green |
  | `npm run typecheck` | green |

  The implementer's full suite (4579/0) ran on `065d6e9d`. The closing commit changed only `adapter.rs` (engine lock →
  `tokio::sync::Mutex`), `psm_tape_check.rs` and `mt5_reekon.rs`. All three are covered by the runs above, and nothing
  outside this phase uses them, so the stamp stands. No full suite was re-run (flow §4A).
- **C1–C2 (decode).**
  - `decode` follows MC-MT13 exactly: header checks first, then opcode ≠ 13 → `Ignored` (14–24, 0, 99 and the legacy
    4), then `len < 34` or `data[0] ≠ 1` → `Malformed`.
  - Fields: uuid @1, i32 @8 widened to i64, item masks 1/2/4. Bit 8 is ignored, and so is everything after byte 34.
  - The four C2(c) strings were checked by hand against the L13 format. 1 203 500 = `2c 5d 12 00`, and the `-` field
    appears for the 7-byte case.
  - The fixtures are built in code from S12/S15/S26/S32 with the facts cited. `REQUEST_UNSYNCED` equals S24.
- **C3 (advert).**
  - `candidate_of` handles: company 0x0DF4, ≥ 9 bytes, type 2/3 → model words, id reversed as lowercase hex, and
    battery from service data 0x180F byte 0.
  - Keyboard mode is checked first: trailing NULs trimmed, then ` [HID]`, or 0x1812 together with a `REEKON` prefix.
    `Magic Keyboard` gives `None`.
  - `firmware_at_least` needs `V` and three integers, so `V1.10.0` > 1.5.0.
  - The UUID constants equal S7/S9/S21.
  - The battery filter is sound: S28 puts 0x180F in the advertising packet's service list, keyboard mode included.
- **C4 (policy).** The traces equal D42:
  - attempts at t+3, 4, 6, 10, 18 (the failure is reported at the attempt's start), then `connect_failed` at 18, and
    nothing at phase end;
  - `(at < end)` blocks a late attempt;
  - slow scans start at `fast_end + k×60 s`, each 10 s long;
  - `away` vs `not_found` follows `ever_seen`;
  - Reconnect at minute 7 starts a fast phase at once;
  - `keyboard_mode` is shown once and held to the phase end. An attempt ends it.
- **C5 (connect sequence, `ScriptedLink`).**
  - C5(a) asserts the whole call list: `start_scan([180F])`, `stop_scan` (L8), `connect`, `discover`, serial,
    firmware, protocol, `mtu`, `subscribe(Battery)`, `read(Battery)` (L7), `subscribe(Comm)`, `write 0500000000000000`.
    It also asserts the whole sink list `Connecting, Battery(82), SyncRequested`. The serial is scripted uppercase with
    a NUL (L12).
  - C5(b): each fault's call list ends `disconnect`, and a later advert causes no call (L10). A mismatch gives
    `disconnect` then `start_scan`, no status, and no second connect (L11).
  - C5(c) captures the real tracing output: `WARN … tape.mtu 23` and `tape.firmware Vx`, with the sequence complete.
  - C5(d) discriminates L9. Notifications are read only by `events()` after the sequence, so the scripted on-write
    item follows `SyncRequested` and is `stored`. Undoing that would make it live and write 121. The later press
    writing `91` proves the run was ready.
- **C6 (runtime events).**
  - C6(a): with the run on the production `MeasuringRuntime`, legacy then item gives width `121` and depth empty.
  - C6(b): `Reconnecting`, the only new call is `start_scan`, and the run snapshot is unchanged.
  - C6(c): `PoweredOff` → `bluetooth_off`. A `Disconnected` while off does nothing (L28). `PoweredOn` → `Reconnecting`
    + `start_scan`. A denied factory → `[bluetooth_denied]` only.
  - C6(d): exact `Battery(64)` and `Malformed` tail.
- **C7 (lazy Bluetooth and binding).**
  - C7(a): the factory is called 0 / 1 / 1 times. Scan(true) and a chosen tape are the only paths into
    `ensure_link`.
  - C7(b): `port_kind` gives Dev only for debug + `"1"`.
  - C7(c): exact plist pairs in order, with the existing two strings unchanged (L31).
  - C7(d): the real `bind_port(Reekon)` worker plus `startup(default)` gives 0 factory calls over 6 polls.
  - `run()` binds through `port_kind`/`bind_port`. A release build binds `ReekonTape` and never `DevTape` (the `cfg`
    was read).
- **C8 (hardware check).**
  - `--help` returns before any `ReekonTape` is made.
  - The C8(b) needles appear only in `tape_check_Info.plist` (grep over `crates/`), so the test fails when the plist is
    not embedded.
  - The `line`/`summary` strings and `parse_args` results are exact.
- **BtleplugLink against §7.4.**
  - The first state is reported via `adapter_state()` (L23), and `PermissionDenied` comes through `adapters()` (L24).
  - The peer id is `PeripheralId::to_string()` for adverts and disconnects alike.
  - The production worker sleeps inside its current-thread runtime, so btleplug's spawned forwarding task runs. This
    was a real defect in the draft, and the implementer fixed it.
  - Commands are queued outside the engine lock, so a 10 s connect never blocks a Tauri command.
- **Assumptions.** None contradicts 10I.
  - A5: a slow-phase sighting starts a new fast phase, and slow scans continue after `connect_failed`. This is what
    MC-MT5's "a returning tape is found within a minute" requires. It stays within M-MT4: at most 5 attempts per fast
    phase, and at most one 10 s scan per 60 s, because the new phase does not scan after its sighting.
  - A6–A10 are smallest-option choices. They are reported to the owner in the narrative.
- **Hard constraints.**
  - H7/H8: REEKON code lives only in `psm-integrations`, no core file changed, and `run()` stays thin.
  - H1: no platform write.
  - H5: published BLE protocol only.
  - No secrets.
  - No live services in tests: `btleplug_factory` / `ReekonTape::new` / `with_no_request` are referenced only by
    `run()` and the check binary, and the suite runs the binary with `--help` only.
- **Guide** (flow §7A): 02/03/04/05 updated for the adapter, the fixture rule, the btleplug/Info.plist coupling and the
  hardware check. 05's "otherwise the app binds `NoTape`" is corrected.

## Findings
None blocking (B1–B4). No orphan test: every MT5 test is named after its row and traces to it.

## Notes written to backlog
`docs/implementation/backlog_tape/MT5_reekon_adapter.md` is the track's note file (`master_plan_tape.md` §3 and the
plan name it, in place of `backlog.md`):
- **N1:** `BtleplugLink::events()` removes a peer's notification stream on `DeviceDisconnected` before draining
  notifications, so a press in the same 50 ms poll as a drop is lost. Fix only if P7 shows it.
- **N2:** the check binary installs no tracing subscriber, so `tape.connect step=… ok=false`, firmware warnings and
  link errors are invisible in the owner's check.
- **N3:** a dev data folder with "Development tape" chosen now creates the Bluetooth link at start and shows
  `not_found`. This is correct, and the narrative's step 6 warns about it.
- **N4:** `PoweredOn` after `PoweredOff` shows `Reconnecting…` even for a fresh choice (cosmetic).
- **N5:** the serial-mismatch skip lasts until the next choice or Reconnect, longer than L11's "rest of the phase"
  (Assumption 6). It only matters on a hardware anomaly.

## Lessons for the plans
- The reviewer prompt says notes go to `docs/implementation/backlog.md`, while the tape master plan §3 and this plan
  say `backlog_tape/<id>.md`. The track file was used. The prompt template should name the track's note file.
- The closing gate's full-suite stamp was taken before the clippy fixes. The handoff recorded the scoped re-runs
  honestly, and the changed files were this phase's own. When a gate step after the suite changes code, the handoff
  should state which tests cover the changed files, as this one did.

## Write perimeter (this session)
- `docs/implementation/plans/MT5_reekon_adapter.md`: the Tracker line and a Review log entry.
- `docs/implementation/backlog_tape/MT5_reekon_adapter.md` (new).
- `docs/implementation/narratives/MT5_reekon_adapter.md` (rewritten from the planning draft).
- This handoff.
- No production or test file was edited. No mutation probes were run (flow §4), and no Bluetooth was used. No
  archgraph exists in this repository. Commits: none (the runner commits).
