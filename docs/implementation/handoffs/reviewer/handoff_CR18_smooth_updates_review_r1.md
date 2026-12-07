---
plan: CR18_smooth_updates
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-01
actor: opus
---
# CR18 — Installing a new version just works — review r1

**Verdict: CHANGES_REQUESTED.** One blocking finding (B1, route production): the release command cannot finish a
release signed with the local identity. It is a one-line fix in `tools/release/release.sh`. Everything else is verified
correct. Six notes, none blocking.

## Gate
- The Tracker line read `IMPLEMENTED (2026-12-01, codex)`. The checkpoints `a4b5d4b0` (U1), `513aedaf` (U2), `96c85283`
  (U3) and `125d2fb1` (close) are all in `git log`. Gate passed.

## Verified correct
- **Perimeter.** `git show --stat` of each unit checkpoint equals the handoff's declared files for that unit, the declared
  deviations included (`Cargo.lock`, `integrations/Cargo.toml`, the `mod` lines, `p42`, `p45`). The range
  `a4b5d4b0^..96c85283` holds 28 paths, all declared. The close commit holds only the plan file and the handoff. Nothing
  is extra or missing.
- **Checks (Review mode, each run once, one at a time):**
  - `cargo test -p psm-testkit --test suite -- cr18_smooth_updates:: p42_camera_runtime::`: 31 passed.
  - `tools/sidecar/build.sh --stub --test`: 4/4 (`transport_manager`, `liveview`, `eof_guard`, `version_build`). The stub
    printed `"build":"29a36d6a23ec"`.
  - `cargo test -p psm-integrations --lib camera::leftovers::`: 2 passed.
  - The implementer's closing-gate stamp stands (3202 Rust tests, clippy, fmt, typecheck, `npm test` with the known
    intermittent p33 C4(d)). Nothing contradicts it.
- **QT (U1), by reading.** `quit::run` starts the detached hard deadline before anything else. The steps run on their
  own threads, the wait stops at `clean`, `left` lists the unfinished steps in step order, and a panicking step counts as
  returned. Nothing in the exit hook runs before the deadline starts: `handle.clone()` and `commands::phone::server()`
  (a `OnceLock` read) take no lock, and the App's handles are resolved inside the "camera" step. The SIGTERM handler only
  `write`s one byte to a self-pipe; a thread calls `f` (`app_handle.exit(0)`, the ⌘Q path). `end_process` calls
  `logging::flush()` before `libc::_exit(0)`. The log guard now lives in a process-wide slot, so the flush works without
  `run()`'s frame.
- **HE (U2).** The helper reads stdin through one reader (`StdinGuard` on `STDIN_FILENO`), including the credentials
  line. `std::cin` is no longer read anywhere in `main.cpp`. A first line that is not the credentials goes back to the
  front of the queue. At end of input the guard queues `quit`, then calls `_exit(0)` after 2000 ms. `crlab.version`
  carries `build`.
- **LO / M39.** `pick` matches `<root>/camera/sony/<one non-empty segment>/camera-sidecar` followed by the end of the
  line or a space, and never its own pid. `end` sends TERM, then KILL after 1 s, never to pid 0 or a group. It runs once
  per runtime, just before the first `Supervisor::new`. `App::reopen` passes the same `camera_runtime` on, so production
  never has two runtimes on one data folder. Under D29 decision 2, p42 c1c's change (a `kill_and_restart` is "the next
  run") is correct.
- **IN.** The bundle id is checked first. The `ditto` copy goes to a hidden name, and the download mark is cleared on the
  copy. Only then is the running app asked to quit (TERM, wait, KILL, 2 s, stop). Next our helper is ended, by LO1's rule
  on `$DATA`. Then the old app is moved aside, the copy moved in, and the old one restored if that move fails. The app is
  opened once. The data folder is only listed. The texts match §6 v10 word for word.
- **RS / SG.** No personal name, path or secret is in the scripts. The identity name comes from `PSM_SIGNING_IDENTITY`
  or the generic default. The PKCS#12 password is a throwaway made per run. `tauri.conf.json` keeps `"-"`.
