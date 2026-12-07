---
phase: ID2_guide_runs_strip
title: Guide, runs and a simple strip — the dimension guide per item type and the session's illustrations in the database, with files, retention and reference drawings; the illustrator inside the research engine (trigger after the preview is ready, runs that resume, style → clear → check → one retry → spots → lines → WebP, the plain drawing when the model cannot be used, corrections, redraws when a value changes with no call, out of date when the photo changes); the image-edit, check and spots calls through the research call record with cost and day limit; settings, commands, an event, a guide import in the dev tool, and a simple Dimensions strip
difficulty: high
projection: no
depends_on: [ID1_engine]
blocked_on: none
---
# ID2 — Guide, runs and a simple strip

**Tracker:** APPROVED (2026-12-07, opus — re-review r2: APPROVED_WITH_NOTES; R1-1 resolved, no blocking item left, 7 open notes in `backlog_illustrator/ID2_guide_runs_strip.md`; handoff `docs/implementation/handoffs/reviewer/handoff_ID2_guide_runs_strip_review_r2.md`)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is the Tracker line of the plan named there.)

## Goal
Book `08D` §4, §5.1–§5.4 (data, no screens), §6, §7 (as an API, plus a simple strip), §8 (keep as guide, render),
§9, §11, §12 MC-DI1, MC-DI3–MC-DI5, by master plan §5 IMG, DI1, DI3, DI4, DI5, IS, KG. (U1) the guide and the
illustration tables, the guide service, eligible fields, the guide import. (U2) the `illustrator` settings slot, the
image-edit port and its OpenAI adapter, the check and spots calls, fakes, prices, the gateway's new request kind.
(U3) the run: trigger, start, units, stages, fallbacks, spots, resume. (U4) after the run: value redraws, out of
date, every card action, corrections, keep as guide and render, deletion and retention. (U5) commands, the event, the
wiring, a simple Dimensions strip. **Not here:** Settings → Dimensions and Settings → Illustrator screens, the full
strip, Place points on screen, Send back popover, Keep as guide dialog (ID3); the shop field's mapping and publishing
(ID4).

## How to work this plan (flow.md §10, master plan §3)
One runner phase of 5 units, in order; after each, its **Unit test commands**, then a `CHECKPOINT (not approved):`
commit of that unit's paths. Row ids `ID2·C<n>(<row>)`; tests named after their row (`id2_c15a_styled_run`). Open
details: the smallest option consistent with 08D and master plan §5, recorded under **Assumptions**. Reviewer notes:
`docs/implementation/backlog_illustrator/ID2_guide_runs_strip.md`. **No test calls OpenAI, Shopify or Capture One**:
fakes replay `crates/illustrate/fixtures/`; every test uses `FakeCutout` (Apple Vision runs only in ID1·C2(b)).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U0 | Engine carry-over: readable dimension lines after colour reduction (ID1 R3-1) | 1 | 3 | no (engine crate only) |
| U1 | Guide and illustration storage, guide service, eligible fields, guide import | 6 | 18 | yes (core, infra, Shopify adapter, research-tool) |
| U2 | Settings slot, image-edit port and adapter, check and spots calls, fakes, prices | 6 | 19 | yes (settings file, settings patch) |
| U3 | The run: trigger, start, stages, fallbacks, spots, resume | 8 | 26 | no (research crate only) |
| U4 | After the run: values, out of date, actions, corrections, keep as guide, deletion | 8 | 25 | yes (session delete, retention) |
| U5 | Commands, event, wiring, simple strip | 5 | 15 | yes (desktop, integrations, frontend) |
| **Total** | | **33** | **103** | |

## Read first (whole milestone)
`docs/process/flow.md` (§4, §4A, §6, §7A, §10) · `master_plan_illustrator.md` (all; **§4 names and §5 contracts are
exact**) · book `08D` (all; §6 and §7 closely) · `08B` MC-A5, MC-A8, MC-A9, MC-A11 (gateway, cost, images) ·
`master_plan_research.md` §6 · the ID1 plan (what `psm_illustrate` provides) · `docs/guide/02_architecture.md`
§Research, §Shooting templates, §Storage and retention, §Events, §Bindings.

## Points recorded by planning (each is one sentence in the narrative's "Choices made for you")
- **The illustrator waits its turn behind a running research run** and goes before waiting ones; one call runs at a
  time in the app.
- **A drawing is made once per photo, not once per view:** all views shot on the same photo share one drawing and one
  set of calls.
- **When the model cannot be used** (no key, offline, day limit, cost limit, the call failed) a plain drawing is made
  from the photo's cut-out and says why; you never get nothing.
- **A drawing whose check cannot run waits for you as "needs check",** never as checked.
- **The wait after the preview is ready is 1 second** (`illustrator.quiet_seconds`; 08D's research setting no longer
  exists).
- **A value change redraws only the numbers, at no cost and without asking for approval again.**
- **Until ID3 the guide is set from the dev tool** (`psm-research guide-set`) with a small file; ID3 brings the screen.

## Unit 0 — Engine carry-over: readable lines after colour reduction (ID1 review r3, R3-1)

**Unit id:** `ID2·U0` · **Rows:** ID2·C0 · **Changes app files:** no (crate `psm-illustrate` only)

### Goal
ID1 was approved by the orchestrator with one carried MUST (owner card 1 of ID1 review r3, answered by the orchestrator
2026-12-07 under the owner's overnight delegation: **defer to ID2**, keeping flow §5's two-fix limit). On 5 of 15
fixture drawings the dimension lines and numbers come out pale grey after `compose` resizes the canvas and
`encode::reduce_colours` maps line pixels to drawing greys; a highlighted line loses its copper. Do this unit **first**;
everything after renders through it. Authority: 08D §6.3 stage 4, §5.3 (labels readable), §5.4 / M-DI1, §8; the full
finding and its correction are in `docs/implementation/handoffs/reviewer/handoff_ID1_engine_review_r3.md` §R3-1.

### Ordered tasks
1. Keep the two kinds of pixel apart by construction: resize and colour-reduce **the drawing alone** (to 16 − k colours,
   k = line colours in use), then render the line layer at output scale over it (`resvg::render` with
   `Transform::from_scale`), then map each pixel the line layer changed to the nearest line colour (ink, halo, highlight
   when used) or the reduced drawing colour beneath it. F1 (ID1 review r1) and R2-1 (ID1 review r2) must stay fixed.
2. Files: `crates/illustrate/src/{compose.rs, encode.rs}`, `layer.rs` only if the scale must pass through, `cli.rs`
   call site only, `crates/illustrate/tests/engine/id1_render.rs`.

### Criteria (1 criterion, 3 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| ID2·C0(a) | `compose` → reduce → lossless WebP → decode | each of the 15 fixture drawings, view: extent bottom 120 cm, extent right 45.5 cm, nothing highlighted | **every** pixel column along the bottom dimension line (between its arrow tips) holds a pixel of luminance < 160 and alpha > 127 within ±4 rows; the "120 cm" label's box holds ≥ 30 such pixels | M-DI1, 08D §5.3 |
| ID2·C0(b) | same | same, nothing highlighted | zero pixels of the highlight colour in the whole image | ID1 R2-1 |
| ID2·C0(c) | same | same, with the width line highlighted | every column along the bottom line holds a highlight-colour pixel within ±4 rows; the right (height) line still meets (a) | 08D §8 |

