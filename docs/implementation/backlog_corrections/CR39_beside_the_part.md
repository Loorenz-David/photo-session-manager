# Backlog — CR39_beside_the_part

## Review r1 notes (opus, 2026-12-10)
- **A published Beside line that is switched off keeps its landed ends at the next value redraw.** On a published
  session a pure switch is skipped (BE7 (c)), and `redraw_values` then lets the next value change compose it through
  `settled_placements` over the stored geometry. For a switch *on* this is right: BE4 (c) re-places a Beside extent
  line stored without a side. For a switch *off*, every line has a stored entry and none is Beside, so the kept entry is
  used as stored: the Height's ends stay on the edge it had landed on (`a.x = 40` on a cabinet-left bench), while the
  spec says Right and no `"side"` is written. The line is drawn on the right (layout offsets from `spec.side`), but its
  extension lines run from the cabinet's top across the piece, and the stored ends no longer match what a fresh
  placement (`redraw_lines` on an unpublished session, `a.x = 359`) gives. Why it matters: after the switch, a published
  bench and an unpublished one get slightly different drawings, and later readers of the stored ends see the old side.
  BE4 (b)–(c) do not cover the switch-off case, so this is a contract gap, not an implementation slip. A fix: in
  `settled_placements`, re-place an `extent` rule-origin entry that has a stored `"side"` when the line is no longer
  Beside (the mirror of BE4 (c)).
- **C3(a) copies only `ic1_c3b_stacked_rows`'s inputs.** The row also names `cr36_lines.rs` ~265's input (an Across line
  with two Outside lines). That input is still guarded by `cr36_c4a` itself, which runs unchanged with `moved: false`, so
  "no moved line ⇒ today's rows" holds for it. Why it matters: only if `cr36_c4a` is later rewritten.
- **C7(a) does not assert the stored lines snapshot unchanged.** The row lists it with the drawing, geometry, calls,
  runs, change seq and events, which are all asserted. A snapshot written by the skip would not change what the owner
  sees (the next composition would still draw the switch through BE4 (c)), so it is not user-visible today. Why it
  matters: BE7 (c) says "no snapshot write", and nothing would catch one.
- **`place::land` mirrors all four number sides.** BE3 (c) says only the cross-axis pair is mirrored (Left ↔ Right for an
  up-down line, Above ↔ Below for a left-right line). `land` also flips Above ↔ Below on an up-down line and Left ↔ Right
  on a left-right one. The line card offers only Left/Right numbers for an up-down line and Above/Below for a
  left-right one, so the owner cannot set the off-axis case today. Why it matters: a spec written another way (an old
  row, a set override) would get its number moved to the other end of the line when it lands on the other side.
