# Backlog — CR37_nothing_to_draw

## Review r1 notes (opus, 2026-12-10)
- **A run's result can overwrite a Not on this piece / Show it again made while the run was working.** `run.rs` `result`
  reads each view's marks with `stored_not_on_piece` before its write transaction and writes `kept_not_on_piece` of that
  copy inside it. `change_not_on_piece` does not refuse a row whose photo has an open run. Example: a `place` run for the
  piece is working, and the strip still shows the Needs points card it loaded before. The photographer presses Not on this
  piece; a moment later the run finishes and writes back the marks it read before, so the line is asked again. This is
  unlikely, because the card normally shows "drawing" while a run of its photo is open. Why it matters: NV4's invariant
  says "a mark changes only by Not on this piece, Show it again, or the first composition after its line changed". A
  fix: read the marks inside the result transaction, or refuse the two actions while a run of the row's photo is open.
- **Four rows have a sub-outcome their test does not assert.** C5(a): "the Leg gap geometry entry kept (`a` null)".
  C5(d): the reason `Show where "Leg gap" goes` after Show it again. C7(a): `approved` as before. C6(d): the Leg gap
  entry's `origin` `model`. Other tests or the same test cover each one through the same code path: `geometry_json` is
  over every line, and C3(d) reads the reason through `recomposed`'s label fill. Why it matters: a later change to one
  of these paths would be caught only indirectly.
- **`cr37_c9a_bindings_invoke_the_two_commands` checks the generated `bindings.ts` text exactly.** A specta upgrade that
  changes its formatting would turn the test red with no change in behaviour (flow §4's over-engineering test). The plan
  row asked for this text. A looser check, such as the command name and `{ id, lineId }`, would be enough.
- **Plans that add a service export should name `apps/desktop/src/lib/query/readGuard.ts`.** The CR30 read guard
  (`cr30_c14a`) requires every export of `src/services/*` to be classified. CR37's implementer had to touch it as a
  deviation outside the plan's perimeter. Lesson for the planner and the coordinator: list it in the files of any unit
  that adds a service function.
