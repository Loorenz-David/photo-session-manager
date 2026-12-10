# Dimension illustrator — master plan (v1, 2026-12-07)

Short on purpose. It adds to `docs/implementation/master_plan.md` (roles, standing rules §3, environment §7) and
`docs/implementation/master_plan_research.md` (research registry §6, storage §6.4), and wins over both on a name listed
here. Process: `docs/process/flow.md` §10 (milestones of units) with the deltas of §3. Planner: Claude Opus 5.5
(`pipeline-planner`), from book `docs/intention/book/08D_dimension_illustrator.md` (RATIFIED 2026-12-06, changelog E8).
Branch `feature/illustrator`, worktree `~/Desktop/Developer/Photo-Session-Manager-illustrator`. Running log:
`docs/implementation/STATUS_illustrator.md` (the orchestrator's; this plan does not edit it).

## 1. Goal
Build book `08D`: a reusable engine crate `crates/illustrate` (cut-out, white clearing, line rules, line layer, WebP,
the provider-facing shapes, a CLI); the **Dimension guide** per item type and the **illustrations** in the app; the
illustrator assistant inside `crates/research` (trigger, runs through the research call gateway, style → clear → check
→ retry → spots → lines → WebP, corrections, redraws); the Dimensions strip and the Settings screens; publishing
approved drawings to the configured shop field. Semantics live in 08D and the chapters it amends (09A MC-24 / M30,
10G, 10I); §5 below is what 08D leaves to planning: the exact rules of the mechanisms that fail silently. **Where 08D
and this file differ, 08D wins and this file is amended** (charter fold-back rule; a phase plan is never patched into
divergence).

**Not in this track:** the tape's measuring panel (10I; 08D builds the guide, the reference drawings and the render it
will use), an MCP server over the engine, a non-Mac cut-out adapter, perspective correction, inches on the drawing,
hand-editing strokes (08D §13 deferred list).

## 2. Milestones (one runner phase each; order in `docs/implementation/phases_illustrator.txt`)
| Id | Builds | Units | Criteria | Rows | Implementer | Difficulty | depends_on | Useful on its own |
|---|---|---|---|---|---|---|---|---|
| `ID1_engine` | `crates/illustrate` (`psm-illustrate`): masks and white clearing, cut-out port + Apple Vision adapter + fake, gross-shape backstop, code drawing; line rules (extent, gap, spots; straight/aligned, flip, rows; precedence); centimetre labels (MC-DI1 arithmetic); line layer (SVG, resvg, embedded Inter, halo), composition, colour reduction, lossless WebP, highlight render; the style / check / spots shapes; the CLI | 3 | 14 | 52 | default | high | — | the owner can draw lines on any fixture drawing from Terminal (`psm-illustrate draw …`) |
| `ID2_guide_runs_strip` | guide and illustrations in core (tables by `ensure`, store, files, retention, delete, reference drawings); unit lengths from the Shopify adapter; the `illustrator` slot; image-edit, check and spots calls through `CallGateway` (record, cost, day cap, export); runs (trigger, MC-DI5, stages, fallbacks, resume); value-change redraw, out of date, corrections, every card action as an API; commands and `AppEvent`; a guide import in the dev tool; a simple Dimensions strip | 5 | 33 | 103 | default | high | ID1 | a guide imported once, the photographer's shot is drawn in the session with lines and numbers; Approve / Remove / Redraw |
| `ID3_screens` | Settings → Dimensions (guide, dimensions list, views incl. detail views, line editor on the example, reference drawings), Settings → Illustrator and the drawings field in Shopify settings (its status pill in ID4), the full strip with every state and action, the large view, Place points on the drawing, Send back popover, Keep as guide with the replace dialog | 5 | 28 | 86 | **fable** | normal | ID2 | everything 08D §5 and §7 shows, on screen |
| `ID4_publish` | Shopify capture of WebP files to a file-list field; schema mapping (M30 amended), health, the field's status pill; WebP upload; the confirmation line; uploading and writing approved drawings in view order (idempotent, resumable), missing key, details-only, changed after publish | 2 | 12 | 33 | default | high | ID3 | approved drawings appear on the product in the shop |

Totals computed from the plan files with `grep -cE '^\| ID<n>·C[0-9]+\([a-z]\)'` (rows) and the distinct
`ID<n>·C<k>` among them (criteria): **4 milestones, 15 units, 87 criteria, 274 rows**; every unit has at most 8
criteria. The plan files win over this table if they disagree. Each milestone needs the one before approved (its
`depends_on`; gate = the **Tracker** line of that plan file). Start each with `tools/pipeline/run_phase.sh phase <id>`.

**Corrections after first use (added 2026-12-07, book 08D §16, changelog E9; branch `feature/illustrator-corrections`
from `origin/main` 9f27a4a1):**
| Id | Builds | Units | Criteria | Rows | Implementer | Difficulty | depends_on | Useful on its own |
|---|---|---|---|---|---|---|---|---|
| `IC1_look_and_defects` | house palette snap (HL), catalogue dimension lines and stacking (LS), the new style text, `low` quality, saved settings migrated (MIG); starting lines by meaning, `line_add`, `line_set` updating a line, the shared side and row refused (SL); the large view closes on a photo choice and shows its buttons | 4 | 11 | 41 | default | normal | ID4 | a Redraw gives the owner's catalogue look; the line editor places and moves lines as asked |
| `IC2_guide_sets` | the guide's set differences (GS): storage, effective guide, set edits, cascades; the session's guide from the template's set in use; set shots as sources; redraws when the set changes; publishing in the effective order; Settings → Dimensions with a set switcher, marks and a shot picker by picture | 3 | 12 | 42 | default | high | IC1 | a Sideboards set with its own side shot and an extra dimension is drawn for wide sideboards |
| `IC3_simple_colours` | the simpler house palette (two fills, no metal grey) and style text v4 (HL.5); saved settings with an earlier shipped text follow it (MIG.6) | 1 | 2 | 9 | default | normal | IC2 | a Redraw gives cream handles shown by outline only and light greige upholstery |

| `IC4_piece_and_points` (E13, 2026-12-08) | the piece chosen by the framing (PC) or by the photographer's tap (TP), the cut-out's trace step; the drawings asked with the session, remembered, preloaded and logged (DS); Place points lists every line by name and moves the one picked (PP) | 3 | 12 | 45 | default | high | `CR26_batch_and_compare` (`master_plan_corrections.md`) | the wide shot draws the table, not the stool; a wrong piece is fixed with one tap; drawings appear with the photos |

Counted the same way with `IC<n>`: **4 milestones, 11 units, 37 criteria, 137 rows** (2026-12-08, with IC3 and IC4; it
read 2, 7, 23, 83 for IC1–IC2); every unit has at most 8 criteria. **IC4** is on branch `feature/corrections-e13` (from
`origin/main` df9b7e0d, main checkout), between the corrections track's `CR26_batch_and_compare` and `CR27_page_view`.

## 3. Process deltas (flow §10 applies; these add to it)
- **No mechanism-inventory session** (owner 2026-12-06, planning prompt). §5 stands in for it, as
  `master_plan_writer.md` §5 and `master_plan_live.md` §5 did: it deepens 08D's MC-DI1…MC-DI5 to contract grade and
  adds the contracts the planner found load-bearing (CL white clearing and silhouette, IMG images that leave the Mac,
  IS states and actions, KG keep as guide and retention, PB publish). Trace cells cite 08D's ledger `M-DI1`…`M-DI7`
  (book `14` rows 96–102), `HD1`…`HD7`, `MC-DI1`…`MC-DI5`, the §5 contracts, and 08D sections; `[rule]` only for UI
  rendering rows whose source is the design page.
- **Milestones of units** (flow §10): one implementer session per milestone works the units in order, a
  `CHECKPOINT (not approved):` commit after each unit; one review, one fix budget, one narrative per milestone. Reason
  for more than 8 criteria per milestone (charter: a recorded reason): the owner asked for four milestones for one
  unattended night; a phase cycle per unit costs more than the work. Each unit stays ≤ 8 criteria.
- **Sequential, never parallel** (owner 2026-12-06; supersedes 08D §15 "ID1 and ID2 may run in parallel"): ID2 uses
  ID1's crate, ID3 ID2's commands, ID4 ID3's Shop field.
- **Implementers:** default (Codex; the runner falls back to Claude Opus when Codex is out, flow log v1.7) for ID1, ID2,
  ID4; **`implementer: fable` on ID3 only** (owner 2026-12-06; supersedes flow log v1.3's "no Fable for implementation"
  for this milestone). Reviewer Opus.
- **Projection off for all four** (owner, planning prompt; flow §2 default). The externally owned shapes are grounded
  here instead: the style, check and spots request and answer shapes are the live-recorded ones in
  `crates/illustrate/fixtures/responses/` and the spike scripts (rule 17, evidence cited per row); Apple Vision is
  exercised for real by one adapter row on this Mac; Shopify's acceptance of **WebP** in staged uploads and `fileCreate`
  is **not** in the evidence, so `ID4·U1` captures it first (task 1) before any row relies on it.
- **Difficulty** `high` for ID1 (silent-failure mechanisms: line rules, clearing, MC-DI1), ID2 and ID4 (several crates
  wired; publish); ID3 normal.
- **Tests** (flow §4, §4A, §10). One behaviour test per row at its boundary. Unit tests only for the **Core mechanisms**
  each plan names (line rules, white clearing, MC-DI1 arithmetic, run-life rules, the drawing publish partition). Geometry
  rows assert against `crates/illustrate/fixtures/expected.json` within 1 % (MC-DI2); check rows replay
  `responses/checks.json`, including the tampered drawing; **no test calls OpenAI, Shopify or Capture One**. Apple Vision
  runs only in `ID1·C2(b)` (this Mac); every other test uses `FakeCutout`. ID1 changes no app file: its closing gate is
  the engine crate's tests, clippy and `cargo check --workspace`; the app suite is **not** run (flow §10). ID2–ID4 run the
  full gate once at the end.
- **Row ids** `ID<n>·C<k>(<row>)`, numbered once per milestone across its units; tests named after their row
  (`id2_c7a_<slug>`). Reviewer notes: `docs/implementation/backlog_illustrator/<milestone id>.md` (new folder).
- **Data:** no numbered migration on this branch; every table is created by an idempotent `ensure` step (§4.4), as
  `master_plan_live.md` §3 did, so a build of this branch may open the owner's real data and `main`'s migration numbers
  cannot collide at the join. Fixtures are recorded files, **never hand-edited**; derived test images (the tampered
  drawing, scaled masks) are made by the test at run time.
- **Guide** (flow §7A): each milestone updates `docs/guide/` for what it changes, named in its plan's **Guide files**.
- **Join:** after `ID4` is approved the orchestrator pushes `feature/illustrator` and opens the PR into `main`.
- **Corrections IC1–IC2 (2026-12-07, E9; planning prompt `prompts/reviewer/illustrator_plan_r2.md`).** Same process:
  milestones of units, Codex by default (Claude Opus if Codex runs out), projection off, one review, one fix budget,
  one narrative each; `difficulty: high` for IC2 only. Trace cells cite 08D §16 items 1–6, E9 and the new contracts
  HL, LS, SL, MIG, GS (§5). Engine rows on outlines and the palette use `crates/illustrate/fixtures/drawings_full/`
  (full colour); the 15 `drawings/` stay for geometry and line rows. Rows of ID1–ID4 that pin the old look, the old
  text, `medium` or the old line editor rules are **re-derived, never deleted** (list in the IC1 plan). Additive schema
  only (`ensure`), never a numbered migration; an item type without sets behaves exactly as before. Join: after IC2
  the orchestrator pushes the branch and opens the PR into `main`.
