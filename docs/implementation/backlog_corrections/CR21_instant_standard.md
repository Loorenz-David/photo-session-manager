# Backlog: CR21_instant_standard (reviewer notes; none of them blocks)

- **CR21 reviewer r1 N1 (note, route: production; destination CR22): the Mac's undo record does not notice a history step
  made elsewhere.** IA11: "With no own action to undo (the history's top came from elsewhere) the undo is sent
  unpredicted." `useWorkspaceState` clears its own records only when a non-lane command runs (`run`), not when the phone
  (or the history menu of another window) adds a step to the open session. After Mac C on photo P, then a phone classify
  of photo Q, ⌘Z on the Mac shows P put back at once while the Mac undoes Q; the next read corrects the screen (one
  read, well under a second), and a following ⇧⌘Z has the same mismatch. Why it matters: a brief wrong picture exactly in
  the owner's try-out step 4 (phone and Mac on one session); CR22 moves the phone onto the shared lane and is the place
  to compare the history's top (its `history_changed` label / step) with the lane's newest record.
- **CR21 reviewer r1 N2 (note, route: production; destination CR22): answers outside the instant commands carry
  `rev: 0`.** `ReviewResponse` (reorder, move, copy, template drop/back/shift), `SessionViewResponse` and
  `TemplateViewDto` built outside `session_get` / `template_session_view` answer `rev: 0` (Assumption 7). Harmless today
  (no lane or `RevisionedRead` takes them), but when CR22 puts reorder, move and template drop on the lane, a `0` would
  read as "answered without revision" and settle at the next view instead of by revision; give those commands their real
  `rev` through `instant::act` then.
