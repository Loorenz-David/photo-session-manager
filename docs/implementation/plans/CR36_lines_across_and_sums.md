---
phase: CR36_lines_across_and_sums
title: Lines across what they measure, extension lines that stop at the piece, sum lines — extension lines start a small gap outside the drawing's outline (measured ends never move); each line is drawn Outside (today) or Across (on what it measures, no extension lines), a gap line Across by default at a height chosen in the editor (the middle of the opening by default); a sum line draws the sum in cm of two or more dimensions, named "A + B", not drawn while a member has no value (the card says which), redrawn with no call when a member changes; the parts "Show the total" switch becomes a sum line; at the update every gap line reads Across and every unpublished drawing is recomposed once without a call
difficulty: high
projection: no
depends_on: [CR35_export_shape]
blocked_on: none
---
# CR36 — Lines across what they measure, extension lines that stop at the piece, sum lines (changelog E19; book `08D` §21 rules 1–4)

**Tracker:** APPROVED (2026-12-09, opus: review r1 APPROVED_WITH_NOTES; perimeter = the 6 checkpoints' declared paths; Review-mode commands all green (engine 15, core 14, research 64, suite illustrator 118, settings UI 329); all 63 rows have a boundary test that fails on a wrong outcome; U1–U3 (Codex, no session notes) read in full; H1–H8 hold; 4 notes in `backlog_corrections/CR36_lines_across_and_sums.md`)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
`master_plan_corrections.md` §5 **LA** (LA1–LA6): (U1) the engine's extension lines start at the outline plus a gap
(LA1) and its Across placement (LA2 (d)–(g)); (U2) the stored placement and opening height, read with a default, in core,
the service and research (LA2 (a)–(c), (h)–(k)); (U3) sum lines: their slot, value, name, missing-member caption and
redraws, and the parts total retired (LA3, LA4); (U4) the line editor (LA5); (U5) the update-time switch and the one
recompose of unpublished drawings through CR35's path, and the guide (LA6).
**Not here:** a new line rule; moving or re-asking the measured ends (rule 1 keeps them); the spots call's question
(unchanged: an Across spots line uses the same two ends); a sum of sums; a sum across views; inches; the phone (it shows no
guide and no drawing); the publish flow; the drawings already in the shop (they keep theirs until a recompose for another
reason, book §21 rule 2); the style call.

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 5 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR36·C<n>(<row>)`. Tests are named after their row (`cr36_c1a_<slug>`).
- **Open details:** book `08D` §21 (rules 1–4), §5.1 (one dimension per view), §5.3 (line rules, halo), §5.4 (numbers),
  §6 (no-call redraws keep approval), §19 rules 1 and 4, §20 rule 4; `master_plan_corrections.md` §5 **LA**, §4.31, §6
  v22, §8 v22; §5 **ES** (CR35's recompose), **LC** (CR34: parts lines, LC4 (e) re-key), **PD** (CR33: published);
  `master_plan_illustrator.md` §5 DI2 (line rules), GS.7 (line redraw), DI5.7 (value redraw); then the smallest option.
  Record each under **Assumptions** in the Review log.
- §3's Perimeter rule applies. Existing suites stay green unchanged, except these **declared additions and
  re-derivations** (each listed in the handoff):
  - every engine `LineSpec { … }` struct literal gains `placement: LinePlacement::Outside, across_height: 0.5` (or
    `..LineSpec::default()` if the implementer adds a `Default`): `crates/research/src/illustrator/place.rs` (~63, the
    fallback), `crates/illustrate/src/layer.rs` (~248, its tests), `crates/illustrate/tests/engine/{ic1_look.rs (~25,
    ~591), id1_render.rs (~24, ~137, ~207, ~276, ~465), id1_lines.rs (~15, ~359, ~420), cr35_frame.rs (~18)}`;
  - every `GuideLineSpec { … }` struct literal gains `placement: None, across_height: None, sum_of: Vec::new()`:
    `crates/core/src/services/dimension_guide.rs` (~1024–1040, `new_line_spec`), `crates/testkit/tests/suite/
    illustrator/ic2_sets.rs` (~1206);
  - the three `line_svg(…)` calls of `crates/illustrate/tests/engine/ic1_look.rs` gain a last argument `None` (no mask:
    today's extension start, LA1 (e));
  - the exact column lists of `illustrations` in `crates/testkit/tests/suite/p01_storage_identity.rs` (~312–330) and
    `crates/testkit/tests/suite/illustrator/id2_guide.rs` (~160–175) gain `layout_version`;
  - **re-derived** (book §21 rule 4 retires the total): `crates/research/tests/engine/cr34_parts.rs`
    `cr34_c15b_the_total` (its total becomes a sum line of Extensions alone, exactly as the switch writes it; U3 task 7),
    and
    `apps/desktop/src/features/settings/__tests__/cr34_parts_editor.test.tsx` `cr34_c19a` (asserts the checkbox "Show
    the total" is absent), `cr34_c19b` (no checkbox step: two saves, the last `{ rule: 'parts', part: 'drawer', total:
    false, side: 'bottom', row: 0, direction: 'straight', flip: false }`, summary `Repeated parts · drawer · bottom · row
    1`), `cr34_c19c` (only its second half: three segments, no `guide-part-total`).
  Any other re-derived test (an engine composition read along an extension line that now starts at the outline) is
  named in the handoff with the reason.
- **CR32's plan check judges every new statement** (`cr32_query_plans`). The switch's reads of the guide tables are
  scans of SETTLED tables; its only write to a GROWING table is `UPDATE illustrations SET lines_snapshot='' WHERE
  view_id=?1` (index `illustrations_view`); `layout_version`'s read and write key by `(session_id, view_id)`, as
  `export_shape`'s do; the flag is the `settings` primary key. If the check still flags one of the switch's statements,
  add an `AllowKind::Start` entry (it runs once ever) with that reason and name it in the handoff.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR36_lines_across_and_sums.md`.
- **Implementer:** the runner default (Codex; Claude Opus when Codex is out). The plan sets no `implementer:` key.
- **Never in the suite:** the network, Capture One, the shop, a real model. The fakes of the research harness
  (`crates/research/tests/engine/harness.rs`, `id2_runs.rs`'s `Ill`) and `TestApp`.
- **"Before the update" in a fixture.** The switch runs at every store open until its flag is set, so a fixture makes an
  old state by writing it, deleting the flag and reopening: `DELETE FROM settings WHERE key='guide_lines_e19'`, then
  `TestApp::kill_and_restart()` (suite) or the research harness's `restart()` (`harness.rs` ~463: it reopens the store and
  runs the ensure steps; `relaunch()` does **not**). An old parts total is written by SQL (the service refuses it now):
  `UPDATE dimension_guide_lines SET spec=json_set(spec,'$.total',json('true')) WHERE id=?1`. A drawing composed before
  CR36 is `UPDATE illustrations SET layout_version=0 WHERE id=?1`.
- **A published session** is CR33's (`cr34_parts.rs` `publish`). **A model call** = a row of `research_calls`
  (`cr34_parts.rs` `all_calls`). **The log** is captured as `cr34_parts.rs` `logged` captures it.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The engine: extension lines start at the outline + gap; Across lines (gap at the opening's height, spots and human ends between their ends), no row taken (LA1, LA2 (d)–(g)) | 5 | 15 | yes (engine) |
| U2 | The stored placement and opening height: read with the rule's default, validated, trimmed; the service's place rule; research's engine spec and redraws (LA2 (a)–(c), (h)–(k)) | 4 | 11 | yes (core, research) |
| U3 | Sum lines: slot, service API and commands, effective guide, value, name, caption, member-change redraws; the parts total retired (LA3, LA4) | 4 | 14 | yes (core, infra, research, desktop commands, bindings) |
| U4 | The line editor: Placement, Height in the opening, Sum of…, the total switch removed (LA5) | 4 | 11 | yes (window settings) |
| U5 | The update-time switch (Original and sets) and the one recompose of unpublished drawings; the guide (LA6) | 4 | 12 | yes (infra ensure, research; guide) |
| **Total** | | **21** | **63** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §5 **LA**, §4.31, §6 v22, §8 v22; §3 (Perimeter rule, Row ids, Data); §5 **ES** (ES3 (c),
  ES4: the recompose this milestone extends), **LC** (LC4 (e), LC6, LC7), **PD** (PD1, PD2).
- `master_plan_illustrator.md` §4.1, §5 DI2, DI5.7, GS (GS.3, GS.7, GS.9).
- Book `08D` §21, §5.1, §5.3, §5.4, §6, §19, §20 rule 4.
- Code: `crates/illustrate/src/{lines.rs (LineSpec, place, layout), layer.rs (Metrics, DrawnLine, stacked_rows,
  canvas_margin, line_svg), compose.rs, mask.rs}`; `crates/core/src/domain/dimension_guide.rs` (GuideLineSpec, Raw,
  LineRule, validate, trimmed); `crates/core/src/mechanisms/dimension_guide.rs` (effective, marked); `crates/core/src/
  services/dimension_guide.rs` (line_set ~798, line_add ~858, set_line_set ~372, set_line_add ~456, dimension_usage ~648,
  dimension_remove ~664, replace ~934, rule_allowed ~996, new_line_spec ~1024, next_free_row); `crates/infra/src/sqlite/
  {guide.rs (read, replace ~279, set_read, set_replace, dimension_field ~166), ensure.rs (ensure_guide_set_tables),
  store.rs (open_with_default_shape, mark_previews_stale_once)}`; `crates/research/src/illustrator/{place.rs (line_spec,
  lines_snapshot, line_key ~163, place_lines, placements_from_geometry, label_for ~644, drawn_lines ~684, drawn_view,
  shown_values, compose_view, store_export_shape), actions.rs (store_redrawn ~112, recomposed, redraw_lines ~257,
  redraw_values ~375, redraw_shape ~488, illustrations_list ~604, illustration_points_get ~1038, captions ~1382, line_name
  ~1414), run.rs (~634, ~778, the result unit), trigger.rs (scan_session)}`; `apps/desktop/src-tauri/src/commands/
  dimension_guide.rs` (line add/set commands ~461–640); `apps/desktop/src/features/settings/{DimensionLineEditor.tsx,
  DimensionsSection.tsx}`; `apps/desktop/src/features/workspace/DimensionCard.tsx` (captions ~135).
- Tests to copy from: `crates/illustrate/tests/engine/id1_lines.rs` (`spec`, `place`, `xy_near`), `ic1_look.rs`
  (`svg_paths`, `path_points`), `cr35_frame.rs`; `crates/research/tests/engine/cr34_parts.rs` (`tables_undrawn`,
  `tables`, `drawn`, `segments`, `labels`, `all_calls`, `value_event`, `publish`, `logged`), `cr34_lengths.rs`
  (`decimal`, `with_definitions`, `put_json`, `dimension_of`, `guides`), `cr35_shape.rs` (`delivered`, `size`, `changes`);
  `crates/testkit/tests/suite/illustrator/ic2_sets.rs` (`fx`, `guide`, `rules`, `line`, `ic2_c1a_schema_and_reopen`);
  `apps/desktop/src/features/settings/__tests__/cr34_parts_editor.test.tsx` (`editing`, `guide`).

## What planning found (verified in code on this branch, 2026-12-09, HEAD fb762c12; code as at 234225db)
- **Extension lines start at the measured end.** `lines::layout` (`lines.rs` ~317–372) returns `extensions:
  [(ends.a, u), (ends.b, v)]`; `layer::line_svg` (~120–175) draws each from `from + dir·0.25·tick` to `to + dir·0.4·tick`.
  An end inside the piece (the side view's clearance under the apron) therefore starts inside the drawing and crosses
  the leg on its way out. `line_svg` has the outline box only, not the mask; `compose` builds the alpha mask of the
  drawing in the same function, so the mask is at hand where the SVG is made.
- **A gap line is placed at the gap's row and drawn outside.** `place()` finds a gap at `y = y1 − round(at·(y1 − y0))` and
  its outermost span `(runs.first.1 + 1, runs.last.0 − 1)` (the inner edges at that row); `layout` then puts the
  dimension line below the outline (row 0 = `base` beyond it) with two long extension lines: the owner's "109 cm under
  the piece". The default `at` is 0.10 (book §5.3), so the measured ends sit low in the opening.
- **Specs are JSON with a hand-written reader.** `GuideLineSpec` (`dimension_guide.rs`) is `#[serde(flatten)] rule` +
  `side`, `row`, `direction`, `flip`, read through `Raw` (the direction default depends on the rule). New optional keys
  read with a default need **no data migration**: an absent `placement` is the rule's default, so every stored gap line
  reads Across with no write (book §21 rule 2's "every existing gap line becomes Across").
- **One dimension per view is a key, not only a rule.** `dimension_guide_lines` has `UNIQUE(view_id, dimension_id)`,
  `dimension_guide_set_lines` `UNIQUE(set_id, view_id, dimension_id)`, and every line API is addressed by `(view_id,
  dimension_id)` (`line_set`, `line_add`, `set_line_set`, `set_line_add`; `DimensionAlreadyInView`). A sum line beside its
  members' lines needs its own `dimension_id`: a slot no dimension can have (LA3 (a)).
- **A line's value is one key today.** `place::line_key` (~163) maps a line to one attribute key; `shown_values`,
  `recomposed`, `actions.rs` ~1306 and `run.rs` ~634, ~778 use it. A sum line needs all its members' keys so that a
  member's change redraws it (`redraw_values` compares `shown_values` with `values_snapshot`, DI5.7).
- **LC4 (e) finds the views of a dimension by `dimension_id`** (`guide.rs` `dimension_field` ~166): a sum line naming the
  dimension must be found too, or a field change makes its view's next value check redraw.
- **The card shows captions in every state** (`DimensionCard.tsx` ~135; `wordsOf` shows the reason only for
  needs_points, needs_check, failed): the missing-member text goes in `captions`, beside LC7 (e)'s parts captions.
- **The parts total** is drawn by `place::drawn_lines` (~719) from `Rule::Parts { total: true }` and set by the editor's
  "Show the total" (`DimensionLineEditor.tsx` ~333). Tests reading it: `cr34_c15b_the_total`, `cr34_c19a–c`.
- **CR35's recompose is the path to reuse.** `redraw_shape` (`actions.rs` ~488) recomposes an unpublished session's
  settled drawings from their stored geometry, no call, approval kept, once (the stored `export_shape` decides). A drawing
  composed before CR36 must also be recomposed once (new extension lines, gap lines Across): a stored **layout version**
  beside `export_shape` makes that exact and idempotent in the same function. Its `placements_from_geometry` covers only
  lines with stored geometry; a sum line added by the switch has none, so the recompose must place lines without geometry
  with no call (`place_lines`, no answer).
- **A line-redraw would fire on every converted view.** GS.7 compares the view's lines with `lines_snapshot`; the switch
  adds a sum line and changes the parts spec, so it blanks the snapshot of the views it touched (a stored `''` reads as
  equal, GS.7), leaving the one recompose to the layout version. Published views are then left alone, as rule 2 asks.
- **The research harness's `relaunch()` does not reopen the store** (`harness.rs` ~446); `restart()` (~463) does and runs
  the ensure steps. The suite's `TestApp::kill_and_restart()` reopens the App (and its store).

## Unit 1 — The engine: extension lines and Across

**Unit id:** `CR36·U1` · **Rows:** CR36·C1–C5 · **Changes app files:** yes

### Goal
LA1: an extension line starts at the last opaque pixel between its end and the dimension line, plus `EXTENSION_GAP`
(0.25 tick); with no mask, today's start. LA2 (d)–(g): an Across line is drawn on what it measures — a gap line with
rule-found ends at the opening's height between its inner edges, any other Across line between its ends — with no
extension lines and no row taken.

### Files
New: `crates/illustrate/tests/engine/cr36_lines.rs` (and `mod cr36_lines;` in `crates/illustrate/tests/engine/main.rs`).
Edited: `crates/illustrate/src/{lines.rs, layer.rs, compose.rs, mask.rs}`, the declared engine literals and `line_svg`
calls of "How to work this plan".

### Core mechanisms
- `psm_illustrate::lines::drawn_layout` (LA1 (a)–(d), LA2 (d)–(f)) — C1–C3, input → output on the real function.
- `psm_illustrate::layer::{stacked_rows, canvas_margin}` with Across lines (LA2 (g)) — C4.

### Ordered tasks
1. `lines.rs`: `LinePlacement { Outside, Across }` (serde `outside` / `across`, `Default` = `Outside`); `LineSpec` gains
   `#[serde(default)] pub placement: LinePlacement` and `#[serde(default = "half")] pub across_height: f64` (0.5);
   `pub const EXTENSION_GAP: f64 = 0.25;` (in ticks); `DrawnLayout`; `drawn_layout(ends, spec, outline, metrics, mask:
   Option<&Mask>) -> DrawnLayout` (LA1, LA2 (d)–(f)); `layout` stays as it is (its callers and tests unchanged).
2. `mask.rs`: `Mask::from_alpha(&RgbaImage) -> Mask` (alpha > 0), unless an equal constructor exists (then reuse it).
3. `layer.rs`: `stacked_rows` and `canvas_margin` skip Across lines (LA2 (g)); `line_svg(…, outline, mask: Option<&Mask>)`
   draws from `drawn_layout`: each extension from its computed start to `to + dir·0.4·tick` (unchanged end), none for an
   Across line; the dimension line, slash ticks, split and label as today.
4. `compose.rs`: builds the mask once (`Mask::from_alpha` of the drawing) and passes `Some(&mask)`; label regions from
   `drawn_layout`.
5. Tests (C1–C5).

### Criteria (5 criteria, 15 rows)
Boundary: the engine's functions, on two synthetic 200 × 200 masks built in the test (`Mask::new` + `set`):
**T** (a table seen from the side) = opaque rows 40–59, columns 30–169 (the top) and rows 60–189, columns 20–34 and
165–179 (two legs); **P** (tapered legs, seen from the front) = opaque rows 40–59, columns 20–179, and for each row y in
60–189 the columns 20..=`34 − (y−60)/10` and `165 + (y−60)/10`..=179 (integer division); **P+** = P plus columns 95–104,
rows 60–189 (a centre leg). `m` = `Metrics::for_drawing(200, 200)` (tick 2, base 12, step 12; gap = 0.5 px). `spec(rule,
side, placement)` builds a `LineSpec` with row 0, `Straight`, `flip: false`, `across_height` 0.5. Coordinates compare
within 1e-9 (f64) unless stated.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR36·C1(a) | an end inside the outline (the side clearance) | T; spots Outside on the right; ends a = (100, 59) (under the top), b = (100, 189) (the floor), origin Rule; `drawn_layout(…, Some(&T))` | `line` = ((191, 59), (191, 189)); `extensions` = [((169.5, 59), (191, 59)), ((179.5, 189), (191, 189))] (each starts 0.5 px past the last opaque pixel on its way out) | LA1 (a)–(c), 08D §21 rule 1 ("start a small gap outside the drawing's outline … never cross the piece") |
| CR36·C1(b) | an end outside the outline | T; extent Outside on the top; ends (20, 40), (179, 40) | `line` = ((20, 28), (179, 28)); `extensions` = [((20, 39.5), (20, 28)), ((179, 39.5), (179, 28))] (no opaque sample on the way: end + gap) | LA1 (b), 08D §21 rule 1 ("an outside end starts at end + gap") |
| CR36·C1(c) | an end on the outline's edge | T; extent Outside at the bottom; ends (20, 189), (179, 189) | `extensions` = [((20, 189.5), (20, 201)), ((179, 189.5), (179, 201))] | LA1 (a)–(b) |
| CR36·C1(d) | measured ends and the line do not move | C1(a)–(c)'s inputs | for each, `drawn_layout(…).line`, `.label_at`, `.label_deg` equal `layout(…)`'s; with `mask: None`, `extensions` = [(a, u), (b, v)] (today's) | LA1 (d)–(e), 08D §21 rule 1 ("The measured ends do not move") |
| CR36·C2(a) | an Across gap at the opening's middle | P; gap (`at` 0.10, outermost) Across on the bottom, `across_height` 0.5; ends = `place(P, spec, &SpotMap::new(), None)` | the ends are (24, 174), (175, 174) (today's); `line` = ((29, 125), (170, 125)); `extensions` empty; `label_at` = (99.5, 125) | LA2 (d), 08D §21 rule 2 ("default the middle of the opening … its ends on the inner edges at that height"; "no extension lines") |
| CR36·C2(b) | another height | as C2(a) with `across_height` 0.25 | `line` = ((26, 157), (173, 157)) | LA2 (d) (y = round(floor − h·(floor − underside))) |
| CR36·C2(c) | the opening is not clear | P+; as C2(a) (the ends `place` gives on P+ are (24, 174), (175, 174), outermost) | `line` = ((24, 174), (175, 174)) (the given ends, the fallback); `extensions` empty | LA2 (e) |
| CR36·C2(d) | the same gap Outside is today's | P; as C2(a) with `placement` Outside | `line` = ((24, 201), (175, 201)); `extensions` = [((24, 174.5), (24, 201)), ((175, 174.5), (175, 201))] (the legs narrow downward, so nothing opaque lies below the ends) | LA2 (a), LA1 (b) |
| CR36·C3(a) | an Across spots line | T; spots Across on the right; ends (100, 59), (100, 189) | `line` = ((100, 59), (100, 189)); `extensions` empty; `label_at` = (100, 124); `label_deg` = −90 | LA2 (f), 08D §21 rule 2 ("An Across spots line is drawn between its ends") |
| CR36·C3(b) | a gap placed by hand is drawn where it was placed | P; gap Across, ends (30, 150), (160, 150) with origin `Human` | `line` = ((30, 150), (160, 150)); `extensions` empty (no search in the mask) | LA2 (d) (rule-found ends only), LA2 (f) |
| CR36·C4(a) | an Across line takes no row | `stacked_rows` of [G: gap Across bottom row 0, E1: extent Outside bottom row 0, E2: extent Outside bottom row 0] (all placed, labelled) | `[0, 0, 1]` | LA2 (g) |
| CR36·C4(b) | nor margin | `canvas_margin(200, 200, &[A])` with A a placed, labelled gap Across at row 5; the same with A Outside | 32 (= 0.16 · 200, as with no line); Outside: 82 (= 12 + 12·5 + 10) | LA2 (g) |
| CR36·C5(a) | the SVG's extension paths | `line_svg(200, 200, 32, &[C1(a)'s line as a `DrawnLine`, label `62.5 cm`], true, T's bbox, Some(&T))`; paths read as `ic1_look.rs` `svg_paths` / `path_points` read them | among the `LineStyle::LINE` paths, one from (201.5, 91) to (223.8, 91) and one from (211.5, 221) to (223.8, 221) (within 1e-6); none starts at (132.5, 91) (today's start) | LA1 (a), (c); LA1 (f) (the end unchanged) |
| CR36·C5(b) | the composed image: nothing drawn over the piece | `compose(T-drawing, [C1(a)'s line], ComposeOptions { numbers: false, max_edge: 264, frame: AsDrawn })` with T-drawing = T's opaque pixels `#3B3430`, the rest transparent; and the same with no line | the pixel (182, 91) equals the no-line image's (the top, not the line); the pixel (210, 91) has alpha > 0 and is alpha 0 in the no-line image | LA1, 08D §21 rule 1 ("never cross the piece") |
| CR36·C5(c) | the composed image: Across | P-drawing (P's opaque pixels `#3B3430`), C2(a)'s line Across; then Outside; both `numbers: false`, `max_edge: 264` | Across: pixel (92, 157) alpha > 0, pixel (56, 227) alpha 0; Outside: pixel (92, 157) alpha 0, pixel (56, 227) alpha > 0 (its extension below the left foot) | LA2 (d), 08D §21 rule 2 ("no extension lines") |

### Unit test commands
`cargo test -p psm-illustrate --test engine` (the new rows and every engine suite) · `cargo test -p psm-illustrate --lib`

## Unit 2 — The stored placement; the service; research

**Unit id:** `CR36·U2` · **Rows:** CR36·C6–C9 · **Changes app files:** yes

### Goal
LA2 (a)–(c), (h)–(k): `GuideLineSpec` gains `placement` and `across_height`, read with the rule's default (gap → Across,
others Outside; 0.5), written only when not the default, validated; the service's place rule ignores Across lines and a
switch back to Outside moves to a free row; research hands the resolved placement to the engine; a placement or height
change redraws with no call (GS.7, unchanged).

### Files
New: `crates/testkit/tests/suite/illustrator/cr36_guide_lines.rs` (and `mod cr36_guide_lines;` in
`crates/testkit/tests/suite/illustrator/mod.rs`), `crates/research/tests/engine/cr36_lines.rs` (and `mod cr36_lines;` in
`crates/research/tests/engine/main.rs`). Edited: `crates/core/src/domain/dimension_guide.rs` (and its inline tests),
`crates/core/src/services/dimension_guide.rs`, `crates/research/src/illustrator/place.rs`, the declared
`GuideLineSpec` literals.

### Core mechanisms
- `GuideLineSpec`'s reader, `placement()`, `across_height()`, `trimmed()`, `validate()` (LA2 (a)–(c), (h)) — C6, inline in
  `dimension_guide.rs`.

### Ordered tasks
1. Core (`dimension_guide.rs`): `LinePlacement` (§4.31); `GuideLineSpec.placement: Option<LinePlacement>`,
   `.across_height: Option<f64>` (both `#[serde(skip_serializing_if = "Option::is_none")]`, read through `Raw`);
   `placement()`, `across_height()`; `trimmed()` drops a value equal to its default, `across_height` on a line that is not
   a gap Across, and both on a parts line; `validate()` (§6 v22 texts).
2. Service: `LinePlaceTaken` and `next_free_row` ignore Across lines; a `line_set` / `set_line_set` that makes a line
   Outside on a row another Outside line of the view holds stores the next free row on that side (LA2 (i)).
3. Research (`place.rs`): `line_spec` writes the resolved `placement` and `across_height` into the engine spec (LA2 (j)).
4. Tests (C6–C9).

### Criteria (4 criteria, 11 rows)
Boundary for C6: `GuideLineSpec` read with `serde_json::from_value` and written with `serde_json::to_value` (inline
tests). Boundary for C7: `DimensionGuideService` on `TestApp`, as `ic2_sets.rs` `fx()` builds a guide (Front with Height,
Width, Depth lines). Boundary for C8–C9: the research harness, `tables_undrawn` / `tables` of `cr34_parts.rs` (Front from
`sideboard_front`; its outermost gap at `at` 0.10 is found: `fixtures/expected.json` `gap_outermost_at_0.10`).
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR36·C6(a) | an old spec reads with the rule's default | `{"rule":"gap","at":0.1,"pick":"outermost","side":"bottom","row":0}`; `{"rule":"extent","side":"top","row":0}`; `{"rule":"spots","a":{"spot":"x"},"b":"floor","side":"left","row":0}` | `placement()` = Across, Outside, Outside; the gap's `across_height()` = 0.5; `to_value` of each has no key `placement`, `across_height` or `sum_of` | LA2 (a)–(b), 08D §21 rule 2 ("Every existing gap line becomes Across"; "a new gap line starts Across, others Outside") |
| CR36·C6(b) | a chosen value is kept | the gap with `"placement":"outside"`; the spots with `"placement":"across"`; the gap with `"across_height":0.3` | `placement()` = Outside, Across, Across; `across_height()` = 0.3; `to_value` keeps exactly those keys and values | LA2 (b) |
| CR36·C6(c) | `trimmed` writes defaults as absent | the gap with `"placement":"across","across_height":0.5`; the extent with `"placement":"outside"`; the gap with `"placement":"outside","across_height":0.3` | `to_value(trimmed())` has neither key; neither key; `placement` `outside` and no `across_height` | LA2 (c) |
| CR36·C6(d) | refusals | `validate` of: the gap with `across_height` 0; with 1; the extent with `"placement":"across"`; `{"rule":"parts","part":"leaf","side":"top","row":0,"placement":"across"}` | `Err("the height in the opening must be between 0 and 1")` twice; `Err("extent and repeated parts lines are drawn outside")` twice | LA2 (h), 08D §21 rule 2 ("extent and parts are always Outside") |
| CR36·C7(a) | an Across line leaves its row free | fx; `line_set(Front, Width, gap Across bottom row 0)`; `line_set(Front, Depth, extent Outside bottom row 0)` | both `Ok`; Front has both lines at row 0 on the bottom | LA2 (g), (i) |
| CR36·C7(b) | back to Outside on a taken row | C7(a), then `line_set(Front, Width, the gap with "placement":"outside", row 0)` | `Ok`; Width's stored spec has `"placement":"outside"` and `"row":1` | LA2 (i) |
| CR36·C7(c) | a line made a gap is Across | fx; `line_set(Front, Height, {"rule":"gap","at":0.1,"pick":"outermost","side":"bottom","row":0})` | the guide's Height line reads `placement()` = Across; its stored spec text has no `placement` key | LA2 (a), 08D §21 rule 2 ("a new gap line starts Across") |
| CR36·C8(a) | research hands the resolution to the engine | `place::line_spec` of Front's lines stored as C6(a)'s gap, C6(b)'s outside gap and C6(b)'s 0.3 gap | engine specs with `placement` Across / 0.5, Outside, Across / 0.3 | LA2 (j) |
| CR36·C8(b) | the lines snapshot of an old line is unchanged | `place::lines_snapshot` of a view whose only line is C6(a)'s gap | equals the string built from the stored spec as today (contains no `placement`, `across_height` or `sum_of`) | LA2 (b), GS.7 (no redraw at the update for the snapshot alone) |
| CR36·C9(a) | a placement change redraws with no call | `tables_undrawn(json!(["42","50"]), false, Some(parts(2)))`; Height's Front line added back (`line_add`) and set to C6(a)'s gap on the bottom; `styled(1, DRAWING)`, `draw()`; Front approved; captured: `line_set(Front, Height, the gap with "placement":"outside")`, `tick(1_100)` | Front's `webp_sha` changed; `approved` true; no new `illustrate` run; `all_calls` unchanged; one line `illustrator.redrawn illustration=<Front id> reason=lines calls=0` | LA2 (k), GS.7, 08D §6 (no-call redraws keep approval) |
| CR36·C9(b) | a height change redraws with no call | the same Front with Height Across; `line_set(…, the gap with "across_height":0.3)`, `tick(1_100)` | as C9(a) | LA2 (k), GS.7 |

### Unit test commands
`cargo test -p psm-core --lib dimension_guide` ·
`cargo test -p psm-testkit --test suite -- illustrator:: p01_storage_identity::` ·
`cargo test -p psm-research --test engine -- cr36_ cr34_ cr35_ id2_`

## Unit 3 — Sum lines; the parts total retired

**Unit id:** `CR36·U3` · **Rows:** CR36·C10–C13 · **Changes app files:** yes

### Goal
LA3: a sum line has its own slot (`SUM_SLOT_BASE + k`) and `sum_of` (dimension ids); it is added by `line_sum_add` /
`set_line_sum_add` and edited by `line_set` / `set_line_set`; the effective guide keeps it only while all members exist;
removing a member removes it; research draws the sum in cm of its members (a Dimension converted, a list as the sum of
its entries), named "A + B", not drawn while a member has no value (the card says which), redrawn with no call when a
member changes; LC4 (e) re-keys its views. LA4: the parts total is refused and never drawn.

### Files
Edited: `crates/core/src/domain/dimension_guide.rs`, `crates/core/src/mechanisms/dimension_guide.rs`,
`crates/core/src/services/dimension_guide.rs`, `crates/infra/src/sqlite/guide.rs`, `crates/research/src/illustrator/
{place.rs, actions.rs, run.rs}`, `apps/desktop/src-tauri/src/commands/dimension_guide.rs` (two commands, registered),
`apps/desktop/src/services/bindings.ts` (regenerated), `crates/testkit/tests/suite/illustrator/cr36_guide_lines.rs`,
`crates/research/tests/engine/cr36_lines.rs`, `crates/research/tests/engine/cr34_parts.rs` (`cr34_c15b`, re-derived).

### Core mechanisms
- `mechanisms::dimension_guide::effective` with sum lines (LA3 (c)) — C10(d).
- `place::sum_value` (LA3 (e)–(g)) — C11, at the research boundary.

### Ordered tasks
1. Core: `SUM_SLOT_BASE`, `GuideLineSpec.sum_of: Vec<i64>` (`#[serde(default, skip_serializing_if = "Vec::is_empty")]`),
   `is_sum()`; `validate` (LA3 (b), LA4 (a)); `effective` and `marked` (LA3 (c)).
2. Service: `line_sum_add`, `set_line_sum_add` (LA3 (a)–(b)); `dimension_remove` and `dimension_usage` (LA3 (d));
   `replace` passes slots through (no dimension lookup for a slot).
3. Infra: `guide::replace` / `set_replace` pass a slot's `dimension_id` through (today `dimension_ids.get(…)`);
   `dimension_field` (LC4 (e)) also re-keys the views whose sum lines name the dimension (LA3 (h)).
4. Commands: `dimension_guide_line_sum_add(view_id, dimension_ids)` and `dimension_guide_set_line_sum_add(set_id, view_id,
   dimension_ids)`, returning what `dimension_guide_line_add` / `dimension_guide_set_line_add` return; bindings
   regenerated (`cargo test -p psm-desktop export_bindings`).
5. Research: `place::line_keys` (LA3 (g)) replacing `line_key` at every caller (`shown_values`, `recomposed`, `actions.rs`
   ~1306, `run.rs` ~634, ~778: each reviewed, a single line unchanged); `place::sum_value`, `place::sum_name`;
   `drawn_lines` draws a sum line from `sum_value` and drops the parts-total branch (LA4 (b)); `captions` adds the missing
   text (LA3 (f)); `line_name` of a sum line = the members' names joined " + " (LA3 (e)).
6. Tests (C10–C13).
7. Re-derive `cr34_c15b_the_total`. The service adds sums of two or more only, so the test writes the switch's result
   directly: `tables_undrawn(json!(["42","50"]), false, Some(parts(2)))`, then `INSERT INTO dimension_guide_lines(view_id,
   dimension_id, position, spec)` of Front, `SUM_SLOT_BASE`, the view's max position + 1, `{"rule":"extent","side":"top",
   "row":1,"sum_of":[<X>]}`, then `styled(1, DRAWING)` and `draw()`. Outcome: segments `42 cm`, `50 cm` and one more drawn
   line labelled `92 cm` whose row is greater than the segments' row; no drawn line has `total` true.

### Criteria (4 criteria, 14 rows)
Boundary for C10: `DimensionGuideService` on `TestApp` (`fx()` of `ic2_sets.rs`: Front with Height H, Width W, Depth D;
one set). Boundary for C11–C13: the research harness, Front from `tables_undrawn` / `tables` of `cr34_parts.rs` (Width
`measurements.width` decimal, Extensions X `measurements.extensions` list as parts on top, Height H the Dimension field
of `id2_runs.rs` with lengths `CENTIMETERS` 100, `INCHES` 254); `S` = a sum line added by `line_sum_add(Front, [W, X])`
before drawing; `drawn(s)` and `labels` as `cr34_parts.rs`; `card(s)` = Front's card in `illustrations_list(<s>)`.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR36·C10(a) | a sum line beside its members | fx; `line_sum_add(Front, [D, W])` | `Ok`; Front has four lines; the new one has `dimension_id` = `SUM_SLOT_BASE`, spec `{"rule":"extent","side":"bottom","row":<next free on the bottom>,"sum_of":[W, D]}` (guide order) and reads Outside; Width's and Depth's lines unchanged | LA3 (a), 08D §21 rule 3 ("picks two or more dimensions"; "it may sit beside its members' lines") |
| CR36·C10(b) | one sum per member set; slots counted | C10(a), then `line_sum_add(Front, [W, D])`; `line_sum_add(Front, [H, W])` | `Err` `this sum is already on the view`; `Ok`, the new line's `dimension_id` = `SUM_SLOT_BASE + 1` | LA3 (a)–(b) |
| CR36·C10(c) | refusals | `line_sum_add(Front, [W])`; `line_sum_add(Front, [W, W])`; `line_sum_add(Front, [W, 999999])`; `line_set(Front, SUM_SLOT_BASE, {"rule":"parts","part":"x","side":"top","row":0,"sum_of":[W, D]})`; `line_set(Front, SUM_SLOT_BASE, {"rule":"extent","side":"bottom","row":0,"sum_of":[]})`; `line_set(Front, H, {"rule":"parts","part":"x","total":true,"side":"top","row":0})` | `a sum needs two or more dimensions`; `a dimension is in the sum once`; `NotFound`; `a sum line cannot be repeated parts`; `a sum needs a dimension`; `the total is now a sum line` | LA3 (b), LA4 (a), 08D §21 rule 4 |
| CR36·C10(d) | members leaving | C10(a); a set leaves Width out (`set` change of the dimension, as `ic2_c3a` does); then the Original `dimension_remove(W)` | the set's effective guide has no line with `dimension_id` ≥ `SUM_SLOT_BASE` on Front while the Original's still has one; after the removal neither has it, and `dimension_usage(D)` names Front once | LA3 (c)–(d) |
| CR36·C11(a) | Width + Extensions | Width `"126.8"`, Extensions `["47.5","47.5"]`, parts answer `parts(2)`, S; Front drawn | `labels(drawn(s))` contains `126.8 cm`, `47.5 cm` twice and `221.8 cm` (S's, `spec.id` = S's line id) | LA3 (e), 08D §21 rule 3 ("the value is the sum in cm … a list counts as the sum of its entries") |
| CR36·C11(b) | a Dimension member is converted | Width `"126.8"`; Height `{"value":"10","unit":"INCHES"}`; a sum line `[H, W]`; Front drawn | its label `152.2 cm` (25.4 + 126.8) | LA3 (e), MC-DI1 |
| CR36·C11(c) | unknown unit → no number | Height `{"value":"10","unit":"FEET"}`; the sum `[H, W]`; Front drawn | the sum line is drawn with `label` `None`; the view's drawn result has `unknown_unit` true (the card's reason as for a single line) | LA3 (e), 08D §21 rule 3 ("Unknown unit → no number") |
| CR36·C11(d) | a member without a value | Width has no value, Extensions `["47.5","47.5"]`, S; Front drawn | no drawn line has S's id; `card(s).captions` = [`Extensions: 47.5 cm, 47.5 cm`, `Width + Extensions: Width has no value`] | LA3 (f), 08D §21 rule 3 ("the card says 'Width + Extensions: Width has no value'") |
| CR36·C11(e) | two members without a value | Width and Extensions without values (the parts line has nothing to draw), S | `card(s).captions` = [`Width + Extensions: Width and Extensions have no value`] | LA3 (f) |
| CR36·C12(a) | a member's change redraws with no call | C11(a)'s Front delivered and approved; captured: Width `"130"` (`put_json` + `value_event`) | S drawn `225 cm`; `approved` true; no new `illustrate` run; `all_calls` unchanged; one line `illustrator.redrawn illustration=<Front id> reason=values calls=0` | LA3 (g), 08D §21 rule 3 ("a member change redraws with no call") |
| CR36·C12(b) | the list member's entry changes | C11(a)'s Front delivered; Extensions `["47.5","50"]` + `value_event` | S drawn `224.3 cm`; no new run, no new call | LA3 (g) (same count: LC7 (c) does not apply) |
| CR36·C12(c) | a member's field changed (LC4) | C11(a)'s Front delivered; a decimal field `measurements.width_2` (defined with `decimal(…)` as `cr34_lengths.rs` defines `MW`) holding `"126.8"`; `dimension_field(W, "measurements.width_2")`; `tick(1_100)`; then `measurements.width_2` = `"130"` + `value_event` | after the change and tick: Front's `webp_sha` unchanged; after the value: S drawn `225 cm`, no new call | LA3 (h), LC4 (e) |
| CR36·C13(a) | the sum's name in Place points | C11(a)'s Front delivered; `illustration_points_get(<Front id>)` | a `PlaceLine` with `line_id` = S's id and `name` `Width + Extensions` | LA3 (e), 08D §21 rule 3 ("The name is the members' names joined ' + '") |
| CR36·C13(b) | the sum's name when unplaced | the sum `[W, H]` with rule `{"rule":"spots","a":{"spot":"left end of the top"},"b":"floor","side":"left","row":0,"sum_of":[W, H]}`; the spots fake answers no points; Front drawn | the card's `unplaced` contains `Width + Height` | LA3 (e) |

### Unit test commands
`cargo test -p psm-core --lib dimension_guide` ·
`cargo test -p psm-testkit --test suite -- illustrator:: cr32_query_plans::` ·
`cargo test -p psm-research --test engine -- cr36_ cr34_ cr35_ cr33_ id2_` ·
`cd apps/desktop && npm run build && cd ../.. && cargo test -p psm-desktop export_bindings` · `cd apps/desktop && npm run typecheck`

## Unit 4 — The line editor

**Unit id:** `CR36·U4` · **Rows:** CR36·C14–C17 · **Changes app files:** yes

### Goal
LA5: the line form's "Placement" switch (Outside / Across) for gap and named-spot lines; for a gap Across, the "Height in
the opening" slider and its line on the example picture, Side and Row hidden; "Sum of…" in "Add line" with a checklist
and "Add sum line"; a sum line named "A + B" with its members' ticks; Repeated parts not offered for a sum; "Show the
total" removed; a rule change drops the placement; in a set, the set's commands.

### Files
New: `apps/desktop/src/features/settings/__tests__/cr36_line_editor.test.tsx`. Edited: `apps/desktop/src/features/
settings/{DimensionLineEditor.tsx, DimensionsSection.tsx}` (the set's `LineOps.sumAdd`), the settings CSS if needed,
`apps/desktop/src/features/settings/__tests__/cr34_parts_editor.test.tsx` (re-derived as declared).

### Core mechanisms
None (the rows are at the rendered editor with the bindings mocked, as `cr34_parts_editor.test.tsx` does).

### Ordered tasks
1. `LineSpec` (TS) gains `placement?: 'outside' | 'across'`, `across_height?: number`, `sum_of?: number[]`; `parseSpec`
   keeps them; `placementOf(spec)` (the rule's default); `lineSummary` (§6 v22).
2. The form: Placement group (gap, spots); for a gap Across the slider (5–95, step 5, `aria-valuenow` = round(h·100)),
   Side and Row hidden; saves as LA5 (b)–(c); the rule buttons' `patch` drops `placement` and `across_height`.
3. The preview (`schematic`): an Across gap is drawn across at its height (`data-testid="guide-across-line"`), with no
   extension strokes; Outside lines as today (their extension strokes carry `data-testid="guide-extension"`).
4. Sum lines: "Sum of…" in "Add line"; the checklist and "Add sum line"; `LineOps.sumAdd`; `nameOf` for a slot; the
   form's "Sum of" group (the last member cannot be unticked); the rules without Repeated parts.
5. Remove "Show the total" and the preview's total; re-derive `cr34_c19a–c`.
6. Tests (C14–C17).

### Criteria (4 criteria, 11 rows)
Boundary: `<DimensionsSection />` rendered with `dimensionGuideGet` and the line commands mocked, as
`cr34_parts_editor.test.tsx` `editing` renders it; the guide: Front with Width (id 1, extent bottom row 0), Height (id 2,
gap `at` 0.1 outermost bottom row 0, no `placement`), Depth (id 3, spots), Extensions (id 4, a list, parts top).
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR36·C14(a) | a gap reads Across | open Height's line | the group "Placement" with `Outside` (`aria-pressed` false) and `Across` (true); the slider "Height in the opening" with `aria-valuenow` 50; no group "Side" and no "Row" field | LA5 (a), 08D §21 rule 2 ("an Outside/Across switch and, for an Across gap, a height handle") |
| CR36·C14(b) | switching to Outside | click `Outside` | `dimensionGuideLineSet` called once with `(Front, 2, { rule: 'gap', at: 0.1, pick: 'outermost', side: 'bottom', row: 0, direction: 'straight', flip: false, placement: 'outside' })`; the group "Side" shown | LA5 (b) |
| CR36·C14(c) | where the switch is offered | open Width's, Depth's, Extensions' lines | Width: no group "Placement"; Depth: the group with `Outside` pressed; Extensions: no group "Placement" | LA5 (a), LA2 (h) |
| CR36·C15(a) | the height handle | Height open; focus the slider, ArrowUp; then set the guide's answer to `across_height` 0.05 and press ArrowDown | `dimensionGuideLineSet`'s last spec has `across_height: 0.55` (and no `placement` key); at 5 the slider stays 5 and nothing is saved | LA5 (c) |
| CR36·C15(b) | the preview | Height open (Across); then Height with `placement: 'outside'` | Across: one `guide-across-line`, no `guide-extension` for Height's line; Outside: no `guide-across-line`, two `guide-extension` | LA5 (d) |
| CR36·C16(a) | Sum of… | in "Add line" choose `Sum of…`; tick `Width`; tick `Extensions`; click `Add sum line` | before the second tick `Add sum line` is disabled; `dimensionGuideLineSumAdd` called once with `(Front, [1, 4])` | LA5 (e), 08D §21 rule 3 ("'Sum of…' picks two or more dimensions") |
| CR36·C16(b) | a sum line in the list and its form | the guide also has a line `{ dimension_id: 2**50, spec: '{"rule":"extent","side":"bottom","row":1,"sum_of":[1,4]}' }`; open it | its row's button text starts with `Width + Extensions`; the form `Line Width + Extensions` has the group "Sum of" with `Width` and `Extensions` ticked, `Height` and `Depth` not; unticking `Extensions` saves `sum_of: [1]`; then `Width` cannot be unticked (disabled) | LA5 (f), LA3 (b) |
| CR36·C16(c) | a sum's rules | the sum line open | the "Placed by" buttons are `Outer edges`, `Gap`, `Named spot` (no `Repeated parts`) | LA5 (f), LA3 (b) |
| CR36·C17(a) | the total is gone | Extensions' line open | no checkbox `Show the total`; renaming the part saves a spec with `total: false` | LA5 (g), 08D §21 rule 4 |
| CR36·C17(b) | a rule change drops the placement | Depth with `placement: 'across'` open; click `Outer edges` | the saved spec has `rule: 'extent'` and no `placement` or `across_height` key | LA5 (h) |
| CR36·C17(c) | in a set | the editor in a set (picked as `ic2_guide_sets.test.tsx` picks one); `Sum of…`, tick `Width`, `Depth`, `Add sum line` | `dimensionGuideSetLineSumAdd` called once with `(<set id>, Front, [1, 3])`; `dimensionGuideLineSumAdd` not called | LA5 (e), GS.3 |

### Unit test commands
`cd apps/desktop && npx vitest run src/features/settings` · `npm run typecheck`

## Unit 5 — The update-time switch and the one recompose; the guide

**Unit id:** `CR36·U5` · **Rows:** CR36·C18–C21 · **Changes app files:** yes

### Goal
LA6: `ensure_lines_across_and_sums` runs once at a store open (flag `guide_lines_e19`): every parts total becomes a sum
line of that list alone (Original and sets), the touched views' lines snapshots are blanked, nothing else is written;
`illustrations.layout_version` records the layout a WebP was composed with; CR35's `redraw_shape` also recomposes a
settled drawing of an unpublished session whose layout version is older (reason `layout`), placing lines without stored
geometry with no call. The guide (below).

### Files
Edited: `crates/infra/src/sqlite/{ensure.rs, store.rs}`, `crates/research/src/illustrator/{place.rs, actions.rs,
run.rs}`, `crates/testkit/tests/suite/illustrator/cr36_guide_lines.rs` (C18–C19), `crates/research/tests/engine/
cr36_lines.rs` (C20–C21), the declared column lists, the guide files below.

### Core mechanisms
None (the rows are at the store's open, the guide service, the research service and the runner).

### Ordered tasks
1. Schema: `ensure_guide_set_tables` adds `illustrations.layout_version INTEGER NOT NULL DEFAULT 0` (beside
   `export_shape`); `place::LAYOUT_VERSION = 1`, `place::store_layout_version`, `place::stored_layout_version` (§4.31);
   every write of a composed WebP writes it in the same transaction (the run's result beside `store_export_shape`, and
   `store_redrawn`).
2. The switch (LA6 (a)–(e)): `ensure_lines_across_and_sums(conn)` in `ensure.rs`, called from `open_with_default_shape`
   after `ensure_guide_set_tables`; one transaction; the flag; the log line.
3. The recompose (LA6 (f)–(h)): `redraw_shape` takes a drawing whose `export_shape` differs **or** whose `layout_version`
   < `LAYOUT_VERSION` (reason `shape` when the shape differs, else `layout`); `place::settled_placements` for
   `redraw_values`, `redraw_shape` and Place points.
4. Tests (C18–C21); the guide.

### Criteria (4 criteria, 12 rows)
Boundary for C18–C19: the store as reopened by `TestApp::kill_and_restart()` and read through `DimensionGuideService`
and SQL, on `fx()` of `ic2_sets.rs` plus Extensions X (a decimal-list field, added as `cr34_guide_fields.rs` adds one)
with a parts line L on Front (`part` `leaf`, top, row 0); "before the update" as in "How to work this plan". Boundary
for C20–C21: the research harness (`restart()`, `tick`), Front from `tables(…)` of `cr34_parts.rs`; `log` captured
around the restart and the ticks.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR36·C18(a) | a parts total becomes a sum line (Original) | L written with `total` true; Width's Front line set to extent, top, row 1; the flag deleted; captured: `kill_and_restart()` | L's stored spec has `"total":false`; Front has one new line: `dimension_id` = `SUM_SLOT_BASE`, `position` = the view's max + 1, spec `{"rule":"extent","side":"top","row":2,"sum_of":[X]}` (row 1 is Width's); the log has `guide.lines_switched sums=1 views=1` | LA6 (a), (c), 08D §21 rule 4 ("a sum line of that list alone, extent, Outside, same side, one row further out") |
| CR36·C18(b) | gap lines are not rewritten | a gap line stored before (C6(a)'s text) on Side; the flag deleted; `kill_and_restart()` | its stored spec text is byte-equal to before; it reads Across | LA6 (b), 08D §21 rule 2 ("Every existing gap line becomes Across") |
| CR36·C18(c) | once | C18(a)'s state; captured: `kill_and_restart()` again | no line changed (all specs and ids equal); no second sum line; no line `guide.lines_switched` | LA6 (d) |
| CR36·C19(a) | a set that leaves L out | L total true; the set leaves L out (`set` change, `left_out`); the flag deleted; `kill_and_restart()` | the set has a change `entity` `line`, `target_id` = the new sum line's id, `left_out` 1; the set's effective Front has no sum line | LA6 (a) (sets: the set's view stays as it was) |
| CR36·C19(b) | a set that turned the total off | L total true; the set changes L to `total` false; flag deleted; restart | the set leaves the new sum line out (as C19(a)); the set's change of L unchanged | LA6 (a) |
| CR36·C19(c) | a set that turned the total on | L total **false** in the Original; the set changes L to `total` true; flag deleted; restart | the Original has no sum line; the set's change of L has `"total":false`; the set has one own line on Front (`dimension_guide_set_lines`): slot `SUM_SLOT_BASE`, spec `{"rule":"extent","side":"top","row":1,"sum_of":[X]}` (row 1: the first row past L's not held by an Outside line on top in the set's effective Front); the set's effective Front shows it | LA6 (a) |
| CR36·C19(d) | a set's own parts line | the set adds a decimal-list dimension Y and its own parts line (top, row 0) written with `total` true; flag deleted; restart | that line's spec has `"total":false`; the set has an own sum line `sum_of: [Y]` on that view | LA6 (a) |
| CR36·C20(a) | an unpublished drawing is recomposed once, with no call | Front delivered from `tables(json!(["42","50"]), false, Some(parts(2)))` and approved; `layout_version` set to 0; captured: `restart()`, `tick(1_100)` | Front's `webp_sha` changed; `approved` true; state `to_check`; no new `illustrate` run; `all_calls` unchanged; no `session_changes` row for the session and `change_seq` unchanged; exactly one line `illustrator.redrawn illustration=<Front id> reason=layout calls=0`; `stored_layout_version` = 1 | LA6 (f)–(g), 08D §21 rule 2 ("unpublished drawings are recomposed without a call (approval kept)") |
| CR36·C20(b) | a published drawing is kept | as C20(a) with the session published | after `restart()` and two ticks: `webp_sha` unchanged; no `session_changes` row past `published_seq` | LA6 (g), 08D §21 rule 2 ("published ones are kept until recomposed for another reason"), PD |
| CR36·C20(c) | idempotent | C20(a)'s state; captured: `restart()`, `tick(1_100)` twice | `webp_sha` unchanged; no line containing `reason=layout` | LA6 (h) |
| CR36·C21(a) | a converted total is drawn as a sum, with no call | Front delivered from `tables(json!(["42","50"]), false, Some(parts(2)))`, approved; then (as before the update) Extensions' line written with `total` true, `layout_version` 0, the flag deleted; captured: `restart()`, `tick(1_100)` | `labels(drawn(s))` contains `42 cm`, `50 cm` and `92 cm` (the new sum line's id); the sum's row > the segments' row; `approved` true; no new run; `all_calls` unchanged; no `session_changes` | LA6 (a), (f)–(g), 08D §21 rule 4 ("its drawings are recomposed as in rule 2") |
| CR36·C21(b) | a published converted view, then a value change | as C21(a) with the session published; after `restart()` and a tick, Extensions `["45","50"]` + `value_event` | after the restart Front's `webp_sha` unchanged; after the value: `labels(drawn(s))` contains `95 cm` (the sum, placed with no call); `all_calls` unchanged; exactly one `session_changes` row past `published_seq`, kind `drawing_redrawn` | LA6 (g), LA3 (g), 08D §21 rule 2 (published kept until another reason), PD2 |

### Unit test commands
`cargo test -p psm-testkit --test suite -- illustrator:: p01_storage_identity:: cr32_query_plans::` ·
`cargo test -p psm-research --test engine -- cr36_ cr35_ cr34_ cr33_ id2_`

## Closing gate (once, after the last unit; master_plan_corrections.md §9)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` ·
`cd apps/desktop && npm run typecheck` · `npm test`.

## Guide files (flow §7A)
- `docs/guide/04_change_impact.md` §Persistence: a new row beside the illustrator rows — **Line placement and sum lines
  (`GuideLineSpec.{placement, across_height, sum_of}`, `SUM_SLOT_BASE`) ↔ the engine, the editor and the redraws**: the
  engine's `drawn_layout` / `line_svg` (the mask, `EXTENSION_GAP`, Across), `stacked_rows` / `canvas_margin` (Across takes
  no row), research's `line_spec` (the resolved placement), `line_keys` (every caller of a line's value: `shown_values`,
  `recomposed`, `run.rs`), `sum_value` / `sum_name` / `captions`, the service's `line_sum_add` / `set_line_sum_add`,
  `effective` (a sum needs all its members), `dimension_remove` / `dimension_usage`, `guide::dimension_field` (LC4 (e)
  re-keys sum views), the editor (`DimensionLineEditor.tsx`), `illustrations.layout_version` with `place::LAYOUT_VERSION`
  (raise it when a change to the drawn layout must reach unpublished drawings: `redraw_shape` recomposes them once, no
  call) and the once-only switch `ensure_lines_across_and_sums` — what breaks: a sum line not redrawn when a member
  changes, a sum drawn with a member missing, an extension line across the piece, every drawing recomposed at every
  start, or a published session marked changed by the update; test `cargo test -p psm-illustrate --test engine cr36_` ·
  `cargo test -p psm-research --test engine cr36_` · `cargo test -p psm-testkit --test suite illustrator::
  cr36_guide_lines::`. The row "The guide's set tables … or `illustrations.lines_snapshot` / `illustrations.export_shape`"
  names `layout_version` beside them.
