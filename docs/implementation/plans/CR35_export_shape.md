---
phase: CR35_export_shape
title: The exported drawing's shape is a setting, square by default — Settings → Illustrator → Exported shape (1:1 shipped default, 4:5, 3:4, 2:3, 4:3, 3:2, As drawn), long edge 1600 px; the engine fits the whole composed drawing (piece, lines, numbers, border) inside the frame, centred, the rest transparent, never cropped; every composition of a delivered drawing uses the setting and records it; a change recomposes the drawings of unpublished sessions without a call, keeping approval, and never touches a published session; the card and the large view show the frame
difficulty: medium
projection: no
depends_on: [CR34_lengths_in_cm]
blocked_on: none
---
# CR35 — The exported drawing's shape is a setting, square by default (changelog E18; book `08D` §20 rules 1–5)

**Tracker:** APPROVED (2026-12-09, opus: review r1 APPROVED_WITH_NOTES; 31 rows verified at their boundaries, no B1–B4; reviewer filled the Vision-stopped stamp with research/infra/testkit `--no-fail-fast`, all green; 4 notes in `backlog_corrections/CR35_export_shape.md`)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
`master_plan_corrections.md` §5 **ES** (ES1–ES5): (U1) the engine's frame (ES1), the `illustrator.export.shape` setting
and its Settings row (ES2), and every composition of a delivered drawing composing in the setting's shape and recording
it, while the renders stay as drawn (ES3); (U2) a change of the setting recomposes the drawings of unpublished sessions
with no call, approval kept, never a published session or one with a publish under way (ES4); the card and the large
view show the frame (ES5); the guide.
**Not here:** the size of the long edge (1600, unchanged); the style call's `size: auto` (unchanged: the drawing is made
as today, only its composition is framed); the drawings already in the shop (they keep their shape until a recompose
for another reason, book §20 rule 4); Place points and the Keep as guide dialog (they show the drawing, not the export);
what a reference drawing stores (book §20 rule 5); the phone (it shows no drawings); the publish flow; inches; any new
file-size target.

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 2 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR35·C<n>(<row>)`. Tests are named after their row (`cr35_c1a_<slug>`).
- **Open details:** book `08D` §20 (rules 1–5), §5.2 (settings read live), §6 step 5 (a value redraw keeps approval),
  §8 (reference drawings), §18 (published sessions); `master_plan_corrections.md` §5 **ES**, §4.30, §6 v21, §8 v21;
  `master_plan_illustrator.md` §4.1 (`compose.rs`), §4.5 (the settings slot), DI5.7 (as amended by the v21 notes); then
  the smallest option. Record each under **Assumptions** in the Review log.
- §3's Perimeter rule applies. Existing suites stay green unchanged, except these **declared additions** (each listed in
  the handoff): the `ComposeOptions { … }` struct literals of `crates/illustrate/tests/engine/id1_render.rs` (four) and
  `crates/illustrate/src/cli.rs` gain `frame: Frame::AsDrawn` (or `..Default::default()`); the exact column lists of
  `illustrations` in `crates/testkit/tests/suite/p01_storage_identity.rs` (~312–330) and
  `crates/testkit/tests/suite/illustrator/id2_guide.rs` (~160–175) gain `export_shape`; the `IllustratorSettings`
  literal of any settings test that compares the whole slot gains `export`. Any other re-derived test is named in the
  handoff with the reason.
- **CR32's plan check judges every new statement** (`cr32_query_plans`): `export_shape`'s read and write key by
  `(session_id, view_id)` (the table's `UNIQUE(session_id, view_id)` index), as `lines_snapshot`'s do; the publish read
  is the existing `latest_publish`. Nothing is added to its lists.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR35_export_shape.md`.
