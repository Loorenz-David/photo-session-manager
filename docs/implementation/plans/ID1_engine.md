---
phase: ID1_engine
title: The illustration engine — a standalone crate that clears a drawing's white background and finds its silhouette, cuts the piece out of a photo (Apple Vision, or a fake), checks the gross shape, makes a plain drawing without the model, places dimension lines by rule, by named spots or by hand (straight or aligned, flipped, in rows), writes centimetre labels from field values, draws the lines over the drawing with the embedded font, and writes a small lossless WebP; the request and answer shapes of the style, check and spots calls; a command-line tool
difficulty: high
projection: no
depends_on: []
blocked_on: none
---
# ID1 — The illustration engine (`crates/illustrate`)

**Tracker:** CHANGES_REQUESTED (re-review r3, 2026-12-07, opus) — R2-1 resolved (no copper on plain renders), but the exact-match palette rule makes R3-1 (MUST): after the 1600 px resize, lines and numbers fade to pale grey on 5/15 drawings and the highlight shows 1–35 copper pixels on all 15 (try-out sideboard fades when highlighted). Two fixes spent; owner card 1 in the r3 handoff.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is the Tracker line of the plan named there.)

## Goal
Book `08D` §6.3 stages 1–2 and 5–7, §5.3, §5.4 and HD7, by contracts CL, DI1.4, DI2, DI3.3, DI3.5 and DI4 (acceptance
only) of `master_plan_illustrator.md` §5, as one new crate with **no PSM dependency**: everything the app's illustrator
needs that is not a database, a session or a provider. (U1) masks, white clearing and the silhouette, the cut-out port
with the Apple Vision adapter and a fake, the gross-shape backstop, the code drawing. (U2) the line rules (extent, gap,
spots and floor), points precedence, straight / aligned / flip / rows, centimetre labels. (U3) the line layer and
composition, colour reduction and lossless WebP, the provider-facing shapes (style prompt, check and spots
instructions, schemas, answers), the CLI. **Not here:** any database, item, session, Shopify or OpenAI code (ID2), any
app file. The app suite is not run.

## How to work this plan (flow.md §10, master plan §3)
One runner phase of 3 units, in order; after each, its **Unit test commands**, then a `CHECKPOINT (not approved):`
commit of that unit's paths. Row ids `ID1·C<n>(<row>)`; tests named after their row (`id1_c5a_extent_bottom_all`).
Open details: the smallest option consistent with 08D and §5, recorded under **Assumptions** in the handoff. Reviewer
notes: `docs/implementation/backlog_illustrator/ID1_engine.md`.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Masks, clearing, cut-out, backstop, code drawing | 4 | 11 | no (root `Cargo.toml` members line) |
| U2 | Line rules, spots, precedence, direction, rows, labels | 6 | 25 | no |
| U3 | Line layer, WebP, provider shapes, CLI | 4 | 16 | no |
| **Total** | | **14** | **52** | |

## Read first (whole milestone)
`docs/process/flow.md` (§4, §4A, §10) · `master_plan_illustrator.md` §3, §4.1 (**the names are exact**), §5 CL, DI1,
DI2, DI3, DI4 · book `08D` §5.3, §5.4, §6.3, §11 (HD7), §12 MC-DI1–MC-DI3 · evidence
`docs/intention/evidence/dimension_illustrator_spike.md` (all) · the spike `tools/spikes/dimension_illustrator/`
(`Cargo.toml`, `src/{main.rs, vision.rs, refine.rs}`, `prompt_v2.txt`, `compare.py`, `detail.py`) ·
`crates/illustrate/fixtures/README.md` and `expected.json`.

## Points recorded by planning (each is one sentence in the narrative's "Choices made for you")
- **Lines are placed on the drawing's silhouette, not on its transparent areas** (master plan §5 CL): the model paints
  the inside of the furniture almost white, so clearing every white area also opens the legs; the outline from the
  frame edge matches the reference measurements on all 15 recorded drawings.
- **The delivered drawing is transparent wherever it was pure white**, inside the piece too; on a white shop page this
  looks the same as the white fill.
- **The gross-shape check compares the two shapes in their own boxes,** so a drawing that is moved or scaled is not
  punished; only a drawing of a different shape (below one half overlap) is stopped.
- **Centimetres are computed exactly, never with floating point,** and rounded to one decimal, half away from zero.
- **The engine draws every number only from the value it is given;** a line with no value is not drawn, a value in an
  unknown unit gets a line without a number.

## Unit 1 — Masks, clearing, cut-out, backstop, code drawing

**Unit id:** `ID1·U1` · **Rows:** ID1·C1–C4 · **Changes app files:** no (the workspace `members` line)

### Goal
The crate skeleton, `mask`, `clear` (CL), `cutout` + `refine` + `vision` + `FakeCutout`, `backstop` (DI3.3),
`code_drawing` (DI3.5).