- **IC4 (2026-12-08, E13; planning prompt `prompts/reviewer/corrections_e13_plan_r1.md`).** Book 08D §17 items 1–3.
  Same process: three ordered units (≤ 8 criteria each), a `CHECKPOINT (not approved):` commit per unit, one review, one
  fix budget, one narrative; Codex by default (Claude Opus when Codex is out; no `fable`); projection off;
  `difficulty: high`. Trace cells cite 08D §17, E13 and the new contracts PC, TP, DS, PP (§5) and the E13 amendments of
  DI5.4, IS9, KG.3. The piece's rules are **Core mechanisms** (`psm_illustrate::choose`, `mechanisms::composition::
  source_box`: unit tests on the real functions with synthetic masks and values). Apple Vision runs in `IC4·C4(c)`–`(d)`
  only; a failure inside the Codex sandbox is environmental, not a block. Additive schema only (`illustration_taps` by
  `ensure`). A photo without a framing, a guide without views, an item type without sets behave as before, except the
  one change the book names (no framing: the whole photo is the frame, so the object nearest its centre, PC3). Rows
  `id1_c2a`, `id1_c2b` and the `id3` Place points rows are **re-derived, never deleted**. Projection is off because every
  row's observable is this repo's own shape (our masks, compositions, runs, unit outputs, commands and DTOs mocked as the
  workspace suites mock them); the one external shape, Vision's instance masks, is grounded by `id1_c2b` (a mask at the
  photo's size) and exercised for real on this Mac.

## 4. Names (registry; exact)

### 4.1 Engine crate `crates/illustrate` (package `psm-illustrate`, lib `psm_illustrate`, bin `psm-illustrate`) — ID1
No `psm-*` dependency (HD7). Dependencies, exactly these versions (in the local cargo cache, verified §8):
`objc2 = "0.6"`, `objc2-foundation = "0.3"` (features as the spike's `Cargo.toml`), `objc2-vision = "0.3.2"`,
`objc2-core-video = "0.3.2"` (the four under `[target.'cfg(target_os = "macos")'.dependencies]`), `image = { version =
"0.25", default-features = false, features = ["jpeg", "png", "webp"] }`, `imageproc = "0.27"`, `resvg = "0.50"` (brings
`usvg 0.50`, `tiny-skia 0.12`, `fontdb 0.24`), `serde`, `serde_json`, `thiserror` (workspace). Added to the workspace
`members` in the root `Cargo.toml`.
Modules (all new): `src/lib.rs`, `mask.rs` (`Mask {width, height, bits}`, `PxBox {x0, y0, x1, y1}` inclusive,
`Mask::bbox`, `Mask::resized`), `clear.rs` (`WHITE_MIN = 245`, `ENCLOSED_MIN_SHARE = 0.0001`, `clear_white(&RgbImage) ->
Cleared {drawing: RgbaImage, silhouette: Mask}`), `cutout.rs` (trait `Cutout: Send + Sync { fn cut(&self, photo: &Path)
-> Result<Mask, IllustrateError> }`, `FakeCutout::{new(Mask), failing(text)}`), `refine.rs` (the colour clean-up, from
the spike's `refine.rs`), `vision.rs` (`VisionCutout`, macOS only: Vision + `refine`), `backstop.rs` (`IOU_MIN = 0.5`,
`iou_by_box(drawing: &Mask, photo: &Mask) -> f64`), `code_drawing.rs` (`code_drawing(photo: &RgbImage, cutout: &Mask)
-> RgbImage`, on white), `lines.rs` (`Side {Top, Bottom, Left, Right}`, `Direction {Straight, Aligned}`, `Rule {Extent,
Gap {at: f64, pick: GapPick}, Spots {a: SpotRef, b: SpotRef}}`, `GapPick {Outermost, Widest, Nth(u32)}`, `SpotRef
{Named(String), Floor}`, `LineSpec {id: String, rule: Rule, side: Side, row: u32, direction: Direction, flip: bool}`,
`Origin {Rule, Model, Human}`, `Ends {a: (f64, f64), b: (f64, f64), origin: Origin}`, `Unplaced {NoEmptySpan,
SpotNotFound(String), NoOutline}`, `Placement {Placed(Ends), Unplaced(Unplaced)}`, `place(silhouette: &Mask, spec:
&LineSpec, model: &SpotMap, human: Option<NormEnds>) -> Placement`, `NormEnds {a: (f64, f64), b: (f64, f64)}` in 0..1
of the drawing; `layout(&Ends, &LineSpec, outline: PxBox) -> LineLayout` = the drawn line, extension lines,
label anchor and `label_deg`), `spots.rs` (`SPOT_TOLERANCE_SHARE = 0.02`, `SpotMap`, `spot_names(&[LineSpec]) -> Vec<String>`,
`accept(silhouette: &Mask, answers: &[SpotAnswer]) -> SpotMap`), `label.rs` (`cm_label(value: &str, unit_dmm: u32) ->
Option<String>`), `layer.rs` (`LineStyle` constants, `DrawnLine {spec, placement, label: Option<String>, highlight:
bool}`, `line_svg(width, height, margin, lines: &[DrawnLine], numbers: bool) -> String` (since CR40 it draws each line as pieces: an extension line is cut with a gap where it crosses another line, master plan v26 XG), `FONT_REGULAR`, `FONT_MEDIUM`
= `include_bytes!` of `assets/fonts/Inter-{Regular,Medium}.ttf`), `compose.rs` (`ComposeOptions {numbers: bool,
max_edge: u32 /*1600*/}`, `compose(drawing: &RgbaImage, lines: &[DrawnLine], opts) -> RgbaImage`), `encode.rs`
(`MAX_COLOURS = 16`, `reduce_colours(&RgbaImage, max) -> RgbaImage`, `webp_lossless(&RgbaImage) -> Vec<u8>`),
`ports.rs` (provider-facing shapes, no provider: `STYLE_INSTRUCTION` (= `tools/spikes/dimension_illustrator/prompt_v2.txt`,
trimmed), `style_prompt(instruction: &str, correction: Option<&str>) -> String` (instruction alone, or instruction +
"\n\nCorrections: " + note), `CHECK_INSTRUCTION` (= `compare.py`'s
`instr`), `check_schema() -> serde_json::Value`, `CheckAnswer {faithful, missing_parts, extra_parts,
shape_differences}`, `CheckAnswer::findings() -> Vec<String>`, `SPOTS_INSTRUCTION` (= `detail.py`'s `instr`),
`spots_schema()`, `SpotAnswer {name, found, x, y}`, `spots_input_text(names) -> String` ("Spots, answer in this order:
" + names joined by "; ")), `error.rs` (`IllustrateError`), `cli.rs` + `src/bin/psm-illustrate.rs`.
CLI: `psm-illustrate draw --drawing <png> --view <view.json> [--values <values.json>] [--human <points.json>] [--spots
<answers.json>] [--no-numbers] [--highlight <line id>] --out <webp> [--report <json>]` · `psm-illustrate cutout --photo
<jpg> --out <png>` (macOS) · `psm-illustrate clear --drawing <png> --out <png>`. `view.json` = `{"lines": [LineSpec…]}`
(serde shape §5 DI2.1); `values.json` = `{"<line id>": {"value": "120", "unit_dmm": 100}}`; report = `{"width",
"height", "bytes", "lines": [{"id", "placed", "a", "b", "origin", "label", "unplaced"}]}`. Exit 0 ok, 2 bad input
(message on stderr).
Tests (one program): `crates/illustrate/tests/engine/{main.rs, common.rs, id1_clearing.rs, id1_lines.rs,
id1_render.rs, id1_cli.rs}`; fixtures read from `env!("CARGO_MANIFEST_DIR")/fixtures`.
*Amended 2026-12-08 (E13, IC4):* the port becomes `Cutout::cut(&self, photo: &Path, hint: &CutHint) -> Result<Cut,
IllustrateError>`; `FakeCutout` gains `instances(Vec<Mask>)`; new `choose.rs`; `IllustrateError::NothingInFrame {seen}`
(§4.10, §5 PC1). The CLI's `cutout` passes `CutHint::default()`.

### 4.2 Core (`crates/core/`) — ID2 (ID4 where marked)
- New `src/domain/dimension_guide.rs`: `GuideDimension {id, item_type, position, attribute_key, label: Option<String>,
  hint: Option<String>, required: bool}` · `GuideView {id, item_type, position, name, container_id: Option<i64>,
  detail_of: Option<i64>}` · `GuideLine {id, view_id, dimension_id, position, spec: GuideLineSpec}` ·
  `GuideLineSpec` (serde-identical to `psm_illustrate::lines::LineSpec` without `id`; §5 DI2.1) with `LineRule`,
  `GapPick`, `SpotEnd`, `LineSide`, `LineDirection` · `ReferenceDrawing {view_id, drawing_sha, geometry: String /*JSON*/,
  kept_at}` · `DimensionGuide {item_type, dimensions, views, lines, references}`.
- New `src/domain/illustration.rs`: `IllustrationState {Drawing, NeedsPoints, NeedsCheck, ToCheck, OutOfDate, Failed,
  Removed}` (snake_case; `waiting` is derived, never stored) · `DrawingSource {Styled, Code}` · `CheckOutcome {Passed,
  Findings, NotRun, Backstop, NotChecked}` · `PointOrigin {Rule, Model, Human}` · `Illustration {id, session_id,
  item_id, view_id, drawing_id: Option<i64>, source_photo_id: Option<i64>, state, approved: bool, reason:
  Option<String>, geometry: String, human_points: String, values_snapshot: String, webp_sha: Option<String>,
  changed_at}` · `IllustrationDrawing {id, session_id, item_id, source_photo_id, run_id, drawing_sha, other_sha:
  Option<String>, source: DrawingSource, check: CheckOutcome, reason: Option<String>, findings: Vec<String>, iou:
  Option<f64>, created_at}`.
- New `src/mechanisms/illustrations.rs` (pure, unit-tested; **ID4**): `sendable(state, approved, needs_approval) ->
  bool`, `not_checked(state, approved, needs_approval) -> bool` (§5 PB1).
- New `src/services/dimension_guide.rs`: `DimensionGuideService` (every guide mutation of 08D §5.1, each its own write;
  validation; §5 IS6). `src/ports/store.rs`: the guide and illustration reads/writes (names delegated; one transaction
  per decision).
- `src/events.rs`: `AppEvent::IllustrationsChanged {session_id: i64}` (desktop event `illustrations_changed`).
- `src/error.rs`: `DimensionInUse` (`dimension_in_use`), `NotADimensionField` (`not_a_dimension_field`),
  `ViewSourceInvalid` (`view_source_invalid`), `DimensionAlreadyInView` (`dimension_already_in_view`),
  `IllustrationActionRefused` (`illustration_action_refused`), `CorrectionLimit` (`correction_limit`),
  `ReferenceExists` (`reference_exists`); codes added where the desktop maps codes (`commands/items.rs`).
- `src/domain/attribute.rs` (**ID4**): `AttributeGroup::Dimensions` (`"dimensions"`; not in the form's steps).

### 4.3 Research crate: the illustrator assistant (`crates/research/src/illustrator/`, beside `writer/`) — ID2
`mod.rs`, `config.rs` (`IllustratorSettings`, the `illustrator` slot; `from_slot`, `validate`; §4.5), `api.rs`
(`IllustratorApi`, implemented for `ResearchService` in `api_impl.rs`; handed by the wiring as
`AppHandles::illustrator`), `trigger.rs` (§5 DI5.2), `run.rs` (units and stages, §5 DI5.4), `place.rs` (lines, values,
labels, compose; §5 DI1, DI2), `files.rs` (`IllustrationFiles`: `<data>/illustrations/<sha[0..2]>/<sha>.webp`;
`GuideFiles`: `<data>/dimension_guide/<sha[0..2]>/<sha>.webp`), `images.rs` (`DrawingImage`, §5 IMG), `actions.rs`
(card actions, §5 IS), `guide_import.rs` (the dev tool's import, §5 IS7).
Elsewhere in the crate: `domain.rs` `RunTrigger::Illustrate` (`"illustrate"`), `Stage::{Style, Check, Spots}`
(`"style"`, `"check"`, `"spots"`, numbers 9, 10, 11; **not** in `Stage::ALL`; `Stage::parse` resolves them) ·
`ports.rs` trait `ImageEditProvider {fn id(&self) -> String; fn edit(&self, request: &ImageEditRequest) ->
Result<ImageEditReply, CallFailure>}`, `ImageEditRequest {unit_key, model, quality, prompt, photo: ResearchImage,
examples: Vec<String> /*sha of files in the research store*/}`, `ImageEditReply {png: Vec<u8>, usage, exchange}`,
`Providers.image: Option<Arc<dyn ImageEditProvider>>`, `ModelRequest.drawings: Vec<String>` (SHA-256 of JPEG files in
the research store; every existing construction passes `Vec::new()`) · `gateway.rs` `CallRequest::ImageEdit`,
`Answer::Image` · `adapters/openai/images.rs` (`OpenAiImages`, `IMAGES_EDITS_URL =
"https://api.openai.com/v1/images/edits"`) · `adapters/openai/schema.rs` `schema_for` answers `check_schema()` /
`spots_schema()` for `Stage::Check` / `Stage::Spots` · `images.rs` `ResearchImages::render_whole(photo_id, run_id,
long_edge)`, `ResearchImage::crop_of` (crate-private) · `rules/cost.rs` `next_call`: `Style | Check | Spots` like
`Decide | Write` · `rules/run_rules.rs` `may_start`/`start_order`: `Illustrate` as §5 DI5.3 · `fakes.rs`
`FakeImageEdit` · `service.rs` `ResearchDeps.{illustrator_settings, cutout}`.
Tests: `crates/research/tests/engine/{id2_calls.rs, id2_runs.rs, id2_after.rs}` (registered in `main.rs`); harness gains
`illustrator_settings`, `cutout`, `FakeImageEdit`.
*Amended 2026-12-08 (E13, IC4):* `run.rs`'s `cutout` unit takes its hint from the photo's composition and valid tap
(PC5, TP3); `IllustratorApi::tap_piece(id, x, y, note)` (TP2, IS9) in `actions.rs`; `IllustrationCard.piece_tap:
Option<(f64, f64)>`; `illustrations_list` logs `illustrator.listed` (DS4).

### 4.4 Storage (`crates/infra/src/sqlite/ensure.rs`, new fn `ensure_illustrator_tables`, called beside `ensure_live_columns`) — ID2 (ID4 where marked)
```
dimension_guide_dimensions (id INTEGER PRIMARY KEY, item_type TEXT NOT NULL, position INTEGER NOT NULL,
  attribute_key TEXT NOT NULL, label TEXT, hint TEXT, required INTEGER NOT NULL DEFAULT 1, UNIQUE(item_type, attribute_key))
