# UCl_views_never_wait — notes

Notes never block (flow.md §5). Each: what, why it matters, where it goes.

## Implementer (r1, 2026-12-17, opus; plan Amendments v2 P11)

- **I1 — a scan-queued placing run re-places every view of its photo.** VW.3's placing run is an ordinary `place` job
  (`{photo_id, kind, note}`), so its delivery re-places every view whose source is the photo, as Draw does today
  (approval kept by `run.rs` `result`); a sibling view the owner had **removed** is rewritten as today. A scan-queued
  placing run should leave `removed` rows alone (needs the job to carry its views). → a later illustrator phase
  (`IllustratorJob` gains the views; `Runner::go` filters `views_of_photo` by them).

## Reviewer (r1, 2026-12-17, opus)

- **R1 — every template edit now also wakes the measuring tape.** `announce` calls `IllustratorApi::guide_saved`, which
  emits `AppEvent::GuideSaved`; `crates/integrations/src/measuring/mod.rs` ~332 answers it with `drawings_changed(None)`
  (all sessions). Every template edit (labels, presets, order) now makes the tape re-read drawings for all sessions,
  where before only guide saves did. Harmless now (no wrong outcome); watch for lag in the template editor. → a later tape/illustrator
  phase (a template-only note that does not emit `GuideSaved`, or the tape ignoring item types with no drawings).
- **R2 — three copies of the write wrappers.** `commands/templates.rs` `write`, `rules_write` and `comparisons_write` now
  repeat the bodies of `run`, `rules_run` and `comparisons_run` (service construction) to resolve the item type inside
  the blocking task. A change to how a service is built must be made twice. → tidy-up (let `run` take a "before" hook).
- **R3 — "Its shot is ready" (a view with no container) has no window test.** C10(a) lists only the ready card with a
  shot; the words are in `SHOT_WORDS` exactly as §4.3 says. Low risk (a view with no container has no photo, so the
  list never answers `ready` for it today). → none; record only.
- **R4 — the closing gate's single `cargo test --workspace --no-fail-fast` (~10.5 min) exceeds a Claude session's
  10-minute foreground limit.** The implementer ran it as three complementary commands (handoff Stamp). →
  orchestrator: master plan §11 may name that split as the gate's form.
- **R5 — C9 counts `IllustrationsChanged` from before the preview arrives.** `ucl_c9` takes `before` ahead of
  `preview_arrives`; today nothing on that path emits the event, so the count is the scan's, but a future emitter on
  `PhotoChanged` would make the assertion pass without VW.6. → none now; take `before` after the arrival if the test is
  touched.
