---
plan: NE10_looks_and_match
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-21
actor: opus
---
# Review NE10_looks_and_match, round 1: APPROVED_WITH_NOTES

**Gate.** The tracker read IMPLEMENTED. Checkpoint `7cd35551` is in `git log`. `git show --stat 7cd35551` lists 26
paths, exactly the handoff's Files changed. The three paths outside the plan's list are disclosed and needed:
`infra/imaging/mod.rs` (the decode lives in infra, H3), `commands/mod.rs` (registers the module) and
`cr32_query_plans.rs` (two ALLOWED list scans).

**Checks (Review mode: default).** The implementer's full-suite stamp stands: the tree has not changed since the
checkpoint, and the seven load-flaky tests passed when run alone. Reviewer runs, one cargo command at a time:
- `cargo test -p psm-testkit --test suite -- native::ne10_looks:: cr32_query_plans::`: 26/26
- `cargo test -p psm-core --lib match_look`: 4/4
- `cargo test -p psm-desktop --lib ne_tests::ne10`: 7/7 (and the `ne` filter 59/59)
- `cargo clippy --workspace --all-targets -- -D warnings`: clean
- `cargo fmt --all -- --check`: clean
- `npm run typecheck`: clean
- vitest `src/lib/query`: 29/29, including `cr30_read_guard` 15/15

## Verified correct
- **C1(a)** `looks_list` where-used. `look_usage` reads template containers, rule changes, rule added shots and the
  `photo_develop` count, and the service appends Settings main/condition. The IPC test asserts the whole `where_used`
  JSON (labels, kinds, `photos = 3`).
- **C1(b)** `look_save`. It saves a new revision, keeps `matched` and its fit record, runs `propagate(Look)` and then
  emits exactly one `LooksChanged`. The test asserts rev 2, exactly one more event, the follower's `look_rev = 2`,
  `adjusted_gen + 1` and contrast 20 in its resolved recipe.
- **C1(c)** rename and duplicate. Rename updates the name only, and rev stays 1. Duplicate gives "Main copy" at rev 1
  with equal layers and equal `matched`, checked both in the store and in the DTO.
- **C2(a)** `look_remove`. A look named by a shot or by a photo is refused with `look_in_use` and stays listed. An unused
  look leaves the list, and its rev 1 can still be read.
- **C3(a)** shot look. The command runs through IPC on a second app over the same data folder, and the real arrival
  that follows is stamped B. Settings' main look is a different look, so the test can tell them apart. A presets edit
  keeps `look_id`, because the store `UPDATE` does not name it.
- **C3(b)** Settings. An unknown id gives `invalid_data` through `settings_set`, and `settings_get` still returns the
  earlier look.
- **C4(a)–(c)** fit. The ten-term normal equations are filled symmetrically and solved by partial-pivot elimination in
  f64. The flat rule is applied to both pictures. I re-derived the 2-px edge case by hand: every inconsistent column
  (199–202) is not flat in at least one picture. The checkerboard leaves 0 usable pixels, which gives `invalid_data`.
- **C5(a)** The frame check runs before any resize, fit or store. The 704×480 picture against the 4:3 reference gives
  `not_same_photo` with the book's text, and there is no new revision.
- **C5(b)** `X` is rendered by `look_match` itself, the last engine call, without `matched` and with the look's layers.
  The stored fit record equals `{fitted_on rev, the reference's raw_hash, the file's SHA-256}`.
- **C5(c)** A later save keeps the same 30 numbers. `matched_state` compares the layers of the fitted-on revision with
  the newest, so the state reads `fitted_on_earlier_version`.
- **C6(a)** The engine request and the render key are equal across `kill_and_restart`.
- **C7(a)** Two durable `visible_preview` requests are served before a background render that was queued earlier.
  Before has the default contrast and no `matched`; After has the revision's layers and `matched`. Two
  `develop_rendered` events carry the DTO's URLs, and each URL ends with its render key.
- **C8(a)** In `looks.ts`, 3 exports are READ and 8 are ACTION, and the 3 template setters are classified. The read guard
  is unchanged and green.
- **The `matched` column has one reader** (`look_read`). It decodes both the plain array and `{coefficients, fit}`, so
  recipes still receive 30 numbers and older rows still read.
- **Assumptions** (11) were checked against 10K §Design 4, MC-ND8 §4, MC-ND9 §1 and MC-ND17 §1–§4. None contradicts
  the book.
- **H1–H8.**
  - H1: no external write.
  - H2: no RAW write.
  - H3: the approved file is decoded in `psm-infra`; core only does arithmetic on the pixels.
  - H7: nothing device-specific is in core.
  - H8: commands are service calls, plus the reference renders on the lane (the same pattern as NE8's interactive
    command).
  - No secrets or personal paths are in the fixtures, which are synthetic scenes made at run time.
- **Guide.** `02_architecture.md` §Native development is updated.

## Findings
None blocking (B1–B4). Over-engineering test applied to all NE10 tests: each asserts the row's outcome at its
boundary. None tests internals.

## Notes written to backlog
1. Settings' look check sits in the `settings_set` command, not in the settings service (Task 5 named the service).
   Other callers could store an unknown look id.
2. `look_get` fails as a whole when the reference photo cannot be rendered: no engine, hash pending, or RAW cleared
   after publish. **Carry to NE11.**
3. `look_get` is a READ that queues two renders on every read. Each `looks_changed` re-reads every kept look.
   **Carry to NE11.**
4. `look_remove`'s in-use check and the removal run in two transactions.
5. Carried notes:
   - NE9 note 1 (the editor's picker gets no looks): **NE11**.
   - NE6 note 2 (synchronous propagation on `look_save`): **NE14/NE18**.
6. The implementer's notes, recorded: serde_json without `float_roundtrip` (pre-existing, stable), and seven
   load-flaky testkit tests.

**Carry-forward dispositions:**

| Note | Destination |
|---|---|
| 1 | NE11 or the phone phase that touches settings |
| 2 | NE11 |
| 3 | NE11 |
| 4 | backlog (no phase) |
| 5 | NE11 for the picker; NE14/NE18 for propagation |
| 6 | backlog |

**Lessons for the plans.**
- Task 5 named `SettingsService::set`, but the row's boundary was the `settings_set` command. A row at the command
  cannot tell where the check lives. Name the service boundary in the row when that is what matters.
- C7(a) lets a READ start renders. The NE11 plan should say what happens when the reference cannot be rendered.

**Probe declaration.** No probes. No production or test file was touched. Files written: this handoff, the plan's
Tracker line and Review log, `backlog.md` and the narrative.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
