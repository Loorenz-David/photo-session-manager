---
phase: CR40_cut_at_crossings
title: Where lines cross, the guide line is cut — every composed drawing is described as strokes before it is drawn; where an extension (guide) line crosses another line's extension line, dimension line, tick or number it is drawn with a small gap (2.5 line weights from the crossed stroke's middle), the longer of two crossing guide lines yields, dimension lines, ticks and numbers are never cut, no mark is added, short stubs are dropped but never the piece that meets its own line; a drawing without a crossing is drawn as before; unpublished drawings are recomposed once with no call, published ones untouched; Settings names the lines that cross on the example drawing and over the pieces Try on tried, with a suggested side when it would shorten the cut line's guides; nothing is moved and nothing is shown while shooting
difficulty: high
projection: no
depends_on: [CR39_beside_the_part]
blocked_on: none
---
# CR40 — Where lines cross, the guide line is cut (changelog E24; book `08D` §24 rules 1–4)

**Tracker:** APPROVED (2026-12-10, opus: review r1 APPROVED_WITH_NOTES; perimeter = the handoff's declared paths across `f9da6e43`, `ebce8957`, no extra or missing path; Review-mode commands all green (illustrate engine cr40_ 18, research engine cr40_/cr37_ 32, UI cr40 10); all 35 rows have a boundary test that fails on a wrong outcome; Review-mode reading checks hold; implementer's full-suite stamp stands; H1–H8 hold; 3 notes in `backlog_corrections/CR40_cut_at_crossings.md`.)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of `plans/CR39_beside_the_part.md`: APPROVED on branch `feature/settings-kit`.)

## Goal
`master_plan_corrections.md` §5 **XG** (XG1–XG9): (U1) the strokes of a composed drawing (XG1), what counts as a
crossing (XG2), which stroke is cut (XG3), the gap and the pieces (XG4), the line layer drawing the pieces (XG5), the one
recompose at layout version 3 (XG6); (U2) the pairs and the suggested side (XG7), the crossings of Try on and of the
example drawing with one new command (XG8), the notes in Settings (XG9); the guide.
**Not here:** moving a line, a side or a row for a crossing (book rule 2: the owner places the lines); a circle or any
mark at a crossing; any call, value, publishing or phone change; the Settings editing canvas (it draws lines between
their ends, no guide lines: §8 v26); the session's cards and large view (book rule 3: nothing while shooting).

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 2 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR40·C<n>(<row>)`. Tests are named after their row (`cr40_c3a_<slug>`).
- **Open details:** book `08D` §24 (rules 1–4), read with §16 rule 2, §20, §21, §23; `master_plan_corrections.md` §5
  **XG**, §4.35, §6 v26, §8 v26; `master_plan_settings.md` §5 EX, TO; then the smallest option. Record each under
  **Assumptions** in the Review log.
- §3's Perimeter rule applies. Existing suites stay green unchanged, except these **declared changes** (each listed in
  the handoff): `cr37_nothing_to_draw.rs` `cr37_c7a` (its literal `2` becomes `place::LAYOUT_VERSION`) and `cr37_c7c`
  (its fixture's `layout_version=1` becomes `place::LAYOUT_VERSION`: under XG6 (b) a version-1 settled drawing is
  recomposed, so the test keeps its meaning "a settled drawing at the current version is not recomposed"); the
  `TryResult` literal in `setup.rs` and every `TryResult` fixture in the window's tests (`va5b_try_on.test.tsx`
  `result`) gain `crossings: []`; `va3b_mocks.ts`'s `viewSetup()` mock gains `viewExampleCrossings` resolving `[]`;
  `BlockingFinish` (`apps/desktop/src-tauri/src/lib.rs` ~6671) gains `example_crossings` (`Ok(vec![])`). No existing
  assertion on a stroke, a pixel or an SVG path changes: every existing engine fixture has one line or lines that do not
  cross (XG5's invariant). Any other re-derived test is named in the handoff with the reason.
- **CR32's plan check** (`cr32_query_plans`): no new statement (XG6 reuses `redraw_shape`). Nothing is added to its lists.
- **CR30's read guard** (`cr30_read_guard.test.ts`): `viewExampleCrossings` is listed under READ in `readGuard.ts` and
  read only through `reads.viewCrossings` (QC8).
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR40_cut_at_crossings.md`.
- **Implementer:** the runner default (Codex; Claude Opus when Codex is out). The plan sets no `implementer:` key: the
  risk is Rust geometry in the engine and research (U1, half of U2); the window part is two short notes and one count
  over Try on's results. **`difficulty: high`:** every failure is silent and lands on every drawing: the wrong line cut,
  a gap left in a dimension line or a number, a stub, a drawing without crossings changed, a published drawing
  recomposed, a paid call for a note.
