# Backlog — CR40_cut_at_crossings

## Review r1 notes (opus, 2026-12-10)
- **`compose_view` computes the crossing pairs on every composition, but only Try on reads them.** XG8 (a) has
  `compose_view` fill `Composed.crossings` with `cross::pairs`. That is a second `cross::strokes` pass (the WebP's
  `line_svg` already ran one) plus one re-layout of each pair's `first` line on the other side. It runs for every piece
  drawn while shooting, every recompose and every Try on, and nothing but `try_on` reads the result. Why it matters:
  it is pure geometry with no call, so it costs little today. But it adds unread work to the shooting path, and that
  work grows with the number of lines and crossings. A later change could compute the pairs in `try_on` only (from
  `drawn`, the cleared drawing and its mask) and keep `Composed` free of Settings data. Plan-level (XG8 (a) asks for it),
  so this is a lesson for the contract, not an implementation slip.
- **One absence check in the window test waits a fixed 20 ms.** `cr40_c8c` (its second half: no ready example) sleeps
  20 ms, then asserts there is no note. The mock answers on a microtask, so today the check fails if the `ready` gate is
  removed. On a very slow machine, though, it could pass before the read lands. Why it matters: a guard like this can
  pass when it should fail. Low, because the gate is one `enabled:` flag that the first half and C8(a) also exercise.
- **Stale cross-references, waiting for the orchestrator to fold them** (the plan's v26 notes say so): book `08D` §16
  rule 2 (catalogue lines: an extension line is cut where it crosses), `master_plan_illustrator.md` §4.1 (`line_svg`
  draws pieces) and `master_plan_settings.md` EX (SV.2 As published) / TO (Try on, `TryResult.crossings`). Why it
  matters: a later planner reading those sections alone would miss the cut and plan against the old strokes.