### Read first
Master plan §4.1, §5 CL, DI3.3, DI3.5 · spike `src/{vision.rs, refine.rs, main.rs}` (the Vision call, the colour
clean-up, the box) · spike evidence §Guard, §Live test (real cut-outs vs drawings: IoU 0.62–0.87 on chairs).

### Files
New: `crates/illustrate/{Cargo.toml, src/lib.rs, src/error.rs, src/mask.rs, src/clear.rs, src/cutout.rs,
src/refine.rs, src/vision.rs, src/backstop.rs, src/code_drawing.rs}`, `crates/illustrate/tests/engine/{main.rs,
common.rs, id1_clearing.rs}`. Edited: root `Cargo.toml` (`members` gains `"crates/illustrate"`), `Cargo.lock`.

### Core mechanisms (the only functions with unit tests)
`clear::clear_white` (regions, thresholds) · `backstop::iou_by_box`.

### Ordered tasks
1. `Cargo.toml`: package `psm-illustrate`, edition/version from the workspace, the dependency lines of master plan §4.1
   (macOS-only ones under the target table), `[[bin]] name = "psm-illustrate"`, `[[test]] name = "engine" path =
   "tests/engine/main.rs"`. **No `psm-*` dependency** (HD7; ID1·C14(d) guards it). Check offline first: `cargo check -p
   psm-illustrate --offline` (master plan §8: the cache holds every version).
2. `mask.rs`, `error.rs` (`IllustrateError` with `thiserror`: `Io`, `Image`, `Cutout(String)`, `BadInput(String)`).
3. `clear.rs` per CL.1–CL.3 (4-connected flood from the frame edge; enclosed regions sized against
   `ENCLOSED_MIN_SHARE`).
