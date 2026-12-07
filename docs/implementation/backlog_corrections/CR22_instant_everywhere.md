# Backlog: CR22_instant_everywhere (reviewer notes; none of them blocks)

- **CR22 reviewer r1 N1 (note, route: production; destination: next corrections phase on the session lane): a session
  reopened while its earlier lane is still sending does not show those actions.** `useWorkspaceState` makes a new `Lane`
  for `session:<id>` at each mount; the lane of the previous mount keeps sending (by design, CR21) but its pending list is
  no longer folded into `shown`, and the view cache (IA8) shows the remembered *stored* view at the tap. Press C on three
  photos, go to the list and reopen at once (now instant, CR22): the three show unsorted until the answers' `session_rev`
  brings the read (tens of ms; a move with RAW files, longer). Also, for that window, two lanes of one subject can send at
  once (IA1 "one lane per subject"). Why it matters: Invariant IA says an action leaves the screen only when stored or
  refused; reuse `laneOf('session:<id>')` on mount (adopting its pending list) to close it. Pre-existing since CR21; the
  view cache makes the window easier to reach.
- **CR22 reviewer r1 N2 (note, route: production; destination: the form/review page's next phase): an answered decision
  can be hidden by a form read that started before it was stored.** `useReviewDecisions` lays an answer row over the form
  it was answered on and drops the overlay when `state.form` changes. A refusal (or a dialog `write`) starts
  `reload()` while the lane already sends the next decision; if that read saw the pre-decision row but resolves after the
  decision's answer, the field shows its old value (and the decision has left pending) until the next form read. Narrow
  (two local commands racing), self-correcting on the next read. Fix: after a read resolves, keep overlay rows whose
  answer came after the read started.
- **CR22 reviewer r1 N3 (note, route: verification; destination: any phase touching the workspace tests): the known
  `p33_split_grid` C4(d) flake recurred.** In the review's first run of the Review-mode vitest set (170 files in
  parallel) `C4(d) the stage bar reads the places…` timed out in `waitFor` at line 127; alone it passes 7/7, and the
  second full run was 1225/1225. Same flake as recorded in P41/P45 (load-dependent 1 s `waitFor`). Why it matters: a
  red that is not a defect costs a review round each time it lands on a gate run.
- **CR22 reviewer r1 N4 (note, route: plan; destination: orchestrator / book PL): the phone's send loop is shared only in
  part.** PL v12 says the code of PL4/PL5 "lives in `lib/instant/` (CR22 the send loop)". The phone now takes its ids
  (`requestIds`), its next-to-send pick (`nextToSend`) and its settle rule (`settled`, `ANSWERED_WITHOUT_REV`) from
  `lib/instant`, but resend after 1 s, the 8 s bound and `boot` stay in `PhoneApp.tsx` (handoff Assumption 18: adopting
  the `Lane` class would keep a second copy of the reducer's pending list). Nothing the phone does changed (C16). Why it
  matters: the book's "one standard" is met in behaviour; whether the remaining loop should move is a structure choice
  for a later phase.
- **CR22 reviewer r1 N5 (note, route: production; destination: whenever IA9 shows the editor slow): `template:<id>` of a
  container is found by reading every template.** `instant::template_of(EditorTarget::Container)` lists all templates
  and loads each until one holds the container, on every predicted editor write of the Original. Fine at today's few
  templates; a direct `container → template_id` store lookup would keep it constant.
- **CR21 reviewer r1 N1 (carried, still open; destination: next corrections phase on the session lane).** The Mac's undo
  record still does not notice a history step made elsewhere (a phone classify on the open session): no
  `history_changed` comparison was added in CR22. CR22's own non-recorded lane actions (reorder, move, template drop,
  framings, Apply) do clear the records, so they are not affected.
- **CR21 reviewer r1 N2 (resolved by CR22).** Reorder, move, copy and template drop now answer their real `rev` through
  `instant::act`. `rev: 0` remains only on answers that no lane or reader takes (Template Back / Shift back, the
  non-instant session commands).