dimension_guide_views (id INTEGER PRIMARY KEY, item_type TEXT NOT NULL, position INTEGER NOT NULL, name TEXT NOT NULL,
  container_id INTEGER, detail_of INTEGER)
dimension_guide_lines (id INTEGER PRIMARY KEY, view_id INTEGER NOT NULL, dimension_id INTEGER NOT NULL,
  position INTEGER NOT NULL, spec TEXT NOT NULL, UNIQUE(view_id, dimension_id))
dimension_guide_references (view_id INTEGER PRIMARY KEY, drawing_sha TEXT NOT NULL, geometry TEXT NOT NULL,
  kept_at INTEGER NOT NULL, from_illustration_id INTEGER)
illustration_drawings (id INTEGER PRIMARY KEY, session_id INTEGER NOT NULL, item_id INTEGER NOT NULL,
  source_photo_id INTEGER NOT NULL, run_id INTEGER, drawing_sha TEXT NOT NULL, other_sha TEXT, source TEXT NOT NULL,
  check_outcome TEXT NOT NULL, reason TEXT, findings TEXT NOT NULL DEFAULT '[]', iou REAL, created_at INTEGER NOT NULL)
illustrations (id INTEGER PRIMARY KEY, session_id INTEGER NOT NULL, item_id INTEGER NOT NULL, view_id INTEGER NOT NULL,
  drawing_id INTEGER, source_photo_id INTEGER, state TEXT NOT NULL, approved INTEGER NOT NULL DEFAULT 0, reason TEXT,
  geometry TEXT NOT NULL DEFAULT '{}', human_points TEXT NOT NULL DEFAULT '{}', values_snapshot TEXT NOT NULL DEFAULT '{}',
  webp_sha TEXT, changed_at INTEGER NOT NULL, UNIQUE(session_id, view_id))
illustration_links (illustration_id INTEGER NOT NULL, integration TEXT NOT NULL, item_id INTEGER NOT NULL,   -- ID4
  role TEXT NOT NULL /* attribute:<dimension_illustrations_key> */, webp_sha TEXT NOT NULL, external_id TEXT,
  upload_state TEXT NOT NULL, updated_at INTEGER NOT NULL, PRIMARY KEY(illustration_id, integration, webp_sha))
publish_items + frozen_illustrations TEXT                                                                    -- ID4
```
`p01_storage_identity`'s table list gains the new tables (the schema tripwire). Files: §4.3 `files.rs`.
*Amended 2026-12-08 (E13, IC4):* `ensure_illustrator_tables` also creates `illustration_taps (photo_id INTEGER PRIMARY
KEY, x REAL NOT NULL, y REAL NOT NULL, composition_rev INTEGER NOT NULL, tapped_at INTEGER NOT NULL)` (`IF NOT EXISTS`;
§5 TP1); `p01_storage_identity` lists it.

### 4.5 Settings
- `psm_infra::settings_file::Settings.illustrator: Option<serde_json::Value>` (opaque slot; ID2), patched field by field
  like `writer` in `crates/core/src/services/settings.rs` (allowlist) and nulled in the rebuild comparison of
  `crates/integrations/src/lib.rs` (a save never rebuilds the App). Shape `IllustratorSettings` with defaults:
  `auto: true` · `needs_approval: true` · `quiet_seconds: 1` · `style: {instruction: STYLE_INSTRUCTION, examples: []}`
  (≤ 3 SHA-256 names of owner-uploaded PNG/JPEG files stored in the research file store) · `models: {style: {model:
  "gpt-image-2", quality: "medium"}, check: {model: "gpt-6.1-terra", effort: "low"}, spots: {model: "gpt-6.1-terra",
  effort: "low"}}` · `prices: [{provider: "openai", model: "gpt-image-2", unit: "input_token", usd_per_million: "8.00"},
  {… unit: "output_token", usd_per_million: "30.00"}, {… fallback_call_usd: "0.10"}]` (research's `PriceRow` shape;
  evidence spike §S4-prep and §Live test: $8 / 1M input image tokens, $30 / 1M output; text input charged at the image
  rate, an upper bound) · `max_corrections: 5`. The check and spots models are priced by research's own table
  (`gpt-6.1-terra` is in `DEFAULT_MODEL_PRICES`).
  *Amended 2026-12-07 (E9, IC1):* `models.style.quality` default **`"low"`** (08D §16 item 3; evidence spike §Cheaper
  style call: about $0.020 against $0.075); `style.instruction` default = the new `STYLE_INSTRUCTION` (HL.4); the slot
  gains `defaults_version` (absent = written before E9; §5 MIG).
- `psm_infra::settings_file::IntegrationSettings.dimension_illustrations_key: String` (serde default `""` = none; ID2
  stores it and the Settings DTO round-trips it; ID4 maps and publishes it). Refused when equal to
  `condition_photos_key` (`invalid_value`).

### 4.6 Commands, events, frontend — ID2 (UI in ID3 / ID4)
New `apps/desktop/src-tauri/src/commands/dimension_guide.rs`: `dimension_guide_get(item_type)`,
`dimension_guide_fields()`, `dimension_guide_dimension_add(item_type, attribute_key)`,
`dimension_guide_dimension_update(id, label, hint, required)`, `dimension_guide_dimension_usage(id)`,
`dimension_guide_dimension_remove(id)`, `dimension_guide_dimensions_reorder(item_type, ids)`,
`dimension_guide_view_add(item_type, name, container_id, detail_of)`, `dimension_guide_view_update(id, name,
container_id)`, `dimension_guide_view_remove(id)`, `dimension_guide_views_reorder(item_type, ids)`,
`dimension_guide_line_set(view_id, dimension_id, spec)`, `dimension_guide_line_remove(id)`,
`dimension_guide_reference_remove(view_id)`. New `commands/illustrations.rs`: `illustrations_list(session_id) ->
IllustrationsViewDto`, `illustration_approve(id)`, `illustration_unapprove(id)`, `illustration_remove(id)`,
`illustration_draw(session_id, view_id)`, `illustration_redraw(id)`, `illustration_cancel(id)`,
`illustration_use_other(id)`, `illustration_points_set(id, line_id, a, b)`, `illustration_points_reset(id, line_id)`,
`illustration_send_back(id, note)`, `illustration_keep_as_guide(id, replace) -> KeepResultDto`,
`illustration_render(id, highlight, numbers) -> String /*path*/`, `illustrator_settings_get()`,
`illustrator_settings_save(value)`; ID4 adds `dimension_drawings_field_status()`. Each answers `research_unavailable` when the engine could not be built (HA4/HD5:
the rest of the app works). Registered in `specta_builder()`; bindings regenerated. Frontend wrappers (new):
`apps/desktop/src/services/{illustrations.ts, dimensionGuide.ts}`; listener `onIllustrationsChanged` in
`services/events.ts`. The asset protocol scope in `apps/desktop/src-tauri/src/lib.rs` gains `illustrations/`,
`dimension_guide/` (the webview shows the WebP files).
*Amended 2026-12-07 (E9):* IC1 adds `dimension_guide_line_add(view_id, dimension_id)` (SL.3). IC2 adds
`dimension_guide_set_get(item_type, set_id)`, `dimension_guide_set_leave_out(set_id, entity, id)`,
`dimension_guide_set_restore(set_id, entity, id)`, `dimension_guide_set_dimension_add(set_id, attribute_key)`,
`dimension_guide_set_view_add(set_id, name, container_id, detail_of)`, `dimension_guide_set_view_update(set_id, view_id,
name, container_id)`, `dimension_guide_set_line_add(set_id, view_id, dimension_id)`, `dimension_guide_set_line_set(set_id,
view_id, dimension_id, spec)` (each returns the set's marked guide, `GuideSetViewDto`; `entity` = `"dimension"` |
`"view"` | `"line"`) and `dimension_guide_shots(item_type) -> Vec<ShotGroupDto>` (`{set_id: Option<i64>, name,
shots: [{container_id, shoot_no, name, example_path}]}`, Original first, then the sets in priority order; a set's
group = its effective shots with its own photo where it replaced one, 10G §15). Frontend wrappers in
`services/dimensionGuide.ts` (`dimensionGuideLineAdd`, `dimensionGuideSet*`, `dimensionGuideShots`).
UI files: ID2 `apps/desktop/src/features/workspace/{DimensionsStrip.tsx, useIllustrations.ts}`; ID3
`features/settings/{DimensionsSection.tsx, DimensionLineEditor.tsx, IllustratorSection.tsx}`,
`features/workspace/{DimensionCard.tsx, DimensionStage.tsx, PlacePoints.tsx, SendBackPopover.tsx,
KeepAsGuideDialog.tsx}`; ID4 `features/publish/PublishPopover.tsx` line, `features/settings/` Shop field status.
*Amended 2026-12-08 (E13, IC4):* command `illustration_tap_piece(id, x: f64, y: f64, note: Option<String>) ->
()` (answers `research_unavailable` without the engine, HD5); `IllustrationCardDto.piece_tap: Option<PointDto>`
(`{x, y}`); TS `illustrationTapPiece(id, x, y, note)` (`services/illustrations.ts`). New UI module
`features/workspace/illustrationsCache.ts` (§5 DS).

### 4.7 Dev tool — ID2
`crates/research-tool` command `guide-set --data-dir <dir> --item-type <type> --file <guide.json>` (and `guide-show`):
writes the whole guide of one item type through `DimensionGuideService` (§5 IS7). Guide file shape: `{"dimensions":
[{"key", "label"?, "hint"?, "required"?}], "views": [{"name", "shot": <shoot_no>, "detail_of"?: <view name>, "lines":
[{"dimension": <key>, …GuideLineSpec}]}]}`.

### 4.8 Log lines (never a key)
`illustrator.queued session= item= photo= kind=draw|correct|place` · `illustrator.started run=` ·
`illustrator.stage run= stage=cutout|style|clear|backstop|check|spots|place|draw outcome=` ·
`illustrator.delivered session= drawing= source=styled|code check= views=` · `illustrator.redrawn illustration=
reason=values|points|other_attempt calls=0` · `illustrator.out_of_date session= view= photo=`.
*Amended 2026-12-07 (E9, IC2):* `illustrator.redrawn … reason=lines calls=0` (GS.7).
*Amended 2026-12-08 (E13, IC4):* `illustrator.listed session=<id> cards=<n> ms=<integer>` (target `psm::illustrator`,
info, once per `illustrations_list` call; DS4); `illustrator.stage … stage=cutout outcome=` unchanged (its outcome names
`by` in the step summary, PC6). Documented in `docs/guide/05_working.md` §Where the logs are.

### 4.9 Corrections after first use (added 2026-12-07, book 08D §16, changelog E9) — IC1, IC2
**Engine (IC1).** New `crates/illustrate/src/palette.rs`: `OUTLINE = [59, 52, 48]` (`#3B3430`), `WOOD = [239, 232,
222]` (`#EFE8DE`), `FABRIC = [205, 195, 182]` (`#CDC3B6`), `METAL = [158, 150, 141]` (`#9E968D`), `WHITE = [255, 255,
255]`, `HOUSE_PALETTE: [[u8; 3]; 8]` = [OUTLINE, WOOD, FABRIC, METAL, WHITE, OUTLINE/WOOD (149, 142, 135),
OUTLINE/FABRIC (132, 123, 115), OUTLINE/METAL (108, 101, 94)], `snap_house(&RgbaImage) -> RgbaImage`. `layer.rs`:
`LineStyle::{LINE = "#C8C1B9", TICK = "#3B3430", TEXT = "#5C5550", HALO = "#FFFFFF", HIGHLIGHT = "#B26B39"}` (`INK`
goes; `TICK` takes its place in `encode::reduce_colours`'s forced colours), `Metrics {font, base, step, tick,
line_width}` with `Metrics::for_drawing(width, height)`, `canvas_margin(width, height, lines: &[DrawnLine]) -> u32`,
`stacked_rows(lines: &[DrawnLine]) -> Vec<u32>`; `lines::layout(ends, spec, outline, metrics: &Metrics)`. `ports.rs`:
`STYLE_INSTRUCTION` (HL.4), `LEGACY_STYLE_INSTRUCTION` (= `prompt_v2.txt`, trimmed; the pre-E9 shipped text). Tests:
`crates/illustrate/tests/engine/ic1_look.rs`.
**Settings (IC1).** `crates/research/src/illustrator/config.rs`: `DEFAULTS_VERSION: u32 = 2`, `migrate_patch(stored:
Option<&Json>, patch: &Json) -> Json` (MIG.4), called by `SettingsSetContext::prepare` (`crates/integrations/src/lib.rs`)
for an `illustrator` patch.
**Core (IC1).** New `crates/core/src/mechanisms/dimension_guide.rs`: `HEIGHT_WORDS = ["height", "höjd", "höhe",
"hauteur", "altura"]`, `is_height(key: &str, label: Option<&str>) -> bool`, `starting_lines(dimensions:
&[(i64, bool /*is height*/)]) -> Vec<(i64, LineSide)>`, `next_free_row(lines: &[GuideLineSpec], side: LineSide) ->
u32`. `DimensionGuideService::line_add(view_id, dimension_id)`. `Error::LinePlaceTaken {side: String, row: u32,
line_id: i64}` (code `line_place_taken`, data `side`, `row`, `line_id`). Tests: `crates/testkit/tests/suite/illustrator/
{ic1_guide.rs, ic1_settings.rs}`, `crates/research/tests/engine/ic1_style.rs`, frontend `features/settings/__tests__/
ic1_line_editor.test.tsx`, `features/workspace/__tests__/ic1_large_view.test.tsx`.
**Core (IC2).** `crates/core/src/domain/dimension_guide.rs` gains `GuideMark {Original, Changed, Added, LeftOut}`
(snake_case), `GuideSetChange {set_id, entity: GuideEntity, target_id, left_out: bool, container_id: Option<i64>,
spec: Option<GuideLineSpec>}`, `GuideSetDiff {set_id, changes, dimensions: Vec<GuideDimension>, views: Vec<GuideView>,
lines: Vec<GuideLine>}` (the added rows), `GuideSetView {set_id, set_name, guide: DimensionGuide /*effective*/,
marks: Vec<(GuideEntity, i64, GuideMark)> /*incl. left-out Original entries*/, left_out: DimensionGuide /*the
left-out Original entries*/}`. `mechanisms::dimension_guide`: `GUIDE_SET_ID_BASE: i64 = 1 << 40`, `effective(original:
&DimensionGuide, diff: Option<&GuideSetDiff>) -> DimensionGuide`, `marked(original, diff) -> GuideSetView`.
`DimensionGuideService::{for_session(session_id), set_get(item_type, set_id), set_leave_out(set_id, entity, id),
set_restore(set_id, entity, id), set_dimension_add(set_id, attribute_key), set_view_add(set_id, name, container_id,
detail_of), set_view_update(set_id, view_id, name, container_id), set_line_add(set_id, view_id, dimension_id),
set_line_set(set_id, view_id, dimension_id, spec)}`. `domain/template.rs` `TemplateView.rule_id: Option<i64>`.
**Storage (IC2).** `crates/infra/src/sqlite/ensure.rs` new fn `ensure_guide_set_tables`, called beside
`ensure_illustrator_tables`:
```
dimension_guide_set_changes (set_id INTEGER NOT NULL, entity TEXT NOT NULL /* dimension|view|line */,
  target_id INTEGER NOT NULL, left_out INTEGER NOT NULL DEFAULT 0, container_id INTEGER, spec TEXT,
  PRIMARY KEY (set_id, entity, target_id))
