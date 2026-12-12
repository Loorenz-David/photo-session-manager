# Backlog: MG4_wake_flow (reviewer notes; none of them blocks)

- **MG4 reviewer r1 (note): a passing Test connection does not lift the `FAILED` bar.**
  - `WorkService::test` and `test_turn` lift only `Bar::Other`. After a wake ended `FAILED`, if Manager comes up anyway
    (an operator restarts it, another Mac wakes it) and the photographer presses Test connection, Settings shows
    **Connected** while the tracker keeps `WakeFailed` and the parked `set` waits for Try again; Try again then sends one
    more `POST /system/wake` (a night alert on Manager's side, wake §4). Conforms to MC-MG15 §4 ("after `FAILED` only Try
    again"), which speaks of starting a flow, not of a Manager that is already awake.
  - Why it matters: a confusing pair of messages and one avoidable wake. Route: plan/owner, with MG5 (the indicator):
    decide whether any non-asleep answer lifts `FAILED` too (it already lifts the other bars).
- **MG4 reviewer r1 (note): a wake service that keeps answering `SLEEPING` to `POST /system/wake` is called every lane tick.**
  - `WakeFlow::answer` sets `next_at = mono` on `SLEEPING` (wake §3.7's pseudocode wakes again at once), so a wake
    service stuck answering `SLEEPING` to the wake itself gets a `POST /system/wake` every 250 ms until the 15 minutes
    end. The addendum says a repeated wake "is not counted twice", so no alert storm, but it is up to ~3 600 calls.
  - Why it matters: unlikely (a wake normally answers `STARTING`), bounded by the 15 minutes. Route: plan (MG9's live
    checks or a later fold): honour `retry_after_seconds` (or the 5 s wait) after a `SLEEPING` answer to the wake itself.
- **MG4 reviewer r1 (note, process): `mg3_c6b_one_request_in_flight` changed its input outside the plan's declared re-derivations.**
  - The row MG3·C6(b) scripts `Hang`; the test now scripts a 500 (disclosed in the handoff's Deviations). The row's
    outcome still bites through the in-flight gate; only the after-flight assertion (B's `set` leaves at once) needed a
    non-asleep answer. The master plan's Perimeter rule lets an existing test change only where its plan declares it.
  - Why it matters: an input change hidden in a later phase weakens the trace from row to test. Route: plan lesson — a
    planner listing re-derivations should check which earlier tests script an asleep answer (`Hang`, 502/503/504).
- **MG4 reviewer r1 (note, plan lesson): row MG4·C8(a) says "the heartbeat's bytes once" after `READY`.**
  - MC-MG15 §2, the wake addendum §3.6 and row MG4·C10(a) say the heartbeat is not re-sent; the next goes on rhythm. The
    implementer followed the book (Assumption 1) and the test asserts one heartbeat naming the same activity, 60 s after
    the failed one. Route: plan wording; nothing to change in code.
