# Backlog — CR33_published_not_drawn

## Review r1 notes (opus, 2026-12-09)
- **Lesson for plans: C2(b)'s `drawings_redrawn = true` could not be produced by the line change in ic2's fixture.**
  The only new line on Side is the unanswered spot, which is left unplaced, so the recompose gives the same WebP and
  PD2 (a) correctly records nothing. The test asserts every other outcome of the row after the line change and asserts
  `drawings_redrawn` after the next value change (Depth 42 → 60). Why it matters: a row whose expected outcome needs a
  new WebP must use a fixture whose step actually changes the pixels. The place run being withheld, which is what the row
  exists for, is fully observed. C4(a) already proves a no-call redraw on a published session records `drawing_redrawn`.
- **Lesson for plans: C4(d) said "no `session_changes` row for the session", but A10 writes `arrival` and `app` rows on
  every session, published or not.** The test compares the rows before the delivery with the rows after the delivery
  and the redraw, and checks `change_seq` and `changes = None`. That observes PD2 (c) exactly. Why it matters: a row
  that states an absence over a whole table must allow for the other writers of that table.
- **`redraw_lines` still reads `illustrator_settings()` to decide `withheld`.** Implement assumption 1 says the settings
  are read once at the top of `scan_session`. The second read gives the same value within a turn, so nothing a user can
  see changes. Why it matters: `withheld` is "auto on and only publishing stopped it". Passing `auto` in, or passing a
  small enum in place of `may_queue`, would keep the rule in one place.
- **The v19 notes on `master_plan_illustrator.md` (DI5.2, DI5.6, GS.7 (b), PB.6, §4.8) are not folded yet** (0 mentions
  of PD1 or `drawing_redrawn` in that file at review). `master_plan_corrections.md` §5 v19 notes assign this to the
  orchestrator. Why it matters: a future illustrator plan that reads only DI5.2 or PB.6 would find the old trigger rule and
  the `app` kind.