### Unit test commands
`cargo test -p psm-illustrate` (full crate; one Apple Vision test may fail inside the Codex sandbox only — environmental,
not a block).

## Unit 1 — Guide and illustration storage, guide service, eligible fields, guide import

**Unit id:** `ID2·U1` · **Rows:** ID2·C1–C6 · **Changes app files:** yes

### Goal
Master plan §4.2 domain types, §4.4 tables via `ensure_illustrator_tables`, the store reads/writes, the
`DimensionGuideService` (IS6), the unit-length declaration of the Shopify adapter and the eligible-field list (DI1.1,
DI1.2), the dev tool's `guide-set` / `guide-show` (IS7, §4.7).

### Read first
Master plan §4.2, §4.4, §4.7, §5 DI1.1–DI1.2, IS6, IS7 · `crates/infra/src/sqlite/ensure.rs` (`ensure_live_columns`
and its call in `store.rs`) · `crates/core/src/domain/{template.rs, attribute.rs}` · `crates/core/src/services/
template_placement.rs` · `crates/integrations/src/commerce/shopify/{adapter.rs (core_definition), type_map.rs}` ·
`crates/research-tool/src/lib.rs` (`run_with` dispatch) · `crates/testkit/tests/suite/p01_storage_identity.rs`.

### Files
New: `crates/core/src/domain/{dimension_guide.rs, illustration.rs}`, `crates/core/src/services/dimension_guide.rs`,
`crates/research-tool/src/guide.rs`, `crates/testkit/tests/suite/illustrator/{mod.rs, id2_guide.rs}`. Edited:
`crates/core/src/{domain/mod.rs, services/mod.rs, ports/store.rs, error.rs}`, `crates/infra/src/sqlite/{ensure.rs,
store.rs}` (+ the store impl file of the new methods), `crates/integrations/src/commerce/shopify/adapter.rs`,
`crates/research-tool/src/lib.rs`, `crates/testkit/tests/suite/{main.rs, p01_storage_identity.rs}`,
`crates/testkit/src/fake_commerce.rs` (its dimension definitions carry the declaration).

### Core mechanisms (the only functions with unit tests)
The guide service's validation (IS6) · the guide-line spec validation (DI2.1).

### Ordered tasks
1. Domain types (§4.2) with serde as §5 DI2.1; errors (§4.2) with their codes.
2. `ensure_illustrator_tables` (§4.4, without the ID4 rows), called beside `ensure_live_columns`; p01's table list.
3. Store methods (one transaction per mutation); `DimensionGuideService` per IS6, returning the whole guide.
4. Adapter: `unit_lengths_dmm` on `dimension` definitions (DI1.1); `DimensionGuideService::fields()` lists eligible
   definitions (DI1.2) with key, label and the units' names; the fake commerce adapter's dimension definitions gain
   the declaration.
5. `guide-set` / `guide-show` (IS7, §4.7) in `psm-research`.
6. Tests.

### Criteria (6 criteria, 18 rows)
Boundary: the full App built by testkit (`TestApp`, fake commerce) calling `DimensionGuideService` through the
App's handles; the adapter's `core_definition` through the Shopify adapter's public schema read with recorded
definitions (as `p12_shopify_adapter` does); the tool through `psm_research_tool::run_with` on a temp data dir.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| ID2·C1(a) | store open | a fresh data dir; then the same dir opened a second time | the six tables of §4.4 (no ID4 rows) exist with those columns; the second open changes nothing and fails nothing | §4.4, master plan §3 (data) |
| ID2·C1(b) | `p01_storage_identity` tripwire | the expected table list | contains the six new tables; the test passes | §4.4 |
| ID2·C2(a) | Shopify `core_definition` | recorded definitions of type `dimension`, `volume`, `weight` | only `dimension` carries `validations.unit_lengths_dmm` = {MILLIMETERS 10, CENTIMETERS 100, METERS 10000, INCHES 254, FEET 3048, YARDS 9144} | DI1.1, MC-DI1 |
| ID2·C2(b) | `DimensionGuideService::fields` | the fake shop with `custom.width` (dimension), `custom.volume` (volume), `custom.designer` (text) | exactly `custom.width`, with its label and unit names | DI1.2, 08D §5.1 |
| ID2·C3(a) | `dimension_add` | item type "Dining chairs": `custom.width`; then `custom.width` again; then `custom.designer` | added (required, no label/hint); then `invalid_value` naming the duplicate; then `not_a_dimension_field` | IS6, 08D §5.1 |
| ID2·C3(b) | `dimension_update`, `dimensions_reorder` | label "Seat height", hint "Floor to seat top", required false; reorder [b, a] | stored and returned in that order | IS6 |
| ID2·C3(c) | `dimension_usage`, `dimension_remove` | a dimension used by lines in 2 views | usage lists the 2 views; remove deletes the dimension and both lines in one write | IS6 |
| ID2·C4(a) | `view_add` | "Front" with the container of `shoot_no` 1 of the item type's template; then a container of another template | the view with **two lines**: dimension 1 extent bottom row 0 straight, dimension 2 extent right row 0 straight; then `view_source_invalid` | IS6, 08D §5.2–§5.3 |
| ID2·C4(b) | `view_add` detail, `view_update`, `views_reorder` | "Back detail" with `detail_of` = Front and the same container; rename; reorder | stored; detail view in its own position; `container_id` may be `None` (stored, never drawn) | IS6, 08D §5.2 |
| ID2·C4(c) | `view_remove` | a view with illustrations in 2 sessions | the view, its lines, its reference drawing and the illustrations of that view in both sessions are gone | master plan §6 |
| ID2·C5(a) | `line_set` | `{"rule": "spots", "a": {"spot": "front left corner of the seat"}, "b": {"spot": "front right corner of the seat"}}` without `direction`; then with `b` = `"floor"` | direction `aligned`; then `straight` (defaults) | IS6, 08D §5.3 |
| ID2·C5(b) | `line_set` | `aligned` on an `extent` line; `at` 1.5; `nth` 0; two `floor` ends; the same dimension a second time in the view | `invalid_value` each; the last `dimension_already_in_view` | DI2.1, IS6 |
| ID2·C5(c) | `line_remove` | a line | gone; the other lines of the view keep their positions | IS6 |
| ID2·C6(a) | `psm-research guide-set` | a guide file with 2 dimensions and views Front (shot 1, extent bottom, extent right) and Side (shot 2, gap outermost at 0.10 bottom) | exit 0; `guide-show` prints the same guide; the store holds exactly it | IS7, §4.7 |
| ID2·C6(b) | `guide-set` | the same file with an unknown key; then with shot 9 (no such container) | exit 1, the message names the key / the shot; the store is unchanged (whole file refused) | IS7 |
| ID2·C6(c) | `guide-set` | a second file for the same item type | replaces dimensions, views and lines of that item type only; another item type's guide unchanged | IS7 |
| ID2·C6(d) | `DimensionGuideService::get` | an item type with no guide | an empty guide (no error) | 08D §5 |
| ID2·C6(e) | guide reads | a dimension whose field no longer exists in the shop | still listed, flagged `field_missing: true` | 08D §5.1 (tolerant) |

### Delegated choices
Store method names · whether `fields()` caches · the JSON column encoding of `spec`.

### Notes
- Every mutation returns the whole guide (the ID3 screen re-renders from it).

