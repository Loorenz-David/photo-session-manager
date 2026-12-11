# Backlog — CR36_lines_across_and_sums

## Review r1 notes (opus, 2026-12-09)
- **A published view touched by the update does not redraw on a later guide-line change.** The switch writes
  `lines_snapshot=''` on every view it converted, including views of published sessions, and GS.7's `lines_differ` reads
  `''` as "no difference". So when the owner adds Width to the converted one-member sum, as book §21 rule 4 tells them
  to, those published views keep the old drawing. Published views the switch did not touch do redraw on the same kind
  of change. The old drawing stays until a member's value changes or someone presses Redraw. The plan chose this design
  ("What planning found"). Why it matters: book §21 rule 2 says a published drawing is kept only "until it is recomposed
  for another reason", and a guide-line change is such a reason. A fix: blank only the snapshots of unpublished
  sessions' rows, or write the new snapshot after the recompose for published rows too.
- **A sum with a Dimension member whose stored object has no string `value` is hidden without saying why.**
  `place::sum_value` counts such a member as missing, so the sum line is not drawn. `actions.rs` `captions` counts any
  JSON object as present, so the card names no member. This is probably unreachable, because a cleared field is
  deleted. Why it matters: book §21 rule 3 says "the card says which". Both functions should share one "has a value"
  test.
- **`line_set` / `set_line_set` on a sum slot do not refuse a member set that another sum on the view already has.**
  `ordered_sum_members` ("this sum is already on the view") runs only in `line_sum_add`. Example: the view has the sums
  [W, X] and [W, D]. Untick X in the first and D in the second, and the view holds two identical [W] lines. Why it
  matters: LA3 (b) means one sum per member set. The result is two identical lines drawn on top of each other.
- **App start now parses every stored line spec, once.** Until its flag is set, `ensure_lines_across_and_sums` runs
  `serde_json::from_str::<GuideLineSpec>` on every Original line, set change and set line, and it returns the error. One
  unparseable spec therefore stops the store from opening. Before this change, the same spec failed only the guide
  read. Why it matters: a single bad row (for example, hand-edited) stops the app from starting at the update, not just
  the illustrator. Skipping the row and logging it would keep the switch total.
