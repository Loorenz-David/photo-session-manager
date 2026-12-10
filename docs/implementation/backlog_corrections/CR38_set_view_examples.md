# Backlog — CR38_set_view_examples

## Review r1 notes (opus, 2026-12-10)
- **C5(d)'s "the set's guide has the line" is already true before the confirm.** The plan row starts from C1(a)'s state
  (no line) and confirms a new drawn line. `cr38_c5d` starts from `with_line()` (C3(a)'s state, a Width line already set
  on the set's view by `set_line_set`) and revises that line (`line_id: Some(existing.id)`), so `set_get(TYPE, home)`
  has a Width line on `v` before `draft_confirm` runs. The test still fails on this phase's wrong outcomes: the chain
  `view_guide` → `rule_for` → `draft_confirm` refusing a set's view (`rule_for` was `NotFound` before CR38), or the line
  landing in the Original guide (the last assertion). But a confirm that wrote nothing would pass, and "exactly one
  line" is not counted. Why it matters: the row's "a new drawn line lands in the set's guide" is only shown indirectly.
  Fix if this row is touched again: start from C1(a)'s state with `line_id: None` and assert exactly one Width line on
  `v` in the set and none in the Original.
- **C4(b) cannot tell which piece was used.** The `sources()` fixture gives all three illustrations the same drawing
  (`sha`), so `drawing_sha == sha` would also hold if `example_use` took another piece. The option passed in is the
  right one by `illustration_id`, and `example_use` checks the option is among the offered ones. Why it matters: a Use
  that copied the wrong piece's drawing would not be caught here. Two different drawings in the fixture would close it.
- **Sub-outcomes not asserted.** C3(a): "both ends on the example's bottom edge" is checked only as a horizontal line
  spanning most of the width, and "one ExampleLine for Width" with `find`, not a count. C2(b): "no call" is not checked
  (the refusal comes before any call, so it cannot happen on today's code). Why it matters: a later change to these
  paths would be caught only by the VA3a tests.
- **A set's view on a shot its set has left out says "this shot has no photo yet".** `example_photo` takes a set's view's
  shot from `mechanisms::template::effective(template, Some(rule))`, which drops the shots the rule leaves out. If the
  owner leaves a shot out after adding a view on it, Make the example drawing refuses with "the shot has no example
  photo" and the window says "this shot has no photo yet; add it in Shooting templates", although the shot has a photo.
  Why it matters: the words send the owner to the wrong fix. VS2 does not name this case; the plan could either take the
  file from the rule's shot even when it is left out, or give the left-out case its own words.