### Unit test commands
`cargo test -p psm-core --lib dimension_guide` · `cargo test -p psm-testkit --test suite illustrator::id2_guide::
p01_storage_identity:: p12_shopify_adapter::` · `cargo test -p psm-research-tool` · `cargo clippy --workspace
--all-targets -- -D warnings`

## Unit 2 — Settings slot, image-edit port and adapter, check and spots calls, fakes, prices

**Unit id:** `ID2·U2` · **Rows:** ID2·C7–C12 · **Changes app files:** yes (settings file, settings patch)

### Goal
`IllustratorSettings` and the `illustrator` slot (§4.5), `integration.dimension_illustrations_key` stored, the
`ImageEditProvider` port, `OpenAiImages`, `CallRequest::ImageEdit` / `Answer::Image` in the gateway, `Stage::{Style,
Check, Spots}`, `ModelRequest.drawings`, the check and spots schemas, `FakeImageEdit`, price rows, IMG.

### Read first
Master plan §4.3, §4.5, §5 IMG · `crates/research/src/{ports.rs, gateway.rs, images.rs, files.rs, domain.rs,
config.rs, rules/cost.rs, fakes.rs, adapters/mod.rs, adapters/http.rs, adapters/openai/{adapter.rs, usage.rs,
schema.rs}}` · `crates/research/tests/engine/{harness.rs, adapter_openai.rs, gateway.rs}` ·
`crates/core/src/services/settings.rs` (allowlist, slot patch) · `crates/integrations/src/lib.rs` (the rebuild
comparison, `build_research`) · spike `style.sh`, `compare.py`, `detail.py` · fixtures `responses/*.style.json`,
`checks.json`, `spots/`.

### Files
New: `crates/research/src/illustrator/{mod.rs, config.rs, images.rs}`, `crates/research/src/adapters/openai/
images.rs`, `crates/research/tests/engine/id2_calls.rs`. Edited: `crates/research/{Cargo.toml (+ psm-illustrate),
src/lib.rs, src/ports.rs, src/gateway.rs, src/images.rs, src/domain.rs, src/rules/cost.rs, src/fakes.rs,
src/service.rs, src/adapters/mod.rs, src/adapters/openai/{mod.rs, adapter.rs, schema.rs}}`, every `ModelRequest`
construction (`drawings: Vec::new()`), every `ResearchDeps` construction (incl. `crates/integrations/src/lib.rs`),
`crates/research/tests/engine/{harness.rs, main.rs}`, `crates/infra/src/settings_file.rs` (`illustrator`,
`dimension_illustrations_key`), `crates/core/src/services/settings.rs`, `crates/integrations/src/lib.rs` (rebuild
comparison nulls `illustrator`).

### Core mechanisms (the only functions with unit tests)
`IllustratorSettings::{from_slot, validate}` · the image-edit usage mapping.

### Ordered tasks
1. `IllustratorSettings` (§4.5): defaults, tolerant `from_slot`, `validate` (quality ∈ low/medium/high, efforts as
   research, `max_corrections` 0–20, `quiet_seconds` 0–600, ≤ 3 examples, blank model refused, prices as research's
   `PriceRow`). The slot patched field by field; a save never rebuilds the App.
2. `IntegrationSettings.dimension_illustrations_key` (serde default `""`); a save equal to `condition_photos_key` is
   refused `invalid_value`.
3. Ports, `Stage`, `CallRequest::ImageEdit`, `Answer::Image`, `Providers.image`; the gateway treats `ImageEdit` like
   `Model` (record before send, eligibility re-check of the photo, outbound row for the photo, cost after);
   `next_call` treats the three stages like `Decide`.
4. IMG: `ResearchImages::render_whole`, `ResearchImage::crop_of`, `DrawingImage` (writes a JPEG into the research
   file store and names it by sha); the OpenAI model adapter adds each `drawings[]` file as an `input_image` data URL
   after `images`, and `schema_for` answers the check / spots schemas.
5. `OpenAiImages`: multipart per spike `style.sh` (`model`, `prompt`, `image[]` = photo then examples, `output_format`
   png, `quality`, `size` auto, `n` 1), parse `data[0].b64_json`, usage → `input_token` (= `usage.input_tokens`) and
   `output_token` (= `usage.output_tokens`); the recorded exchange replaces every `b64_json` with `{"image_sha256"}`.
   `adapters::build` makes it when a model key exists.
6. `FakeImageEdit` (reply with a PNG and a usage; fault; requests seen). Harness: `illustrator_settings`, `cutout`.
7. Tests.

### Criteria (6 criteria, 19 rows)
Boundary: the research engine harness (`crates/research/tests/engine/`, fakes, temp data dir) for C8–C12; the
App (testkit) for C7's save path. Costs in micro-USD (`rules::cost`).
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| ID2·C7(a) | `IllustratorSettings::default()` + JSON | — | the §4.5 defaults field by field | §4.5, 08D §5.5 |
| ID2·C7(b) | `from_slot`, `validate` | `{"max_corrections": "five", "auto": false}`; then quality "ultra", `max_corrections` 21, four examples, model "" | `auto` false, the rest default; then each refused naming its field | §4.5 |
| ID2·C7(c) | `settings_save` (App) | `{"illustrator": {"auto": false}}` then `{"illustrator": {"needs_approval": false}}` | the slot holds both fields; the App was not rebuilt (same research handle) | §4.5 |
| ID2·C7(d) | `settings_save` (App) | `integration.dimension_illustrations_key` "custom.test_illustration_drawings"; then equal to `condition_photos_key` | stored and read back; then `invalid_value` | §4.5, 08D §10 |
| ID2·C8(a) | `OpenAiImages` request | a style request: research copy JPEG, one example sha, prompt `style_prompt(...)`, model gpt-image-2, quality medium (a recording HTTP seam) | POST `IMAGES_EDITS_URL`, multipart fields `model`, `prompt`, `output_format`=png, `quality`=medium, `size`=auto, `n`=1 and two `image[]` parts (photo first) | rule 17 (spike `style.sh`), IMG.2 |
| ID2·C8(b) | `OpenAiImages` reply | `responses/sideboard_front.style.json` with `b64_json` set to base64 of `drawings/sideboard_front.png` | `png` = that file's bytes; usage `input_token` 1688, `output_token` 2058; `Exchange.response` holds `{"image_sha256": <sha of the PNG>}` and no base64 | IMG.5, rule 17 |
| ID2·C8(c) | `OpenAiImages` reply | an HTTP 400 body; a 200 with `data: []` | `CallFailure` with the provider's text; `CallFailure` "the answer had no image" | DI3.5 |
| ID2·C9(a) | OpenAI model adapter, check | `ModelRequest` stage `check`, `images` [research copy], `drawings` [sha] | the body's `input` = text "Image 1: the photo. Image 2: the drawing." then the photo then the drawing as `input_image` data URLs; `text.format` = strict `json_schema` named `drawing_check` = `check_schema()` | IMG.3, DI3.2, rule 17 (`compare.py`) |
| ID2·C9(b) | OpenAI model adapter, spots | stage `spots`, `images` [], `drawings` [sha], input `spots_input_text(names)` | one `input_image` (the drawing); schema named `points` = `spots_schema()` | IMG.3, DI4, rule 17 (`detail.py`) |
| ID2·C10(a) | `CallGateway::call` `ImageEdit` | an eligible photo's research copy, `FakeImageEdit` replying with `sideboard_front`'s PNG and usage | call record written before the send (stage `style`), one outbound row for the photo, request record shows the photo and example shas only; `Answer::Image`; cost **75 244** µUSD (1688 × $8 + 2058 × $30 per million) | IMG.5, HD4, MC-A8, M-DI6 |
| ID2·C10(b) | `CallGateway::call` check | `FakeModel` scripted with `checks.json` `sideboard_front` (usage 2660 / 57) | cost **2 945** µUSD (2660 × $1 + 57 × $5 per million, `gpt-6.1-terra`); one outbound row (the photo), none for the drawing; request record shows `{"drawing_sha256": …}` | IMG.4, MC-A8 |
| ID2·C10(c) | `CallGateway::call` `ImageEdit` | the photo's session deleted between render and call | refused before the send; no outbound row | IMG.1, MC-A5, M-DI6 |
| ID2·C11(a) | `rules::cost::next_call` | stages `style`, `check`, `spots` with run cost below / at the cap | `Call` below; `EndAtCap` at the cap | DI5.5 |
| ID2·C11(b) | the start snapshot | default settings | the price table holds the two `gpt-image-2` rows and its fallback; stages `style`, `check`, `spots` with §4.5's models | DI5.3, §4.5 |
| ID2·C11(c) | `call_cost` | an image-edit call with no usage | the fallback **100 000** µUSD | MC-A8, §4.5 |
| ID2·C12(a) | research export | a finished run with a style, a check and a spots call | the export lists the three calls with stage, model, cost; no image bytes | MC-A9, 08D §5.5, M-DI6 |
| ID2·C12(b) | `FakeImageEdit` | scripted `fault_for` the next call | the gateway records the failure and returns the run-failed outcome | DI3.5 (fault seam) |
| ID2·C12(c) | `Stage::parse`, `Stage::ALL` | "style", "check", "spots" | parsed; none in `ALL` (research stage lists unchanged) | §4.3 |
| ID2·C12(d) | `adapters::build` | model provider OpenAI (no key set); another provider | `Providers.image` is `Some(OpenAiImages)` and no secret is read; `None` — the key is read at the call (amended by the orchestrator 2026-12-07: building runs at app open, which reads no Keychain secret, P50 C5(e)) | §4.3 |

