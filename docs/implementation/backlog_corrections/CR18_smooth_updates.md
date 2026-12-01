# Backlog: CR18_smooth_updates (reviewer notes; none of them blocks)

- **CR18 reviewer r1 (note, route: plan): RS3's contract names a command that cannot show the signer.**
  - `master_plan_corrections.md` §5 RS3 says "`codesign -dv` shows `Authority=<name>`". `codesign -dv` prints no
    `Authority=` line; `codesign -dv --verbose=2` does. The implementer followed the contract verbatim, which made the
    signed release stop at step 3 (review r1 finding R1-B1). The contract text should say `--verbose=2`.
  - Why it matters: a later plan that copies RS3 repeats the defect; no suite test can see it (the real run is manual).
- **CR18 reviewer r1 (note): after a clean quit the deadline's line is lost.**
  - The exit hook calls `logging::flush()` after `quit::run`, which drops the log writer; if the process then lingers
    until the 6 s deadline (for example a stuck exit handler inside Tauri), `app.quit forced after_ms=` is written to a
    closed log and never reaches the file. The forced end still happens.
  - Why it matters: the one diagnostic for "quit was clean but the process still hung" is missing from the work Mac's log.
- **CR18 reviewer r1 (note): the dry-run tests list code-signing identities.**
  - C8(a) and C8(c) run `release.sh --dry-run`, which calls `security find-identity -v -p codesigning` (RS2). It reads
    no keychain item and shows no dialog, so it is within the plan's "never in the suite" rule as worded, but it does
    read the build Mac's keychain list.
  - Why it matters: on a Mac whose keychain is locked or unusable the two tests depend on `security`'s behaviour.
- **CR18 reviewer r1 (note, route: plan): three plan facts the implementer had to correct.**
  - `TestApp::with_camera_behaviour({})` starts its helper when the App opens (`bind`), not at a first tick (Deviation 3).
  - `p42_camera_runtime::c1c_restart_reaps_old_child` changes behaviour under LO1 (`kill_and_restart` = a second runtime
    on the same data folder; Deviation 2). The change is correct by D29 decision 2.
  - `psm_testkit::isolation::in_own_process` needs the child to print "1 passed", which a child ending by `_exit` never
    does (Deviation 5).
  - Why it matters: a plan that adds an "earlier run" rule should grep the suite for restarts on one data folder.
- **CR18 reviewer r1 (note): the installer's "could not be ended" stop says "Nothing was changed."**
  - By then the running app was sent SIGTERM and SIGKILL (IN3); the text is §6 v10's verbatim, and the files are indeed
    unchanged, but the app may have been asked to quit.
  - Why it matters: wording only; the owner would see the app gone or half-quit and read "Nothing was changed."
- **CR18 reviewer r1 (note): the implementer wrote the tracker actor as `codex`** on the prompt's instruction while
  running on Claude Opus (`PSM_IMPLEMENTER=claude`).
- **CR18 reviewer r2 (status): note 1's code half is fixed, its contract half is open.**
  - Fix r2 made `release.sh` step 3 read `codesign -dv --verbose=2`. `master_plan_corrections.md` §5 RS3 and the plan's
    "What planning found" still say `codesign -dv`. The re-review added no new note; the six above carry forward as written.