- `docs/guide/03_rules_and_principles.md` §Dimension illustrator rules: one line — extension lines never cross the
  piece (they start a small gap outside the outline; measured ends never move); a line is Outside or Across (gap lines
  Across by default); a sum line is never drawn with a member missing, and any member's change redraws it with no call.
- `docs/guide/02_architecture.md` §`psm-illustrate` paragraph: `line_svg` takes the drawing's mask (extension starts,
  Across gaps).
- `docs/guide/05_working.md` §Where the logs are: `guide.lines_switched sums=<n> views=<v>` ("once, at the first start of
  this version: parts totals became sum lines"); `illustrator.redrawn … reason=layout calls=0` ("a drawing recomposed once
  in the new line layout, no AI call").
- `docs/guide/01_product.md` the Dimensions guide row: Outside / Across, the height in the opening, "Sum of…".

## Review mode
The reviewer runs, once: `cargo test -p psm-illustrate --test engine cr36_` ·
`cargo test -p psm-core --lib dimension_guide` ·
`cargo test -p psm-research --test engine -- cr36_ cr34_ cr35_` ·
`cargo test -p psm-testkit --test suite -- illustrator::` ·
`cd apps/desktop && npx vitest run src/features/settings`. The implementer's full-suite stamp stands. Only B1–B4 block.
Also check, by reading: `grep -rn "line_key(" crates/research/src` finds no caller left that reads a line's value with it
(each moved to `line_keys`, or the handoff names why not); `grep -rn "total: true\|Rule::Parts { total" crates/research/src`
finds no drawing of a total; the switch writes nothing to `illustrations` but `lines_snapshot=''` and no
`session_changes`; `redraw_shape` is still never called for a published session; no PSM crate in
`crates/illustrate/Cargo.toml` (HD7).

## Manual try-out (the narrative is built from this)
On the work Mac, with its real data, on the same table as the owner's screenshots of 9 December.
1. Open the table's unpublished session a few seconds after the app opened: its drawings were recomposed (the log has
   `illustrator.redrawn … reason=layout calls=0` for each; Settings → AI spending shows no new illustrator cost; an
   approved drawing is still approved).
