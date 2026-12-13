# MT1A_activity_signal — reviewer notes (non-blocking)

Notes never block (flow §5). Each: what, why it matters, where it should land.

## Review r1 (opus, 2026-12-12)

- **N1 · The plan's Goal and its row C1(b) disagree on a press while the memory loads (plan lesson).** The Goal lists
  "a press while memory loads" among presses that signal; row C1(b) says a press while the tape is `syncing` signals
  nothing. The tape service classifies every item inside the sync window as `origin = stored` (MC-MT4), so a real
  press made during a memory sync is indistinguishable from a stored reading and does not signal; the code follows the
  row and 10I. Why it matters: a planner reading the Goal alone would expect the opposite. Destination: orchestrator
  (plan wording; no code change).
- **N2 · A refused negative press is not activity.** `tape.refused` (negative length) produces no reading (10I §Device
  behaviour: "a negative length produces no reading"), so it sends no `TapePress`, although the run shows the
  `negative` notice to the photographer who pressed. Consistent with the book as written (MC-MG9 §1 (d) ties a press to
  `origin = live` readings); harmless in practice (the next real press or click signals). Destination: owner, only if
  they want every physical press counted (09D MC-MG9 §1 (d) wording).
- **N3 · The edits that record no step have no test of their own.** Item type (`session_actions::set_type`) and
  SKU/barcode (`item_update_identity`) send `Edit` beside their write; no criterion row names them, so a regression
  there would pass the suite. Not a B2 (no row); recorded so a later milestone that touches these paths can add a row
  if it wants one. Destination: none required (informational).