- **Implementer:** the runner default (Codex; Claude Opus when Codex is out). The plan sets no `implementer:` key.
- **Never in the suite:** the network, Capture One, the shop, a real model. The fakes of the research harness
  (`crates/research/tests/engine/harness.rs`, `id2_runs.rs`'s `Ill`) and `TestApp`.
- **The wide drawing.** Every fixture drawing is square (1254 × 1254: `crates/illustrate/fixtures/drawings/*.png`), so
  as drawn it composes to 1600 × 1600 and a shape row could not tell 1:1 from As drawn. The research rows therefore have
  the style fake answer `wide()`: `sideboard_front` with only its rows 209–1044 kept (1254 × 836; the piece lies in rows
  353–877, `fixtures/expected.json` `sideboard_front.extent`, so it stays whole and the check fake's answer still holds).
  As drawn it composes to 1600 × h with h < 1600. A helper `styled_wide(n)` in the new test file does what
  `Ill::styled(n, "sideboard_front")` does with `wide()` as the style answer.
- **A published session in a fixture** is CR33's: `UPDATE sessions SET published_at=<now>, published_seq=change_seq WHERE
  id=<s>` (`cr33_published.rs` `publish`). **A publish under way** is a confirmed publish item:
  `INSERT OR IGNORE INTO publish_runs(id,integration,created_at,confirmed_at) VALUES (1,'shopify',1,1)` and
  `INSERT INTO publish_items(run_id,session_id,create_item,step) VALUES (1,<s>,0,'upload')` (the columns
  `cr32_clearing.rs` `publish_item` writes, plus `confirmed_at`, which `latest_publish` requires).
- **Changing the setting in a test** is writing the harness's live slot: `*s.h.ill.settings.lock().unwrap() =
  Some(json!({"quiet_seconds": 1, "prices": prices(), "export": {"shape": "4:5"}}))` (as `id2_runs.rs` ~222 does).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The engine's frame; the setting and its Settings row; every composition in the setting's shape, recorded; the renders as drawn (ES1–ES3) | 6 | 22 | yes (engine, research, infra ensure, window settings) |
| U2 | Recompose on change for unpublished sessions; the card and the large view; the guide (ES4, ES5) | 4 | 9 | yes (research; window workspace; guide) |
| **Total** | | **10** | **31** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §5 **ES**, §4.30, §6 v21, §8 v21; §3 (Perimeter rule, Row ids, Data); §5 **PD** (CR33: what
  "published" is and the `session_changes` kinds).
- `master_plan_illustrator.md` §4.1 (`compose.rs`), §4.5, §5 DI5.2, DI5.7, GS.7.
- Book `08D` §20, §5.2, §6 step 5, §8, §18.
- Code: `crates/illustrate/src/{compose.rs, layer.rs (canvas_margin, stacked_rows)}`; `crates/research/src/illustrator/
  {config.rs, place.rs (webp, compose_view, Composed, store_lines_snapshot), actions.rs (recomposed, store_redrawn,
  redraw_lines, redraw_values, replace_points, illustration_render, reference_render, keep_as_guide), run.rs (the result
  unit ~786–868), trigger.rs (IllustratorLive, illustrator_scan, scan_session)}`; `crates/research/src/store.rs`
  (`put_illustration`, `sha_in_use`); `crates/infra/src/sqlite/ensure.rs` (`ensure_guide_set_tables`, `lines_snapshot`);
  `apps/desktop/src/features/settings/IllustratorSection.tsx`; `apps/desktop/src/features/workspace/{DimensionCard.tsx,
  DimensionStage.tsx, workspace.css}`.
- Tests to copy from: `crates/illustrate/tests/engine/id1_render.rs` (`lines()`, `render()`), `ic3_colours.rs`;
  `crates/research/tests/engine/id2_runs.rs` (`Ill`, `ill()`, `styled`, `draw`, `view`, `webp_path`, `calls`,
  `id2_c15b`), `id2_after.rs` (`put`, `value_event`, `logged`, `front_delivered`, `side_delivered`, `id2_c24a`,
  `id2_c27c`), `cr33_published.rs` (`publish`, `item_runs`, `published_seq`); `apps/desktop/src/features/settings/
  __tests__/id3_illustrator_section.test.tsx`; `apps/desktop/src/features/workspace/__tests__/` (`id3_strip`,
  `id3_place_send_keep`).

## What planning found (verified in code on this branch, 2026-12-09, HEAD e1c2f4ae)
- **One engine composition.** `psm_illustrate::compose::compose` (`compose.rs` 21–168) builds the canvas = drawing +
  `canvas_margin` (`layer.rs` 88–95: at least 16 % of the longer side, more with more rows) on every side, sizes the
  output so its long edge is `max_edge` (67–78), resizes with Lanczos3, snaps the house palette, renders the line SVG at
  the same scale (`scale_x`, `scale_y`) and repaints the line pixels with the halo around the label regions (103–166).
  Every pixel of the output comes from that one pass, so a frame applied **after** it (the output placed centred on a
  transparent frame) moves the piece, the lines and the numbers together by construction.
- **Two research composers of a delivered WebP, one funnel.** `place::compose_view` (`place.rs` 821–849) →
  `place::webp` (748–758, `max_edge: 1600`) is called by the run's result (`run.rs` 824, every run kind: `draw`,
  `correct`, `place`) and by `ResearchService::recomposed` (`actions.rs` 202–231), which `redraw_lines` (339),
  `redraw_values` (473) and Place points (`replace_points`) use. `put_webp` is called only at `run.rs` 831 and
  `actions.rs` 228. Two more `place::webp` callers are renders, not exports: `illustration_render` (`actions.rs` 1219–1244,
  KG.2's highlight render; no window caller, only `id2_c27c`) and `reference_render` (1247–1292, the guide's reference
  in Settings → Dimensions). **Keep as guide** (`actions.rs` ~1183) stores `webp_lossless(&cleared.drawing)`: the
  cleared drawing, never composed, so it needs nothing (book §20 rule 5).
- **The setting is read live and changes rebuild nothing.** `illustrator_settings()` (`service.rs` 176) reads the slot
  on every call; `illustrator` is in the no-rebuild list (`integrations/src/lib.rs` 340–352), so `IllustratorLive`
  survives a save and **no hook tells the illustrator the slot changed**. Each runner turn calls `illustrator_scan`
  (`trigger.rs` 163–200): noted sessions, timer sessions, and on the first turn every session with an item. ES4 hangs the
  change off that turn (a last-seen shape in `IllustratorLive`).
- **What a recompose writes.** `put_illustration` (`research/src/store.rs` 994–1040) bumps `change_seq` and inserts the
  `session_changes` row **only** `WHERE … published_at IS NOT NULL`: an unpublished session's recompose writes neither
  (verified, CR33 PD2 (c)). `recomposed` clones the row, so `approved` and `human_points` are kept; its state comes from
  `view_outcome` on the same inputs.
- **The shape cannot be read back from the WebP.** The fixture drawings are square and a chair's drawing as drawn is
  already 1600 × 1600, so size cannot tell "framed 1:1" from "as drawn". The column `illustrations.export_shape` records
  it (ES3 (c)), written beside `lines_snapshot` (the same precedent: `ensure_guide_set_tables` ~185, written by
  `place::store_lines_snapshot` in `run.rs` 859–867 and `store_redrawn` 118–127).
- **A recompose during a publish would break the publish.** `upload_drawings` (`core/src/services/publish.rs`
  ~1887–1960) reads each frozen drawing's WebP by its sha; `forget_files` (`actions.rs` 92–108) deletes a replaced WebP
  that no `illustrations` row or drawing references (`store::sha_in_use` 1202–1210 does not look at publish items). A
  session is unpublished (`published_at` NULL) for the whole of its first publish, so ES4 (b) skips a session whose
  latest confirmed publish item is at `held`, `prepare`, `upload`, `update` or `describe` (`StoreTx::latest_publish`,
  `infra/src/sqlite/store.rs` 1256–1274; `PublishStep`, `core/src/domain/session.rs` 79–89). The same hazard for a value
  redraw during a first publish exists today and is not changed here (§8 v21).
- **The card hides the frame today.** `.dimension-card-open` (`workspace.css` 191) is a square (`aspect-ratio: 1`)
  carrying the `checker` pattern, and the image is `object-fit: contain` (195): a 4:5 drawing inside it shows the pattern
  on both sides of the drawing as well as in its transparent margins, so the frame cannot be seen. The large view
  (`DimensionStage.tsx` 126, `workspace.css` 224–225) puts `checker` on the whole body the same way. Place points
  (`PlacePoints.tsx`) shows `view.drawing_path` (the drawing, with its own size), not the export, and stays as it is.
- **Tests that read a delivered drawing's size:** only `id2_c15b` (`id2_runs.rs` 573–574: long edge 1600, true for every
  shape). The engine's suites call `compose` with `ComposeOptions::default()` or literals (As drawn by default, ES1 (a)).
  No test inserts an `illustrations` row with a real drawing file that ES4 could recompose (`id2_delete.rs` writes fake
  bytes and has no guide view; `id2_guide.rs` writes no WebP).

## Unit 1 — The frame, the setting, every composition

**Unit id:** `CR35·U1` · **Rows:** CR35·C1–C6 · **Changes app files:** yes

### Goal
ES1: the engine's `Frame` and `ComposeOptions.frame` (default As drawn); the frame's size and the fitted composition.
ES2: `illustrator.export.shape` (default `1:1`), its validation, tolerant read and Settings row. ES3: `compose_view` and
`place::webp` take the shape (no default in the research crate); the run's result and `recomposed` read the live
setting and write `illustrations.export_shape` with the WebP; the renders pass As drawn.

### Files
New: `crates/illustrate/tests/engine/cr35_frame.rs` (and `mod cr35_frame;` in `crates/illustrate/tests/engine/main.rs`),
`crates/research/tests/engine/cr35_shape.rs` (and `mod cr35_shape;` in `crates/research/tests/engine/main.rs`),
`apps/desktop/src/features/settings/__tests__/cr35_exported_shape.test.tsx`. Edited: `crates/illustrate/src/compose.rs`,
`crates/illustrate/src/cli.rs` (the literal), `crates/research/src/illustrator/{config.rs, place.rs, actions.rs,
run.rs}`, `crates/infra/src/sqlite/ensure.rs`, `apps/desktop/src/features/settings/IllustratorSection.tsx`, the declared
test literals and column lists of "How to work this plan".

### Core mechanisms
- `psm_illustrate::compose::frame_size` and `compose` with a `Frame` (ES1 (b)–(c)) — C1, C2 (input → output on the real
  function, the engine's own test program).
- `IllustratorSettings::{from_slot, validate}` for `export` (ES2 (c)–(d)) — C3.

### Ordered tasks
1. Engine (ES1): `pub enum Frame { AsDrawn, Ratio { width: u32, height: u32 } }` (`Debug, Clone, Copy, PartialEq, Eq`),
   `ComposeOptions.frame` (default `AsDrawn`), `pub fn frame_size(width: u32, height: u32, max_edge: u32) -> (u32, u32)`;
   `compose` with a `Ratio` frame composes as today at the fitted long edge `L` (ES1 (c)) and places that output
   centred on a transparent frame of `frame_size`. `cli.rs` and the four `id1_render.rs` literals take `AsDrawn`.
2. Settings (ES2): `ExportShape` (serde names of §4.30), `ExportShape::{as_str, frame, ALL}`, `ExportSettings { shape }`,
   `IllustratorSettings.export`; `validate` and `from_slot` for `export` (ES2 (c)–(d)). No `DEFAULTS_VERSION` change.
3. Schema (ES3 (c)): `ensure_guide_set_tables` adds `illustrations.export_shape TEXT NOT NULL DEFAULT 'as_drawn'` (beside
   `lines_snapshot`); `place::store_export_shape`, `place::stored_export_shape` (§4.30); the two column lists.
4. Research (ES3): `place::webp(drawing, lines, numbers, frame)`; `place::compose_view(…, shape)` returning
   `Composed.shape`; the run's result and `recomposed` read `illustrator_settings().export.shape` once per compose and
   pass it; `run.rs`'s result transaction and `store_redrawn` write `export_shape` beside `lines_snapshot` (whenever the
   row has a WebP); `illustration_render` and `reference_render` pass `Frame::AsDrawn`.
5. Settings row (ES2 (e), §6 v21): `IllustratorSettings` (TS) gains `export: { shape: string }`; the "Exported shape" row
   after "Numbers" with a `ChoiceSelect` saving `{ export: { shape } }`; a refusal as the other fields do.
6. Tests (C1–C6).

### Criteria (6 criteria, 22 rows)
Boundary for C1–C2: `psm_illustrate::compose::compose` with `numbers: true`, `max_edge: 1600`, on two synthetic drawings
built in the test: **landscape** = 1200 × 800 transparent with an opaque `#EFE8DE` rectangle (100,100)–(1100,700)
outlined `#3B3430` and one placed `extent` line on the bottom from (100,700) to (1100,700) labelled `120 cm` (a
`DrawnLine` as `id1_render.rs` `lines()` builds); **portrait** = its 800 × 1200 transpose with the line on the right
labelled `80 cm`. `asdrawn(d, e)` = `compose(d, lines, ComposeOptions { numbers: true, max_edge: e, frame: AsDrawn })`.
Boundary for C4–C5: the research harness `Ill` (`ill()`), Front's photo styled by `styled_wide(1)`, its check fake
`check:1`; "published" and the setting change as in "How to work this plan"; `size(sha)` = the dimensions of the stored
WebP at `s.webp_path(sha)`.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR35·C1(a) | engine, 1:1 | landscape, `frame: Ratio{1,1}` | output 1600 × 1600 | ES1 (b), 08D §20 rule 1 |
| CR35·C1(b) | engine, 4:5 | landscape, `Ratio{4,5}` | 1280 × 1600 | ES1 (b), 08D §20 rule 1 ("4:5 → 1280×1600") |
| CR35·C1(c) | engine, 2:3 | landscape, `Ratio{2,3}` | 1067 × 1600 | ES1 (b) (rounded half away from zero) |
| CR35·C1(d) | engine, 3:4 | landscape, `Ratio{3,4}` | 1200 × 1600 | ES1 (b) |
| CR35·C1(e) | engine, 4:3 | landscape, `Ratio{4,3}` | 1600 × 1200 | ES1 (b) |
| CR35·C1(f) | engine, 3:2 | landscape, `Ratio{3,2}` | 1600 × 1067 | ES1 (b), 08D §20 rule 1 ("3:2 → 1600×1067") |
| CR35·C1(g) | engine, As drawn | landscape, `AsDrawn` | 1600 × round(h_c · 1600 / w_c), with (w_c, h_c) = (1200 + 2m, 800 + 2m), m = `canvas_margin(1200, 800, &lines)` (today's size) | ES1 (a), (d), 08D §20 rule 1 ("As drawn (today's behaviour)") |
| CR35·C2(a) | nothing cropped, nothing drifts (fit by width) | landscape, `Ratio{1,1}` | with `inner = asdrawn(landscape, 1600)` (1600 × ih) and `oy = (1600 − ih) / 2` (integer division): every pixel of rows `0..oy` and `oy+ih..1600` has alpha 0, and rows `oy..oy+ih` equal `inner` pixel for pixel (the rectangle, its line and its label `120 cm` at the same place relative to each other) | ES1 (c), 08D §20 rule 2 ("nothing is cropped … centred … transparent … lines and numbers keep their size relative to the piece") |
| CR35·C2(b) | the same, fit by height | portrait, `Ratio{4,3}` | with `inner = asdrawn(portrait, 1200)` (iw × 1200) and `ox = (1600 − iw) / 2`: columns `0..ox` and `ox+iw..1600` all alpha 0, columns `ox..ox+iw` equal `inner` pixel for pixel; output 1600 × 1200 | ES1 (c) (the other limiting side), 08D §20 rule 2 |
| CR35·C3(a) | the default | `IllustratorSettings::default()`; `from_slot(Some(&json!({"auto": false})))` | both `.export.shape` = `ExportShape::OneOne` (`as_str` `"1:1"`) | ES2 (a), 08D §20 rule 1 ("1:1 (shipped default)") |
| CR35·C3(b) | every value reads back | for each of `"1:1"`, `"4:5"`, `"2:3"`, `"3:4"`, `"4:3"`, `"3:2"`, `"as_drawn"`: `validate(&json!({"export": {"shape": v}}))` and `from_slot(Some(&json!({"export": {"shape": v}})))` | `validate` is `Ok(())`; `.export.shape.as_str()` = `v` (all seven) | ES2 (a)–(b) |
| CR35·C3(c) | an unknown shape is refused | `validate(&json!({"export": {"shape": "16:9"}}))`; `validate(&json!({"export": "1:1"}))` | `Err("export.shape must be one of 1:1, 4:5, 2:3, 3:4, 4:3, 3:2, as_drawn")`; `Err("export must be an object")` | ES2 (c) |
| CR35·C3(d) | a damaged saved shape | `from_slot(Some(&json!({"export": {"shape": "16:9"}, "max_corrections": 3})))` | `.export.shape` = `1:1`; `.max_corrections` = 3 | ES2 (d) (tolerant read, MIG pattern) |
| CR35·C4(a) | a run's delivery (Draw) | setting `4:5`; Front never drawn; the session published; `illustration_draw(<s>, Front)`; ticks until the run ends | the run `finished`; `size(Front.webp_sha)` = 1280 × 1600; `stored_export_shape(s, Front)` = `"4:5"` | ES3 (b)–(c), 08D §20 rule 4 ("a new drawing") |
| CR35·C4(b) | a value redraw | Front delivered (default `1:1`); the session published; setting `3:2`; Width 45 → 50 cm (`put` + `value_event`); `tick(1_100)` | no new `illustrate` run; no new `style`, `check` or `spots` call; `size(Front.webp_sha)` = 1600 × 1067; `stored_export_shape` = `"3:2"`; exactly one `session_changes` row past `published_seq`, kind `drawing_redrawn` | ES3 (b), (e), PD2, 08D §20 rule 4 ("until they are recomposed for another reason (a value change …)") |
| CR35·C4(c) | Place points | Front delivered (`1:1`); the session published; setting `3:4`; `illustration_points_set(<Front id>, <Width line>, None, (0.2, 0.9), (0.8, 0.9))` | `size(Front.webp_sha)` = 1200 × 1600; `stored_export_shape` = `"3:4"` | ES3 (b) (the `recomposed` funnel), 08D §20 rule 4 |
| CR35·C4(d) | As drawn reaches the app | setting `as_drawn`; Front shot and drawn (`styled_wide(1)`, `draw()`) | `size(Front.webp_sha)` = (1600, h) with h < 1600; `stored_export_shape` = `"as_drawn"` | ES2 (a), ES3 (b), 08D §20 rule 1 ("As drawn (today's behaviour)") |
| CR35·C5(a) | the reference render is not an export | setting `1:1`; Front delivered; `illustration_keep_as_guide(<Front id>, true)`; `reference_render(Front's view, None)` | the delivered WebP is 1600 × 1600; the render's image is (1600, h) with h < 1600 | ES3 (d), 08D §20 rule 5 |
| CR35·C5(b) | the highlight render is not an export | setting `1:1`; Front delivered; `illustration_render(<Front id>, None, true)` | the render's image is (1600, h) with h < 1600 | ES3 (d) |
| CR35·C6(a) | Settings shows the shape | `<IllustratorSection />` with the kept slot's `export.shape` `"1:1"` (the test's slot as `id3_illustrator_section.test.tsx` provides it, plus `export`) | the select named "Exported shape" shows `Square (1:1)`; its options, in order: `Square (1:1)`, `Portrait (4:5)`, `Portrait (3:4)`, `Portrait (2:3)`, `Landscape (4:3)`, `Landscape (3:2)`, `As drawn` | ES2 (e), §6 v21, 08D §20 rule 1 |
| CR35·C6(b) | choosing a shape saves it | choose `Portrait (4:5)` | `illustratorSettingsSave` called once with `{ export: { shape: '4:5' } }`; the select shows `Portrait (4:5)` once the answer comes | ES2 (e) |
| CR35·C6(c) | a refused save | `illustratorSettingsSave` rejects with `export.shape must be one of …`; choose `Landscape (3:2)` | a toast `Not saved: export.shape must be one of …`; the select shows `Square (1:1)` | ES2 (e) (as the other fields, `IllustratorSection.tsx` `save`) |

### Unit test commands
`cargo test -p psm-illustrate --test engine` (the new rows and every engine suite: As drawn unchanged) ·
`cargo test -p psm-research --lib illustrator::config` ·
`cargo test -p psm-research --test engine -- cr35_ id2_ ic1_style ic3_style cr33_ cr34_` ·
`cargo test -p psm-testkit --test suite -- illustrator:: p01_storage_identity:: cr32_query_plans::` ·
`cd apps/desktop && npx vitest run src/features/settings` · `npm run typecheck`

## Unit 2 — Recompose on change; the card and the large view; the guide

**Unit id:** `CR35·U2` · **Rows:** CR35·C7–C10 · **Changes app files:** yes

### Goal
ES4: the turn notices a change of the setting (`IllustratorLive.shape_seen`) and scans every session once; `scan_session`
runs `redraw_shape` for an unpublished session without a publish under way: each to_check / needs_check / needs_points
drawing whose recorded shape differs is recomposed from its stored geometry with no call, approval kept; published
sessions are never touched by it; a drawing that cannot be read is skipped with a line. ES5: the transparency pattern on
the drawing's own box in the card and the large view. The guide (below).

### Files
New: `apps/desktop/src/features/workspace/__tests__/cr35_frame_shown.test.tsx`. Edited:
`crates/research/src/illustrator/{trigger.rs, actions.rs}`, `crates/research/tests/engine/cr35_shape.rs` (C7–C9),
`apps/desktop/src/features/workspace/{DimensionCard.tsx, DimensionStage.tsx, workspace.css}`, the guide files below.

### Core mechanisms
None (the rows are at the research service, the runner, the store and the rendered window).

### Ordered tasks
1. Trigger (ES4 (a)): `IllustratorLive.shape_seen`; in `illustrator_scan`, the setting read once per turn; when it
   differs from `shape_seen`, every session with an item joins this turn's scan (the first turn's query) and, when
   `shape_seen` was `Some`, one line `illustrator.shape_changed shape=<new>`; `shape_seen` set.
