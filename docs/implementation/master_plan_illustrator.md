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
bool}`, `line_svg(width, height, margin, lines: &[DrawnLine], numbers: bool) -> String`, `FONT_REGULAR`, `FONT_MEDIUM`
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
UI files: ID2 `apps/desktop/src/features/workspace/{DimensionsStrip.tsx, useIllustrations.ts}`; ID3
`features/settings/{DimensionsSection.tsx, DimensionLineEditor.tsx, IllustratorSection.tsx}`,
`features/workspace/{DimensionCard.tsx, DimensionStage.tsx, PlacePoints.tsx, SendBackPopover.tsx,
KeepAsGuideDialog.tsx}`; ID4 `features/publish/PublishPopover.tsx` line, `features/settings/` Shop field status.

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
7. **Points precedence (HD3).** Per line: the photographer's points (both ends, normalised 0..1 of the drawing,
   origin `human`) if present; else the model's spots (origin `model`, `spots` lines only); else the rule (origin
   `rule`). `human` points are written only by `illustration_points_set` / removed only by `illustration_points_reset`
   (and dropped when the source photo changes, DI5.6); no run, redraw, correction or value change writes or removes
   them.
8. **Rows.** A line's offset from the outline (straight: from the outline box edge on its side; aligned: from segment
   `a–b`) = `base + row × step` (delegated constants), so row 1 lies further out than row 0 on the same side.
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
7. **Guide import** (`guide-set`): replaces the item type's dimensions, views and lines in one transaction through the
   same validation; `shot` resolves to the container with that `shoot_no` in the item type's template; an unknown
   key/shot refuses the whole file with the reason.
8. **Strip events:** every change to a session's illustrations emits `AppEvent::IllustrationsChanged {session_id}`
   after its commit.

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

### PB — Publishing the drawings (08D §10; M-DI5; 09A M30 amended; 07A MC-14 pattern) — ID4
1. **Partition** (`mechanisms::illustrations`): `sendable` = state ∈ {`to_check`, `needs_check`} and a WebP exists
   and (`approved` or (`!needs_approval` and state = `to_check`)). `not_checked` = state ∈ {`to_check`, `needs_check`,
   `needs_points`} and not sendable (a drawing with a missing line is never sent; 08D §10 "left out"). `drawing`,
   `out_of_date`, `failed`, `removed`, waiting: neither.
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
- **Output size** 1600 px long edge, ≤ 16 colours before encoding; the size target ≤ 150 KB is measured and reported,
  not a gate.
- **Removing a view** deletes its illustrations in every session; removing a template container leaves the view
  without a source (never drawn).
- **The `dimensions` group** is not a step in the product form; the strip is its editor (ID4).

## 7. Tracker
Each plan file's **Tracker** line is that milestone's row (sessions change only that line). Current: all four
`NOT_STARTED` (2026-12-07).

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

## 10. Log
- **v1 (2026-12-07, planner).** Created from 08D (RATIFIED E8) and the planning prompt
  `prompts/reviewer/illustrator_plan_r1.md`.
