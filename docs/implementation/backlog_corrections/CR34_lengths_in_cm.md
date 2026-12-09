# Backlog — CR34_lengths_in_cm

## Review r1 notes (opus, 2026-12-09)
- **A field change can recompose a drawing once, with the same picture, where a set leaves that line out.** LC4 (e)
  re-keys the snapshot of every drawing on a view that has a line of the dimension. `guide::dimension_field` follows that
  literally: it adds the new key even for a session whose set in use leaves the line out, or a session of another set when
  the line is a set's own. That session's `shown_values` lacks the key, so the next `redraw_values` sees shown ≠ stored and
  recomposes. The picture, state, approval and WebP hash stay the same, so there is no `session_changes` row. Only
  `changed_at` moves and one `illustrator.redrawn … reason=values` line is logged. Why it matters: invariant LC4 says a
  field change alone never changes a delivered drawing. Writing the new key only where the session's effective lines
  show the dimension would keep `changed_at` too. C11 covers the Original only.
- **Lesson for plans: LC4 (d) checks an Original field change against the Original only.** If a set already added its own
  dimension on field X, changing an Original dimension to X is accepted. That set's effective guide then shows two
  dimensions with the same field. `field_change_allowed` does exactly what LC4 (d) says. Why it matters: one field drawn
  twice on a view, with two rows in the guide, is a confusing state that no row covers. The contract could also check
  every set's added dimensions.
- **Lesson for plans: the try-out says adding Extensions makes a Repeated parts line appear.** `dimension_add` adds no
  line. A new view's starting lines skip list fields (implement assumption 7). The person adds the line in the view's line
  editor, and `line_add` starts it as `parts`. Why it matters: an owner who follows the steps literally finds no line and
  thinks the feature is missing. The narrative now says to add the line.
- **The phone's list accepts what JavaScript reads as a number.** `listValue` uses `Number.isFinite(Number(entry))`, so
  `1e3` is sent. It also does not check the shop's minimum, so `-5` is sent. The core then stores the whole list verbatim
  with `valid` false (MC-9). LC8 (i) does not ask for either check. Why it matters: the Mac's form refuses these entries
  in the box. On the phone the whole list turns invalid instead and is not published until fixed on the Mac. The form's
  `DECIMAL` pattern and min/max check could be shared.
- **`writer/input.rs`: the doc line "`writer::input::build` (WC2 "Input"), as a free function." now sits above
  `fact_text`.** `build` lost its comment. Cosmetic. Why it matters: the next reader of the writer input takes
  `fact_text` for the WC2 entry point.

## Defect found by the owner after approval (2026-12-09, fixed by the orchestrator)
- A table with `measurements.extensions` set in the shop showed an empty Extensions field. `apply_remote`
  (`crates/core/src/services/attributes.rs`) skipped every field for which `takes_no_default` holds, and LC1 put
  `decimal_list` in that set, so a linked product's list was never read into the form. Fixed with
  `never_read_from_shop` (photo lists, references, the title); regression test
  `crates/testkit/tests/suite/cr34_shop_read.rs` (failed before the fix: the form showed no value).
- Lesson for plans: when a contract widens a shared predicate (`takes_no_default`), list its callers and say for each
  whether the new kind belongs there; the plan's rows covered defaults and saved values, not the shop read that
  reused the same predicate.
