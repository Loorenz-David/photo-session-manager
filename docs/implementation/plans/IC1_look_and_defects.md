---
phase: IC1_look_and_defects
title: Look and defects after first use — the house look (drawings snapped to the owner's palette so outlines are never lost), catalogue dimension lines (light lines, slash ticks, the number in a gap, rows that never overlap), the new style text and low quality by default with saved settings migrated, new views and Add line placing width at the bottom and height on the right by meaning, line edits that save, no two lines on one side and row, and a drawing's large view that closes when a photo is chosen and always shows its buttons
difficulty: normal
projection: no
depends_on: [ID4_publish]
blocked_on: none
---
# IC1 — Look and defects after first use

**Tracker:** APPROVED (2026-12-07, opus re-review r2: all five round-1 findings resolved; checks green; 2 notes to the phase backlog)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is the Tracker line of the plan named there.)

## Goal
Book `08D` §16 items 1–5 (changelog E9), by master plan illustrator §5 **HL** (house look), **LS** (line style and
stacking), **SL** (starting lines and the line editor), **MIG** (saved settings), and the amended DI2.6, DI2.8, IS6.
(U1) the engine: house palette snap instead of the drawing's free colour reduction, catalogue line style, stacking of
lines that share a side and row. (U2) the shipped style text, `low` quality by default, the migration of saved
settings. (U3) the guide service: starting lines by meaning, Add line on the next free row, line edits that update the
line, the refusal of a shared side and row; the line editor calls. (U4) the drawing's large view: closes when a photo is
chosen, its buttons always visible. **Not here:** the guide following template sets (IC2); any change to the drawing
check, retry, approval, Send back, Place points, Keep as guide or publishing (08D §16 "Unchanged").

## How to work this plan (flow.md §10, master plan illustrator §3)
One runner phase of 4 units, in order; after each, its **Unit test commands**, then a `CHECKPOINT (not approved):`
commit of that unit's paths. Row ids `IC1·C<n>(<row>)`; tests named after their row (`ic1_c1a_outline_survives`).
Open details: the smallest option consistent with 08D §16 and master plan §5, recorded under **Assumptions**. Reviewer
notes: `docs/implementation/backlog_illustrator/IC1_look_and_defects.md` (new file). **No test calls OpenAI, Shopify,
Capture One, a camera or the phone**: fakes and recorded fixtures only. Engine rows on outlines and the palette use
`crates/illustrate/fixtures/drawings_full/` (README there); the 15 `drawings/*.png` are quantized and have lost their
outlines, so they are used only for line rows (as ID2·C0 did). The Apple Vision test may fail inside the Codex sandbox
only (environmental, not a block); a git `index.lock` refusal is environmental too (leave the changes uncommitted, say
so, finish DONE).

**Rows of earlier milestones that this milestone changes are re-derived, never deleted** (the old row's intent, the
new value): ID2·C0(a)–(c) (line colour and label pixels now LS colours; the "luminance < 160" ink test becomes "LS
line colour"), ID1·C8(d) (vertical label `−90°`, LS.5), ID1·C11 `seat_height_line_offsets…` and the `dimension_render`
helper (offsets from `Metrics`, LS.4), ID1·C12(b)/(d) (`LineStyle::TICK` replaces `INK`), ID1·C13(d) (the style text
compares with `LEGACY_STYLE_INSTRUCTION`, U2), ID2·C4(a) (starting lines by meaning, SL.2), ID2·C5(b)'s last case
(`line_set` on an existing dimension of the view now updates it; `dimension_already_in_view` moves to `line_add` and the
import, SL.4), any row pinning quality `medium` as the default. Each re-derivation is one line in the handoff.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Engine: house palette snap, catalogue line style, stacking | 3 | 14 | no (engine crate only) |
| U2 | Shipped style text, `low` default, saved settings migrated | 2 | 8 | yes (research config, settings prepare) |
| U3 | Starting lines by meaning, Add line, line edits, shared side and row refused | 4 | 13 | yes (core, desktop, settings UI) |
| U4 | Large view closes on a photo choice; its buttons always visible | 2 | 6 | yes (workspace UI) |
| **Total** | | **11** | **41** | |

## Read first (whole milestone)
`docs/process/flow.md` (§4, §4A, §6, §7A, §10) · `master_plan_illustrator.md` (§3, §4.1, §4.9, §5 HL, LS, SL, MIG,
DI2, IS6; **names and contracts are exact**) · book `08D` §5.3, §5.4, §7, **§16** (E9) · evidence
`docs/intention/evidence/local_illustrator/house_look_sample.jpg` (the owner-approved look; ignore its ground shadow) ·
`tools/spikes/dimension_illustrator/house_look.py` (R&D mock: palette and line style values; starting code, not
production) and `prompt_v3.txt` · `docs/guide/02_architecture.md` §`crates/illustrate`, §Dimension illustrator.

## Points recorded by planning (each is one sentence in the narrative's "Choices made for you")
- **Every drawing is snapped to the house colours** (outline, cream, greige, grey, white and the three outline blends);
  the old free colour reduction spent its colours on off-white shades and erased the outlines (planner probe: today 0.0–
  0.1 % of the outline survives on the six full-colour fixtures; with the snap 75–86 %).
- **Drawings made before this change keep their old look until Redraw** (a value change only redraws the lines).
- **The style text drops the sample's shadow sentence and says "No ground shadow"** (08D §16 item 1 asks for no ground
  shadow; a dropped sentence alone would not ask).
