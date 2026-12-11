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

- **VA4a re-reviewer r2 (dropped B2, triage DROP): C6(b) no longer tests that answer ends snap.**
  - Fix r2 changed C6(b)'s input from 0.105 (7.5 outline px off the block's left edge) to 264/1352. In the sent frame
    (margin 164) that converts to exactly 100/1024, which is the edge itself. C4(a)'s point (154.6, 560) is 54 px from
    any x edge and 39 px from any y edge, so snapping does not move it. If `accept_answer` stopped calling `snap_end`,
    no test would fail. Production still snaps, so no user-visible outcome is wrong.
  - Smallest fix: `a["ends"]["a"]["x"] = json!((164.0 + 104.0) / 1352.0)` (4 px off, as the row says), expected still
    100/1024.
  - Route: whichever phase next touches `va4a_setup_call.rs` (VA4b).
- **VA4a re-reviewer r2 (note): an answer end in the picture's margin is refused, not clamped.**
  - Since fix r2, the model sees the drawing with the engine's margin (≥ 16 % per side). An end it puts even a pixel
    outside the drawing converts to x or y < 0 or > 1, and SC.3's [0, 1] check refuses the whole answer. The draft
    goes `unplaced` ("could not be used") although snapping would have pulled it to the edge.
  - This only bites when the object touches its own drawing's edge. The fixture has 100 px of empty border.
  - Route: orchestrator (one sentence in SN.5 / SC.3: clamp into [0, 1] before snapping, or keep refusing).
- **VA4a re-reviewer r2 (note): `setup_render` copies `example_render`'s published-line loop.**
  - The same 30 lines (norm × drawing size, rule/human origin, parts group) now exist twice in `setup.rs`. A change
    to how the example draws confirmed lines must be made in both. A shared `published_drawn(view, set, highlight)`
    would hold it once.
  - Route: refactor at the next touch (VA5a works on the example).
- **VA4a re-reviewer r2 (note): C3(b) and the test `answer()` hard-code the engine's margin.**
  - 318.624/1352 and the answer's sent-frame ends assume `canvas_margin` = ceil(0.16 × 1024) = 164. If the engine's
    margin rule changes, these tests change although setup's behaviour (one shared frame) does not. That is mild
    over-engineering-test coupling. C3(a)'s highlight-along-`drawn` check is the frame-independent proof.
  - Route: leave as is, or derive the expected value from the sent image's size when the file is next touched.
