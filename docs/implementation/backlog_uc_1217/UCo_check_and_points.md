# UCo_check_and_points — notes

Notes never block (flow.md §5). Each: what, why it matters, where it goes.

## Reviewer (r1, 2026-12-17, opus)

- **R1 — `uco_c10d_lines_missing_alone_offers_check` has no plan row.** It isolates CP.6's "the Check button when the
  count is above 0" (C10(a)/(b) show the button but also have another reason to offer it), so it traces to the contract and
  is not over-engineered; recorded so the trace stays honest. → none (record only).
- **R2 — an open space that reaches the crop or canvas edge is not filled.** `Mask::filled` fills only regions touching no
  edge, so a piece cut off by the photo's own frame (or a drawing touching the AI canvas edge) keeps its enclosed space open
  on that side, and the fill/IoU comparison falls back to the old behaviour for it. The style crop adds a margin around the
  cut-out, so this needs a piece that touches the photo edge; worth watching in the hardware try-out. → a later illustrator
  accuracy phase, only if a real drawing is flagged this way.
- **R3 — each publish preview now lists the illustrator's cards once per item that sends drawings** (one research
  transaction and one `illustrator.listed` line each). Expected by the plan's hazards; for a many-session publish the preview
  does that many extra reads. → none unless the Publish window feels slow to open (then: a lighter unplaced query).
