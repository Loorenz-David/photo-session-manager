# Backlog notes — UCe_drawing_framing (reviewer, 2026-12-16)

- **2026-12-16 r1 · the framing tool shows turn + flip in the opposite order from the renderer (pre-existing, photo tool;
  now reaches drawings).** The editor's picture carries `rotate(turns·90deg) scaleX(±1)` (`DrawingFrameEditor.tsx`,
  and the photo tool's `editorPicture.ts`, `composed.ts`). A CSS transform list applies right to left, so the picture is
  flipped first and turned second. The renderers (`crates/infra/src/imaging/render.rs` step 3 and the new
  `crates/illustrate/src/frame.rs`, both MC-28) turn first and flip second, in the turned frame. With an even turn count
  the two agree; with an odd count (90°/270°) **and** Flip horizontal they differ by a half turn: what Done produces is
  upside down compared with what the tool showed, and the crop lands on the mirrored part. Found by reading only (no
  probe run, flow.md §4). Why it matters: a wrong picture the user can see, though only in the rare turn + flip case. It
  was in the photo tool before this phase, and the plan requires reusing that tool, so it does not block UCe. Fix in one
  place for photos and drawings: `scaleX(±1) rotate(turns·90deg)`, or confirm by hand on a photo first (turn right
  once, flip, Done, compare the output file).
- **2026-12-16 r1 · `frame_set` stores in two transactions.** `reframe` writes `framing` in one research
  transaction, then the recomposed row (`store_redrawn`) in a second. If the app stops between the two, the row keeps
  its old WebP while `framing` is already the new value. The next recomposition (a value change, Done again, a render)
  repairs it, so this is minor. Why it matters: H4 (every step idempotent, resuming yields the same end state). Fold
  `store_framing` into `store_redrawn`'s transaction when this code is touched next.
- **2026-12-16 r1 · two lists of the states that can be framed.** The engine's `frameable` (`actions.rs`) and the
  window's `FRAMEABLE` (`DimensionStage.tsx`) each list to check / needs check / needs points. Why it matters: if one
  changes and the other does not, the button shows and the engine refuses it, or the reverse. A `can_frame` flag on the
  card DTO would leave one source.
- **2026-12-16 r1 · plan lesson: C1(b)'s fixture was impossible as written.** rect (0.25, 0, 0.5, 1) on a 400-wide
  layer keeps columns 100–299, so pixel (300, 50) is cut away. The implementer used (299, 50) → (199, 50), which tests
  the same rule. Planners: check a crop fixture's pixel against the half-open column range.
