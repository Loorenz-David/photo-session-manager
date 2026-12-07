# ID1_engine — reviewer notes (never block; flow §5)

- **2026-12-07 r1 · vertical labels sit on their line.** `layer.rs` moves the label 9 px up before rotating, so a
  vertical (right/left) label straddles its own line ("45.5 cm" in the sideboard try-out has the line through it); the
  spike's `detail.py` puts the label on the outer side. Matters: readability of every height label.
- **2026-12-07 r1 · one drawing over the size target.** `cabinet_open` with two extent lines gives 192 KB (target
  ≤ 150 KB, reported not gated, master plan §6). Matters: shop page weight; revisit with F1's palette fix.
- **2026-12-07 r1 · C14(d) skips table-header dependencies.** The test skips every line starting with `[`, so a
  `[dependencies.psm-core]` table is not caught (the row says "any table"). Matters: HD7 guard has a blind spot.
- **2026-12-07 r1 · CLI lets an aligned line with a `floor` end through.** `cli::validate` rejects aligned extent/gap
  lines but not a `spots` line with one `floor` end (DI2.1: aligned needs two named ends). Matters: ID2's guide editor
  must validate it.
- **2026-12-07 r1 · thin assertions.** C1(b) checks only the silhouette's `x0` and one inner point (row: the whole
  filled square); C4(b) uses a 1-pixel mask instead of C4(a)'s input. Both still fail on the wrong outcome they target.
- **2026-12-07 r1 · lesson for the plans: C2(b) cannot tell Vision from a guess.** IoU-by-box ≥ 0.5 passed on a
  corner-colour mask covering 81 % of the photo (F2). A Vision row needs an outcome a guess cannot meet (e.g. the mask
  covers less than half the frame, or its box matches the drawing's box within a few %).
- **2026-12-07 r1 · lesson for the plans: reduction order.** 08D §6.3 stage 4 reduces the *styled drawing* before the
  line layer; the plan's C12(b) reduces the composed image. Either works only if the line colours survive (F1); fold
  the chosen order back into 08D or master plan §6.
- **2026-12-07 r1 · lesson for the plans: `line_svg` has no outline argument.** The registry signature
  (`line_svg(width, height, margin, lines, numbers)`) gives the layer no silhouette box, which pushed the implementer
  into F3's approximation.
- **2026-12-07 r1 · lesson for the plans: U3's unit command.** `cargo test … id1_render:: id1_cli::` is not valid
  (Cargo takes one filter); write two commands.
- **2026-12-07 r1 · lesson for the runner: Vision under the Codex sandbox.** The Codex sandbox cannot load Apple's ANE
  model; C2(b) fails there by environment. Fix sessions record it; the reviewer runs C2(b) outside the sandbox.
- **2026-12-07 r2 · faint fringe forced opaque.** `reduce_colours` maps every pixel with alpha 1–127 to an entry with
  alpha > 127, so Lanczos ringing and anti-alias fringe around lines and outlines become solid pixels (slightly bolder,
  jaggier strokes). Matters: line finish on the shop image; revisit with R2-1's fix.
- **2026-12-07 r2 · F1's test checks one pixel.** `id1_c12b_chest_dimension_ink_survives_lossless_webp` passes if any
  single pixel in a 7-row band equals ink; a line half lost would still pass. It does fail on r1's defect.
- **2026-12-07 r2 · lesson for the plans: no row guards the drawing's own colours.** C12(b) asserts ≤ 16 colours and a
  lossless round trip only; a palette that recolours the furniture (R2-1) passes every row. A render row should
  assert "no highlight-coloured pixel when nothing is highlighted" on more than one drawing.
