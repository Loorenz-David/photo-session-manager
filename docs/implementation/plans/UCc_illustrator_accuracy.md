---
phase: UCc_illustrator_accuracy
title: Usage corrections, illustrator accuracy — parts matched by the side's first word and told how many, one span split by the measured lengths, measured values check and complete model points, clearer setup words and an advice list, a drawing cropped to its silhouette and centred, a failed cut-out stops the run, a backstop on position and fill
difficulty: high
projection: no
depends_on: [UCb_illustrator_status_screens]
blocked_on: none
---
# UCc — Illustrator accuracy (book `08D` §28.1–§28.4; changelog E40; corrections UC8–UC10)

**Tracker:** APPROVED (2026-12-16, opus; review r1 APPROVED_WITH_NOTES: perimeter = the declared paths of `1b18c422`, `551db2d6`, `69a1ca40` (one declared extra, `fakes.rs`); reviewer run green: `psm-illustrate` 12 + 153, research engine 744, tool 36, suite `illustrator::` 147 + `cr28_kept_views::` 15, clippy and fmt clean; all 14 rows (28 sub-rows) have a boundary test that fails on a wrong outcome; assumptions consistent with 08D §28; H1–H8 hold; implementer's full-suite stamp stands (`cr18_c7c` installer timing, as at UCb); 6 notes)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of `plans/UCb_illustrator_status_screens.md`.)

## Goal
Fewer lines left to the owner and a drawing that sits right in its frame. In the engine (`crates/illustrate`, no app
file): parts answers matched by name and the side's first word, the count in the question, one span split by the
entries' lengths (PM); a scale from the view's rule lines that corrects a model pair more than 8 % off its measured
value and completes a line with one end known (MV); the silhouette crop with a fixed border (CS.3); a backstop on
position and fill (CS.2). In the app (`crates/research`, the research tool): the run uses them; a failed cut-out stops
the run before any call with "Could not find the piece in the photo" (CS.1); the Views assistant's instruction gets the
clearer words and `guide-advice` lists the owner's lines that differ (MV.5).
**Not here:** any screen; framing (UCe); the AI review (UCd). Stored guides and drawings delivered before this milestone
are never rewritten (D13, D14).

## How to work this plan (flow.md §10; master_plan_uc_illustrator.md §3)
One runner phase of 2 units, **in order**; a `CHECKPOINT (not approved):` commit after each.
- **Row ids** `UCc·C<n>(<row>)`; tests named after their row.
- **Open details:** book `08D` §28.1–§28.4, §19 rule 4, MC-DI2–MC-DI4; `master_plan_uc_illustrator.md` §4.3 (UCc
  names), §6 PM, MV, CS, §7 D11–D14; `master_plan_illustrator.md` §5 CL, IMG, DI2, DI3, DI4; then the smallest option.
  Record under **Assumptions**.
- **U1 changes no app file** (engine crate only): its gate is `cargo test -p psm-illustrate`, its clippy and
  `cargo check --workspace` (flow §10).
- **Declared re-derivations:** `master_plan_uc_illustrator.md` §8 (UCc): `id2_c17b`, `id2_c18d`, `cr34_c14a` (the input
  text gains "— 2 expected"), `id1_render.rs` only if a row there passes a parts question (today it passes none: the
  spots-only text is unchanged), and any row pinning a delivered drawing's pixel size. List each with old and new.
- **Fixtures:** recorded files in `crates/illustrate/fixtures/` are never edited; masks and shifted drawings are built
  by the test at run time (master plan illustrator §3 "Data").
- **Reviewer notes** go to `docs/implementation/backlog_uc_illustrator/UCc_illustrator_accuracy.md`.

| Unit | What it builds | Criteria | Changes app files |
|---|---|---|---|
| U1 | Engine: parts matching and split, the count in the question, measured check and completion, the silhouette crop, the position/fill backstop | 7 | no |
| U2 | App: the run uses them, a failed cut-out stops the run, setup words, `guide-advice`, guide | 7 | yes |
| **Total** | | **14** | |

## Read first (whole milestone)
- `master_plan_uc_illustrator.md` §4.2 (`NO_PIECE_REASON`, `PLACEMENT_REASON`), §4.3, §4.6, §4.7, §5 (UC8–UC10), §6
  PM, MV, CS, §7, §8 (UCc).
- Evidence `docs/intention/evidence/usage_2026-12-15.md` §Illustrator (the table "Placed by the owner", "Extension
  parts lost by matching", "Seat depth bias", "Off-centre / wrong size").
- Code (engine): `crates/illustrate/src/{spots.rs (accepted, accept_parts), ports.rs (spots_input_text,
  SPOTS_INSTRUCTION), lines.rs (place ~320, place_parts ~429, Rule::Spots ~387), mask.rs (UCa's stats, cropped),
  clear.rs (clear_white), backstop.rs (iou_by_box)}`; tests `crates/illustrate/tests/engine/{main.rs, common.rs,
  id1_lines.rs, cr36_lines.rs}`.
- Code (app): `crates/research/src/illustrator/{run.rs (cutout ~208, check ~369, draw ~753, go ~640, result ~841),
  place.rs (place_lines ~695, parts_questions ~749, model_parts_of ~773, part_count ~676, sum_value ~574, label_for
  ~1152), images.rs (style_rect ~66), setup.rs (SETUP_INSTRUCTION ~119, setup call ~1598)}`;
  `crates/research-tool/src/{lib.rs (USAGE ~51, dispatch ~176), guide.rs (guide-show ~178)}`; tests
  `crates/research/tests/engine/{id2_runs.rs, cr34_parts.rs, va4a_setup_call.rs}`, `crates/research-tool/tests/tool/
  {main.rs, id2_guide.rs}`.

## Unit 1 — Engine

**Unit id:** `UCc·U1` · **Rows:** UCc·C1–C7 · **Changes app files:** no

### Files
New: `crates/illustrate/src/measured.rs`, `crates/illustrate/tests/engine/{ucc_parts.rs, ucc_measured.rs,
ucc_centre.rs}`. Edited: `crates/illustrate/src/{lib.rs, spots.rs, ports.rs, clear.rs, backstop.rs}`,
`crates/illustrate/tests/engine/main.rs`.

### Core mechanisms (the only place unit tests are allowed; tested here through their public functions)
- `side_word`, `split_span` (PM.1, PM.3) — C1, C3.
- `measured::{scale_of, correct, complete}` (MV.1–MV.3) — C4, C5.
- `crop_to_silhouette` (CS.3) — C6; `placement_differs` (CS.2) — C7.

### Ordered tasks
1. PM in `spots.rs` / `ports.rs` (the count line; update the module comment "the count is never sent").
2. `measured.rs` per MV.1–MV.3.
3. `crop_to_silhouette`, `placement_differs` per CS.2–CS.3.

### Criteria (7 criteria)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| UCc·C1(a) | `accept_parts` | a mask; answers `{name: "Extension", side: "top, left to right", found: [2 parts on the mask]}` | the map has key `("extension", "top")` with the 2 parts sorted by x | 08D §28.1; PM.1; evidence "9 found both leaves but were dropped" |
| UCc·C1(b) | same | sides "Top", "TOP — left to right", " left, top to bottom" | keys `"top"`, `"top"`, `"left"`; a left side's parts sorted by y | PM.1 |
| UCc·C2 | `spots_input_text` | names `["seat front"]`, one question `{name: "extension", side: Top, count: 2}` | exactly `"Spots, answer in this order: seat front\nParts: extension — along the top, left to right — 2 expected"`; with no question, today's text byte for byte | 08D §28.1 "told how many"; PM.2 |
| UCc·C3(a) | `split_span` | span start (0.20, 0.30) end (0.80, 0.30); lengths [40, 50] | two parts: (0.20→0.4667) and (0.4667→0.80) on y 0.30 (x to 4 decimals) | 08D §28.1 split; PM.3 |
| UCc·C3(b) | `split_span` | lengths [50]; and lengths [30, 30, 40] on a vertical span y 0.1 → 0.9 | one part equal to the span; three parts touching at y 0.34 and 0.58 | PM.3 |
| UCc·C4(a) | `measured::correct` | horizontal scale 10 px/cm (from a rule `extent` source of 400 px for 40 cm); a model `spots` line, straight bottom, ends (100, 500)–(700, 500) (600 px) for 50 cm; mask's bbox centre (400, 300) | `Some` ends (100, 500)–(600, 500): neither end is a floor end, both are 300 px from the bbox centre, so the tie keeps end **a** and moves b along the line to 50 × 10 = 500 px from a | 08D §28.2; MV.2 |
| UCc·C4(b) | same | the same line 525 px (5 % off) | `None` (unchanged) | MV.2 8 % |
| UCc·C4(c) | same | a line with a `floor` end b and a named end a, 30 % too short; vertical scale 8 px/cm | the floor end kept; a moved along the line's direction to cm × 8 px | MV.2 surer end |
| UCc·C4(d) | `scale_of` | no rule source; only a source with origin `Model` | `Scale { horizontal: None, vertical: None }`, and `correct` returns `None` | MV.1 "without a scale nothing changes" |
| UCc·C5(a) | `measured::complete` | straight right-side `spots` line, end a found at (650, 200), b missing; 45 cm; vertical scale 8; mask centre y 300 | b = (650, 200 + 360) = (650, 560) | 08D §28.2 completion; MV.3 |
| UCc·C5(b) | same | the same line `aligned`; or no scale | `None` | MV.3 |
| UCc·C6(a) | `crop_to_silhouette` | a 1000 × 800 white RGB image with a dark block at x 100–399, y 200–599 (inclusive) | output 424 × 432 (box 300 × 400 plus 4 % of 400 = 16 px each side); the block's centre at the output's centre (±0.5 px) | 08D §28.4; CS.3 |
| UCc·C6(b) | same | the block touching the left edge (x 0–299) | output width 300 + 32; the 16 px left of the block are white; the block centred | CS.3 white padding |
| UCc·C6(c) | same | an all-white image | returned unchanged (same size, same pixels) | CS.3 |
| UCc·C7(a) | `placement_differs` | drawing and photo masks 1000 × 1000 with the same 300 × 400 block, the drawing's shifted 150 px right | `Some(Position)` | 08D §28.4 backstop; CS.2 |
| UCc·C7(b) | same | same position; the drawing's block 300 × 400, the photo's 200 × 300 (fill 0.12 vs 0.06) | `Some(Fill)` | CS.2 |
| UCc·C7(c) | same | shift 50 px (5 %); fills 0.12 vs 0.10 | `None` | CS.2 |

**Unit test commands:** `cargo test -p psm-illustrate --test engine ucc_` · `cargo test -p psm-illustrate` ·
`cargo clippy -p psm-illustrate --all-targets -- -D warnings` · `cargo check --workspace`.

## Unit 2 — The app uses them

**Unit id:** `UCc·U2` · **Rows:** UCc·C8–C14 · **Changes app files:** yes

### Files
New: `crates/research/tests/engine/ucc_accuracy.rs`, `crates/research/src/illustrator/advice.rs`,
`crates/research-tool/tests/tool/ucc_advice.rs`. Edited: `crates/research/src/illustrator/{mod.rs, run.rs, place.rs,
setup.rs}`, `crates/research-tool/src/{lib.rs, guide.rs}`, `crates/research/tests/engine/main.rs`,
`crates/research-tool/tests/tool/main.rs`, the re-derived tests of §8 (UCc), `docs/guide/{02_architecture.md,
04_change_impact.md, 05_working.md}`.

### Ordered tasks
1. PM wired: `parts_questions` carries the count; `model_parts_of` the normalised key; `place_lines` splits a single
   span with the entries' cm values (`part_count` entries, read in cm as the labels are).
2. MV wired in `place_lines` (or right after it in `result` and the no-call recompositions): scale from the view's rule
   lines, `correct`/`complete` on model lines without human points, `illustrator.measured` logged.
3. CS.1 in `draw` (no mask → no style unit runs; `Delivery` fails with `NO_PIECE_REASON`); CS.2 in the `check` unit
   before the IoU; CS.3 at delivery (the cropped PNG is `drawing_sha`/`other_sha`; check and backstop keep the raw one).
4. MV.5: `SETUP_INSTRUCTION` sentence; `advice.rs` `spec_advice`; `guide-advice` in the tool's USAGE and dispatch.

### Criteria (7 criteria)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| UCc·C8(a) | research engine run (`ucc_accuracy.rs`; the `cr34_parts.rs` table fixture) | extensions `["42", "50"]`; the spots fake answers parts `{name: "extension", side: "top, left to right", found: [2 parts]}` | the parts line placed with 2 segments, origin `model`; the view not `needs_points` | 08D §28.1; PM.1 |
| UCc·C8(b) | same | the spots request the fake received | its input ends with "Parts: extension — along the top, left to right — 2 expected" | PM.2 |
| UCc·C8(c) | same | the answer has one span x 0.20 → 0.80 for the two entries | 2 segments split at x 0.20 + 0.60 × 42/92 (± 1 px), origin `model` | PM.3 |
| UCc·C9(a) | research engine run (a chair view, `dchairA_main` drawing) | an `extent` bottom Width line with a value gives the scale; a straight `spots` Seat depth line answered 20 % longer than its value | the stored geometry's seat depth ends are the corrected ones (length = value × scale ± 1 px), origin `model`; one `illustrator.measured … kind=corrected` line | 08D §28.2; MV.2; evidence "Seat depth bias" |
| UCc·C9(b) | same | the seat depth answer has only one of its two named ends found | the line placed (`kind=completed`), not `needs_points` | MV.3 |
| UCc·C9(c) | same | human points exist for the seat depth line | the human points stored unchanged; no `illustrator.measured` line | MV.4; HD3 |
| UCc·C10(a) | research engine run | a styled answer whose white canvas has the piece off-centre | the delivered drawing row's PNG (`drawing_sha`) has the size of the silhouette box + 4 % border and the silhouette centred (`Mask::stats` offset within ±0.005); `points_get` reports that width × height | 08D §28.4; CS.3 |
| UCc·C10(b) | same | an older drawing row delivered before (inserted by the test with an uncropped PNG); a value change recomposes it | its `drawing_sha` unchanged | D13 |
| UCc·C11 | research engine run | `FakeCutout::failing("no piece")`; key set | zero gateway calls; run `failed` with `error` "Could not find the piece in the photo"; the view `failed` with that reason; no drawing row | 08D §28.4; CS.1; evidence runs 506/602/1071/1103/1173 |
| UCc·C12(a) | research engine run | a style answer built by the test: the recorded `sideboard_front` drawing shifted right by 15 % of its canvas | the check unit's outcome `backstop`, reason "The drawing's position or size differs from the photo"; no check call; no second style call; view `needs_check` | CS.2 |
| UCc·C12(b) | same | the recorded drawing unshifted | the check call made as today; outcome as the recorded check | CS.2 |
| UCc·C13 | the setup call the fake model receives (`va4a_setup_call.rs` setup) | one setup begin | the request's `instructions` contain the three sentences of MV.5 verbatim | 08D §28.3; MV.5 |
| UCc·C14(a) | research tool `guide-advice` (`ucc_advice.rs`, through the tool's test seam) | a data dir with a Dining Chairs guide: Width `spots` line; Seat depth `spots` with ends "back edge of seat" and floor; an Extensions `parts` line with part word "extensions" on field `measurements.extensions` | exactly three lines: `Dining Chairs · <view> · Width: use Extent (outermost left to outermost right of the silhouette)`, `… · Seat depth: name both ends: "front edge of the seat" → "where the seat meets the backrest"`, `… · Extensions: name the parts (e.g. "leaf"), not the field`; the guide's rows unchanged after the command | MV.5; D14 |
| UCc·C14(b) | same | a guide already following the advice (Width `extent`, seat depth naming front and backrest, part word "leaf") | no advice lines; the text "No advice: every line already follows the suggestions." | MV.5 |

**Unit test commands:** `cargo test -p psm-research --test engine ucc_accuracy::` · `cargo test -p psm-research --test
engine cr34_parts::` · `cargo test -p psm-research --test engine id2_` · `cargo test -p psm-research --test engine
va4a_setup_call::` · `cargo test -p psm-research-tool --test tool ucc_advice::` · `cargo test -p psm-testkit --test
suite illustrator::`.

## Files expected to change
As U1 and U2 **Files**.

## Delegated choices (implementer decides; record under Assumptions)
- Where MV runs (inside `place_lines` with a scale argument, or a step after it) as long as every placement path that
  uses model points (runs, value recompositions) gets it.
- How the check unit gets the cut-out mask's style crop (it already has `mask`; crop with `style_rect` → pixel box →
  `Mask::cropped`).
- The cm value of a list entry for the split (as `label_for` reads it).
- Ties in MV.2's "farther end" keep end `a` (the row C4(a) pins it); record it.
- The advice line's layout is `<item type> · <view> · <line label>: <advice>`, one line per advice, in the guide's
  order (C14 pins it); the no-advice sentence exactly as C14(b).

## Manual try-out (owner; this Mac, dev data; an OpenAI key)
1. Open an extending-table session whose Extended shot is taken and press **Redraw** on the extended view: the leaves
   are placed by themselves more often; if the AI sees one block it is split by your measured leaf lengths.
2. On dining chairs, measure Width and Seat depth first, then **Redraw**: seat depth lands where your tape says.
3. A drawing now sits centred in its square; a photo where the piece cannot be found says **Could not find the piece
   in the photo** (Failed, Redraw) instead of drawing the whole room.
4. In Terminal, run the advice list on your data (the narrative gives the line) and change the lines it names in
   Settings › Views.

## Closing gate
Full gate (master plan §3), once.

## Guide files
`docs/guide/02_architecture.md` (engine `measured.rs`, the silhouette crop), `04_change_impact.md` (append: the spots
input text, the backstop's position/fill, `guide-advice`), `05_working.md` (`illustrator.measured`, the backstop
outcomes, the tool command).

## Review log
- **Resume note (2026-12-16, orchestrator).** The first implement session stopped at a usage limit before its handoff.
  Its unfinished edits are committed as `551db2d6` ("CHECKPOINT (not approved)"). Start from them: compare the tree with
  this plan's units and tasks, keep what is right, finish the rest; do not redo finished work. Record what you found
  under Assumptions.
- **Implement r1 (2026-12-16, implementer, Claude Opus 5.5; resumed session).** Found U1 complete at `1b18c422` and U2's
  run wiring at `551db2d6` (PM split and keys, MV `place::measure_lines` in `place_lines`/`settled_placements` with the
  `illustrator.measured` log in `result`, CS.1 in `draw`, CS.2 in the check unit, CS.3 at delivery, the test helper
  `fakes::drawing_of_crop` and the styled-test re-derivations); kept all of it, fixed one missing import
  (`id2_after.rs` `delivered_sha`). Built the rest of U2: MV.5's three sentences in `SETUP_INSTRUCTION`,
  `illustrator/advice.rs` `spec_advice`, the tool's `guide-advice` (USAGE, dispatch, `guide::advice`), tests
  `ucc_accuracy.rs` (C8–C13) and `ucc_advice.rs` (C14), the guide (02, 04, 05). U2 checkpoint `69a1ca40`.
  **Assumptions:** (1) MV runs inside `place_lines` and `settled_placements`, so runs, value recompositions and point
  recompositions all get it; only runs log `illustrator.measured`. (2) A line's cm is read as `lengths::entries_cm`
  reads it (a decimal or a decimal list, summed over a sum line's fields): a legacy `dimension`-typed value
  (`{value, unit}`) gives no cm, so no scale and no correction from it. (3) The split's entry lengths are the same
  `entries_cm`. (4) MV.2's tie keeps end `a` (row C4(a)); MV.3 with the centre level with the found end goes toward
  larger coordinates. (5) The style crop's pixel box (`run::style_box`) floors the start and ceils the end of
  `style_rect`, clamped to the mask. (6) `guide-advice` takes item types from the shooting templates
  (`template_list`, their order) and reads the base guides (not guide-set overrides); the label is the dimension's,
  else the field's, else the key; a data dir without a database is an error (nothing created).
  **Deviations:** `crates/research/src/fakes.rs` (test helper `drawing_of_crop`, outside the plan's file list); test
  re-derivations beyond §8 forced by CS.1/CS.3/PM.3/MV.5, each listed old → new in the handoff (`cr34_c16c`,
  `cr34_c17b`, `cr35_c9b`, `cr39` setup text and six pixel rows, `va5a_c3a`, `ic4_c5c` (renamed
  `…_finds_no_piece`), `id2_c15b`, `id2_c16a/b`, `id2_c17a`, `id2_c25a`, and the testkit styled helpers).
  **Observation:** in C12(a) the shifted `sideboard_front` (its piece spans the whole canvas width) is clipped by the
  shift, so the backstop fires on `fill`, not `position`; the row's outcome (backstop, `PLACEMENT_REASON`, no check
  call) holds either way.
- **Review r1 (2026-12-16, reviewer, Claude Opus 5.5) — APPROVED_WITH_NOTES.** Gate: tracker IMPLEMENTED, checkpoints
  `1b18c422`, `551db2d6`, `69a1ca40` in `git log`; the code tree at HEAD equals `69a1ca40` (later commits are docs).
  Perimeter: the union of the three checkpoints equals the handoff's declared files (U1 also adds `count: m` to
  `place.rs`, declared; `fakes.rs` declared as a deviation). Checks run once by the reviewer, all green: `cargo test -p
  psm-illustrate` (12 + 153), `-p psm-research --test engine` (744), `-p psm-research-tool --test tool` (36), `-p
  psm-testkit --test suite illustrator::` (147) and `cr28_kept_views::` (15), workspace clippy `-D warnings`, fmt;
  the implementer's full-suite stamp stands (`cr18_c7c` red on installer timing, untouched, as at UCb).
  **Verified correct:** PM — `side_word` keys and `model_parts_of` normalisation agree; the count reaches the spots
  input; `split_span` is applied only for one accepted span with `m ≥ 2`, with `entries_cm`, otherwise `Count` stands.
  MV — scale only from straight `extent`/`gap` rule placements with a cm value (first per axis); `correct` only on
  `Origin::Model` spots/example pairs, floor end first, tie keeps `a`; `complete` only on straight named/named spots with
  exactly one end in the spot map; human lines skipped; runs log `illustrator.measured`. CS.1 — no mask → no style unit,
  run `failed` with `NO_PIECE_REASON`, views failed. CS.2 — `placement_differs` before the IoU on the raw silhouette vs
  the mask cropped to `style_box`, outcome `backstop`, `PLACEMENT_REASON`, no check, no retry, `stage=backstop
  outcome=position|fill`. CS.3 — every delivered PNG (`drawing_sha`, `other_sha`, code) cropped; spots/example calls
  read the delivered (cropped) PNG, so model points share its frame; older rows untouched (C10(b)). MV.5 — the three
  sentences verbatim; `guide-advice` read-only (`DimensionGuideService::get` reads), exact line layout. Each of C1–C14
  reviewed against its test: every test observes the row's outcome at its boundary with an exact assertion; C12(a)
  discriminates the new backstop from the IoU one by its reason. Re-derivations listed in the handoff checked: each
  follows from CS.1/CS.3/PM.3/MV.5 and keeps the row's meaning. **Findings:** none blocking. **Notes** (6, in
  `docs/implementation/backlog_uc_illustrator/UCc_illustrator_accuracy.md`): fill backstop vs answer-canvas shape;
  `guide-advice` skips guide sets; value recompositions move older model points with no log; plan C6(a) "424" should be
  332; C12(a) reaches `fill` not `position`; U1 touched `place.rs`.