- **Never in the suite:** the network, Capture One, the shop, a real model. The research harness's fakes
  (`crates/research/tests/engine/harness.rs`; `id2_runs.rs` `ill()`, `style`, `check`, `shoot`, `draw`; the model
  fake's `requests`).
- **Numbers:** every expected coordinate below is derived from `Metrics::for_drawing(400, 300)` (`font` 16, `base` 24,
  `step` 24, `tick` 4, `line_width` 1.5, so `H` = 3.75, the grown number box +3, `MIN_PIECE`·lw = 6) and today's
  `drawn_layout` (an Outside line's dimension line at `bbox edge ± (24 + 24·row)`; LA1's extension start one `0.25·tick`
  = 1 px past the last opaque sample; the drawn end `0.4·tick` = 1.6 px past the dimension line). Compare floats within
  `1e-3`.
- **The fixtures:**
  - **`table()`** (engine; `RgbaImage` 400×300, transparent): opaque black at the **top** `x 40..=359, y 60..=79`, the
    **legs** `x 70..=89` and `x 310..=329`, `y 80..=259`, the **shelf** `x 70..=329, y 200..=209`; `mask` =
    `Mask::from_alpha` of it (bbox `x 40..=359, y 60..=259`). **`table_rgb()`** (research): the same piece black on
    white (`RgbImage`), as `cr39_beside_the_part.rs` `bench` builds its image and mask.
  - **`line(id, side, row, a, b, label)`** (engine): a `DrawnLine` with `LineSpec { id, rule: spots(), side, row,
    direction: Straight, placement: Outside, … }` (`cr36_lines.rs`'s `spec` and `spots()`), `Placement::Placed(Ends {
    a, b, origin: Human })`, `label`, no highlight, `group: None`, `total: false`. **`across(id, a, b)`**: the same with
    `placement: Across`, `label: None`.
  - **Engine lines:** `W` = `line("width", Bottom, 0, (40, 79), (359, 79), Some("120 cm"))` (ends at the top's
    corners: its guide lines run down past the legs); `S` = `line("shelf", Right, 0, (329, 200), (329, 259),
    Some("40 cm"))` (shelf to floor at the right leg); `A` = `line("a", Bottom, 0, (100, 100), (300, 100), None)`, `B` =
    `line("b", Right, 0, (200, 200), (200, 240), None)` (with `mask: None` and outline `PxBox {40, 60, 359, 259}`; every
    guide line of A and B is 183.6 px); `G` = `line("gap", Bottom, 1, (90, 259), (310, 259), Some("50 cm"))`; `D` =
    `line("drop", Bottom, 1, (200, 259), (365, 259), None)`.
  - **`strokes(lines)`** = `cross::strokes(400, 300, lines, true, mask.bbox().unwrap(), Some(&mask))` unless a row says
    `mask: None`.
  - **`table_world()`** (research): `va5a_example_call::fixture(false, false)` (Front: Width `extent` bottom row 0 45 cm,
    Height `extent` right row 0 80 cm, Leg gap `ill.leg_gap` 109 cm), then the Leg gap's line set by `line_set` to
    `{"rule":"gap","at":0.3,"pick":"outermost","side":"bottom","row":1,"placement":"outside"}` (on `table()` its ends are
    `(90, 199)`–`(309, 199)`, its guide lines start under the shelf at `y = 210` and cross Width's dimension line at
    `y = 283`). **`drawn table`**: `table_world()` drawn as `cr39_beside_the_part.rs` `drawn_bench` draws (`FakeCutout`
    of the mask, `s.style(png(&table_rgb()))`, `s.check("check:1", "sideboard_front")`, `s.shoot(1,
    "sideboard_front")`, `s.draw()`). If the check's local backstop refuses the synthesized drawing, the implementer
    records under **Assumptions** which passing answer it used; the rows' outcomes do not change.
  - **`ready table example`**: `table_world()` with a `ready` example row over a PNG of `table()`'s mask
    (`cr39_beside_the_part.rs` `ready_example`, made `pub(crate)` or copied). **"No call"** = `cr34_parts::all_calls(s)`
    and `s.runs()` unchanged across the row's action. **The log** = `cr34_parts::logged`.
  - **The window world** (C8–C9): `<ViewsPage itemType="Tables" viewId={3} />` under `<Assistant />` as
    `va5b_try_on.test.tsx` renders it (`va3b_fixture.tsx` `install(world())`, `stubStage`, services mocked through
    `va3b_mocks.ts`); a pair `pair(side, first = 'Width', second = 'Shelf height')` = `{first: 11, second: 12,
    first_name: first, second_name: second, side}` (ids swapped when the names are).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The strokes, crossings, cuts and gaps; the line layer drawing the pieces; the one recompose at layout version 3 (XG1–XG6) | 5 | 18 | yes (engine `cross.rs`/`layer.rs`, research `place.rs`) |
| U2 | The pairs and the suggested side; Try on's and the example's crossings and the command; the notes on the Views page and in Try on; the guide (XG7–XG9) | 4 | 17 | yes (engine `cross.rs`, research `place.rs`/`setup.rs`/`api.rs`/`api_impl.rs`, desktop command and bindings, window, guide) |
| **Total** | | **9** | **35** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §5 **XG**, §4.35, §6 v26, §8 v26, the v26 notes; §5 **LA** (LA1 extension start, LA6
  (f)–(h) layout version and recompose), **NV6**, **ES4**, **BE** (BE5 rows, BE6 As published, Try on).
- `master_plan_settings.md` §5 EX (SV.2 As published), TO (Try on); `master_plan_illustrator.md` §4.1.
- Book `08D` §24, §16 rule 2, §20, §21, §23.
- Code: `crates/illustrate/src/layer.rs` (`Metrics` ~21, `DrawnLine` ~41, `stacked_rows` ~57, `line_svg` ~133: the
  extension loop ~173–190, the number gap ~201–212, the ticks ~227–239, the text ~240–254);
  `crates/illustrate/src/lines.rs` (`EXTENSION_GAP` ~143, `drawn_layout` ~209, `place` ~320, `layout` ~476);
  `crates/illustrate/src/compose.rs` (`compose` ~46, `label_regions` ~137–172); `crates/illustrate/src/lib.rs`;
  `crates/research/src/illustrator/place.rs` (`LAYOUT_VERSION` ~407, `layout_outdated` ~409, `drawn_view` ~1251,
  `Composed` ~1342, `compose_view` ~1352); `actions.rs` (`redraw_shape` ~737, its layout test ~787);
  `setup.rs` (`ExampleLine` ~309, `lines_on_example` ~591, `published_drawn` ~902, `example_render` ~940, `TryLine`
  ~1801, `TryResult` ~1810, `try_on` ~1845, its `compose_view` and `TryResult` ~1975–2015);
  `crates/research/src/illustrator/api.rs` (~147 `lines_on_example`), `crates/research/src/api_impl.rs` (~392);
  `apps/desktop/src-tauri/src/commands/view_setup.rs` (`TryLineDto` ~214, `TryResultDto` ~223, `view_lines_on_example`
  ~494, `view_try_on` ~526); `apps/desktop/src-tauri/src/lib.rs` (command lists ~3448, ~5752; `BlockingFinish` ~6671);
  `apps/desktop/src/services/viewSetup.ts`; `apps/desktop/src/lib/query/{keys.ts (~107), reads.ts (~137),
  readGuard.ts (~28)}`; `apps/desktop/src/features/settings/dimensions/{ViewsPage.tsx (the stage ~886–893, the line
  invalidations ~222–237), TryOnPanel.tsx (results ~170–178), words.ts}`.
- Tests to copy from: `crates/illustrate/tests/engine/cr36_lines.rs` (`table`, `spec`, `spots`, `line`, `ends`;
  `cr36_c5a_svg_extensions`), `ic1_look.rs` (`svg_paths`, `path_points`), `cr39_rows.rs`;
  `crates/research/tests/engine/{cr39_beside_the_part.rs (bench, drawn_bench, ready_example, publish), cr36_lines.rs
  (layout_version ~446–527), cr37_nothing_to_draw.rs (cr37_c7a–c), va5a_example_call.rs (fixture), va5a_try_on.rs,
  cr34_parts.rs (all_calls, logged)}`; `apps/desktop/src/features/settings/__tests__/{va5b_try_on.test.tsx,
  va3b_fixture.tsx, va3b_mocks.ts, cr39_beside_the_part.test.tsx}`.

## What planning found (verified in code on this branch, 2026-12-10, HEAD 1fb348c3)
- **One place draws every guide line.** `layer::line_svg` draws each extension as one `<path>` from `drawn_layout`'s
  start (LA1) to `to + dir·0.4·tick`, then the dimension line in two halves around the number's gap, two slash ticks and
  the number. `compose` calls it for every WebP: the pieces (`place::webp` ← `compose_view`), Try on
  (`compose_view`), As published (`example_render` → `published_drawn`), the setup picture (`setup_render`) and the
  example panels (`example.rs` ~159). So the cut belongs in the engine, once.
- **Everything is in drawing pixels.** `Metrics::for_drawing` scales the font, tick, rows and line weight
  (`max(0.0025·d, 1.5)`) with the drawing's long side; `compose` scales the whole canvas to 1600 px afterwards, so a gap
  in line weights is the same share of the stroke on every drawing.
- **The number already has a halo box.** `compose`'s `label_regions` whitens line-coloured pixels in a box around each
  number (`n·font·0.42 + font·0.15` by `font·0.55`, swapped past 45°); XG1 (e) uses that box, so an extension through a
  number already reads as cut there and XG makes it explicit for every render.
- **A parts line's segments share `spec.id`** (`place::drawn_lines` ~1201–1207, `group = spec.id`), so "one line" is
  "one id".
- **Nobody draws guide lines in Settings' editing canvas.** `ViewCanvas.tsx` draws each line between its two ends;
  As published shows `example_render`'s PNG and Try on's As published shows the result's WebP: both engine renders.
- **The layout version is CR36's mechanism** (`place.rs` ~407–440, `redraw_shape` ~785–791): raising it to 3 with
  `layout_outdated = version < 3` recomposes each settled unpublished drawing once, with no call, approval kept;
  `cr37_c7a` pins `2` and `cr37_c7c` pins "version 1 not recomposed" (both re-derived, above).
- **The window refetches the example's lines on every line change** with the predicate `['view', 'lines', viewId]`
  (`ViewsPage.tsx` ~222, ~228, ~237; `bridge.ts` ~129, ~139); a key under that prefix follows them for free.

## Unit 1 — The engine cuts guide lines where they cross

**Unit id:** `CR40·U1` · **Rows:** CR40·C1–C5 · **Changes app files:** yes

### Goal
XG1–XG6: `cross.rs` (`strokes` with its constants, crossings, cuts and pieces); `line_svg` draws the pieces;
`LAYOUT_VERSION` 3 and `layout_outdated`.

### Files
New: `crates/illustrate/src/cross.rs`, `crates/illustrate/tests/engine/cr40_crossings.rs` (and `mod cr40_crossings;` in
`crates/illustrate/tests/engine/main.rs`), `crates/research/tests/engine/cr40_cut_at_crossings.rs` (and `mod
cr40_cut_at_crossings;` in `crates/research/tests/engine/main.rs`). Edited: `crates/illustrate/src/{lib.rs, layer.rs}`,
`crates/research/src/illustrator/place.rs`, `crates/research/tests/engine/cr37_nothing_to_draw.rs` (declared),
`crates/research/tests/engine/cr39_beside_the_part.rs` (`ready_example` made `pub(crate)`, if reused).

### Core mechanisms
- `cross::strokes` (XG1–XG4) — C1–C4 (input → output on the real function, engine tests).

### Ordered tasks
1. Engine `cross.rs` (XG1–XG4, §4.35): the constants, `Seg`, `NumberBox`, `Extension`, `LineStrokes`, `CrossingKind`,
   `Crossing`, `Strokes`; `strokes` (strokes per XG1, crossings per XG2, cuts per XG3, pieces per XG4).
2. Engine `layer.rs` (XG5): `line_svg` draws each extension's `pieces` from `cross::strokes` (one path per piece);
   nothing else changes.
3. Research `place.rs` (XG6): `LAYOUT_VERSION = 3`; `layout_outdated(version, _state) = version < 3`.
4. The declared test changes; tests (C1–C5).

### Criteria (5 criteria, 18 rows)
Boundary for C1–C4: `cross::strokes` / `layer::line_svg` / `compose::compose` on the fixtures of "How to work this
plan" (engine tests). Boundary for C5: the research harness (`drawn table`, `s.h.restart()`, `s.h.tick(1_100)`).
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR40·C1(a) | the owner's coffee table | `strokes([W, S])` | `crossings` = two, both `ExtensionExtension`, `lines (0, 1)`, `cut Some(0)`, at `(359, 200)` and `(359, 259)`; S's two extensions have one piece each (`(330, 200)–(384.6, 200)`, `(330, 259)–(384.6, 259)`); W's left extension one piece `(40, 80)–(40, 284.6)` | XG2 (b), (d), XG3 (a) ("the longer one is cut"), book §24 rule 1, the owner's case |
| CR40·C1(b) | equal lengths: the later line yields | `strokes([A, B])` and `strokes([B, A])`, `mask: None` | `[A, B]`: B's extensions each in two pieces, `(201, y)–(296.25, y)` and `(303.75, y)–(384.6, y)` for `y` 200 and 240; A's right extension one piece. `[B, A]`: A's right extension in three pieces `(300, 101)–(300, 196.25)`, `(300, 203.75)–(300, 236.25)`, `(300, 243.75)–(300, 284.6)`; B's whole | XG3 (a) (`SAME_LENGTH`, larger index) |
| CR40·C1(c) | an extension yields to a dimension line | `strokes([W, G])` (G's guide lines, 48.6 px, are shorter than W's 204.6 px) | two `ExtensionDimension` crossings, `cut Some(1)`, at `(90, 283)` and `(310, 283)`; G's extensions `(90, 260)–(90, 279.25)`, `(90, 286.75)–(90, 308.6)` and the same at `x = 310`; W's extensions one piece each | XG2 (d), XG3 (b) ("whatever the lengths"), book rule 1 ("its dimension line") |
| CR40·C1(d) | an extension yields to a number | `strokes([W, D])` (D's left guide line passes through W's number "120 cm", box `x 156.78..242.22`, `y 274.2..291.8`) | one `ExtensionNumber` crossing, `cut Some(1)`; D's left extension `(200, 260)–(200, 271.2)`, `(200, 294.8)–(200, 308.6)`; D's right extension (`x = 365`, past W's tick) one piece; W's dimension segments `(40, 283)–(159.9, 283)`, `(239.1, 283)–(359, 283)` | XG1 (c), (e), XG2 (c), XG4 (c), book rule 1 ("its number") |
| CR40·C1(e) | two dimension lines: nothing cut | `strokes([across("p", (100, 150), (300, 150)), across("q", (200, 100), (200, 250))])` | `crossings` = one `DimensionDimension` at `(200, 150)`, `cut None`; both `dimension` = one segment each, unchanged; no extensions | XG1 (c), XG2 (d), XG3 (c), book rule 1 ("Dimension lines … are never cut"), §8 v26 |
| CR40·C2(a) | one line never crosses itself | `p1` = `line("p", Bottom, 0, (40, 259), (200, 259), None)` and `p2` = `line("p", Bottom, 0, (150, 259), (359, 259), None)` (both `group Some("p")`); then the same with `p2`'s id `"q"`, `group None` | same id: `crossings` empty, every extension one piece; ids `p`, `q`: two `ExtensionDimension` crossings, at `(150, 283)` cut `Some(1)` and at `(200, 283)` cut `Some(0)` | XG2 (a) |
| CR40·C2(b) | near-parallel strokes do not cross | `W` with label `None` and `across("k", (355, 100), (363, 200))` (≈ 4.6°); then with `across("k", (355, 100), (375, 200))` (≈ 11.3°, `sin θ` = 0.19612) | first: `crossings` empty, W's right extension one piece; second: one `ExtensionDimension` at `(359, 120)`, W's right extension `(359, 80)–(359, 100.879)`, `(359, 139.121)–(359, 284.6)` (`H/sin θ` = 19.121) | XG2 (b) (`MIN_CROSSING_SIN`), XG4 (b) |
| CR40·C2(c) | a shared guide is not a crossing | parts segments `line("ext", Bottom, 0, (40, 259), (120, 259), None)` and `line("ext", Bottom, 0, (280, 259), (359, 259), None)` (`group Some("ext")`) and a sum `line("sum", Bottom, 1, (40, 259), (359, 259), None)` (rule `Extent`, origin `Rule`); then with the first segment from `x = 20` | shared: `crossings` empty, the sum's extensions one piece each `(40, 260)–(40, 308.6)`, `(359, 260)–(359, 308.6)`; from `x = 20`: one `ExtensionDimension` at `(40, 283)`, `cut Some(2)`, the sum's left extension `(40, 260)–(40, 279.25)`, `(40, 286.75)–(40, 308.6)`, its right one piece | XG2 (e), §21 rule 3 (Width + Extensions over the leaves) |
| CR40·C3(a) | the gap's exact size | C1(a)'s W | W's right extension `pieces` = `(359, 80)–(359, 196.25)`, `(359, 203.75)–(359, 255.25)`, `(359, 262.75)–(359, 284.6)` (`H` = 2.5·1.5 = 3.75 each side of the crossed line's middle); `whole` = `(359, 80)–(359, 284.6)` | XG4 (a), (b), (d), book rule 1 ("about twice the line's weight on each side") |
| CR40·C3(b) | a stub at the start is dropped | `[W, line("r", Right, 0, (329, 87.75), (329, 259), None)]` (crossing 7.75 px after W's start) | W's right extension `(359, 91.5)–(359, 255.25)`, `(359, 262.75)–(359, 284.6)` (the 4 px stub before the first gap is gone) | XG4 (d) (`MIN_PIECE`) |
| CR40·C3(c) | two close gaps merge | `[W, line("r", Right, 0, (329, 150), (329, 158), None)]` | W's right extension `(359, 80)–(359, 146.25)`, `(359, 161.75)–(359, 284.6)` (the 0.5 px piece between the gaps is dropped) | XG4 (d) |
| CR40·C3(d) | the piece at the line is kept | `[W, line("r", Right, 0, (329, 60), (329, 275), None)]` (crossing 9.6 px before W's dimension line) | W's right extension `(359, 80)–(359, 271.25)`, `(359, 278.75)–(359, 284.6)` (the last piece, 5.85 px, shorter than 6, is kept) | XG4 (d) ("except the piece that reaches `t = L`") |
| CR40·C4(a) | no crossing: today's strokes | `strokes([W])`; and `strokes([W])` with `mask: None` | each extension's `pieces` = `[whole]`; with the mask `whole` = `(40, 80)–(40, 284.6)` and `(359, 80)–(359, 284.6)`; without, `(40, 80)–(40, 284.6)` and `(359, 80)–(359, 284.6)` (today's `+0.25·tick` start) | XG1 (b), Invariant XG1, Invariant XG5 |
| CR40·C4(b) | the SVG draws the pieces | `line_svg(400, 300, 64, &[W, S], true, mask.bbox().unwrap(), Some(&mask))`, its paths read with `ic1_look.rs`'s `svg_paths` / `path_points` | the paths in `LineStyle::LINE` with both ends at `x = 423` are exactly three, `y 144–260.25`, `267.75–319.25`, `326.75–348.6`; S's guide lines are one path each (`y = 264` and `y = 323`, `x 394–448.6`) | XG5, book rule 1 ("the line simply stops and starts again") |
| CR40·C4(c) | the picture has the gap, no mark | `compose(&table(), &[W, S], ComposeOptions { numbers: true, max_edge: 528, frame: AsDrawn })` (margin 64, so scale 1) | pixel `(423, 214)` (W's guide line, away from the crossings) is the line colour `[200, 193, 185, 255]`; pixel `(423, 261)` (inside W's gap, off S's stroke) is not the line colour; pixel `(423, 264)` (S's guide line inside W's gap) is the line colour | XG5, book rule 1 ("no circle or other mark"), `stroke-linecap` default `butt` (SVG) |
| CR40·C5(a) | unpublished drawings recomposed once | `drawn table`; `illustration_approve(<Front>)`; `UPDATE illustrations SET layout_version=2, webp_sha='old'` for Front (as `cr36_lines.rs` ~460); `s.h.restart()`, `s.h.tick(1_100)` twice | no call; no new run; the log has `illustrator.redrawn illustration=<Front> reason=layout calls=0` exactly once; Front's `layout_version` 3 (`place::LAYOUT_VERSION`); its `webp_sha` equals the one before the `UPDATE`; `approved` true | XG6 (a)–(c), book §24 rule 4 ("unpublished drawings are recomposed once without a call") |
| CR40·C5(b) | published drawings untouched | `drawn table`; published (`cr39_beside_the_part.rs` `publish`); the same `UPDATE`; restart and tick | Front's `webp_sha` still `'old'`, `layout_version` 2; no call; no `session_changes` row past `published_seq` | XG6 (c), book rule 4 ("published ones are not touched"), §20 rule 4 |
| CR40·C5(c) | once only | C5(a)'s state; `s.h.restart()`, `s.h.tick(1_100)` | the log has no `reason=layout`; `webp_sha` unchanged | XG6 (d), Invariant XG6 |

### Unit test commands
`cargo test -p psm-illustrate --lib` · `cargo test -p psm-illustrate --test engine -- cr40_ cr39_ cr36_ cr35_ ic1_
id1_` · `cargo test -p psm-research --test engine -- cr40_ cr39_ cr37_ cr36_ cr35_` ·
`cargo test -p psm-testkit --test suite -- illustrator::`

## Unit 2 — Settings says which lines cross

**Unit id:** `CR40·U2` · **Rows:** CR40·C6–C9 · **Changes app files:** yes

### Goal
XG7–XG9: `cross::pairs` with its suggested side; `Composed.crossings`; `TryResult.crossings`; `example_crossings`, the
API method, the command, the DTO and bindings; the window's read, words and two notes; the guide.

### Files
New: `apps/desktop/src/features/settings/__tests__/cr40_crossings.test.tsx`. Edited: `crates/illustrate/src/cross.rs`,
`crates/research/src/illustrator/{place.rs, setup.rs, api.rs}`, `crates/research/src/api_impl.rs`,
`apps/desktop/src-tauri/src/commands/view_setup.rs`, `apps/desktop/src-tauri/src/lib.rs` (declared),
`apps/desktop/src/services/{bindings.ts (generated), viewSetup.ts}`, `apps/desktop/src/lib/query/{keys.ts, reads.ts,
readGuard.ts}`, `apps/desktop/src/features/settings/dimensions/{ViewsPage.tsx, TryOnPanel.tsx, words.ts}`,
`apps/desktop/src/features/settings/__tests__/{va3b_mocks.ts, va5b_try_on.test.tsx}` (declared),
`crates/illustrate/tests/engine/cr40_crossings.rs` (C6), `crates/research/tests/engine/cr40_cut_at_crossings.rs` (C7),
the guide files below.

### Core mechanisms
- `cross::pairs` (XG7) — C6 (input → output, engine tests).

### Ordered tasks
1. Engine `cross.rs` (XG7): `LinePair`, `pairs` (first, order, the side by `total`).
2. Research (XG8): `Composed.crossings` in `compose_view`; `setup::Crossing`; `TryResult.crossings` in `try_on`;
   `example_crossings`; `IllustratorApi::example_crossings` and `api_impl.rs`.
3. Desktop (XG8, §4.35): `CrossingDto`, `TryResultDto.crossings`, `view_example_crossings` registered in both lists;
   `BlockingFinish`; bindings regenerated (`cargo test -p psm-desktop export_bindings`).
4. Window (XG9, §6 v26): `viewExampleCrossings`, `type Crossing`; `readGuard.ts` READ; `qk.viewCrossings`,
   `reads.viewCrossings`; `words.ts` `crossingSide`, `exampleCrossingNote`, `tryCrossingNote`; the Views page's note;
   `crossingRows` and the Try on note.
5. The declared test changes; tests (C6–C9); the guide.

### Criteria (4 criteria, 17 rows)
Boundary for C6: `cross::pairs` on the engine fixtures. Boundary for C7: the research harness (`table_world`, `drawn
table`, `ready table example`). Boundary for C8–C9: the rendered Views page of "The window world", the note found by
`getByRole('note', { name: 'Lines that cross' })`.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR40·C6(a) | the owner's pair, a side | `pairs` of C1(a)'s `[W, S]` | `[LinePair { first: "width", second: "shelf", side: Some(Top) }]` (W's guides on Top total 49.2 px against 409.2 px at the bottom) | XG7 (a)–(b), book rule 3 ("Put Width on top?") |
| CR40·C6(b) | no shorter side, no side | `pairs` of C1(b)'s `[A, B]`, `mask: None` | `[LinePair { first: "b", second: "a", side: None }]` (B is cut; on the left its guides would total 369.2 px against 367.2 px on the right) | XG7 (a) (first = the line cut), (b) (`total(S') < total(S) − tick`) |
| CR40·C6(c) | dimension lines only | `pairs` of C1(e)'s two Across lines | `[LinePair { first: "p", second: "q", side: None }]` (none cut: the earlier line first; an Across line has no side) | XG7 (a)–(b), XG3 (c) |
| CR40·C7(a) | Try on names the pair, no call | `drawn table`; `try_on(s.front, None, &[<Front's illustration>])` | `result[0].crossings` = `[Crossing { first: <Leg gap line>, second: <Width line>, first_name, second_name, side: Some(Top) }]`, the names equal to that result's `TryLine.name`s of those lines; no call; no new run | XG8 (b), (d), book rule 3 ("Try on recent pieces … on how many pieces"; "no call is made for any of this") |
| CR40·C7(b) | the example drawing names the pair | `ready table example`; `example_crossings(s.front, None)` | the same one `Crossing` (ids, `side: Some(Top)`), names as `lines_on_example(s.front, None)` names those lines; no call | XG8 (c)–(d), book rule 3 ("the example drawing") |
| CR40·C7(c) | no crossing, nothing named | `ready table example` and `drawn table`, each with the Leg gap's line set to `{"rule":"gap","at":0.3,"pick":"outermost","side":"top","row":0,"placement":"outside"}`; `example_crossings`, `try_on` | `example_crossings` = `[]`; `result[0].crossings` = `[]` | XG7 (a), XG8 (b)–(c) |
| CR40·C7(d) | no ready example | `table_world()` (no example row); `example_crossings(s.front, None)` | `Ok([])`; no call | XG8 (c) |
| CR40·C8(a) | the note on the example | the window world; `viewExampleCrossings` resolves `[pair('top')]` | the note holds one paragraph `Width and Shelf height cross on the example drawing. Put Width on top?` | XG9 (a), §6 v26, book rule 3 |
| CR40·C8(b) | the words for each side and none | `viewExampleCrossings` resolves `[pair('bottom')]`, `[pair('left')]`, `[pair('right')]`, `[pair(null)]` (one render each) | `… Put Width at the bottom?`, `… Put Width on the left?`, `… Put Width on the right?`, `Width and Shelf height cross on the example drawing. Try Width on another side or row?` | §6 v26 (`crossingSide`, `exampleCrossingNote`) |
| CR40·C8(c) | no note without a crossing or an example | `viewExampleCrossings` resolves `[]`; then a world whose view has no ready example (`example: null`) with `[pair('top')]` | no element with role `note` named `Lines that cross` in either | XG9 (a) ("No pair, or no ready example: no note") |
| CR40·C8(d) | several pairs in order | `[pair('top'), pair(null, 'Leg gap', 'Width')]` | two paragraphs, the Width/Shelf height one first, then `Leg gap and Width cross on the example drawing. Try Leg gap on another side or row?` | XG9 (a) ("in its order") |
| CR40·C8(e) | the note follows the lines | `[pair('top')]` first; the Width line's Side set to Top in its card (as `cr39_beside_the_part.test.tsx` C11 drives the Side control), `viewExampleCrossings` resolving `[]` from then on | after the change the note is gone | XG9 (a) (`qk.viewCrossings` under `['view', 'lines', viewId]`), book rule 2 (the owner moves the line) |
| CR40·C9(a) | Try on counts the pieces | five pieces tried; `viewTryOn` answers four results with `crossings: [pair('top')]` and one with `[]` | the Try on note: `Width and Shelf height cross on 4 of 5 pieces. Put Width on top?` | XG9 (b)–(c), §6 v26, book rule 3 (the owner's example sentence) |
| CR40·C9(b) | a side only when every piece agrees | three results with `[pair('top')]`, `[pair('top')]`, `[pair(null)]` | `Width and Shelf height cross on 3 of 3 pieces. Try Width on another side or row?` | XG9 (c) ("the one every one of those results gives") |
| CR40·C9(c) | the same pair either way round | three results: two with `[pair('top')]`, one with `[pair('left', 'Shelf height', 'Width')]` | one paragraph: `Width and Shelf height cross on 3 of 3 pieces. Try Width on another side or row?` | XG9 (c) (unordered pair; names as on most results; side only with the same first) |
| CR40·C9(d) | one piece | one result with `[pair('top')]` | `Width and Shelf height cross on 1 of 1 piece. Put Width on top?` | §6 v26 (`piece` when `m` is 1) |
| CR40·C9(e) | none, and the order of several | three results with `crossings: []`; then three results: `[pair('top')]`, `[pair('top'), pair(null, 'Leg gap', 'Width')]`, `[pair(null, 'Leg gap', 'Width')]` | no crossings: no note; the three: two paragraphs, `Width and Shelf height cross on 2 of 3 pieces. Put Width on top?` then `Leg gap and Width cross on 2 of 3 pieces. Try Leg gap on another side or row?` (equal `n`: first appearance) | XG9 (c) (rows by `n`, then first appearance) |

### Unit test commands
`cargo test -p psm-illustrate --test engine -- cr40_` ·
`cargo test -p psm-research --test engine -- cr40_ cr39_ va5a_ va3a_` ·
`cd apps/desktop && npm run build` (once, the desktop crate needs `dist/`) ·
`cargo test -p psm-desktop --lib -- commands::view_setup export_bindings` ·
`cd apps/desktop && npx vitest run src/features/settings src/lib/query` · `npm run typecheck`

## Closing gate (once, after the last unit; master_plan_corrections.md §9)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace --no-fail-fast` (per crate when one command exceeds 10 minutes, each run listed in the handoff;
`master_plan_settings.md` §10 v8, v10) · `cargo clippy --workspace --all-targets -- -D warnings` ·
`cargo fmt --all -- --check` · `cd apps/desktop && npm run typecheck` · `npm test`. Known: three Vision cut-out tests
(`ic4_c4c`, `ic4_c4d`, `id1_c2b`) fail on a Mac whose Apple model file does not load (CR35 Review log); list them, do not
fix them.

## Guide files (flow §7A)
- `docs/guide/04_change_impact.md` §Dimension illustrator: a new row — **A guide line cut where lines cross
  (`illustrate::cross::{strokes, pairs}`, `CROSSING_CLEARANCE`, `MIN_PIECE`, `MIN_CROSSING_SIN`, `SAME_LENGTH`;
  CR40, book `08D` §24) ↔ every composed WebP**: `layer::line_svg`, `compose`, `compose_view` (`Composed.crossings`),
  Try on (`TryResult.crossings`), As published (`published_drawn`), `example_crossings` and `view_example_crossings`,
  the Views page's and Try on's notes, `LAYOUT_VERSION` 3 — what breaks: a dimension line or number cut, the wrong
  guide line cut, a stub, a drawing without crossings changed, a published drawing recomposed; test `cargo test -p
  psm-illustrate --test engine cr40_` and `cargo test -p psm-research --test engine cr40_`.
- `docs/guide/03_rules_and_principles.md` §Dimension illustrator rules: one line — **Where lines cross, the guide line
  is cut** (E24, book `08D` §24): a gap of 2.5 line weights, no mark; the longer guide line yields, a guide line always
  yields to a dimension line, tick or number; dimension lines, ticks and numbers are never cut; the app never moves a
  line for a crossing; Settings says which lines cross, shooting never does; no call.
- `docs/guide/02_architecture.md` §Dimension illustrator: the **Lines** bullet names the strokes model (`cross.rs`) between
  the layout and the SVG; the **Settings Views** bullet: the crossing notes on the example drawing and in Try on, and
  `view_example_crossings`.

## Review mode
The reviewer runs, once: `cargo test -p psm-illustrate --test engine -- cr40_` · `cargo test -p psm-research --test
engine -- cr40_ cr37_` · `cd apps/desktop && npx vitest run src/features/settings/__tests__/cr40_crossings.test.tsx`.
The implementer's full-suite stamp stands. Only B1–B4 block. Also check, by reading: `line_svg` takes its extension
strokes only from `cross::strokes` and nothing else in its output changed; only extensions are ever cut (XG3); the
shared-guide test uses the dimension line's ends and `tick` (XG2 (e)); XG7 (b)'s re-placement of a rule `extent` line
on the other side (no row covers it: a rule extent line's guides are rarely the cut ones); `layout_outdated` is
`version < 3` and `redraw_shape`'s guards are unchanged; no card, DTO, event or phone read of a session gains crossings
(XG8 (e)); `example_crossings` and Try on's crossings make no call and write nothing; no line's side or row is changed
anywhere for a crossing.

## Manual try-out (the narrative is built from this)
On the work Mac, with its real data, on the owner's coffee tables.
1. Open the app: a few seconds after the start, an unpublished coffee table's "front side" drawing shows Width's long
   guide line with a small gap where each Shelf height guide line crosses it; Shelf height's guide lines are whole; no
   circle or mark. Settings → AI spending shows no new illustrator cost.
2. Open a published coffee table session: its drawing is as it was.
3. Settings → Dimensions → Coffee Tables → "front side": under the example drawing, "Width and Shelf height cross on the
   example drawing. Put Width on top?". As published shows the gaps.
4. **Try on recent pieces** on five coffee tables: "Width and Shelf height cross on n of 5 pieces. Put Width on top?";
   As published in Try on shows the gaps.
5. Put Width on top (its Side in the line card): the note goes; unpublished drawings are redrawn at no cost with Width
   on top and no gap. Put it back at the bottom: the note and the gaps come back.
6. In a session, nothing about crossings is shown or asked.

## Review log

### 2026-12-10 — implement r1 (implementer, Claude Opus 5.5 in the codex role)
**Built.** U1 (`f9da6e43`): engine `cross.rs` with the §4.35 names verbatim (`CROSSING_CLEARANCE` 2.0, `MIN_PIECE` 4.0,
`MIN_CROSSING_SIN` 0.17, `SAME_LENGTH` 1.0, `Seg`, `NumberBox`, `Extension`, `LineStrokes`, `CrossingKind`, `Crossing`,
`Strokes`, `strokes`): XG1 strokes computed with `line_svg`'s own formulas (so a drawing without a crossing is byte for
byte as before), XG2 crossings on whole strokes (same id never; `|sin θ|` ≥ 0.17; shared guide by the dimension line's
ends within `tick` and `|cos θ|` < 0.17; number box closed), XG3 cuts (longer extension, later line within 1 px; an
extension always yields to a dimension segment, tick or number; `DimensionDimension` cut `None`), XG4 pieces (`H/|sin θ|`
around the crossing, the number box grown by 2·lw, clipped, merged, pieces < 4·lw dropped except the one reaching `t = L`).
`line_svg` draws each extension's `pieces` (one path per piece); nothing else in it changed. `place::LAYOUT_VERSION` = 3,
`layout_outdated(version, _)` = `version < 3`; `redraw_shape` untouched. U2 (`ebce8957`): `cross::pairs` + `LinePair`
(XG7: first = cut more often, tie by first index; side only for Outside + Straight, other side at the lowest row no other
labelled Outside line holds, an `extent`/`Rule` line placed again there, `total(S') < total(S) − tick`);
`Composed.crossings` from `compose_view`; `setup::Crossing`, `TryResult.crossings` (names = that result's `TryLine`
names), `ResearchService::example_crossings` (ready example only; pairs over `published_drawn` on the example's alpha
mask; names as `lines_on_example`); `IllustratorApi::example_crossings` + `api_impl.rs`; `CrossingDto`,
`TryResultDto.crossings`, `view_example_crossings` in both command lists; `BlockingFinish` answers `Ok(vec![])`;
bindings regenerated; window `viewExampleCrossings`, `type Crossing = CrossingDto`, READ in `readGuard.ts`,
`qk.viewCrossings` / `reads.viewCrossings`, `words.ts` `crossingSide` / `exampleCrossingNote` / `tryCrossingNote`
(+ `CROSSINGS_NOTE`), the Views page's note (view shown, not Try on, example ready), `TryOnPanel.tsx` `crossingRows` and
its note above the results grid; guide 02/03/04.

**Assumptions (smallest option, book `08D` §24 and XG).**
1. *Research fixture.* `clear_white` fills closed white into the silhouette, so the plan's `table_rgb()` (top, legs and
   shelf enclose the space between the legs) gives no gap opening and the backstop refuses it (IoU 0.37: "The drawing's
   shape differs from the photo"). The research table has a one-pixel notch in the shelf at `x = 200`, opening that space
   to the background as a real drawing's is; the `FakeCutout` mask is the same image, so the check passes with the plan's
   own answer (`check:1` → `sideboard_front`). No row's geometry passes through `x = 200` on the shelf; every expected
   outcome is the plan's. The example drawing (C7(b), (c)) uses `table()` exactly (no notch; it is read by its alpha).
2. *C2(a) order.* The row names the two crossings without an order; the test asserts XG2 (f)'s order (E's stroke order:
   p's right extension at `(200, 283)` cut `Some(0)` first, then q's left extension at `(150, 283)` cut `Some(1)`).