2. The front view: the leg gap (109 cm) is drawn across the legs at mid-height, between the legs' inner edges, with its
   number on the line; no long extension lines under the piece.
3. The side view: the floor clearance (62.5 cm) has its extension lines outside the legs: the upper one starts just
   outside the leg, not under the apron in the middle.
4. Settings → Dimensions, Tables, the extended view: the old total of Extensions is now a sum line "Extensions"; add
   "Sum of…" Width + Extensions (Outside, at the bottom or top): the extended view shows Width + Extensions reading the
   extended length (for example 126.8 + 47.5 + 47.5 = 221.8 cm). Remove the old one-member sum line if it is not wanted.
5. Open a gap line: Placement reads Across; move "Height in the opening" and watch the line move on the example picture;
   switch to Outside and back.
6. Clear the table's width: the extended view's card says "Width + Extensions: Width has no value" and the sum line is
   not drawn; type the width again: the drawing is redrawn at once with the sum, no AI cost.
7. A published session (one of 9 December) keeps its drawings and shows no new "Changed after publishing" mark.

## Review log

### 2026-12-09 — implement r1 (Codex gpt-6-sol U1–U3; Claude Opus U4–U5)
- **Built.** U1 engine: extension lines start a gap past the piece (`drawn_layout`, mask in `line_svg`), Across lines, no
  row for Across. U2: stored `placement` / `across_height` read with the rule's default, trimmed, validated; the service's
  place rule ignores Across; research hands the placement to the engine. U3: sum lines (slot, `line_sum_add` /
  `set_line_sum_add` and commands, `effective`, value, name, missing-member caption, member redraws, LC4 re-key); the
  parts total refused and never drawn. U4: the line editor (Placement, Height in the opening, Sum of…, the sum form,
  "Show the total" removed; the set's `sumAdd`). U5: `ensure_lines_across_and_sums` (flag `guide_lines_e19`),
  `illustrations.layout_version` (`LAYOUT_VERSION` = 1) written with every composed WebP, `redraw_shape` also recomposes an
  older layout once (reason `layout`), `settled_placements` for `redraw_values`, `redraw_shape` and Place points; the guide.
- **Assumptions.** See the handoff (U4 slider, sum panel replacing the form while open, preview strokes; U5 set rows from the
  set's specs, C19(d) row 1, C20 fixture's older WebP, "no session_changes" read as "none added").
- **Deviations.** Re-derived beyond the declared list: four `id3_line_editor.test.tsx` expectations (a gap now reads
  `Gap · across · 50 %`; Add line offers `Sum of…` last). `services/dimensionGuide.ts` gained the two wrappers (the window
  calls commands through it). U1–U3's own session notes were lost when Codex stopped mid-run (no handoff); the U4–U5 session
  reviewed them only through their tests and the review-mode greps.


### 2026-12-09 — review r1 (opus): APPROVED_WITH_NOTES
- **Perimeter.** Checkpoints `b5a2d235` (U1), `901a0a71` (U2), `61977936` (U3), `d2614daa` (U4), `0e502094` (U5) and
  `88b88ad3` (close) commit exactly the paths the handoff declares. That includes its declared extras: the
  `id3_line_editor.test.tsx` re-derivations, `services/dimensionGuide.ts`, `readGuard.ts` and `workspace.css`. The book
  commits interleaved in the range (`31211d51`, `2c9de2ad`, `5906e61f`) belong to the 08E settings track, not to this
  phase.
- **Checks (Review mode, run once).** `cargo test -p psm-illustrate --test engine cr36_` 15 passed;
  `cargo test -p psm-core --lib dimension_guide` 14 passed; `cargo test -p psm-research --test engine -- cr36_ cr34_
  cr35_` 64 passed; `cargo test -p psm-testkit --test suite -- illustrator::` 118 passed; `npx vitest run
  src/features/settings` 329 passed. The implementer's full-suite, clippy, fmt and typecheck stamp stands.
- **Review-mode greps.**
  - `line_key(` remains only in `part_count` (a parts line's own field) and `drawn_lines` (a single line's value; a sum
    is drawn from `sum_value`). Every value-reading caller (`shown_values`, `recomposed`, `values_of`, `illustrations_list`,
    `run.rs` ×2, `actions.rs` ~1349) uses `line_keys`.
  - No drawn total is left in `crates/research/src`.
  - The switch writes nothing to `illustrations` except `lines_snapshot=''`, and nothing to `session_changes`.
  - `redraw_shape` is still called only when the session is not published and no publish is under way (`trigger.rs`
    ~268).
  - `crates/illustrate/Cargo.toml` has no PSM dependency.
- **Verified correct, by reading the code and its row's test.**
  - C1–C5, engine: `drawn_layout`'s last-opaque-sample search plus `EXTENSION_GAP·tick`. The Across gap finds the
    underside upward from the gap row at the opening's centre column, then
    `y = round(floor − h·(floor − underside))`, then the inner edges at y. The fallback applies when the centre or the
    y row is solid, and for human or model ends. `stacked_rows` and `canvas_margin` skip Across lines. `line_svg` with a
    mask draws from the computed start, and with no mask from today's start. The plan's values (C2(a) 125, C2(b) 157)
    were re-derived by hand on the P mask.
  - C6, core: the `Raw` reader, `placement()` and `across_height()` defaults, `trimmed` and `validate`, including the
    order of the refusals.
  - C7, service: Across lines are skipped by `next_free_row` and by the taken-place check. Across → Outside on a taken
    row stores the next free row. `replace`'s `seen_places` covers Outside lines only.
  - C8, research: `line_spec` resolves the placement. The snapshot is unchanged for old specs.
  - C9: GS.7 redraws a placement or height change with no call.
  - C10: slots over the Original and every set, members in guide order, the duplicate check at add. `effective` keeps
    a sum only while all its members exist. `dimension_remove`, `dimension_usage` and infra `replace` drop sums that
    name a removed dimension.
  - C11–C13: `sum_value` (a list or decimal by `entries_cm`, a Dimension by its unit length, unknown unit, missing);
    `captions` ("A and B have no value"); `line_name` and `sum_name` in Place points and `unplaced`; LC4 (e)'s
    `json_each` re-key.
  - C14–C17, editor: the Placement group only for gap and spots lines; the slider; Side and Row hidden for an Across
    gap; rule changes reset the placement; "Sum of…" and the set's `sumAdd`; no Repeated parts for a sum; the total
    checkbox gone.
  - C18–C19: the switch is one transaction behind its flag. The Original totals are converted first, and the left-out
    rows for sets that did not show the total are written before the set changes are converted, so the order is right.
    Set rows are computed over the set's effective view.
  - C20–C21: `layout_version` is written with every composed WebP (run result, `store_redrawn`: the only two writers of
    `webp_sha`). `redraw_shape` recomposes once with reason `layout`. `settled_placements` keeps the stored geometry
    and its origin, so a stored rule gap is recomposed Across at mid-height, and only lines without geometry are placed
    by the rule.
- **Tests.** Every row's test observes its boundary's exact outcome and would fail on a wrong one. No test reads
  internals. C5(a) reads the SVG text the engine produces; C11(c) reads the card reason "unknown unit", which is the
  drawn result's `unknown_unit` as the card shows it.
- **Assumptions (handoff 1–10).** None contradicts book `08D` §21. They are reported to the owner in the narrative.
- **Hard constraints.** H1–H8 hold. The commands are thin (H8). No platform term was added to core (H7). The switch and
  the recompose are idempotent (H4): the flag, and `layout_version`. No live service runs in the suite.
- **Notes → `backlog_corrections/CR36_lines_across_and_sums.md`.**
  - The switch's blank snapshot stops published converted views from redrawing on a later guide-line change.
  - `captions` and `sum_value` disagree on a Dimension object without a string value.
  - `line_set` on a sum slot allows a member set that duplicates another sum on the view.
  - App start now parses every stored spec once, so one bad row stops the store from opening.