dimension_guide_set_dimensions (id INTEGER PRIMARY KEY AUTOINCREMENT, set_id INTEGER NOT NULL, position INTEGER NOT NULL,
  attribute_key TEXT NOT NULL, label TEXT, hint TEXT, required INTEGER NOT NULL DEFAULT 1, UNIQUE(set_id, attribute_key))
dimension_guide_set_views (id INTEGER PRIMARY KEY AUTOINCREMENT, set_id INTEGER NOT NULL, position INTEGER NOT NULL,
  name TEXT NOT NULL, container_id INTEGER, detail_of INTEGER)
dimension_guide_set_lines (id INTEGER PRIMARY KEY AUTOINCREMENT, set_id INTEGER NOT NULL, view_id INTEGER NOT NULL,
  dimension_id INTEGER NOT NULL, position INTEGER NOT NULL, spec TEXT NOT NULL, UNIQUE(set_id, view_id, dimension_id))
illustrations + lines_snapshot TEXT NOT NULL DEFAULT ''          -- ALTER TABLE … ADD COLUMN when missing
```
`set_id` = `template_rules.id`. The three `AUTOINCREMENT` tables' `sqlite_sequence` rows are seeded once at
`GUIDE_SET_ID_BASE − 1` (as `ensure_template_rule_tables` seeds `template_rule_shots`), so an added row's id is never an
Original row's id. `p01_storage_identity` lists the four tables. Tests: `crates/testkit/tests/suite/illustrator/
ic2_sets.rs`, frontend `features/settings/__tests__/ic2_guide_sets.test.tsx`; UI `features/settings/{GuideSetBar.tsx,
ShotPicker.tsx}`.

### 4.10 The piece, the session's drawings, Place points (added 2026-12-08, book 08D §17, changelog E13) — IC4
**Engine (IC4·U1).** New `crates/illustrate/src/choose.rs`: `TIE_SHARE: f64 = 0.05`, `NormBox {x0, y0, x1, y1}` (0..1 of
the photo, `x0 ≤ x1`, `y0 ≤ y1`), `CutHint {frame: Option<NormBox>, tap: Option<(f64, f64)>}` (`Default` = neither),
`ChosenBy {Framing, Photo, Tap}` (snake_case `framing`, `photo`, `tap`), `Choice {index: usize, by: ChosenBy, seen:
u32}`, `choose(instances: &[Mask], hint: &CutHint) -> Option<Choice>`. `cutout.rs`: `Cut {mask: Mask, by: ChosenBy,
seen: u32}`, the trait of §4.1 (amended), `FakeCutout::{new(Mask), instances(Vec<Mask>), failing(text)}`. `error.rs`:
`IllustrateError::NothingInFrame {seen: u32}` (text "no object inside the framing (<seen> seen)"). Tests:
`crates/illustrate/tests/engine/ic4_piece.rs`; `choose`'s unit tests inline.
**Core (IC4·U1).** `crates/core/src/mechanisms/composition.rs`: `source_box(values: &CompositionValues, frame: Frame) ->
Rect` (the framing rect in fractions of the unturned photo `frame`; §5 PC4).
**Research (IC4·U2).** `PIECE_RULE: u32 = 1` (the cut-out unit's rule version, PC5); `IllustratorApi::tap_piece(id: i64,
x: f64, y: f64, note: Option<String>) -> Result<()>`; `IllustrationCard.piece_tap: Option<(f64, f64)>`. Store functions
for taps (names delegated). Tests: `crates/testkit/tests/suite/illustrator/ic4_piece.rs`.
**Frontend (IC4·U3).** `apps/desktop/src/features/workspace/illustrationsCache.ts` (`illustrationsFor(sessionId)`,
`rememberIllustrations`, `preloadIllustrations`; internal shape delegated, DS2's numbers fixed); Place points' line list
in `PlacePoints.tsx` (`data-testid` `place-line`, `place-line-other`); the tap in `DimensionStage.tsx` and
`SendBackPopover.tsx`. Tests: `features/workspace/__tests__/{ic4_drawings_with_session, ic4_place_points,
ic4_tap_piece}.test.tsx`.
**Texts (exact).** Trace step summaries: "Cut out the piece: kept the object inside the framing (<n> seen)", "Cut out the
piece: kept the object nearest the photo's centre (<n> seen)", "Cut out the piece: kept the object you tapped (<n>
seen)", "Cut out the piece: no object inside the framing (<n> seen)". Large view (Photo): "Tap the piece", "Redraw from
this piece", the marker's `aria-label` "The piece you tapped". Send back: "Tap the piece on the photo". Place points: a
line's button "<name>", or "<name> · not placed". The day's limit: `CORRECTION_LIMIT` "No corrections left today for
this drawing." (unchanged).

## 5. Contracts (stand in for the mechanism inventory; plans implement them verbatim)

### CL — White clearing and the silhouette (08D §6.3 stage 2; input of MC-DI2, MC-DI3 backstop, MC-DI4)
**Evidence that shaped it (planner probe 2026-12-07, script logic in the handoff).** The recorded drawings' house fill
is near white: the palette of `sideboard_front.png` holds (248,247,245) for 396 200 px, `dchairA_main` (249,248,247),
`table_main` (253,252,253); only `chest_front` (243,241,238) stays below 245. Clearing every enclosed region with min
channel ≥ 245 (08D §6.3 as written) also clears the fill inside legs and bodies (enclosed share 0.82–0.92 on five
drawings), and the `gap` rule on that alpha then misses `expected.json` on **14 of 15** drawings (legs become two
strokes, so "the first solid part" is a stroke). No threshold separates fill from background on these fixtures (245,
250, 253, 254 all fail; 253+ also breaks extents), and merging narrow spans fails on drawings with front and rear legs
(5 of 15 at every width from 2 % to 15 %). The **silhouette** — every pixel not connected to the frame edge through
pure white — reproduces `expected.json` on **15 of 15** (extent and gap within 1 %; 08D's own reference was computed this
way, `expected.json` `_note`). Hence:
1. **Pure white** = min(R, G, B) ≥ `WHITE_MIN` (245). Regions are 4-connected.
2. **Delivered alpha** (`Cleared.drawing`): a pure-white region that touches the frame edge → alpha 0; an enclosed
   pure-white region of at least `ENCLOSED_MIN_SHARE` of the image area (150 px at 1254², the spike's `detail.py`
   threshold) → alpha 0; every other pixel keeps its colour at alpha 255. (08D §6.3 as written.)
3. **Silhouette** (`Cleared.silhouette`) = every pixel **not** in a frame-edge-connected pure-white region (enclosed
   regions are inside it). The silhouette — never the delivered alpha — is the input of the line rules (DI2), the
   gross-shape backstop (DI3.3), the spots tolerance (DI4) and the outline box. MC-DI2's "alpha outline, threshold 50 %"
   reads as this silhouette (fold-back proposal for 08D, handoff F1).
4. Consequence, accepted: a see-through space between legs that is enclosed (a stretcher below the gap row) counts as
   solid for `gap`; that row then has no empty span → the line is unplaced → `needs points` (the photographer places
   it). On the fixtures this never happens at 10 %.
5. The code drawing (DI3.5) is cleared by the same function; its fill is never pure white (`code_drawing` fills with
   `#F1EEE9`, min channel 233).

### IMG — Images that leave the Mac (HD4, MC-A5, MC-A9; 08D §6.2)
1. **Photo input** = `ResearchImages::render_whole(photo_id, run_id, 2048)`: the source photo's adjusted preview of its
   current generation, **whole frame** (Normal, no turns, no flip, no straighten, rect 0,0,1,1), metadata removed, through
   `Imaging::render_research`; refused exactly as `render` refuses (not eligible: other session, other item, `deleted`;
   no adjusted preview → `NoSource`). The composition is never applied (recomposing does not redraw, 08D §6.2).
2. **Style input** = `ResearchImage::crop_of(whole, box)`: the whole-frame copy cropped (by the engine, `image` crate)
   to the cut-out's box plus 8 % of its larger side on each side (clamped to the frame), long edge ≤ 1536, JPEG q 92
   (spike `style.sh`). Crate-private: a crop can only be made **from** a research copy, so its `photo_id` and the
   gateway's eligibility re-check carry over. No cut-out → the whole frame.
3. **Check input** = the whole-frame copy at 1024 (`render_whole(…, 1024)`) as `ModelRequest.images[0]` and the drawing
   on white (the cleared drawing composited on `#FFFFFF`, long edge 1024, JPEG q 88, `compare.py`) as
   `ModelRequest.drawings[0]`. **Spots input** = the drawing on white only (`drawings[0]`), `images` empty.
4. `DrawingImage` / `drawings`: files written by the illustrator into the research file store (`ResearchFiles::put`);
   the request record shows `{"drawing_sha256": …}`; no outbound row (they are not photos). Style examples (owner
   uploads) go the same way as `ImageEditRequest.examples`.
5. The gateway is the only door (HD4): call record before send, outbound row per photo, cost after, redaction. The
   image-edit `Exchange.response` replaces each `data[].b64_json` with `{"image_sha256": <sha of the PNG>}` (the recorded
   fixtures' shape: `"b64_json": "<stripped>"`), so no image body enters `research_calls`.

### DI1 — Length in centimetres (MC-DI1, HD1, 08D §5.4)
1. **Declaration.** The Shopify adapter writes into every **`dimension`** definition's `validations` (not `volume`, not
   `weight`) `unit_lengths_dmm: {"MILLIMETERS": 10, "CENTIMETERS": 100, "METERS": 10000, "INCHES": 254, "FEET": 3048,
   "YARDS": 9144}` (keys = the adapter's own unit codes, `type_map::DIMENSION_UNITS`; values = MC-DI1's table), beside
   `units` and `unit_names` (`adapter.rs::core_definition`). Core reads it as an opaque map (H7).
2. **Eligible fields** (08D §5.1, owner card 2 = a): definitions of core type `Dimension` whose `validations` carry
   `unit_lengths_dmm`. Definitions stored before ID2 gain it at the next schema refresh (`health.rs` runs
   `refresh_schema`).
3. **Value.** The field's value = the item's stored attribute row for the key unless its `ai_status` is `cleared`
   (`domain/attribute.rs` `Value` doc), canonical MC-9 `{"value": decimal string, "unit": code}`. No row, a cleared row,
   an invalid row → **no value → the line is not drawn**; the other lines are (08D §5.4).
4. **Arithmetic** (`psm_illustrate::label::cm_label`): `cm = value × unit_dmm ÷ 100` in exact decimal (integer scaled
   arithmetic, never `f64`); rounded half away from zero to one decimal; written without thousands separator, at most
   one decimal, trailing `.0` dropped, then `" cm"`. Not a decimal string, or `unit_dmm` 0 → `None`.
