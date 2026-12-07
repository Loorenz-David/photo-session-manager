# Backlog — IC1_look_and_defects (reviewer notes; none blocks)

- **2026-12-07 r1 · C2(a)'s gap exclusion is wider than the gap.** `ic1_c2a` (and the re-derived `line_covered` in
  `id1_render.rs`) skip ±170 px around the midpoint, while the drawn gap is about ±129 px ("120 cm") / ±137 px
  ("45.5 cm") on the 1600 px output (reviewer probe). About 40 px of line on each side of the number is not checked.
  Matters a little: a gap that grew to twice the number's width would stay green.
- **2026-12-07 r1 · C2(b) checks a window narrower than the number.** `ic1_c2b` counts `TEXT` pixels within ±45 px of
  the midpoint (the number is about 160 px wide), and checks "no `LINE` pixel" only in that window's box. The compose
  step's number clearing keeps production correct today; the test would not see a line crossing the outer characters.
- **2026-12-07 r1 · C2(d)'s aligned angles are not asserted in IC1.** Only `rotate(-90 ` on a right line is checked;
  the re-derived `id1_c8d_vertical_angles` covers 90°/270° → −90°. 0°, 45°, 135°, 180° keep the pre-IC1 behaviour
  (unchanged code path), so low risk.
- **2026-12-07 r1 · C3(d) is asserted on `stacked_rows`, not on `compose`.** Reading `line_svg` confirms an unplaced
  line is skipped and takes no row; the row's boundary was the composed image.
- **2026-12-07 r1 · C5(d) starts from an empty slot, not from C5(c)'s migrated slot.** Still discriminating (a
  version-2 slot keeps `medium`); the row's sequence was not followed literally.
- **2026-12-07 r1 · the refusal under Side does not name the holder.** Plan U3 task 4 says "(+ the holder's name when
  known)"; SL.6 only requires "<Side> row <n> already has a line", which is shown. The `line_id` is in the error data,
  so the editor could add "(Width)" cheaply.
- **2026-12-07 r1 · `ic1_c2c` asserts `!svg.contains("L0 0 L")`.** The string can never appear in this SVG (every
  path has two points offset by the margin), so the line proves nothing; drop it with the C2(c) repair.
- **2026-12-07 r1 · review visual check made through `compose`, not the CLI.** The reviewer composed
  `sideboard_front.v2` through `compose` (the CLI's `draw` adds only `reduce_colours(.., 16)` and `webp_lossless`,
  both identity on this output by C1(c)): dark warm outlines, cream fills, light lines with slash ticks, the number in
  a gap. Plan lesson: name the CLI's view/values file format in Review mode, or say `compose` is enough.