2. `redraw_shape` (ES4 (b)–(h)) in `actions.rs`, called by `scan_session` after `redraw_values` when the session is not
   published, its `changed` joining the existing `IllustrationsChanged` emit.
3. Card and large view (ES5): `checker` on the drawing image in `DimensionCard.tsx` and in `DimensionStage.tsx`'s drawing
   view, off their containers; the CSS of ES5 (b).
4. Tests (C7–C10); the guide.

### Criteria (4 criteria, 9 rows)
Boundary for C7–C9: the research harness as in U1 (`ill()`, `styled_wide`, the live slot); "a model call" = a row of
the call record (`s.calls(run)` over every run, or the gateway's record count as `id2_after.rs` `all_calls` reads it);
the log captured as `id2_after.rs`'s `logged` captures it. Boundary for C10: the rendered components, as
`id3_strip.test.tsx` renders them.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR35·C7(a) | a change recomposes an unpublished session with no call | Front delivered at the default `1:1` and approved (`illustration_approve`); captured: setting `4:5`, `tick(1_100)` | `size(Front.webp_sha)` = 1280 × 1600 (a new sha); Front `approved` = true, state `to_check`; no new `illustrate` run; `all_calls` as before the change; no `session_changes` row for the session and its `change_seq` as before the change; the log has exactly one `illustrator.shape_changed shape=4:5` and exactly one `illustrator.redrawn illustration=<Front id> reason=shape calls=0` | ES4 (a)–(d), 08D §20 rule 4 ("recomposed in the background (no style, check or spots call; approval kept …)") |
| CR35·C7(b) | a recompose happens once | C7(a)'s state; captured: `tick(1_100)` twice, then `relaunch()` and `tick(1_100)` | Front's `webp_sha` unchanged across all of it; no line containing `reason=shape`; no line `illustrator.shape_changed` | ES4 (e) (idempotent; the stored shape decides) |
| CR35·C7(c) | a published session keeps its shape | Front delivered at `1:1`; the session published; setting `4:5`; `tick(1_100)` twice | Front's `webp_sha` unchanged (`size` 1600 × 1600); no `session_changes` row past `published_seq`; `changes` = `None` | ES4 (c), 08D §20 rule 4 ("the setting alone never marks a session 'changed after publishing'"), §18 |
| CR35·C8(a) | the shipped default reaches drawings from before | setting `as_drawn`; Front delivered (`size` (1600, h), h < 1600; stored `as_drawn`, as every row from before CR35 reads); the slot replaced by `{"quiet_seconds": 1, "prices": prices()}` (no `export`); `relaunch()`; `tick(1_100)` | `size(Front.webp_sha)` = 1600 × 1600; `stored_export_shape` = `"1:1"`; no new `illustrate` run and no new call | ES2 (a), ES4 (a)–(b), standing rule 10 (the default reaches the path), 08D §20 rule 1 ("1:1 (shipped default)") |
| CR35·C8(b) | an out-of-date drawing is not recomposed | `illustrator.auto` off (`"auto": false` in the slot, so nothing redraws it); Front delivered by `illustration_draw(<s>, Front)`; Front's photo replaced in its container (as `id2_c22a` replaces it) and one tick (Front `out_of_date`); setting `4:5`; `tick(1_100)` | Front still `out_of_date` with the same `webp_sha` | ES4 (h) (a recompose would make it read as current) |
| CR35·C9(a) | a publish under way is left until it ends | Front delivered at `1:1`; a confirmed publish item for the session at step `upload` (fixture above); setting `4:5`; `tick(1_100)`; then `UPDATE publish_items SET step='failed'`, `illustrator_noted(<s>)`, `tick(1_100)` | after the first tick Front's `webp_sha` unchanged; after the second, `size(Front.webp_sha)` = 1280 × 1600 | ES4 (b) (the frozen WebP stays while the upload may read it) |
| CR35·C9(b) | an unreadable drawing does not stop the session | Front and Side delivered (Side as `id2_after.rs` `side_delivered(true)` delivers it, its photo styled by `wide()` too); Front's drawing PNG removed (`png_path(Front's drawing_sha)`); captured: setting `4:5`, `tick(1_100)` | `size(Side.webp_sha)` = 1280 × 1600; Front's `webp_sha` unchanged; exactly one line `illustrator.reshape_skipped illustration=<Front id>` | ES4 (f) |
| CR35·C10(a) | the card shows the frame | `<DimensionCard>` of a delivered card (`webp_path` set, state `to_check`) | the image `Front drawing` has the class `checker`; the button `Open Front` does not | ES5 (a), 08D §20 rule 3 ("the card … show[s] the exported shape") |
| CR35·C10(b) | the large view shows the frame | `<DimensionStage>` on that card, showing the drawing | the image `Front drawing, large` has the class `checker`; its parent `.dimension-stage-body` does not | ES5 (a), 08D §20 rule 3 ("and the large view") |

### Unit test commands
`cargo test -p psm-research --test engine -- cr35_ cr33_ id2_` ·
`cargo test -p psm-testkit --test suite -- illustrator:: cr32_query_plans::` ·
`cd apps/desktop && npx vitest run src/features/workspace` · `npm run typecheck`

## Closing gate (once, after the last unit; master_plan_corrections.md §9)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` ·
`cd apps/desktop && npm run typecheck` · `npm test`.

