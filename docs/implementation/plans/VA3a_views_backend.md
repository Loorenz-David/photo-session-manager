---
phase: VA3a_views_backend
title: The Views page's backend — the line spec gains the drawn ends, a distance, a number side and the rule `example`; the engine draws them; the view's example drawing is made (one style call and one check in a Settings run), reused or failed, never by itself; the outline, the lines on the example, the rule choice, sample values and the As published render are read with no call; lines not yet confirmed live as drafts; the commands, bindings and reads for the Views page
difficulty: high
projection: no
depends_on: [VA2_measurements]
blocked_on: none
---
# VA3a — The Views backend (book `08E` VA-D7, VA-D9, VA-D12, VA-D14, VA-D19, MC-VA1, MC-VA4; §5 step 3, backend)

**Tracker:** APPROVED (2026-12-10, opus, re-review r2: APPROVED_WITH_NOTES — F1–F4 resolved as corrected, perimeter exact, checks green; r1's 12 notes stay in `backlog_settings/VA3a_views_backend.md`)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
`master_plan_settings.md` §5 **LX** (U1), **EX** and **SR** (U2), **SN.1**, **OE**, **RC**, **SV** (U3), **DR** and the
commands of §4.6 marked VA3a (U4). Nothing new on screen: the Views page that uses them is VA3b.
**Not here:** the setup call (VA4a); the example call (VA5a: until then an `example` line on a piece is unplaced, LX.5);
Try on (VA5a); any screen; a numbered migration.

## How to work this plan (flow.md §10, master_plan_settings.md §3)
One runner phase of 4 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `VA3a·C<n>(<row>)`. Tests are named after their row (`va3a_c1a_<slug>`).
- **Open details:** book `08E` VA-D7, VA-D9, VA-D12, VA-D14, VA-D17, VA-D19, MC-VA1, MC-VA4; `08D` §5.3, §6, §8, §9,
  §16–§21; `master_plan_settings.md` §4.3–§4.9, §5 LX, EX, SR, AV, SN, OE, RC, SV, DR; `master_plan_illustrator.md`
  §5 CL, IMG, DI2, DI4, KG, GS; `master_plan_corrections.md` §5 LC, ES, LA; then the smallest option. Record each under
  **Assumptions** in the Review log.
- §3's Perimeter rule applies. Existing suites stay green unchanged, except these **declared additions** (each listed in
  the handoff):
  - every core `GuideLineSpec { … }` literal gains `ends: None, distance: None, number_side: None`
    (`crates/core/src/services/dimension_guide.rs` `new_line_spec` and the CR36 literals; test literals in
    `crates/testkit/tests/suite/illustrator/{ic2_sets.rs, cr36_guide_lines.rs}`);
  - every engine `LineSpec { … }` literal gains `distance: 0.0, number_side: None` (the literals CR36 listed in its plan
    "How to work this plan", plus CR36's own new ones) — or `..LineSpec::default()` if the implementer adds a `Default`;
  - every `ImageEditRequest { photo, … }` becomes `{ source: EditSource::Photo(photo), … }` (`illustrator/run.rs`
    `style_call`, `fakes.rs`, the adapter, research tests that build one);
  - `crates/testkit/tests/suite/p01_storage_identity.rs`' exact table list gains `dimension_view_examples` and
    `dimension_line_drafts`;
  - `apps/desktop/src-tauri/src/lib.rs` test `id2_c29c_…`'s command list gains the §4.6 VA3a commands.
- **Never in the suite:** the network, a real model. Fakes replay recorded answers: the style answer is a recorded
  drawing of `crates/illustrate/fixtures/drawings/` (as `id2_runs.rs` `Ill::style` gives one), the check answer a
  recorded entry of `crates/illustrate/fixtures/responses/checks.json`. Derived test images (greyscale inputs, synthetic
  silhouettes) are made by the test at run time; no fixture is hand-edited.
- **Test homes:** engine rows `crates/illustrate/tests/engine/va3a_lines.rs`; core/store rows on `TestApp`
  `crates/testkit/tests/suite/illustrator/{va3a_drafts.rs, va3a_examples.rs}`; research rows on the harness
  `crates/research/tests/engine/{va3a_example.rs, va3a_setup_reads.rs}`; the command rows in `apps/desktop/src-tauri/
  src/lib.rs`'s test module (as `id2_c29c`); the window rows `apps/desktop/src/lib/query/__tests__/va3a_bridge.test.ts`.
  Each with its `mod` line.
- **Reviewer notes** go to `docs/implementation/backlog_settings/VA3a_views_backend.md`.
- **Implementer:** the runner default (Codex; Claude Opus when Codex is out). The plan sets no `implementer:` key.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Line spec and engine: `ends`, `distance`, `number_side`, the rule `example` (core, engine, research's mapping), `across_height_of` (LX) | 5 | 14 | yes (core, engine, research) |
| U2 | Example drawings: the gateway's owner-file source, `setup` runs, make / use / sources / states, never by itself (EX, SR, AV) | 6 | 14 | yes (research, infra, core events) |
| U3 | Reads on the example: outline, lines on the example, the rule choice, sample values, As published (SN.1, OE, RC, SV) | 5 | 14 | yes (research, engine) |
| U4 | Drafts (DR), the commands, bindings, reads, events and the guide | 5 | 14 | yes (core, infra, desktop commands, bindings, window services, guide) |
| **Total** | | **21** | **56** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §7A, §10); `master_plan_settings.md` §3, §4.3–§4.9, §5 (LX, EX, SR, AV, SN, OE, RC,
  SV, DR), §8.
- Book `08E` §3 VA-D7, VA-D9, VA-D12, VA-D14, VA-D17, VA-D19; §4 MC-VA1, MC-VA4; `08D` §5.3, §6, §8, §9, §21.
- Code: `crates/core/src/domain/dimension_guide.rs` (`LineRule` ~95, `GuideLineSpec`, `Raw`, `validate`, `trimmed`,
  `DEFAULT_ACROSS_HEIGHT`, `LinePlacement`); `crates/core/src/services/dimension_guide.rs` (`line_sum_add` ~67,
  `set_line_sum_add` ~101, `set_line_set` ~481, `dimension_remove` ~799, `view_remove` ~906, `line_set` ~935,
  `new_line_spec`); `crates/core/src/services/template_rules.rs` (`rule_delete` ~465); `crates/core/src/events.rs`;
  `crates/illustrate/src/{lines.rs (Rule ~80, LineSpec ~99, place ~295, layout ~443), spots.rs (SpotMap, spot_names,
  SPOT_TOLERANCE_SHARE), layer.rs (Metrics), compose.rs (compose ~46), label.rs (cm_label), mask.rs}`;
  `crates/research/src/{domain.rs (Stage ~69, RunTrigger ~227), ports.rs (ImageEditRequest ~51), gateway.rs, fakes.rs,
  browse.rs (browse_run ~268, browse_may_call ~317), runs.rs (day_limit_reached ~173), spending.rs, store.rs,
  images.rs (ResearchImage ~46), adapters/openai/images.rs}`; `crates/research/src/illustrator/{api.rs, files.rs
  (GuideFiles ~81), run.rs (style ~302, style_call ~327, check ~368), place.rs (line_spec ~58, cleared_drawing,
  shown_values), actions.rs (reference_render ~1373), images.rs (DrawingImage::on_white ~26)}`;
  `crates/infra/src/sqlite/{ensure.rs (ensure_guide_set_tables ~162), store.rs (open_with_default_shape ~99),
  guide.rs}`; `apps/desktop/src-tauri/src/{lib.rs (collect_commands!, export_bindings ~4968, id2_c29c ~5666),
  commands/dimension_guide.rs (ShotGroupDto)}`; `apps/desktop/src/{lib/query/{keys.ts, reads.ts, readGuard.ts,
  bridge.ts}, services/{dimensionGuide.ts, illustrations.ts}}`.
- Tests to copy from: `crates/illustrate/tests/engine/{cr36_lines.rs, id1_lines.rs}`; `crates/research/tests/engine/
  {harness.rs, id2_runs.rs (Ill, styled, calls, answered), cr36_lines.rs, browse.rs, cr1_spending.rs}`;
  `crates/testkit/tests/suite/illustrator/{ic2_sets.rs, cr36_guide_lines.rs}`; `apps/desktop/src/lib/query/__tests__/`
  (the bridge tests).

## What planning found (verified in code, 2026-12-09)
- **`ImageEditRequest` takes only a session photo** (`photo: ResearchImage`, which carries a `photo_id`); the adapter
  reads `request.photo.bytes()`; the gateway writes an outbound row per photo. An owner file needs a second source
  (SR.4: `EditSource::File`).
- **The gateway needs a run** (`CallGateway::call(run_id, …)`), and `research_runs` holds `session_id` and `item_id`
  NOT NULL. `browse_run` already makes a finished one-call run; `setup` runs follow it with session 0, item 0 (SR.1).
  Spending lists sessions by id; session 0 is never a session (SR.2).
- **A piece's drawing is one style call then one check**, with a second style attempt on findings (`run.rs` ~721). The
  check sends the photo as `images` (a `ResearchImage`); for the example the photo is an owner file, so it goes as
  `drawings[0]` (IMG.4's channel for derived images) and the drawing as `drawings[1]` (EX.4).
- **The guide has no place for a line without a measurement** (`UNIQUE(view_id, dimension_id)`; every line API is keyed
  by its dimension): drawn lines that are not yet confirmed need their own table (DR).
- **The engine draws no extra distance and no number beside a line** (`layout` puts the label at the middle, `flip` only
  for aligned lines), and has no rule fed by drawn ends: LX.2, LX.3 add them; `Rule::Example` takes its ends from the
  `SpotMap` (keys `example:<line id>:a|b`), so the model's answer (VA5a) and human points use the paths spots lines use.
- **Kept references record no shot** (`dimension_guide_references`: view_id, drawing_sha, geometry, kept_at,
  from_illustration_id), hence EX.2 (a).
- **Legacy `spots` lines have no ends on a new example**: OE (3)–(4).

## Unit 1 — Line spec and engine

**Unit id:** `VA3a·U1` · **Rows:** VA3a·C1–C5 · **Changes app files:** yes

### Goal
LX: the core spec reads, validates and trims `ends`, `distance`, `number_side` and `{"rule":"example"}`; the engine
offsets a line by `distance` rows, moves its number to `number_side`, places `Rule::Example` from the `SpotMap`, and
`across_height_of` gives the height that puts an Across gap at the drawn ends; research hands the keys to the engine and
leaves `example` lines unplaced (no model answer yet).

### Files
New: `crates/illustrate/tests/engine/va3a_lines.rs`. Edited: `crates/core/src/domain/dimension_guide.rs`,
`crates/illustrate/src/{lines.rs, layer.rs, spots.rs, compose.rs}`, `crates/research/src/illustrator/place.rs`
(`line_spec`), the declared literals; research row C5 in `crates/research/tests/engine/va3a_setup_reads.rs` (new).

### Core mechanisms
- `GuideLineSpec` validation of the new keys (LX.1–LX.4) — C1, input → output on the real reader.
- `lines::layout` with `distance` and `number_side` (LX.2, LX.3); `lines::place` for `Rule::Example`; `lines::
  across_height_of` (RC.4) — C2–C4, on synthetic masks.

### Ordered tasks
1. Core: `LineRule::Example`; `SetupEnds`, `SetupEnd`, `NumberSide`, `DISTANCE_MIN`, `DISTANCE_MAX`; `Raw` reads the
   keys; `validate` (LX.1, LX.3, texts §4.9); `trimmed` (LX.4).
2. Engine: `Rule::Example`; `LineSpec.distance`, `.number_side`; `NUMBER_GAP`; `layout` (LX.2, LX.3); `place`
   (`example:<id>:a|b` from the `SpotMap`, `Origin::Model`; human ends win; else `Unplaced(SpotNotFound(<id>))`);
   `spot_names` unchanged in behaviour (it reads only `Spots`); `across_height_of(mask, ends)`.
3. Research: `place::line_spec` maps `LineRule::Example` and the two keys; no spots question names an example line.
4. Tests (C1–C5).

### Criteria (5 criteria, 14 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| VA3a·C1(a) | an example spec round-trips | `{"rule":"example","side":"bottom","ends":{"a":{"x":0.12345,"y":0.9,"words":"front left foot"},"b":{"x":0.88,"y":0.9}},"distance":1.5,"number_side":"above"}` read, validated, `trimmed`, written | written JSON equals the input with `x` `0.1235`; `b` has no `words` key | LX.1, LX.4, VA-D12 |
| VA3a·C1(b) | refusals | example without `ends`; `ends.a.x` 1.2; `distance` 3.5; `number_side` `left` on side `bottom` | `InvalidValue` with, in order: `a line drawn by example needs its two ends`, `an end must lie on the drawing`, `the distance must be between -0.5 and 3 rows`, `the number side does not fit the line's side` | LX.1–LX.3 |
| VA3a·C1(c) | old specs unchanged | every spec JSON stored by the CR36 suite fixtures (extent, gap Across, spots, parts, sum) read and trimmed | each written JSON is byte-equal to the one read | LX.4 |
| VA3a·C2(a) | distance moves the line out | `layout` of an extent bottom line, row 0 with `distance` 1.0; and row 1 with `distance` 0 | the two dimension lines have equal coordinates; `distance` −0.5 puts the line `0.5 × step` closer than row 0 | LX.2 |
| VA3a·C2(b) | the number side | an extent bottom line with `number_side` absent, `above`, `below`; an extent right line with `left` | absent: `label_at` equals today's (`layout` before VA3a); `above`: `label_at.y` = the middle's y − `NUMBER_GAP × font`; `below`: + the same; `left`: `label_at.x` = middle's x − the same | LX.3 |
| VA3a·C3(a) | an example line from the spot map | `Rule::Example` id `L3`; `SpotMap` `{example:L3:a: (0.1, 0.8), example:L3:b: (0.9, 0.8)}` on a 1000 × 500 mask | `Placed` with ends `(100, 400)`, `(900, 400)`, origin `Model` | LX.5, MC-VA3 |
| VA3a·C3(b) | no answer, or human points | the same with an empty `SpotMap`; then with human ends | `Unplaced(SpotNotFound("L3"))`; with human ends `Placed` with the human ends, origin `Human` | LX.5, MC-DI2 |
| VA3a·C3(c) | the spots call never names it | `spot_names` of `[example L3, spots {a: {spot: "front left foot"}, b: floor}]` | `["front left foot"]` | LX.5 |
| VA3a·C4(a) | the height that puts an Across gap at the drawn ends | a synthetic table mask (top slab rows 0–99, legs x 0–49 and 950–999 down to row 499) and ends `(50, 300)`, `(949, 300)` | `across_height_of` returns the `h` for which the engine's Across gap line of that view lies at y = 300 (±1 px) | RC.4, LA2 (d) |
| VA3a·C4(b) | not in an opening | ends `(50, 50)`, `(949, 50)` (inside the slab) | `None` | RC.4 |
| VA3a·C5(a) | research: an example line waits for points | the harness, a guide of Tables › Front with Width (extent bottom) and Leg gap (`{"rule":"example","side":"bottom","ends":…}`); a styled piece run (`Ill::styled`) | the illustration's state `needs_points` with `unplaced` `["Leg gap"]` and reason `Show where "Leg gap" goes`; Width is drawn; the run's `research_calls` hold no `spots` call | LX.5 |
| VA3a·C5(b) | research hands distance and number side to the engine | Width with `distance` 1.0 and `number_side` `below`; render the piece | the drawn Width line's spec (`place::line_spec`) has `distance` 1.0 and `number_side` `Below`; the rendered label lies below the dimension line | LX.2, LX.3, LX.5 |
| VA3a·C5(c) | a guide with only today's rules is unchanged | the CR36 research fixture guide | `place::line_spec` of each line equals CR36's (no new key) and the drawn layout is equal | LX.4 |
| VA3a·C5(d) | the core service stores it | `line_set(view, dimension, <C1(a)'s spec>)` on `TestApp`; `get` | the stored line's spec is C1(a)'s written JSON | LX.1, VA-D12 ("stored as the guide's lines") |

### Unit test commands
`cargo test -p psm-illustrate --test engine va3a_` · `cargo test -p psm-core --lib dimension_guide` ·
`cargo test -p psm-research --test engine -- va3a_` · `cargo test -p psm-testkit --test suite -- illustrator::`

## Unit 2 — Example drawings

**Unit id:** `VA3a·U2` · **Rows:** VA3a·C6–C11 · **Changes app files:** yes

### Goal
EX and SR: the gateway sends an owner file; `setup` runs hold the example's calls; `example_begin` / `example_finish`
make the example (style + check, no retry), `example_sources` / `example_use` reuse a drawing for free; refusals before
any call (AV); `generating` never survives a restart; never by itself.

### Files
New: `crates/research/src/illustrator/setup.rs`, `crates/research/tests/engine/va3a_example.rs`,
`crates/testkit/tests/suite/illustrator/va3a_examples.rs`. Edited: `crates/research/src/{domain.rs (RunTrigger::Setup),
ports.rs (EditSource), gateway.rs, fakes.rs, adapters/openai/images.rs, illustrator/{api.rs, mod.rs, run.rs, files.rs}}`,
`crates/infra/src/sqlite/{ensure.rs (ensure_view_setup_tables), store.rs, guide.rs}`, `crates/core/src/{events.rs,
ports/store.rs}`, `crates/integrations/src/` (the wiring of the new `IllustratorApi` methods, only if a forwarding
impl exists).

### Core mechanisms
- The example's state machine (EX.1, EX.4, EX.5: `generating` → `ready` | `failed`; `interrupted` at open) — C7, C10.
- The gateway's owner-file record (SR.4) — C6.

### Ordered tasks
1. `EditSource`; the gateway's record and outbound rule (SR.4); the adapter reads the bytes of either source.
2. `RunTrigger::Setup`; `setup_run()` beside `browse_run` (SR.1); AV checks before (SR.3, AV).
3. Storage: `ensure_view_setup_tables` (§4.4) with the examples table; the store methods; at open, `generating` →
   `failed` / `interrupted` (EX.5).
4. `setup.rs`: `example_get`, `example_sources` (EX.2), `example_use` (EX.3), `example_begin` / `example_finish` (EX.4),
   the log line §4.7; `AppEvent::GuideExampleChanged`.
5. `view_remove` deletes the view's example rows (DR.8; the drafts part in U4).
6. Tests (C6–C11).

### Criteria (6 criteria, 14 rows)
Boundary: the research harness (`harness.rs`, `id2_runs.rs`'s `Ill` for the fake image and check answers) with a guide
of Tables › Front on shot 1 whose template container has an `example_path` (a test PNG made from
`fixtures/photos/` at run time); `research_calls`, `research_runs`, `research_call_costs`, `research_outbound` read as
`id2_runs.rs` reads them.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| VA3a·C6(a) | an owner file leaves with no session photo | `example_begin` + `example_finish` for Front / shot 1 (style answer `drawings/table_main.png`, check answer `passed`) | the style call's stored request holds `{"file": {"image_sha256": <sha>}}` and no `photo` key; `research_outbound` has no row for the run | SR.4, IMG.4 |
| VA3a·C6(b) | a piece's style call is unchanged | `Ill::styled(1, "sideboard_front")` | its stored request holds `{"photo": {"image_sha256": …}}` and one `research_outbound` row, as before | SR.4 |
| VA3a·C7(a) | made: one style call and one check in a `setup` run | C6(a) | `example_get` → `{state: ready, source: style, drawing_sha: <sha of the cleared PNG in GuideFiles>, reason: null}`; one `research_runs` row `trigger='setup'`, `session_id=0`, `item_id=0`, `state='finished'`; `research_calls` stages `[style, check]` in that order; the log has `view_setup.example view=<id> shot=1 source=style state=ready calls=2` | EX.4, SR.1, MC-VA1 |
| VA3a·C7(b) | the input is the black-and-white photo | C6(a) | the image sent (the fake's recorded request bytes) has every pixel `r = g = b` and a long edge ≤ 1536 | EX.4, VA-D9 |
| VA3a·C7(c) | findings are kept, never retried | the check answers findings `["the legs are thinner"]` | state `ready`, `reason` `the legs are thinner`; exactly one style call | EX.4 ("no automatic retry") |
| VA3a·C7(d) | a failed style call | the fake image provider fails `rate limited` | state `failed`, `reason` holding `rate limited`; one style call, no check call | EX.4, MC-VA1 |
| VA3a·C8(a) | refused before any call | (i) no OpenAI key; (ii) today's spending at the day limit | `example_begin` → row `failed` with reason (i) `no_key`, (ii) `day_limit`; no `research_runs` row, no `research_calls` row | SR.3, AV, VA-D17 |
| VA3a·C8(b) | a shot without an example photo | `example_path` NULL | `example_begin` refuses `the shot has no example photo`; no row written | EX.4 |
| VA3a·C9(a) | free sources | a kept reference for Front, and drawings of pieces in sessions 3, 4, 5, 6 (newest 6) from shot 1, session 5's through the view Top (also on shot 1) | `example_sources("Tables", Some(Front), 1)` lists `reference`, then pieces of sessions 6, 5, 4 (with their SKUs); not 3; `example_sources("Tables", None, 1)` lists the same pieces and no `reference` | EX.2, VA-D9 |
| VA3a·C9(b) | use one, free | `example_use(Front, 1, piece of session 6)` | `ready`, `source: piece`, `drawing_sha` = that drawing's sha; no `research_runs` and no `research_calls` row; log `… source=piece state=ready calls=0` | EX.3, MC-VA1 ("Reuse … no call") |
| VA3a·C10(a) | nothing stays generating | `example_begin` (row `generating`), then the harness's `restart()` before `finish` | `example_get` → `failed`, reason `interrupted` | EX.5 |
| VA3a·C10(b) | one row per shot | ready on shot 1; `example_begin` + `finish` on shot 2 for the same view | `example_get(Front, 1)` still the first drawing; `(Front, 2)` the new one | EX.1 |
| VA3a·C10(c) | never by itself | a ready example; then change the template container's example photo, add a set, change a guide line, run a piece | the example row and its `drawing_sha` unchanged; no new `setup` run | EX.6, VA-D9 ("never remakes it by itself") |
| VA3a·C11(a) | its cost counts, its session is not listed | C7(a); then the spending summary | today's and the month's totals include the two calls' cost; `day_limit_reached` counts them; the costliest-sessions list has no entry for session 0 | SR.2, MC-VA1 ("Counted in AI spending") |

### Unit test commands
`cargo test -p psm-research --test engine -- va3a_ id2_ browse` · `cargo test -p psm-testkit --test suite -- illustrator::`

## Unit 3 — Reads on the example

**Unit id:** `VA3a·U3` · **Rows:** VA3a·C12–C16 · **Changes app files:** yes

### Goal
SN.1 (the outline), OE (lines on the example), RC (the rule choice, `rule_for`), SV (sample values; `example_render`),
all without a call.

### Files
New: `crates/research/tests/engine/va3a_setup_reads.rs` (shared with U1's C5). Edited: `crates/research/src/
illustrator/{setup.rs, api.rs, place.rs (if a helper is shared)}`, `crates/illustrate/src/lines.rs` (a public helper
for gap spans if `place` keeps them private).

### Core mechanisms
- `setup::rule_for` (RC.1–RC.6) — C14, input → output on synthetic silhouettes.
- `setup::sample_values` (SV.1) — C15.

### Ordered tasks
1. `example_outline` (SN.1).
2. `lines_on_example` (OE (1)–(4)).
3. `rule_for(view, draft)` (RC) using the engine's `place` for each candidate and `across_height_of`.
4. `sample_values(item_type)` (SV.1); `example_render(view, set, highlight)` (SV.2; the render cache as
   `reference_render`).
5. Tests (C12–C16).

### Criteria (5 criteria, 14 rows)
Boundary: the research harness; synthetic silhouettes are drawn by the test (an RGBA image with transparent
background), stored as a ready example through `example_use` of a kept reference made from them.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| VA3a·C12(a) | the outline | a 1024 × 800 example: an opaque rectangle x 100–923, y 200–599 | `example_outline` → width 512, height 400; rows 0–99 empty; rows 100–299 each `[[50, 461]]`; rows 300–399 empty | SN.1, MC-VA4 |
| VA3a·C13(a) | lines on the example | Front with Width (extent bottom), Leg gap (example, ends stored), Depth (legacy spots); example `source: style` | `[{Width, origin: rule, ends at the silhouette's bottom corners}, {Leg gap, origin: stored, its ends}, {Depth, origin: none, ends: null}]` in the guide's order | OE, VA-D19 |
| VA3a·C13(b) | a legacy line from the kept reference | the same with the example made by `example_use(reference)` whose geometry places Depth | Depth `origin: reference` with the reference geometry's ends | OE (3), KG |
| VA3a·C13(c) | no example yet | no ready example | every line `origin: none` | OE |
| VA3a·C14(a) | outer edges | table silhouette box `(100, 200, 923, 599)`; horizontal ends `(105, 203)`, `(920, 198)` (within T = 16.5 px), side `top`; the same ends reversed; then side `bottom` | `{"rule":"extent","side":"top",…, "ends": …}` both orders; side `bottom` → `{"rule":"extent","side":"bottom",…}` (the line's side kept) | RC.2 (a)–(b), VA-D12 |
| VA3a·C14(b) | a gap drawn across | the legs' inner edges at row 450 (ends `(150, 450)`, `(873, 450)`), placement `across` | `{"rule":"gap","at":<(599−450)/(599−200), clamped>,"pick":"outermost","placement":"across","across_height":<across_height_of>,…}` | RC.2 (c), RC.4 |
| VA3a·C14(c) | the second opening | a three-leg silhouette, ends at the inner edges of the right opening | `pick` `{"nth": 2}` | RC.2 (c) |
| VA3a·C14(d) | vertical and repeated | vertical ends on the left edge; then `kind: repeat` on a list field `extensions` | `{"rule":"extent","side":"left",…}`; `{"rule":"parts","part":"Extensions",…}` | RC.1, RC.3 |
| VA3a·C14(e) | otherwise by example | ends `(300, 300)`, `(500, 420)` (nothing matches); then the C14(a) ends with placement `across` | both `{"rule":"example",…, "ends": …}` | RC.5 |
| VA3a·C14(f) | deterministic | C14(b) twice | equal specs | RC.6 |
| VA3a·C15(a) | sample values | Tables sessions: S1 (older) width `126.8`, extensions `[47.5, 47.5]`; S2 (newer) width cleared, extensions `[50]`; a Chests session with width `80` | `sample_values("Tables")` → width `126.8`, extensions `[50]`; depth absent | SV.1, VA-D14 (card 3 = a) |
| VA3a·C16(a) | As published | Front with Width (extent) and Depth (no sample, example line with ends); `example_render(Front, null, None)` | a PNG path in the render cache; `setup::published_labels(Front, None)` (new, the labels the render composes) is `[("Width", "126.8 cm"), ("Depth", "Depth")]`; no `research_calls` row | SV.2, VA-D14 |
| VA3a·C16(b) | parts and sums | Extensions as parts (sample `[50]`) and a sum Width + Extensions | parts labels `50 cm` (one per entry); the sum `176.8 cm` | SV.2 |
| VA3a·C16(c) | a sum with a member without a sample | a sum Width + Depth | its label is the sum's name `Width + Depth` | SV.2 |

### Unit test commands
`cargo test -p psm-research --test engine -- va3a_` · `cargo test -p psm-illustrate --test engine va3a_`

## Unit 4 — Drafts, commands, reads, events; the guide

**Unit id:** `VA3a·U4` · **Rows:** VA3a·C17–C21 · **Changes app files:** yes

### Goal
DR: the drafts table and service; confirm writes the RC spec through the guide's own validation in one transaction;
`line_move`; cascades. The §4.6 VA3a commands, bindings, the window services classified in the read guard, `qk` keys
and reads, the bridge's invalidations.

### Files
New: `crates/testkit/tests/suite/illustrator/va3a_drafts.rs`, `apps/desktop/src-tauri/src/commands/view_setup.rs`,
`apps/desktop/src/services/viewSetup.ts`, `apps/desktop/src/lib/query/__tests__/va3a_bridge.test.ts`. Edited:
`crates/core/src/{domain/dimension_guide.rs (LineDraft, …), services/dimension_guide.rs, services/template_rules.rs
(rule_delete's cascade), ports/store.rs, events.rs (GuideDraftsChanged)}`, `crates/infra/src/sqlite/{ensure.rs,
guide.rs}`, `apps/desktop/src-tauri/src/{lib.rs, commands/mod.rs}`, `apps/desktop/src/services/bindings.ts`
(generated), `apps/desktop/src/lib/query/{keys.ts, reads.ts, readGuard.ts, bridge.ts}`; `docs/guide/{02_architecture.md,
03_rules_and_principles.md, 04_change_impact.md, 05_working.md}`.

### Core mechanisms
- `DimensionGuideService::draft_confirm` (DR.4: validation, the one transaction, Original vs set, revision) — C18.

### Ordered tasks
1. The drafts table (§4.4) and the store methods; `LineDraft` and friends (§4.3).
2. The service: `drafts`, `draft_add`, `draft_update`, `draft_remove`, `draft_confirm(id, spec)`, `line_move`; cascades
   (DR.8). The command layer computes the spec by `rule_for` (U3) and calls `draft_confirm` / `line_move`.
3. Commands (§4.6, VA3a rows), DTOs, `collect_commands!`, `id2_c29c` list; bindings regenerated.
4. `services/viewSetup.ts` (wrappers; `onGuideExampleChanged`, `onGuideDraftsChanged` as EVENT); `CLASSES`; `qk` keys
   and `reads.*`; `bridge.ts` invalidations (§4.6).
5. Guide; tests (C17–C21).

### Criteria (5 criteria, 14 rows)
Boundary: `TestApp` (core service on SQLite) for C17–C20; the desktop crate's test module for C21(a); vitest for
C21(b)–(c).
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| VA3a·C17(a) | a drawn line is a draft | `draft_add(Front, None, {a: (0.1, 0.9), b: (0.9, 0.9), kind: single, placement: outside, side: bottom})`; `drafts(Front, None)`; `get("Tables")` | one draft `state: unplaced`, no dimension; the guide's lines unchanged | DR.1, DR.2, VA-D10 |
| VA3a·C17(b) | refusals | `dimension_id` of a Chests dimension; `a.x` 1.1 | `NotFound`; `an end must lie on the drawing`; nothing written | DR.2 |
| VA3a·C17(c) | edits | `draft_update` moving `a` of a draft with `a_words`; then on a `proposed` draft change `placement` | `a_words` cleared; the `proposed` draft stays `proposed` with the new placement | DR.3, VA-D11 |
| VA3a·C18(a) | confirm writes the line | a draft with Width and the spec `{"rule":"extent","side":"bottom",…,"ends":…}` → `draft_confirm` | the guide has Width's line with exactly that spec; the draft is gone; `Confirmed.line_id` is the new line's id | DR.4 |
| VA3a·C18(b) | one transaction | Width already has a line on Front (the line write is refused `DimensionAlreadyInView`) | the error is returned; the draft still exists unchanged | DR.4 |
| VA3a·C18(c) | without a measurement | a draft with neither `dimension_id` nor `sum_of` | `pick a measurement first`; nothing written | DR.4 |
| VA3a·C18(d) | in a set, a sum, a revision | (i) a draft in set 7 → the set's line (Original unchanged); (ii) `sum_of [1, 3]` → a sum line (CR36's slot); (iii) a draft with `line_id` of Width's line → that line's spec replaced; (iv) a draft with `line_id` of Width's line and Depth as its measurement | (i) `set_get(7)` shows the line marked `added`, `get` does not; (ii) the line's `dimension_id` ≥ `SUM_SLOT_BASE` with `sum_of [1, 3]`; (iii) same id, new spec; (iv) no Width line on Front, a Depth line with the draft's spec (one transaction: a refused Depth write leaves Width's line) | DR.4, GS.3, LA3 |
| VA3a·C19(a) | ends moved on a confirmed line | `line_move(Front, None, Width, <spec with moved ends>)` | Width's line keeps its id; its spec is the new one | DR.5 |
| VA3a·C20(a) | cascades | drafts on Front (one with Depth, one with `sum_of [1, 2]`), an example row; then `dimension_remove(Depth)`; `dimension_remove(Height=2)`; `view_remove(Front)`; a set's draft then `rule_delete(set)` | after each: the draft naming it gone; after `view_remove` no draft and no example row for Front; after `rule_delete` no draft of the set | DR.8 |
| VA3a·C21(a) | commands exist and refuse without the engine | the app built without an illustrator | each §4.6 VA3a command answers `research_unavailable` (the `id2_c29c` list) | HD5, §4.6 |
| VA3a·C21(b) | the window's classes | `cr30_read_guard.test.ts` | green: every `viewSetup.ts` export is in exactly one class as §4.6 says | §3 Read guard, 11 rule 7 |
| VA3a·C21(c) | reads use keys | `viewExampleGet` and `viewDrafts` called through `reads.viewExample(3, 1)`, `reads.viewDrafts(3, null)` | the query keys are `qk.viewExample(3, 1)`, `qk.viewDrafts(3, null)` | §4.6, 11 rule 7 |
| VA3a·C21(d) | events refresh | the bridge receives `guide_example_changed {view_id: 3, container_id: 1}`, then `guide_drafts_changed {view_id: 3}` | `qk.viewExample(3, 1)` and every `qk.viewExampleSources(*, *, 1)` key invalidated; then `qk.viewDrafts(3, *)` and `qk.viewLines(3, *)` invalidated | §4.6 |
| VA3a·C21(e) | the command spawns the paid part | `view_example_make` with a fake illustrator whose `example_finish` blocks | the command returns `generating` before `finish` ends; `GuideExampleChanged` is emitted after `finish` | EX.5 |

### Unit test commands
`cargo test -p psm-testkit --test suite -- illustrator::va3a_` · `cargo test -p psm-desktop --lib` ·
`cd apps/desktop && npm run build && cd ../.. && cargo test -p psm-desktop export_bindings` ·
`cd apps/desktop && npx vitest run src/lib/query` · `npm run typecheck`

## Closing gate (once, after the last unit; master_plan_settings.md §8)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` ·
`cd apps/desktop && npm run typecheck` · `npm test`.

## Guide files (flow §7A)
- `docs/guide/02_architecture.md` §Dimension illustrator: a paragraph **View setup (VA3a)** — `illustrator/setup.rs`
  (example drawings EX, `setup` runs SR, outline, lines on the example, `rule_for`, sample values, `example_render`),
  the drafts (core service, `dimension_line_drafts`), `commands/view_setup.rs`, `services/viewSetup.ts`; §Events: the
  two events.
- `docs/guide/03_rules_and_principles.md` §Dimension illustrator rules: an example drawing is made only when the owner
  starts it (never by itself), is never retried by itself; Settings' AI calls are `setup` runs of session 0 (counted,
  not listed per session); drafts are never read by research or publish.
- `docs/guide/04_change_impact.md` §Persistence: **`dimension_view_examples`, `dimension_line_drafts`, the spec keys
  `ends` / `distance` / `number_side` / `example` ↔** the engine's `layout` and `place`, research's `line_spec`, OE,
  RC, the Views page; what breaks: an example remade by itself, a draft read as a line, an old spec rewritten; tests
  `cargo test -p psm-research --test engine -- va3a_` · `cargo test -p psm-testkit --test suite -- illustrator::va3a_`.
- `docs/guide/05_working.md` §Where the logs are: `view_setup.example …` (§4.7).

## Review mode
The reviewer runs, once: `cargo test -p psm-illustrate --test engine va3a_` ·
`cargo test -p psm-research --test engine -- va3a_ id2_ cr36_ browse cr1_spending` ·
`cargo test -p psm-testkit --test suite -- illustrator::` · `cargo test -p psm-desktop --lib` ·
`cd apps/desktop && npx vitest run src/lib/query`. The implementer's full-suite stamp stands. Only B1–B4 block. Also
check, by reading: no call path makes an example but `view_example_make` (EX.6: `grep -rn "example_begin" crates
apps/desktop/src-tauri`); the `setup` run is finished with session 0 and its costs carry stage and source (SR.2); a
piece's style and check calls are unchanged (diff of `run.rs`); `example` lines never enter the spots question; no
reader of the guide reads `dimension_line_drafts` (grep); no PSM crate in `crates/illustrate/Cargo.toml` (HD7).

## Manual try-out (the narrative is built from this)
Nothing new is on screen after this milestone (the old views editor still works). On the work Mac, with its real data:
1. Open Settings → Dimensions → a view in the old editor: its lines are as before; make a piece's drawing in a session:
   it is drawn as before (no change to new pieces).
2. Settings → AI spending: no new cost.
(The Views page that uses this backend is VA3b; its try-out makes the first example drawing, about 3¢.)

## Review log

### 2026-12-09 — implement r1 (codex gpt-6-sol U1–U3 and most of U4; claude opus finished U4 and closed)
**Built.** U1 (`78c6f70f`): `ends`, `distance`, `number_side` and `{"rule":"example"}` in the core spec (read, validated
with §4.9's texts, trimmed); the engine offsets a line by `distance` rows, moves its number by `NUMBER_GAP × font`, places
`Rule::Example` from the `SpotMap` keys `example:<id>:a|b` (human ends win), `across_height_of`; research's `line_spec`
hands the keys over and an example line on a piece waits for points (`Show where "<name>" goes`). U2 (`f68a985d`):
`EditSource::{Photo, File}` and the gateway's `{"file": …}` record (no outbound row); `RunTrigger::Setup`, `Stage::Setup`,
`Stage::Example`; `ensure_view_setup_tables`; `generating` → `failed`/`interrupted` at open; `example_get`,
`example_sources`, `example_use`, `example_begin`/`example_finish` (greyscale ≤ 1536, one style call, one check, no retry),
the `view_setup.example` log line. U3 (`0209cef8`): `example_outline`, `lines_on_example`, `rule_for`, `sample_values`,
`published_labels`, `example_render`. U4 (`12588264`): `LineDraft` and friends, the drafts store and service
(`drafts`, `draft_add`, `draft_update`, `draft_remove`, `draft_confirm`, `line_move`), the DR.8 cascades, the 13 `view_*`
commands and DTOs, bindings, `services/viewSetup.ts`, `qk.view*` keys, `reads.view*`, the read-guard classes, the bridge's
invalidations, the guide pages. Closing fixes in the close commit (below).

**Assumptions** (the smallest option; the U1–U3 session's own notes were not kept: its log was overwritten when the runner
switched implementers, so the ones below are those visible in the code):
- `IllustratorApi` keeps U3's `example_outline(view)` (the view's own shot) and gains `example_outline_for(view, shot)`,
  which `view_example_outline(view_id, container_id)` calls; `lines_on_example` reads the example of the view's own shot.
- `GuideExampleChanged` is emitted by the commands (EX.5: `view_example_make` once `example_finish` has ended, or at once
  when `begin` refused; `view_example_use` after the reuse), not by research, so it is heard once.
- `draft_confirm` validates in the service against the effective guide (measurement in it, `DimensionAlreadyInView`,
  the field's allowed rules, the Outside place taken → `LinePlaceTaken`, sum members ordered) and writes the line and
  deletes the draft in one SQLite transaction (`guide.rs::draft_commit`). It refuses a taken Outside place instead of
  moving the line to the next free row as `line_set` does for an Across → Outside change. A revision whose measurement
  changed deletes the old line with its set changes, as `replace` does.
- `view_line_move` recomputes the spec by `rule_for` from the moved ends and keeps the line's `row`, `sum_of`,
  `distance` and `number_side`.
- `draft_update` ignores a `state` other than `unplaced` (DR.3); in `DraftPatchDto` a present `null` clears
  `dimension_id` / `part`, an absent key keeps them.
- DTO fields are snake_case like the app's other DTOs (`ExampleSourceDto`, `NewDraftDto`, `DraftPatchDto` included).
- The bridge, on `guide_example_changed`, also invalidates `qk.viewOutline(view, shot)` and `qk.viewLines(view, *)` (both
  read the example) beside §4.6's keys.
- The rows of U2 (C6–C11) are tested on the research harness (`crates/research/tests/engine/va3a_example.rs`); no
  `crates/testkit/tests/suite/illustrator/va3a_examples.rs` was needed.

**Deviations.**
- `crates/testkit/tests/suite/cr32_query_plans.rs` (not declared): `dimension_view_examples` and `dimension_line_drafts`
  added to `SETTLED` (set up per type), and the `research_runs` `ALLOWED` entry's text follows U2's `'setup'` exclusion.
  The query-plan check failed only because of the declared new tables and U2's runs list. `example_sources`' pieces query
  now starts from `dimension_guide_views` (`CROSS JOIN illustrations` on `illustrations_view`) instead of scanning
  `illustrations`.
- Clippy fixes in files of U1–U3 (`research/illustrator/{place.rs, setup.rs}`, `infra/sqlite/guide.rs` a row type alias,
  `illustrate/tests/engine/va3a_lines.rs`) and U4 (`core/services/dimension_guide.rs`): collapsible `if`s and one range
  check, the same logic.
- Compiler-required by the new `Stage` variants: `research/src/rules/cost.rs`, `adapters/openai/schema.rs` (U2); the
  research runs lists skip `setup` runs (`research/src/store.rs`).
- Tests checked against their rows before handoff: C7(a) and C9(b) now also assert their `view_setup.example` log line,
  and C11(a) asserts that `day_limit_reached` counts the setup run (a day cap equal to its cost refuses the next
  `example_begin` with `day_limit`; one micro-dollar more does not). Re-run: `cargo test -p psm-research --test engine
  -- va3a_` (31 passed), clippy clean.
- Closing gate: `cargo test --workspace` ran as `cargo test --workspace --exclude psm-testkit`, then `cargo test -p
  psm-testkit`, one after the other: the session's command limit is 10 minutes per command. Together they run the same tests.

### 2026-12-09 — review r1 (opus) — CHANGES_REQUESTED
**Verified correct.** Perimeter `78c6f70f^..27615f70` = the handoff's 56 paths (declared additions and deviations
included; no undeclared path). Review mode, one command at a time, tree `560425d6` (code = `27615f70`), clean: illustrate
`va3a_` 7 passed; research `va3a_ id2_ cr36_ browse cr1_spending` 140 passed; testkit `illustrator::` 128 passed;
`psm-desktop --lib` 143 passed; vitest `src/lib/query` 25 passed. Reading checks: only `view_example_make` calls
`example_begin`/`example_finish` (EX.6); the `setup` run is inserted `finished`, session 0, item 0, costs through the
gateway with stage `style`/`check` and source `research` (`Source::of` wildcard), runs lists skip `setup`; a piece's
`run.rs` change is the `source: EditSource::Photo(photo)` line only; `spot_names` reads only `Spots` (C3(c)) and an
`example` line on a piece is `Unplaced(SpotNotFound)` with `Show where "<name>" goes` and no spots call (C5(a)); no reader
of the guide reads `dimension_line_drafts` (grep: only infra's draft SQL and the cascades); `crates/illustrate/Cargo.toml`
has no PSM crate. Core spec: `Raw` reads the three keys, `validate` texts = §4.9, `trimmed` drops distance 0 and rounds
ends to 4 decimals, old specs serialize byte-equal (C1). Engine: offset `base + step × (row + distance)`, label moved
`NUMBER_GAP × font` toward the side, `Rule::Example` from `example:<id>:a|b` with human ends first, `across_height_of`
the inverse of `drawn_layout`'s Across formula (underside/floor read the same way). SR.4 record `{"file": …}`, no
outbound row, adapter reads either source. EX: begin's order (photo, key, day limit, offline), generating → failed
`interrupted` at open, one style + one check (drawings `[photo, drawing on white]`, `images` empty), no retry; sources
order and one-per-session window; use copies bytes, no run. Drafts: one SQLite transaction for line + draft delete,
cascades on dimension/view/set removal. Commands: 13 registered, each `research_unavailable` without the engine;
`view_example_make` answers `generating` and emits after `finish`. Window: keys, reads, read-guard classes, bridge
invalidations; Rust event names/payloads match the listeners. Guide pages updated. H1–H8 hold. Assumptions: none
contradicts 08E (the `draft_confirm` "refuses a taken Outside place" one is part of F1).

**Findings (blocking, route production).**
- **F1 (B1) — a drawn line on a side that already has one cannot be confirmed.** `draft_confirm` keeps the RC spec's
  `row` 0 and refuses `LinePlaceTaken` when an Outside line holds that side's row 0. Probe (test file only, reverted
  byte-identical): Width confirmed on the bottom; then a sum draft Width + Height → `Err(LinePlaceTaken{side:"bottom",
  row:0})`, a Depth draft on the bottom → the same; `line_sum_add` on the same guide puts the sum at row 1. Authority:
  §5 DR.4 ("the same validation as `line_set` / `line_sum_add`"; `line_add`, `line_sum_add`, `set_line_sum_add` give a
  new line `next_free_row`), 08E VA-D10/VA-D12 (the line's state has a side and distance, no row), VA3b·C11(b). Fix: a
  new Outside line (no `line_id`) takes `next_free_row` of its side among the view's effective lines; a revision keeps
  its line's row (next free row on a side/placement change, as `line_set` does). C18's test gains a line already on the
  side (sum and single). Files: `crates/core/src/services/dimension_guide.rs`, `crates/testkit/tests/suite/illustrator/
  va3a_drafts.rs`.
- **F2 (B1) — As published numbers are not the piece's label code.** `setup.rs` `published` formats `format!("{} cm",
  f64)` and re-parses those strings to add sums: Width `30.7` + Extensions `[16.9]` → `47.599999999999994 cm` (a piece:
  `47.6 cm`; 10 537 of 56 862 two-value one-decimal sums have such a tail); `126.85` → `126.85 cm` (piece `126.9 cm`); a
  list value on a non-parts line draws one number per entry (piece: their sum, LC5(c)); units are a hardcoded list, not
  the field's `unit_lengths_dmm`. Authority: §5 SV.2 ("through the same label code as a piece (`cm_label`, …)"), 08E
  VA-D14. Fix: `place::label_for` (single), `cm_text` per entry (parts), `place::sum_value` + `cm_text` (sum; Missing →
  the sum's name), lengths from `place::unit_lengths`; the name when no sample. C16 gains a sum whose float total has a
  tail. Files: `crates/research/src/illustrator/setup.rs`, `crates/research/tests/engine/va3a_setup_reads.rs`.
- **F3 (B1) — a failed example's reason is a debug dump.** `example_finish` stores `Error::InvalidData(format!("the
  style call failed: {other:?}")).to_string()`: `invalid_data: the style call failed: <Debug of GatewayOutcome>`, shown
  after `The example drawing could not be made: ` (§4.9). Authority: §5 EX.4 ("`failed` with the gateway's text"). Fix:
  map the outcome as `run.rs` `refused` maps a piece's (NotDetermined → its text; RunFailed → its text without
  `style failed: `; HoldOffline → `offline`; cost stops → `cost limit`), and store an error's message without the
  `invalid_*: ` code. C7(d) asserts reason = `rate limited`. Files: `setup.rs`, `crates/research/tests/engine/
  va3a_example.rs`.
- **F4 (B2) — C7(b) cannot fail on the long-edge bound.** Its example photo is the 1024 × 1024 fixture, so the
  downscale branch never runs; a `finish` that sent the photo full-size passes. Authority: VA3a·C7(b), EX.4, flow §5 B2.
  Fix: derive the example photo at run time with a long edge > 1536 (e.g. the fixture scaled to 2048) and assert the
  sent image's long edge is 1536. Files: `crates/research/tests/engine/va3a_example.rs`.

**Notes** (12, `docs/implementation/backlog_settings/VA3a_views_backend.md`): `across_height_of` needs both drawn ends on
one pixel row (hand-drawn Across gaps fall back to 0.5); OE leaves legacy `parts` lines `none`; `rule_for`/`line_move`
use the Original's shot in a set; As published draws every line `Origin::Human` (legacy Across gaps at the measured
row; a parts line's numbers stacked at one place); `view_line_move` renames a parts line's part and drops
direction/flip; a refused Redraw replaces a ready drawing; drafts' `created_at` 0; C10(c)/C5(c)/C4(a) test gaps; C3(a)'s
row gives normalised SpotMap values; `rule_for` without a ready example answers `NotFound` not §4.9's text; command-side
logic in `view_line_move`.

### 2026-12-09 — fix 1 (claude opus) — IMPLEMENTED
**Resolved (review r1 F1–F4, route production).**
- **F1 (DR.4).** `DimensionGuideService::draft_confirm` now picks the row of an Outside line before the place guard: a
  new line (no `line_id`) takes `next_free_row` of its side among the view's effective lines (Original or set); a
  revision keeps its line's row when the line was Outside on the same side, else takes the next free row (the revised
  line itself excluded). The `LinePlaceTaken` guard stays. C18(a) gains Width on the bottom, then a drawn sum
  (Width + Height) → row 1 and a drawn Depth → row 2, each with exactly the confirmed spec; a revision of Depth with
  moved ends keeps row 2.
- **F2 (SV.2).** `setup.rs` `published` builds its labels on research's piece path: `place::label_for` for a single
  line, `place::cm_text` per entry for a parts line, `place::sum_value` + `cm_text` for a sum, lengths from
  `place::unit_lengths` of the guide's fields; the line's name when there is no number. C16(b) gains Width `30.7` +
  Extensions `["16.9"]`: the sum reads exactly `47.6 cm`, the part `16.9 cm`.
- **F3 (EX.4).** `example_finish` maps a style outcome without an image as `run.rs` `refused` does, without touching
  the run (`style_refusal`: NotDetermined → its text, RunFailed → its text without `style failed: `, HoldOffline →
  `offline`, SkipToDecide/EndAtCap → `cost limit`, another answer → `the answer could not be read`); `finish_state`
  stores an `InvalidData`/`InvalidValue` error's message without its code (`reason_text`). C7(d) asserts reason =
  `rate limited`.
- **F4 (C7(b)).** The test derives the example photo at run time (the fixture scaled to 2048 × 1536) and asserts the
  sent image is 1536 × 1152 and grey.

**Assumptions.** As published shows the line's name for an unknown unit too (a piece draws such a line without a
number; `published_labels` has a label for every drawn line, and SV.2 names the name as the fallback). F1's
revision test uses a single line: a sum revision gets a new slot in `guide.rs::draft_commit` (a new line id), which no
finding asks to change.

**Checks** (one at a time, clean tree but the five paths): `cargo test -p psm-testkit --test suite -- illustrator::va3a_`
9 passed · `cargo test -p psm-research --test engine -- va3a_` 31 passed · `cargo fmt --all -- --check` clean ·
`cargo clippy --workspace --all-targets -- -D warnings` clean · `cargo test --workspace --exclude psm-testkit` 1 666
passed · `cargo test -p psm-testkit` 2 313 passed · `npm run typecheck` clean. No UI file changed (no build, bindings or
vitest run needed).

### 2026-12-10 — re-review r2 (opus) — APPROVED_WITH_NOTES
**Perimeter.** `git show --stat 004bb321`: the six paths of the fix handoff (`core/services/dimension_guide.rs`,
`research/illustrator/setup.rs`, `research/tests/engine/{va3a_example,va3a_setup_reads}.rs`,
`testkit/…/illustrator/va3a_drafts.rs`, this plan). `004bb321..HEAD` changes only the fix handoff and the r2 prompt. Tree
`013929e4` (code = `004bb321`), `git status` clean.
**Checks** (one at a time): `cargo test -p psm-testkit --test suite -- illustrator::va3a_` 9 passed · `cargo test -p
psm-research --test engine -- va3a_` 31 passed · `cargo test -p psm-core` 292 passed · `cargo test -p psm-research` 311 +
571 + 1 passed · `cargo fmt --all -- --check` clean · `cargo clippy --workspace --all-targets -- -D warnings` clean ·
`npm run typecheck` clean. `draft_confirm` is reached only by `va3a_drafts.rs` and the `view_setup` command (grep), so no
wider suite; the fix's workspace stamp stands for the same code tree.
**Findings resolved.**
- **F1** resolved as corrected: an Outside line's row is set before the place guard — a new line takes `next_free_row` of
  its side among the view's effective lines; a revision keeps its row on the same side and Outside, else the next free
  row with itself excluded. Set-line ids start at `GUIDE_SET_ID_BASE` (infra `ensure.rs`), so the `Some(l.id) !=
  draft.line_id` exclusion cannot hit an Original line in a set. A sum revision replaces its line inside `draft_commit`'s
  transaction, so the kept row is not doubled. C18(a) asserts exact specs at rows 1 and 2 and the kept row 2.
- **F2** resolved as corrected: `published` uses `label_for` / `cm_text` per entry / `sum_value` + `cm_text` with
  `unit_lengths` of the guide's fields, the same calls as `drawn_lines`; values come from `values_now` (the piece's
  snapshot). C16(b) asserts exactly `47.6 cm` (fails on the old formatter) and `16.9 cm`.
- **F3** resolved as corrected: `style_refusal` is `run.rs` `refused` without `resume_running`; `reason_text` drops the
  `invalid_*: ` code. C7(d) asserts `reason == "rate limited"`.
- **F4** resolved as corrected: C7(b) sends a 2048 × 1536 run-time photo and asserts 1536 × 1152 and grey.
**Triage.** No blocking item remains; nothing to classify.
**Assumption (fix).** As published shows the line's name where a piece would draw the line without a number (unknown
unit): SV.2 names only the no-sample fallback; reported to the owner in the narrative, not a finding.
**Notes.** None new; r1's 12 stay in `docs/implementation/backlog_settings/VA3a_views_backend.md`.
