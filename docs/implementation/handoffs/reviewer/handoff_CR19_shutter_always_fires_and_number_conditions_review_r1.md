---
plan: CR19_shutter_always_fires_and_number_conditions
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-01
actor: opus
---
# CR19 — The shutter always fires, and number conditions — review r1

**Verdict: APPROVED_WITH_NOTES.** All four units do what the plan's 49 rows state. Each row's test observes the row's
outcome at its boundary and would fail on a wrong outcome. Review-mode runs are green, H1–H8 hold, and no assumption
contradicts the intention. Six notes are in the backlog; none blocks.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Gate
Tracker `IMPLEMENTED` (2026-12-01). Checkpoints `4c8d1579` (U1), `dbb18bcd` (U2), `f484c032` (U3), `6a76f249` (U4) and
closing `ff9620cf` are in `git log`. `git status --porcelain` was empty at `5d239571` (= closing + the review prompt).

## Verified correct
- **Perimeter.** Each unit's `git show --stat` equals the handoff's declared list, including the declared extras
  (`sdk_stub.cpp`, `phone/api.ts`, `services/property_rules.rs`, `p01_storage_identity.rs`). One undeclared path: a
  1-line placeholder in U2 (note 3).
- **Runs (plan Review mode, once each, one cargo command at a time, tree = the implementer's stamp tree + prompt):**
  `tools/sidecar/build.sh --stub --test` → 5/5 (`shutter_control` 15 cases);
  `cargo test -p psm-testkit --test suite -- cr19_shutter_always_fires:: cr19_number_conditions::` → 16/16;
  `cargo test -p psm-core --lib mechanisms::property_rules::` → 52/52;
  `npx vitest run src/phone src/features/shell src/features/settings` → 88 files / 688 tests. The implementer's closing
  stamp (full suite 1935, clippy, fmt, typecheck, npm test 1557) stands: code tree unchanged since.
- **U1 (C1–C3).** `ShutterControl`/`ShutterOps` hold no SDK type. FH1: S1 stays locked only on `focused` with an accepted
  lock. FH2: every end goes through `end_hold_locked_out`, which writes exactly one `s1(false)` and one `focus.hold ended`.
  The callbacks `notify_af_status` and `notify_exposure` only mark state. The unlock is written by `tick()` (focus thread,
  `lock_focus`) or by the capture (`lock_capture`). `LiveRunner::stop` ends the hold under `lock_capture` after joining
  the focus thread, on every stop path. Its callers (`before_disconnect` through `tm.step()` on the main loop, `quit`)
  run outside ActionLock. FH3/NR1–NR3: at most two presses (`presses_`). NR4: one pending list decides every
  association. The ctest asserts the exact call order, clock times and event fields per row.
- **U2 (C4–C7).** FH4: `FocusMemory.held` is set only for the newest request. It is forgotten at hold end, a new request,
  `liveview.stopped`, or session closed/lost, and `capture_af` takes it once. All captures go through
  `DirectCameraAdapter::capture`, and nothing is sent to the camera body's shutter. NR5: `capture.not_exposed` leads to
  hub `Failed`, `capture_not_taken` and the log line. `RoutingSink` (the only delegating sink with a ledger behind it)
  forwards it. NR6: the memory is separate from SF3's named shots and is cleared by `clear`. C6(a)/(b) would bind the
  second row to the current shot without NR6, so the tests bite. C7 asserts the exact toast text.
- **U3 (C8).** `predict` and `prediction_cases.json` are unchanged (the diff adds `taking` and the `shownOf` fold only).
  `taken` counts photo/`incoming`, never `taking`, and `isWaiting` shows `taking`. C8 asserts the tile HTML,
  `current()`, the toast text and the `/session` read count.
- **U4 (C9–C12).** `fits`, `holds_number` (choice/text via `number_text`, non-strings hold nothing),
  `condition_text`, `condition_of` (number tests' values through `number_text` on every kind) and `numeric_keys` (NC5's
  three cases) behave as specified. Writes store `greater_than`→`at_least` and `less_than`→`at_most`, with
  `test_exact`. Reads prefer a known `test_exact`. So `test` only ever holds CR17's seven names, and the column add is
  idempotent. The C11 raw `SELECT`s are the older-build compatibility boundary the row names.
- **Assumptions 1–10.** Each was checked against LV-D25, 10G §14 and §5 FH/NR/AX/NC. None contradicts the intention.
  Assumption 2 leaves a gap against Invariant NR's wording (note 1), and the narrative tells the owner how to change it.
- **H1–H8.** No camera, app or platform word was added to core (`CaptureNotTaken`, `capture_not_taken`, NR6 memory are
  generic). Tauri emit is thin. No RAW is touched. Additive schema change only. No live service in tests.
- **Guide (§7A).** `02_architecture.md`, `04_change_impact.md` and `05_working.md` carry the hold, retry, bound,
  association, `taking`, `numeric`, `test_exact` and the new log lines.

## Findings
None blocking (B1–B4: none).

## Notes written to backlog
In `docs/implementation/backlog_corrections/CR19_shutter_always_fires_and_number_conditions.md` (the plan's named notes
file):
1. A press the SDK refuses ends with `capture.acknowledged success=false` only: no `capture.not_exposed`, no Mac toast,
   no retry (Assumption 2). Invariant NR holds only for accepted presses. It has never been observed. The fix is small.
2. (route: plan) C3(a)'s third notification is `none` because the tail is used by the second, so the 3 s tail bound is
   not discriminated.
3. U2's checkpoint carries a 1-line placeholder `cr19_number_conditions.rs` not in its list.
4. `LiveRunner::stop` now takes ActionLock. This is safe for today's callers, and worth a change-impact row.
5. `cr11_c7c`'s refusal text changed to "not a number", consistent with NC2/NC3.
6. The tracker actor was written as `codex` on a Claude run (as in CR18).

## Lessons for the plans
- A row that proves a time bound on a "used once" memory must send exactly one further event past the bound. A second
  event after a first that already consumed the memory proves nothing about the bound (note 2).
- An invariant listed in Review mode ("a capture always ends with exposed or not_exposed") should name its exceptions
  (SDK refusal) in the contract, so the implementer's choice is a planned row rather than an assumption.

## Write perimeter (this session)
- `docs/implementation/plans/CR19_shutter_always_fires_and_number_conditions.md` (Tracker line; Review log entry appended)
- `docs/implementation/backlog_corrections/CR19_shutter_always_fires_and_number_conditions.md` (new)
- `docs/implementation/narratives/CR19_shutter_always_fires_and_number_conditions.md` (new)
- this handoff (new)
- Build output only (gitignored): `target/camera-sidecar/stub/…` and
  `apps/desktop/src-tauri/binaries/camera-sidecar-aarch64-apple-darwin` rebuilt by `build.sh --stub --test`.
- No production or test file edited; no probe applied; no commit made.