5. **Unknown unit** (the value's unit has no entry in `unit_lengths_dmm`): the line is drawn **without** a number and
   the illustration's reason carries "unknown unit" (card text). Text fields are never read.
6. **Render time.** The numbers of a WebP are those of the `values_snapshot` it was composed from; the snapshot is
   re-read and compared on every value event (DI5.7).

### DI2 — Line placement (MC-DI2, HD3, 08D §5.3)
1. **Spec shape** (JSON, shared by `GuideLineSpec` and `LineSpec`): `{"rule": "extent"}` · `{"rule": "gap", "at":
   0.10, "pick": "outermost" | "widest" | {"nth": n}}` · `{"rule": "spots", "a": {"spot": "<name>"} | "floor", "b": …}`;
   plus `"side": "top"|"bottom"|"left"|"right"`, `"row": 0…`, `"direction": "straight"|"aligned"`, `"flip": false`.
   `aligned` is valid only for `spots` with two named ends; `at` in (0, 1); `nth` ≥ 1; at most one `floor` end.
2. **Coordinates.** Drawing pixels of the cleared drawing, origin top-left, y down. Outline box `(x0, y0, x1, y1)` =
   the silhouette's bounding box (inclusive). No silhouette pixel → every line `Unplaced(NoOutline)`.
3. **extent.** bottom → `a = (x0, y1)`, `b = (x1, y1)`; top → `(x0, y0)`, `(x1, y0)`; left → `(x0, y0)`, `(x0, y1)`;
   right → `(x1, y0)`, `(x1, y1)`. Tolerance against `expected.json`: 1 % of the outline's size along the axis.
4. **gap.** Row `y = y1 − round(at × (y1 − y0))`. Parts = maximal runs of silhouette pixels on that row; spans = the
   empty runs between consecutive parts. `outermost` → the span from the first empty pixel after the first part to the
   last empty pixel before the last part; `widest` → the widest single span (leftmost on a tie); `nth(n)` → the n-th span
   from the left. Fewer than two parts, or no n-th span → `Unplaced(NoEmptySpan)`. Ends `a = (first empty x, y)`, `b =
   (last empty x, y)`. The line is drawn on its side like any line (extension lines from the ends).
5. **spots.** Each named end from the points (precedence 7); `floor` = `(x of the other end, y1)`; either end missing →
   `Unplaced(SpotNotFound(name))`.
6. **Direction.** **straight**: top/bottom lines are horizontal and measure `|b.x − a.x|`; left/right lines vertical,
   `|b.y − a.y|` (a straight `spots` line measures along its side's axis, 08D §5.3). **aligned**: the dimension line is
   parallel to `b − a` (angle equal within 0.5°), offset along the unit normal pointing **away from the outline box's
   centre** (dot product of (midpoint − centre) and normal ≥ 0); `flip` negates the normal; extension lines are
   perpendicular to the line; the label's rotation is the line's angle normalised into (−90°, 90°] (never upside down).
   *Amended 2026-12-07 (E9, IC1; LS.5):* normalised into **[−90°, 90°)**, so a vertical number reads bottom to top
   (08D §16 item 2).
7. **Points precedence (HD3).** Per line: the photographer's points (both ends, normalised 0..1 of the drawing,
   origin `human`) if present; else the model's spots (origin `model`, `spots` lines only); else the rule (origin
   `rule`). `human` points are written only by `illustration_points_set` / removed only by `illustration_points_reset`
   (and dropped when the source photo changes, DI5.6); no run, redraw, correction or value change writes or removes
   them.
8. **Rows.** A line's offset from the outline (straight: from the outline box edge on its side; aligned: from segment
   `a–b`) = `base + row × step` (delegated constants), so row 1 lies further out than row 0 on the same side.
   *Amended 2026-12-07 (E9, IC1):* `base` and `step` come from `Metrics` (LS.4); the row drawn is the **stacked** row
   (LS.7), never the stored one when two drawn lines share a side and row.
9. **Geometry stored** (`illustrations.geometry`): `{"<line id>": {"a": [x, y], "b": [x, y], "origin": "rule"|"model"|
   "human", "unplaced": null | "<reason>"}}` in drawing pixels; line id = the guide line's id as text.

### DI3 — Drawing check, retry, backstop, code drawing (MC-DI3, HD2, M-DI2)
1. **Order per styled attempt:** clear (CL) → backstop (3) → check (2). An attempt is styled once; a run has at most
   two attempts (the second only after findings, 4).
2. **Check call:** stage `check`, model/effort `illustrator.models.check`, instructions `CHECK_INSTRUCTION`, input text
   "Image 1: the photo. Image 2: the drawing.", images IMG.3, strict schema `check_schema()` (= `compare.py`: object,
   `additionalProperties: false`, required and typed `faithful` bool + three string arrays). Findings =
   `CheckAnswer::findings()`: empty iff `faithful` and all three lists empty; else the lists' strings in order missing,
   extra, shape (and "The drawing does not match the photo" when `faithful` is false with empty lists).
3. **Backstop (no call):** `iou_by_box(silhouette, cutout)` with both masks scaled to the drawing's box; < 0.5 → the
   attempt ends **needs check** with reason "The drawing's shape differs from the photo"; no check call, no retry.
   No cut-out (adapter failed) → backstop skipped.
4. **Retry:** findings on attempt 1 → one more style call with the correction note = findings joined by "; " (prompt
   `style_prompt(instruction, Some(note))`), then 1–3 again. Findings again → **needs check** (reason = attempt 2's
   findings joined "; "); the drawing keeps attempt 2 as `drawing_sha` and attempt 1 as `other_sha` ("Use other
   attempt" swaps them, IS3).
5. **Code drawing** (no call, not checked, `source = code`, `check = not_checked`): made from the photo and the cut-out
   when the style call cannot run — **no model key** ("no key"), **offline** (gateway `HoldOffline` → "offline"),
   **day limit reached** before the call ("day limit"), the run's cost limit (`EndAtCap` → "cost limit"), the style
   price missing ("price missing"), or the call failed/refused/answered no image ("the style call failed: <text>").
   Its views end `to_check` with that reason ("Drawn without style — <reason>", design §2). No cut-out **and** no style
   → views `failed`, reason "The piece could not be cut out of the photo".
6. **Check cannot run** (no key, offline, day limit, cost limit, failed) → **needs check** with reason "The drawing
   could not be checked: <reason>" (HD2), no retry.
7. **Outcomes per view** (precedence, first match wins): drawing `failed` → `failed`; check `findings` / `backstop` /
   `not_run` → `needs_check`; any of the view's lines `Unplaced` → `needs_points`; else `to_check`. `approved` is
   `false` after every run of kind `draw` or `correct` (a redraw needs approval again, 08D §6.6).

### DI4 — Spots call (MC-DI4)
Names = `spot_names` of **all** views whose source is the drawing's photo: every named end of every `spots` line,
`floor` excluded, deduplicated, sorted (byte order), and only those whose line has no `human` points. None → no call.
One call: stage `spots`, model/effort `illustrator.models.spots`, instructions `SPOTS_INSTRUCTION`, input text
`spots_input_text(names)`, drawing on white (IMG.3), schema `spots_schema()` (`{points: [{name, found, x, y}]}`,
strict). Answer accepted per name (`accept`): `found` true **and** within `SPOT_TOLERANCE_SHARE × max(width, height)`
pixels of a silhouette pixel (normalised x, y × drawing size); otherwise not found. A name missing from the answer =
not found. Recorded evidence: every spot in `responses/spots/` and `responses/spots_aligned/` (46 spots in 10 files) lies
within 1 px of its silhouette (planner probe). The call cannot run (no key, offline, limits, failed) → every spot not found
(lines → `needs points`, reason "Show where …"). `floor` is computed (DI2.5), never asked.

### DI5 — Run life (MC-DI5, M-DI4, 08D §6)
1. **A run** is a `research_runs` row with trigger `illustrate`, the session and item, and in its settings snapshot
   the key `illustrator`: `{photo_id, kind: "draw" | "correct" | "place", note}`. **At most one `illustrate` run per
   (item, source photo) is queued or running**: the insert is refused inside its transaction when one exists (the
   request is a no-op, logged).
2. **Trigger (auto).** On every runner turn the illustrator scans the sessions noted since the last turn and the
   sessions with a pending quiet timer. For each guide view of the session's item type (`items.item_type`) with a
   `container_id`: the **source photo** = the photo `template_placement::session_view` places in that container
   (`TemplatePhotoView.slot` = the container's `final_no`, not by hand-moved elsewhere); **ready** = that photo has an
   adjusted preview of its current generation (`images::source`). A ready source photo with **no earlier `illustrate` run for (item, photo)** (finished, failed or cancelled; after
   one, only an action queues it again — ID2 review lesson, orchestrator 2026-12-07), no queued or running run for
   (item, photo), and at least one view of that container whose illustration is not `removed`, starts a
   quiet timer (in memory, `Clock::now_ms`); once `illustrator.quiet_seconds` have passed with the same source photo
   still ready, and `illustrator.auto` is on, one run of kind `draw` is queued. A session whose item type has no view
   with a container queues nothing. A new generation of the same photo's preview, or a composition change, queues
   nothing.
3. **Start.** `illustrate` runs share the research runner (one run at a time app-wide, `may_start` `OtherRunning`) and
   are in start tier 0 with `manual`, `write`, `look` (`start_order`). They ignore the research prerequisites and the day
   limit at start (HD5: a code drawing still comes); limits are applied per call (DI3.5, DI3.6, DI4). The start
   snapshot = `ResearchConfig::from_settings` + stages `style`, `check`, `spots` from `illustrator.models` + the
   illustrator price rows appended to the price table.
4. **Units** (each commits its output, steps and stage reached in one transaction; a committed unit never re-runs:
   resume after a crash repeats no committed call, MA14's spirit; `close_open_calls` as research): `cutout` (no call) →
   `style:1` (the PNG is stored to `IllustrationFiles` **before** the unit commits; output = its sha) → `check:1` →
   [`style:2` → `check:2`] → `spots` → `result` (one transaction: the `illustration_drawings` row, every view's
   `illustrations` row (insert or update), the composed WebPs written before it, the run `finished`;
   `AppEvent::IllustrationsChanged`). Kind `correct` runs the same units with the note in the prompt
   (`style_prompt(instruction, note)`; on findings the retry note = the note + "; " + findings). Kind `place` (Use other
   attempt, Draw on a view whose photo already has a drawing) runs only `spots` and `result` on the existing drawing.
   The run's state ends `failed` only when nothing was delivered (DI3.5 last case); a gateway `RunFailed` inside a
   style or check unit is a fallback reason, not the run's end.
   *Amended 2026-12-08 (E13, IC4; 08D §17 item 1):* the `cutout` unit cuts the whole photo (as before) **with a hint**:
   the photo's framing (`source_box`) and its valid tap; its identity carries the framing's revision, the tap and the
   rule version, and its output and step say which object was kept (§5 PC5–PC6, TP3). A `correct` run from
   `tap_piece` (TP2) is a `correct` run like Send back's (the note optional).
5. **Gates per call**, checked in this order before the gateway: model key set (`MODEL_ACCOUNT`) → day limit
   (`day_limit_reached`) → price present for (provider, model) → the gateway's own stop rule (`next_call`, the
   illustrator stages like `Decide`: call iff run cost < cap). Each refusal gives DI3.5 / DI3.6 / DI4's reason.
6. **Source change.** On a scan, when a container's source photo differs from the photo of the current drawing of its
   views (replaced, retaken, denied, moved out; or no photo now): those views' illustrations → `out_of_date`
   (`approved` cleared, `human_points` cleared because the photo changed), `illustrator.out_of_date` logged; with
   `auto` the new photo (if any) follows DI5.2. The old WebP stays shown faded until the new run's `result`.
7. **Value change (no run, no call).** On every value event of a session (the wiring forwards `PhotoAdded`,
   `PhotoChanged`, `SessionChanged`, `HistoryChanged`, `ResearchChanged`) the illustrator re-reads the values of every
   dimension a delivered illustration shows; a differing `values_snapshot` → recompose and re-encode the WebP from the
   stored drawing and geometry (DI1, DI2), store the new `webp_sha` and snapshot, emit the event, log
   `illustrator.redrawn … reason=values calls=0`. `approved` is kept (08D §6.5). The same path serves
   `illustration_points_set` / `_reset` (`reason=points`). Target: within one runner turn (≤ 1 s).
8. **Corrections.** `illustration_send_back(id, note)` queues a `correct` run for the illustration's drawing when the
   count of `correct` runs of that drawing's (item, source photo) started on today's local date (MC-4 calendar date) is
   below `max_corrections`; else `CorrectionLimit`. A blank note is refused (`invalid_value`). The note is in the
   run's snapshot and in the call record's prompt (the record keeps every note); it never changes a number (HD1).

### IS — Illustration states and actions (08D §7, §8; HD2, HD3)
1. **Strip view** (`illustrations_list`): one card per guide view of the session's item type, guide order (detail
   views in their own position), each `{view_id, name, shot (the container's shoot_no), state (stored, or "waiting" when
   no row, or "drawing" while a run for its source is queued/running), approved, reason, webp path, other attempt
   available, unplaced line names, corrections_today, max_corrections}`, plus `needs_approval`. Sessions with no view
   and no illustration → empty list (the strip is not shown).
   *Amended 2026-12-07 (E9, IC2; GS.6):* "guide view" = a view of the session's **effective** guide (`for_session`), in
   its order; an illustration of a view outside it is not listed.
2. **Approve / Unapprove:** approve is allowed in `to_check` and `needs_check` (08D §7.1; a `needs_points` card offers
   Place points first), unapprove when approved; otherwise `IllustrationActionRefused`. Approve sets `approved` and
   leaves the state; it is the only way a `needs_check` drawing can ever be published (HD2). The API refuses only what
   cannot be done (this item, IS3 without another attempt, IS5/KG1/send back without a drawing or on `removed`); the
   strip offers exactly the actions of 08D §7.1's table per state.
3. **Use other attempt:** only when `other_sha` is set; swaps `drawing_sha` ↔ `other_sha` of the drawing (both
   attempts are kept) and queues a `place` run; views stay `needs_check` (the attempt's findings stand) unless the
   photographer approves.
4. **Remove:** state `removed`, `approved` false, WebP dropped (the drawing stays while another view uses it). A removed
   view is never auto-drawn (DI5.2) until **Draw** (`illustration_draw`), which queues `place` when the photo has a
   drawing, else `draw`. **Redraw:** queues `draw` for the illustration's source photo (the whole pass; human points
   kept while the photo is the same). **Cancel:** cancels a queued or running run of that source (research's cancel).
5. **Place points:** `illustration_points_set(id, line_id, a, b)` (normalised 0..1, each coordinate clamped) stores
   `human` points and recomposes (DI5.7); a `needs_points` view whose lines are now all placed becomes `to_check`.
   `illustration_points_reset` removes them and re-places that line by rule / model.
6. **Guide service rules** (08D §5.1): a dimension's field must be eligible (DI1.2) else `NotADimensionField`; a
   dimension appears once per item type; a line's dimension at most once per view (`DimensionAlreadyInView`); a view's
   `container_id` must belong to the item type's template (`ViewSourceInvalid`), `None` allowed (never drawn);
   removing a dimension removes the lines that use it (the UI asks first with `dimension_guide_dimension_usage`); a
   **new view** starts with two lines: the first dimension on `extent` bottom row 0 and the second on `extent` right row
   0 (08D §5.3 "width (bottom) and height (right) only"), straight; a new `spots` line between two named spots defaults
   to `aligned`, one with a `floor` end to `straight`. Every mutation is one write and returns the whole guide.
   *Amended 2026-12-07 (E9, IC1; 08D §16 item 4):* a new view's starting lines are chosen **by meaning**, not by list
   position (SL.2); `line_add` (SL.3) places a new line; `line_set` on a dimension the view already has **updates** that
   line (SL.4; it used to refuse, so the editor could never move a line); a side and row held by another line of the
   view is refused `line_place_taken` (SL.4, SL.5). `dimension_already_in_view` stays for `line_add` and the import.
7. **Guide import** (`guide-set`): replaces the item type's dimensions, views and lines in one transaction through the
   same validation; `shot` resolves to the container with that `shoot_no` in the item type's template; an unknown
   key/shot refuses the whole file with the reason.
8. **Strip events:** every change to a session's illustrations emits `AppEvent::IllustrationsChanged {session_id}`
   after its commit.
9. *Added 2026-12-08 (E13, IC4; 08D §17 item 1):* **Tap the piece:** `tap_piece(id, x, y, note)` (§5 TP2) is allowed
   where Send back is (a drawing, not `removed`; else `IllustrationActionRefused`) and counts against the same day's
   corrections (DI5.8; `CorrectionLimit`); unlike Send back it needs no note. The card carries `piece_tap` (TP3); the
   strip offers it in the large view's Photo and from Send back (TP4).

### KG — Keep as guide, references, retention (08D §8, §9; M-DI7)
1. `illustration_keep_as_guide(id, replace)`: allowed when the illustration has a drawing and is not `removed`. Copies
   the drawing layer (the cleared drawing, lossless WebP) into `GuideFiles` and the resolved geometry with **no numbers**
   (DI2.9 without labels) into `dimension_guide_references` for the view. A view that already has one and `replace =
   false` → `KeepResult::NeedsConfirm {kept_at}` and nothing changes; `replace = true` → replaced.
2. The render for any reader: `illustration_render(id, highlight, numbers)` (and the same for a reference drawing by
   view) composes the drawing + lines, the highlighted line in the highlight colour, numbers on or off; derived, never
   stored as a fact.
3. **Session deletion** (`StorageService::delete_session`, `crates/core/src/services/storage/session_delete.rs`) deletes the session's `illustrations`,
   `illustration_drawings` (and ID4 `illustration_links`) rows and their files no other row references. **Retention**
   (`StorageService::clear_item`) clears the same for the item's sessions. Neither touches `dimension_guide_*` rows or
   `GuideFiles`.
   *Amended 2026-12-08 (E13, IC4):* both also delete the `illustration_taps` rows of the photos of the deleted or
   cleared sessions (TP1), in the same transaction.

### PB — Publishing the drawings (08D §10; M-DI5; 09A M30 amended; 07A MC-14 pattern) — ID4
1. **Partition** (`mechanisms::illustrations`): `sendable` = state ∈ {`to_check`, `needs_check`} and a WebP exists
   and (`approved` or (`!needs_approval` and state = `to_check`)). `not_checked` = state ∈ {`to_check`, `needs_check`,
   `needs_points`} and not sendable (a drawing with a missing line is never sent; 08D §10 "left out"). `drawing`,
   `out_of_date`, `failed`, `removed`, waiting: neither.
   *Amended 2026-12-07 (E9, IC2; GS.6):* only illustrations of views in the session's **effective** guide count (an
   illustration of a view the set in use leaves out is neither sendable nor not-checked); PB.3's "guide view order" is
   the effective guide's view order (a set's added views included; the store read must not drop views outside
   `dimension_guide_views`).
