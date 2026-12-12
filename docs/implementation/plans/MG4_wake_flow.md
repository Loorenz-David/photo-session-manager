---
phase: MG4_wake_flow
title: Waking Manager — one shared wake flow per app (wake, status every retry_after_seconds, SLEEPING, READY, FAILED with Try again, 429/5xx wait 5 s, 403/404 stop, unknown version, 15 minutes), who may join and who never wakes, re-sending the same bytes after READY, no automatic re-wake, and no timed calls
difficulty: high
projection: no
depends_on: [MG3_activity_tracker]
blocked_on: none
---
# MG4 — The wake flow (book `09D` §6.7, MC-MG7, MC-MG15, MC-MG16; wake addendum §2–§5; M-MG7)

**Tracker:** APPROVED (2026-12-12, opus, review r1 APPROVED_WITH_NOTES: perimeter = the declared paths over `8811a9da^..c3671cff` (U1, U2, close); Review mode green (`manager::` 121, core `work` 10); implementer's full-suite stamp stands; all 30 rows have a boundary test that fails on a wrong outcome; one `WakeFlow` (`Inner.wake`), `join` only from `set`/heartbeat/Test, launch/quit/lists never reach it, every wait on `mono`; H1–H8 hold; no assumption contradicts 09D or the wake addendum; 0 owner cards; 4 backlog notes in `backlog_manager/MG4_wake_flow.md`; handoff_MG4_wake_flow_review_r1.md)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
When Manager sleeps, the photographer's calls wake it, once: one `WakeFlow` per app (WJ), joined by a `set`, a
heartbeat and Test connection here (search and correction join in MG6), never by the launch, quit, Settings' lists or
the outbox. After `READY` each waiting call is re-sent with its same bytes. A failed or slow wake never knocks again by
itself (R-MG6). MG3's interim (asleep retried like a 5xx) is replaced.
**Not here:** the indicator's look (MG5; this milestone sets `TrackerState::Waking { phase }` etc.); search and
correction joiners (MG6); the outbox's asleep wait (MG7).

## How to work this plan (flow.md §10, master_plan_manager.md §3)
One runner phase of 2 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `MG4·C<n>(<row>)`. Tests are named after their row (`mg4_c3a_<slug>`).
- **Open details:** book `09D` §6.4, §6.7, §10A MC-MG15, R-MG6; wake §2–§5 (§3.7's pseudocode is explanatory);
  `master_plan_manager.md` §5 TK, AD.5, WJ; then the smallest option. Record each under **Assumptions** in the Review log.
- §3's Perimeter rule applies. **Declared re-derivations:** `MG1·C13(c)` (`mg1_c13c_…`: asleep Test connection) now
  expects `waking` and a flow; `MG3·C9(d)` (`mg3_c9d_…`: asleep retried) now expects the wake flow (C1 below). Each
  keeps its input and changes only the expected outcome; listed in the handoff.
- **Never in the suite:** the network, production's wake service. Wake answers are scripted on the fake (`WAKE` host);
  every row names its script.
- **Test homes:** `crates/testkit/tests/suite/manager/{mg4_wake.rs, mg4_joiners.rs}`.
- **Reviewer notes** go to `docs/implementation/backlog_manager/MG4_wake_flow.md`.
- **Implementer:** the runner default (Codex; Claude Opus when Codex is out). The plan sets no `implementer:` key.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The flow: status machine, phases, FAILED / Try again, 429 and 5xx, refused, unknown, 15 minutes | 6 | 14 | yes (core, desktop command) |
| U2 | Joiners: who waits, re-send after READY, replacement, non-joiners, no re-wake, headers, the quiet hour | 7 | 16 | yes (core) |
| **Total** | | **13** | **30** | |

## Read first (whole milestone)
- `master_plan_manager.md` §4.1 (`WakeStatus`, `WakeError`, `TrackerState`), §4.6 (`work_wake_retry`,
  `work_test_stop`), §5 TK, AD.5, WJ.
- Book `09D` §6.4 (the last three rows), §6.5 (launch never wakes), §6.7, §10A MC-MG11 §3, MC-MG15, MC-MG16, R-MG5,
  R-MG6; wake §1–§5 (the §5 test table: 13 rows; this milestone carries 12 of them; row 3's search half is MG6·C3(b),
  the outbox row MG7·C13(b)).
- Code: `crates/core/src/services/work/{mod.rs, tracker.rs}` (MG3); `crates/integrations/src/work/manager/mod.rs`
  (`wake`, `wake_status`, MG1); `crates/testkit/src/fake_manager.rs` (wake scripts).

## What planning found (verified, 2026-12-11)
- "Still waiting" for a `set` (MC-MG15 §2) and "a newer `set` replaces an older waiting one" (§6.7) together mean: while
  a `set` waits in a wake, a change of D replaces it at once (a new `set`, built when D changes, waits in its place);
  MG3's coalescing (wait until the sender is free) applies to a `set` in flight or waiting for a retry, not to one
  waiting in a wake. **WJ.4 (planner rule):** a `set` naming nothing never joins a flow (if it gets `Asleep`, or
  replaces a waiting `set`): a sleeping Manager has already stopped all time (its sweeper; the same reasoning as 09D
  §6.5's launch rule), so the applied activity becomes null and nobody waits — which is §6.7's "the flow stops when
  nobody waits (session left)".
- Test connection needs a way to stop waiting when its page closes (MC-MG15 §2): `work_test_stop` (new command,
  ACTION), called by the Settings page on unmount (the page itself is MG2's; one line added there, declared).

## Unit 1 — The flow

**Unit id:** `MG4·U1` · **Rows:** MG4·C1–C6 · **Changes app files:** yes

### Goal
`services/work/wake.rs` `WakeFlow` (WJ.1–WJ.3): start, status checks at `retry_after_s`, the state machine of wake §3.5,
its end outcomes, the `TrackerState` it shows, Try again.

### Files
New: `crates/core/src/services/work/wake.rs`, `crates/testkit/tests/suite/manager/mg4_wake.rs`. Edited:
`crates/core/src/services/work/{mod.rs, tracker.rs}`, `apps/desktop/src-tauri/src/{commands/work.rs (work_wake_retry,
work_test_stop), lib.rs}`, `apps/desktop/src/services/work.ts`, `readGuard.ts`, bindings (generated),
`apps/desktop/src/features/manager/ManagerPage.tsx` (one `useEffect` cleanup calling `workTestStop`; declared).

### Core mechanisms
- The status machine (wake §3.5) over `mono` (TK.1): `Starting` → next check at `+retry_after_s`; `Sleeping` → wake
  again; `RateLimited` → next check `+5 s`; `Ready` → re-send (U2); `Failed`, `Refused`, `Unknown`, 15 min → end and
  bar (MC-MG15 §4) — C1–C6.

### Ordered tasks
1. `WakeFlow { started_mono, next_at, joiners, barred: Option<Bar> }`, `Bar { Failed, Other }`; `join`, `tick`,
   `retry` (Try again).
2. `TrackerState::Waking { phase }` while running (the tracker shows it when a `set` or heartbeat waits); end states
   `WakeFailed { needs_operator }`, `WakeTooLong`, `WakeRefused` (Settings error), `Unavailable` (unknown).
3. `work_wake_retry`, `work_test_stop`; services; bindings.
4. Replace MG3's interim; re-derive the two declared rows.
5. Tests C1–C6.

### Criteria (6 criteria, 14 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MG4·C1(a) | one flow, then the same `set` | applied nothing; `target(A)` + input; the `set` answered 502 `<html>Bad Gateway</html>`; wake script `STARTING` (retry 3); status `STARTING`, `STARTING`, `READY`; then the `set` answered 200 | calls: `set`, `POST /system/wake`, `GET /system/status` at +3 s, +6 s, +9 s, then the `set` with identical bytes (same `sequence`); exactly one `POST /system/wake` | wake §5 row 1, MC-MG15 §3, M-MG7 |
| MG4·C1(b) | phases shown | the same with status phases `DATABASE`, `SERVER`, `APPLICATION`, `HEALTH_CHECK`, `null` | `work_state` phase after each check: `Database`, `Server`, `Application`, `HealthCheck`, none; then `Tracking` after the 200 | 09D §6.7, wake §3.4 |
| MG4·C2(a) | SLEEPING then STARTING | wake answers `SLEEPING`, the next wake `STARTING`, status `READY` | two `POST /system/wake`, then one status check, then the `set` | wake §5 row 5 |
| MG4·C2(b) | asleep again mid-flow | status `STARTING`, then `SLEEPING`, then (after the new wake) `READY` | a second `POST /system/wake` after the `SLEEPING` status; one flow throughout (one `work.wake start` log line) | wake §3.5 |
| MG4·C3(a) | FAILED with an operator | status `FAILED` with `needs_operator: true` | no further status call; state `WakeFailed { needs_operator: true }`; 30 min of ticks with heartbeats due, the `set` retries due and input → zero calls | wake §5 row 6, MC-MG15 §4, R-MG6 |
| MG4·C3(b) | only Try again | then `target(B)` (a photographer-caused `set`); then `work_wake_retry()` | `target(B)`: no call (barred until Try again); Try again: `POST /system/wake` and the flow runs, the `set` naming B waits in it | MC-MG15 §4 |
| MG4·C4(a) | 429 on status | status 429, then `STARTING`, then `READY` | the check after the 429 comes 5 s later; then normal | wake §5 row 7 |
| MG4·C4(b) | the wake service fails | `POST /system/wake` scripted `Hang`; then `STARTING` on the next wake | next attempt 5 s later; the flow continues | wake §3.5, AD.5 |
| MG4·C5(a) | 15 minutes | status `STARTING` (retry 3) for ever | at 15 min (mono, from the first wake) the flow ends; state `WakeTooLong`; no status call after | wake §5 row 8, MC-MG15 §5 |
| MG4·C5(b) | after too long | then: retries and heartbeats due; then `target(B)` | the first make no call; `target(B)` (`takeOver` true) sends its `set` and, if asleep again, starts a new flow | MC-MG15 §4, R-MG6 |
| MG4·C6(a) | refused wake address | `POST /system/wake` answered 403 (and, separately, 404) | the flow ends; state `WakeRefused`; Settings → Manager's status (`work_settings_get`) carries `wake_refused` | 09D §6.7, AD.5 |
| MG4·C6(b) | unknown version or state | status `{"version":2,"state":"READY"}`; separately `{"version":1,"state":"DOZING"}` | the flow ends; state `Unavailable` | wake §5 row 13 |
| MG4·C6(c) | the key never goes to the wake address | every wake and status call of C1–C6 | `key_sent: false`, host `wake.test`, no `X-Beyo-Activity` | MC-MG16, M-MG12 |
| MG4·C6(d) | Try again from a command | `work_wake_retry` while no flow is barred | no call (nothing to retry) | MC-MG15 §4 |

### Unit test commands
`cargo test -p psm-testkit --test suite -- manager::mg4_wake::`

## Unit 2 — Joiners

**Unit id:** `MG4·U2` · **Rows:** MG4·C7–C13 · **Changes app files:** yes

### Goal
MC-MG15 §1–§4 with WJ.4: who joins, who stays waiting, the re-send after `READY` (up to 3 times 3 s apart on
502/503/504), a newer `set` replacing a waiting one, the non-joiners, Test connection waking, and the wake §5 header and
quiet-hour rows.

### Files
New: `crates/testkit/tests/suite/manager/mg4_joiners.rs`. Edited: `crates/core/src/services/work/{wake.rs, tracker.rs,
mod.rs (test)}`.

### Core mechanisms
- `Joiner` set and its "still waiting" predicate per kind (MC-MG15 §2, WJ.4) — C9.
- Re-send loop after `READY` (MC-MG15 §3) — C7.

### Ordered tasks
1. Joining from the tracker (`set`, heartbeat) and from `test()`; `WorkService::test()` returns `waking` at once when
   it joins; its answer after `READY` lands in the settings status (`work_changed`).
2. Replacement and WJ.4.
3. Non-joiners: launch `GET` and `set`, quit `set`, lists (already never wake: assert).
4. Tests C7–C13.

### Criteria (7 criteria, 16 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MG4·C7(a) | after READY, one 502 | flow `READY`; the re-sent `set` answered 502 once, then 200 | the `set` sent again 3 s later with the same bytes; one `POST /system/wake` in total | wake §5 row 9, MC-MG15 §3 |
| MG4·C7(b) | after READY, still 502 | the re-sent `set` answered 502 four times | 3 re-sends 3 s apart after the first; then the MC-MG11 §6 schedule (1 s, 2 s …) with no new `POST /system/wake` | MC-MG15 §3 |
| MG4·C8(a) | one flow for many | heartbeat due and `work_test()` together, both answered 503; wake `STARTING`, status `READY`; both answered 200 | one `POST /system/wake`; after `READY` the heartbeat's bytes once and the Test call once; `work_test()` returned `waking` immediately; the settings status then `connected` | wake §5 row 3 (heartbeat part), MC-MG15 §1 |
| MG4·C8(b) | a newer `set` replaces the waiting one | `set` A waiting in a flow (`STARTING`); `target(B)`; `READY` | after `READY` only `set` B is sent (a new sequence, built at the change); A's bytes never again | 09D §6.7, MC-MG11 §3 |
| MG4·C8(c) | `stale_ignored` after READY | the re-sent `set` answered `stale_ignored` with `current` = A | success; state `Tracking` A; no further `set` | wake §5 row 2, 09D §6.7 |
| MG4·C9(a) | leaving the session ends the flow | `set` A waiting (`STARTING`); `target(None)` | no `set` nothing joins (WJ.4); nobody waits → the flow ends (`work.wake end outcome=nobody`); no status call after; applied = null | 09D §6.7, MC-MG15 §2, WJ.4 |
| MG4·C9(b) | Test connection's page closes | only Test waiting; `work_test_stop()` | the flow ends at the next tick | MC-MG15 §2 |
| MG4·C9(c) | switching off ends it | `set` A waiting; `work_settings_save({ enabled: false })` | the flow ends (D is Off); the switch-off `set` nothing does not join | MC-MG15 §2, MC-MG11 §1 |
| MG4·C10(a) | heartbeat waits without being re-sent | applied A; heartbeat answered 504; flow to `READY` | after `READY` no extra heartbeat is sent at once; the next heartbeat goes 60 s after the last request sent | MC-MG15 §2 |
| MG4·C10(b) | no heartbeat while a flow runs | applied A, a `set` B waiting in a flow for 3 min | zero heartbeat calls during the flow | 09D §6.7 |
| MG4·C11(a) | non-joiners never wake | asleep (503) answers to: the launch `GET`; the launch `set`; the quit `set`; `work_workers`; `work_pause_reasons` | zero calls to `wake.test` | MC-MG15 §1, M-MG7 |
| MG4·C11(b) | non-asleep answers never wake | a `set` answered 401; 404 `Not Found`; 409 `INSTANCE_SUPERSEDED`; 422 `INVALID_REQUEST` | zero calls to `wake.test` | wake §5 row 10 |
| MG4·C12(a) | Test connection wakes | key set; `work_test()` answered `Hang`; wake `STARTING`, status `READY`; Test answered 200 | `work_test()` → `{ result: "waking" }` at once; after `READY` the settings status `connected` | 09D §4, MC-MG15 §1 |
| MG4·C12(b) | barred after FAILED | a flow ended `FAILED`; `work_test()` answered 503 | no new flow (`waking` not returned; result `network` with detail `Manager couldn't start`) until `work_wake_retry` | MC-MG15 §4 |
| MG4·C13(a) | headers over a session | the scripted day of MG3·C6(a) with one wake in it, plus `work_test`, `work_workers`, `work_pause_reasons` | every activity call `user`; `work_test` `background`; lists `user`; wake calls none | wake §5 row 11, MC-MG16 |
| MG4·C13(b) | the quiet hour | `set` nothing answered `paused`; 60 min of ticks (1 s) with the window open and no input | zero calls to the fake (any host) | wake §5 row 12, M-MG7, R-MG5 |

### Unit test commands
`cargo test -p psm-testkit --test suite -- manager::mg4_joiners:: manager::mg4_wake:: manager::mg1_settings::
manager::mg3_sender::`

## Closing gate (once, after the last unit; master_plan_manager.md §8)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` ·
`cd apps/desktop && npm run typecheck` · `npm test`.

## Guide files (flow §7A)
- `docs/guide/02_architecture.md` §Manager: the wake flow (one per app, joiners, the re-send, bars).
- `docs/guide/03_rules_and_principles.md` §Hard constraints: no timed calls to Manager (only heartbeats while an
  activity runs, status checks while a wake runs, the outbox's backoff); who may wake; a failed wake never wakes again
  by itself.
- `docs/guide/04_change_impact.md`: row **The wake flow ↔** every caller that joins (`set`, heartbeat, Test connection;
  search and correction from MG6); what breaks: night wake storms, time lost after a wake; tests `manager::mg4_*`.

## Review mode
The reviewer runs, once: `cargo test -p psm-testkit --test suite -- manager::` · `cargo test -p psm-core --lib work`.
The implementer's full-suite stamp stands. Also check by reading: one `WakeFlow` value in `WorkService` (no second
instance, no per-caller flow); the launch, quit, lists and outbox paths have no reference to `join`; every waiting
duration is compared against `mono`.

## Manual try-out (the narrative is built from this)
With the local Manager up and the dev app configured as in MG2 (wake address `http://127.0.0.1:8766`, the launcher's
wake stub):
1. Open the `PSMT-01` session and click in the window: `tools/manager_local/run.sh read PSMT-01` shows it working.
2. In a second Terminal: `tools/manager_local/run.sh sleep` — the local Manager stops as if asleep.
3. Wait a minute (the next heartbeat finds it asleep). The launcher's log shows the wake stub receiving a wake, then
   status checks; the local Manager starts again by itself; `read PSMT-01` shows it working again.
4. `sleep` again, then go back to the Sessions page: nothing wakes Manager (the launcher's log shows no wake).
5. Settings → Manager → **Test connection** while asleep: it says **Starting Manager…**, then **Connected**.

## Review log

### 2026-12-12 — implement r1 (Claude Opus via the runner)
**Built.** `services/work/wake.rs`: one `WakeFlow` in the tracker's memory (`Inner.wake`), `Joiner { Set(seq), Heartbeat,
Test }`, `Bar { Failed, Other }`, the status machine `WakeFlow::answer` over `mono` (wake once at start, status after
`retry_after_s`, `SLEEPING` → wake again, 429/5xx/time-out → same call +5 s, `READY` → release, `FAILED` → `Bar::Failed`,
403/404 → refused, unknown → unavailable, 15 min from the first wake → too long), `still_waiting`, `wake_turn`,
`test_turn`, `wake_retry` (Try again), `test_stop`. Tracker: `Hold { Free, Wake, Resend(n), Woken }` on the pending `set`;
asleep `set` → joins (or parks under a bar), after `READY` re-sent with its stored request up to 3 more times 3 s apart,
then MC-MG11 §6 without a new wake; a newer `set` replaces a waiting one and waits (WJ.5); a `set` naming nothing never
waits (WJ.4); no heartbeat while a flow runs or a bar holds; asleep heartbeat joins; MG3's interim (asleep retried) is
gone. `WorkService::test` joins and answers `waking`; Settings' status carries `wake_refused` and `The wake address was
refused (<n>)`. Commands `work_wake_retry`, `work_test_stop` (ACTION), bindings, `services/work.ts`, read guard,
ManagerPage's unmount cleanup. Guide 02/03/04. Lane turn: tracker request → flow call → (after `READY`) re-sends.
**Assumptions.** (1) After `READY` a waiting heartbeat is not re-sent; MG4·C8(a)'s "the heartbeat's bytes once" is read as
one heartbeat naming the same activity, on its rhythm (60 s after the failed one), as MC-MG15 §2 and MG4·C10(a) say.
(2) While a flow runs (or `FAILED` bars it) a `set` naming nothing is not sent at all (WJ.4, "it replaces a waiting
`set`"): leaving the session and the switch-off farewell are done at once, applied = null. (3) Under any bar no heartbeat
and no retry leaves; under `FAILED` no new `set` leaves either (it waits parked; Try again starts the flow with it); under
the other bars a new `set` may leave, and only one with `takeOver`, or Test connection, may start a flow; any non-asleep
Manager answer lifts the other bars. (4) R-MG4's 60 s takeover window also applies to a `set` waiting in a flow: it is
replaced by a `takeOver: false` `set` that waits in its place. (5) A started flow always sends its first wake (Try again
with nobody waiting sends one wake, then ends `nobody`). (6) Test connection always makes its own call, also while a flow
runs; a flow ending without `READY` while it waits gives it `network` with that end's text (`Manager couldn't start`,
`Manager is taking too long to start`, `The wake address was refused (<n>)`, `Manager unavailable`); still asleep after
its 3 re-sends → `Manager did not answer`; `work_test_stop` clears a stored `waking` to untested. (7) The indicator shows
`Waking` only while a `set` or heartbeat waits; a bar's end state shows app-wide while the bar holds. (8)
`WakeError::Unavailable` (other status, unreadable body, bad wake address) ends the flow `unknown`. (9) `Joiner` has the
three joiners of this milestone; MG6 adds search and correction. WJ.3's `last_awake_mono` is left to MG7 (no MG4 row).
(10) A Settings save leaves a bar as it is.
**Deviations.** (a) U1 already contains the joining of `set`, heartbeat and Test connection (U2's task 1): U1's own rows
(C1, C3(b)) and its declared re-derivations need them; U2 added tests and the guide only. (b) Undeclared test edit:
`mg3_sender.rs` `mg3_c6b_one_request_in_flight` scripts a 500 instead of a time-out (asleep now makes A wait in the flow
and B wait in its place, MG4·C8(b), not that row's subject; its expected outcome is unchanged). (c) Fixture line:
`mg2_settings_page.test.tsx`'s module mock gains `workTestStop` (the declared ManagerPage cleanup calls it on unmount).
(d) The two re-derived tests are renamed after their new outcome: `mg1_c13c_no_answer_starts_a_wake`,
`mg3_c9d_asleep_starts_the_wake_flow`. (e) `cargo test --workspace` ran detached (the tool's 10-minute foreground limit),
with no other command running meanwhile.
**Stamp.** `npm run build` ✓ · `cargo test --workspace` exit 0, 4 310 passed, 0 failed · `cargo clippy --workspace
--all-targets -- -D warnings` ✓ · `cargo fmt --all -- --check` ✓ · `npm run typecheck` ✓ · `npm test` 301 files / 2 153
tests ✓. No pre-existing failure. Checkpoints: U1 `8811a9da`, U2 `e2ea80ae`; close in the handoff.

### 2026-12-12 — review r1 (opus, pipeline-reviewer): APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED; checkpoints `8811a9da` (U1), `e2ea80ae` (U2), `c3671cff` (close) in `git log`; worktree clean.
**Perimeter.** `git diff --stat 8811a9da^ c3671cff` = the handoff's declared files exactly (production 9, tests 6, guide 3,
plan, handoff). The `mg2_settings_page.test.tsx` mock line and the `mg3_c6b` input change are disclosed deviations.
**Checks (Review mode, once each).** `cargo test -p psm-testkit --test suite -- manager::` 121 passed ·
`cargo test -p psm-core --lib work` 10 passed. Implementer's full-suite stamp (4 310 Rust, 2 153 UI, clippy, fmt,
typecheck, build) stands: nothing contradicts it.
**Verified correct.**
- One `WakeFlow` per app, in the process-wide tracker memory (`Inner.wake`); `WakeFlow::join` is called only from
  `wait_for_wake` (asleep or waiting `set`), the heartbeat's asleep arm and `WorkService::test`. The launch, quit, lists
  and outbox paths never reach it (C11(a) bites: any of them joining would put a call on `wake.test`).
- Status machine (`WakeFlow::answer`) against wake §3.5/§3.7 and WJ.2: wake once at start, status after
  `retry_after_s`, `SLEEPING` → wake again in the same flow, 429/5xx/time-out (`RateLimited`) → the same call +5 s,
  `FAILED` → `Bar::Failed`, 403/404 → refused, unknown/`Unavailable` → unknown, 15 min of `mono` from the first wake
  (`due` stamps `started_mono`; checked before every call) → too long. Every wait is compared on `clock.mono()`.
- Joiners and "still waiting" (MC-MG15 §2, WJ.4, WJ.5): `Set(seq)` while it is the pending `Hold::Wake` set and D is not
  Off; heartbeat while applied; Test while its page is open. A `set` naming nothing is never sent while a flow runs or
  `FAILED` holds (`nothing_waits`), and asleep it is done with applied = null. A change of D builds the new `set` at
  once and it waits in the old one's place.
- After `READY`: the waiting `set`'s stored request re-sent in the same lane turn, 3 more re-sends 3 s apart on
  502/503/504 (`Hold::Resend`), then MC-MG11 §6 without a new wake (`Hold::Woken`); the heartbeat not re-sent (next on
  rhythm); Test re-sent and its answer stored with `work_changed`.
- Bars (MC-MG15 §4, R-MG6): under any bar no heartbeat and no retry leaves; under `FAILED` nothing leaves until Try
  again; under the others a `takeOver` `set` or Test connection lifts the bar, and any non-asleep answer lifts it.
- Every row's test reads the outcome at the row's boundary (fake Manager call log with host/key/header, `work_state`,
  `work_settings_get`, the `work.wake` log lines the rows name) with exact timelines or values; each would fail on a
  wrong outcome (e.g. C1(a)'s exact `[set, wake, status×3, set]` with equal bodies; C3(a)'s 30 min zero-call window;
  C7(b)'s `[0,3,6,9,12,13,15,19]`). No test needs a change for any reason but the behaviour.
- Re-derivations `mg1_c13c_…` and `mg3_c9d_…` keep their inputs and change only the outcome, as declared.
- Commands `work_wake_retry`, `work_test_stop` are thin (H8); bindings, `services/work.ts`, read guard ACTION, and the
  ManagerPage unmount cleanup match. Wake calls carry no key and no `X-Beyo-Activity` (MC-MG16). H1–H8 hold.
- Assumptions 1–10 read against 09D §6.4/§6.7, MC-MG11, MC-MG15 and the wake addendum §3.5–§3.7, §5: none contradicts
  them (assumption 3's "no retries under a bar" matches the addendum's "no automatic retry" and plan rows C3(a)/C5(b);
  assumption 1 matches MC-MG15 §2 and the addendum §3.6).
**Findings.** None blocking.
**Notes** (in `docs/implementation/backlog_manager/MG4_wake_flow.md`): a passing Test connection does not lift the
`FAILED` bar; a wake service that keeps answering `SLEEPING` to the wake is called every lane tick; `mg3_c6b`'s input
changed without a plan-declared re-derivation; plan lesson on C8(a)'s "the heartbeat's bytes once".
