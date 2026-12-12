---
phase: MG9_live_check
title: The live check — a scripted run of our backend (the real Manager adapter and transport) against the isolated local Manager, with Manager's own records read back for the scripted day, sequences and retries, every answer of 09D §6.4 that a local Manager can produce, the completion and accurate-time mark (MC-MG13 §3's owed probe), the correction and the search; production untouched
difficulty: normal
projection: no
depends_on: [MG8_search_and_correction_screens]
blocked_on: none
---
# MG9 — Live check against a local Manager (book `09D` §14, §14.1, MC-MG13 §3 (the owed probe); M-MG1–M-MG4, M-MG2, M-MG6)

**Tracker:** APPROVED (2026-12-12, opus, review r1 APPROVED_WITH_NOTES: perimeter = the declared paths over `f27250a3^..4b787e15` (second checkpoint formatting only); reviewer's own `tools/manager_local/run.sh live` (evidence redirected to a scratch file) 29 passed, 0 failed, 74 calls all to 127.0.0.1, Manager repo clean at `944cb02c`, database dropped; non-loopback `--server` refused (exit 2); `cargo fmt --check` clean; orchestrator's closing stamp (build, workspace 4412/0, clippy, typecheck, `npm test` 2206/307) stands; all 15 rows checked by the run at Manager's own records and would fail on a wrong outcome; no app file changed; H1–H8 hold; 0 blocking, 4 notes in backlog_manager/MG9; 0 owner cards; handoff_MG9_live_check_review_r1.md)

> **Resume note (orchestrator, 2026-12-12).** The first implement session was cut off by a usage limit
> mid-way through Unit 1. Its work is uncommitted in the working tree (tools/manager_local edits and
> live.sh, crates/testkit/src/test_app.rs, crates/testkit/examples/, the evidence draft
> docs/intention/evidence/manager_live_check.md): read `git status` / `git diff`, keep what is right,
> finish the unit (re-run the live checks so the evidence reflects one complete run), checkpoint it,
> then close the phase as usual.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
One real run before the studio relies on it (card 9): our backend, with its real `ManagerAdapter` and `ReqwestManager`,
drives the local Manager started by `tools/manager_local/` (MG1·U4) through the scripted day and the §14.1 scenarios;
Manager's own records are read back to see the time it booked and the steps it completed or marked. The result is
written as evidence. **Production Manager is never called** (every call's host is checked); Manager's repository is not
edited.
**Not here:** staging (optional, the owner's); any app change (a defect found here is reported, not fixed: the fix is
a later phase or MG9's fix budget if small and inside the perimeter).

## How to work this plan (flow.md §10, master_plan_manager.md §3)
One runner phase of 1 unit. After it, run its **Unit test commands**, then make a `CHECKPOINT (not approved):` commit.
- **Row ids** are `MG9·C<n>(<row>)`. Each row is a check printed by the run (`PASS`/`FAIL <detail>`), named after the
  row (`mg9_c3b_…`).
- **Open details:** book `09D` §14, §14.1, MC-MG13 §3; contract §6–§7a, §9; evidence `manager_api.md`;
  `master_plan_manager.md` §5 AD, §8; the simulator's scenarios `_manager_work` (~586), `_tablets` (~548), `_mark`
  (~634) as the way to act "in Manager"; then the smallest option. Record each under **Assumptions**.
- §3's Perimeter rule applies: new files only (below), plus `tools/manager_local/` gaining a `live` command and a
  `pause` helper (acting as a manager would, through Manager's own service code, as the simulator's `_manager_work`
  does).
- **Never:** production Manager or its wake service (the run refuses to start unless both addresses are loopback);
  Shopify (the run uses `FakeCommerce`). The run is **not** part of `cargo test --workspace` (an `#[ignore]`-free
  example, run only by `tools/manager_local/run.sh live`).
- **Reviewer notes** go to `docs/implementation/backlog_manager/MG9_live_check.md`.
- **Implementer:** the runner default (Codex; Claude Opus when Codex is out). The plan sets no `implementer:` key.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The live run, its readback and the evidence | 6 | 15 | no (testkit example, tools, evidence) |
| **Total** | | **6** | **15** | |

## Read first (whole milestone)
- `master_plan_manager.md` §5 AD, TK, §8; `plans/MG1_connection.md` U4 (the launcher), `plans/MG3_activity_tracker.md`
  C6(a) (the scripted day on the fake).
- Book `09D` §14, §14.1, MC-MG13 §3 ("Probe owed in the plan"), §12 M-MG1–M-MG4.
- Code: `crates/testkit/src/test_app.rs` (`with_manager`, `tick`, `restart`); `crates/integrations/src/work/{mod.rs
  (with_test_manager), manager/transport.rs (ReqwestManager)}`; `tools/manager_local/{manager_local.py, read.py}`;
  Manager (read-only) `app/scripts/session_manager_simulator.py` readers ~289–347 and scenarios ~443–679.

## What planning found (verified, 2026-12-11)
- `with_test_manager(paths, transport)` lets a `TestApp` use any `ManagerHttp`, so the real `ReqwestManager` can be
  injected for this run while capture and commerce stay fake (`FakeCaptureOneScripting`, `FakeCommerce`).
- Manager's clock is real; ours is `ManualClock`. Heartbeats are driven by advancing our clock; Manager's 3-minute
  expiry is real time, so the run completes each scenario within 2 minutes of real time or re-sends a `set` first.
- The simulator's readers (`_step_states`, `_task_state`, `_working_records`, `_open_declaration`) read what Manager
  booked; `read.py` (MG1) wraps them.

## Unit 1 — The live run

**Unit id:** `MG9·U1` · **Rows:** MG9·C1–C6 · **Changes app files:** no

### Goal
`tools/manager_local/run.sh live`: starts `up` on free ports (background), runs
`cargo run -p psm-testkit --example manager_live -- --server http://127.0.0.1:<port> --wake http://127.0.0.1:<wake>
--state ~/.psm-local-manager/state.json` (key, worker ids and the reason id read from the launcher's state file, never
printed), which drives our backend and, between steps, calls `read.py --json` to check Manager's records; prints one
line per row and `N passed, M failed`; stops the launcher (database dropped). Then the implementer writes the run's
output (no key, no ids) to `docs/intention/evidence/manager_live_check.md` (new).

### Files
New: `crates/testkit/examples/manager_live.rs`, `tools/manager_local/live.sh` (or a `live` branch in `run.sh`),
`docs/intention/evidence/manager_live_check.md`. Edited: `tools/manager_local/{run.sh, manager_local.py (pause helper),
read.py (--json), README.md}`, `crates/testkit/Cargo.toml` (the example entry, if examples are not auto-discovered).

### Core mechanisms
- A `TestApp::with_manager_transport(Arc<dyn ManagerHttp>)` path (added to testkit if `with_manager` cannot take a
  transport: Assumption) with `ReqwestManager` and the two loopback addresses; settings saved as the owner would.
- A host guard: the example wraps the transport and aborts the run on any URL whose host is not `127.0.0.1` — C6(b).

### Criteria (6 criteria, 15 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MG9·C1(a) | the scripted day, live | photographer `psm-test`; sessions `PSMT-01` (link from a supplier pick), `PSMT-02`; open 01, switch 02, back 01 (each after the previous answer, with input); publish 01 (fake shop; the outbox delivers); keep working 2 heartbeats; Sessions page; quit | after each step Manager's current activity (`GET …/activity`) names: task 01, task 02, task 01, non_task 01 with the reason, non_task 01, nothing, nothing | M-MG1, 09D §14.1 |
| MG9·C1(b) | what Manager booked | `read PSMT-01 PSMT-02` at the end | 01: Photography step `done`, working records for `psm-test` with minutes > 0, task `ready`; 02: a Photography step added and started (`started`), paused at the switch | M-MG1, §14.1 rows 01–02 |
| MG9·C2(a) | a new instance per launch | two runs of the launch reconciliation (`TestApp::kill_and_restart`) | two different `instanceId`s in Manager's activity owner; each run's first `sequence` is 1 and is accepted | M-MG3 |
| MG9·C2(b) | a retried `set` is harmless | the transport drops the first answer of a `set` (sent, answer discarded, the call reported as a timeout); our sender retries the same bytes | Manager answers the retry `unchanged` or `stale_ignored`; exactly one working record started for that change | M-MG3, MC-MG11 §5 |
| MG9·C3(a) | no task, unknown item | task work on `PSMT-04`; on a local item `PSMT-99` (not in Manager) | Manager answers 409 `NO_PHOTOGRAPHY_TASK` / 404 `ITEM_NOT_FOUND`; our next `set` is `non_task` and Manager's current is non-task with the reason | M-MG4, §14.1 row 04 |
| MG9·C3(b) | can't tell which item | an item `PSMT-01` with barcode `PSMA-02` | 409 `ITEM_REF_CONFLICT`; our `non_task` without item, description `photographing PSMA-02`, accepted | M-MG4 |
| MG9·C3(c) | stopped in Manager | while tracking `PSMT-01`, `manager_local.py pause PSMT-01 psm-test` (as a manager in Manager's app); the next heartbeat | Manager answers `ended` · `changed_in_manager`; no `set` from us for 3 heartbeats' worth of time with input; after Continue a `set` (`takeOver` true) is applied | M-MG4, §14.1 row 01 |
| MG9·C3(d) | another Mac | a second `TestApp` (another instance) opens `PSMT-02` for `psm-test` | the first instance's next heartbeat gets 409 `INSTANCE_SUPERSEDED`; its state `Superseded`; Track here takes it back | M-MG4, contract §6.6 |
| MG9·C4(a) | the mark on a never-worked step | `PSMT-05` correction first (below), then published from an instance that never tracked it | the completion carried `markTimeInaccurate: true`; `read PSMT-05`: step `done` and marked inaccurate | MC-MG13 §3 (owed probe, pending), M-MG2 |
| MG9·C4(b) | a worked step is not marked | `PSMT-03`: task work started then left (step `paused`); published from a second instance that never tracked it | the completion carried `markTimeInaccurate: false`; `read PSMT-03`: step `done`, **not** marked | MC-MG13 §3 (owed probe, paused), M-MG2 |
| MG9·C4(c) | a republish marks nothing earlier | republish `PSMT-01` from the second instance | answer `already_completed`; `read PSMT-01`: still not marked | MC-MG13 §3, card I1 |
| MG9·C5(a) | correction | `PSMT-05` before its publish; then `PSMT-01` twice | `NO_RECORDED_TIME` (`no_time`); `marked`; `already_marked` | 09D §8, §14.1 rows 01, 05 |
| MG9·C5(b) | search and pick | supplier search `PSMT`; pick `PSMT-01` | 5 hits; the item gets the `manager` link with Manager's `itemId` and barcode `PSMA-01` | M-MG6 |
| MG9·C6(a) | the evidence | the run's output | `docs/intention/evidence/manager_live_check.md` lists every row with PASS/FAIL, the date, Manager's commit (`git -C … rev-parse --short HEAD`) and our commit; no key, no worker id | 09D §14 |
| MG9·C6(b) | production untouched | the host guard over the whole run; Manager's repository status | zero calls to any host but `127.0.0.1`; `git status --short` of Manager's repository empty; `psm_local_manager` dropped | 09D §14, card 9 |

### Unit test commands
`tools/manager_local/run.sh live`

## Closing gate (once, after the last unit; master_plan_manager.md §8)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` ·
`cd apps/desktop && npm run typecheck` · `npm test`.

## Guide files (flow §7A)
- `docs/guide/05_working.md`: how to run the live check (`tools/manager_local/run.sh live`), what it touches (only the
  local Manager), where its evidence goes.
- `docs/guide/04_change_impact.md` §Tests and build: a change to the Manager adapter or the tracker → run the live check
  once before merge.

## Review mode
The reviewer reads the run's output in the handoff and the evidence file, and may run `tools/manager_local/run.sh live`
once if Docker is up. Also check by reading: the host guard aborts on any non-loopback host; no key or id is written to
the evidence; no file under Manager's repository changed.

## Manual try-out (the narrative is built from this)
1. Start Docker's Postgres and Redis for Manager as usual (they were up during planning).
2. `tools/manager_local/run.sh live` — about two minutes; it ends with `N passed, 0 failed`.
3. Open `docs/intention/evidence/manager_live_check.md`: one line per check, in words.
4. Optional, by hand: the try-outs of MG3, MG5, MG7 and MG8 on the dev app against `tools/manager_local/run.sh up`.

## Review log

- 2026-12-12 implement r1 (codex, BLOCKED): resumed the uncommitted U1 live-check example,
  launcher, readback and evidence; the Rust example built. The unit command
  `tools/manager_local/run.sh live` stopped before Manager startup because `os.chmod` on
  `~/.psm-local-manager/key` raised `PermissionError: [Errno 1] Operation not permitted` in
  this sandbox. Per the launch wrapper, no alternate key path or permission workaround was
  used. The existing 29-PASS evidence is from the prior interrupted session, not a new complete
  run. Added the planned guide and launcher documentation. Assumption: the prior run's files
  are a useful checkpoint, but MG9 stays NOT_STARTED until the unit command and closing gate
  can run. No production app file was changed.

### 2026-12-12 — review r1 (opus, pipeline-reviewer): APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED; checkpoints `f27250a3` (the unit, run blocked in the implementer's sandbox) and
`4b787e15` (the orchestrator's completion: a complete 29/29 run outside the sandbox, the closing gate, `cargo fmt --all`)
in `git log`; worktree clean.
**Perimeter.** `git diff --stat f27250a3^ 4b787e15` = the handoff's declared files exactly: `crates/testkit/
{src/test_app.rs, examples/manager_live.rs}`, `tools/manager_local/{run.sh, live.sh, manager_local.py, read.py,
README.md}`, the evidence, two guide files, the plan and the handoff. `git diff -w f27250a3 4b787e15` on the example is
line wrapping only. No app crate or UI file changed.
**Checks (Review mode).** The reviewer ran `tools/manager_local/run.sh live` once with `PSM_LIVE_EVIDENCE` set to a
scratch file, so the committed evidence was not rewritten. Result: **29 passed, 0 failed**, PSM_ROWS 25/0, 74 calls through the
host guard, Manager's repository status empty before and after (`944cb02c`), `psm_local_manager` dropped.
Changed input: `--server http://example.com` → "Refusing to run", exit 2. `cargo fmt --all -- --check` clean. The
orchestrator's closing stamp stands (build, `cargo test --workspace` 4412/0, clippy, typecheck, `npm test` 2206/307).
**Verified correct (by reading `manager_live.rs` against each row).**
- Host guard (C6(b)). Every Manager call goes through the injected transport: activity, completion, correction,
  search, pick, the wake calls and previews all use `self.http`. The guard parses the host and exits 3 with `PSM_ABORTED`
  before sending anything not on `127.0.0.1`. `main` refuses non-loopback addresses before any call. `live.sh` fails the row on a
  non-zero exit or `PSM_ABORTED`, and compares Manager's `git status --short` before and after.
- C1(a) compares the seven `GET …/activity` readings to the exact list. The completion must be `200 completed`. Exactly
  two heartbeats `unchanged`, and the quit sends nothing. C1(b) reads Manager's own tables (`read --json`). PSMT-01:
  one Photography step `completed`, records > 0, time > 0, credited only `psm-test`, task `ready`. PSMT-02: one step
  `paused`, credited `psm-test`.
- C2(a): both launches' first PUT is `set`, sequence 1, 200. Manager's `ownerInstanceId` differs between the launches and
  equals each sent `instanceId`. C2(b): the guard forwards the first `set`, then reports a timeout. The retry's body
  equals the dropped body byte for byte, Manager answers `unchanged`/`stale_ignored` (the row allows both), and exactly
  one working record exists, still `working`.
- C3(a)/(b): the exact status and code of the refusal, then a 200 `non_task` `set`. For C3(a), Manager's current
  activity carries the configured reason id. For C3(b), there is no item and the description is `photographing PSMA-02`.
  C3(c): Manager's own `transition_step_state` pauses the step (no UI automation, H5). The next heartbeat is
  `ended · changed_in_manager`, the state is `StoppedInManager`, and there is no PUT at all for 180 s with input. Continue
  sends a `takeOver` `set`, Manager answers 200, and the current task is PSMT-01 again. C3(d): 409 `INSTANCE_SUPERSEDED`,
  `Superseded`, then Track here makes this instance Manager's owner.
- C4(a)/(b)/(c): the sent `markTimeInaccurate` (true / false / false), Manager's answer (`completed` / `completed` /
  `already_completed`), and Manager's `recorded_time_marked_wrong` column read back (marked / not / not). C4(c) is read
  before the later PSMT-01 correction. C5(a): `NoTime` + `NO_RECORDED_TIME`, then `[Done+marked, Done+already_marked]`.
  C5(b): 5 PSMT hits; the stored `manager` link = the hit's `itemId`; barcode `PSMA-01`.
- C6(a): the evidence has every row, the date and both commits. A scan finds none of the state file's key, reason id or
  worker ids. The reviewer's id-pattern scan of both evidence files is empty.
**Assumptions.** The test helper `with_manager_transport` is inside the plan's Core mechanisms. The prior session's
29-PASS output was superseded by the orchestrator's complete run. The PSMT-05 reference was stored from an `open`
status read before the correction. None contradicts 09D. The last one shows that the app offers no correction for a
never-worked, unpublished item (note 1; told to the owner in the narrative).
**H1–H8.** Hold. No app code changed. The publish runs through `confirm_as_shown` on the fake shop (H1). Fake RAWs are
written only in the test app's temp capture root (H2). There is no pixel or UI automation (H3, H5). The test helper lives
in testkit, not core (H7, H8). No production Manager, wake service or Shopify was called.
**Notes (backlog_manager/MG9_live_check.md).** (1) No correction is offered for a never-worked, unpublished item.
(2) C3(c) runs on PSMT-01 before the scripted day. (3) Two lenient checks (C5(b) status cross-check, C4(b) `paused`
precondition). (4) The Review log lacked the orchestrator's completion.