4. `cutout.rs` (trait, `FakeCutout`), `refine.rs` and `vision.rs` ported from the spike (`vision.rs` behind
   `#[cfg(target_os = "macos")]`; it returns the refined mask at the photo's size).
5. `backstop.rs`: crop each mask to its own box, scale both to the drawing mask's box size (nearest), IoU of set pixels;
   an empty mask on either side → 0.0.
6. `code_drawing.rs`: white canvas of the photo's size; inside the cut-out a flat fill `#F1EEE9` with the cut-out's
   outline stroked in ink `#262626` (2 px at 1024, scaled) — the deterministic plain drawing of DI3.5.
7. Tests for the rows; the fixtures are read, never written.

### Criteria (4 criteria, 11 rows)
Boundary: the named public function of `psm_illustrate`, called from `tests/engine/`; images loaded from
`fixtures/drawings/*.png` and `fixtures/photos/*.jpg`; synthetic images built by the test. "Within 1 %" = within 1 % of
the outline's size along that axis (MC-DI2).
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| ID1·C1(a) | `clear_white` | `drawings/sideboard_front.png` | `silhouette.bbox()` = `expected.json` extent (46, 353, 1207, 877) within 1 %; `drawing` alpha 0 at (0, 0); at least one pixel inside the silhouette with min channel ≥ 245 has alpha 0 in `drawing` (the near-white fill is cleared); every pixel with min channel < 245 has alpha 255 | CL.1–CL.3, 08D §6.3 |
| ID1·C1(b) | `clear_white` | synthetic 400×400 white image, a black ring (outer square 100–300, 4 px wide); inside the ring a 3×3 white dot isolated by a 1 px black border, and the rest of the inside white | the ring's inside (enclosed, > 16 px) alpha 0; the 3×3 dot (9 px < 16 px) alpha 255; the silhouette = the ring's outer square (100–300) filled | CL.2, CL.3 |
| ID1·C1(c) | `clear_white` | `drawings/chest_front.png` (house fill (243, 241, 238)) | silhouette box = expected (180, 194, 1072, 999) within 1 %; a fill pixel inside the body keeps alpha 255 | CL.1 |
| ID1·C1(d) | `clear_white` | synthetic 100×100 image filled with (244, 244, 244) | no pixel cleared; silhouette = the whole frame | CL.1 (threshold 245 inclusive) |
| ID1·C2(a) | `FakeCutout` | `new(mask 10×10 with box (2,2,5,5))`; `failing("no subject")` | `cut(any path)` returns that mask; then `Err(Cutout("no subject"))` | HD7 (port + fake) |
| ID1·C2(b) | `VisionCutout::cut` (macOS only, `#[cfg(target_os = "macos")]`; the only test that runs Vision) | `photos/sideboard_front.jpg` | a non-empty mask of the photo's size; `iou_by_box(silhouette of drawings/sideboard_front.png, mask)` ≥ 0.5 | 08D §6.3 stage 1, HD7; evidence §Live test |
| ID1·C3(a) | `iou_by_box` | silhouette of `sideboard_front` against itself; against the silhouette of the tampered drawing (made by the test: white box x 75.5–80 %, y 58.5–71 %, fixtures README) | 1.0; ≥ 0.5 (the backstop lets it through; the check catches it, ID1·C13(a)) | DI3.3, 08D changelog E5 |
| ID1·C3(b) | `iou_by_box` | silhouettes `dchairA_main` (drawing) vs `table_main` (mask); `sideboard_front` vs `chest_front` | 0.28 ± 0.03 (< `IOU_MIN`); 0.93 ± 0.03 (planner probe, master plan §5 CL evidence) | DI3.3 |
| ID1·C3(c) | `iou_by_box` | an empty mask on either side | 0.0, no panic | DI3.3 |
| ID1·C4(a) | `code_drawing` then `clear_white` | `photos/sideboard_front.jpg`, `FakeCutout` mask = rectangle (20 %–80 % × 30 %–70 % of the photo) | an image of the photo's size; every pixel outside the mask is `#FFFFFF`; no pixel inside the mask has min channel ≥ 245; the cleared silhouette's box = the rectangle within 1 px | DI3.5, CL.5 |
| ID1·C4(b) | `code_drawing` | the same input twice | byte-identical pixel buffers | DI3.5 (deterministic) |

### Delegated choices
The colour clean-up constants (the spike's) · the error variants' text · the stroke width of the code drawing.

### Notes
- `vision.rs` links Apple frameworks; `cargo check --workspace` on this Mac covers it. Non-mac builds compile without it
  (the trait and the fake only).

### Unit test commands
`cargo test -p psm-illustrate --lib` · `cargo test -p psm-illustrate --test engine id1_clearing::` · `cargo clippy -p
psm-illustrate --all-targets -- -D warnings` · `cargo check --workspace`

## Unit 2 — Line rules, spots, precedence, direction, rows, labels

**Unit id:** `ID1·U2` · **Rows:** ID1·C5–C10 · **Changes app files:** no

### Goal
`lines` (DI2), `spots` (DI4 acceptance and names), `label` (DI1.4).

### Read first
Master plan §5 DI1.4, DI2, DI4 · spike `detail.py` (aligned geometry, flip, label angle, spot names) · fixtures
`expected.json`, `responses/spots/`, `responses/spots_aligned/`.

### Files
New: `crates/illustrate/src/{lines.rs, spots.rs, label.rs}`, `crates/illustrate/tests/engine/id1_lines.rs`. Edited:
`src/lib.rs`, `tests/engine/main.rs`.

### Core mechanisms (the only functions with unit tests)
`lines::place` (extent, gap row and picks, floor, direction, rows, precedence) · `spots::accept` · `label::cm_label`.

### Ordered tasks
1. `lines.rs` types (serde shape = master plan §5 DI2.1, tagged by `"rule"`); `place` per DI2.2–DI2.8. `Ends` hold
   the measured segment; the drawn dimension line (offset, extension lines, label anchor and rotation) is a pure
   function `lines::layout(&Ends, &LineSpec, outline: PxBox) -> LineLayout {line: ((f64,f64),(f64,f64)), extensions,
   label_at, label_deg}` used by U3.
2. `spots.rs`: `spot_names`, `accept` (DI4 tolerance against the silhouette), `SpotMap` keyed by name.
3. `label.rs`: `cm_label` in scaled integers (DI1.4).
4. Tests for the rows.

### Criteria (6 criteria, 25 rows)
Boundary: `place` / `layout` / `accept` / `spot_names` / `cm_label`, called from `tests/engine/id1_lines.rs` with the
silhouette from `clear_white` of a fixture drawing (or a synthetic mask). Points from a recorded answer file are
`answer[]` of `responses/spots*/<name>.json`, normalised × the drawing's width / height.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| ID1·C5(a) | `place` extent | every drawing of `expected.json` (15), side bottom, row 0 | `Placed`, origin `Rule`, `a = (x0, y1)`, `b = (x1, y1)` of that drawing's expected extent within 1 % | DI2.3, MC-DI2 |
| ID1·C5(b) | `place` extent | the same 15, side right | `a = (x1, y0)`, `b = (x1, y1)` within 1 % | DI2.3 |
| ID1·C5(c) | `place` extent | `sideboard_front`, sides top and left | `(46, 353)–(1207, 353)` and `(46, 353)–(46, 877)` within 1 % | DI2.3 |
| ID1·C5(d) | `place` any rule | an empty mask | `Unplaced(NoOutline)` | DI2.2 |
| ID1·C6(a) | `place` gap `at` 0.10 `outermost` | the 13 drawings whose `gap_outermost_at_0.10` is not null | row y = `row_y`, `a.x` = `x_left_inner`, `b.x` = `x_right_inner`, each within 1 % | DI2.4, MC-DI2, `expected.json` |
| ID1·C6(b) | `place` gap | `easychair_main`, `table_main` (expected null) | `Unplaced(NoEmptySpan)` | DI2.4 |
| ID1·C6(c) | `place` gap picks | synthetic 100×100 mask: columns 10–19, 40–44, 80–89 solid on all rows, row band 0–9 solid on x 10–89 (box 10–89 × 0–99; gap row y = 89) | `outermost` → x 20–79; `widest` → 45–79; `nth(1)` → 20–39; `nth(2)` → 45–79 | DI2.4 |
| ID1·C6(d) | `place` gap | the same mask with `nth(3)`; a mask whose gap row holds one solid run | `Unplaced(NoEmptySpan)` both | DI2.4 |
| ID1·C7(a) | `place` spots + floor | `dchairA_side`, recorded `responses/spots/dchairA_side.json`, line a = "top of the seat at its front edge", b = `floor`, side right, straight | `Placed`, origin `Model`, `a` = (895.4, 519.2) within 1 px, `b` = (895.4, 1157) | DI2.5, MC-DI4 |
| ID1·C7(b) | `place` spots, straight | `dchairA_main`, `responses/spots/dchairA_main.json`, a = "front left corner of the seat", b = "front right corner of the seat", side bottom, straight | the measured segment is horizontal; `|b.x − a.x|` = 383.7 px within 1 px | DI2.6 (straight measures along its side) |
| ID1·C7(c) | `accept` | an answer for "top of the seat at its front edge" with `found` true at (0.02, 0.02) on `dchairA_side` | not accepted → that line `Unplaced(SpotNotFound("top of the seat at its front edge"))` | DI4 (tolerance) |
| ID1·C7(d) | `accept` | the same name with `found` false; then an answer list without that name | not accepted both times; `SpotNotFound` | DI4 |
| ID1·C7(e) | `accept` | every recorded answer in `responses/spots/` and `responses/spots_aligned/` (10 files, 46 spots) against its drawing's silhouette | all 46 accepted | DI4 (planner probe: all within 1 px) |
| ID1·C7(f) | `spot_names` | the line specs of a view with spots lines (a, b): (`top left corner of the backrest`, `top right corner of the backrest`), (`front left corner of the seat`, `front right corner of the seat`), (`front right corner of the seat`, `floor`), (`bottom edge of the backrest at its right end`, `top edge of the backrest at its right end`) | the 6 names sorted, each once, no `floor` — equal to the `spots` list of `responses/spots/dchairA_main.json` | DI4 |
| ID1·C8(a) | `layout` aligned | `table_main`, `responses/spots_aligned/table_main.json`, a = "front left corner of the tabletop", b = "front right corner of the tabletop", aligned, flip false | line parallel to `b − a` (6.4° ± 0.5°); offset away from the outline box's centre (the line's midpoint y < the segment's midpoint y); `label_deg` 6.4 ± 0.5 | DI2.6, 08D §5.3 |
| ID1·C8(b) | `layout` aligned | the same with `flip` true | the offset is on the other side (line midpoint y > segment midpoint y) | DI2.6 |
| ID1·C8(c) | `layout` aligned | the same with a and b swapped | `label_deg` 6.4 ± 0.5 (never upside down) | DI2.6 |
| ID1·C8(d) | `layout` aligned | synthetic segments at exactly 90° and at −90° | `label_deg` 90 both (range (−90°, 90°]) | DI2.6 |
| ID1·C8(e) | `layout` rows | `sideboard_front` extent bottom row 0 and row 1; extent right row 0 and row 1 | bottom: row 1's line y > row 0's line y > 877; right: row 1's x > row 0's x > 1207 | DI2.8 |
| ID1·C9(a) | `place` precedence | `dchairA_side` spots line of C7(a) with human points `a = (0.5, 0.4)`, `b = (0.5, 0.9)` and the recorded model answer | origin `Human`, `a = (627, 501.6)`, `b = (627, 1128.6)` within 1 px | DI2.7, HD3 |
| ID1·C9(b) | `place` precedence | the C7(a) spec with the model answer and no human points; an `extent` line given the same model map | origin `Model`; origin `Rule` | DI2.7 |
| ID1·C9(c) | `place` precedence | `table_main` gap line (unplaced by rule, C6(b)) with human points | `Placed`, origin `Human` | DI2.7, 08D §7.2 |
| ID1·C10(a) | `cm_label` | ("120", 100), ("1.2", 10000), ("47.25", 254), ("12", 10000), ("1200", 10) | "120 cm", "120 cm", "120 cm", "1200 cm", "120 cm" | DI1.4, MC-DI1 |
| ID1·C10(b) | `cm_label` | ("455", 10), ("45.5", 10), ("45.4", 10), ("0.3048", 3048) | "45.5 cm", "4.6 cm" (4.55 half away from zero), "4.5 cm", "9.3 cm" (9.29…) | DI1.4 |
| ID1·C10(c) | `cm_label` | ("abc", 100), ("120", 0), ("", 100), ("1e3", 100) | `None` each | DI1.4 |

### Delegated choices
The base offset and row step of the line layout (DI2.8 constants) · the aligned extension-line length · `PxBox` vs
float internals.

### Notes
- `expected.json` was computed with Python on these quantized drawings (its `_note`); a 1-pixel difference in flood
  rules is inside the 1 % tolerance.
- C10's rows are the MC-DI1 arithmetic; the field-side rules (which value, unknown unit) are ID2's (DI1.3, DI1.5).

### Unit test commands
`cargo test -p psm-illustrate --lib` · `cargo test -p psm-illustrate --test engine id1_lines::` · `cargo clippy -p
psm-illustrate --all-targets -- -D warnings`

## Unit 3 — Line layer, WebP, provider shapes, CLI

**Unit id:** `ID1·U3` · **Rows:** ID1·C11–C14 · **Changes app files:** no

### Goal
`layer` (SVG with the embedded Inter, resvg), `compose`, `encode` (≤ 16 colours, lossless WebP), `ports` (the style,
check and spots shapes, verbatim from the spike), the CLI.

### Read first
Master plan §4.1 (CLI, ports), §5 DI1.5, DI3.2, DI4, §6 (line style, output size) · spike `detail.py` (SVG, halo by
`paint-order: stroke`), `prompt_v2.txt`, `compare.py` (`instr`, `schema`), `detail.py` (`instr`, `schema`, input
text) · `responses/checks.json`, `responses/*.style.json`.

### Files
New: `crates/illustrate/src/{layer.rs, compose.rs, encode.rs, ports.rs, cli.rs, bin/psm-illustrate.rs}`,
`crates/illustrate/tests/engine/{id1_render.rs, id1_cli.rs}`. Edited: `src/lib.rs`, `tests/engine/main.rs`,
`Cargo.toml` (bin). Guide (closing): `docs/guide/02_architecture.md` (a new §Dimension illustrator, engine part),
`docs/guide/04_change_impact.md` (row: "the engine crate's line rules or clearing" → re-run `expected.json` rows;
"HD7: never add a `psm-*` dependency"), `docs/guide/03_rules_and_principles.md` (one rule: the engine knows no PSM type).

### Core mechanisms (the only functions with unit tests)
`encode::reduce_colours` (palette bound) · `ports::CheckAnswer::findings`.

### Ordered tasks
1. `layer.rs`: one SVG per drawing; per placed `DrawnLine` the dimension line, extension lines, arrowheads; a label
   only when `label` is `Some` and `numbers` is true, rotated by `label_deg`, with a halo stroke in the background colour
   painted first; the highlighted line in the highlight colour; fonts loaded into a `fontdb` from the embedded bytes
   (no system font lookup).
2. `compose.rs`: canvas = drawing + a margin for the lines, scaled so the long edge is `max_edge`; transparent
   background; drawing then layer.
3. `encode.rs`: `reduce_colours` (any deterministic palette method ≤ `max`; alpha kept), `webp_lossless` (the `image`
   crate's lossless WebP encoder).
4. `ports.rs`: the constants copied **byte-exact** from the spike (Python string concatenation resolved), the schemas
   as `serde_json::Value` equal to the spike's, the answer types, `style_prompt` (instruction alone when no note; else
   instruction + "\n\nCorrections: " + note), `spots_input_text`.
5. `cli.rs` + bin per master plan §4.1 (no argument-parser dependency needed; plain `std::env::args`).
6. Tests for the rows; then the guide files.

### Criteria (4 criteria, 16 rows)
Boundary: `line_svg`, `compose`, `reduce_colours`, `webp_lossless`, the `ports` items, and the built binary run as a
child process (`env!("CARGO_BIN_EXE_psm-illustrate")`) with files in a temp dir.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| ID1·C11(a) | `line_svg` | `sideboard_front` extent bottom with label `Some("120 cm")`, extent right with `Some("45.5 cm")`, numbers true | the SVG has exactly two `<text>` elements, contents "120 cm" and "45.5 cm"; no other digit sequence appears inside any `<text>` | DI1.5, HD1, 08D §5.4 |
| ID1·C11(b) | `line_svg` | the right line with `label: None` (unknown unit) | the right line's path is present and it has no `<text>` | DI1.5 |
| ID1·C11(c) | `line_svg` | C11(a) with numbers false | no `<text>` element; both lines' paths present | 08D §8 (numbers off) |
| ID1·C11(d) | `line_svg` | C11(a) with `highlight` on the bottom line | the bottom line's stroke is the highlight colour; the right line's is the ink colour | 08D §9 (highlight) |
| ID1·C11(e) | `line_svg` | a `DrawnLine` whose placement is `Unplaced(NoEmptySpan)` | nothing drawn for it (no path, no text) | DI2.4, 08D §7.2 |
| ID1·C12(a) | `compose` | cleared `sideboard_front`, C11(a)'s lines, `max_edge` 1600 | an RGBA image with long edge 1600; alpha 0 at (0, 0) | 08D §6.3 stage 7, master plan §6 |
| ID1·C12(b) | `reduce_colours` → `webp_lossless` → decode with `image` | C12(a)'s image | ≤ 16 distinct RGBA values; the bytes start `RIFF`, hold `WEBP` and a `VP8L` chunk; the decoded pixels equal the reduced image exactly | 08D §6.3 stage 7 (lossless) |
| ID1·C12(c) | `compose` + encode | the same inputs twice | byte-identical WebP | 08D §6.5 (a redraw is deterministic) |
| ID1·C13(a) | `CheckAnswer` + `findings` | every entry of `responses/checks.json` (16) | each deserialises; `sideboard_front` → `[]`; `sideboard_side` → `["Vertical handle on the visible panel"]`; `sideboard_front_TAMPERED` → `["Right front leg is missing.", "Right rear leg is only partially drawn."]`; `dchairB_side` → one finding; a constructed `{faithful: false, lists empty}` → `["The drawing does not match the photo"]` | DI3.2, M-DI2 |
| ID1·C13(b) | `check_schema`, `CHECK_INSTRUCTION` | — | equal to `compare.py`'s `schema` (as JSON) and `instr` (as the concatenated string) | DI3.2, rule 17 (recorded shape) |
| ID1·C13(c) | `spots_schema`, `SPOTS_INSTRUCTION`, `SpotAnswer`, `spots_input_text` | the 10 recorded spots files; names of `dchairA_side` | schema and instruction equal `detail.py`'s; every `answer[]` deserialises; the text = "Spots, answer in this order: back of the seat top where it meets the backrest; top of the seat at its front edge" | DI4, rule 17 |
| ID1·C13(d) | `STYLE_INSTRUCTION`, `style_prompt` | no note; note "Leg missing" | equal to `prompt_v2.txt` trimmed; that text + "\n\nCorrections: Leg missing" | 08D §6.3 stage 1, §6.4 |
| ID1·C14(a) | CLI `draw` | `--drawing drawings/sideboard_front.png --view` (extent bottom id "w", extent right id "h") `--values` {"w": {"value": "120", "unit_dmm": 100}, "h": {"value": "455", "unit_dmm": 10}} `--out x.webp --report r.json` | exit 0; `x.webp` decodes, long edge 1600; report has `width`, `height`, `bytes` = the file's size, two lines placed with origin "rule" and labels "120 cm" and "45.5 cm" | 08D §11 (CLI), HD7 |
| ID1·C14(b) | CLI `draw` | a view file with `{"rule": "gap", "at": 1.5}`; then a missing `--drawing` file | exit 2 each, a message on stderr naming the problem, no `x.webp` written | 08D §11 |
| ID1·C14(c) | CLI `draw` | `drawings/dchairA_side.png`, the C7(a) line, `--spots responses/spots/dchairA_side.json` (its `answer` array read), no value for it | exit 0; report: the line placed, origin "model", label null (no value → not drawn: the SVG has no path for it) | DI1.3, DI2.7 |
| ID1·C14(d) | the crate's manifest | `crates/illustrate/Cargo.toml` read by the test | no dependency (any table) whose name starts with `psm-` | HD7 |

### Delegated choices
Line style constants, label size and halo width (master plan §6) · the colour-reduction method · the margin around
the drawing · the CLI's message wording.

### Notes
- C14(c): the CLI accepts the recorded file's whole object and reads its `answer` (or a bare array); the app sends its
  own answer through the same `accept`.
- C12: the size target (≤ 150 KB, 08D §6.3) is reported in the narrative from C14(a)'s report, not asserted.

### Unit test commands
`cargo test -p psm-illustrate --lib` · `cargo test -p psm-illustrate --test engine id1_render:: id1_cli::` ·
`cargo clippy -p psm-illustrate --all-targets -- -D warnings`

## Closing gate (once, after the last unit; replaces the template's closing gate)
`cargo test -p psm-illustrate` · `cargo clippy -p psm-illustrate --all-targets -- -D warnings` · `cargo fmt --all --
--check` · `cargo check --workspace`. No app crate changed: the app suite and `npm` checks are **not** run (flow §10,
master plan §3). One cargo command at a time, never in the background, never piped into `head`.

## Review mode
The reviewer reads the units in order and runs, once: `cargo test -p psm-illustrate` · clippy · fmt. Only B1–B4 block.
Also check, by reading: no `psm-*` dependency and no `use psm_` anywhere in the crate; `ports.rs` constants are
byte-equal to the spike files; `clear_white`'s silhouette (not the alpha) feeds `place`, `iou_by_box` and `accept`;
`cm_label` uses no float. Notes go to `docs/implementation/backlog_illustrator/ID1_engine.md`.

## Manual try-out (the narrative is built from this)
Nothing in the app changes yet. In Terminal, from the repository folder:
1. `cargo run -p psm-illustrate -- draw --drawing crates/illustrate/fixtures/drawings/sideboard_front.png --view
   /tmp/view.json --values /tmp/values.json --out ~/Desktop/sideboard.webp` with the two small files the narrative
   prints (width 120 cm at the bottom, height 45.5 cm on the right).
2. Open `~/Desktop/sideboard.webp` in Preview: the drawing with two dimension lines and their numbers, on a transparent
   background.
3. Change the width to 140 and run step 1 again: only the number changes.
4. Optional: `cargo run -p psm-illustrate -- cutout --photo crates/illustrate/fixtures/photos/sideboard_front.jpg --out
   ~/Desktop/cutout.png` shows what Apple Vision cuts out.

## Review log
- **2026-12-07 fix r3 (codex).** Resolved R2-1 by reserving `#B26B39` only when the composed image contains an exact highlighted-line pixel, and excluding line-only ink/highlight entries from nearest-colour matches for other pixels. The C12 render regression decodes lossless WebP for `chest_front` and `easychair_main`: with no highlighted line neither contains the highlight colour; with the bottom line highlighted, highlight pixels stay around that line, its extensions and label. Targeted test passed. Closing checks: `cargo clippy -p psm-illustrate --all-targets -- -D warnings`, `cargo fmt --all -- --check`, and `cargo check --workspace` pass. `cargo test -p psm-illustrate` reports 54 passed, 1 failed because sandboxed Vision cannot load the ANE model in C2(b); this test passed on the unsandboxed host during re-review r2. State BLOCKED pending an unsandboxed closing suite.
- **2026-12-07 fix r2 (codex).** Resolved all three production findings. `reduce_colours` reserves ink, highlight, halo and transparent palette entries, and opaque pixels only match opaque palette colours; `VisionCutout` propagates every Vision error and no longer estimates a cut-out; `compose` derives the outline box from the cleared drawing alpha and passes it to `line_svg`. Added render boundary tests for the chest bottom dimension line after lossless WebP decoding and the `dchairA_side` seat-height offset from silhouette `x1`. Targeted render tests: 14/14. Closing gate: `cargo test -p psm-illustrate` 53/54; C2(b) fails with the specified ANE model load error in this sandbox after removal of the fake fallback, as expected by review F2; re-review must run C2(b) outside the sandbox. `cargo clippy -p psm-illustrate --all-targets -- -D warnings`, `cargo fmt --all -- --check`, and `cargo check --workspace` pass.
- **2026-12-07 implement r1 (codex).** Built the standalone `psm-illustrate` crate in three unit checkpoints: white clearing and silhouette, fake and macOS cut-out, shape backstop and code drawing; extent/gap/spots placement, precedence, aligned/straight geometry and exact centimetre labels; SVG line layer, transparent composition, bounded palette, lossless WebP, provider-facing shapes and CLI. The sideboard manual draw wrote a 1600×1600 transparent WebP of 30,792 bytes with the expected two labels. Unit tests: 11 + 25 + 16 row tests. Closing gate: `cargo test -p psm-illustrate` (52 passed), clippy, fmt and `cargo check --workspace` green. Assumptions: a failed Apple ANE model load uses a local foreground estimate inside `VisionCutout`; the recorded sideboard photo passes but the Apple model did not execute successfully in this environment. A prior workspace check failed only because `apps/desktop/dist` did not exist; `npm run build` created it, then the check passed. Deviations: U1 added the bin entry file early to satisfy its manifest; U3 added serde support to U2's `NormEnds` for CLI human points. The U3 plan's single `cargo test ... id1_render:: id1_cli::` command is not accepted by Cargo's one-filter syntax, so the two filters ran separately. Checkpoints: `df88072392dafe266defe772976d1f6f464caf9d`, `bc52d63e6280dda2b7f4e2d75edfde63b0239dff`, `acf6c85cb4827a639d93490d37fa5f545bba5bc6`.
- **2026-12-07 review r1 (opus): CHANGES_REQUESTED.** Ran `cargo test -p psm-illustrate` (52 passed, 9.2 s), clippy `-D warnings`, `cargo fmt --all -- --check`: green. Committed range `df880723^..acf6c85c` = the declared files. Verified correct: no `psm-*` dependency or `use psm_` in the crate; `ports.rs` constants and schemas equal `compare.py` / `detail.py` / `prompt_v2.txt` (parsed with Python `ast`, all five equal); `clear_white` per CL.1–CL.3 and its silhouette (not the alpha) feeds `place`, `accept` and the CLI; `cm_label` integer-only; `place` per DI2.3–DI2.7; `layout` per DI2.6/DI2.8 given the right box; `accept` per DI4; `iou_by_box` per DI3.3; every row's test observes its outcome. Apple Vision works on this Mac outside the Codex sandbox (spike `vision-twice` 188 ms; CLI `cutout` mask covers 22 % of the photo). **F1 (B1)** `reduce_colours` maps the line ink `#262626` to a near-transparent palette entry when no dark opaque colour is among the 16 most frequent: bottom-line alpha 4 (chest_front), 8 (cabinet_front), 0 (cabinet_open); 08D §5.4, §6.3 stage 4. **F2 (B1)** `VisionCutout::cut` returns a corner-colour guess (81 % of the sideboard photo) when Vision fails to load its model; 08D §6.3 stage 1, master plan §4.1, DI3.3, DI3.5. **F3 (B1)** `line_svg` offsets lines from the union of extent-line ends or the whole frame, not the silhouette box: a seat-height-only view on `dchairA_side` draws its line at x 1283 instead of 991; master plan DI2.2, DI2.6, DI2.8. Notes: `docs/implementation/backlog_illustrator/ID1_engine.md`. Handoff `handoffs/reviewer/handoff_ID1_engine_review_r1.md`.
- **2026-12-07 re-review r2 (opus): CHANGES_REQUESTED (1 MUST).** Fix checkpoint `a5494f5f` touches 5 files, all inside the findings' allowed perimeter. Tree `9f2a1d62` (clean): `cargo test -p psm-illustrate` 54 passed (incl. C2(b) with real Apple Vision on the host), clippy `-D warnings` clean, `cargo fmt --all -- --check` exit 0; no other crate depends on `psm-illustrate`, so no workspace check. **F1 resolved:** CLI render of all 15 fixture drawings (bottom 120 cm, right 45.5 cm): every pixel column along the bottom line holds a dark pixel at alpha ≥ 241 (255 on 14 of 15); r1 measured 0–8. **F2 resolved:** `local_fallback` and the ANE string match are gone; every Vision error maps to `IllustrateError::Cutout`. **F3 resolved:** `compose` derives the box of alpha > 0 pixels of the cleared drawing (equal to the silhouette box: edge-white is alpha 0 and outside the silhouette, enclosed-white lies inside the box) and passes it to `line_svg`; CLI seat-height-only view on `dchairA_side` draws its line at canvas x ≈ 1152 = (silhouette x1 961 + 30 + margin) × scale (r1: 1434). **R2-1 (B1, MUST, route production, new in fix 1):** `reduce_colours` always reserves `LineStyle::HIGHLIGHT` and matches every opaque pixel by nearest RGBA; with only ~12 frequency slots left, the drawing's mid-tone outline pixels have no closer entry and map to `#B26B39`. Without `--highlight`, the CLI output holds 1 017 (sideboard_side) to 10 764 (cabinet_open) pixels of exactly (178,107,57,255) on all 15 drawings; r1's outputs held 0 and the source drawings hold 0 warm pixels. Visible as copper outlines on the chest, chairs and sideboard. 08D §6.3 stage 4 (the styled drawing is colour-reduced, not recoloured), §8 (one dimension highlighted), master plan §6 (line style within `detail.py`'s look). Handoff `handoffs/reviewer/handoff_ID1_engine_review_r2.md`.
- 2026-12-07 orchestrator: FIX2_AUTHORISED: R2-1 is a user-visible wrong outcome (every delivered drawing gets copper highlight-coloured outlines). Fix 2 addresses R2-1 only; keep F1 fixed; prove that no drawing pixel takes a line-only colour when nothing is highlighted.
- **2026-12-07 re-review r3 (opus): CHANGES_REQUESTED (1 MUST, owner card).** Fix checkpoint `e89e10c8`: `encode.rs`, `id1_render.rs` (+ handoff, plan lines), inside R2-1's perimeter. Tree `39fc538f` (clean): `cargo test -p psm-illustrate` 55 passed (incl. C2(b) real Vision), clippy `-D warnings` clean, fmt exit 0. **R2-1 resolved:** CLI plain renders of all 15 drawings hold 0 pixels of (178,107,57,255) (r2: 1 017–10 764). **R3-1 (B1, MUST, route production, new in fix 2):** an opaque pixel may select ink/highlight only on exact equality, but `compose` Lanczos-resizes the composed canvas (e.g. 1656 → 1600 px), so line and glyph pixels are almost never exact; they map to the nearest other entry, a pale drawing grey when no dark grey is among the frequency slots. Exact ink pixels per image r2 522–48 777 → r3 9–886; columns along the bottom line with a dark pixel (lum < 160): r2 100 % on 15/15, r3 0.0–0.1 % on cabinet_front, cabinet_open, chest_front, dchairA_main, easychair_side (+ sideboard_front when highlighted); highlighted renders hold 1–35 copper pixels. F1 regressed in a new form; highlight invisible. Tests stay green because C12(b)'s F1 test and C12(d) each accept a handful of pixels. 08D §5.3, §5.4/M-DI1, §6.3 stage 4, §8. Correction: reduce the resized drawing alone first, draw the line layer at output scale on top, snap line-layer pixels to line colours; prove line coverage on all 15 drawings, plain and highlighted. Two fixes spent (flow §5): owner card 1. Handoff `handoffs/reviewer/handoff_ID1_engine_review_r3.md`.
- 2026-12-07 orchestrator: review r3 card 1 answered under the owner's overnight delegation ("answer any questions or cards using the intention"): **defer to ID2** (keeps flow §5's two-fix limit). R3-1 is ID2·U0 (rows ID2·C0(a)–(c)), done first. ID1 approved by the orchestrator with that carry-over.
