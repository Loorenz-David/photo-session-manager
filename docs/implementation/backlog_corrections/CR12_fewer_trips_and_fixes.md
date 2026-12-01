# Backlog: CR12_fewer_trips_and_fixes (reviewer notes; none of them blocks)

- **CR12 reviewer r1 (note): C12(c) reads "the last capture folder" at the moment T's folder first appears.**
  - `cr12_c12c_capture_one_catches_up_with_the_last_request` waits until any `set_captures:` op ends with T's folder and
    then reads the last op. If S's switch ever ran *after* T's, T would be last at that moment and the test would pass,
    with Capture One ending on S a moment later. The order itself is A10's `CAPTURE_TARGET_ORDER.run` (code unchanged by
    CR12, `session_switch` takes the ticket before the claim exactly as the commands did), so the outcome holds today.
  - Why it matters: the row is "the last request holds"; the test proves it only while A10's ordering stays as it is.
    No test is asked for (flow §4). Route: the next phase that touches `CAPTURE_TARGET_ORDER` re-checks this row's
    test (wait for both switches to settle before reading the last op).
- **CR12 reviewer r1 (note): the phone's own capture does not use its answer's session.**
  - SY2 makes `/capture` answer `{capture_id, rev, session}`, but U2's task list (`choose`, `retakeShot`,
    `saveFraming`, `drop`, `swipe`) leaves the capture call outside `SessionSync.act`. So a capture still costs the
    read its binding's `session` message starts. Nothing is wrong on screen.
  - Why it matters: one read per shutter press remains of the "3–5 → 0–1" saving. Route: CR13 (instant actions) or
    CR14 (quick picture), which rework the capture path.
- **CR12 reviewer r1 (contract drift): `item_retention.blocked_missing`, a third column beyond §4.13 / DF3's two.**
  - The implementer stores the missing-image count so the health text ("missing n images") reads the same after a
    relaunch (C13(b)). DF3 names only `blocked_reason` and `blocked_seq`.
  - Why it matters: the master plan's table list no longer matches the schema. Route: coordinator — absorb
    `blocked_missing INTEGER` into `master_plan_corrections.md` §4.13 and DF3.
- **CR12 reviewer r1 (contract wording): DF4 says `-` "with fewer than two frames"; every hop counts a gap in the window
  of the frame that ends it.**
  - So a window with a single frame shows the gap back to the previous window's last frame (not `-`), at all four
    hops consistently (C++ `LiveStats`, the hub's and the viewer's `FrameGaps`, the phone's collector). This is what
    lets a freeze that crosses a window boundary be seen; `05_working.md` "How to read a freeze" says so. `-` appears
    only after a (re)start (C15(a)'s second case).
  - Why it matters: a reader of §5 DF4 could expect `-` where the log shows a number. Route: coordinator — one sentence
    in DF4 ("a gap counts in the window of the frame that ends it").
- **CR12 reviewer r1 (plan lesson): six earlier tests changed beyond the plan's list.**
  - `lv2_phone_ws` (the `capture` message gains `rev`), `cr5_live_measurements` (three optional keys on the line),
    `test_transport_manager` (P57's cached case answers the probe), `h4_c2c` (DF2: wait for Capture One before
    counting), `p49 c3c` and `p65 c1a` (DF5: the photo exists 1 s earlier). Each is declared in the handoff with its
    asserted outcome unchanged; I read all six.
  - Why it matters: a plan that changes *when* something happens (DF2, DF5) or a message's shape should list the
    earlier tests that time or compare it exactly. Route: planner — grep for tests that time arrival/switches or
    assert a whole message/line before listing "Earlier tests expected to change".
