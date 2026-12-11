# Backlog: VA3a_views_backend (reviewer notes; none of them blocks)

- **VA3a reviewer r1 (note): a hand-drawn Across gap line almost always loses its drawn height.**
  - `crates/illustrate/src/lines.rs` `across_height_of` returns `None` unless both ends round to the same pixel row
    (`ay != by || ay != y`). `setup::rule_for` passes the owner's ends; SN gives no y-candidate in the middle of an
    opening, so a dragged line's two ends usually differ by a pixel or two → `across_height` absent → pieces draw it at
    0.5, while As published (stored ends, `Origin::Human`) draws it where it was drawn.
  - Why it matters: the preview and the delivered drawings disagree for the commonest Across line. RC.4 does not say
    what to do with tilted ends; using the ends' mean y (as RC.2 (c) does for `at`) would fit. Route: orchestrator (fold
    RC.4), or VA3b's "Drawn at" control as the owner's correction.
- **VA3a reviewer r1 (note): legacy `parts` lines show `origin: none` on the example.**
  - `setup.rs` `lines_on_example` excludes `LineRule::Parts` from `rule` (the engine's `place` returns `NoOutline` for
    parts). §5 OE (2) lists "`parts` with its outline segment" as a `rule` line.
  - Why it matters: an existing view's Extensions line opens on the Views page as "Place it on the drawing" instead of
    drawn (VA-D19 "existing views open with their lines"). The contract names no engine path that places a parts line
    without a model answer. Route: orchestrator (say what "its outline segment" is, e.g. the extent on the line's side).
- **VA3a reviewer r1 (note): the rule choice uses the Original's shot inside a set.**
  - `setup.rs` `example_view_mask(view_id)` reads the Original guide's shot; `rule_for` (confirm, line move) and
    `example_outline(view)` use it, while `lines_on_example` and `example_render` use the set's shot (EX.1: "a set that
    changes the view's shot uses that shot's row").
  - Why it matters: confirming a line in a set whose view uses another shot picks the rule on the wrong drawing, or is
    refused when the Original's shot has no ready example. Route: VA3b (sets on the page) — pass the set to `rule_for`.
- **VA3a reviewer r1 (note): As published is not "exactly as a delivered drawing" for two line kinds.**
  - `example_render` gives every line `Origin::Human` at OE's ends: `drawn_layout` moves an Across gap only for
    `Origin::Rule`, so a legacy gap Across line is drawn at its measured row, not its across height; a parts line pushes
    one `DrawnLine` per entry at the same ends, so its numbers stack on one place (a piece draws one segment per part).
    `ComposeOptions::default()` vs the CR35 export shape was not verified.
  - Why it matters: VA-D14 promises the real composition. Route: VA3b (As published on screen) or orchestrator (SV.2:
    how a parts line is split on the example).
- **VA3a reviewer r1 (note): moving a parts line's ends renames its part and drops direction/flip.**
  - `commands/view_setup.rs` `view_line_move` builds `RuleDraft { part: None, … }`, so `rule_for` names the part after
    the measurement's label; the new spec keeps only `row`, `sum_of`, `distance`, `number_side` (handoff assumption).
  - Why it matters: an aligned or flipped line silently becomes straight/unflipped when its ends are dragged. Route:
    VA3b, or the fix cycle if cheap (carry `part`, `direction`, `flip` like `row`).
- **VA3a reviewer r1 (note): a refused Redraw replaces a ready example with `failed`.**
  - `example_begin` writes `failed · no_key|day_limit|offline` over the key's row, losing a ready drawing (EX.4 says
    "replacing any row for the key"). VA-D17 disables Redraw when the assistant is off, so only a race reaches it.
  - Route: orchestrator (EX.4: keep a ready row on a refusal?).
- **VA3a reviewer r1 (note): drafts' `created_at` is always 0.** `draft_add` passes 0 and `guide::draft_put` stores it;
  `drafts` orders by `created_at, id`, so order falls back to id. Route: VA4a (history turns carry times).
- **VA3a reviewer r1 (note): `rule_for` without a ready example answers `NotFound("ready example")`.** §4.9 has `the
  example drawing is not ready`. Route: VA3b/VA4a (whichever shows it).
- **VA3a reviewer r1 (note): three tests are thinner than their rows.** C10(c) does not "add a set"; C5(c) asserts only
  `distance`/`number_side`, not "equal to CR36's layout" (C1(c) covers the serialized shape); C4(a) recomputes the
  engine's Across formula by hand instead of calling `drawn_layout` (equal today). Route: none unless the code changes.
- **VA3a reviewer r1 (note): C3(a)'s row gives normalised SpotMap values.** The `SpotMap` holds pixels (as for spots);
  the test uses `(100, 400)`. Route: orchestrator (plan wording; VA5a's example call must convert to px).
- **VA3a reviewer r1 (note): `view_line_move` carries business logic in the command.** The command chooses which spec
  keys survive a move; H8 holds in spirit (the plan put `rule_for` in the command), but a `line_move` service method
  taking the ends would keep it out of Tauri. Route: VA4a (`setup_fix` moves ends too).
- **VA3a reviewer r1 (note): the U1/U2 Files lists named edits not made.** `spots.rs`, `compose.rs` unchanged (not
  needed); `testkit/…/va3a_examples.rs` not created (U2's rows live on the research harness, a recorded assumption).
  Route: none.