3. *XG7 (b).* "Drawn Outside line" = placed, with a label, Outside (the lines `stacked_rows` stacks). All of `first`'s
   segments are laid out at `r'` (no `total: true` segment is drawn since E19). Without a mask (`pairs(…, None)`) a rule
   `extent` line keeps its ends (`lines::place` needs a mask).
4. *XG8 (a).* `compose_view` reads the mask as `compose` does: `Mask::from_alpha(&cleared.drawing)`, its bbox as the
   outline (an empty mask: `PxBox` 0, as `compose`).
5. *`example_crossings`.* A view that is not in the guide is `NotFound` (as `lines_on_example`); a ready example whose
   file is gone or whose mask is empty answers `Ok([])`. A pair whose id is not one of the view's lines is left out.
6. *`CrossingDto.side`.* The `Side`'s serde word (`"top"`, `"bottom"`, `"left"`, `"right"`).
7. *Notes' look.* Both notes reuse the existing `sk-views-banner` class (no new CSS); one `<p>` per pair or row.
8. *`crossingRows`.* A result that lists the same unordered pair twice counts once; the side is kept only when every
   holding result names the chosen `first` and the same non-null side.
9. *Window test types.* `services/viewSetup.ts` keeps `type Crossing = CrossingDto` (§4.35, the union with the
   deserialize shape); the test file types its fixtures as the command's answer (`CrossingDto_Serialize`).

