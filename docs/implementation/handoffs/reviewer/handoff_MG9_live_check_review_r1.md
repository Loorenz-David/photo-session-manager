---
plan: MG9_live_check
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-12
actor: opus
---
# MG9 — Live check against a local Manager: review r1

**Verdict: APPROVED_WITH_NOTES.** There are no blocking findings (B1–B4). Four notes are in the backlog.

## Verified correct
- **Gate.** The plan's Tracker line is IMPLEMENTED. Both checkpoints are in `git log`: `f27250a3` (the unit) and
  `4b787e15` (the orchestrator's completion). The worktree was clean.
- **Perimeter.** `git diff --stat f27250a3^ 4b787e15` matches the handoff's declared files exactly:
  - `crates/testkit/src/test_app.rs` and `crates/testkit/examples/manager_live.rs`;
  - `tools/manager_local/{run.sh, live.sh, manager_local.py, read.py, README.md}`;
  - `docs/intention/evidence/manager_live_check.md`, `docs/guide/{04_change_impact,05_working}.md`, the plan and the
    handoff.

  No app crate or UI file changed. `git diff -w` of the second checkpoint on the example is line wrapping only.
- **Checks (Review mode).** The reviewer ran `tools/manager_local/run.sh live` once with
  `PSM_LIVE_EVIDENCE=/tmp/mg9-review/evidence.md`, so the committed evidence is unchanged. Results:
  - **29 passed, 0 failed** (PSM_ROWS 25 0);
  - 74 calls went through the host guard, none elsewhere;
  - Manager's repository (`…/ManagerBeyo-app/backend`, `944cb02c`) had an empty status before and after;
  - `psm_local_manager` was dropped.

  Other checks:
  - Changed input `--server http://example.com` → "Refusing to run…", exit 2.
  - `cargo fmt --all -- --check` is clean.
  - An id-pattern scan of both evidence files is empty.
  - The orchestrator's closing stamp stands: `npm run build`, `cargo test --workspace` 4412/0, clippy, typecheck,
    `npm test` 2206/307. Nothing contradicts it.
- **Rows.** Each of the 15 rows is checked at its boundary: Manager's `GET …/activity`, the wire bodies the app sent,
  and Manager's own tables read by `read --json`. Each comparison is exact, so a wrong outcome fails it. Details per row
  are in the plan's Review log. In short:
  - C1: the seven readings of the current activity, the completion `completed`, two `unchanged` heartbeats with nothing
    sent at quit, and both steps' state, records and credit.
  - C2: the first `set` of each launch has sequence 1 and is applied; the two `instanceId`s differ and match Manager's
    owner. The retry is byte-identical, and exactly one working record exists.
  - C3(a)–(d): the exact refusal codes and statuses, and the `non_task` fallback with the reason or the description.
    For C3(c), Manager's own step command pauses the step, the answer is `ended · changed_in_manager`, there is no PUT
    for 180 s with input, and Continue sends `takeOver`. For C3(d), the answer is `INSTANCE_SUPERSEDED`, the state is
    `Superseded`, and Track here gives ownership back.
  - C4(a)–(c): the sent `markTimeInaccurate` true/false/false, and Manager's mark column read back as marked/not/not.
  - C5: `NO_RECORDED_TIME`, then `marked` and `already_marked`; 5 hits; the link is Manager's `itemId`; the barcode is
    `PSMA-01`.
  - C6: the evidence lists every row, the date and both commits, with no key, reason id or worker id. The guard covers
    every Manager call: activity, completion, correction, search, pick, wake and preview all go through `self.http`.
    It aborts before sending to any host but `127.0.0.1`.
- **Assumptions.** None contradicts 09D. In plain words:
  - A test-only helper lets the test app use the real Manager connection.
  - The earlier interrupted run was replaced by one complete run.
  - The run stores PSMT-05's Manager reference from an `open` status read before pressing the correction. MC-MG13 §2
    lists that read as a source. This shows that the app offers no correction for a never-worked, unpublished item
    (note 1, and told to the owner in the narrative).
- **H1–H8.** All hold:
  - No app code changed.
  - The fake-shop publish goes through `confirm_as_shown` (H1).
  - Fake RAWs are written only in the test app's temp capture root (H2).
  - There is no pixel work and no UI automation; the pause uses Manager's service code (H3, H5).
  - The helper is in testkit (H7, H8).
  - No production Manager, wake service or Shopify was called, and no secret reached a file.
- **Guide.** `05_working.md` and `04_change_impact.md` §Tests and build describe the live check as the plan asks.

## Findings
None blocking.

## Notes written to backlog
These are in `docs/implementation/backlog_manager/MG9_live_check.md`, with a pointer line in
`docs/implementation/backlog.md`:
1. The correction is not offered for a never-worked, unpublished item, because no reference is stored. The PSMT-05
   scenario is reached only because the run stores the reference itself.
2. The run does C3(c) on PSMT-01 before the scripted day, so C1(b)'s PSMT-01 records include that earlier time. The
   outcome still holds.
3. Two lenient checks: C5(b)'s status cross-check runs only when the read answers, and C4(b) does not confirm the step
   is `paused` before the publish.
4. The plan's Review log had no line for the orchestrator's completion of the sandbox-blocked unit. This review's
   entry records it.

## Write perimeter (this session)
- `docs/implementation/plans/MG9_live_check.md`: the Tracker line, and the Review log entry review r1.
- `docs/implementation/narratives/MG9_live_check.md` (new).
- `docs/implementation/backlog_manager/MG9_live_check.md` (new) and one line appended to
  `docs/implementation/backlog.md`.
- This handoff.
- Outside the repo: `/tmp/mg9-review/{run.out, evidence.md}` (scratch). The live run also started and stopped its own
  local Manager, writing and then removing `~/.psm-local-manager/{up.json, state.json}` and the `psm_local_manager`
  database.
- No production code, no probes, no commits.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
