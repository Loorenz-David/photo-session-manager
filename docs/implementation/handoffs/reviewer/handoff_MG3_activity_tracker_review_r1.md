---
plan: MG3_activity_tracker
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: OWNER_DECISIONS_PENDING
date: 2026-12-12
actor: opus (pipeline-reviewer)
---
# Review: MG3_activity_tracker, round 1: APPROVED_WITH_NOTES

First review of the milestone (4 units, 25 criteria, 68 rows). Process authority: `docs/process/flow.md` (no mutation
probes, blocking only B1–B4).

**Gate.** The plan's Tracker line read `IMPLEMENTED`. Checkpoints U1 `d816d82f`, U2 `85acf1c5`, U3 `5a0508fe`, U4
`97bad952` and close `7a4d17f1` are all in `git log`. Working tree clean at start. Passed.

## Verified correct
- **Perimeter.** `git diff --stat d816d82f^ 7a4d17f1` = the handoff's declared files, plus the runner's prompt and
  state files. `crates/infra/src/sqlite/session_delete.rs` is the disclosed deviation and is justified by
  `master_plan_manager.md` §4.4. `apps/desktop/src/services/events.ts` is unchanged, as disclosed. The declared
  additions to existing tests (`first_read: false` at three call sites; p01 table list; cr32; quit steps) are all
  present. Nothing extra or missing.
- **Checks (Review mode, run once each, in sequence, never in the background).**

  | Command | Result |
  |---|---|
  | `cargo test -p psm-testkit --test suite -- manager::` | 91 passed |
  | `cargo test -p psm-core --lib work` | 10 passed |
  | `cargo test -p psm-testkit --test suite -- h1_remote_record h3_bring_back cr23_session_actions a17_delete_session p01_storage_identity cr32_query_plans` | 118 passed |
  | `npx vitest run src/features/manager src/lib/query` | 8 files / 47 passed |

  The implementer's closing stamp (full workspace suite, clippy, fmt, typecheck, `npm test` 2153) stands: the tree is
  unchanged since `7a4d17f1`, and the one red test was fixed and re-run.
- **D and inputs (C1–C5).**
  - `desired`: Off first; Nothing for no item, idle or Pending; Task or Published from `published`. The fallbacks are
    keyed by (item id, item reference), so a SKU edit or a relaunch forgets them.
  - `published`: the C3(a) seven-case table is asserted exactly.
  - The tracked session comes only from `target()`: the window reports and `tell_the_mac` (phone origin only), applied
    in arrival order. A session whose row is gone becomes none with `Deleted`.
  - Idle is timed on `mono`. A lock or sleep forces idle until the next signal. A photo counts as a signal only for the
    tracked item.
  - The tracker never reads `active_session_id` (grep).
  - The shop-pictures fact is set only when `first_read` is true, for `origin='linked'` with at least one picture, and
    only if it is still NULL. The backfill runs only in the step that adds the column. Refresh passes `false`.
- **The sender (C6–C11).**
  - Each tick sends at most one request, under the lane lock. The memory lock is released during the HTTP call, which
    is why commands never wait (C24(b)).
  - The sequence is taken when a request is built. Coalescing compares against the last `set` built.
  - `takeOver` is true when any folded cause is a photographer action, or the refused request's value is carried. It is
    forced to `false` for the launch and for the takeover-window replacement. It is `true` only for a `set` that clears
    a latch (caused by a clearing cause) and for the farewell (book §1, §9).
  - A retry is the stored `ActivityRequest`, so the bytes are the same, at 1, 2, 4, 8, 16, 30 s. It is dropped when D
    moves. The takeover window is 60 s from the build.
  - A heartbeat goes 60 s after the last send, only with an applied activity, no pending `set` and no latch. A failed
    heartbeat is dropped.
- **Answers (C12–C18)** follow the 09D §6.4 table row by row:
  - reconcile to `current`; `stale_ignored` sends again only when `current` differs from D;
  - `connection_lost` → Resumed plus a recovery `set`;
  - `changed_in_manager` and `INSTANCE_SUPERSEDED` latch, cleared only by Window, Phone, Continue or Photographer (not
    by leaving idle or a publish), as in MC-MG11 §8;
  - `completed` → published-item work;
  - task refusals → `non_task` with every identifier; ambiguous item → no item, plus the description and the
    `work.item_unclear` log line;
  - 401, worker, reason and `INVALID_REQUEST` refusals → Off until the next save, logged once (the request-shape line
    holds field names only);
  - `Not Found` → NotReady with no timer;
  - accepted task work is recorded only for this instance, kind task, and the request's own `sessionRef`;
  - the photographer pair is sent only when something was reported for the old worker.
