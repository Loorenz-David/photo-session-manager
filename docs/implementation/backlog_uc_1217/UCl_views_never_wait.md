# UCl_views_never_wait — notes

Notes never block (flow.md §5). Each: what, why it matters, where it goes.

## Implementer (r1, 2026-12-17, opus; plan Amendments v2 P11)

- **I1 — a scan-queued placing run re-places every view of its photo.** VW.3's placing run is an ordinary `place` job
  (`{photo_id, kind, note}`), so its delivery re-places every view whose source is the photo, as Draw does today
  (approval kept by `run.rs` `result`); a sibling view the owner had **removed** is rewritten as today. A scan-queued
  placing run should leave `removed` rows alone (needs the job to carry its views). → a later illustrator phase
  (`IllustratorJob` gains the views; `Runner::go` filters `views_of_photo` by them).