## Guide files (flow §7A)
- `docs/guide/04_change_impact.md` §Persistence: a new row beside the illustrator rows — **The exported shape
  (`illustrator.export.shape`, `config::ExportShape`) ↔ every composition of a delivered drawing**: `place::compose_view`
  / `place::webp` take it (no default), the run's result (`run.rs`) and `recomposed` (`actions.rs`) read it live and write
  `illustrations.export_shape` with the WebP; the two renders pass `Frame::AsDrawn`; `redraw_shape` and
  `IllustratorLive.shape_seen` (`trigger.rs`) recompose unpublished sessions on a change — what breaks: a drawing
  published in a shape the setting does not name, every drawing recomposed at every start, or a published session marked
  changed by the setting; test `cargo test -p psm-illustrate --test engine cr35_` · `cargo test -p psm-research --test
  engine cr35_`. The row "The guide's set tables … or `illustrations.lines_snapshot`" names `export_shape` beside it.
- `docs/guide/03_rules_and_principles.md` §Dimension illustrator rules: one line — the delivered WebP is framed by the
  setting (fitted, centred, transparent, never cropped); a change recomposes unpublished sessions' drawings with no
  call and never touches a published one or one being published; reference drawings and the renders are not exports.
- `docs/guide/02_architecture.md` §`psm-illustrate` paragraph (line ~25): `compose` takes a `Frame` (As drawn, or a ratio
  fitted at the long edge).
