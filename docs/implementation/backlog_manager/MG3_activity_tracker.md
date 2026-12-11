# Backlog: MG3_activity_tracker (reviewer notes; none of them blocks)

- **MG3 reviewer r1 (note): after a crash and a quick relaunch, time stays stopped until the photographer changes session or presses Track here.**
  - Probe P4 (and the fake's model of it): Manager refuses the launch `set` nothing of a new instance with 409
    `INSTANCE_SUPERSEDED` while the previous (crashed) instance's `current` still runs. The tracker latches
    *superseded* (09D §6.5 "shown, not fought"; MC-MG11 §8). Leaving idle does not clear the latch, and the window's
    first report at launch is folded into the launch `set` (`takeOver: false`). So a photographer who keeps shooting in
    the resumed session books no time until they open another session, the phone opens one, or (from MG5) they press
    Track here. 09D §6.5 says "a `current` left from a crash is thereby stopped": with P4 that sentence does not hold
    for the same Mac.
  - Why it matters: lost minutes after every crash or forced quit within Manager's 3-minute sweep, with no indicator
    until MG5. Route: owner (decision card in the review handoff and the narrative); if (b), a planner fold-back into
    09D §6.5 / MC-MG11 §4 and MG4 or MG5.
- **MG3 reviewer r1 (note): input in the "Search this photo" window is not an activity signal.**
  - MC-MG9 §1 (a) counts a key-down, pointer-down or wheel event "in any window of the app". `master_plan_manager.md`
    WR.2 mounts `useWorkInput` once in `App.tsx`, and `main.tsx` renders `SearchWindow` (not `App`) in a search window,
    so only the main window reports. The web pages themselves live in an untrusted webview that can never reach the app,
    so at most the app's own search page could report.
  - Why it matters: researching a piece in the search window for longer than the idle minutes pauses the time (the next
    touch of the main window resumes it with `takeOver: true`). Route: plan (the plan followed WR.2 as written): decide
    whether `SearchWindow` mounts `useWorkInput` too, in MG5 or a small follow-up.
- **MG3 reviewer r1 (note): the quit `set` waits behind an activity call already in flight.**
  - `WorkService::quit` takes the lane lock in its own thread (one request in flight, MC-MG11 §2). If a heartbeat or
    `set` hangs (up to the 15 s timeout) at the moment of Cmd-Q, the quit `set` nothing does not leave within its 2 s;
    the app still exits on time (C20(b)) and Manager's sweeper ends the time within 3 minutes. Conforms to MC-MG11 §2
    and §10 together; recorded as implementer Assumption 3. Why it matters: rare, bounded; only worth revisiting if live
    checks (MG9) show it.
- **MG3 reviewer r1 (note): MG2's note on the Settings page's own copy of the last Test connection answer is still open.**
  - MG3 now turns tracking off by itself on a 401 (`Off(KeyRefused)`), which is the case MG2's note predicted: the
    page's pill can keep saying `Connected` while the line under it says Manager refused the key. `ManagerPage.tsx` is
    outside MG3's perimeter. Route: MG5 (the indicator phase touches the same state).
- **MG3 reviewer r1 (note): `Store::set_work_ref` has no production caller yet.**
  - Accepted task work stores its `photographyRef` through `record_task_work`; MC-MG13 §2's other sources (item status
    `open`, a completion answer, a correction answer) arrive with MG6–MG8. Why it matters: the completion row (MG7)
    freezes the stored reference; check in MG7's review that those answers call it.
