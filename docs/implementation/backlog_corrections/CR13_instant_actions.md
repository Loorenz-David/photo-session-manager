# Backlog: CR13_instant_actions (reviewer notes; none of them blocks)

- **CR13 reviewer r1 (note): case 23 `compose_reset` starts from the default framing.**
  - In `prediction_cases.json` the lv10 fixture's photo 1 already has the default 1:1 framing, so `before` and `after`
    hold the same composition values. A `predict` whose Reset changed nothing would still pass C5(f) for that case.
  - Why it matters: the parity file does not pin the reset rule by itself. Today C11(b) (`composed45Session`, a framing
    that is not the default) catches a broken reset at the phone, so nothing reaches users. Route: the next phase that
    touches PL3's cases gives case 23 a non-default framing first (a plan lesson for the coordinator: a parity case
    should start from a state the action changes).
- **CR13 reviewer r1 (plan lesson): four earlier tests changed beyond the plan's list.**
  - `lv8_swipe` `lv8_c6a` and `lv8_drag_reliability` `lv8_c15e` (the Preview's kicker now numbers by the view shown,
    PL1) and `lv9_one_step` `lv9_c8e`, `lv9_c9c` (the second request goes after the first answer, PL4). Each change is
    the clause named, disclosed in the handoff.
  - Why it matters: the plan's "Earlier tests expected to change" missed what PL1 and PL4 imply for the Preview's
    numbering and for stacked requests. Route: coordinator; when a contract changes a shared reader or the sending
    order, the planner should list the earlier tests that read it.
- **CR13 reviewer r1 (plan lesson): C12(b) and C13(b) cannot be made through the UI as written.**
  - C12(b) stacks a drag on a pending swipe, but PL1 says nothing lifts while anything is pending; the test stacks taps
    instead (Free, then the emptied shot), which tests the same clause ("what was stacked on it leaves unsent").
    C13(b) has a `session` message arrive while the action is in flight, which starts no read under SY3 (2); the test
    starts the read just before the tap. Both outcomes are the rows'.
  - Why it matters: a row whose input contradicts another contract of the same plan costs the implementer a judgment
    call. Route: coordinator (fold into the plan-writing checklist: check each row's input against PL1/SY3).
- **CR13 reviewer r1 (note): a composition save re-applied over a view that already holds it shows a revision one too
  high.**
  - `shownOf` re-applies every pending action over the Mac's view. Every kind is harmless when the view already holds
    it (a no-op or a skipped refusal), except a composition save: it sets the same values but adds 1 to `revision`
    again. If a read started before the save returns after the Mac committed it, and the person opens Reframe on that
    photo before the answer arrives, the next Done carries a revision one too high and is refused "Framing changed on
    the Mac. Open Reframe again."
  - Why it matters: a narrow window (a read must overtake the save), harmless outcome (a notice, nothing overwritten).
    Route: whichever phase next touches `predict.ts`: predict the revision only when the view's values differ from the
    saved ones, or take the revision from the Mac's view.
- **CR13 reviewer r1 (note): a capture takes the pairing's turn.**
  - RQ1/RQ3 make `/capture` an action POST, so it waits for and holds the phone's turn for the provider's capture call
    (an `osascript` round trip on the Capture One path). A tap made right after the shutter waits that long on the Mac.
    The phone shows it at once anyway (PL1), so nothing looks slow; only the Mac's answer comes later.
  - Why it matters: CR14 reworks the capture path; if the shutter is held long there, an action queued behind it could
    reach PL5 (d)'s 8 s. Route: CR14 (check the capture's time inside the turn).
