# Backlog: CR10_rule_sets_and_order_per_set (reviewer notes; none of them blocks)

- **CR10 reviewer r1 (note): dragging a set's priority in the "Choose set" list is checked only through the captured
  drag end.**
  - `cr10_set_bar.test.tsx` C11(a) calls the list's `onDragEnd` directly (jsdom has no layout). The real pointer drag
    inside the Radix popover (dnd-kit measuring rows in a portal) has not been exercised in the Tauri window.
  - Why it matters: if the popover closes on the drag or the rows can't be measured, the owner can't change which set
    wins by hand. Route: owner try-out step 2 (A18); a fix, if needed, belongs to the next settings phase.
- **CR10 reviewer r1 (plan lesson): CR10·C3(c) gave the phone's shot list in final order (C, A, T, B).**
  - The phone has listed its shots in shooting order since PH6 (`phone_view.rs` via `current_shot::order`). The
    implementer asserted the exact list (T, C, B, A with each `final_no`), which is the stronger check. Assumption 1 in
    the implementer handoff.
  - Why it matters: a planner writing phone rows from the final order produces a row that cannot pass as written. Route:
    planner (state the phone's list order from PH6 when a row reads the phone's `shots`).
- **CR10 reviewer r1 (plan lesson): clearing a set's name in the bar is no longer covered by a test.**
  - CR9·C5(a) ("blank goes back to the written name") was deleted as the plan allowed. CR10·C10(b) covers only typing a
    name. The code path did not change (`SetBar.saveName` sends `""`, the service stores `NULL`). This is not a defect.
  - Why it matters: RE5 says the name input works "as CR9's". The planner should carry that row over when a row it
    replaces still describes something the person can do. Route: planner.
