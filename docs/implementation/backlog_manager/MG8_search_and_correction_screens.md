# Backlog: MG8_search_and_correction_screens (reviewer notes; none of them blocks)

- **MG8 reviewer r1 (note): the held completions look clickable but do nothing.**
  - `HeldList` renders the kit's `ItemList`, whose rows are `<button>`s, with `onSelect={() => undefined}`. On
    Settings → Manager each "PSMT-02 · Manager refused the key" line has a hover and a focus ring like a selectable row,
    and clicking it does nothing.
  - Why it matters: it looks like a control that is broken. Route: the next Settings-kit or Manager screen pass. Either
    the kit gains a read-only row (no button), or the list becomes plain text in the kit's section look.
- **MG8 reviewer r1 (note): while Manager starts, a box that drops below 3 characters leaves the Mac's search waiting.**
  - `useManagerSearch` (Mac) sends nothing when the text goes under 3 characters. The Mac's kept search for the old text
    is still "waiting" (MC-MG15 §2: "a search while its query is still the box's"). It is released only when another
    search replaces it or the dialog closes (`searchItemsSupplierStop`). After `READY` the Mac re-sends the old text's
    search once, and the window ignores the answer because its text differs.
  - Why it matters: one extra search call to Manager, and the wake flow keeps a joiner a little longer than the book
    says. Nobody sees it. Route: none unless seen. A fix would call `searchItemsSupplierStop()` when the box leaves the
    3…128 range after Manager was asked.
- **MG8 reviewer r1 (note, test): `mg8_c13b` reads source text.**
  - Besides the rendered DOM (no inline style; every class is a `ph-` class of `phone.css`), it asserts that
    `ManagerGroup.tsx`'s source has no `style=`, and it slices `phone.css` from the comment `/* MG8·U3`. Renaming that
    comment, or moving the rules, would break the test with no change of behaviour (flow §4's over-engineering test).
  - Why it matters: low. The DOM half already proves the row. Route: if the file is touched again, drop the two
    source-text assertions, or find the rules by their class names instead of the comment.
- **MG8 reviewer r1 (note): the correction dialog reads its SKU through `sessionDeletePreview`.**
  - The menu has only the session id, so `CorrectionDialog` borrows the delete dialog's preview read to name the SKU (a
    declared assumption). It works, but a later change to the delete preview (for example, dropping `sku` or making it
    expensive) would change the correction dialog's sentence.
  - Why it matters: hidden coupling. Route: none now. If `work_item` is ever touched, it could answer the SKU itself.
- **MG8 reviewer r1 (lesson for the plans): the plan's counts are out of date.**
  - The plan's "How to work" line and unit table, and `master_plan_manager.md` §7, say 2 units, 9 criteria and 23 rows.
    The file holds 3 units, 13 criteria and 33 rows (Unit 3 was added by the owner on 2026-12-11). The Review mode
    commands also omit `src/phone`, which Unit 3 changes; the reviewer ran it too (green).
  - Why it matters: a count that is typed by hand, not derived, misleads the next session (charter manifest property 3).
    Route: coordinator, when it closes the milestone (update §7's row and the plan's table).
