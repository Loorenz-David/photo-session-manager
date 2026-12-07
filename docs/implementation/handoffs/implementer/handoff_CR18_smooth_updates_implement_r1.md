---
plan: CR18_smooth_updates
role: implement
round: 1
state: DONE
date: 2026-12-01
actor: claude-opus
---
# CR18 — Installing a new version just works — implement r1

All three units built in order, each with its checkpoint commit; the closing gate ran once (green; the one UI failure is the known intermittent `p33_split_grid` C4(d), which passed alone). Tracker:
`IMPLEMENTED` (actor written as `codex`, as the prompt asks; the session ran on Claude Opus with `PSM_IMPLEMENTER=claude`).

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## What was built
- **Quitting always finishes (U1).** ⌘Q, closing the window and a terminate signal now go through one bounded quit: a
  hard deadline starts first (6 s), then the phone server's stop and the camera's stop run side by side and the app
  waits for them at most 4 s. Whatever is still running at 6 s (a camera that keeps searching, Capture One, a stuck
  settings save) is left behind and the process ends anyway (`_exit`), after writing the log. Every quit writes one line
  `app.quit clean=<true|false> ms=<n> left=<names|->`; a forced end writes `app.quit forced after_ms=<n>`, flushed to the
  file before the end (the log's buffered lines were never flushed before: the old "no exit line" proved nothing). A
  terminate signal (the installer's polite ask) quits exactly like ⌘Q.
- **The helper ends with the app; leftovers at start (U2).** The camera helper reads its input through one reader; when
  the app is gone (quit, crash or force quit) it queues `quit` and ends itself 2 s later if the orderly stop has not
  finished. `camera-sidecar version` names its build. Before the app starts its first camera helper, it ends any helper
  of an earlier run started from its own data folder (`<data>/camera/sony/<version>/camera-sidecar`): asked first, killed
  after 1 s; line `camera.leftover ended pid=<pid> signal=term|kill` (`stuck` if it survives; the start goes on). No
  other process is ever signalled: not a helper of another data folder, not the copy inside the app bundle, not Capture
  One, nothing found by name.
- **One installer step, one release command, one signature (U3).** `tools/release/install_session_manager.command`
  (packed as "Install Session Manager.command" beside the app in the zip): checks the app is Session Manager, copies it
  into Applications under a hidden name and clears the download mark, then asks a running Session Manager to quit (ends
  it after 10 s), ends our camera helper of an earlier run, swaps the new app in (the old one is kept until the new one
  is complete; a failure before the swap changes nothing), opens it, and says each step in plain words.
  `tools/release/release.sh --sdk <root>` builds the SDK helper and the app, checks the signature and the helper's build,
  and packs the zip, signing with the local identity when the build Mac has it (ad hoc with a warning otherwise;
  `--dry-run`, `--package`). `tools/release/make_signing_identity.sh` prints what it will do; with `--run` it makes the
  self-signed code-signing identity "Session Manager Local Signing" once in the build Mac's login keychain.

## Tests → criterion rows
| Row | Test | Shape as the row specifies? |
|---|---|---|
| CR18·C1(a) | suite `cr18_smooth_updates::cr18_c1a_quit_with_fast_steps_is_clean` | yes: `clean`, `left` empty, `elapsed_ms` < 1000, both flags set; the recorder was not called |
| CR18·C1(b) | `cr18_c1b_a_stuck_step_is_left_at_the_clean_bound` | yes: returns in [500, 800) ms, `clean: false`, `left == ["stuck"]`, "fast" ran |
| CR18·C2(a) | `cr18_c2a_the_process_ends_at_the_hard_bound_with_the_line_flushed` | yes: a child of the test binary (logging::init on a temp data folder, a never-ending step, clean 200 ms / hard 1 s, `quit::end_process`, then parked) ends with status 0 within 4 s; `logs/psm.*.log` holds `app.quit forced after_ms=` (own launcher, not `in_own_process`: that helper requires "1 passed", which a child that `_exit`s never prints) |
| CR18·C3(a) | `cr18_c3a_the_app_steps_end_the_helper_and_the_phone_server` | yes: `ignore_quit` helper, grace 500 ms, phone server on port 0 over the app's handles; `clean: true`, `left` empty, helper pid not alive, TCP connect refused |
| CR18·C3(b) | `cr18_c3b_a_helper_still_running_at_the_bound_is_left_and_logged` (`in_own_process` + log writer) | yes: grace 10 s, clean 1 s: returns < 1.5 s, `left == ["camera"]`, the line `app.quit clean=false ms=<report.elapsed_ms> left=camera` |
| CR18·C4(a) | `cr18_c4a_a_terminate_signal_quits_through_the_given_path` | yes: child installs `on_terminate(write marker; exit 0)`, raises SIGTERM, sleeps 5 s, panics; status 0 (not the signal) and the marker exists |
| CR18·C5(a) | ctest `eof_guard` (`native/camera-sidecar/tests/test_eof_guard.cpp`, case `cr18_c5a_lines_in_order_then_quit_then_the_end_after_the_bound`) | yes: a real pipe, `exit_after_ms` 100, recording end: no call while open (300 ms), queue "capture id=1", "status", "quit", one call 100–350 ms after the close |
| CR18·C5(b) | ctest `version_build` | yes: `camera-sidecar version` of the stub build must match `"build":"<CRLAB_BUILD_ID>"` (PASS_REGULAR_EXPRESSION with the configured value) |
| CR18·C6(a) | `cr18_c6a_helpers_of_an_earlier_run_are_ended_before_the_first_start` (`in_own_process` + log) | yes: two fakes (from `<data>/camera/sony/test/camera-sidecar` and the link `.old-1/camera-sidecar`, stdin held, reaped in threads) gone, the app's helper alive, exactly two `camera.leftover ended pid=<pid> signal=term` lines. Fixture: see Deviation 3 |
| CR18·C6(b) | `cr18_c6b_a_leftover_that_ignores_the_ask_is_killed` | yes: `ignore_term` leftover gone within 3 s of the start step; one `… signal=kill` line |
| CR18·C6(c) | `cr18_c6c_no_other_process_is_ever_ended` | yes: the fake under `<data>-other/…` and `/bin/sleep 30` as `<data>/camera/sony/test/camera-sidecar-tool` alive after the app's helper started; no `camera.leftover` line names them |
| CR18·C7(a) | `cr18_c7a_the_installer_puts_the_new_app_in_place_and_opens_it` | yes: exit 0, version "new", Applications holds only `Session Manager.app`, no quarantine on bundle or executable, `opened.txt` = the installed path, the two §6 lines |
| CR18·C7(b) | `cr18_c7b_a_running_app_is_asked_to_quit_first` | yes: `asked.txt`, process gone, installed as (a), "…asking it to quit…" and "Session Manager quit." |
| CR18·C7(c) | `cr18_c7c_an_app_that_does_not_quit_is_ended` | yes: exit 0 in < 6 s, gone, installed, "…did not quit in time (1 s), so it was ended." |
| CR18·C7(d) | `cr18_c7d_the_old_app_stays_until_the_new_one_is_complete` | yes: `chmod 000` file → exit ≠ 0; Applications byte-identical (snapshot, hidden files included), version "old", no `asked.txt`, process alive, output ends "Nothing was changed." |
| CR18·C7(e) | `cr18_c7e_not_our_app_changes_nothing` | yes: exit ≠ 0, Applications unchanged, the §6 line |
| CR18·C7(f) | `cr18_c7f_our_helper_is_ended_and_nothing_else` | yes: ours gone, the sibling-folder one and the other app's alive, installed as (a), "Ended a camera helper left from an earlier run." |
| CR18·C8(a) | `cr18_c8a_a_dry_run_prints_the_five_steps_and_writes_nothing` | yes: the `step ` lines are exactly 1/5…5/5; step 1 holds `tools/sidecar/build.sh --sdk <abs>`; step 5 holds the zip path; no zip |
| CR18·C8(b) | `cr18_c8b_a_missing_sdk_folder_stops` | yes: exit ≠ 0, "SDK folder not found: <path>", no zip |
| CR18·C8(c) | `cr18_c8c_without_the_identity_the_build_is_ad_hoc_with_a_warning` | yes: a line starting "Warning: no local signing identity", step 2 holds "signing: ad hoc" |
| CR18·C8(d) | `cr18_c8d_package_packs_the_app_and_the_installer` | yes: `zipinfo -1` top level exactly the two entries; after `ditto -x -k` the command is executable and byte-identical to the repo file |

Core-mechanism unit tests (plan's list): `quit::tests` (3: steps left at the clean bound in step order; a panicking step
counts as returned; the deadline calls `end_process` even after a clean stop) and `camera::leftovers::tests` (2: `pick`
takes our helpers of any version folder by their start path; never another folder, another program, a name, a deeper
path, an argument, itself or Capture One). The helper's EOF guard is covered by C5(a). Every test in the phase's files
maps to a row above or to a named core mechanism.

## Assumptions
1. **The log guard (delegated).** `psm_infra::logging::init` keeps the `WorkerGuard` in a process-wide slot and returns a
   `LogGuard` whose drop calls `logging::flush()` (so the one test that drops the guard to flush, `p25` c6a, is
   unchanged); `open_logged` returns `Option<LogGuard>`.
2. **Thread names and a step's panic (delegated).** `psm-quit-deadline`, `psm-quit-<step>`, `psm-quit-terminate`; a
   panicking step is logged `app.quit step=<name> panicked` and counts as returned (QT2). All quit lines use target
   `psm::app`. The terminate thread also logs `app.quit terminate signal` before calling `f` (one diagnostic line,
   listed in the guide).
3. **The terminate handler** is a self-pipe: the SIGTERM handler (installed with `libc::signal`) only `write`s one byte;
   a thread reads it and calls `f`. A second `on_terminate` call changes nothing (once per process).
4. **`app_steps` without a phone server** returns only the "camera" step (the desktop's `commands::phone::server()` is
   `None` until setup started it); a camera step whose handles cannot be resolved returns at once.
5. **HE1's reader** reads the raw descriptor with `read`; a last line without its newline is queued (as `getline`
   did). The `session` diagnostic command also reads through the guard (the old `StdinQueue` is gone, so there is one
   reader class). The first-line rule keeps its meaning: end of input first → `cmd_auto` returns 0; a first line that is
   not `credentials` is put back at the queue's front (`unshift`).
6. **Where LO1 runs:** inside `spawn_helper`, just before `Supervisor::new` (the first real spawn), under a
   `std::sync::Once` on the runtime; a deferred first spawn (document missing) therefore checks when it really spawns. A
   failed listing logs `camera.leftover not_checked error=<e>` (warn) and the start goes on. `process_end::end` never
   signals pid 0 or a pid above `i32::MAX` (they would address a process group) and treats `EPERM` as "still there".
7. **The installer (delegated choices + smallest reading of §6).** Processes are listed with `ps -axww -o pid=,args=`
   and matched by the start of the argument line; the bundle id is read with `PlistBuddy`; "Ended a camera helper left
   from an earlier run." is said once per helper ended; `<reason>` is the last non-empty line of the failing tool's
   message; `PSM_INSTALL_OPEN_CMD` is one program path; the `lsappinfo` pid is added only when non-zero and not found
   already; waits use zsh's fractional `SECONDS`.
8. **`release.sh`.** The zip is made with `ditto -c -k --norsrc --noextattr --noacl` (no `__MACOSX` folder; no extended
   attribute such as a download mark or Finder info enters the zip, which would also upset a code signature), written to
   a hidden partial file beside `--out` and moved into place only when complete; a relative `--out` is made absolute;
   `--package` prints step 5's line and "Packed: <zip>". The last line reads "signed by <name>" or, literally,
   "signed by ad hoc". The warning goes to stdout, "SDK folder not found" to stderr. Listing identities (`security
   find-identity`) reads no keychain item and shows no dialog, so the dry run (and its tests) may call it.
9. **`make_signing_identity.sh`.** The temporary PKCS#12 file gets a random throwaway password (to `openssl` by
   environment; `security import` only takes it with `-P`, so it is on that one command's argument line for a moment);
   the key, certificate and PKCS#12 file are removed when the script ends. The login keychain's path comes from
   `security login-keychain`. Its openssl part was run on this Mac (LibreSSL 3.3.6) in a temporary folder: certificate
   with `CN`, `Code Signing` extended key usage, 10 years, and a PKCS#12 file; nothing touched the keychain (no `--run`).

## Deviations
1. **Perimeter (construction / compiler-required, §3 rule (a)).** `crates/integrations/Cargo.toml` gains `libc = "0.2"`
   (for `_exit` and the signal pipe; already in the lock file) → `Cargo.lock` lists it for `psm-integrations`;
   `crates/integrations/src/lib.rs` (`pub mod quit`), `crates/integrations/src/camera/mod.rs` (`pub mod leftovers`),
   `crates/infra/src/lib.rs` (`pub mod process_end`); `apps/desktop/src-tauri/src/lib.rs` `open_logged`'s return type.
2. **An earlier test whose behaviour changed, which the plan expected to stay: `p42_camera_runtime::c1c_restart_reaps_old_child`.**
   `TestApp::kill_and_restart` opens a new App (a new `CameraRuntime`) on the same data folder while the old App's
   helper still runs; the new runtime's first spawn happens as the App opens, so LO1 now ends that helper (a leftover of
   the earlier run) before the old App sends it `quit`. The test's two assertions "the old child's last stdin line is
   `quit`" and "it exited 0" no longer hold by D29 decision 2; they were replaced by "two helpers were started and the
   new one is alive" (with the existing "the old one is gone"). The graceful quit itself stays covered by `p42` c2a and
   `cr18_c3a`. Every other camera stem that restarts the app (cr7, cr8, cr10, cr11, cr12, cr14, cr16, lv2, p44, p46,
   p49, p50, p60, p63, t4) passed unchanged. The plan's "Earlier tests expected to change in behaviour: none" missed
   this one (a lesson for the plan: a second runtime on one data folder exists in the suite).