- **The number's colour is the sample's warm grey `#5C5550`** (the approved sample image was drawn with it; 08D calls it
  "mid warm grey").
- **A `medium` quality saved before this change becomes `low`**: before it, `medium` was the only default and the screen
  saved it with every model save, so a deliberate `medium` cannot be told apart; choosing `medium` again keeps it.
- **A height is found by name** (`height`, `höjd`, `höhe`, `hauteur`, `altura` in the field key or the label, any
  case); when several are heights the first in the guide's order goes on the right.
- **Two lines may not share a side and row**; a line that already shared one in an older guide stays editable, and
  the drawing puts it one row further out.
- **The large view closes whenever another photo becomes the active one**, including a newly arrived shot.

## Unit 1 — Engine: house palette snap, catalogue line style, stacking

**Unit id:** `IC1·U1` · **Rows:** IC1·C1–C3 · **Changes app files:** no (crate `psm-illustrate` only)

### Goal
Master plan §5 HL and LS: `palette.rs` (new), `compose` snaps the drawing at output scale instead of
`reduce_colours(.., 16 − k)`; `layer.rs` draws catalogue lines (light line and extension lines, slash ticks in the
outline colour, the number centred in a gap of the line, sizes from `Metrics`); rows sharing a side stack outward;
vertical numbers read bottom to top. Shaper's finding 1 (`compose.rs` reduces the drawing and the outline maps to
fill) is the defect this unit removes.

### Read first
Master plan §4.1, §4.9, §5 HL, LS, DI2.6, DI2.8 · `crates/illustrate/src/{compose.rs, encode.rs, layer.rs, lines.rs
(layout), clear.rs}` · `crates/illustrate/tests/engine/{id1_render.rs, id1_lines.rs, common.rs}` · `house_look.py`
(`snap`, `dim_line`, the constants) · `fixtures/drawings_full/README.md`.

### Files
New: `crates/illustrate/src/palette.rs`, `crates/illustrate/tests/engine/ic1_look.rs`. Edited:
`crates/illustrate/src/{lib.rs, compose.rs, encode.rs, layer.rs, lines.rs, cli.rs}` (encode: `LineStyle::TICK` replaces
`INK` among the forced colours; lines: `layout` takes `&Metrics`, label rotation LS.5; cli: call site only),
`crates/illustrate/tests/engine/{main.rs, common.rs, id1_render.rs, id1_lines.rs}` (common: a `drawing_full(name, v)`
reader; id1 files: re-derived rows only).

### Core mechanisms (the only functions with unit tests)
`palette::snap_house` · `layer::stacked_rows`.

### Ordered tasks
1. `palette.rs` (HL.1–HL.2) with its unit test (IC1·C1(e)).
2. `compose` (HL.3): canvas with `layer::canvas_margin`, resize as today, `snap_house` on the drawing, the line layer
   over it, line-layer pixels mapped to the nearest LS colour in use or the snapped drawing colour beneath (the ID2·U0
   mechanism stays). `reduce_colours` is no longer applied to the drawing; the production call
   `webp_lossless(&reduce_colours(&compose(..), 16))` (`research/src/illustrator/place.rs`, `cli.rs`) must leave the
   composed image unchanged (C1(c)).
