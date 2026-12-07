---
phase: CR18_smooth_updates
title: Installing a new version just works — quitting always ends within a few seconds (the camera helper ends with the app), leftovers of an earlier run are ended at start, the zip holds an installer that quits the running app, puts the new one in Applications and opens it, and every build is signed with one local signature so the keychain stops asking
difficulty: high
projection: no
depends_on: [CR17_shop_values_review_and_writer]
blocked_on: none
---
# CR18 — Installing a new version just works (changelog D29; book 11 "Updating to a new version", decisions 1–4)

**Tracker:** APPROVED (2026-12-01, opus) — re-review r2: APPROVED_WITH_NOTES. R1-B1 resolved as corrected (`release.sh` step 3 reads `codesign -dv --verbose=2`; both branches checked on real output); fix perimeter = `release.sh` + bookkeeping; suite `cr18_smooth_updates::` 19/19, clippy, fmt, typecheck green; no blocking item, triage empty; r1's 6 notes stay in `backlog_corrections/CR18_smooth_updates.md`.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
(U1) **quitting always finishes** (book 11 decision 1; §5 **QT1–QT5**): the app's quit runs its stops side by side and
waits for them at most 4 s; the process ends no later than 6 s after quit began, whatever is still running; a terminate
signal quits like ⌘Q; the quit is logged and the log is flushed.
(U2) **the helper ends with the app, leftovers at start** (decisions 1–2; §5 **HE1–HE2**, **LO1–LO3**): the camera helper
ends within 2 s of its input closing; a helper of an earlier run (any copy under our data folder) is ended before this
run starts its own; nothing else is ever touched.
(U3) **one installer step, one release command, one signature** (decisions 3–4; §5 **IN1–IN8**, **RS1–RS4**, **SG1–SG3**):
`Install Session Manager.command` beside the app in the zip; `tools/release/release.sh` does the whole release;
`tools/release/make_signing_identity.sh` makes the local signature once.
**Not here:** notarisation, a Developer ID, auto-update, a signed installer (book 11 "Not in the MVP"); any new UI in the
app; changing how `App::reopen` joins its threads (a settings save; the quit's bound covers it, §8 v10); the helper copy
being re-signed at every start (CR6 note; unchanged).

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 3 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR18·C<n>(<row>)`. Tests are named after their row (`cr18_c1a_<slug>`).
- **Open details:** read book 11 "Updating to a new version" and changelog D29 first, then `master_plan_corrections.md`
  §5 **QT, HE, LO, IN, RS, SG** (v10), §4.19, §6 (v10), §8 (v10); then the smallest option. Record each under
  **Assumptions**.
- §3's Perimeter rule applies.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR18_smooth_updates.md`.
- **Implementer: Claude** (the orchestrator launches with `PSM_IMPLEMENTER=claude`). The plan sets no `implementer:` key.
- **Never in the suite:** the keychain (no `security` call that reads or writes an item), real signing with an identity,
  `open` of an app, the camera, the phone, Capture One, Shopify, the network. Every process a test ends is one the test
  started, under a temporary folder.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Quitting always finishes (QT1–QT5) | 4 | 6 | yes (Rust integrations, infra logging, desktop exit hook; testkit; guide) |
| U2 | The helper ends with the app; leftovers ended at start (HE1–HE2, LO1–LO3) | 2 | 5 | yes (C++ helper, Rust infra/integrations camera; testkit fake; guide) |
| U3 | The installer, the release command, the local signature (IN, RS, SG) | 2 | 10 | no app code (new `tools/release/` scripts; suite tests; guide) |
| **Total** | | **8** | **21** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §3 (v10 delta), **§4.19, §5 QT, HE, LO, IN, RS, SG**, §6 (v10), §8 (v10), §9.
- Book `11_architecture_and_packaging.md` "Updating to a new version"; `14_measurement_ledger.md` **M39**; `10E` MC-31
  (one sidecar per app process); `01_objective_and_constraints.md` **H4** (an end at any point is safe); changelog D29.
- Guide: `02_architecture.md` §Camera runtime, sidecar protocol, FTP receiver; `05_working.md` §Release build.

## What planning found (verified in code)
- **What can hold up quit today.** The exit hook (`apps/desktop/src-tauri/src/lib.rs:3627–3636`, `RunEvent::Exit`) runs
  on the main thread, in order, with no overall bound: `server.stop()` then `handles()` then
  `camera_runtime.shutdown()`. Each can wait:
  1. `AppState::handles` takes the App's `RwLock` for reading (`state.rs:39–44`); a writer in `mutate` (`:45–51`, e.g. a
     settings save's `App::reopen`, `commands/camera.rs:120`) holds it while the old App's `shutdown` joins the camera,
     publish, render, storage and prepare threads **without a bound** (`crates/integrations/src/lib.rs:1459–1473`).
  2. `CameraRuntime::shutdown` (`camera/runtime.rs:1396–1418`) takes the `supervisor` mutex, which the camera's tick
     thread holds while it refreshes the helper copy (`:740` → `support/sony.rs` `refresh_sidecar_copy`, `:234–265`,
     which runs `codesign` with no timeout, `:39–56`), and across `quit_and_wait` + a new spawn in
     `restart_if_not_usb` (`:975–1000`) and `restart_for_document` (`:591–620`).
  3. `receiver.stop()` joins the FTP thread (`crates/infra/src/ftp/server.rs:109–116`), whose tokio runtime is dropped
     **without `shutdown_timeout`** (`:37–88`): dropping it waits for every blocking task (the upload hash,
     `ftp/session.rs:83`) and for a task blocked inside the sink.
  4. `Supervisor::quit_and_wait` (`camera/sidecar/supervisor.rs:157–184`) waits `quit_grace` (3 s,
     `sidecar/mod.rs:16–21`), then `kill` + `wait()` with no bound.
  5. The phone server's `stop` (`phone/server.rs:320–325`) takes its state lock, which `restart` holds across `listen`'s
     5 s `recv_timeout` (`:271–291`, `:478–479`); its runtime then gets 300 ms (`:475`).
  The bounded parts alone add up to more than "a few seconds" (3 s + 5.3 s), and 1–3 have no bound. A hung exit keeps
  the old process alive with the same bundle id; that is what the book records ("macOS kept the stuck old copy and the
  new one could not start beside it").
- **No quit line, and the last lines are lost.** No code logs a quit (`grep` "app.quit": none). The log's
  `WorkerGuard` is a local of `run()` (`lib.rs:3490–3491`, `open_logged` `:3464–3476`); `tauri::App::run` does not
  return on macOS, so the guard is never dropped and the non-blocking writer's last buffered lines are never flushed
  (`crates/infra/src/logging.rs:107–114`). "No exit line" in the work Mac's log therefore proves nothing either way; QT3
  makes it prove something.
- **The helper and its parent.** The helper reads stdin on its own thread and queues `quit` at end of file
  (`native/camera-sidecar/src/main.cpp:155–163`), but acts on it only after the current `tm.step()` returns (`:574`;
  discovery and connection run through the SDK, seconds each), then stops USB monitoring, live view and releases the SDK
  (`:647–648`, `:691`) with no bound. SIGTERM only sets a flag read at the loop's top (`:37–38`, `:562`). A force-quit
  app therefore leaves a helper that may keep the camera's one connection.
- **Leftovers.** The helper the app starts is always the copy `<data>/camera/sony/<version>/camera-sidecar`
  (`camera/support/mod.rs:44–74`), started by its full path (`supervisor.rs:54–60`, `Command::new(&spec.program)`, so the
  process's first argument is that path). `<data>` is `~/Library/Application Support/com.loorenz.sessionmanager` unless
  `PSM_DATA_DIR` is set (`crates/infra/src/paths.rs:22–27`). `refresh_sidecar_copy` renames a new copy over the old file
  (`sony.rs:260`), so a running older helper keeps its path in its arguments. The frame socket's stale file is already
  removed at bind (`camera/sidecar/frames.rs:90–91`); nothing else of an earlier run blocks a start. `psm_infra::processes`
  is read-only by design ("nothing here can signal or stop a process (M39)", `processes.rs:1–2`): the ender is a separate
  module.
- **Signing and the keychain.** `tauri.conf.json` signs ad hoc (`"signingIdentity": "-"`, hardened runtime on by default,
  `@tauri-apps/cli` 2.12.4 `config.schema.json:3821–3825`). The keychain store uses `security-framework` generic
  passwords (`crates/infra/src/keychain.rs`), whose access list names the app by its designated requirement: for an ad hoc
  signature that is the code hash (`cdhash`), new with every build — hence "asks again for every saved key". A
  certificate signature's requirement is `identifier "com.loorenz.sessionmanager" and certificate leaf = H"<cert hash>"`,
  the same for every build signed by that certificate. The first build so signed is still unknown to the stored items'
  lists: one last prompt per item, "Always Allow" adds it. The helper never touches the keychain (it gets the camera
  credentials from the app on stdin, `cmd=credentials`, `runtime.rs:869–873`), so its ad hoc re-signing (`sony.rs:39–56`,
  needed for Sony's dylibs) does not matter for the keychain; for Local Network access macOS attributes the helper to the
  app that started it, so the app's stable signature is what counts there too (expected; the try-out confirms).
- **Tauri's identity override.** `npm run tauri -- build` takes `-c/--config <JSON>` merged over `tauri.conf.json`
  ("a particular value overwrites previous values", `npx tauri build --help`); RS2 passes
  `{"bundle":{"macOS":{"signingIdentity":"<name>"}}}` that way and checks the result with `codesign -dv` (RS3), so the
  repo keeps `"-"` as its fallback.
- **This Mac (the build Mac).** macOS 26.5.2; `/usr/bin/openssl` is LibreSSL 3.3.6 (its PKCS#12 files import with
  `security import`); `security find-identity -v -p codesigning` → "0 valid identities found"; `lsappinfo info -only pid
  -app com.apple.finder` → `"pid"=690`, and for an unknown bundle id prints nothing (exit 0). The app's executable is
  `Contents/MacOS/psm-desktop` (`processes.rs` test fixture `a20_pid_of_capture_one_from_a_listing`).
- **Fixtures by type.** The fake helper `crates/testkit/src/bin/fake_sidecar.rs` (behaviour `ignore_quit` ignores both
  `quit` and the end of stdin, `:32`, `:63`, `:339–343`; it gains `ignore_term`, LO's fixture); `TestApp::
  with_camera_behaviour` (`test_app.rs:520–590`, the helper path is a per-test link to one shared fake);
  `SidecarTimings` (`set_sidecar_timings`, P70 seam); `psm_testkit::isolation::in_own_process` (`isolation.rs:16`, a
  test body in its own process, used for the real process end and the signal); `/bin/sleep` and `/bin/zsh` started with
  `CommandExt::arg0(<path>)` as fake processes whose argument line begins with a chosen path.

## Shared for all units
- **Suite:** `crates/testkit/tests/suite/cr18_smooth_updates.rs` (all Rust rows) with one `mod` line in `main.rs`.
- **Helper tests:** `native/camera-sidecar/tests/test_eof_guard.cpp` (C5(a)) and a CMake test on the built program
  (C5(b)), both run by `tools/sidecar/build.sh --stub --test`.
- **Core mechanisms (unit tests allowed):** `quit::run` (QT2), `leftovers::pick` (LO1's match on a listing), the helper's
  EOF guard (HE1).
- **Zombies.** A process the test started and that has ended stays a zombie until the test reaps it, and a zombie still
  answers `kill(pid, 0)`. Every test that lets our code end a process it started waits on that child in a thread, so the
  ending code sees what production sees (a leftover of an earlier run is never our child).

## Unit 1 — Quitting always finishes (book 11 decision 1; QT1–QT5)

**Unit id:** `CR18·U1` · **Rows:** CR18·C1–C4 · **Changes app files:** yes

### Goal
The quit starts a hard deadline first, then runs the phone stop and the camera stop side by side and waits for them at
most `QUIT_CLEAN_MS`; it logs one line and flushes the log; the process ends by `QUIT_HARD_MS` whatever runs. A terminate
signal goes through the same quit.

### Read first
- `apps/desktop/src-tauri/src/{lib.rs (run, setup, the exit hook), state.rs, commands/phone.rs (server)}`.
- `crates/integrations/src/camera/runtime.rs` (`shutdown`), `phone/server.rs` (`stop`); `crates/infra/src/logging.rs`.
- Tests `p42_camera_runtime.rs` (`c2b_shutdown_kills_ignoring_child_after_grace`), `p53_camera_upload_and_log.rs`
  (`in_own_process` with a log writer, `:235–273`).

### Files
- **New:** `crates/integrations/src/quit.rs` (+ `mod` line): `QuitBounds`, `QuitStep`, `QuitReport`, `run`, `app_steps`,
  `end_process`, `on_terminate` (§4.19); `crates/testkit/tests/suite/cr18_smooth_updates.rs` and its `mod` line.
- **Edited:** `apps/desktop/src-tauri/src/lib.rs` (the exit hook = QT3; `on_terminate` in `setup`, QT4; the log guard
  handed to `psm_infra::logging`), `crates/infra/src/logging.rs` (`flush`, QT3).
- **Earlier tests expected to change in behaviour:** none (planning found no test of the exit hook or of the guard's
  owner; `open_logged`'s callers are construction-only if its signature changes).

Guide: `02_architecture.md` (process lifetime: the quit and its bounds); `04_change_impact.md` (a new long-running
component → a quit step; the bounds); `05_working.md` (`app.quit`, `app.quit forced`).

### Ordered tasks
1. **QT2** `quit::run` (the hard deadline first, the steps side by side, the clean wait, the report, the line).
2. **QT3** `logging::flush`; `end_process` (flush, then `libc::_exit(0)`); `app_steps`; the exit hook.
3. **QT4** `on_terminate`; the desktop's `setup` passes `app_handle.exit(0)`.
4. Tests; guide.

### Criteria (4 criteria, 6 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR18·C1(a) | `quit::run` (suite) | two steps that each finish in 50 ms; bounds clean 1 s, hard 30 s; `end_process` records its calls | the report is `clean: true`, `left` empty, `elapsed_ms` < 1000; both steps ran (each sets a flag) | QT2, book 11 decision 1 ("the app quits within a few seconds") |
| CR18·C1(b) | a step that blocks | steps "stuck" (a loop sleeping 30 s, like a retry wait) and "fast" (finishes in 50 ms); bounds clean 500 ms, hard 30 s | `run` returns between 500 and 800 ms after the call; report `clean: false`, `left == ["stuck"]`; "fast" ran | QT2 ("whatever the camera, the phone server or Capture One are doing"), QT5 |
| CR18·C2(a) | the process ends (`in_own_process`; the child uses `psm_infra::logging::init` on a temporary data folder) | the child calls `run` with one never-ending step, bounds clean 200 ms, hard 1 s, `quit::end_process`, then parks forever | the child process ends with status 0 within 1 s + 3 s (process start) of its start; its log file `logs/psm.<date>.log` holds the line `app.quit forced after_ms=` (written and flushed before the end) | QT1, QT3 |
| CR18·C3(a) | the app's steps on the real runtime (suite) | `TestApp::with_camera_behaviour({"ignore_quit": true})` (the helper ignores `quit` and the end of stdin), its helper started, `quit_grace` 500 ms; a phone server started on port 0 over the app's handles; `run(app_steps(…), clean 2 s, hard 30 s, recorder)` | report `clean: true`, `left` empty; the helper's pid is no longer alive; a TCP connect to the phone server's port is refused | QT3, decision 1 ("the camera helper ends with the app"), M39 |
| CR18·C3(b) | a helper still running at the bound (`in_own_process` with a log writer) | the same with `quit_grace` 10 s and clean 1 s | `run` returns within 1.5 s; report `clean: false`, `left == ["camera"]`; the log holds `app.quit clean=false ms=<n> left=camera` | QT2, QT5 |
| CR18·C4(a) | a terminate signal (`in_own_process`) | the child calls `quit::on_terminate(f)` with `f` = write a marker file, then exit 0; then raises SIGTERM to itself and sleeps 5 s, then panics | the child ends with status 0 (not by the signal) and the marker file exists | QT4 |

### Delegated choices
- How `logging::init` hands its guard to `logging::flush` (a process-wide slot, or the desktop passes it) as long as
  `end_process` and the exit hook can flush without the desktop's `run()` frame.
- Thread names; whether a step's panic is logged.

### Notes
- Nothing runs in the exit hook before `run` starts the hard deadline: resolving the App's handles (`AppState::handles`,
  a lock that a settings save can hold) happens inside the "camera" step.
- A step left running keeps running until the process ends; the helper then sees the end of its stdin (HE1).
- `libc::_exit`, not `std::process::exit`: exit handlers of linked libraries may block while other threads hold locks.

### Unit test commands
- `cargo test -p psm-testkit --test suite -- cr18_smooth_updates:: p42_camera_runtime::`
- `cargo clippy -p psm-infra -p psm-integrations -p psm-testkit -p psm-desktop --all-targets -- -D warnings`

## Unit 2 — The helper ends with the app; leftovers at start (decisions 1–2; HE1–HE2, LO1–LO3)

**Unit id:** `CR18·U2` · **Rows:** CR18·C5–C6 · **Changes app files:** yes

### Goal
The helper ends within `HELPER_EOF_EXIT_MS` of its stdin closing, even when the SDK is busy; `version` names its build.
Before a camera runtime starts its first helper, it ends every helper of an earlier run under our data folder, and
nothing else.

### Read first
- `native/camera-sidecar/src/main.cpp` (`StdinQueue`, `cmd_auto`'s first line and loop, `cmd_version`),
  `native/camera-sidecar/CMakeLists.txt` (tests), `tools/sidecar/build.sh`.
- `crates/integrations/src/camera/{runtime.rs (spawn_helper, the first spawn), support/mod.rs}`,
  `crates/infra/src/processes.rs` (the read-only listing, its parser tests).
- `crates/testkit/src/{bin/fake_sidecar.rs, test_app.rs (with_camera_behaviour)}`; `p42_camera_runtime.rs`.

### Files
- **New:** `native/camera-sidecar/include/crlab/eof_guard.hpp`, `native/camera-sidecar/src/eof_guard.cpp`,
  `native/camera-sidecar/tests/test_eof_guard.cpp`; `crates/infra/src/process_end.rs` (TERM then KILL, the argument
  listing) + `mod`; `crates/integrations/src/camera/leftovers.rs` (`pick`, `end_leftovers`, LO) + `mod`.
- **Edited:** `main.cpp` (the reader → the guard, HE1; `build` in `crlab.version`, HE2), `CMakeLists.txt` (the guard in
  the program and the test program; the `version_build` test), `runtime.rs` (LO1 once before the first spawn),
  `fake_sidecar.rs` (`ignore_term`), `cr18_smooth_updates.rs` (C6).
- **Earlier tests expected to change in behaviour:** none (`support::sony::version` reads only `sdk_version` and
  `sdk_compiled_in`; the fake's own `version` output is unchanged).

Guide: `02_architecture.md` §Camera runtime (the helper's end; leftovers at start); `03_rules_and_principles.md` §Camera
hard rules (M39 read with D29: our own helper of an earlier run is ended, nothing else ever); `04_change_impact.md`
§Camera sidecar and support (the helper's path ↔ LO1's match and IN4's); `05_working.md` (`camera.leftover`).

### Ordered tasks
1. **HE1** the guard (reader thread: lines in order, `quit` at the end, the process ended after the bound); `main.cpp`
   reads the credentials line and every later line through the same reader (never `std::cin` and a raw fd mixed: `cin`
   may already hold later lines in its buffer). **HE2** `build`.
2. **LO1–LO3** `pick` over `ps -axww -o pid=,ppid=,args=`; `end_leftovers`; called once per runtime before the first
   `spawn_helper`.
3. Tests; guide.

### Criteria (2 criteria, 5 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR18·C5(a) | the EOF guard (ctest `test_eof_guard.cpp`) | a pipe; the guard started on its read end with `exit_after_ms` 100 and a recording `end_process`; "capture id=1" and "status" written; the write end held open 300 ms, then closed | the queue receives "capture id=1", "status", "quit" in that order; `end_process` is not called while the pipe is open, and is called once, 100–350 ms after the close | HE1, decision 1 ("the camera helper ends with the app") |
| CR18·C5(b) | the built program (CMake test `version_build`) | `camera-sidecar version` of the stub build | its `crlab.version` line holds `"build":"<CRLAB_BUILD_ID>"` (the value the build configured) | HE2, RS3 |
| CR18·C6(a) | leftovers at start (suite) | `TestApp::with_camera_behaviour({})` (no helper started yet); the test starts the fake twice, from `<data>/camera/sony/test/camera-sidecar` and from a link `<data>/camera/sony/.old-1/camera-sidecar`, each with stdin held open, reaped in a thread; then the step that starts the app's helper | both earlier processes are no longer alive and the app's helper is alive; two lines `camera.leftover ended pid=<pid> signal=term` | LO1, LO2, decision 2 ("a camera helper or other leftover of an earlier run is ended before anything waits on it") |
| CR18·C6(b) | a leftover that ignores the ask | the same with behaviour `{"ignore_term": true}` and one leftover | it is no longer alive within 3 s of the start step; one line `camera.leftover ended pid=<pid> signal=kill` | LO2 |
| CR18·C6(c) | never another process | before the start step: the fake started from `<sibling>/camera/sony/test/camera-sidecar` where `<sibling>` is `<data>` + "-other" (a folder whose name begins with the data folder's name), and `/bin/sleep 30` started with `arg0` = `<data>/camera/sony/test/camera-sidecar-tool` | both are still alive after the app's helper started; no `camera.leftover` line names them | LO3, M39 ("no other process is ever killed") |

### Delegated choices
- Whether `pick` reads `ps` or `KERN_PROCARGS2` directly, as long as it matches the process's first argument as LO1 says.
- The guard's interface (an `std::istream` or a file descriptor), as long as task 1's one-reader rule holds and C5(a)'s
  fixture is a real pipe.

### Notes
- The match is on the path the process was started by (its first argument), never on a name alone and never on the
  link's target: the suite's fakes are links to one shared program.
- `end_leftovers` runs once per `CameraRuntime`, inside the first spawn's path (the camera tick thread), not at window
  start; with no leftover it costs one listing (~20 ms) and logs nothing.

### Unit test commands
- `tools/sidecar/build.sh --stub --test`
- `cargo test -p psm-testkit --test suite -- cr18_smooth_updates:: p42_camera_runtime::`
- `cargo test -p psm-integrations --lib camera::leftovers::`
- `cargo clippy -p psm-infra -p psm-integrations -p psm-testkit --all-targets -- -D warnings`

## Unit 3 — The installer, the release command, the local signature (decisions 3–4; IN, RS, SG)

**Unit id:** `CR18·U3` · **Rows:** CR18·C7–C8 · **Changes app files:** no (scripts under `tools/release/`, suite tests)

### Goal
`tools/release/install_session_manager.command` (packed as `Install Session Manager.command`) installs the app beside it
by IN1–IN8; `tools/release/release.sh` builds, checks and packs a release in one command (RS1–RS4), signing with the
local identity when this Mac has it; `tools/release/make_signing_identity.sh` makes that identity once (SG1–SG3, a manual
step).

### Read first
- `master_plan_corrections.md` §5 IN, RS, SG and §6 (v10) texts.
- `tools/sidecar/build.sh` (style: `set -euo pipefail`, plain errors, the build id); `apps/desktop/src-tauri/tauri.conf.json`;
  guide `05_working.md` §Release build.

### Files
- **New:** `tools/release/install_session_manager.command` (zsh, mode 755), `tools/release/release.sh` (bash, 755),
  `tools/release/make_signing_identity.sh` (bash, 755); C7, C8 in `cr18_smooth_updates.rs`.
- **Edited:** none outside the guide.

Guide: `05_working.md` §Release build (rewritten around `release.sh`; the one-time identity; the installer and
Gatekeeper's first-open step); `04_change_impact.md` (signing ↔ keychain, Local Network and Automation prompts; the app's
name, executable and bundle id ↔ the installer; the helper's path ↔ IN4); `02_architecture.md` (the release artefacts).

### Ordered tasks
1. **IN1–IN8** the installer with its overrides (§4.19). 2. **RS1–RS4** `release.sh` (`--dry-run`, `--package`).
3. **SG1–SG3** `make_signing_identity.sh` (prints by default; `--run` acts). 4. Tests; guide.

### Criteria (2 criteria, 10 rows)
Fixture for C7: a temporary root with `Applications/` (`PSM_INSTALL_APPS_DIR`), a data folder (`PSM_INSTALL_DATA_DIR`), a
unique bundle id `com.example.psm-test-<uuid>` (`PSM_INSTALL_BUNDLE_ID`), `PSM_INSTALL_OPEN_CMD` = a script appending its
argument to `opened.txt`, `PSM_INSTALL_QUIT_WAIT_S` = 1; a fake app = `Session Manager.app/Contents/Info.plist`
(`CFBundleIdentifier` = that id, `CFBundleShortVersionString` "old" or "new") + `Contents/MacOS/psm-desktop`; the new one
in a folder beside a copy of the installer, carrying `com.apple.quarantine` (`xattr -w`) on the bundle and its
executable; the installer run with `zsh <copy>`; every fake process reaped in a thread.

| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR18·C7(a) | the installer, nothing running | old app in `Applications/`; no process | exit 0; `Applications/Session Manager.app` is the new one (version "new"); no `.Session Manager.app.*` left in `Applications/`; neither the bundle nor its executable has `com.apple.quarantine`; `opened.txt` = one line, the installed path; the output holds §6 v10's "The new version is in Applications." and "Opening Session Manager." | IN5, IN6, IN7, decision 3 ("puts the new app in Applications in place of the old one, and opens it") |
| CR18·C7(b) | an app that quits when asked | a fake app process: `/bin/zsh` with `arg0` = `<Applications>/Session Manager.app/Contents/MacOS/psm-desktop`, `-c` a loop whose TERM trap writes `asked.txt` and exits 0 | exit 0; `asked.txt` exists; the process is gone; installed as (a); the output holds "Session Manager is open; asking it to quit…" and "Session Manager quit." | IN3 ("it asks first") |
| CR18·C7(c) | an app that does not quit | the same process with TERM ignored (`trap "" TERM`) | exit 0 within 1 s + 5 s; the process is gone; installed as (a); the output holds "Session Manager did not quit in time (1 s), so it was ended." | IN3 ("and ends it if it does not quit") |
| CR18·C7(d) | the old one stays until the new one is in place | the new app holds an unreadable file (`chmod 000`), so the copy fails; a fake app process running as (b) | exit ≠ 0; `Applications/Session Manager.app` is the old one, its files byte-identical; nothing else in `Applications/`; the running process was not asked (no `asked.txt`) and is alive; the output ends with "Nothing was changed." | IN5 (copy beside first, swap after), IN8 |
| CR18·C7(e) | not our app | the new app's `CFBundleIdentifier` = `com.example.other` | exit ≠ 0; `Applications/` unchanged; the output holds "The app next to this installer is not Session Manager. Nothing was changed." | IN1 |
| CR18·C7(f) | our helper ended, nothing else | as (a), plus `/bin/sleep 30` with `arg0` = `<data>/camera/sony/test/camera-sidecar` (ours), `/bin/sleep 30` with `arg0` = `<data>-other/camera/sony/test/camera-sidecar`, and `/bin/sleep 30` with `arg0` = `<root>/Other Apps/Session Manager.app/Contents/MacOS/psm-desktop` | exit 0; ours is gone; the other two are alive; the output holds "Ended a camera helper left from an earlier run." | IN4, M39 |
| CR18·C8(a) | `release.sh --dry-run` | `--sdk <tmp folder> --out <tmp>/out.zip --dry-run`, `PSM_SIGNING_IDENTITY` = `psm-test-absent-<uuid>` | exit 0; the output's lines starting `step ` are exactly `step 1/5` … `step 5/5` in order; step 1 holds `tools/sidecar/build.sh --sdk <tmp folder>` (absolute); step 5 holds `<tmp>/out.zip`; `<tmp>/out.zip` does not exist | RS1, RS4 |
| CR18·C8(b) | a missing SDK | `--sdk <tmp>/missing --dry-run` | exit ≠ 0; the output holds "SDK folder not found: <tmp>/missing"; nothing written to `--out` | RS1 |
| CR18·C8(c) | no local identity | (a)'s run | the output holds a line starting "Warning: no local signing identity" and step 2 holds "signing: ad hoc" | RS2, SG3, decision 4 |
| CR18·C8(d) | `release.sh --package` | `--package <fake new app> --out <tmp>/p.zip` | exit 0; `zipinfo -1 <tmp>/p.zip`'s top-level entries are exactly `Session Manager.app/` and `Install Session Manager.command`; unpacked with `ditto -x -k`, the command is executable and byte-identical to `tools/release/install_session_manager.command` | RS4, decision 3 ("the zip holds the app and an 'Install Session Manager' step") |

### Delegated choices
- How the scripts list processes (`ps -axww -o pid=,args=` with a prefix test, or `pgrep` with an escaped pattern) as
  long as IN2/IN4's match is the start of the argument line.
- Where `--package` reads the installer from (the repo file), and the zip tool (`ditto -c -k`), as long as C8(d) holds.

### Notes
- The installer never writes under the data folder; it only reads the process list there (IN4).
- Gatekeeper: a `.command` unpacked from a zip that macOS marked as downloaded asks once before it runs (macOS 15 and
  later: System Settings → Privacy & Security → "Open Anyway"; earlier: right-click → Open). The installer then clears
  the mark on the new app, so the app itself opens without asking. A zip copied by USB stick or a network folder carries
  no mark. The try-out says which happened.

### Unit test commands
- `cargo test -p psm-testkit --test suite -- cr18_smooth_updates::`
- `zsh -n tools/release/install_session_manager.command` · `bash -n tools/release/release.sh` ·
  `bash -n tools/release/make_signing_identity.sh`

## Guide files (flow §7A)
- `02_architecture.md`: process lifetime (the app's quit: bounds, steps, forced end; the helper's end; leftovers at start);
  the release artefacts (`tools/release/`).
- `03_rules_and_principles.md` §Camera hard rules: M39 read with D29 (our own helper of an earlier run is ended; never any
  other process; the installer ends only Session Manager and our helper).
- `04_change_impact.md`: signing ↔ the keychain's saved keys, Local Network and the Capture One Automation prompt (a new
  certificate or ad hoc build asks again); the helper's path or file name ↔ LO1 and IN4; the app's name, executable or
  bundle id ↔ the installer; a new long-running component ↔ a quit step.
- `05_working.md`: the release recipe = `tools/release/release.sh --sdk <root>` (the one-time
  `make_signing_identity.sh --run`; the installer; Gatekeeper's first open); log lines `app.quit`, `app.quit forced`,
  `camera.leftover`.
- No `docs/process/` release file exists; none is created.

## Closing gate (once, after the last unit)
Run one command at a time:
1. `cd apps/desktop && npm run build` (first)
2. `cargo test --workspace`
3. `cargo clippy --workspace --all-targets -- -D warnings`
4. `cargo fmt --all -- --check`
5. `tools/sidecar/build.sh --stub --test`
6. `cd apps/desktop && npm run typecheck`
7. `npm test`

## Review mode
The reviewer reads the units in order and runs each command below once:
- `cargo test -p psm-testkit --test suite -- cr18_smooth_updates:: p42_camera_runtime::`
- `tools/sidecar/build.sh --stub --test`
- `cargo test -p psm-integrations --lib camera::leftovers::`

Only B1–B4 block. Also check, by reading:
- **QT:** nothing in the exit hook runs before the hard deadline starts; the TERM handler does no work inside the signal
  handler; the forced end flushes the log first.
- **LO / IN4 / M39:** every signal our code or the installer sends goes to a process picked by the start of its argument
  line under `<data>/camera/sony/` or `<Applications>/Session Manager.app/Contents/MacOS/` (or the bundle id's pid);
  never by a name alone; never Capture One.
- **IN:** the old app is moved only after the new copy is complete; the data folder is never written.
- **RS / SG:** no personal name, path or secret in the committed scripts; the identity's name comes from
  `PSM_SIGNING_IDENTITY` or the generic default.
- **Tests.** No test reads or writes a keychain item, signs with an identity, runs `open`, or ends a process it did not
  start.

Notes go to `docs/implementation/backlog_corrections/CR18_smooth_updates.md`.

## Manual try-out (the narrative is built from this; D29)
On the build Mac, then the work Mac.
1. **The signature, once (build Mac).** Run `tools/release/make_signing_identity.sh` and read what it will do; then run it
   with `--run` (in the orchestrator's session as `! tools/release/make_signing_identity.sh --run`). macOS asks for your
   password up to two times (trust for code signing; codesign's use of the key: choose "Always Allow"). It ends with
   "Signing identity ready: Session Manager Local Signing".
2. **The release (orchestrator).** `tools/release/release.sh --sdk <Sony SDK folder>`: it ends with "Release ready: …
   signed by Session Manager Local Signing" (not "ad hoc").
3. **Quit with the camera searching (work Mac, the version you have now).** Open Session Manager with the camera off, so
   it keeps searching; quit with ⌘Q: the window closes and the app is gone from the Dock within a few seconds.
4. **Install with the old version running.** Copy the zip to the work Mac, unpack it, open "Install Session Manager". If
   macOS says it cannot verify it, open System Settings → Privacy & Security → "Open Anyway" (once). The installer says
   Session Manager was asked to quit, that the new version is in Applications, and opens it. The new version opens
   without bouncing and without a restart.
5. **The keychain, one last time.** This first signed version may ask once per saved key: choose "Always Allow" each
   time.
6. **The next version.** Install the following release the same way: it opens with no keychain question (and no Local
   Network question).
7. **Moving by hand still works.** Quit the app, drag the app from the zip's folder into Applications, replace, open.

## Review log

### 2026-12-01 — implement r1 (claude-opus; launched with `PSM_IMPLEMENTER=claude`)
**Built.** U1 (`a4b5d4b0`): `psm_integrations::quit` (`QUIT_CLEAN_MS` 4000, `QUIT_HARD_MS` 6000, `QuitBounds`, `QuitStep`,
`QuitReport`, `run` = detached hard deadline first, steps on their own threads, wait ≤ clean, `app.quit clean= ms= left=`;
`app_steps` = `"phone"` + `"camera"` (handles resolved inside the step); `end_process` = `logging::flush` + `libc::_exit(0)`;
`on_terminate` = SIGTERM self-pipe, a thread calls `f`); `psm_infra::logging::flush` with the guard in a process-wide slot
(`init` returns a `LogGuard` that flushes on drop); the desktop's exit hook = `quit::run(app_steps(…), default,
end_process)` then `flush`; `setup` installs `on_terminate(move || app_handle.exit(0))`. U2 (`513aedaf`): the helper's
`StdinGuard` (`eof_guard.hpp/.cpp`, `kHelperEofExitMs` 2000; the one reader of stdin, credentials line included; `session`
uses it too) and `"build"` in `crlab.version`; CMake tests `eof_guard`, `version_build`; `psm_infra::process_end::{listing,
end, Ended}`; `camera::leftovers::{pick, end_leftovers}` run once per runtime (`std::sync::Once`) just before the first
`Supervisor::new` in `spawn_helper`; the fake's `ignore_term`. U3 (`96c85283`): `tools/release/{install_session_manager.command,
release.sh, make_signing_identity.sh}` (755). Guide: `02` (quit and process lifetime, the helper's end, leftovers, release
artefacts), `03` (M39 read with D29), `04` (quit, helper path ↔ LO1/IN4, stdin reader, signing ↔ keychain, app name/bundle
id ↔ installer, zip layout), `05` (`app.quit`, `camera.leftover` lines; §Release build rewritten around `release.sh`).
**Assumptions** (each in the handoff): the log guard slot and `LogGuard`; thread names, a step's panic logged, target
`psm::app`, an extra `app.quit terminate signal` line; the self-pipe handler; `app_steps` without a phone server has only
"camera"; HE1 reads the raw fd (a last unterminated line is queued); LO1 runs at the first real spawn, a failed listing
logs `camera.leftover not_checked` and the start goes on, `end` never signals pid 0 / > `i32::MAX`; installer details
(PlistBuddy, one helper line per helper, `<reason>` = last line of the tool's error, one-program open command); the zip
via `ditto -c -k --norsrc --noextattr --noacl` through a partial file; "signed by ad hoc" read literally; the PKCS#12
throwaway password on `security import -P` for one command.
**Deviations.** (1) Construction: `libc` in `psm-integrations` (+ `Cargo.lock`), `mod` lines, `open_logged`'s return type.
(2) **`p42_camera_runtime::c1c_restart_reaps_old_child` changed behaviour** (the plan said none): `kill_and_restart` opens a
second runtime on the same data folder whose first spawn (at App open) now ends the first runtime's still-running helper
(LO1, D29 decision 2); its "last line `quit`, exit 0" assertions were replaced by "two helpers, the new one alive" (the old
one gone, as before). (3) C6's fixture: the TestApp starts its helper when the App opens (`bind`), not at a first tick, so
the C6 tests shut that helper down, start the leftovers, and use `kill_and_restart` as the start step; inputs and outcomes
as the rows say. (4) `p45` c2a's ctest count 2 → 4 (the two new CMake tests). (5) C2(a)/C4(a) launch their own child
(`in_own_process` requires "1 passed", which a child that exits by `_exit`/`exit` never prints).
**Lesson for plans.** The suite has two runtimes on one data folder wherever a camera test restarts the app; a rule that
acts on "a helper of an earlier run" meets them. All other restarting camera stems passed unchanged.
**Stamp.** closing gate once on the U3 tree: npm build ok; `cargo test --workspace` 3202 passed / 0 failed; clippy and fmt clean; stub ctest 4/4; typecheck ok; `npm test` 1546/1547 (the known intermittent `p33_split_grid` C4(d), passed alone 7/7).

### 2026-12-01 — review r1 (opus): CHANGES_REQUESTED
**Verified correct.** Perimeter: `git show --stat` of `a4b5d4b0`, `513aedaf`, `96c85283` and the close commit equals the
handoff's declared files, deviations included; nothing extra or missing. Review mode, once each: suite
`cr18_smooth_updates:: p42_camera_runtime::` 31/31; `tools/sidecar/build.sh --stub --test` 4/4 (`eof_guard`,
`version_build` with `"build":"<id>"`); `camera::leftovers::` 2/2. The implementer's closing-gate stamp stands. QT: nothing
in the exit hook runs before `quit::run` starts its deadline (`handle.clone()` and the phone server's `OnceLock` read take
no lock; the App's handles resolve inside "camera"); the TERM handler only `write`s one byte; `end_process` flushes before
`_exit`. LO/IN4/M39: every signal goes to a pid picked by the start of its argument line under `<data>/camera/sony/<one
segment>/camera-sidecar` or `<Applications>/Session Manager.app/Contents/MacOS/` (or the bundle id's pid); the camera
runtime survives `App::reopen`, so production never meets two runtimes on one data folder (p42 c1c's change is a test of
"the next run", correct by D29 decision 2). IN: the old app moves only after the copy is complete; the data folder is
only listed. RS/SG: no personal name, path or secret. Every one of the 21 rows has a test at its boundary that fails on a
wrong outcome. H1–H8 hold. No assumption contradicts the book.
**Finding R1-B1 (B1, route production).** `tools/release/release.sh:144` reads `codesign -dv "$app"` and greps
`Authority=<identity>`; `codesign -dv` prints no `Authority=` line (checked on this Mac: `-dv` on a Developer ID app → 0
`Authority` lines; `-d --verbose=2` → 3). With the identity made (try-out step 1), every real release stops at step 3 with
"The app is not signed by …" and writes no zip: book 11 decision 4 / RS2–RS4 cannot be reached. Correction: read the
details with `codesign -dv --verbose=2 "$app"` (the guide `04` already names that command); the ad hoc branch
(`Signature=adhoc`, present at `-dv`) is unchanged. Fix may touch: `tools/release/release.sh` only.
**Notes** (6, `backlog_corrections/CR18_smooth_updates.md`): RS3's contract text names `codesign -dv` (the root of R1-B1);
the deadline's `app.quit forced` line is lost after a clean quit's flush; the dry-run tests call `security find-identity`;
three plan facts the implementer corrected (helper started at App open, p42 c1c, `in_own_process` with `_exit`); the
installer's "could not be ended" stop says "Nothing was changed." after signalling; tracker actor `codex`.

### 2026-12-01 — fix r2 (claude-opus): R1-B1
**R1-B1 → fixed.** `tools/release/release.sh:144` now reads `details="$(codesign -dv --verbose=2 "$app" 2>&1)"`; the two
greps are unchanged. Checked by reading real output on this Mac (read-only `codesign -d`): a Developer ID app prints 0
`Authority=` lines at `-dv` and 3 at `-dv --verbose=2`; the installed ad hoc `Session Manager.app` still prints
`Signature=adhoc` at `-dv --verbose=2`. No test added (the review asked for none: signing is outside the suite).
**Runs, once each, one at a time:** `bash -n` ok; `cargo test -p psm-testkit --test suite cr18_smooth_updates::` 19/19;
`cargo clippy --workspace --all-targets -- -D warnings` clean; `cargo fmt --all -- --check` clean; `npm run typecheck` ok.
No shared code changed, so no full suite. Divergences: none. Files: `tools/release/release.sh`, this file, the fix handoff.

### 2026-12-01 — re-review r2 (opus): APPROVED_WITH_NOTES
**Gate:** Tracker `IMPLEMENTED` with the fix note; checkpoint `413f8795` present. **Perimeter:** `git show --stat
413f8795` = `tools/release/release.sh` (1 line), this file (Tracker line + the fix r2 entry), the fix handoff; nothing
else; `git diff 413f8795 HEAD` outside `docs/implementation/prompts/` is empty; `git status` clean.
**R1-B1 → resolved as corrected.** Line 144 is `details="$(codesign -dv --verbose=2 "$app" 2>&1)"`; the two greps are
unchanged. Checked read-only on this Mac: `/Applications/Claude.app` → 0 `Authority=` lines at `-dv`, three at
`-dv --verbose=2` (so `grep -F "Authority=<identity>"` now has lines to match); the installed ad hoc
`/Applications/Session Manager.app` → `Signature=adhoc` at `-dv --verbose=2` (the ad hoc branch still passes). No
suite test reaches line 144 (C8 runs `--dry-run`, which exits before step 3, and `--package`, which is step 5 only); none
is asked for, as in r1 (real build and signing stay outside the suite). **Runs, once each, one at a time:** `bash -n` ok;
`cargo test -p psm-testkit --test suite cr18_smooth_updates::` 19/19; clippy `-D warnings` clean; `cargo fmt --check`
clean; `npm run typecheck` ok. **Triage:** no blocking item remains; nothing to classify. **Notes:** r1's six stay open
in `backlog_corrections/CR18_smooth_updates.md` (note 1's code half is now fixed; its contract-text half remains).