### Delegated choices
The multipart part order beyond "photo first" · how `Answer::Image` carries the PNG (bytes or a stored sha).

### Notes
- C10(b)'s cost: ceil(2660 × 1 000 000 / 10⁶ + 57 × 5 000 000 / 10⁶) = 2660 + 285 = 2 945.

### Unit test commands
`cargo test -p psm-research --lib illustrator::` · `cargo test -p psm-research --test engine id2_calls::
adapter_openai:: gateway::` · `cargo test -p psm-testkit --test suite illustrator::` · `cargo clippy --workspace
--all-targets -- -D warnings`

## Unit 3 — The run: trigger, start, stages, fallbacks, spots, resume

**Unit id:** `ID2·U3` · **Rows:** ID2·C13–C20 · **Changes app files:** no (research crate only)

### Goal
`illustrator::{trigger, run, place, files}` per DI5.1–DI5.5, DI3, DI4, CL, IMG; `RunTrigger::Illustrate`; start order;
the units and their commits.

### Read first
Master plan §5 DI3, DI4, DI5.1–DI5.5, CL, IMG · `crates/research/src/{runs.rs (tick, start, session_changed),
rules/run_rules.rs, job.rs, gateway.rs (close_open_calls), images.rs (source, render), store.rs}` ·
`crates/research/tests/engine/{harness.rs, resume.rs, w2_writer_run.rs}` · `crates/core/src/services/
template_placement.rs` (`session_view`).

### Files
New: `crates/research/src/illustrator/{trigger.rs, run.rs, place.rs, files.rs}`, `crates/research/tests/engine/
id2_runs.rs`. Edited: `crates/research/src/{illustrator/mod.rs, domain.rs, runs.rs, rules/run_rules.rs, job.rs,
service.rs, store.rs}`, `crates/research/tests/engine/{harness.rs, main.rs}`.

### Core mechanisms (the only functions with unit tests)
`run_rules::{may_start, start_order}` with `Illustrate` · the view-outcome precedence (DI3.7) · the quiet-timer rule.

### Ordered tasks
1. `RunTrigger::Illustrate`; `may_start` / `start_order` (DI5.3); the snapshot (DI5.3).
2. Trigger scan (DI5.2) inside the runner turn; one run per (item, photo) (DI5.1).
3. Units (DI5.4): cutout → style → clear → backstop → check → retry → spots → result; gates per call (DI5.5);
   fallbacks (DI3.5, DI3.6, DI4); outcomes (DI3.7); files; event; log lines (§4.8).
4. Tests. The harness's session: item type "Dining chairs", template with containers shot 1 and 2, a guide (via the
   store) Front (shot 1: extent bottom `custom.width`, extent right `custom.height`) and Side (shot 2: spots
   "top of the seat at its front edge" → floor, `custom.seat_height`); fixture photos as adjusted previews; values
   width "45" cm, height "80" cm, seat height "45.5" cm; `FakeImageEdit` replays `drawings/<name>.png` with its style
   usage; `FakeModel` replays `checks.json[<name>]` and `responses/spots/<name>.json`; `FakeCutout` = the drawing's
   silhouette scaled to the research copy (unless the row says otherwise).