- **Rows.** All 21 rows (C1(a)–C8(d)) have a test at the boundary the row names, asserting the row's exact outcome, and
  each would fail on a wrong outcome. Examples: C1(b) checks the elapsed window and `left == ["stuck"]`. C6(a)/(b) check
  `signal=term`/`kill` with the pid. C6(c) checks both bystanders alive and no line naming them. C7(d) compares a
  byte snapshot of Applications with hidden files. C8(d) checks the zip's top level and that the installer is
  byte-identical. The core-mechanism unit tests (`quit::tests`, `leftovers::tests`) are on the plan's list.
- **Tests' limits.** No test reads or writes a keychain item, signs with an identity, runs `open` (the opener is
  overridden) or ends a process it did not start (unique bundle ids, per-test temporary roots).
- **Assumptions 1–9.** None contradicts the book. Assumption 8 ("signed by ad hoc" read literally) is §6's own wording.
- **H1–H8.** Nothing is written to a platform (H1). No RAW is touched (H2). No pixels (H3). A forced end at any point is
  a crash-equivalent covered by H4. No UI automation: only signals, `lsappinfo` reads and `open` (H5). Core is untouched
  (H6, H7). The quit logic lives in `psm-integrations` and the desktop only calls it (H8).

## Findings

### R1-B1 — a release signed with the local identity always stops at step 3 (B1, route: production)
- **What is wrong.** `tools/release/release.sh` line 144 reads `details="$(codesign -dv "$app" 2>&1)"`. Line 148 then
  requires `Authority=$identity` in it. `codesign -dv` never prints `Authority=` lines; only verbosity 2 does. Checked on
  this Mac: `codesign -dv /Applications/Claude.app` gives 0 `Authority` lines, and `codesign -d --verbose=2` gives 3.
  So once the owner has made the identity (try-out step 1), every real `release.sh --sdk …` run stops at step 3 with "The
  app is not signed by …" and writes no zip. The ad hoc branch is unaffected, because `Signature=adhoc` is printed at
  `-dv` (checked on the installed app).
- **Authority.** Book 11 "Updating to a new version" decision 4 (every build signed with one local signature) and
  decision 3 (one release command). Plan RS2–RS4: the signed build passes step 3 and ends "Release ready: … signed by
  <name>". The plan's Manual try-out step 2.
- **Correction.** Read the signature details with `codesign -dv --verbose=2 "$app"`. Guide `04_change_impact.md`
  already names that command. Keep the same two greps.
- **Files the fix may touch.** `tools/release/release.sh` only.
- **Why no test is asked for.** The real build and signing are outside the suite by the plan's rule. The fix is checked
  by reading, and then by the owner's try-out step 2.

## Notes written to backlog
Written to `docs/implementation/backlog_corrections/CR18_smooth_updates.md`, the plan's named notes file. The prompt
said `backlog.md`, and the plan's own file is the one this track uses. Six notes:
1. RS3's contract text says `codesign -dv`, the root of R1-B1 (route: plan).
2. After a clean quit's flush, the deadline's `app.quit forced` line would be lost if the process lingered.
3. The C8(a)/(c) dry-run tests call `security find-identity`, which reads the identity list but no item.
4. Three plan facts the implementer corrected: the helper starts at App open, p42 c1c, and `in_own_process` with `_exit`
   (route: plan).
5. The installer's "could not be ended" stop says "Nothing was changed." after the app was signalled (§6 wording).
6. The tracker actor is written as `codex`, although the session ran on Claude Opus.

## Files this review wrote
- `docs/implementation/plans/CR18_smooth_updates.md`: the Tracker line, and a Review log entry appended.
- `docs/implementation/backlog_corrections/CR18_smooth_updates.md` (new).
- This handoff.
- No production or test file was edited. No probe was made. `tools/sidecar/build.sh --stub --test` rebuilt the stub
  helper into its usual build folder and `binaries/` (untracked; `git status` clean).

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
