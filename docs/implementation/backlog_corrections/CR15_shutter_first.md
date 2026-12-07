# Backlog: CR15_shutter_first (reviewer notes; none of them blocks)

- **CR15 reviewer r1 (note): the phone's `wait_ms` is tested only where it is 0.**
  - C13(a) asserts `wait_ms = 0`, where the plan's row has a request 12 ms after the press (a declared deviation:
    the first send goes out in the same instant as the press). On that input, `wait_ms` hard-coded to 0, or computed
    as `max(0, at − tapped_at)`, would also pass. C13(b) only asserts `≥ 0`. The production code
    (`PhoneApp.tsx::post`, `Math.max(0, at − pressed_at)`) is right by reading.
  - Why it matters: `phone_wait_ms` is how the owner's log tells a slow phone from a slow network (05_working recipe
    "the shutter was late"). Route: the next phase touching the phone's capture lane adds the resend input (the capture
    gets no HTTP answer, is sent again 1 s later: `wait_ms ≥ 1 000`). This needs no count of `Date.now` calls.
- **CR15 reviewer r1 (note): C4(a)'s fixture cannot tell "move on from C" from "do not move on".**
  - U1's order is B, A, C, with A and C taken. After a capture naming C, "the next not taken after C" is B, and B is
    also where the current shot already was. The test does catch the likeliest defect: moving on from the current
    shot B gives Free. The code passes `binding.container_id` to `advance_after_binding` (`current_shot.rs`).
  - Why it matters: a later change that drops the advance for named shots would stay green. Route: plan lesson (a
    named-shot row needs a fixture where the next untaken after the named shot differs from the current shot). Case 28
    has the same shape.
- **CR15 reviewer r1 (note): C1(b) reads `lib.rs` as text.**
  - The test needs one `.allow_directory(` call, the loop text `for dir in scope {` and the binding text
    `let scope = {`. Renaming `scope` or `dir`, or moving the setup into a helper, turns it red with no change in
    behaviour (flow §4's over-engineering test). The plan allowed this instrument (C1(b) delegated choice).
  - Why it matters: it costs a test edit on a harmless refactor, and catches only a second `allow_directory` call in
    `lib.rs`. Route: when the setup is next touched, keep C1(a) and drop or loosen C1(b).
- **CR15 reviewer r1 (note): four earlier tests changed beyond the plan's list, each declared with its clause.**
  - `cr12_c4d` (SA3 (c): a template edit reaches the phone after the 2 s age bound), `cr13_c3a` (the new ` view=` key at
    the end of `phone.request`), `cr14_c11a` and `lv7_c3a` (the capture body, SF6). The plan listed only `cr12_c3c` and
    `lv3_c14a`.
  - Why it matters: nothing is wrong. Plan lesson: when a request body or log line gains a field, the planner greps every
    test that asserts it exactly.
- **CR15 reviewer r1 (note): a phone view still takes the store's lock about five times.**
  - `routes.rs::session_at` reads `active_session_id`. Then `phone_view_build` reads `session`, the item and
    `active_session_id` again, each outside the view's one transaction.
  - Why it matters: the measurement (Review log) found a view costs about 1 ms. The owner's 0.6 s answers are probably
    waits for the store's one connection. Each extra trip is another wait behind other work. Route: read the owner's
    next `phone.view` lines (`ms` against `build_ms + files_ms`). If the waits show there, fold these reads into the
    transaction.
