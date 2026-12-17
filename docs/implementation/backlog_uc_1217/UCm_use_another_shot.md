# UCm_use_another_shot — notes

Notes never block (flow.md §5). Each: what, why it matters, where it goes.

## Reviewer (r1, 2026-12-17, opus)

- **R1 — after Back to shot N the card shows "Out of date", not "Waiting · …", while the container's photo is drawn.**
  Assumption A2 makes the card show `queued`/`drawing` for a run of the **chosen** photo; after `shot_follow` the choice is
  gone, the row's source is still the old chosen photo, and the new run is for the container's photo, so `illustrations_list_of`
  (`actions.rs` ~1003) finds no open run for the card: after the lane's "Waiting…" clears it reads the old drawing as
  `out_of_date` (the next scan, A4) until the container's drawing lands. Same as any container change today (QS.2), so no
  wrong outcome; for a `draw` run (no AI drawing of the container's photo yet) it can last a minute. → a later illustrator
  phase (match the open run of `view_sources[V]` too, for every card, not only a chosen one).
- **R2 — the picker numbers photos "Photo 1…n" by picker position**, while the card says "Back to shot 2" by container
  number (A8). The two numberings are unrelated, which may confuse in the try-out. → owner's call in the narrative; a later
  UI pass (a file name or capture time in the photo DTO).
- **R3 — UCm·C6's photo has no adjusted preview** although the row says "a ready photo of the session". `shot_choose` does
  not check readiness (SC.1 does not ask it to), so the outcome is unaffected; the fixture just differs from the row's words.
  → none (record only).