3. **C6's fixture.** The plan says `TestApp::with_camera_behaviour({})` has "no helper started yet"; in fact its
   runtime starts the helper when the App opens (`CameraRuntime::bind` spawns it). The C6 tests therefore shut that
   first helper down (`camera_runtime().shutdown()`, waiting until it is gone), start the leftovers, and use
   `kill_and_restart()` as "the step that starts the app's helper" (the next run on the same data folder; its runtime's
   first spawn is the step under test). The rows' inputs and exact outcomes are unchanged.
4. **`p45_sidecar_and_protocol::c2a_stub_build_and_cpp_tests`** expected "100% tests passed out of 2"; the plan's two new
   CMake tests (`eof_guard`, `version_build`) make it 4 (§3 rule (b): an exact count meeting a declared addition).
5. **C2(a) and C4(a) use their own child launcher** (an env-named child of the test binary whose exit status the
   parent reads) instead of `psm_testkit::isolation::in_own_process`, which asserts the child printed "1 passed" — a
   child that ends by `_exit(0)` or `process::exit(0)` never does. No testkit file changed for it.

## Files changed
U1 (`a4b5d4b0`): `crates/integrations/src/quit.rs` (new), `crates/integrations/src/lib.rs`, `crates/integrations/Cargo.toml`,
`Cargo.lock`, `crates/infra/src/logging.rs`, `apps/desktop/src-tauri/src/lib.rs`, `crates/testkit/tests/suite/cr18_smooth_updates.rs`
(new), `crates/testkit/tests/suite/main.rs`, `docs/guide/02_architecture.md`, `docs/guide/04_change_impact.md`,
`docs/guide/05_working.md`.
U2 (`513aedaf`): `native/camera-sidecar/include/crlab/eof_guard.hpp` (new), `native/camera-sidecar/src/eof_guard.cpp` (new),
`native/camera-sidecar/tests/test_eof_guard.cpp` (new), `native/camera-sidecar/src/main.cpp`,
`native/camera-sidecar/CMakeLists.txt`, `crates/infra/src/process_end.rs` (new), `crates/infra/src/lib.rs`,
`crates/integrations/src/camera/leftovers.rs` (new), `crates/integrations/src/camera/mod.rs`,
`crates/integrations/src/camera/runtime.rs`, `crates/testkit/src/bin/fake_sidecar.rs`,
`crates/testkit/tests/suite/cr18_smooth_updates.rs`, `crates/testkit/tests/suite/p42_camera_runtime.rs`,
`crates/testkit/tests/suite/p45_sidecar_and_protocol.rs`, `docs/guide/02_architecture.md`,
`docs/guide/03_rules_and_principles.md`, `docs/guide/04_change_impact.md`, `docs/guide/05_working.md`.
U3 (`96c85283`): `tools/release/install_session_manager.command` (new, 755), `tools/release/release.sh` (new, 755),
`tools/release/make_signing_identity.sh` (new, 755), `crates/testkit/tests/suite/cr18_smooth_updates.rs`,
`docs/guide/02_architecture.md`, `docs/guide/04_change_impact.md`, `docs/guide/05_working.md`.
Close (the closing commit): `docs/implementation/plans/CR18_smooth_updates.md` (Tracker line, Review log), this handoff.
No probe or temporary edit touched any other file (no mutation regime). Tool-recorded state: none (no architecture graph
in this repo).

