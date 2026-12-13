# MT4_phone_measuring — reviewer notes (non-blocking)

Notes never block (flow §5). Each: what, why it matters, where it should land.

## Review r1 (opus, 2026-12-12)

- **N1 · An old notice flashes when the page opens mid-run.** `useNotice` (shared with the Mac, MT2) shows any notice
  id higher than the last it saw, and a fresh page has seen none. The run keeps its `notice` until the next write
  (`crates/core/src/services/measuring.rs` ~934 `run.notice = None` only in the write path). Opening the phone page (or
  the Mac popup) minutes after, e.g., "Continue to measure first" shows that notice again for 1.6 s. Why it matters:
  a stale, possibly confusing message on open; harmless otherwise. Destination: a later correction (seed `shown` with
  the notice id present at mount, on both screens).
- **N2 · Text being typed on the card is lost when the card moves.** `PhoneCard` keeps `editing`/`text` in its own
  state and is keyed by step/entry. If a tape press writes the step while the person is typing on the keypad, the
  card moves to the next empty step 0.5 s later and the half-typed text is dropped without a word. Why it matters:
  rare (typing and pressing the tape at once), but silent. Destination: backlog; decide in MT5's hardware check
  whether it happens in practice.
- **N3 · Measuring actions are not resent after a lost answer** (handoff Assumption 3). A Wi-Fi blip during a tap shows
  the "failed" toast and the person taps again; the request id would have made a resend safe (10J RQ1). Acceptable
  and visible, unlike the shooting lane's resend. Destination: backlog, only if the owner sees it in use.
- **N4 · MT3 N2 is still open.** `GET /measuring/lines` does not skip a `removed` illustration while
  `GET /measuring/drawing` does, so on such a view the phone's zoom and the value over the line follow the removed
  drawing's points over the reference picture. MT4 could not fix it (no Rust in MT4). Destination: the MT3 N1/N2
  correction (one Rust choice of drawing for both routes).
- **N5 · Plan-text contradiction, resolved in the plan.** `master_plan_tape.md` §3 says `cr30_read_guard.test.ts`
  "stays green unchanged", but its phone test pins `PHONE_CLASSES.READ`/`ON_DEMAND` lists, so every new phone export
  must edit it. MT4's plan declared the edit; the master plan line should say "pinned lists gain the new exports".
  Destination: orchestrator fold into `master_plan_tape.md` §3.
- **N6 · C6(b)'s 404 answer is never requested.** jsdom loads no image, so the test fires the `<img>` `error` itself;
  the `FakeMac` 404 answer it sets is decorative. The row still fails on a wrong outcome (without `onError` the image
  stays). Why it matters: only that a reader may think the 404 path is exercised end to end; the owner's try-out is
  where it is. Destination: none (recorded).
