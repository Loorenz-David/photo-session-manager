# Backlog notes — UCc_illustrator_accuracy (reviewer, 2026-12-16)

- **2026-12-16 r1 · the fill backstop compares two canvases that may not share a shape.** `placement_differs` (CS.2)
  compares the raw style answer's silhouette with the cut-out mask cropped to `style_box`. Offsets are shares of each
  canvas, so position is shape-safe, but fill is set pixels ÷ canvas area: when the image model answers a crop of one
  aspect (e.g. a tall chair, `style_rect` is not square) on a canvas of another (the provider's fixed output sizes), the
  fills differ by the padding alone and a good drawing can land in `needs_check` with "The drawing's position or size
  differs from the photo". The tests answer with exactly the crop (`fakes::drawing_of_crop`), so they cannot show it.
  Why it matters: a false backstop costs the owner a check per drawing. Watch `illustrator.stage … stage=backstop
  outcome=fill` against `illustrator.drawing … crop=` in the next usage logs; if it fires often, compare fills on the
  answer's silhouette bbox aspect or after fitting the crop into the answer canvas.
- **2026-12-16 r1 · `guide-advice` reads only the Original guides.** Lines a guide set adds (GS.2) are never advised
  (handoff assumption 6). Why it matters: a set's width/seat-depth/parts line set up the old way stays silent. Add the
  sets' lines if the owner uses sets for chairs or tables.
- **2026-12-16 r1 · a value change can now move an older drawing's model points.** `settled_placements` runs
  `measure_lines`, so a recomposition after a value change corrects stored model points more than 8 % off (no run, no
  `illustrator.measured` log line, only runs log it). Matches the plan's delegated choice ("value recompositions get
  it") and D13 keeps the canvas; noted because the owner may see a seat-depth line move on a drawing made before this
  phase, with nothing in the log saying why. A log line on recomposition would make it traceable.
- **2026-12-16 r1 · lesson for plans: row C6(a) arithmetic.** The plan writes "output 424 × 432 (box 300 × 400 plus 16
  px each side)"; 300 + 32 = 332 (row C6(b) uses 300 + 32). The test asserts 332 × 432, which is right; the handoff's
  table repeats "424". Planner: recompute pixel arithmetic in rows.
- **2026-12-16 r1 · the run-level backstop row fires on fill, not position.** C12(a)'s shifted `sideboard_front` is
  clipped by the shift (its piece spans the canvas width), so the run-level test reaches the `fill` branch; the
  `position` branch is proven only at the engine boundary (C7(a)). Both give the same reason and outcome to the user, so
  nothing is unproven at the user's boundary; a narrower piece would exercise `position` end to end if the log value
  `outcome=position` ever matters.
- **2026-12-16 r1 · U1 touched one research file.** "U1 changes no app file", but `1b18c422` adds `count: m` to
  `place.rs` `parts_questions` so the workspace compiles after `PartsQuestion.count`. Declared in the handoff; harmless
  (the research crate is not the app suite's area and U2 owns the file).