## Checkpoint SHA
U1 `a4b5d4b0` · U2 `513aedaf` · U3 `96c85283` · close = the closing `CHECKPOINT (not approved): CR18 close` commit (Tracker line, Review log, this handoff).

## Stamp
Run once, one command after the other, at the end (tree = U3 checkpoint 96c85283 (no production change after it)):
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ok (built in 2.4 s; the usual chunk-size note) |
| `cargo test --workspace` | ok: 3202 passed, 0 failed, 0 ignored in 20 programs (suite program 1919 passed in 228 s) |
| `cargo clippy --workspace --all-targets -- -D warnings` | ok, no warning |
| `cargo fmt --all -- --check` | ok, no diff |
| `tools/sidecar/build.sh --stub --test` | ok: 4/4 (`transport_manager`, `liveview`, `eof_guard`, `version_build`) |
| `cd apps/desktop && npm run typecheck` | ok |
| `npm test` (apps/desktop) | 1546 passed, 1 failed: `p33_split_grid.test.tsx` C4(d), the known intermittent listed in guide `04` §Fragile spots (no UI file changed in CR18); re-run alone: 7/7 passed |
Per unit while working: U1 `cr18_smooth_updates:: p42_camera_runtime::` 18/18, `quit::` lib 3/3, clippy clean; U2 stub ctest 4/4,
the same suite filter 21/21, `camera::leftovers::` 2/2, every camera stem that restarts the app (17 stems, 267 tests) and
`p45`/`p48`/`p53` green after the two declared test edits, clippy clean; U3 `cr18_smooth_updates::` 19/19, `zsh -n`/`bash -n` ok.