- `docs/guide/05_working.md` §Where the logs are: `illustrator.shape_changed shape=<shape>` ("the Exported shape setting
  changed; the unpublished drawings are recomposed now, each with an `illustrator.redrawn … reason=shape calls=0`
  line"), `illustrator.reshape_skipped illustration=<id> error=<e>` ("a drawing could not be recomposed in the new shape,
  usually its drawing file is missing; Redraw on its card draws it again").
- `docs/guide/01_product.md` the Dimensions strip / illustrator row: "Exported shape" in Settings → Illustrator (square by
  default).

## Review mode
The reviewer runs, once: `cargo test -p psm-illustrate --test engine cr35_` ·
`cargo test -p psm-research --test engine -- cr35_ cr33_` · `cargo test -p psm-testkit --test suite -- illustrator::` ·
`cd apps/desktop && npx vitest run src/features/settings src/features/workspace`. The implementer's full-suite stamp
stands. Only B1–B4 block. Also check, by reading: `grep -rn "Frame::AsDrawn\|ExportShape::AsDrawn" crates/research/src`
finds only the two renders and the enum's own code; `compose_view` and `place::webp` have no default shape; every write of
a composed WebP writes `export_shape` in the same transaction (`grep -n "put_webp" crates/research/src`: the run's result
and `recomposed`, and their transactions); `redraw_shape` is never called for a published session; no PSM crate in
`crates/illustrate/Cargo.toml` (HD7).

## Manual try-out (the narrative is built from this)
On the work Mac, with its real data.
1. Settings → Illustrator: "Exported shape" reads Square (1:1).
2. Open an unpublished session that already had a drawing (a table drawn wide): a few seconds after the app opened, its
   card is square, the checker pattern exactly around it; it is still approved if it was; Settings → AI spending shows no
   new illustrator cost. The log has `illustrator.redrawn … reason=shape calls=0` for it.
3. Open a published session with a drawing (one of 9 December): it keeps its shape and no "Changed after publishing"
   mark appears.
4. Choose Portrait (4:5): within seconds the unpublished drawings become tall; the log has `illustrator.shape_changed
   shape=4:5`. Choose Square (1:1) again: they come back square.
5. On the published session, change a width by a centimetre: the drawing is redrawn square, and the session shows
   "Changed after publishing · Dimension drawing redrawn".
6. Publish an unpublished session with a drawing: the drawing in the shop is square.

## Review log

- **2026-12-09 implement r1 (codex).** Added a ratio frame after the existing composition pass; live `illustrator.export.shape` with square default and tolerant read; recorded `illustrations.export_shape` with every delivered WebP; changed-setting scan recomposes eligible unpublished drawings without a call, preserving approval and skipping published or active-publish sessions; card and large view checker now belongs to the image. U1 checkpoint `86944d18`; U2 checkpoint `25db51cf`. The unit paths overlap: `actions.rs::redraw_shape` and the C7–C9 test cases landed in the U1 commit while wiring shared code, before U2's checkpoint. Closing correction: the required `compose_view` argument raises clippy's argument-count warning, so the function has a narrow allow; the published-history test now asserts the single `drawing_redrawn` row after the publish sequence. Assumptions: a damaged saved shape falls back independently to square; unchanged line snapshots use the existing GS.7 empty-snapshot compatibility; a failed individual recompose logs and leaves its old WebP for a later scan. Deviations: `crates/research/tests/engine/id2_calls.rs` updates the inherited whole-slot count and expected default field; the two exact schema column-list tests and four engine literals are the plan's declared additions. The full Rust suite could not pass on this Mac because three pre-existing Vision cut-out tests fail loading Apple's ANE model file (`ic4_c4c`, `ic4_c4d`, `id1_c2b`); the engine's other 87 tests, including all nine new frame tests, passed. Research 93/93, testkit 126/126, UI 1965/1965, build/clippy/fmt/typecheck pass. No live service or camera used.
- **2026-12-09 review r1 (opus): APPROVED_WITH_NOTES.** Perimeter: `git diff --stat 86944d18^ 4cdc706e` = the declared files (30), incl. the declared re-derived `id2_calls.rs`. Checks (Review mode, once each): engine `cr35_` 9/9; research `cr35_ cr33_` 23/23; testkit `illustrator::` 104/104; vitest settings+workspace 566/566. The workspace stamp had stopped at the known Vision ANE failures before reaching the changed crates, so the reviewer ran `cargo test -p psm-research -p psm-infra -p psm-testkit --no-fail-fast` once: no failed target (testkit suite 2289 passed). Verified correct: ES1 (b)–(c) arithmetic and placement (no u32 underflow: the fitted inner is ≤ the frame on both sides by construction); ES2 validate/from_slot/serde names, no `DEFAULTS_VERSION` change; ES3 required shape at `compose_view`/`place::webp`, both composers read it live and write `export_shape` in the WebP's transaction (run result only when the row has a WebP; `store_redrawn`); the upsert in `put_illustration` does not name `export_shape`, so approve/out-of-date writes keep it; renders pass `Frame::AsDrawn`; ES4 (a)–(h) in `illustrator_scan`/`scan_session`/`redraw_shape` (published and publish-under-way sessions never reach it; states, guide view, drawing row, lines snapshot, busy photo and stored shape filter; a failed recompose logs `reshape_skipped` and the loop goes on); ES5 checker on the images only. Every criterion row's test observes its outcome at the row's boundary and would fail on a wrong outcome. Assumptions: none contradicts the book. Notes (4, non-blocking) in `docs/implementation/backlog_corrections/CR35_export_shape.md`.