3. `layer.rs` (LS.1–LS.6): `LineStyle`, `Metrics::for_drawing`, `canvas_margin`, `stacked_rows`, the line SVG (two line
   segments around the number's gap, extension lines, two slash ticks, the number), highlight for the whole line.
   `lines::layout` takes the metrics (offsets from LS.4) and normalises the label into `[−90°, 90°)` (LS.5).
4. Re-derive the earlier rows listed in "How to work this plan"; tests.

### Criteria (3 criteria, 14 rows)
Boundary: the engine's public functions; images go `compose` → `reduce_colours(.., 16)` → `webp_lossless` → decode,
exactly as production does. Luminance = `(2126 R + 7152 G + 722 B) / 10000` (integer, as ID2·C0). The six full-colour
fixtures = `drawings_full/{sideboard_front, dchairA_side, easychair_main}.{v2, v3}.webp`; the 15 line fixtures =
ID2·C0's `FIXTURE_DRAWINGS` with the view "extent bottom 120 cm, extent right 45.5 cm".
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| IC1·C1(a) | `compose` (no lines) → decode | each of the six full-colour fixtures, cleared by `clear_white` | `D_out ÷ (D_src × s²) ≥ 0.60`, where `D_src` = source pixels of luminance < 100, `D_out` = output pixels of alpha > 127 and luminance < 100, `s` = output long edge ÷ (drawing long edge + 2 × `canvas_margin`) (planner probe: 0.748–0.860 with the snap; today's `compose` gives 0.000–0.001 on all six) | HL.3, 08D §16 item 1 |
| IC1·C1(b) | same | the six, no lines; then `sideboard_front.v2` with C2's two lines, the width line highlighted | every pixel has alpha 0 or 255; every opaque pixel's colour ∈ `HOUSE_PALETTE`; with lines ∈ `HOUSE_PALETTE` ∪ {`LINE`, `TEXT`, `HIGHLIGHT`}; ≤ 16 distinct RGBA values incl. transparent | HL.2, HL.3, LS.1 |
| IC1·C1(c) | `reduce_colours` on the composed image | the composed images of C1(b) | `reduce_colours(&c, 16) == c` (the final reduction cannot erase anything); `webp_lossless` round-trips byte-exactly to `c` | HL.3, 08D §6.3 stage 4 |
| IC1·C1(d) | `compose` | `sideboard_front.v3`, no lines | the four corners have alpha 0 (pure white still cleared, CL); ≥ 10 % of the opaque pixels are `WOOD` (the cream fill is never cleared; planner probe 0.847) | HL.2, CL.2 |
| IC1·C1(e) | `palette::snap_house` (unit) | pixels (40,40,40,255), (248,247,245,255), (241,238,233,255), (100,95,90,255), (210,200,190,255), (150,140,130,255), (200,190,180,100) | `OUTLINE`, `WHITE`, `WOOD`, `OUTLINE/METAL` (108,101,94), `FABRIC`, `OUTLINE/WOOD` (149,142,135), transparent (0,0,0,0) | HL.1, HL.2 |
| IC1·C2(a) | `compose` → decode | each of the 15 line fixtures, nothing highlighted | every pixel column of the bottom dimension line between its two ends, outside the number's gap, holds a `LINE` pixel within ±4 rows of the line's row; every pixel row of the right line between its ends, outside its gap, holds a `LINE` pixel within ±4 columns | LS.2, LS.4 |
| IC1·C2(b) | same | same | the bottom line's number: ≥ 30 `TEXT` pixels centred on the line's midpoint (± 0.02 × long edge); their bounding box's height is between 0.015 and 0.030 × the output's long edge (about 3 %, LS.4; ID1's size gives ≈ 0.012); no `LINE` pixel inside that box widened by 2 px | LS.3, LS.4, 08D §16 item 2 |
| IC1·C2(c) | `line_svg` | the `sideboard_front` silhouette, extent bottom and extent right, labels on | per line exactly two tick paths, stroke `#3B3430`, each one straight segment through a line end with `|dx| = |dy|` and length 2 × `Metrics.tick` × √2 (± 1 px); no other path in `#3B3430` (no arrowheads); the dimension line is two segments whose gap contains the number's anchor | LS.2 |
| IC1·C2(d) | `line_svg`, `lines::layout` | a right (straight) line; aligned lines with angles 0°, 45°, 90°, 135°, 180°, 270° | the right line's text has `rotate(-90 …)`; `label_deg` ∈ [−90°, 90°) for every aligned angle (90° and 270° give −90°) | LS.5, DI2.6 amended |
| IC1·C2(e) | `compose` → decode | the 15 line fixtures, the width line highlighted; then nothing highlighted | highlighted: every column of the bottom line (outside its gap) holds a `HIGHLIGHT` pixel within ±4 rows, each of its end boxes (± `tick` + 2 px) holds ≥ 6 `HIGHLIGHT` pixels and its number ≥ 30; the right line still meets C2(a); nothing highlighted: zero `HIGHLIGHT` pixels in the image | LS.6, 08D §8, ID2·C0(b)–(c) re-derived |
| IC1·C3(a) | `line_svg` | `sideboard_front`: extent bottom row 0 and gap bottom row 0 (guide order: extent first) | the extent line at row 0's offset, the gap line at row 1's offset (`base + step` below the outline box); neither line's spec is changed | LS.7, 08D §16 item 4 |
| IC1·C3(b) | `layer::stacked_rows` (unit) | bottom rows [0, 2, 0]; bottom 0 and right 0; [1, 1, 1] on the left | [0, 2, 1]; [0, 0]; [1, 2, 3] | LS.7 |
| IC1·C3(c) | `compose` → decode | `table_main` (line fixture) with three bottom extent lines at rows 0, 1, 2 | each of the three lines meets C2(a) inside the image (the margin grows, LS.4); the output's long edge is 1600 | LS.4, LS.7 |
| IC1·C3(d) | `compose` | `sideboard_front`, an unplaced gap line at bottom row 0 and an extent line at bottom row 0 | the unplaced line is not drawn and takes no row: the extent line stays at row 0 | LS.7, DI2 |

### Delegated choices
Line width, tick and gap padding within LS.4's ranges · how the number's width is measured for the gap (font metrics or
the rendered text box) · whether the code drawing's own constants become `OUTLINE` / `WOOD` (the snap covers it
either way) · `common.rs` helper names.

### Notes
- The v3 fixtures were styled with a ground shadow; it snaps to cream and joins the silhouette. Rows on v3 assert
  outlines and colours only, never geometry.
- `reduce_colours` stays public (ID1 rows use it) and stays the last call before encoding in production.

### Unit test commands
`cargo test -p psm-illustrate` (full crate) · `cargo clippy -p psm-illustrate --all-targets -- -D warnings` · `cargo
check --workspace`.

## Unit 2 — Shipped style text, `low` default, saved settings migrated

**Unit id:** `IC1·U2` · **Rows:** IC1·C4–C5 · **Changes app files:** yes (research config, settings prepare)

### Goal
Shaper's finding 2. `ports::STYLE_INSTRUCTION` becomes the house-look text (HL.4); the old text is kept as
`ports::LEGACY_STYLE_INSTRUCTION`; `ImageModel::default` quality `low`; saved `illustrator` slots migrate on read and
on save (MIG).

### Read first
Master plan §4.5 (amended), §5 MIG, HL.4 · `crates/illustrate/src/ports.rs` · `crates/research/src/illustrator/config.rs`
· `crates/integrations/src/lib.rs` (`SettingsSetContext::prepare`, the `illustrator` validation) ·
`apps/desktop/src-tauri/src/commands/illustrations.rs` (`illustrator_settings_get/_save`) ·
`apps/desktop/src/features/settings/IllustratorSection.tsx` (Reset, Save models: what the screen saves).

### Files
Edited: `crates/illustrate/src/ports.rs`, `crates/illustrate/tests/engine/id1_render.rs` (C13(d) re-derived),
`crates/research/src/illustrator/config.rs`, `crates/integrations/src/lib.rs` (`prepare` hands the `illustrator` patch
through `migrate_patch`), `crates/research/tests/engine/{main.rs, ic1_style.rs (new)}`, `crates/testkit/tests/suite/
illustrator/{mod.rs, ic1_settings.rs (new)}`, re-derived rows that pinned `medium`.

### Core mechanisms (the only functions with unit tests)
`IllustratorSettings::from_slot` (with MIG.3) · `config::migrate_patch`.

### Ordered tasks
1. `STYLE_INSTRUCTION` (HL.4), `LEGACY_STYLE_INSTRUCTION`; default quality `low` (§4.5).
2. MIG: `DEFAULTS_VERSION = 2`; `from_slot` applies MIG.3 to a slot below version 2; `migrate_patch(stored, patch)`
   (MIG.4), called from `prepare` before the slot is patched; `validate` accepts `defaults_version`.
3. Tests.

### Criteria (2 criteria, 8 rows)
Boundary: the engine constants; `IllustratorSettings` (unit, core mechanism); the App (testkit) for the save path,
through the same `settings_set` path `illustrator_settings_save` uses; the research harness for the style request.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| IC1·C4(a) | `ports` constants | `tools/spikes/dimension_illustrator/prompt_v3.txt` and `prompt_v2.txt` | `STYLE_INSTRUCTION == v3.trim()` with `" One very soft, light grey ground shadow directly under the piece."` removed and `"No gradients,"` replaced by `"No ground shadow, no gradients,"`; `LEGACY_STYLE_INSTRUCTION == v2.trim()` | HL.4, 08D §16 item 1 |
| IC1·C4(b) | `IllustratorSettings::default()` | — | `models.style.quality` `"low"`, `style.instruction == STYLE_INSTRUCTION`; every other §4.5 default unchanged | §4.5 amended, 08D §16 item 3 |
| IC1·C4(c) | the style call of a run with default settings (research harness, `FakeImageEdit` requests) | shot 1 = `sideboard_front`, default settings | the request's `quality` is `low` and its prompt is `style_prompt(STYLE_INSTRUCTION, None)` | rule 10 (defaults reach the call), 08D §16 items 1, 3 |
| IC1·C5(a) | `from_slot` (unit) | `{"style": {"instruction": LEGACY + "\n", "examples": ["a1"]}, "models": {"style": {"model": "gpt-image-2", "quality": "medium"}, "check": {"model": "gpt-6.1-terra", "effort": "medium"}}}` (no `defaults_version`) | instruction `STYLE_INSTRUCTION`; examples `["a1"]`; style quality `low`; check effort `medium` (only the style quality migrates) | MIG.3 |
| IC1·C5(b) | `from_slot` (unit) | no `defaults_version`: instruction "My own words", quality `"high"`; then `defaults_version: 2` with quality `"medium"` and the legacy text | kept as saved; then kept as saved (a version-2 slot is never migrated) | MIG.3, 08D §16 items 1, 3 |
| IC1·C5(c) | settings save (App) | stored slot `{"style": {"instruction": LEGACY}, "models": {"style": {"model": "gpt-image-2", "quality": "medium"}}}`; save `{"max_corrections": 3}` | the file's slot then holds `defaults_version` 2, `max_corrections` 3, no legacy instruction, style quality `"low"`; the engine reads instruction `STYLE_INSTRUCTION`, quality `low` | MIG.4 |
| IC1·C5(d) | settings save (App) | after C5(c), save `{"models": {…style quality "medium"…}}` (as "Save models" sends) | read back `medium` (the owner's choice now stays) | MIG.4, 08D §16 item 3 |
| IC1·C5(e) | settings save (App) | a slot with an edited instruction; save `{"style": {"examples": []}}` (the screen's Reset) | instruction `STYLE_INSTRUCTION` | MIG, 08D §16 item 1 (Reset) |

### Delegated choices
Whether `migrate_patch` is also called by `illustrator_settings_save` directly (one place is enough if every save goes
through `prepare`) · the unit-test module layout.

### Unit test commands
`cargo test -p psm-illustrate --test engine id1_render::` · `cargo test -p psm-research --lib illustrator::` · `cargo
test -p psm-research --test engine ic1_style:: id2_calls::` · `cargo test -p psm-testkit --test suite illustrator::` ·
`cargo clippy --workspace --all-targets -- -D warnings`

## Unit 3 — Starting lines by meaning, Add line, line edits, shared side and row refused

**Unit id:** `IC1·U3` · **Rows:** IC1·C6–C9 · **Changes app files:** yes (core, desktop commands, settings UI)

### Goal
Shaper's finding 3 plus a defect found in planning: `DimensionGuideService::line_set` refuses any write for a dimension
the view already has (`dimension_already_in_view`, `services/dimension_guide.rs` ~:267), while the line editor saves
every side, row and rule change of an existing line through `line_set` (`DimensionLineEditor.tsx` `save`/`patch`), so
no existing line could ever be moved: the owner's Height and Depth stayed on bottom row 0. SL.1–SL.5: starting lines by
meaning, `line_add` on the next free row, `line_set` updating an existing line, the refusal of a shared side and row
(`line_place_taken`, through `Error::code_and_data`), the import's same refusal; the editor's Add line calls
`dimension_guide_line_add` and shows the refusal.

### Read first
Master plan §4.9, §5 SL, IS6 (amended) · `crates/core/src/{services/dimension_guide.rs, domain/dimension_guide.rs,
error.rs (code_and_data)}` · `crates/testkit/tests/suite/illustrator/id2_guide.rs` ·
`apps/desktop/src-tauri/src/commands/{dimension_guide.rs, items.rs (error mapping)}` ·
`apps/desktop/src/features/settings/DimensionLineEditor.tsx` · `apps/desktop/src/services/dimensionGuide.ts` ·
`apps/desktop/src/features/settings/__tests__/id3_line_editor.test.tsx`.

### Files
New: `crates/core/src/mechanisms/dimension_guide.rs` (SL.1–SL.3 functions; `mechanisms/mod.rs`),
`crates/testkit/tests/suite/illustrator/ic1_guide.rs`, `apps/desktop/src/features/settings/__tests__/
ic1_line_editor.test.tsx`. Edited: `crates/core/src/{services/dimension_guide.rs, error.rs, mechanisms/mod.rs}`,
`apps/desktop/src-tauri/src/{commands/dimension_guide.rs, lib.rs (specta_builder)}`, `apps/desktop/src/services/
{dimensionGuide.ts, bindings.ts (generated)}`, `apps/desktop/src/features/settings/DimensionLineEditor.tsx`,
`crates/testkit/tests/suite/illustrator/{mod.rs, id2_guide.rs (re-derived rows)}`, `crates/research-tool/tests/tool/id2_guide.rs` (the C8(d) boundary test; orchestrator 2026-12-07), `apps/desktop/src/features/settings/__tests__/id3_line_editor.test.tsx` (re-derived rows).

### Core mechanisms (the only functions with unit tests)
`mechanisms::dimension_guide::{is_height, starting_lines, next_free_row}`.

### Ordered tasks
1. `is_height`, `starting_lines`, `next_free_row` (SL.1–SL.3) with unit tests.
2. `view_add` uses `starting_lines`; new `line_add` (SL.3); `line_set` updates an existing line and refuses a taken
   place (SL.4); `replace` (the import) refuses a taken place (SL.5); `Error::LinePlaceTaken {side, row, line_id}`,
   code `line_place_taken`, data `side`, `row` (0-based), `line_id`.
3. Command `dimension_guide_line_add(view_id, dimension_id)`; bindings regenerated.
4. The editor: Add line calls `dimensionGuideLineAdd`; a `line_place_taken` refusal shows under Side as
   "<Side> row <row + 1> already has a line" (+ the holder's name when known).
5. Tests.

### Criteria (4 criteria, 13 rows)
Boundary: `DimensionGuideService` through the App (testkit, as ID2·C3–C6) with the fake shop's dimension fields;
`mechanisms::dimension_guide` (unit); the desktop command's error answer (desktop crate test module, as ID2·C29(c));
the line editor with Vitest (services mocked at `services/dimensionGuide.ts`).
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| IC1·C6(a) | `view_add` | the owner's sideboard guide: dimensions `custom.height_dimension` "Height", `custom.width_dimension` "Width", `custom.depth_dimension` "Depth", in that order | the view's lines: Width extent bottom row 0 straight, Height extent right row 0 straight; no Depth line | SL.2, 08D §16 item 4 (shaper's finding 3) |
| IC1·C6(b) | `view_add` | dimensions: key `custom.matt_a` labelled "Höjd", key `custom.bredd` (label "Bredd") | `custom.matt_a` on the right, `custom.bredd` at the bottom | SL.1, SL.2 |
| IC1·C6(c) | `view_add` | (1) Width, Depth only; (2) "Seat height", "Height" only; (3) no dimensions | (1) Width bottom row 0, nothing on the right; (2) "Seat height" right row 0, nothing at the bottom; (3) no lines | SL.2 |
| IC1·C6(d) | `is_height` (unit) | ("custom.HEIGHT_dim", None); ("custom.x", Some("Hauteur totale")); ("custom.x", Some("Höhe")); ("custom.altura", None); ("custom.width", Some("Width")); ("custom.depth", None) | true, true, true, true, false, false | SL.1 |
| IC1·C7(a) | `line_add` | a side view holding Depth at bottom row 0; add Height; then add Width | Height extent right row 0; Width extent bottom row 1 | SL.3, 08D §16 item 4 |
| IC1·C7(b) | `line_add` | a view with bottom rows 0 and 2 taken; add a non-height dimension | bottom row 1 | SL.3 (next free row) |
| IC1·C7(c) | `line_add` | a dimension the view already has a line for | `dimension_already_in_view`; the guide unchanged | SL.3, IS6 |
| IC1·C8(a) | `line_set` | the view's Height line (right row 0); set its spec to `{"rule": "extent", "side": "left", "row": 0}` | the same line id and position, now left row 0; the view still has one Height line (today: `dimension_already_in_view`) | SL.4, 08D §5.1 (the defect found in planning) |
| IC1·C8(b) | `line_set` → desktop command | Width at bottom row 0; set Depth's line to bottom row 0 | `line_place_taken` with data `side` "bottom", `row` "0", `line_id` = Width's line; the guide unchanged; the desktop command answers code `line_place_taken` | SL.4, `Error::code_and_data` |
| IC1·C8(c) | `line_set` | an older guide (written through the store) with Height and Depth both at bottom row 0; change Depth's rule to `gap` keeping bottom row 0; then move Depth to bottom row 1 | accepted (its place did not change); then accepted | SL.4 (older guides stay editable) |
| IC1·C8(d) | `guide-set` import (`psm_research_tool::run_with`) | a file whose Front view has two lines on bottom row 0 | exit 1, the message names the view, side and row; the store unchanged | SL.5, IS7 |
| IC1·C9(a) | `DimensionLineEditor` | Add line → pick "Height" | `dimensionGuideLineAdd(view id, Height's id)` called once (no `dimensionGuideLineSet`); the added line is selected | SL.3, 08D §16 item 4 |
| IC1·C9(b) | `DimensionLineEditor` | change the selected line's Side to Bottom; the mock rejects with code `line_place_taken`, data side "bottom", row "0" | an alert under Side containing "Bottom row 1 already has a line"; the line's shown side unchanged | SL.4, 08D §16 item 4 |

### Delegated choices
Store method names · whether `line_add` is also offered to the import · the exact refusal sentence beyond "<Side> row
<n> already has a line".

### Unit test commands
`cargo test -p psm-core --lib dimension_guide` · `cargo test -p psm-testkit --test suite illustrator::` · `cargo test -p
psm-research-tool` · `cargo test -p psm-desktop export_bindings` · `cargo test -p psm-desktop --lib` (the command's
error answer) · `cd apps/desktop && npx vitest run src/features/settings` · `npm run typecheck` · `cargo clippy
--workspace --all-targets -- -D warnings`

## Unit 4 — Large view closes on a photo choice; its buttons always visible

**Unit id:** `IC1·U4` · **Rows:** IC1·C10–C11 · **Changes app files:** yes (workspace UI)

### Goal
Shaper's finding 4, 08D §16 item 5: `DimensionsStrip` keeps `openView` while the workspace's active photo changes, and
`DimensionStage` swallows the arrow keys (`WORKSPACE_KEYS`); the owner's screenshot shows the action row cut off at the
window's bottom. After this unit: any choice of a photo (a tile, the arrow keys, the phone following, a newly arrived
shot making itself active) closes the large view and the stage shows that photo; the large view's buttons are always
fully visible.

### Read first
Book 08D §7.1, §16 item 5 · `apps/desktop/src/features/workspace/{DimensionsStrip.tsx, DimensionStage.tsx, Stage.tsx,
PhotoPanel.tsx, WorkspacePage.tsx, useWorkspaceState.ts (setActiveId, step, registerActivePhoto), workspace.css}` ·
`__tests__/{id3_strip.test.tsx, id3_place_send_keep.test.tsx, p08_workspace_ui.test.tsx}` ·
`apps/desktop/src/phone/__tests__/lv6_dock.test.tsx` (how a test loads a stylesheet into jsdom).

### Files
New: `apps/desktop/src/features/workspace/__tests__/ic1_large_view.test.tsx`. Edited:
`apps/desktop/src/features/workspace/{DimensionsStrip.tsx, DimensionStage.tsx, PhotoPanel.tsx, WorkspacePage.tsx and/or
useWorkspaceState.ts (a photo-choice signal), workspace.css}`.

### Core mechanisms (the only functions with unit tests)
None.

### Ordered tasks
1. A photo-choice signal from the workspace to the strip: the active photo id plus a counter that every choice
   increments (tile click, arrow step, a new photo made active by `photo_added`, an undo's jump), so choosing the
   already active tile also counts.
2. `DimensionsStrip` closes the large view (and Place points) when the signal changes after it was opened.
3. `DimensionStage` no longer holds the arrow keys (they reach the workspace); it still holds `a`, `c`, Backspace,
   Delete, Space, `f`, `i` (the photo under it is not approved or deleted by them).
4. CSS: the large view stays inside the stage; the drawing area shrinks, the action row never does.
5. Tests.

### Criteria (2 criteria, 6 rows)
Boundary: the workspace page with services mocked as `p08_workspace_ui.test.tsx` mounts it (photos, a session with a
Dimensions card in `to_check` with a drawing); the stylesheet `workspace.css` loaded into jsdom as `lv6_dock.test.tsx`
does.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| IC1·C10(a) | workspace page | open Front's large view; click the tile of another photo | no element with role dialog "Front drawing"; the stage shows the clicked photo | 08D §16 item 5 |
| IC1·C10(b) | workspace page | open the large view; press ArrowRight (focus in the large view) | the large view is gone; the active photo is the next one in display order | 08D §16 item 5 (shaper's finding 4) |
| IC1·C10(c) | workspace page | open the large view; a `photo_added` session event arrives (a shot from the phone or the camera; `useWorkspaceState` makes it active); separately, an undo jumps to another photo (the `registerActivePhoto` handler) | the large view is gone each time; the new active photo is shown | 08D §16 item 5 |
| IC1·C10(d) | workspace page | open the large view while photo P is active; click P's tile | the large view is gone; P is shown | 08D §16 item 5 |
| IC1·C11(a) | `DimensionStage` with `workspace.css` loaded | the large view open (drawing shown); then Place points open | computed `flex-shrink` of `.dimension-stage-actions` is `0` and it is not inside `.dimension-stage-body`; `.dimension-stage-body` has `min-height: 0px` and `overflow: hidden`; `.dimension-stage` is `position: absolute` with all four insets `0px` | 08D §16 item 5 (buttons always visible) |
| IC1·C11(b) | workspace page | open the large view; press `a`, then Delete | the active photo's class is unchanged and nothing is deleted (the keys stay held) | 08D §7.1 (regression guard) |

### Delegated choices
How the choice signal travels (prop, context or callback) · whether Place points asks before closing (it does not need
to: the points are not saved until Done).

### Notes
- jsdom has no layout; C11(a) asserts the CSS contract and the manual try-out checks it on a short window.

### Unit test commands
`cd apps/desktop && npx vitest run src/features/workspace` · `npm run typecheck`

## Closing gate (once, after the last unit; replaces the template's closing gate)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` ·
`cd apps/desktop && npm run typecheck` · `npm test`.

## Guide files (flow §7A)
`docs/guide/02_architecture.md` §`crates/illustrate` (the house palette snap replaces the drawing's colour reduction;
catalogue line style; stacking) and §Dimension illustrator (starting lines by meaning, `line_add`, `line_set` updates) ·
`docs/guide/04_change_impact.md`: a row "the house palette (`palette.rs`) ↔ the shipped style text (`ports.rs`
`STYLE_INSTRUCTION`): changing one colour changes the other, and the saved-settings migration (MIG) names the old text"
and the `illustrator` slot row (MIG, `defaults_version`) · `docs/guide/03_rules_and_principles.md` §Dimension
illustrator rules: one rule "two lines of a view never share a side and row; the drawing stacks older ones outward".

## Review mode
The reviewer reads the units in order and runs, once: `cargo test -p psm-illustrate` · `cargo test -p psm-research --lib
illustrator::` · `cargo test -p psm-research --test engine ic1_style::` · `cargo test -p psm-testkit --test suite
illustrator::` · `cd apps/desktop && npx vitest run src/features/settings src/features/workspace` · clippy, fmt. The
implementer's full-suite stamp stands. Only B1–B4 block. Also check, by reading: the drawing is never passed through
`reduce_colours` before the snap; no line-only colour appears in an image with no lines; the re-derived rows keep their
old intent; `line_set` never creates a second line for a dimension in a view. Also open one composed `sideboard_front.v2`
WebP (the CLI `psm-illustrate draw`) and look at it: outlines dark, fills cream/white, lines light with slash ticks.
Notes go to `docs/implementation/backlog_illustrator/IC1_look_and_defects.md`.

## Manual try-out (the narrative is built from this)
On the work Mac, with the signed build. A Redraw costs about $0.02 with low quality plus $0.003 for the check.
1. Open a sideboard session that has a drawing; press **Redraw** on its card. The new drawing has dark warm outlines,
   cream wood and grey handles, no shadow under it, on a white page; the lines are light grey with short slashes at
   the ends and the number sits in a gap of the line, larger than before; the height's number reads bottom to top.
2. Settings → Dimensions → Sideboards: make a **new view**. Width is at the bottom and Height on the right.
3. On the side view: remove a line, then **Add line** for Height. It lands on the right; add Depth: it lands at the
   bottom on the next free row. Move a line to a side and row another line uses: the screen says that row already has
   a line.
4. In a session, open a drawing large, then click a photo tile (and once press the arrow key): the large view closes
   and the photo shows. Make the window short: the buttons under the large drawing stay visible.
5. Settings → Illustrator: the style text is the new one and Quality reads `low` (unless you had changed them).

## Review log
- 2026-12-07, codex implement r1: Built the house palette and catalogue lines, migrated the default style and quality,
  added meaning-based guide lines and occupied-place refusals, and closed the large view on every photo choice. The
  four unit checkpoints are `b53194a6`, `99d402d6`, `79f14e36`, `b1ecb3c1`. Assumptions: a photo-choice counter
  travels as a prop, Place points closes without asking, and the import's coded refusal carries the view name in a
  dedicated error variant. Deviations: C8(d) names `psm_research_tool::run_with` as its test boundary, but Unit 3's
  file perimeter excludes the research-tool test file and crate; the in-perimeter test covers `replace` and unchanged
  storage, not the named CLI boundary. Unit 3 also re-derived the existing line-editor UI test. The full Rust gate
  stopped at Apple Vision's model-load failure in `id1_clearing::id1_c2b_vision_cutout` (environmental under this plan);
  build, clippy, fmt, typecheck, and 1,775 desktop tests passed. The tracker remains blocked pending a perimeter
  correction and the C8(d) boundary test.
- 2026-12-07, orchestrator: the C8(d) block is a plan perimeter gap, not a product question. Unit 3's Files list now
  also permits `crates/research-tool/tests/tool/id2_guide.rs`. The orchestrator added
  `id2_guide::ic1_c8d_guide_set_refuses_two_lines_on_one_place` there (through `psm_research_tool::run_with`:
  exit 1, the message names Front, bottom, row 0, and `guide-show` is unchanged); `cargo test -p psm-research-tool
  --test tool id2_guide` passes 4/4. The Vision row ran on the host: `cargo test -p psm-illustrate` passes 71/71,
  `id1_c2b_vision_cutout` included. The implementer's handoff is set to DONE and the run resumes at review.
- 2026-12-07, opus review r1: **CHANGES_REQUESTED** (tree `8be74d37`; handoff
  `handoffs/reviewer/handoff_IC1_look_and_defects_review_r1.md`). Perimeter = declared paths; Review-mode checks green
  (illustrate 71+2, research lib 5, ic1_style 5, testkit illustrator 62, vitest settings+workspace 473, clippy, fmt).
  Verified correct: HL snap (no reduction before it; C1(c) identity), LS in `line_svg` incl. stacked offsets (probe),
  MIG read/save, SL service rules and import refusal, line editor, photo-choice closing, re-derived rows. Blocking:
  **B1-1** `compose`'s number-gap clearing uses the stored row, so a stacked line cuts a number-sized hole into the
  inner line (probe: extra 211-px hole; also runs with numbers off) — fix in `compose.rs`; **B1-2** the arrow-key
  nudge in Place points now also steps the workspace photo, closing Place points and losing the points (probe) — fix
  in `PlacePoints.tsx`/`DimensionStage.tsx` + one test; **B2-1** C3(a) test never reads the drawn offsets; **B2-2**
  C2(c) test cannot tell ticks from arrowheads or see the gap; **B2-3** C2(e) test omits end boxes, number and right
  line, one fixture instead of 15. 8 notes in `backlog_illustrator/IC1_look_and_defects.md`.
- 2026-12-07, codex fix r2: Resolved all five blocking findings. `compose` now clears number halos at the same
  stacked row used by `line_svg`, and only when numbers are enabled. Place points stops a consumed arrow nudge from
  reaching the workspace keyboard. C3(a) now reads the extent and gap SVG offsets and checks the composed extent row;
  C2(c) parses tick and line paths for the specified slash lengths and gap; C2(e) checks end boxes, number pixels,
  and the right line across all 15 fixtures. The 12 IC1 engine tests and 192 workspace tests pass; clippy, fmt and
  typecheck pass. `cargo test -p psm-illustrate` passed 70/71; the existing Vision cutout test could not load its
  Apple Neural Engine model in this sandbox, as the plan anticipates. No divergences.
- 2026-12-07, opus re-review r2: **APPROVED_WITH_NOTES** (tree `342ce635`, clean; handoff
  `handoffs/reviewer/handoff_IC1_look_and_defects_review_r2.md`). Perimeter: fix checkpoint `856c05d8` touched only
  the files B1-1/B1-2/B2-1..3 allowed plus its handoff and this plan's tracker/log. Checks: `cargo test -p
  psm-illustrate` 71 + 2 passed (Vision included, host) · vitest `src/features/workspace` 26 files / 192 passed ·
  typecheck, `cargo clippy -p psm-illustrate --all-targets -D warnings`, `cargo fmt --check` clean. Resolved: B1-1
  (`compose` clears at the `stacked_rows` row, only with numbers on; C3(a) checks the composed extent row outside its
  own gap, where the old stored-row hole fell); B1-2 (`stopPropagation` in Place points' window-capture handler; the
  workspace's window-bubble listener no longer sees a consumed nudge; `DimensionStage`'s capture listener ignores
  arrows; new C11(b) test); B2-1 (offsets read from `d`), B2-2 (slash geometry, length, split, anchor in the bottom
  gap), B2-3 (15 fixtures, end boxes, number, right line, zero highlight with none). Triage: nothing blocking left.
  2 notes in `backlog_illustrator/IC1_look_and_defects.md` (C2(e) end-box measure met by the line alone — plan row
  wording; C2(c) tick-at-end and vertical anchor not asserted).