## Manual try-out
On the build Mac, then the work Mac.
1. **The signature, once (build Mac).** Run `tools/release/make_signing_identity.sh` and read what it will do; then run
   it with `--run` (in the orchestrator's session as `! tools/release/make_signing_identity.sh --run`). macOS asks for
   your password up to two times (trust for code signing; codesign's use of the key: choose "Always Allow"). It ends with
   "Signing identity ready: Session Manager Local Signing".
2. **The release.** `tools/release/release.sh --sdk <Sony SDK folder>` (from a clean, committed tree; `npm ci` in
   `apps/desktop` first on a fresh worktree): it ends with "Release ready: … signed by Session Manager Local Signing"
   (not "ad hoc").
3. **Quit with the camera searching (work Mac, the version you have now).** Open Session Manager with the camera off, so
   it keeps searching; quit with ⌘Q: the window closes and the app is gone from the Dock within a few seconds. The log
   has one `app.quit clean=… ms=… left=…` line.
4. **Install with the old version running.** Copy the zip to the work Mac, unpack it, open "Install Session Manager". If
   macOS says it cannot verify it, open System Settings → Privacy & Security → "Open Anyway" (once). The installer says
   Session Manager was asked to quit (the version before this one has no quit handling for the ask, so it simply ends;
   that is safe), that the new version is in Applications, and opens it. The new version opens without bouncing and
   without a restart.
5. **The keychain, one last time.** This first signed version may ask once per saved key: choose "Always Allow" each time.
6. **The next version.** Install the following release the same way: it opens with no keychain question (and no Local
   Network question).
7. **Moving by hand still works.** Quit the app, drag the app from the zip's folder into Applications, replace, open.
