---
plan: SC1_sets_and_plates
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-21
actor: opus
---

# SC1 sets and plates — review r1

**Verdict: APPROVED_WITH_NOTES.** No B1–B4 finding. Five notes in the backlog.

## Gate
- Tracker read `IMPLEMENTED`. Checkpoints `b13cb465` (code, 53 paths) and `b56473b4` (handoff + Review log) exist.
- Perimeter: the committed paths equal the handoff's "Files changed" list. That list is the plan's Files plus L10, plus
  the disclosed deviations: `cr32_clearing.rs`, `cr32_query_plans.rs`, `lv2_phone_http.rs`, `cr23_session_actions.rs`,
  `cr24_phone_start.rs`, `tape/mt3_phone.rs` and `prediction_cases.json`. Each one is forced by the new
  `arrival_insert` answer, the table classification or `FEATURES`. Three declared files are unchanged, each for a stated
  reason: `error.rs` (L16), `phone/query.ts` and `camera/runtime.rs`. No extra or missing paths.

## Verified correct
**Checks, one cargo command at a time, run by the reviewer outside the sandbox:**
- `cargo test -p psm-testkit --test suite -- native::sc1_plates:: p01_storage_identity:: cr32_query_plans:: cr32_clearing:: lv2_phone_http:: cr23_session_actions:: cr24_phone_start:: tape::mt3_phone::`: 170/170.
- `cargo test -p psm-core`: 378/378, including the 4 `studio_cleanup` tests.
- `cargo test -p psm-desktop`: 200/200, including the 4 `sc1` tests.
- `psm-infra` and `psm-integrations`: green.
- `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check` and `npm run typecheck`: green.
- `vitest` on the cr30 read guard plus `src/phone`: 551/551.

**Full app suite.** The implementer's full-suite stamp was red, which they put down to the sandbox. The reviewer ran
`cargo test -p psm-testkit --test suite --no-fail-fast` once: 2,989 passed and 39 failed. Every failure is in a
camera or isolated-process module: p48, p50, p51b, p54, p55, p57, p60, p63 and ucn_settings_log. The messages were
"did not settle" and `Bad file descriptor` when starting the isolated process. Those 9 modules re-run on their own:
90/90. No SC1 file is on their path, and this is the known load flake. So it is not B4 (backlog note 5).

**Each criterion row: the production code read, then the test.**
- **C1(a), C1(b), through Tauri IPC (`ne_tests::sc1`).**
  - One open arm. `studio_changed` goes up by exactly 1. The command's answer equals `studio_get`.
  - A second arm ends the first with `cancel`.
  - Arming a session that is not active is refused with `invalid_value` and writes no arm (L14).
  - A rename persists, and exactly one set is active, both in the view and in the table (L16).
- **C1(c).**
  - `arm_state` returns the exact `Ended(reason)` at 9:59, at 10:00, after Cancel and after a session switch.
    `studio_get` then reads `armed = false`.
  - `ended_by` is asserted for `cancel`, `session` and `exposure`. `expired` is not asserted because expiry is checked
    lazily, which L13 allows.
  - A→B→A followed by an exposure gives an ordinary photo. The store ends other sessions' arms for every caller of
    `set_active_session_id` (L3).
- **C2(a).** The exposure gets `kind = plate`. There is one `wide` plate with `shot_key` NULL, and
  `plate_sources(path, sha256, plate_id)` matches it exactly. No `photos` row. The delivery's outcome is `plate`, and
  the arm ends with `exposure`.
- **C2(b)(i–iv).** Each case gives one plate and no photos. A later scan, hook or watcher event adds nothing, because
  `arrival_insert` checks `plate_of_path` first.
  - The cases are hook first, watcher first, startup scan only after a kill, and the file before its exposure report.
  - In case (iv), the ledger's transaction applies the delivery-first rule (L1). On all three `match_late_exposure`
    paths the late exposure then takes `kind = plate`, with no binding and no advance of the current shot.
- **C2(c).** On the tether, the RAW seen before arming but stable after it is the plate, and the next RAW is a photo.
  The arm is judged by `arm_state` at the arrival time and consumed in the arrival transaction (L5, L17).
