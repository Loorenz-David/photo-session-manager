# Backlog: VA4a_setup_agent (reviewer notes; none of them blocks)

- **VA4a reviewer r1 (note): a draft left `thinking` by a quit stays `thinking`.**
  - `view_setup_ask` / `_answer` / `_fix` finish on `spawn_blocking`; a quit or crash in between leaves the stored draft
    `thinking`. At open nothing resets it (EX.5 does this for examples: `generating` → `failed · interrupted`), and
    `setup_begin` / `setup_answer_begin` then refuse `this line is not waiting for the assistant`. Only `setup_by_hand`
    (no state check) and `draft_update` (state `unplaced`) get out. The same holds when the spawned `setup_finish`
    returns `Err` (a store error): the command drops it (`if let Ok(done)`), so the draft stays `thinking` with no event.
  - Why it matters: a stuck line the page shows as thinking forever (H4 asks that a crash resume to a clean state).
    Route: VA4b (it draws `thinking`); smallest fix: the ensure step sets `thinking` drafts `unplaced` with reason
    `interrupted`, as examples do.
- **VA4a reviewer r1 (note): `setup_by_hand` has no state check, so it races a turn in flight.**
  - By hand on a `thinking` draft writes `unplaced`; if `setup_finish` has already read the draft, its answer then
    overwrites the by-hand state (and appends a proposal after `by_hand`). SC.6 forbids a call while thinking but does not
    say what By hand does then. Route: VA4b (the card decides whether By hand is offered while thinking).
- **VA4a reviewer r1 (note): `accept_answer` accepts mixed answers SC.3 does not name.**
  - `kind: single` with a non-empty `sum`, and `kind: sum` with a `field`, both pass and write a draft carrying a
    dimension and a sum together. SC.3 lists only "≥ 2 when `kind = sum`". Why it matters: `draft_confirm` then decides
    which one wins, by its own order. Route: orchestrator (one sentence in SC.3: `sum` non-empty only with `kind: sum`,
    `field` null then).
- **VA4a reviewer r1 (note): the turn number counts answers only.**
  - `setup:<draft>:<n>` uses the number of `answer` turns + 1, so asking again after `by_hand` or after a failed turn
    reuses `setup:<draft>:1` (each in its own `setup` run, so no gateway collision today). Why it matters: the unit key
    no longer names one turn when reading costs or traces. Route: VA4b (it adds Ask again).
- **VA4a reviewer r1 (note): `view_setup.asked … calls=1` is logged when no call was made.**
  - `setup_finish` logs the line on every exit, including the failure before any call (no ready example: `unplaced`,
    `calls=1`). Why it matters: M-VA1 / try-out readings count turns from this line. Route: VA4b.
- **VA4a reviewer r1 (note): C4(a)'s test checks the log line through `asked_line`, not the log.**
  - `va4a_c4a_…` asserts `asked_line(&d)` (a helper) instead of the emitted `view_setup.asked` line; it also never
    compares `d.dimension_id` with Leg gap's id (only "no guide line has it") or `b`'s snapped point and words. The row's
    other outcomes are asserted at the boundary. Route: the fix round may tighten it while it touches the file; else
    VA4b.
- **VA4a reviewer r1 (note): C10(a)'s test does not look at the call's history.**
  - The row says "one call whose history holds it"; the test runs `setup_finish` but never reads
    `requests()[0].input["history"]`. Route: as above.
- **VA4a reviewer r1 (note): C11(c)'s test can read the event count before the command emits it.**
  - The loop waits for the fake's `finished` flag, which `setup_finish` sets before returning; the command's
    `events.emit` runs after. A slow scheduler can count 1 instead of 2. Not seen red in the review run. Route: the next
    round that touches `lib.rs`'s tests (wait on the event count instead).
- **VA4a reviewer r1 (note): `GuideDraftsChanged` is emitted twice per finished turn.**
  - `setup_finish` emits it and the command emits it again after `finish`. Harmless (the window invalidates twice).
    Route: none needed; recorded so VA4b's event tests do not count on exactly one.
- **VA4a reviewer r1 (note): the implementer's closing workspace run stopped at the first red test program.**
  - `cargo test --workspace` without `--no-fail-fast` stopped at `psm-illustrate` (the environmental Vision tests), so
    `psm-research --test engine` and `psm-testkit --test suite` never ran and their two red tests (review F2) went unseen.
    Lesson for plans / §8: the closing gate's `cargo test --workspace` should carry `--no-fail-fast`, so one
    environmental failure cannot hide the rest of the suite.
