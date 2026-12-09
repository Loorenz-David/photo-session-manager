# Backlog: VA2_measurements (reviewer notes; none of them blocks)

- **VA2 reviewer r1 (note): UD.4's set row is wrong for a measurement the set added; the built inverse is right, the
  contract and the Review-mode sentence are not.**
  - `master_plan_settings.md` §5 UD.4 gives "set: leave out → `…SetRestore`". `crates/core/src/services/dimension_guide.rs`
    `set_leave_out` (~283) **deletes** a measurement the set added (and the set's lines on it, alone or in a sum);
    `set_restore` (~332) then only drops a change row, so it brings nothing back. `MeasurementsPage.tsx` `leaveOut`
    builds `set_own_removed` (inverse `…SetDimensionAdd(set, key)`) when no line of the set draws it, else clears the
    stack (`guideUndo.ts` `drawnIn`, `inverseOfSet`). Verified by reading both sides.
  - Why it matters: VA3b writes the same table for lines and views of a set ("in a set `…SetLeaveOut` of an added line
    deletes it" is already there for lines); the dimension row should say the same, and the plan's Review mode needs
    the third exception (a set's own measurement drawn by the set's lines → stack cleared). No row covers this path
    (implementer's candidate `VA2·C10(e)`). Route: orchestrator, fold UD.4 and add the row in VA3b or a later plan.
- **VA2 reviewer r1 (note): a set's own measurement that the set's lines draw is deleted with those lines without a
  question.**
  - Leaving it out of the set deletes it and its lines (backend above) and clears ⌘Z; no dialog, because GS.3 / the
    plan say "no dialog in a set". On the Original the same loss asks first (VA-D6). Behaviour unchanged from IC2 (the
    old ×), so not a regression.
  - Why it matters: it is the one place on the page where lines vanish with no question and no undo. Route: owner
    (via the narrative's "Choices made for you"); if the owner wants a question, the fix is `usage` of the set's lines
    and the existing removal dialog.
- **VA2 reviewer r1 (note): a change still queued when the item type or set changes is dropped, and the header says
  "Saved".**
  - `MeasurementsPage.tsx` `perform`: changes run one after the other (`inTurn`); when a change's turn comes after the
    scope changed, `step` is `null`, the attempt resolves and `save.track` reports success. Needs an earlier save still
    pending (a slow Mac) plus a typed name blurred just before choosing another type.
  - Why it matters: rare, but the one case where "Saved" shows for something never sent. Route: VA3b (the Views page
    reuses this `perform` shape for view, line and draft changes; the same rule there). Fix shape: reject (or track
    nothing) when a queued change is dropped for scope.
- **VA2 reviewer r1 (note): "+ Add from the shop" opens an empty menu when the shop has no eligible field.**
  - The caption `All shop fields are added.` shows only when `fields.length > 0`; with no field read (shop not set up,
    H6) the menu has neither items nor a text. Why it matters: a blank pop-up with no reason on a fresh install. Route:
    VA3b (text in §4.9, e.g. "No shop fields yet: set up Shopify first.").
- **VA2 reviewer r1 (note): three candidate tests trace to no plan row.** `va2_c5d_candidate_a_name_saves_after_a_pause_in_typing`
  (UD.6's 600 ms), `va2_c10d_candidate_add_in_a_set_uses_the_sets_command` (the measurement part of the retired
  `ic2_c11c`), `va2_task6_command_z_does_nothing_while_a_dialog_is_open` (U2 task 6). Each is declared in the Review log
  and guards a real contract line (UD.6, GS.3, UD.2). Route: orchestrator, fold them as rows of VA2 (retroactively) or
  of VA3b's regression list, or refuse with a reason.
- **VA2 reviewer r1 (note): two test edits outside the declared retirement list, both disclosed.** `va1_shell.test.tsx`
  `va1_c13b` (12 old sections, not 13) and `va1_c13c` (switches to Storage instead of Dimensions), and `ic2_c10b` lost
  its drag-grip assertion. Both fail only because of the declared removal of the old dimensions list (master plan §3
  Perimeter rule). Why it matters: the VA3b plan should list `va1_shell` among the files its removals touch. Route:
  VA3b plan.
- **VA2 reviewer r1 (note): old CSS left unused.** `.guide-row-label`, `.guide-row-hint`, `.guide-no-template` in
  `workspace.css` (~283–291) are used by nothing after VA2. Route: VA3b, which deletes the old
  section.
