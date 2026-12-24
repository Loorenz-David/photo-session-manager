---
plan: DS4_sheet_lines
role: projection
round: 0
verdict: AMENDMENTS_REQUIRED
date: 2026-12-24
actor: opus (pipeline-projectionist)
---
# Projection of DS4_sheet_lines (round 0)

The plan for the sheet's lines and numbers can be built, but not yet without guesses: eleven decisions it needs are not
written down, and five of its eight checks cannot be turned into a test with one exact answer as they stand. The most
important ones: the plan never names the function that actually draws the lines onto the sheet; one check expects a line
at a place the rules cannot put it; another uses parts so short that a number can never fit beside its neighbour, so the
behaviour it means to show never happens; and the result type for "too many lines" cannot carry both answers the check
asks for. None of this needs the owner: the book already decides the product questions, and every gap is a paragraph
the coordinator can add to the plan (and one line to the master plan's name list). After those amendments the
implementer prompt can be compiled.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner. Every finding is a plan amendment the book already answers, or a choice to hand to the
implementer in writing.

## Gate check
- Intention header: **RATIFIED** (`docs/intention/intention.md:3`). Upstream gate: `plans/DS3_sheet_fit.md:10` Tracker
  reads **APPROVED** (2026-12-24). No upstream handoff for DS4 is pending. Plan frontmatter `projection: yes` → projection
  mandatory (flow §2). Passed.
- Read: `docs/process/flow.md`, `master_plan_sheet.md` (§3, §4.2, §4.6, §5, §7, §10), book `08D` §23, §24, §32, §32A
  (MC-DI6…MC-DI13), §32B, the plan, and the code it names (`layer.rs`, `lines.rs`, `cross.rs`, `compose.rs`,
  `label.rs`, `mask.rs`, `sheet/{mod,fit,png}.rs`, `tests/engine/cr39_rows.rs`, research `place.rs::land`), plus the
  installed `usvg 0.50.0`, `fontdb 0.24.0` and the two bundled Inter fonts (rule 17).

## Decision ledger
| # | Decision point | Class | Proposed routing |
|---|---|---|---|
| L1 | **No drawing function.** C1 ("the sheet's SVG and pixels"), C4 ("the pixels"), C7 ("the drawn sheet") and C8 ("every pixel within 100…1499") need a function that writes the SVG and rasterises it over the placed piece. §4.2's registry names only `SheetMetrics`, `sheet_rows`, `lay_out`, `SheetLayout`, `number_box`, `find_scale`, `GroupScale`; DS7 (`recompose_session`, "compose every view") and DS8·C3 will call it. Also open: whether the sheet's line layer is snapped like `compose.rs:173-198` (alpha ≤ 127 dropped, nearest house colour, line pixels under a number turned to halo). This decides what "non-transparent" means in MC-DI10's pixel test (anti-aliased fringes, alpha 1…127, are otherwise in or out). | plan gap | Amend master plan §4.2 + plan Task 4: name e.g. `sheet/lines.rs: sheet_svg(&SheetLayout) -> String` and `draw_sheet(piece: &RgbaImage, &SheetLayout) -> RgbaImage`, and state "line layer snapped as `compose` does (house look §16)". Recommended: snap, since the house look requires it and it makes the 100…1499 check exact. |
| L2 | **`lay_out`'s contract.** Not stated: (a) do line ends arrive in sheet pixels (mapped by DS3 `to_sheet`), or in drawing pixels plus a `Fit`? (b) who sets `extent` ends to the target box's edges (MC-DI8 "extent ends are the target box's edges")? Today `place` takes them from `Mask::from_alpha` (alpha > 0), which can differ from the silhouette box (alpha > 127, specks removed) by a pixel. (c) Which mask "clear" tests against. MC-DI8 "one threshold everywhere" suggests the placed piece's alpha > 127 on the sheet. (d) What `SheetLayout` holds per line. Every row C2–C7 asserts "at the layout", and DS7 consumes it. | plan gap | Amend Task 4: `lay_out(piece: &RgbaImage /*the sheet from place_piece*/, fit: &Fit, position: Position, lines: &[DrawnLine] /*ends in sheet px, beside already landed*/) -> SheetLayout`; extent ends from the Fit's edges inside `lay_out`; mask = sheet piece alpha > 127; per line: sheet row, side, dimension segment(s), extension pieces, ticks, number `{centre, angle, box}` or none. Field names delegated. |
| L3 | **What "from the box" means, to the pixel.** `PxBox.x1` is inclusive (`mask.rs:20-22`, width = x1 − x0 + 1) and `lines::layout` offsets from `outline.x1`/`y1` (`lines.rs:507-510`). The sheet's convention ("y = 1360 is the edge between rows", `sheet/mod.rs:7`) measures from edges. C2/C3 expect exact 60/80/150/170 values, so a 1 px difference decides pass or fail. | plan gap | Amend C2/C3 (or Task 2): right x = `x0 + W' + 60 + 90r`; left x = `x0 − 60 − 90r`; bottom y = `y0 + H' + 80 + 90r` (standing: 1440); top y = `y0 − 80 − 90r`. Aligned: `80 + 90r` from the measured ends along the normal (as `lines.rs:485-504`). |
| L4 | **C2's aligned line cannot reach 170 px as written.** MC-DI9 numbers each side's lines 0, 1, 2… with no holes. `stacked_rows` already counts an aligned line in its side's rows (`layer.rs:82`, key `(side,row)`). An aligned line "in row 1" that is alone on its side becomes row 0 → 80 px. If it is on the right with the right lines in guide rows 0 and 3, the rows become 0, 1, 2, so the second straight line lands at 240, not 150. Neither reading gives "60 and 150 … 170". | plan gap | Amend C2's input: put the aligned line on a side with a straight row-0 line before it (e.g. top: straight row 0 → 80, aligned guide row 1 → 170). State that the aligned line counts in its side's rows. |
| L5 | **Order inside a side when lines were moved by "Beside the part".** `beside` is decided in research (`place.rs::land`, sets `side` and `moved`) before the engine sees the line. So "beside settled first" means `sheet_rows` takes landed specs. Not stated: where a `moved` line falls when rows are numbered. Today it goes after the side's own lines (`layer.rs:61-67`, lowest free row). The same open order decides where a standing view's extra bottom lines go "after the top's own rows". | plan gap | Amend Task 2: "`sheet_rows` takes landed specs; per side, order = (not moved before moved, guide `row`, guide line order); numbered 0, 1, 2…; a standing view's bottom lines after the first go to top after all top lines, in the same order; the parts of a `parts` line share a row". |
| L6 | **The gap in the line around its number.** MC-DI9 says both "halo and gaps keep their formulas with these values" and "the estimates 0.42, 0.55 and 0.70 … are not used on the sheet". Today's gap *is* `chars × font × 0.70 + font × 0.75` (`layer.rs:196-207`, `cross.rs:159-169`). Also open: is the gap centred on the number's **final** position after it slides? Is there no gap when the number left its line (moved outwards, or past an Across end)? | plan gap (the book's two sentences pull apart; the plan can settle it without the owner, because "real extent replaces the estimates" is the stated intent) | Amend Task 3/4: gap = the number box's length along the line + 0.75 × 68, at most 0.8 × the line's length, centred on the number's final centre; no gap when `number_side` is set (as today) or when the number is not on its line. |
| L7 | **`number_box`: which box, and C4's "turned".** (a) Rule 17: in usvg 0.50, `Text::bounding_box()` is the *layout* box, "doesn't represent tight bounds" (`usvg-0.50.0/src/tree/text.rs:655-664`). At 68 px, ascent plus descent is about 16 px taller per side than digit ink, so C4's "at most 2 px larger" fails with it. The tight extent is the bbox of `Text::flattened()` (`text.rs:705`), and with the halo the stroke bbox of that group (halo stroke = 1.5 × 4 = 6 → 3 px). (b) `abs_*` boxes of rotated text are axis-aligned envelopes. For a 30° aligned number the envelope is far more than 2 px larger than the ink at its corners. So the box must be oriented (centre, half-extents, angle), measured at 0° and then turned. (c) C4 does not say which angle "turned" is. (d) "Clear" for an oriented box against mask pixels needs a stated test (e.g. rasterise the grown box). | plan gap (rule 17) | Amend Task 3 and C4's fixture cell: "box = stroke bbox of `Text::flattened()` at 0° (usvg 0.50 `text.rs:680,705`), turned with the line; oriented `{centre, half, angle}`"; C4 cases at 0°, 90° and one aligned angle (e.g. 30°); "larger" measured in the box's own axes; clear = no mask pixel or earlier box inside the grown oriented box. |
| L8 | **C5(a) cannot show what it means to show, and its outcome is not listed number by number.** Numbers are `cm_label` text ("7 cm", `label.rs:23-28`), about 150 px wide at 68 px. A centre may slide only "up to the ends" of its 45 px part. Parts 45 px apart can never hold two numbers side by side by sliding, so numbers 2–4 all go outwards (C5(b)'s path) and the two cases test the same branch. The row also does not give where numbers 2, 3 and 4 end up. One may be pushed past the safe area, depending on the side, and the side is not given either. Rule 2: one exact outcome per case. | plan gap | Rewrite C5: (a) a fixture where sliding resolves (e.g. two parts long enough that the second number clears at a known +k px), outcome "number 1 at its middle, number 2 at middle + k"; (b) parts too short → "number 2 at its middle, 90 px further out", on the top side, so it stays inside the sheet. Add to Task 4: the outward move starts from the starting position (middle, shifted by `number_side`). |
| L9 | **C6 is four cases in one cell.** Three inputs, four outcomes, no mapping between them. The "other end" case (the first end lands outside the safe area) has no input of its own. "+ before −" needs a fixture where +k and −k are both clear. | plan gap | Split into C6(a) slide (+ before −), C6(b) floor clearance → past the end nearer the edge, C6(c) narrow opening, C6(d) first end outside the safe area → other end. Give each a silhouette shape and the exact centre; "never on the silhouette" is asserted in every case. |
| L10 | **C7 asks for more than the book.** "No line passes through a number box", but §24 cuts only extension lines: "Dimension lines, their ticks and numbers are never cut". `cross.rs` has no dimension–number cut (`cross.rs:442-453` only records it). Also `cross::strokes` computes `Metrics::for_drawing`, `stacked_rows` and the estimated `NumberBox` inside itself (`cross.rs:348-349,188-203`). To cut "on the final positions with real boxes" it must take those values as inputs. | plan gap (C7 wording) + free choice (refactor shape) | Amend C7: "no extension piece enters any number box grown by `CROSSING_CLEARANCE` × 4; the cut follows the moved number". Delegate in writing: how `cross::strokes` is split so it takes metrics, rows, layouts and boxes as inputs, with `cr40_crossings` unchanged and green. |
| L11 | **C8(b) cannot be expressed with `GroupScale`.** `GroupScale::{Fits(f64), TooManyLines(Vec<i64>)}` is one value per group. C8(b) wants both "`TooManyLines` names the first" and "the other gets the scale it has alone". The plan also does not say what `find_scale` takes. "The scale it has alone" needs `s0` worked out again without the excluded view (MC-DI10 "computed without it"), so the function needs the views' sizes, not just a given `s0`. The quarter-of-`s0` limit's rounding is open too. | plan gap (registry) | Amend master plan §4.2: e.g. `find_scale(views: &[ScaleView{ id, size_cm, position, piece, lines }]) -> GroupScale { scale: Option<f64>, too_many: Vec<i64> }` (or keep the enum and add a result struct); `s0` from `CONTAINER` inside it; last value tried = smallest whole hundredth ≥ `s0 / 4`. |
| L12 | **C8(a) "at the next hundredth up one does not fit"** is not defined when `s + 0.01 > s0`. With `s0 = 6.375` and `s = 6.37`, 6.38 lies above `s0` and is never tried. | plan gap (small) | Amend: "at `s + 0.01`, or at `s0` when that is smaller, one view does not fit"; or require the fixture to need `s ≤ s0 − 0.02`. |
| L13 | **PC-6 vs the plan's file list.** PC-6 says `layer.rs` "is not changed for the sheet". The plan changes `layer.rs`, `cross.rs` and `lines.rs` ("helpers made shareable, no change of output"). | free choice | Delegate explicitly: visibility and extra parameters only. The old callers' output stays byte-identical, and `cr36_lines`, `cr39_rows`, `cr40_crossings` and `ic1_c3b_stacked_rows` stay unchanged and green. |
| L14 | **How the scale search avoids a full draw per hundredth.** | free choice (already delegated ✓) | Keep. Add: the result must equal the hundredth-by-hundredth search, and the C8 test checks pixels, not boxes. |

## Criteria decidability (two questions per row)
| Row | Test writable now, one exact outcome? | Fixture producible with installed deps? |
|---|---|---|
| C1 | Yes once L1 names the SVG/draw function. "Glyphs are Medium's" can be asserted from usvg's layouted glyph font id → face (or a pixel diff against a weight-400 render). | **Yes, grounded.** `Inter-Medium.ttf`: nameID 16 "Inter", OS/2 weight 500; `Inter-Regular.ttf`: family "Inter", 400; fontdb 0.24 prefers TYPOGRAPHIC_FAMILY (`fontdb-0.24.0/src/lib.rs:1064-1068`). So `font-family="Inter" font-weight="500"` resolves to Medium, and today's SVG (`layer.rs:240`, no weight) to Regular. Put this in C1's fixture cell. |
| C2 | **No.** L4 (outcome unreachable as written), L3 (1 px convention). | Internal: yes. |
| C3 | Yes after L3 and L5. | Internal: yes. |
| C4 | **No.** L7 (box kind, angle, what "larger" means). | **Only with the tight box.** usvg's `Text::bounding_box` is not tight (`text.rs:655-664`); use `flattened()` (`text.rs:705`). |
| C5(a)/(b) | **No.** L8 (branch never reached; per-number outcome missing). | Internal: yes. |
| C6 | **No.** L9 (cases not mapped). | Internal: yes (silhouettes drawn by the test). |
| C7 | After L10's wording. | Internal: yes. |
| C8(a) | Yes after L1 and L12. | Internal: yes. |
| C8(b) | **No.** L11 (the type cannot carry the outcome). | Internal: yes. |

## Reality checks
- Every path in "Read first" exists: `layer.rs` (`line_svg` :133, `stacked_rows` :57, `Metrics` :21), `lines.rs`
  (`LineSpec` :100, `layout` :476, `place_parts` :429), `cross.rs`, `sheet/{mod,fit,png}.rs`,
  `tests/engine/{cr36_lines,cr39_rows,cr40_crossings,main}.rs`. The new files `sheet/{lines,text,scale}.rs` and
  `tests/engine/{ds4_lines,ds4_scale}.rs` do not exist yet. Correct.
- The DS3 outputs DS4 builds on are present: `Fit`, `Position`, `fit`, `place_piece`, `to_sheet`, `SHEET/FLOOR/CENTRE/MARGIN`.
- Book references resolve: MC-DI9 (`08D:1080`), MC-DI10 (`08D:1110`), §16, §21, §23, §24, §32 points 8–10 (`08D:950-971`).
- Metric values are as the book says: `Metrics::for_drawing` gives a relative font, base, step, tick and line
  (`layer.rs:29-38`). Halo = `line_width × 1.5` (`layer.rs:246`) → 6 on the sheet. Tick reach = `metrics.tick` (`layer.rs:223`) → 12.
- Trace both ways: M-DI10 ← C8; M-DI11 ← C1; M-DI12 ← C4, C5, C6. These match master plan §10. C2, C3 and C7 trace to
  MC-DI9 / §24. No untraced row; no ledger entry claimed by DS4 is left unserved. There are 8 criterion rows (≤ 8).
- Not in DS4, correctly: the `illustrator.sheet.shrink` log (DS7 Task 7; the engine crate has no logging).

## Write perimeter of this session
One new file: this handoff. No other file changed, nothing committed, no archgraph delta.

## Appendix (non-authoritative; discarded skeleton, not guidance)
`SheetMetrics{font:68, weight:500, line:4, tick:12, halo:6, first:{tb:80, lr:60}, step:90}` ·
`sheet_rows(&[DrawnLine], Position) -> Vec<(Side,u32)>` · `number_box(label, centre, angle) -> {centre, half, angle}` ·
`lay_out(...) -> SheetLayout` · `find_scale(...)`. Order inside `lay_out`: rows → line geometry → numbers in MC-DI9's
order → crossings → gaps.