2. **Mapping (M30 amended).** The definition whose key equals `integration.dimension_illustrations_key` and whose type
   is `list.file_reference` → core `media_list`, group `dimensions`, writable by access. At most one `media_list`
   definition per role; condition photos keep their key. Key set but not found / not a file list → health
   `dimension_drawings_field_missing` ("Dimension drawings field `<key>` not found in the shop") /
   `dimension_drawings_field_not_file_list` ("… is not a file list"); drawings are not published, everything else is,
   the run's notification says "Dimension drawings were not published: <health sentence>".
3. **Confirmation.** `publish_preview` reports per item `drawings_sent` (sendable count) and `drawings_not_checked`;
   `publish_confirm` freezes `publish_items.frozen_illustrations` = `[{illustration_id, webp_sha}]` of the sendable
   ones in guide view order.
4. **Upload** (in the `upload` step, after the condition photos, and also for a details-only item): each frozen
   drawing without a `ready` link for its `webp_sha` is staged as `<stem>.webp`, `image/webp` (stem
   `mechanisms::upload_name::illustration_stem(sku, view_position, webp_sha)` = `<sku>-dim-<NN>-<first 12 hex of
   sha>`), uploaded, registered with `file_create_many`, polled ready; `illustration_links` rows (role
   `attribute:<dimension_illustrations_key>`) per (illustration, sha) make it idempotent and resumable (H4) like
   `photo_links` (which cannot hold them: its `photo_id` references `photos`). The staged-upload port gains the file's
   MIME type (JPEG requests unchanged).
5. **Update** (in `update_details`, beside the damage report): when the key is mapped and the frozen list is
   non-empty, value = the link ids in frozen order; written only when it differs from the readback; verified by the
   file-list readback for that key (`AttributeVerification` naming it on a mismatch). An empty frozen list writes
   nothing (never cleared by an empty list, 08D §10). Condition photos and the damage report are unchanged.
6. **Changed after publish.** A new `webp_sha` on an illustration of a session with `published_at` records one A10
   session change (kind `app`), so the row shows "Changed after publishing"; the next publish uploads the new file
   (new stem) and replaces the list.

### HL — The house look (added 2026-12-07; 08D §16 item 1, E9) — IC1
**Evidence that shaped it (planner probe 2026-12-07, scratch crate `/tmp/psm_plan_probe_r2/rprobe`, on the six
`fixtures/drawings_full/` answers).** Today's `compose` keeps **0.000–0.001** of the source's dark (luminance < 100)
pixels: `reduce_colours(.., 16 − k)` ranks colours by count, the off-white fill shades outnumber the thin outline, and
the outline maps to fill (shaper's finding 1). Resizing then snapping to the palette below keeps **0.748–0.860** (dark
pixels, scaled to the output), with no colour outside the palette; the cream share of the opaque pixels on
`sideboard_front.v3` is 0.847.
1. **Palette** (`palette::HOUSE_PALETTE`, §4.9): outline `#3B3430`, wood/frame/legs `#EFE8DE`, upholstery `#CDC3B6`,
   metal `#9E968D`, white, and the outline's half-way blend with each fill, per channel `floor((outline + fill) / 2)`.
   None of the fills is pure white (min channel 222 < `WHITE_MIN`), so CL never clears them.
2. **Snap** (`snap_house`): alpha ≤ 127 → (0, 0, 0, 0); otherwise alpha 255 and the RGB of the nearest palette colour by
   squared RGB distance (a tie goes to the earlier entry).