### Criteria (8 criteria, 26 rows)
Boundary: the research engine harness: `Harness::tick(ms)` runs the runner turn and the jobs; state read from the
store and the files; calls from the fakes' `requests()` and `research_calls`.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| ID2·C13(a) | trigger | shot 1's photo gets its adjusted preview; tick at +0.5 s, then +1.1 s | nothing queued at 0.5 s; one `illustrate` run (kind `draw`, that photo) at 1.1 s | DI5.2, M-DI4 |
| ID2·C13(b) | trigger | the same photo, ticks continue; a new preview generation of that photo; a composition change | still exactly one run for (item, photo) | DI5.1, DI5.2, 08D §6.2 |
| ID2·C13(c) | trigger | `auto` false; an item type with no guide; a view whose `container_id` is `None` | no run queued in each case | DI5.2, 08D §6.1 |
| ID2·C13(d) | trigger | the photo has no adjusted preview yet (only the camera preview) | nothing queued until the adjusted preview exists | DI5.2, MC-A5 |
| ID2·C14(a) | `may_start` / `start_order` | a research run running; an illustrate run and a research run waiting | the illustrate run waits; when the research run ends it starts before the waiting research run | DI5.3 |
| ID2·C14(b) | start | research prerequisites unmet (no search key) and today's spend over the day limit | the illustrate run starts (and falls back per call, C18) | DI5.3, HD5 |
| ID2·C15(a) | full styled run | shot 1 = `sideboard_front` | calls in order: `style` (1), `check` (1); no `spots` call (Front has no spots line); one `illustration_drawings` row (`source` styled, `check` passed); Front's illustration `to_check`, `approved` false, a WebP file at `<data>/illustrations/<sha[0..2]>/<sha>.webp`; `IllustrationsChanged` emitted once after the commit | DI5.4, DI3.7, M-DI1 |
| ID2·C15(b) | the WebP | C15(a)'s file decoded | long edge 1600; the stored `values_snapshot` = width "45" / height "80"; geometry has both lines origin `rule` within 1 % of `expected.json` (`sideboard_front` extent, scaled) | DI1, DI2.9, M-DI3 |
| ID2·C15(c) | style input | C15(a)'s style request | the photo part is the research copy cropped to the cut-out box + 8 %, long edge ≤ 1536; the call record shows its sha and one outbound row for the photo | IMG.2, HD4 |
| ID2·C16(a) | retry | shot 1 = `sideboard_side` (check: one extra part), second check scripted `sideboard_front`'s pass | calls `style`, `check`, `style`, `check`; the second style prompt = `style_prompt(instruction, Some("Vertical handle on the visible panel"))`; outcome `to_check`, `other_sha` = attempt 1 | DI3.4, M-DI2 |
| ID2·C16(b) | findings twice | the tampered drawing (made by the test) for both attempts, check = `sideboard_front_TAMPERED` twice | 2 style + 2 check calls; `needs_check`, reason "Right front leg is missing.; Right rear leg is only partially drawn."; both attempts kept | DI3.4, M-DI2, HD2 |
| ID2·C17(a) | backstop | drawing `dchairA_main` with `FakeCutout` = `table_main`'s silhouette | one `style` call, **no** `check` call; `needs_check`, reason "The drawing's shape differs from the photo"; `iou` stored < 0.5 | DI3.3, 08D E5 |
| ID2·C17(b) | backstop skipped | `FakeCutout::failing` with a styled drawing | the check runs; outcome by the check (passed → `to_check`) | DI3.3, IMG.2 (whole frame sent) |
| ID2·C18(a) | fallback, no key | no model key | zero calls; a code drawing (`source` code, `check` not_checked); views `to_check`, reason "Drawn without style — no key" | DI3.5, HD5, M-DI6 |
| ID2·C18(b) | fallback, offline / day limit | gateway `HoldOffline` (the harness's offline wait); today's spend at the day limit | code drawing each; reasons "Drawn without style — offline", "… — day limit"; no call sent | DI3.5, DI5.5 |
| ID2·C18(c) | fallback, style failed | `FakeImageEdit` fault "server error" | one failed `style` call recorded; code drawing; reason "Drawn without style — the style call failed: server error" | DI3.5 |
| ID2·C18(d) | nothing | `FakeCutout::failing` and no model key | the run ends `failed`; views `failed`, reason "The piece could not be cut out of the photo" | DI3.5 |
| ID2·C18(e) | check cannot run | `max_cost_per_run` "0.05": the style call (75 244 µUSD) reaches the run's cap; then, separately, the check answer scripted as a fault | no check sent, `needs_check`, reason "The drawing could not be checked: cost limit"; then one failed check call, `needs_check`, reason "The drawing could not be checked: <fault text>"; no retry in either | DI3.6, DI5.5, HD2 |
| ID2·C19(a) | spots | shot 2 = `dchairA_side`, Side's spots line, recorded spots answer | one `spots` call with text `spots_input_text(["top of the seat at its front edge"])`; the line origin `model`; Side `to_check`, label "45.5 cm" | DI4, DI2.5, M-DI3 |
| ID2·C19(b) | spots not found | the answer with `found` false | Side `needs_points`, reason "Show where "top of the seat at its front edge" is" | DI4, 08D §7.1 |
| ID2·C19(c) | spots cannot run | no model key (code drawing) | no spots call; Side `needs_points` (precedence over `to_check`) | DI4, DI3.7 |
| ID2·C19(d) | shared photo | Front and a detail view on the same container (shot 1) | one run, one style call, one drawing row; two illustrations | DI5.1, 08D §6.7 |
| ID2·C20(a) | resume | the process is killed after `style:1` committed (`kill_when`), then `restart` and tick | no second `style` call; the run continues at `check:1` and ends like C15(a) | DI5.4, MA14 |
| ID2·C20(b) | resume | killed during the `check:1` send (open call) | after restart the open call is closed as failed by `close_open_calls`; the check is sent once more; one result | DI5.4 |
| ID2·C20(c) | run end | C15(a)'s run row | `finished`, trigger `illustrate`, snapshot `illustrator` = {photo_id, kind "draw", note null} | DI5.1 |
| ID2·C20(d) | log | C15(a) | log lines `illustrator.queued`, `.started`, `.stage` per stage, `.delivered` in order; no key text in any line | §4.8, 08B MC-A11 |

### Delegated choices
Where in the runner turn the scan runs · the stage-trace step texts · the exact code-drawing reason wording beyond
"Drawn without style — <reason>" (design §2).

### Notes
- The size of the fixtures' photos (1024) is below 2048; `render_whole` never scales up.

### Unit test commands
`cargo test -p psm-research --lib illustrator:: rules::run_rules` · `cargo test -p psm-research --test engine
id2_runs:: resume::` · `cargo clippy -p psm-research --all-targets -- -D warnings`

## Unit 4 — After the run: values, out of date, actions, corrections, keep as guide, deletion

**Unit id:** `ID2·U4` · **Rows:** ID2·C21–C28 · **Changes app files:** yes (session delete, retention)

### Goal
DI5.6–DI5.8, IS2–IS5, KG, DI1.3, DI1.5 as `IllustratorApi` methods; `illustrator::{actions, files (GuideFiles)}`.

### Read first
Master plan §5 DI1.3, DI1.5, DI5.6–DI5.8, IS, KG · `crates/core/src/services/storage/session_delete.rs`,
`crates/core/src/services/storage.rs` (`clear_item`) · `crates/research/src/{retention.rs, api.rs}` ·
`crates/core/src/domain/attribute.rs` (`Value`, `ai_status`).

### Files
New: `crates/research/src/illustrator/{api.rs, actions.rs}` (+ impl in `api_impl.rs`), `crates/research/tests/engine/
id2_after.rs`, `crates/testkit/tests/suite/illustrator/id2_delete.rs`. Edited: `crates/research/src/{illustrator/
{mod.rs, run.rs, files.rs}, api_impl.rs, runs.rs}`, `crates/core/src/services/{storage/session_delete.rs,
storage.rs}`, `crates/infra/src/sqlite/` (the delete rows), `crates/testkit/tests/suite/illustrator/mod.rs`.

### Core mechanisms (the only functions with unit tests)
The correction count per local day · the value-snapshot comparison.

### Ordered tasks
1. Value redraw (DI5.7) on the session events; field rules DI1.3, DI1.5.
2. Source change (DI5.6).
3. `IllustratorApi`: approve, unapprove, remove, draw, redraw, cancel, use other attempt, points set/reset, send back,
   keep as guide, render, list (IS1 data; the DTO is U5's).
4. KG: `GuideFiles`, references, render; deletion and retention (KG.3).
5. Tests.

### Criteria (8 criteria, 25 rows)
Boundary: the research engine harness with a delivered illustration from C15(a) / C19(a) as the start state; KG.3 on
the App (testkit).
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| ID2·C21(a) | value event | Front `to_check` and approved; width changed "45" → "50" | within one tick: a new `webp_sha`; snapshot width "50"; label "50 cm"; **zero** new calls; `approved` still true; log `illustrator.redrawn … reason=values calls=0` | DI5.7, M-DI4, 08D §6.5 |
| ID2·C21(b) | value event | width row `ai_status` `cleared`; then no row | the width line is not drawn (the WebP has one line); the height line stays | DI1.3, 08D §5.4 |
| ID2·C21(c) | value event | height `{"value": "80", "unit": "FURLONGS"}` (no declared length) | the height line drawn without a number; reason "unknown unit" | DI1.5 |
| ID2·C21(d) | value event | a value in INCHES "47.25" | label "120 cm" | DI1.4, MC-DI1 |
| ID2·C21(e) | value event | an event that changes no shown value | no new `webp_sha`, no event | DI5.7 |
| ID2·C22(a) | source change | shot 1's photo replaced by another photo in the container | Front `out_of_date`, `approved` false, `human_points` empty; the old WebP kept; then (auto) a new `draw` run for the new photo after the quiet period | DI5.6, M-DI4, 08D §6.6 |
| ID2·C22(b) | source change | the photo moved out (container empty) | `out_of_date`; no run | DI5.6 |
| ID2·C22(c) | same photo | the photo's composition changed | nothing changes | 08D §6.2 |
| ID2·C23(a) | approve / unapprove | approve on `to_check`, on `needs_check`, on `needs_points`, on `out_of_date`; unapprove on a not-approved one | approved; approved; `illustration_action_refused` ×2; `illustration_action_refused` | IS2, HD2 |
| ID2·C23(b) | remove, draw | remove Front; tick past the quiet period; `draw` | `removed`, WebP dropped, no run; `draw` queues kind `place` (the photo has a drawing) and Front returns with a state | IS4 |
| ID2·C23(c) | redraw, cancel | Side with human points; redraw; cancel while queued | a `draw` run; human points kept; cancel ends the run `cancelled`, the previous WebP stays | IS4, DI2.7 |
| ID2·C24(a) | points set | Side `needs_points`; set "top of the seat…" line a = (0.7, 0.41), b = (0.7, 0.92) | origin `human`; Side `to_check`; a new WebP, zero calls, log `reason=points` | IS5, HD3, M-DI3 |
| ID2·C24(b) | human points survive | then a value change, a redraw, a correction run | the line keeps those ends (origin `human`) after each | DI2.7, HD3 |
| ID2·C24(c) | points reset | reset that line | origin back to `model` (the stored answer) | IS5 |
| ID2·C25(a) | use other attempt | C16(b)'s `needs_check` drawing | `drawing_sha` ↔ `other_sha` swapped; a `place` run with only a spots call if needed (none for Front); the WebP shows attempt 1; state `needs_check` | IS3 |
| ID2·C25(b) | use other attempt | a drawing with no other attempt | `illustration_action_refused` | IS3 |
| ID2·C26(a) | send back | note "the left armrest is missing" | a `correct` run; its style prompt = `style_prompt(instruction, Some("the left armrest is missing"))`; the call record holds the note; numbers unchanged | DI5.8, HD1, M-DI6 |
| ID2·C26(b) | send back limit | `max_corrections` 2; three send backs on the same day; then one after local midnight | two runs; the third `correction_limit`; the next day's accepted | DI5.8, 08D §7.3 |
| ID2·C26(c) | send back | a blank note | `invalid_value`, no run | DI5.8 |
| ID2·C27(a) | keep as guide | Front `to_check`; no reference yet | a WebP under `<data>/dimension_guide/…`; `dimension_guide_references` row with geometry and no label; the guide shows it | KG.1, M-DI7 |
| ID2·C27(b) | keep as guide | again with `replace` false; then true | `NeedsConfirm {kept_at}` and nothing changed; then replaced (new sha, new `kept_at`) | KG.1, 08D §8 |
| ID2·C27(c) | render | `illustration_render(Front, highlight = width line, numbers false)` | a WebP path; decoded, the width line in the highlight colour, no text | KG.2, 08D §8 |
| ID2·C28(a) | session delete (App) | a session with two illustrations, a kept reference | the session's `illustrations` and `illustration_drawings` rows and their files are gone; the reference row and its `GuideFiles` file stay | KG.3, M-DI7 |
| ID2·C28(b) | retention (App) | `clear_item` of the item | as C28(a) for the item's sessions | KG.3, 10F |
| ID2·C28(c) | shared file | two illustrations referencing the same drawing file, one session deleted | the file stays while referenced | KG.3 |

### Delegated choices
Whether `cancel` reuses research's cancel path · the render file's location (a temp folder under the data dir) ·
redraw debounce inside one tick.

### Notes
- C21(a)'s "within one tick" is the 08D "within a second" target: the runner turns every second.

### Unit test commands
`cargo test -p psm-research --lib illustrator::` · `cargo test -p psm-research --test engine id2_after::` · `cargo
test -p psm-testkit --test suite illustrator:: a17_delete_session:: p62_retention_after_publish::` · `cargo clippy
--workspace --all-targets -- -D warnings`

## Unit 5 — Commands, event, wiring, simple strip

**Unit id:** `ID2·U5` · **Rows:** ID2·C29–C33 · **Changes app files:** yes

### Goal
§4.6 commands and DTOs, `AppEvent::IllustrationsChanged`, `AppHandles::illustrator`, the wiring of the cut-out
(`VisionCutout` on macOS, `ResearchTestSeams.cutout` in tests) and of value events, the asset scope, a simple strip.

### Read first
Master plan §4.6, §5 IS1, IS8 · `crates/integrations/src/lib.rs` (`ResearchWiring`, `ResearchObserver`,
`build_research`, `ResearchTestSeams`, `AppHandles`) · `apps/desktop/src-tauri/src/{lib.rs (specta_builder, asset
scope), commands/writer.rs, commands/research.rs}` · `apps/desktop/src/services/{events.ts, research.ts}` ·
`apps/desktop/src/features/workspace/` (the Condition section; how research cards render) · design page
`docs/intention/evidence/design/08D_dimension_illustrator.html` (the strip).

### Files
New: `apps/desktop/src-tauri/src/commands/{dimension_guide.rs, illustrations.rs}`, `apps/desktop/src/services/
{illustrations.ts, dimensionGuide.ts}`, `apps/desktop/src/features/workspace/{DimensionsStrip.tsx,
useIllustrations.ts, __tests__/id2_dimensions_strip.test.tsx}`, `crates/testkit/tests/suite/illustrator/
id2_commands.rs`. Edited: `crates/core/src/events.rs`, `crates/integrations/src/lib.rs`, `apps/desktop/src-tauri/src/
{lib.rs, commands/mod.rs}`, `apps/desktop/src/services/{bindings.ts (generated), events.ts}`,
`apps/desktop/src/features/workspace/PhotoPanel.tsx` (the strip below the Condition section), `crates/testkit/tests/suite/illustrator/mod.rs`. Guide: `docs/guide/02_architecture.md`
(§Dimension illustrator: guide, illustrations, runs, events, commands), `docs/guide/04_change_impact.md` (rows: guide
tables, the `illustrator` slot, image-edit calls), `docs/guide/03_rules_and_principles.md` (one rule: numbers come only
from fields; the illustrator never writes a value).

### Core mechanisms (the only functions with unit tests)
None beyond the earlier units.

### Ordered tasks
1. `AppEvent::IllustrationsChanged {session_id}` (desktop event `illustrations_changed`); research emits it (IS8).
2. Wiring: `ResearchDeps.cutout` (`VisionCutout` on macOS; `ResearchTestSeams.cutout`); the observer forwards value
   events (DI5.7); `AppHandles::illustrator`.
3. Commands (§4.6) with DTOs; `research_unavailable` when the engine is absent; bindings regenerated.
4. Asset scope for `illustrations/` and `dimension_guide/`.
5. `DimensionsStrip` below Condition: shown only when the list is non-empty; one card per view with the view name,
   the shot ("waiting for shot n"), the state's words, the drawing (asset URL), Approve / Remove / Redraw where §7.1
   allows them; it reloads on `illustrations_changed`.
6. Tests; guide files.

### Criteria (5 criteria, 15 rows)
Boundary: the App (testkit) for C29–C31 through the command functions' service calls; the frontend with Vitest and
Testing Library (services mocked at the `services/illustrations.ts` boundary) for C32–C33.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| ID2·C29(a) | `illustrations_list` (App) | a session whose item type has Front (shot 1) and Side (shot 2); only shot 1 delivered | two cards in guide order: Front {state `to_check`, shot 1, webp path}, Side {state `waiting`, shot 2, no path}; `needs_approval` true | IS1, 08D §7.1 |
| ID2·C29(b) | `illustrations_list` | a run for shot 2 queued; a session with no guide view | Side `drawing`; an empty list | IS1 |
| ID2·C29(c) | every §4.6 command (desktop crate test module, as `w1_c13c_writer_commands_without_the_engine_answer_research_unavailable` in `apps/desktop/src-tauri/src/lib.rs`) | handles without a research engine | `research_unavailable` for each; a non-research command still answers | §4.6, HD5 |
| ID2·C30(a) | event | C15(a) through the App | exactly one `illustrations_changed {session_id}` after the commit | IS8 |
| ID2·C30(b) | event | approve, then a value change | one event each | IS8 |
| ID2·C31(a) | wiring (App) | a photo placed in shot 1 with an adjusted preview, `App::research_tick` at +1.1 s, the jobs run | an `illustrate` run finished, Front `to_check` (fakes via `ResearchTestSeams` incl. `cutout`) | DI5.2, M-DI1 |
| ID2·C31(b) | wiring (App) | a form save of width (the attributes service) | the WebP redrawn within one `research_tick`, zero calls | DI5.7, M-DI4 |
| ID2·C31(c) | bindings | `cargo test -p psm-desktop export_bindings` | `bindings.ts` contains every §4.6 command and the DTO types; `npm run typecheck` passes | §4.6 |
| ID2·C32(a) | `DimensionsStrip` | list with Front `to_check` + drawing, Side `waiting` shot 2 | the section "Dimensions" below Condition; Front's image; Side "waiting for shot 2" | 08D §7.1 [rule design page] |
| ID2·C32(b) | `DimensionsStrip` | an empty list | the section is not rendered | 08D §7.1 |
| ID2·C32(c) | `DimensionsStrip` | Front `needs_check` with reason "The drawing's shape differs from the photo" | the reason shown on the card | 08D §7.1 |
| ID2·C33(a) | card actions | click Approve on Front | `illustration_approve(Front id)` called once; the card shows the approved mark after the reload | IS2 |
| ID2·C33(b) | card actions | click Remove | a confirm, then `illustration_remove`; on cancel nothing | IS4, 08D §7.1 |
| ID2·C33(c) | card actions | click Redraw on `failed` | `illustration_redraw` called | IS4 |
| ID2·C33(d) | event reload | an `illustrations_changed` for this session; for another session | the list reloads once; no reload | IS8 |

### Delegated choices
Card layout and sizes (the design page is the look; ID3 completes it) · DTO field names beyond §4.6.

### Notes
- The strip is deliberately simple here; ID3 replaces it with the full card set without changing the commands.

### Unit test commands
`cargo test -p psm-testkit --test suite illustrator::` · `cargo test -p psm-desktop export_bindings` · `cd
apps/desktop && npx vitest run src/features/workspace` · `npm run typecheck` · `cargo clippy --workspace --all-targets
-- -D warnings`

## Closing gate (once, after the last unit; replaces the template's closing gate)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` ·
`cd apps/desktop && npm run typecheck` · `npm test`.

## Review mode
The reviewer reads the units in order and runs, once: `cargo test -p psm-research` · `cargo test -p psm-testkit --test
suite illustrator:: p01_storage_identity:: a17_delete_session::` · `cd apps/desktop && npx vitest run
src/features/workspace` · clippy, fmt. The implementer's full-suite stamp stands. Only B1–B4 block. Also check, by
reading: every illustrator call goes through `CallGateway::call` (no direct provider use); the illustrator never writes
`attribute_values`; no run writes or removes `human` points (DI2.7); a needs-check drawing can only become sendable by
Approve; `b64_json` never reaches `research_calls`. Notes go to
`docs/implementation/backlog_illustrator/ID2_guide_runs_strip.md`.

## Manual try-out (the narrative is built from this)
Uses the real model key from Settings → Research. **Each drawing costs about $0.07–0.08** (one image edit plus one
check; a retry doubles it).
1. In Terminal: `cargo run -p psm-research-tool -- guide-set --data-dir "<your data folder>" --item-type "Dining
   chairs" --file <the file the narrative prints>` (Front on shot 1 with width and height; Side on shot 2 with seat
   height).
2. Start the app, open a Dining chairs session, take shot 1 and wait for Capture One's preview.
3. A few seconds later a **Dimensions** strip appears below Condition with "Front"; it draws, then shows the drawing
   with the width and height lines and your numbers.
4. Change the width in the form: the number on the drawing changes at once (no cost).
5. Press **Approve**; then **Redraw** (a new drawing comes, approval needed again); then **Remove**.
6. Settings → Research → the record shows the illustrator's calls and their cost.
Settings screens for the guide come in ID3; until then the guide file is the way to set it.

## Review log
- 2026-12-07 orchestrator (lesson from ID1 re-review): a render row asserts what must **not** appear too (no line-only colour such as the highlight in the drawing when nothing is highlighted), not only that the ink is present.
- 2026-12-07 orchestrator (environment): `id1_clearing::id1_c2b_vision_cutout` fails **inside the Codex sandbox only**
  ("failed to load ANE model"); it passes on the host. An implementer or fix session records that one failure as
  environmental in its stamp and **does not BLOCK** on it; the reviewer runs it on the host. A git `index.lock`
  refusal is also environmental: leave the changes uncommitted, say so, and finish with STATE: DONE.
- 2026-12-07 implementer r1 (codex role, run on Claude Opus 5.5): built U0–U5 (checkpoints f2378ef8, 815f2e93,
  1318c134, 3d5dc818, fd12899c, 484ed092): the readable-lines carry-over; guide and illustration storage, guide service
  and import; the `illustrator` slot, image-edit adapter, check and spots calls, prices; the illustrate run (trigger,
  tier-0 start, units, fallbacks, spots, resume); after the run (value redraws, out of date, card actions, corrections,
  keep as guide, render, deletion and retention); commands, event, wiring and the simple strip. Assumptions: illustrate
  runs are left out of research lists, overview and the writer's busy check; `illustrations_changed` only after a
  commit; the quiet time runs from the change the wiring heard; the illustrator cancels its own runs (no general
  research cancel existed); a WebP or PNG no row references is deleted; renders go to `<data>/illustrations/render/`;
  a `place` run keeps `approved`; corrections count queued and started `correct` runs of the local day; the guide
  commands also answer `research_unavailable` without the engine. Deviations: `reference_render` added to the API (ID3
  needs it; no command yet); `onIllustrationsChanged` is defined in `services/illustrations.ts` and re-exported from
  `events.ts` (workspace tests mock `events.ts` with fixed lists); `TestApp` research fakes gained `image` and `cutout`;
  C27(c) also asserts no highlight colour without a highlighted line (orchestrator lesson above).
- 2026-12-07 implementer r1, closing gate: **plan defect in ID2·C12(d).** "`adapters::build` gives `Providers.image`
  only with a model key" puts a Keychain read in `App::build`. That breaks P50·C5e (`c5e_no_support_does_not_read_
  keychain_secrets`: no Keychain read at start without the camera support) and makes desktop
  `p25_tests::c6a_startup_marker_is_written_before_app_open` hang on a Keychain prompt. The master plan §4.3 does not ask
  for the key condition, and the run's gate already turns "no key" into the code drawing (C18(a)). Proposed row:
  "`Some(OpenAiImages)` whenever the model provider is OpenAI; `None` for another provider; the key is read at the call".
  The fix is one condition in `crates/research/src/adapters/mod.rs` plus the C12(d) test; left as the plan wrote it,
  pending the route. Also in the close: two price-label schema lists gained `dimension_guide_dimensions.label`.
- 2026-12-07 orchestrator: C12(d) defect accepted as the implementer proposed (no semantic change: 08D never asks for
  the key at build; the run's gate already turns "no key" into the code drawing, C18(a)). Row re-worded; the one
  condition in `crates/research/src/adapters/mod.rs` and the C12(d) test applied by the orchestrator. Host runs:
  `psm-research` engine `id2_` 65/65, `adapter_openai` 15/15; `psm-testkit` 1696/1696 (incl. P50 C5(e)); fmt, clippy
  pass. Handoff set DONE; resumed to review.
- 2026-12-07 reviewer r1 (opus): **CHANGES_REQUESTED**, one blocking finding.
  - **Perimeter:** `git diff --stat f2378ef8^ 3f28582a` = 108 paths, equal to the handoff's Files changed; the
    orchestrator's `cd595064` touched only `adapters/mod.rs`, the C12(d) test and docs. Tree clean at `b004e584`.
  - **Checks (Review mode, reviewer run on `b004e584`):** `cargo test -p psm-research` 276 + 405 + 1 pass; suite
    `illustrator:: p01_storage_identity:: a17_delete_session::` 52 pass; workspace vitest 18 files / 114 pass; clippy
    `-D warnings` and fmt clean. The implementer's full-suite stamp plus the orchestrator's host re-run stand.
  - **Verified correct by reading:** every illustrator call goes through `CallGateway::call` (the illustrator uses
    `providers.*` only for `id()` in its gate; `edit`/`call` happen only in `gateway.rs`); the illustrator reads
    `attribute_values` (`place::values_now`) and never writes them; human points are written only by
    `illustration_points_set`/`_reset`, kept by every run on the same photo and dropped only by a source change
    (DI2.7, HD3); `approved` is set only by `illustration_approve`, cleared by draw/correct runs, kept by value redraws
    and `place` runs (DI3.7); the image-edit exchange replaces `data[0].b64_json` with `{"image_sha256"}` before it
    reaches the record, and the request record carries shas only (IMG.5); the DI3.7 precedence, the DI5.5 gate order,
    the retry note, the backstop, the code-drawing reasons, deletion (rows committed, then unreferenced files removed;
    guide rows and files untouched) and the strip's per-state actions match the contracts. H1–H8 and HD6/HD7 hold.
  - **R1-1 (B1, route production) — a run that delivers nothing is queued again on every runner turn.** Probe
    (temporary test appended to `id2_commands.rs`, reverted, checksum-verified): cut-out failing and no key → 8 runner
    turns gave 8 `failed` illustrate runs; with a key and a failing style call → 8 failed runs, 14 recorded style calls,
    $0.10–$0.30 charged per run. Cause: `trigger.rs::scan_session` queues a ready photo with "no drawing"; a failed run
    leaves no drawing and emits `ResearchChanged`, which the wiring forwards as a note. Authority: 08D §6.1 (a run is
    queued when a photo fills a view's container), §7.1 (a failed card waits for **Redraw**), DI5.1/DI5.2, M-DI6/HD4
    (the day budget). Correction: the scan does not auto-queue a photo that already had an `illustrate` run for
    (item, photo) that ended (failed or cancelled), only Draw/Redraw/Send back queue it again; plus one test at the
    trigger boundary (nothing delivered, ticks continue → still one run). Files: `crates/research/src/illustrator/
    trigger.rs`, `crates/research/tests/engine/id2_runs.rs` (or `crates/testkit/tests/suite/illustrator/id2_commands.rs`).
  - **Lesson for the plans:** master plan illustrator §5 DI5.2's "a ready source photo with **no drawing**" lets a
    failed run re-trigger itself; fold to "no earlier `illustrate` run for (item, photo)" (or "no illustration row for
    that photo").
  - Notes: `docs/implementation/backlog_illustrator/ID2_guide_runs_strip.md` (5).
- 2026-12-07 fix r2 (fix 1, Claude Opus 5.5): **R1-1 resolved.** `illustrator/trigger.rs::scan_session` now skips a
  photo that already had any `illustrate` run for (item, photo), whatever its state (queued, running, finished, failed,
  cancelled); only Draw, Redraw or Send back queue it again; a new photo in the container still triggers. Test
  `id2_runs::id2_r1_1_an_ended_run_is_not_queued_again_by_the_trigger` (failed with 9 runs before the change): a failed
  run, 8 noted ticks → one run; Redraw then Cancel, 8 ticks → [failed, cancelled]; Redraw → a third run queued. Runs:
  `cargo test -p psm-research` 276 + 406 + 1 pass; suite `illustrator::` 24 pass; clippy `-D warnings`, fmt,
  typecheck clean. No shared code changed, so no full suite.
- 2026-12-07 reviewer r2 (opus): **APPROVED_WITH_NOTES.** No blocking item left; nothing to triage.
  - **Gate / perimeter:** tracker `IMPLEMENTED` with the fix note; `3a009e4f` touches exactly `illustrator/trigger.rs`,
    `tests/engine/id2_runs.rs` and this plan (Tracker line + Review log), all allowed by R1-1. `3a009e4f..c39cbbd7` adds
    only the fix handoff and the r2 prompt. Tree clean at `c39cbbd7`.
  - **Checks (run once on `c39cbbd7`, as the r2 prompt directs):** `cargo test -p psm-research` 276 + 406 + 1 pass
    (incl. `id2_r1_1_…`); suite `illustrator::` 24 pass; clippy `-D warnings`, fmt, typecheck clean.
  - **R1-1 resolved as its correction said.** `scan_session` skips a photo with any `illustrate` run of the item for that
    photo, whatever its state; `job_of` reads the photo from every ended run (queued snapshot `{illustrator: job}`,
    started snapshot = config with `illustrator` = job, `runs.rs:623`; cancel and fail keep the snapshot). Draw, Redraw,
    Send back, Use other attempt still go through `queue_illustrate` (unchanged). A new photo has no run and still
    triggers (C13, C22 green). The new test's assertions are exact counts/states with `auto` on and a 1 s quiet time
    under 1.1 s ticks, so the old condition would fail it. Consistent with 08D §7.1 (failed waits for Redraw;
    out of date offers Redraw) and M-DI4 ("exactly one run" per source shot).
  - **Lesson (folds R1's):** DI5.2 should read "a ready source photo with no earlier `illustrate` run for (item,
    photo)"; the trigger row should enumerate the run's end states (finished, failed, cancelled).
  - Notes: 2 more in `docs/implementation/backlog_illustrator/ID2_guide_runs_strip.md` (7 open).