- **Launch and quit (C19–C20).**
  - Launch: a `GET` (`user`), then one `set` of D with `takeOver: false`. A failed `GET` sends nothing, retries nothing
    and wakes nothing.
  - Quit: retries and heartbeats are abandoned. One `set` nothing goes out only with an applied activity and no latch.
    The 2 s bound is measured with a real blocking transport. The `work` quit step is present.
- **Window and lanes (C21–C25).**
  - The target is reported before the activatable gate, the first value after mount included. A follow is not reported.
  - The input signal fires on the leading edge, then at most once per 15 s.
  - The lane thread starts only with `run_startup` and is joined within the bound.
  - The screen-lock and sleep observers only call `idle_now`.
  - `work_changed` re-reads every kept `['work', …]` query once.
- **Review-mode reading checks.**
  - No `sleep`, timer or debounce in `services/work/`. The quit's `recv_timeout` is its 2 s deadline, not a timer.
  - Every `take_over` comes from the cause set (or the book-fixed farewell, launch and quit values).
  - Launch and quit call neither `join` nor any wake port.
  - No log line prints a body or the key.
- **Tests.** I read every row's test, or a sample per unit plus each core mechanism. Each asserts the exact outcome at
  the row's boundary (call shapes, bodies, sequences, states, rows, timings) and would fail on a wrong one. None asserts
  the fixture or accepts several outcomes. None is implementation-coupled under the over-engineering test.
- **Hard constraints H1–H8.**
  - Activity writes to Manager are the ratified 09D behaviour behind the switch, so H1 is not engaged.
  - H6 holds: C24(a), with Manager off, missing or refusing.
  - H7 holds: core names no Manager wire words (MG1 test), and the supplier link constant lives in infra.
  - H8 holds: commands are thin (`spawn_blocking` to the service), and the observers only record.
  - Secrets: the key is never logged. Live services: the fake Manager only.
- **Assumptions.** None contradicts 09D. Assumptions 1–7 are within the plan's open details and the delegated choices.
  Assumption 8 is the owner card below.

## Findings
None blocking (no B1–B4). No `production`, `verification` or `plan` finding requires a fix cycle.

## Notes written to backlog
In `docs/implementation/backlog_manager/MG3_activity_tracker.md` (the plan's named file for reviewer notes):
1. A crash relaunch stays superseded until the photographer changes session or presses Track here. P4 contradicts
   09D §6.5's "a `current` left from a crash is thereby stopped" for the same Mac. Owner card below.
2. Input in the "Search this photo" window is not an activity signal. WR.2 mounts `useWorkInput` in `App.tsx` only,
   while MC-MG9 §1 (a) says "any window of the app". The plan was followed as written. Route: plan / MG5.
3. The quit `set` waits behind an activity call already in flight (Assumption 3). It is bounded and rare.
4. MG2's note on the Settings page keeping its own copy of the last Test connection answer is still open, and MG3's
   401 → Off makes it reachable. Route: MG5.
5. `Store::set_work_ref` has no production caller yet. Check in MG7 that the status, completion and correction answers
   call it.

**Lessons for the plans.**
- WR.2 should name every window that renders the app's own pages, to match MC-MG9 §1 (a).
- A probe whose answer contradicts a book sentence (P4 vs 09D §6.5) should be carried to the owner when planning, not
  found at review.

**Carry-forward dispositions.**

| Note | Destination |
|---|---|
| 1 | owner card → planner fold-back into 09D §6.5 and MC-MG11 §4, MG4 or MG5 if (b) |
| 2 | MG5 plan (or a small follow-up) |
| 3 | MG9 live check |
| 4 | MG5 |
| 5 | MG7 review |

**Write perimeter of this session:**
- `docs/implementation/plans/MG3_activity_tracker.md`: the Tracker line and the Review log entry;
- `docs/implementation/backlog_manager/MG3_activity_tracker.md` (new);
- `docs/implementation/narratives/MG3_activity_tracker.md` (rewritten from the planning draft);
- this handoff.

No production or test file was touched, no probe was applied, and no database or state was changed. No commits.

## ⚠ OWNER DECISIONS REQUIRED (1)

**Question:** After a crash, should this Mac take back its own leftover time at relaunch: (a) no, as now, or (b) yes, when the leftover is this Mac's own?
**Story:** The app crashes while you shoot PSMT-01. You restart it within a minute and it reopens PSMT-01. Manager still holds the crashed copy's time and refuses the new one as "another device". You keep shooting for 40 minutes: none of it is booked until you open another session or press Track here.
**Branches:** (a) keep: after a crash you open a session or press Track here (visible once the indicator arrives). (b) The Mac remembers its last launch and silently takes back only its own leftover. Another Mac is never disturbed.
**Recommendation:** (b). A crash is not another device, and the photographer shouldn't have to notice.
**On silence:** stays (a). Nothing else waits on it.
**Trace:** 09D §6.5, MC-MG11 §4 and §8, probe P4; MG4 or MG5.