3. **Where:** `compose` places the cleared drawing on the margin canvas, resizes it to the output size (Lanczos3, as
   today), snaps it, then renders the line layer over it and maps each pixel the line layer changed to the nearest LS
   colour in use or the snapped colour beneath (ID2·U0's separation stays). The drawing is never colour-reduced before
   the snap. The result has ≤ 12 colours, so production's final `reduce_colours(.., 16)` leaves it unchanged. Applies to
   every delivered drawing, styled or code; drawings and reference drawings stored as files are unchanged (the snap is
   at render).
4. **Shipped style text** (`ports::STYLE_INSTRUCTION`) = `tools/spikes/dimension_illustrator/prompt_v3.txt`, trimmed,
   with the sentence `" One very soft, light grey ground shadow directly under the piece."` removed and `"No gradients,"`
   replaced by `"No ground shadow, no gradients,"` (08D §16 item 1: no ground shadow). The pre-E9 text stays as
   `LEGACY_STYLE_INSTRUCTION` (= `prompt_v2.txt`, trimmed) for MIG only.

5. *Amended 2026-12-07 (E10, 08D §16 item 1 amended; IC3):* **simpler palette.** `palette::HOUSE_PALETTE:
   [[u8; 3]; 6]` = [OUTLINE `#3B3430`, WOOD `#EFE8DE`, FABRIC `#DDD5CA` (221, 213, 202), WHITE, OUTLINE/WOOD (149, 142,
   135), OUTLINE/FABRIC (140, 132, 125)] (blends per HL.1's rule). `METAL` and its blend are removed; `FABRIC` changes
   value. Rules HL.2 and HL.3 are unchanged. `ports::STYLE_INSTRUCTION` = `tools/spikes/dimension_illustrator/
   prompt_v4.txt`, trimmed; the E9 text (HL.4's derivation from `prompt_v3.txt`) is kept as `ports::E9_STYLE_INSTRUCTION`
   for MIG only. Evidence: `docs/intention/evidence/local_illustrator/simple_colours.jpg`; fixtures
   `crates/illustrate/fixtures/drawings_full/*.v4.webp` (measured with the six-colour snap, before compose: cream share of
   non-white pixels 0.891 on `sideboard_front`, greige 0.630 on `easychair_main`, 0.304 on `dchairA_side`).

### LS — Dimension lines in the catalogue style (added 2026-12-07; 08D §16 items 2, 4, E9) — IC1
Values from the owner-approved sample (`evidence/local_illustrator/house_look_sample.jpg`, drawn by
`tools/spikes/dimension_illustrator/house_look.py`).
1. **Colours** (`LineStyle`): dimension and extension lines `LINE` `#C8C1B9`; ticks `TICK` `#3B3430` (the house
   outline); numbers `TEXT` `#5C5550` (the sample's "mid warm grey"); label halo `HALO` `#FFFFFF` (kept on every label,
   as before); `HIGHLIGHT` `#B26B39` (unchanged).
2. **Shape:** a straight (or aligned) dimension line between the two ends' projections, drawn as **two segments** that
   leave a gap for the number; at each end one **slash tick**: a straight segment through the end at 45° to the line
   (for a horizontal line from `(x − t, y + t)` to `(x + t, y − t)`), `t = Metrics.tick`; extension lines from just
   off the outline to just beyond the dimension line, in `LINE`. No arrowheads.
3. **Number:** centred on the line's midpoint, inside the gap (the gap is the number's width plus padding on each side;
   no `LINE` pixel inside the number's box), font Inter Regular, colour `TEXT`.
4. **Sizes** (`Metrics::for_drawing`, `D` = the cleared drawing's long edge in pixels): font `0.04 × D` (≈ 3 % of the
   output's long edge with the usual margin); row-0 offset `base = 0.06 × D` from the outline box edge (straight) or
   from segment `a–b` (aligned); `step = 0.06 × D` per row; `tick` 0.008–0.012 × D; line width 0.002–0.003 × D (at
   least 1.5 px). `canvas_margin = max(0.16 × D, base + step × (outermost stacked row) + 0.05 × D)` on every side, so
   every line and number lies inside the image.
5. **Rotation:** a label's rotation is the line's angle normalised into **[−90°, 90°)**: a vertical number reads bottom
   to top (`rotate(-90 …)`), an aligned one is never upside down (amends DI2.6).
6. **Highlight:** a highlighted line draws its line, extension lines, ticks and number in `HIGHLIGHT`; an image with no
   highlighted line has no `HIGHLIGHT` pixel.
7. **Stacking** (`stacked_rows`; the drawing side of 08D §16 item 4): over the lines that are drawn (placed and with a
   value), in the order given (the guide's line order), each line keeps its row unless an earlier drawn line on the
   same side already holds it; then it takes the **smallest row ≥ its own that no earlier line on that side holds**.
   Lines never move inward and specs are never changed (older guides keep their stored rows).

### SL — Starting lines and the line editor (added 2026-12-07; 08D §16 item 4, §5.1, §5.3, E9) — IC1
1. **Height by meaning** (`is_height`): a dimension is a height when its field key, or its label (the guide's label,
   else the eligible field's label), contains one of `HEIGHT_WORDS` after Unicode lower-casing both.
2. **Starting lines of a new view** (`view_add`; and `set_view_add` over the set's effective dimensions, GS.3): `H` =
   the first height in the guide's order, `W` = the first dimension that is not a height. `W` → extent, bottom, row 0,
   straight (position 0); `H` → extent, right, row 0, straight (next position). Either may be missing; with no
   dimensions, no lines.
3. **Add line** (`line_add(view_id, dimension_id)`): side `right` for a height, `bottom` otherwise; row = the smallest
   row ≥ 0 that no line of the view holds on that side; rule extent, straight, no flip; appended to the view's lines. A
   dimension the view already has → `dimension_already_in_view`.
4. **Line edit** (`line_set(view_id, dimension_id, spec)`): when the view has a line for the dimension, that line's
   spec is replaced (same id, same position); otherwise a new line is appended (direction defaults as IS6). Refused
   `line_place_taken {side, row, line_id}` when another line of the view holds the spec's `(side, row)` **and** the edited
   line's own `(side, row)` changes with this write (a new line always "changes"); so a line that already shared a
   place in an older guide stays editable until it is moved. Code and data through `Error::code_and_data` (`side`,
   `row` 0-based, `line_id`).
5. **Import** (`replace`, `guide-set`): two lines of one view on the same `(side, row)` refuse the whole file
   (`line_place_taken`, the message names the view, side and row).
6. The editor's **Add line** calls `dimension_guide_line_add`; a `line_place_taken` refusal is shown under Side as
   "<Side> row <row + 1> already has a line".

### MIG — Saved illustrator settings after E9 (added 2026-12-07; 08D §16 items 1, 3) — IC1
1. A stored `illustrator` slot is **pre-E9** when it has no `defaults_version` or one below `DEFAULTS_VERSION` (2).
2. "Equal to the old default" is detected so: the instruction is the old one when `style.instruction.trim() ==
   LEGACY_STYLE_INSTRUCTION`; the quality is the old default when `models.style.quality == "medium"` **in a pre-E9 slot**
   (before E9 `medium` was the only default, and Settings → Illustrator saved it with every "Save models", so a deliberate
   `medium` cannot be told apart; an owner who wants it chooses it again and it stays).
3. **Read** (`from_slot`): in a pre-E9 slot, an old instruction reads as `STYLE_INSTRUCTION` and an old quality as
   `"low"`; every other saved field as saved. A slot at version 2 is read as saved.
4. **Save** (`migrate_patch(stored, patch)`, applied in `SettingsSetContext::prepare` to every `illustrator` patch):
   when the stored slot is pre-E9, the returned patch also carries the stored `style` and `models` with MIG.3 applied
   (unless the patch replaces them) and `defaults_version: 2`; a version-2 slot's patch passes unchanged. After the first
   save the file holds no old default, and later choices (`medium` included) stay.
5. Reset (Settings → Illustrator saves `style` without `instruction`) reads as `STYLE_INSTRUCTION` (unchanged rule).

6. *Amended 2026-12-07 (E10; IC3):* `DEFAULTS_VERSION = 3`. A slot below 3 is migrated as follows (read by `from_slot`, and
   on save by `migrate_patch`, which writes `defaults_version: 3`):
   - its instruction moves to `STYLE_INSTRUCTION` when `trim()` equals `LEGACY_STYLE_INSTRUCTION` or
     `E9_STYLE_INSTRUCTION`;
   - its quality moves `medium` → `low` only when the slot is below 2 (MIG.2 unchanged), so a version-2 `medium` is the
     owner's choice and stays;
   - every other field stays as saved, and a slot at version 3 is read and saved as is.

### GS — The guide follows the template's sets (added 2026-12-07; 08D §16 item 6, 10G §11–§12, §15, E9) — IC2
1. **Storage** (§4.9): a set's differences only, keyed by the template set's id (`template_rules.id`). Changes to
   Original rows (`dimension_guide_set_changes`: left out; a view's shot; a line's spec), and rows the set adds
   (`dimension_guide_set_{dimensions, views, lines}`, ids from `GUIDE_SET_ID_BASE`). Nothing of the Original is copied.
2. **Effective guide** (`effective(original, diff)`): dimensions = the Original's in order minus left-out, then the
   set's added in their order; views = the Original's minus left-out, each with the changed shot where set, then the
   added views; lines of each effective view = its Original lines minus left-out and minus lines whose dimension is not
   effective, each with the changed spec where set, then the set's added lines of that view (whose dimension is
   effective), in order; references = those of the effective views. A change whose target no longer exists is ignored;
   `diff = None` → the Original unchanged. `marked` = the effective entries marked `changed` (a change row with a shot or
   spec), `added` or `original`, plus the left-out Original entries marked `left_out` (a line hidden only because its
   view or dimension is left out is not listed on its own).
3. **Set edits** (each one write, returning `GuideSetView`): `set_leave_out` (an Original target → its change row's
   `left_out` = 1; an added target → deleted with its lines, and an added view's illustrations deleted as `view_remove`
   does); `set_restore` (the change row deleted: Bring back and "Use the Original's"); `set_dimension_add` (eligible
   field, DI1.2, and not in the set's effective guide, else `not_a_dimension_field` / `invalid_value`; an Original
   dimension left out in the set is brought back instead); `set_view_add` (starting lines SL.2); `set_view_update` (an
   Original view: only its shot, equal to the Original's → the change cleared, a different name → `invalid_value`; an
   added view: name and shot); `set_line_add` (SL.3 over the effective view); `set_line_set` (an Original line → its
   spec change, equal to the Original's → cleared; else an added line upserted; SL.4's refusal over the effective view).
   A set id whose template is not the item type's → `invalid_value`. Ordering inside a set is not offered.
4. **Shot validity:** in the Original (`view_add`, `view_update`) a view's shot is a container of the item type's
   template **or a shot one of its sets added** (`template_rule_shots.id`); in a set, a shot of that set's effective
   template (`mechanisms::template::effective(base, Some(set))` containers). Else `view_source_invalid`.
5. **The session's guide** (`for_session(session_id)`): `effective(Original of the item's type, diff of
   session_view(..).rule_id)`; `TemplateView.rule_id` = the template's set in use (`template_rules::settle` chose it, 10G
   §11 rules 3–4). No template, no set in use or no differences → the Original. The guide never chooses a set itself.
6. **Readers:** every guide read of the illustrator (trigger scan, a run's views of a source, the card list, value and
   line redraws, actions) and of publishing (PB.1, PB.3) goes through `for_session`. A view's source is the photo in the
   effective template's container of its effective shot (DI5.2 unchanged; a set's added shot is a container there).
7. **The set in use changes** (08D §16 item 6 last bullet), checked on every scan and value event: (a) a view whose
   source photo now differs → DI5.6 (out of date, approval and human points cleared, auto redraw); (b) a view whose
   effective lines (`lines_snapshot` = canonical JSON `[{line_id, dimension_id, spec}]` in order) differ from those of
   its last compose → every line is placed again on the stored drawing (rule lines on its silhouette, as a `place` run
   does; a `spots` line from its human points, else its stored ends of origin `model` when that line's spots are
   unchanged) and the WebP recomposed with **no call**, `approved` kept, log `reason=lines calls=0`; only when a
   `spots` line has neither is one `place` run queued (DI4's spots call), and `lines_snapshot` is written when it is
   queued (a failed run is not queued again by the scan; Redraw is the way back, the R1-1 lesson). (c) A view not in
   the effective guide keeps its illustration, unlisted and never sent. `lines_snapshot` `''` (written before IC2) counts
   as equal and is filled at the next compose (no recompose, so no "changed after publishing").
8. **Cascades:** Original `dimension_remove` / `view_remove` / `line_remove` delete the set rows on the removed row
   (change rows targeting it, set lines on that view or dimension; a set view's `detail_of` on a removed view is
   cleared); `TemplateRulesService::rule_delete` deletes every `dimension_guide_set_*` row of that set in the same
   write, and the illustrations of its added views.
9. **Screen:** Settings → Dimensions shows a set bar only when the item type's template has sets: the Original first,
   then the sets in priority order (prev/next and a list, as Shooting templates), read-only (sets are made, named,
   ordered and deleted in Shooting templates). In a set: "Editing set <name>: changes apply only to <sentence> ·
   Original"; Changed / Added marks; left-out entries faded with **Bring back**; × = Leave out (no confirmation);
   "Use the Original's" on a changed shot or line; dragging to reorder hidden. The shot picker: thumbnails with number
   and name, grouped by set (Original first), a set's own photo where it replaced one; in the Original every group, in a
   set only that set's group.

### PC — The piece (added 2026-12-08; 08D §17 item 1, E13) — IC4
**Evidence that shaped it** (the owner's export `research-export-20261208-145629`, read by the orchestrator; not in the
repo): item T1-051226, runs 329 and 331 drew a stool; the style call's input image showed only the stool and a
reflector, cropped by `style_rect(mask)` from the largest object of the whole photo; run 330, another photo of the item,
drew the table.
1. **The port.** `Cutout::cut(photo, hint) -> Cut {mask, by, seen}`. An adapter finds every foreground instance of the
   whole photo as a mask **at the photo's size** (Vision: one `generateScaledMaskForImageForInstances` per instance),
   counts `seen` = the instances with at least one pixel, and keeps the one `choose` returns; Vision then applies
   `refine` to that mask only. `choose` → `None` with `seen > 0` → `Err(NothingInFrame {seen})`; no instance at all →
   the adapter's error of today (unchanged). `FakeCutout::new(mask)` = one instance through the same rule;
   `FakeCutout::instances(masks)` = those instances through `choose`; `failing(text)` → `Err(Cutout(text))`.
2. **A tap** (`hint.tap = (x, y)`, clamped to 0..1): the pixel `(min(⌊x·W⌋, W−1), min(⌊y·H⌋, H−1))`. The instance whose
   mask holds that pixel is kept (several → the larger area, then the lower index); none → the instance with the
   nearest pixel (Euclidean distance between pixel centres), ties → the larger area, then the lower index. `by: Tap`.
   **A tap ignores the framing.**
3. **The framing** (no tap): the box F = `hint.frame`, or the whole photo `(0, 0)–(1, 1)` when none. A pixel `(x, y)` is
   inside F when its centre `((x + 0.5)/W, (y + 0.5)/H)` lies in F (edges included). Each instance's **share** = its
   pixels inside F ÷ its area. Instances with share 0 are never the piece ("objects outside the framing are never the
   piece"); none left → `None`. Among the rest, those whose share is within `TIE_SHARE` (0.05) of the best share tie,
   and the tie goes to the one whose centroid (mean of its pixel centres, in pixels) is nearest F's centre (in pixels);
   then the larger area; then the lower index. `by: Framing` with a frame, `Photo` without one ("without a framing,
   the whole photo is the frame": the object nearest the photo's centre — before E13 the largest).
4. **The framing in the photo's coordinates** (`mechanisms::composition::source_box(values, frame)`): the framing rect
   is in fractions of the turned, flipped and straightened frame the renderer crops (`10D` MC-27); `source_box` maps its
   four corners back to the unturned photo with the renderer's exact conventions (`crates/infra/src/imaging/render.rs`:
   straighten about the turned frame's centre, `s = c + (cos·dx + sin·dy, −sin·dx + cos·dy)`; then flip in the turned
   frame, `x' = Wt − u`; then the turns, `Turned::source`: 1 → `(v, H0 − u)`, 2 → `(W0 − u, H0 − v)`, 3 → `(W0 − v, u)`)
   and answers the axis-aligned box of the four points, clamped to `(0, 0, 1, 1)`. A split photo's whole rect (both
   halves) is the framing. Nothing else in the code inverts the renderer.
5. **The run's cut-out unit** (DI5.4 amended): hint `frame` = `source_box(composition values, the cut image's pixel
   size)` when the photo's composition has a rect, else none; `tap` = the photo's valid tap (TP3), else none. Identity
   `{"photo": <id>, "framing": <the photo's composition revision, 0 without one>, "tap": [x, y] | null, "rule":
   PIECE_RULE}` — so a committed unit of an earlier run is reused only when the photo, its framing, its tap and the rule
   are the same. Output `{"mask": <sha> | null, "by": "framing" | "photo" | "tap" | null, "seen": <n>, "error": <text>?}`.
   The style input stays the whole photo cropped to the kept object (`style_rect(mask)`, IMG.2); with no mask the whole
   photo and no backstop (DI3.3), as before.
6. **The trace step.** The unit's step summary is §4.10's text for its `by` (or for `NothingInFrame`), with `seen`.
   `IllustrateError::NothingInFrame`'s text is "no object inside the framing (<seen> seen)".
**Invariant PC.** The kept object is decided only by `choose` over every instance, from the framing in whole-photo
coordinates and the tap; the same photo, framing, tap and rule always give the same object; a changed framing or tap is
never answered from an earlier choice.

### TP — The tap on the piece (added 2026-12-08; 08D §17 item 1, E13) — IC4
1. **Storage.** `illustration_taps` (§4.4 amended): one row per photo, a new tap replaces it; `x`, `y` in 0..1 of the
   photo's adjusted (else original) preview, whole and unturned — the picture the large view's Photo shows and the
   cut-out cuts; `composition_rev` = the photo's composition revision when tapped (0 without one).
2. **The action** `tap_piece(id, x, y, note)`: refused as Send back is (IS9); `x`, `y` clamped to 0..1; one write stores
   the tap for the illustration's source photo and queues a `correct` run for it with the note (`None` or blank = no
   note) under DI5.8's count; `illustrator.queued … kind=correct` logged; `IllustrationsChanged` emitted.
3. **Lifetime.** A tap is **valid** while its `composition_rev` equals the photo's current composition revision. Every
   later run of that photo (draw, correct) uses a valid tap (PC5); an invalid tap is ignored and its row deleted by the
   next cut-out unit of that photo (in the unit's transaction). The card's `piece_tap` = the valid tap of its source
   photo, else `null`. Only `tap_piece` writes a tap; KG.3 (amended) deletes them with the session or item.
4. **On screen.** The large view's **Photo** has "Tap the piece": in tap mode a click marks the point (marker
   `aria-label` "The piece you tapped", at the normalised position on the shown photo) and "Redraw from this piece"
   calls `illustrationTapPiece(id, x, y, note | null)` once, then the view returns to Drawing and the strip reloads.
   Disabled with `CORRECTION_LIMIT` when `corrections_today ≥ max_corrections`; a `correction_limit` refusal shows the
   same text. Send back's "Tap the piece on the photo" opens the large view on Photo in tap mode carrying the typed note
   (Send back itself is not called then). A card with `piece_tap` shows its marker on Photo without tap mode.

### DS — The drawings with the session (added 2026-12-08; 08D §17 item 2, E13) — IC4
1. **Asked at open.** Opening a session (≠ the Unassigned) asks `illustrationsList(session)` in the same step that asks
   its photos and view — not when the strip mounts; the strip reads it from `illustrationsCache.ts`. `IllustrationsChanged`
   re-reads as today.
2. **Remembered.** The last answered list of up to **8** sessions is kept in memory for this run only (not across
   restarts; the 9th drops the least recent), as the session views are (`lib/instant/changes.ts` `rememberView`).
   Opening a remembered session shows its cards and images at once; the new answer replaces them. A session never seen
   shows no card of another session while its answer is pending.
3. **Preloaded.** On each answer, every card's WebP path not yet preloaded in this run is loaded once
   (`new Image().src = illustrationUrl(path)`), before the cards render it.
4. **Logged.** Each `illustrations_list` call logs `illustrator.listed session=<id> cards=<n> ms=<integer>` (§4.8).
5. **Measured before fixing.** IC4·U3 task 0 measures the list on fixtures (median and slowest of 20, the share in
   `guide_of_session` and in `session_view_at`) and records it; above 30 ms median the session's template view is
   computed once per list and passed to the effective guide. The list's answer is unchanged either way.

### PP — Place points picks the line (added 2026-12-08; 08D §17 item 3, E13) — IC4
1. **The list.** Place points lists **every** line of the view (the effective guide's lines of that view, in its order)
   as a button named by its dimension ("<name>", or "<name> · not placed" while it has no ends). No Previous / Next.
2. **The pick.** On open the first unplaced line is picked, else the first line; the picked button has
   `aria-pressed="true"`; any button picks its line.
3. **The drawing.** The picked line is drawn highlighted (`data-testid="place-line"`, `data-picked`); the other placed
   lines plain (`data-testid="place-line-other"`); clicks and drags move only the picked line's ends.
4. **Done** sends `illustrationPointsSet` once for each line whose ends changed while Place points was open (as today);
   Cancel sends nothing. A line's Named spots in the guide (08D §5.3) are unchanged.

## 6. Delegated choices decided once (each is one sentence in a narrative's "Choices made for you")
- **The fill problem** (CL): lines and the shape check use the drawing's silhouette; the delivered drawing is
  transparent wherever the model painted pure white, inside the piece too. On a white shop page it looks the same.
- **Quiet period** `illustrator.quiet_seconds` = 1 s (08D §6.1 names `research.quiet_seconds`, removed by R11; its old
  default is kept in the illustrator's own slot).
- **Illustrator runs wait for a running research run** (one call at a time app-wide, stricter than "after the running
  unit"); they go before waiting research runs.
- **Style crop margin** 8 % of the box's larger side; style input ≤ 1536 px (spike).
- **Image-edit price**: input tokens at the image-token rate ($8 / 1M), output $30 / 1M, fallback $0.10 per call; a
  drawing costs about $0.075 styled + $0.003 checked (fixture usage).
- **Upload name** `<sku>-dim-<NN>-<12 hex>.webp`; a changed drawing is a new file.
- **Line style** (stroke, colours, arrowheads, offsets, row step, label size, halo width, highlight colour): the
  implementer's, within the spike's `detail.py` look (ink `#262626`, label halo in the background colour); recorded.
  *Superseded 2026-12-07 (E9) by §5 LS* (the owner chose the catalogue style); only line width, tick and gap padding
  stay delegated within LS.4.
- **Output size** 1600 px long edge, ≤ 16 colours before encoding; the size target ≤ 150 KB is measured and reported,
  not a gate. *Amended 2026-12-07 (E9):* the drawing's colours are the house palette (HL), not a free reduction.
- **Removing a view** deletes its illustrations in every session; removing a template container leaves the view
  without a source (never drawn).
- **The `dimensions` group** is not a step in the product form; the strip is its editor (ID4).
- *(E13, IC4)* **"Lies most within the framing"** = the object's share inside the framing; shares within 5 points tie and
  the tie goes to the object nearest the framing's centre (PC3). A small object wholly inside and nearer the centre can
  win over the piece: a tap fixes it.
- *(E13, IC4)* **Without a framing the whole photo is the frame**: with several objects the one nearest the photo's
  centre is drawn (before: the largest). The book names it (08D §17 item 1); the narrative says it.
- *(E13, IC4)* **A tap ignores the framing** (the photographer pointed at it) and is shown on the whole photo, the
  picture the cut-out looks at; **a tap redraws as a correction** (it counts toward today's corrections) with or
  without a note.
- *(E13, IC4)* **The cut-out still cuts the whole photo**; only the choice of object uses the framing (the planning
  prompt: "keep drawing from the whole photo").
- *(E13, IC4)* **The last drawings of up to eight sessions are remembered while the app runs**, not across restarts (the
  session views' pattern).
- *(E13, IC4)* **The planning prompt's "the strip is requested together with the photos"** is met by asking the list in
  the session-open step (DS1); the engine's double computation of the template view (`guide_of_session` and
  `session_view_at`) is fixed only if the measurement says it matters (DS5).

## 7. Tracker
Each plan file's **Tracker** line is that milestone's row (sessions change only that line). Current: all four
`NOT_STARTED` (2026-12-07). *Amended 2026-12-07 (E9):* ID1–ID4 APPROVED (their plan files); `IC1_look_and_defects` and
`IC2_guide_sets` `NOT_STARTED`. *Amended 2026-12-08 (E13):* IC1–IC3 APPROVED (their plan files);
`IC4_piece_and_points` `NOT_STARTED`.

## 8. Environment (verified on this Mac, 2026-12-07, worktree `Photo-Session-Manager-illustrator`, cold at the start)
| What | Command (repo root unless stated) | Measured |
|---|---|---|
| Toolchain | `rustc --version` | 1.99.1; cargo 1.99.1; target dir `apps/desktop/src-tauri/target` (`.cargo/config.toml`) |
| Engine dependencies offline | a scratch crate with §4.1's dependency lines: `cargo generate-lockfile --offline`, `cargo check --offline` | resolved 205 packages from the cache in 0.2 s; compiled in 11.5 s with no network. The workspace lock already holds `image 0.25.10`, `image-webp 0.2.4`, `objc2 0.6.5`, `objc2-foundation 0.3.2` |
| Network | `curl -sI https://index.crates.io/config.json` | HTTP/2 200 at planning time (nothing in the plans needs it; the engine's dependencies are cached) |
| Research crate tests, build | `cargo test -p psm-research --no-run` | 48.2 s from a cold target dir |
| Research crate tests, one module | `cargo test -p psm-research --test engine w2_writer_run::` | 2.1 s after the build (19 passed, 321 filtered) |
| App behaviour tests, one stem | `cargo test -p psm-testkit --test suite t1_templates::` | 13.1 s incl. a 10.3 s build (13 passed, 1658 filtered) |
| Frontend deps (once per worktree) | `cd apps/desktop && npm ci` | 2.2 s (cache warm) |
| Typecheck / UI tests | `cd apps/desktop && npm run typecheck` · `npx vitest run src/features/workspace` | 3.6 s · 4.6 s (17 files, 107 tests passed) |
| Engine tests (ID1) | `cargo test -p psm-illustrate --test engine <stem>::` · lib `cargo test -p psm-illustrate --lib` | new in ID1 |
| Full Rust suite | `cargo test --workspace` | flow §4A: ~9 min warm |
| Bindings | `cargo test -p psm-desktop export_bindings` | regenerates `apps/desktop/src/services/bindings.ts` |
| Shopify probe credentials (ID4·U1 only) | `~/.psm_shopify.env` (exists, 166 bytes, P12's; never printed) · `cargo run -p psm-integrations --example shopify_probe` | used by ID4's capture task only |
Closing gate of ID2–ID4, once, one command after the other: `cd apps/desktop && npm run build` (psm-desktop needs
`apps/desktop/dist/`) · `cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt
--all -- --check` · `cd apps/desktop && npm run typecheck` · `npm test`. ID1: §3 Tests. If reality disagrees with this
table, the session updates it.

## 9. Sequencing
`ID1_engine` → `ID2_guide_runs_strip` → `ID3_screens` → `ID4_publish`, strictly (each needs the previous APPROVED).
ID2 uses ID1's crate and its fixtures; ID3 builds UI over ID2's commands (backend added in ID3 only where ID2 left a
gap, recorded); ID4 needs ID3's Shop field and the strip. A night that stops after ID1 leaves the CLI; after ID2 a
drawn, numbered illustration in the session (guide imported with the dev tool); after ID3 every screen; after ID4 the
shop.
*Amended 2026-12-07 (E9):* then `IC1_look_and_defects` → `IC2_guide_sets`, strictly (IC1 needs ID4 APPROVED, IC2 needs
IC1 APPROVED). IC2 builds on IC1's `line_add`, `line_set` and SL rules for the set edits. A stop after IC1 leaves the new
look and the fixed editor and large view.
*Amended 2026-12-08 (E13):* `IC4_piece_and_points` runs on branch `feature/corrections-e13` between the corrections
track's milestones: `CR26_batch_and_compare` → `IC4_piece_and_points` → `CR27_page_view`, strictly. IC4 needs CR26
APPROVED (one branch, one worktree, the same guide files); CR27 needs IC4 APPROVED (both edit `PhotoPanel.tsx`,
`workspace.css` and the workspace's session-open step). Start with `tools/pipeline/run_phase.sh phase
IC4_piece_and_points`; its try-out is on the work Mac with T1-051226 (the wide shot's drawing, the tap, the drawings with
the session, Place points).

## 10. Log
- **v1 (2026-12-07, planner).** Created from 08D (RATIFIED E8) and the planning prompt
  `prompts/reviewer/illustrator_plan_r1.md`.
- **v2 (2026-12-07, planner, round 2).** Corrections after first use, 08D §16 (E9), prompt
  `prompts/reviewer/illustrator_plan_r2.md`: §2 IC1/IC2 rows; §3 corrections bullet; §4.5, §4.6, §4.8 amended; §4.9
  added; §5 DI2.6, DI2.8, IS1, IS6, PB.1 amended and HL, LS, SL, MIG, GS added; §6 line style superseded; §7, §9
  amended. Two planning findings beyond the shaper's: `line_set` refused every edit of an existing line (SL.4), and
  `publish_illustrations` joins the Original's views only (GS.6, PB.1 amended).
- **v3 (2026-12-08, planner, E13).** The piece, the drawings with the session and Place points, 08D §17 items 1–3
  (changelog E13), prompt `prompts/reviewer/corrections_e13_plan_r1.md`: §2 IC4 row and the IC counts (now with IC3);
  §3 IC4 bullet; §4.1, §4.3, §4.4, §4.6, §4.8 amended; §4.10 added; §5 DI5.4, IS9, KG.3 amended and PC, TP, DS, PP added;
  §6, §7, §9 amended. Planning findings beyond the orchestrator's: the cut-out unit's identity `{"photo": id}` would
  reuse a wrong choice across runs (PC5); no inverse of the renderer's turn/flip/straighten exists (PC4 adds the one);
  the list computes the session's template view twice (DS5 measures before fixing).
