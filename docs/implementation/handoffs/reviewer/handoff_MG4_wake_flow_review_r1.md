---
plan: MG4_wake_flow
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-12
actor: opus (pipeline-reviewer)
---
# Handoff: MG4_wake_flow, review r1

**Gate:** passed. The Tracker line read `IMPLEMENTED`. Checkpoints `8811a9da` (U1), `e2ea80ae` (U2) and `c3671cff` (close) are in `git log`. The worktree was clean.
**Mode:** first review of a two-unit milestone. flow.md governs: no mutation probes and no production edits. Tests were judged by reading them.

## Verified correct
- **Perimeter.** `git diff --stat 8811a9da^ c3671cff` matches the handoff's declared files exactly:
  - production: `wake.rs`, `work/{mod,tracker}.rs`, `commands/work.rs`, `lib.rs`, `work.ts`, `bindings.ts`, `readGuard.ts`, `ManagerPage.tsx`;
  - tests: `mg4_wake.rs`, `mg4_joiners.rs`, `manager/mod.rs`, `mg1_settings.rs`, `mg3_sender.rs`, `mg2_settings_page.test.tsx`;
  - the three guide files, the plan and the handoff.

  The `mg3_c6b` input change and the vitest mock line are disclosed deviations (note 3).
- **Checks** (Review mode, one at a time, in the foreground):

  | Command | Result |
  |---|---|
  | `cargo test -p psm-testkit --test suite -- manager::` | 121 passed |
  | `cargo test -p psm-core --lib work` | 10 passed |

  The implementer's full-suite stamp stands (4 310 Rust / 2 153 UI, clippy, fmt, typecheck, build). Nothing contradicts it.
- **Review-mode reading checks:**
  - There is one `WakeFlow`, inside the process-wide tracker memory (`Inner.wake`). There is no second instance and no per-caller flow.
  - `WakeFlow::join` is called only from `wait_for_wake` (`set`), from the heartbeat's asleep arm and from `WorkService::test`. The launch, quit, Settings lists and outbox paths never reach it.
  - Every wait is compared against `clock.mono()`: `next_at`, the 5 s wait, the 3 s re-sends, and the 15 min counted from the first wake (`due` stamps `started_mono`).
- **Status machine** (wake §3.5/§3.7, WJ.2, 09D §6.7):
  - Wake once at start.
  - `STARTING` → status after `retry_after_s`.
  - `SLEEPING` → wake again within the same flow.
  - 429, 5xx or a time-out (`RateLimited`) → the same call 5 s later.
  - `FAILED` → `Bar::Failed`, with `needs_operator` carried through.
  - 403/404 → `WakeRefused`, and Settings shows `wake_refused` with its detail.
  - Unknown version or state → `Unavailable`.
  - 15 min → `WakeTooLong`.
- **Joiners** (MC-MG15 §1–§3, WJ.4, WJ.5):
  - "Still waiting" holds per kind: a `set`, a heartbeat, or Test connection.
  - A `set` naming nothing never waits. Asleep, it is done with applied = null. While a flow runs or `FAILED` holds, it is not sent.
  - A change of D builds the new `set` at once, and it waits in the old one's place.
  - After `READY`, the stored request is re-sent in the same lane turn. On 502/503/504 it is re-sent 3 more times, 3 s apart, then follows MC-MG11 §6 without a new wake.
  - The heartbeat is not re-sent; the next one goes on its rhythm. Test connection's answer lands in the settings status.
  - The flow ends `nobody` when the session is left, the switch is turned off, or the Test page closes.
- **Bars** (MC-MG15 §4, R-MG6):
  - Under any bar, no heartbeat and no retry leaves.
  - Under `FAILED`, nothing leaves until Try again.
  - A `takeOver` `set`, Test connection, or any non-asleep answer lifts the other bars.