**Deviations.** None from a criterion's outcome. Declared test changes, as the plan lists: `cr37_c7a` (`2` →
`place::LAYOUT_VERSION`); `cr37_c7c` (its fixture's `layout_version=1` → `place::LAYOUT_VERSION`, **and** its assertion
`layout(&s) == 1` → `place::LAYOUT_VERSION`, which the fixture change forces: the test still means "a settled drawing at
the current version is not recomposed"); `va5b_try_on.test.tsx` `result` gains `crossings: []`; `va3b_mocks.ts`
`viewSetup()` gains `viewExampleCrossings` resolving `[]`; `BlockingFinish` gains `example_crossings`;
`cr39_beside_the_part.rs` `ready_example` made `pub(crate)` (reused). No other existing test changed; no existing
assertion on a stroke, pixel or SVG path changed. `cross::pairs` was written in U1's `cross.rs` (its C6 tests in U2).

**Observations.** The red baseline was not captured (production code was written before its tests); every row's test
asserts the exact plan outcome and was green at first run except the research fixture (assumption 1). The three
Vision cut-out tests (`ic4_c4c`, `ic4_c4d`, `id1_c2b`) passed on this Mac. Full Rust suite split per crate (§4A, one
command under 10 min each): core/infra/integrations/illustrate/research-tool 1:56; research + desktop 4:09; testkit
6:47. CR32's plan check: no new statement. `qk.viewCrossings` sits under `['view', 'lines', viewId]`, so the page's
existing line invalidations refetch it (C8(e)).


### 2026-12-10 — review r1 (opus): APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED; checkpoints `f9da6e43` (U1) and `ebce8957` (U2) are in `git log`; no code path changed
after `ebce8957` (HEAD `92dd7940` adds only the prompt, handoff and Tracker/Review log).
**Perimeter.** `git diff --stat f9da6e43^ ebce8957` lists 29 paths. They equal the handoff's declared files exactly,
including the declared test changes (`cr37_nothing_to_draw.rs`, `cr39_beside_the_part.rs` `ready_example` →
`pub(crate)`, `va3b_mocks.ts`, `va5b_try_on.test.tsx`, `BlockingFinish`). `cr37_c7c`'s assertion `1` →
`LAYOUT_VERSION` is forced by its declared fixture change and keeps the test's meaning.
**Checks (Review mode, once each).** `cargo test -p psm-illustrate --test engine -- cr40_` 18 ok;
`cargo test -p psm-research --test engine -- cr40_ cr37_` 32 ok; `npx vitest run …/cr40_crossings.test.tsx` 10 ok.
The implementer's full-suite stamp (three per-crate runs, clippy, fmt, typecheck, `npm test` 2107) stands.
**Verified correct (by reading).**
- XG1: `extension_wholes` repeats the formulas `line_svg` used before CR40 (drawn start `+0.25·tick` only without a mask,
  end `+0.4·tick`, `len.max(1)`). The dimension gap, ticks and number box (`label_at`, swapped past 45°) follow XG1
  (c)–(e). `laid_out` uses `stacked_rows` and the same `drawn_layout` call as `line_svg`.
- XG5: the only change in `line_svg` is that the extension loop draws `strokes.lines[i].extensions[*].pieces`. The
  colour, width and `path` call are unchanged, and the dimension, ticks, number and highlight code is untouched. With no
  crossing, `pieces == [whole]`, so the output is byte for byte as before (Invariant XG5).
- XG2: the same `spec.id` is skipped. `segments_cross` uses closed segments, treats parallel lines as no crossing and
  requires `|sin θ| ≥ 0.17`. `shared_guide` uses the dimension line's ends `a`/`b`, point-to-segment distance `≤ tick`
  and `|cos θ| < 0.17`, and covers only dimension segments and ticks (not the number). The number box is closed. The
  order follows XG2 (f): E of `i`, then E of `j`, then dimension against dimension.
- XG3: only extensions ever collect removed stretches; `DimensionDimension` is cut `None` (Invariant XG3). Crossings
  are found on `whole` before any cut. On a tie within `SAME_LENGTH`, `j` (the later line) is cut.
- XG4: `H = (0.5 + 2.0)·lw`; a segment crossing removes `H/|sin θ|` on each side; a number removes the box stretch
  grown by `2·lw`. Stretches are clipped to `[0, L]` and merged when they overlap or touch. Pieces under `4·lw` are
  dropped, except the one ending at `L`.
- XG6: `LAYOUT_VERSION = 3`, `layout_outdated = version < 3`; `actions.rs` (`redraw_shape` and its guards) is not in
  the diff.
- XG7: the pair key is unordered; `first` is the line cut more often, the earlier one on a tie; pairs are sorted by
  `(first index, second index)`. A side is suggested only for an Outside + Straight line. `r'` is the lowest row on
  the other side not held by another placed, labelled Outside line. An `extent`/`Rule` line is placed again on the
  other side with `lines::place` when there is a mask. The side is given only when `there < now − tick`. Beside lines
  use their landed `spec.side` (place.rs `land`).
- XG8: `compose_view` computes the pairs on the cleared drawing's `from_alpha` mask and its bbox, as `compose` does.
  `try_on` names the pairs from that result's `TryLine`s. `example_crossings` gives `[]` with no shot or no ready
  example, otherwise uses `published_drawn(…, None)` on the example's alpha mask (what `example_render` draws), with
  names from `lines_on_example`. Neither calls a provider, starts a run or writes anything (C7 asserts calls/runs). The
  only readers of `Composed.crossings` are in `setup.rs` (`try_on`). No card, session DTO, event or phone read gains
  crossings (the grep finds them only in `setup.rs`, `place.rs`, `api*.rs`, `view_setup.rs`, `lib.rs` (registration
  and `BlockingFinish`), bindings and the two Settings components).
- XG9: the Views page note appears only when `view && !trying && ready && crossings.length > 0`. `qk.viewCrossings` is
  `['view','lines',viewId,setId,'crossings']` (under the prefix that line changes invalidate, with `staleTime: 0`). The
  call is listed as a READ in `readGuard.ts`, read only through `reads.viewCrossings`. `crossingRows` follows XG9 (c):
  unordered key; names and order by majority with a tie going to the earliest; a side only when every holding result
  gives the same non-null side with the chosen `first`; rows by `n` descending, then first appearance. The words match
  §6 v26 (`piece` when `m` is 1).
- No line's side or row is written anywhere for a crossing. H1–H8 hold: no external write, no new kind of pixel
  processing beyond the illustrator's own vector layer, the logic lives in services and the command is thin.
- Every row: the test sits at the row's boundary and asserts the row's exact outcome (exact crossing lists with
  kind/lines/cut/at, exact pieces within `1e-3`, exact SVG paths, exact pixels, exact log count, exact `Crossing`, exact
  paragraphs). None of them accepts several outcomes or asserts its own fixture.
**Assumptions (implementer) assessed.** None contradicts book `08D` §24. (1) The research fixture's one-pixel shelf
notch is a test-fixture change only; every row's expected outcome is the plan's. (2) C2(a)'s order is the order XG2 (f)
gives. (3)–(9) are the smallest options consistent with XG7–XG9 and §4.35.
**Notes** (`backlog_corrections/CR40_cut_at_crossings.md`): pairs computed on every composition but read only by Try
on; a fixed 20 ms wait in one window absence check; the stale cross-references the orchestrator folds (book §16 rule 2,
`master_plan_illustrator.md` §4.1, `master_plan_settings.md` EX/TO).
**Mutation probes:** none (flow.md §4). No production or test file was touched by this review.