- **C3(a).**
  - While the plate is in flight and after it lands, these are unchanged: `next_shot`, `CurrentShots::current`,
    `TemplateView.photos` and `.incoming`, the phone's `incoming` and each shot's incoming flag.
  - The next ordinary exposure lands on slot 2.
  - This holds because `hold_times` filters `kind IS NULL` and `bind_exposure` returns before binding (L2, L12).
  - In an untemplated session, the plate exposure is not in incoming, while an ordinary one is.
- **C4(a).** `plates/<set>/<id>.arw` has the RAW's SHA-256. The RAW is still in place and byte-identical (H2).
- **C4(b).** Hook with no tick, then kill, then tick: one copy with the right hash, no temp file left, no photos. The
  durable `plate_copy` job is inserted in the plate's own transaction (L4, H4).
- **C5(a).** The older plate is superseded. `studio_get` names the current plate and its capture time. After
  `studio_set_active`, set 2 shows its own plate and set 1's rows are untouched. The `current_plate` unit tests cover
  ignoring `shot` and breaking ties by id.
- **C5(b).** Every row the app wrote is `wide` with a NULL `shot_key`. A test-written `shot` row is accepted; an
  unknown kind is refused.
- **C5(c).** Starting from the 006 table shape with one row of each outcome:
  - every row survives field for field;
  - the six indexes are present;
  - `plate` is accepted;
  - a second open leaves `sqlite_master` unchanged.
- **C6(a), C6(b).** After the arm expires or is cancelled, the next exposure is an ordinary photo and no plate is made.
- **C7(a).**
  - Without a token: 401, and no arm is written.
  - With a token: 200, and it is the same arm the Mac's service shows.
  - The feed's `wide_plate` goes missing → armed → cancelled.
  - `features` ends with `"plates"`.
- **C8(a).** `studioGet` is READ. The four writes and `plateArm`/`plateCancel` are ACTION, and `onStudioChanged` is an
  event helper. The guard passes 15/15.

**Assumptions.** All eight are within the Delegated choices and L18. None contradicts 10L SR17 or 10M MC-SR7/M-SR8. They
are reported in plain words in the narrative.

**Hard constraints.**
- H2: the RAW is only read and copied.
- H4: idempotent, through `plate_sources` and the durable job.
- H7: the `plates.camera_key` column is in the ratified schema.
- H8: each command and phone route is one service call.
- H1, H3, H5 and H6 are not touched.
- The secrets and no-live-services rules hold: fixtures are synthetic, and nothing calls a live service.

**Guide.** `02_architecture.md` has the §Studio clean-up section, and `04_change_impact.md` has its two rows.

## Findings
None blocking. No B1–B4 finding.

## Notes written to backlog
Under the `SC1_sets_and_plates reviewer r1` line of `docs/implementation/backlog.md`:
1. **A late-reported ordinary shot can become the plate.** This is the accepted L1 branch: a file filed before its
   report, while armed, is taken as the plate. The owner should hear about this trade-off at the MC-SR7 §2
   ratification, and the "Next shot is the wide plate…" wording in SC8 could account for it.
2. **With the direct camera, a RAW with no delivery row that arrives during an arm takes the tether rule.** That is how
   L6 reads. It is not reachable in normal use.
3. **The arm end on a session switch is stamped with the system clock**, not the app clock (Assumption 4).
4. **A session switch emits no `SessionChanged`**, although L9 lists "session end". The phone refreshes on
   `active_session_changed`, and no stale feed was found.
5. **The full suite has load flakes in the camera and isolated-process modules**, now 39 tests wide.

**Carry-forward.**
- Note 1 → the owner's ratification of MC-SR7 §2 and SC8.
- Notes 2–4 → SC8, the first reader of arms and `ended_at`.
- Note 5 → the orchestrator (test harness).

**Lessons for the plans.** When a plan widens a CHECK list or an `arrival_insert` signature, its Files list should name
the suite files that call it. Here, `cr32_clearing` and the exact-`features` tests had to be disclosed as deviations.

## Write perimeter
- `docs/implementation/plans/SC1_sets_and_plates.md`: the Tracker line and a new Review log entry.
- `docs/implementation/backlog.md`: one appended line.
- `docs/implementation/narratives/SC1_sets_and_plates.md`: new.
- This handoff.
- No production or test file was edited, and no probe was applied. The reviewer ran tests only. The only scratch files
  are `/tmp/sc1_suite.txt` and `/tmp/tc.txt`, outside the repo.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. Projection card 1, the order of file and exposure report, is already settled by the orchestrator from M-SR8,
and its ratification line is in the backlog.
