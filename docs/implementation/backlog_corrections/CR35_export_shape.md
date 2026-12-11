# Backlog — CR35_export_shape

## Review r1 notes (opus, 2026-12-09)
- **After a publish that was under way fails, the reshape waits for the session's next scan.** ES4 (b) skips a session
  whose latest publish is at `held`…`describe`. Once that publish fails, only a note on the session (a change, a photo
  event) or a relaunch scans it again. C9(a) calls `illustrator_noted` by hand to show this. If the owner retries the
  publish right away and nothing noted the session, the retry uploads the drawing in the old shape. Why it matters: a
  drawing reaches the shop in a shape the setting does not name. That holds until a later redraw. A fix would note the
  session when a publish item ends `failed`. The narrative tells the owner the session "is redone at its next change or
  the next start".
- **`cr35_c8b` does not use the row's input.** The row keeps `"auto": false` while the setting changes. The test's
  `shape()` replaces the whole slot, so auto is back on for the last tick. The test still bites: `redraw_shape` runs
  before the candidates are queued, so taking `out_of_date` into the reshape would change the state and the sha first.
  Why it matters: the fixture has a second path (an auto draw) that the row meant to exclude. Keep `auto: false` in the
  slot written by `shape()` for that test.
- **`cr35_c2a`/`c2b` copy the production fit formula to get the inner edge.** The plan gives the edges as literals
  (`asdrawn(landscape, 1600)`, `asdrawn(portrait, 1200)`). The copied formula gives the same values, so the tests still
  fail on a wrong fit or offset. Why it matters: a test that re-derives the code's arithmetic can drift with the code.
  The plan's literals are the stronger form.
- **`place::stored_export_shape` reads an unknown recorded name as `as_drawn`.** This is a fourth `ExportShape::AsDrawn`
  in `crates/research/src`; the plan's grep expected only the two renders and the enum. Only a hand-edited database can
  reach it. With the setting at `as_drawn`, such a row would count as up to date and not be recomposed. Why it
  matters: the Review-mode grep check now has one known extra hit. Reading the unknown name as `None` (always
  recompose) would remove it.