- **Criterion rows.** All 30 rows have one test at their boundary: the fake's call log (host, key, header, bodies), `work_state`, `work_settings_get`, or the `work.wake` log lines the rows name. Each test asserts exact timelines or values and would fail on a wrong outcome. Examples:
  - C1(a): exact `[set@0, wake@0, status@3/6/9, set@9]` with equal bodies and one wake.
  - C3(a): 30 minutes with input, heartbeats and retries due, and zero calls.
  - C5(a): last status at 897 s, `WakeTooLong` at 900 s.
  - C7(b): sets at `[0,3,6,9,12,13,15,19]`.
  - C11(a/b): no call to `wake.test`.

  The over-engineering test passes: no test asserts internals.
- **Re-derivations.** `mg1_c13c_no_answer_starts_a_wake` and `mg3_c9d_asleep_starts_the_wake_flow` keep their inputs and change only the outcome, as the plan declares.
- **Assumptions 1–10** were read against 09D §6.4/§6.7, MC-MG11, MC-MG15/16, R-MG4, R-MG6 and the wake addendum §3.5–§3.7 and §5. None contradicts them:
  - Assumption 3 (no retries under a bar) matches the addendum's "no automatic retry" and plan rows C3(a) and C5(b).
  - Assumption 1 matches MC-MG15 §2 and addendum §3.6.
  - Assumption 4 (the 60 s takeover window also covers a waiting `set`) applies R-MG4 as written. It is reported to the owner in the narrative.
- **Hard constraints H1–H8.** H8: both new commands are thin over `WorkService`. H7: the wake routes stay in the integration adapter, and core sees only `WakeStatus`/`WakeError`. H1–H6 are not touched. Secrets: wake calls carry no key and no activity header (C6(c) runs on every C1–C6 test). No live service is used in the suite.
- **Guide.** `02_architecture.md`, `03_rules_and_principles.md` and `04_change_impact.md` have current rows for the wake flow.

## Findings
None blocking (B1–B4: none).

## Notes written to backlog
These are in `docs/implementation/backlog_manager/MG4_wake_flow.md` (the plan's home for reviewer notes), with a pointer line in `docs/implementation/backlog.md`.
1. **A passing Test connection does not lift the `FAILED` bar.** Settings shows Connected while the tracker stays in "couldn't start". Try again then sends one more wake. Route: plan/owner with MG5.
2. **A wake service stuck answering `SLEEPING` to `POST /system/wake`** gets one wake per lane tick (250 ms) for up to 15 minutes. This conforms to wake §3.7. Route: plan (MG9 live checks or a later fold).
3. **Process:** `mg3_c6b_one_request_in_flight` changed its input from `Hang` to a 500 outside the plan's declared re-derivations. It was disclosed, and the row still bites through the in-flight gate.
4. **Plan lesson:** row C8(a)'s wording "the heartbeat's bytes once" contradicts MC-MG15 §2 and row C10(a). The implementer followed the book.

## Carry-forward dispositions
| Note | Destination |
|---|---|
| 1 (FAILED bar vs Test connection) | MG5_time_indicator planning (Try again lives there) |
| 2 (`SLEEPING` from the wake itself) | MG9 live checks / planner fold |
| 3 (re-derivation scan) | coordinator: planner lesson for MG5–MG7 |
| 4 (C8(a) wording) | coordinator: plan wording only |

## Lessons for the plans
- When a phase changes how "asleep" is handled, the planner should list every earlier test that scripts an asleep answer (`Hang`, `Refuse`, 502/503/504) as a declared re-derivation or input change.
- A row's outcome should not restate a rule in words that contradict a neighbouring row (C8(a) and C10(a)).

## Write perimeter (this session)
- `docs/implementation/plans/MG4_wake_flow.md`: the Tracker line and a Review log entry
- `docs/implementation/backlog_manager/MG4_wake_flow.md` (new)
- `docs/implementation/backlog.md` (one pointer line)
- `docs/implementation/narratives/MG4_wake_flow.md` (new)
- this handoff

No production or test file was touched, and no probe was applied. Nothing was committed; the runner commits.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
