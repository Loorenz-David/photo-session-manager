# Backlog — CR43_place_points_parts

## Review r1 notes (opus, 2026-12-11)
- **The drawing's own reason still names an example-rule line by its field key.** `place.rs` ~1421 builds
  `Show where "<name>" goes` with `dimension_name(guide, line.dimension_id, &HashMap::new())`, so a guide dimension
  without its own label reads e.g. `Show where "measurements.extensions" goes` on the card. CR43 kept it on purpose
  (PX5: the drawing's reasons unchanged), but it now contradicts the new guide rule "a line's name for the owner is the
  Lines list's, never from an empty labels map" (`03_rules_and_principles.md`). Why it matters: the same field-key
  defect E26 fixed in Settings is still visible on the card. A later correction can pass `field_labels()` there (the
  reason is computed in the redraw path, so the labels must be read where `place::view_outcome` runs).
- **After Done stays open on a half-placed part, the next click moves its start instead of placing its end.**
  `PlacePoints.done()` sets `clicked` to `missing[0].a ? 'b' : 'a'` from the service's answer, which never carries a
  half part, so it is always `'a'`, even when a kept draft (C4(g)) already has the start. Literal to PX3 (b) ("the next
  click places its first missing end" of `missing[0]`), but leaving `clicked` at `null` would let the draft decide
  (`b`). Why it matters: the owner who placed one end, pressed Done and then taps the other end sees the start jump.
  Edge case; one line.
- **`cr40_cut_at_crossings.rs` also made `LEG` `pub(crate)`**, not only `ready_table_example`. The plan said "nothing
  else in that file changes" and named `va4a_setup_call::LEG` (already `pub(crate)`, same value) for the fixture.
  Harmless test-visibility change; recorded so the perimeter stays exact.
- **The closing gate's bare `npm test` has no root `package.json`.** The implementer ran it in `apps/desktop` (2,125
  tests). Planning lesson: write the closing gate as `cd apps/desktop && npm test`.
