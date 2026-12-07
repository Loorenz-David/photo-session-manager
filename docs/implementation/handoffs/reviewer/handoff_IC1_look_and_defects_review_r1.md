---
plan: IC1_look_and_defects
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-07
actor: opus
---
# Review — IC1 look and defects, round 1

**Verdict: CHANGES_REQUESTED** — two production defects a user sees (B1) and three engine tests that cannot fail on the
outcome their row exists for (B2). Everything else holds: the house palette, the style text and quality migration, the
guide service rules, the line editor, and the large view's photo choices. Gate passed: tracker `IMPLEMENTED`; checkpoints
`b53194a6`, `99d402d6`, `79f14e36`, `b1ecb3c1`, `bcdb21f3` (import refusal) and the orchestrator's `fabe1692` (C8(d)
tool test) exist. Reviewed tree: `8be74d37`, clean.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. Every finding is a production fix inside the plan; nothing needs the owner.

## Verified correct

**Perimeter.** `git diff --stat b53194a6^ 8be74d37` lists 47 paths: the handoff's "Files changed", the orchestrator's
`crates/research-tool/tests/tool/id2_guide.rs` (Unit 3 perimeter amended in the Review log), and the runner's review
prompt and state file. `cli.rs` and `common.rs` were listed but not needed (the CLI calls only `compose`). No path outside
the plan.

**Checks (Review mode, run once each on `8be74d37`).** `cargo test -p psm-illustrate` 71 + 2 unit passed (the Vision
test included, on the host) · `cargo test -p psm-research --lib illustrator::` 5 passed · `cargo test -p psm-research
--test engine ic1_style::` 5 passed · `cargo test -p psm-testkit --test suite illustrator::` 62 passed ·
`npx vitest run src/features/settings src/features/workspace` 72 files / 473 tests passed · `cargo clippy --workspace
--all-targets -- -D warnings` exit 0 · `cargo fmt --all -- --check` exit 0. The implementer's full-suite stamp stands
(Vision failure environmental; passes on the host).

**By reading, as Review mode asks.**
- The drawing is never colour-reduced before the snap: `compose` resizes then `snap_house`; `reduce_colours` is no
  longer called on the drawing. C1(c) proves the production final `reduce_colours(.., 16)` and `webp_lossless` are
  identity on the composed image.
- No line-only colour in an image with no lines: with no lines the layer is empty and every opaque pixel is a palette
  colour (C1(b) asserts it on six fixtures).
- `line_set` never creates a second line for a dimension in a view: an existing line is updated in place and returned
  before the append path (`services/dimension_guide.rs`).
- Re-derived rows keep their intent: ID1·C8(d) (vertical → −90°), C11 offsets from `Metrics`, C12(b)/(d) (`LINE` and
  `TICK`), C13(d) (`LEGACY_STYLE_INSTRUCTION`), ID2·C4(a)/C5(b), the `medium` pins. One weakening is folded into B2-3
  (ID2·C0(c)'s height-line coverage dropped from "nearly every row" to "≥ 30 rows").
- Visual check: `sideboard_front.v2` composed through `compose` (see the probe below): dark warm outlines, cream fills,
  light lines, slash ticks, the number centred in a gap, larger than before.

**Rows whose test observes the outcome and would fail on a wrong one:** C1(a)–(e); C2(a), C2(b) (narrow window, note);
C3(b), C3(c); C4(a)–(c); C5(a)–(e); C6(a)–(d); C7(a)–(c); C8(a)–(d) (C8(d) at `run_with`, orchestrator's test; the
service-level test also kept); C9(a), (b); C10(a)–(d); C11(a), (b).

**Production read against the contracts:** HL.1–HL.3 (palette values, snap rule incl. alpha ≤ 127 → transparent and
first-entry ties via `min_by_key`); LS.1–LS.7 in `line_svg` (colours, two segments around a gap, slash ticks from
`(x−t, y+t)` to `(x+t, y−t)` rotated with the line, extension lines, `Metrics` sizes, `canvas_margin`, `[−90°, 90°)`,
whole-line highlight, stacking used for the drawn offset — reviewer probe: stacked lines at `y = 1252.24` and
`1327.48`, `step 75.24`); MIG.1–MIG.5 (`from_slot`, `migrate_patch`, called in `prepare`; top-level slot fields
replace, so a patch's own `style`/`models` win and Reset reads the new text); SL.1–SL.6 (incl. "own place unchanged
stays editable" and the import's coded refusal naming the view).

**Assumptions** (none contradicts the intention): the photo-choice counter travels as a prop and Place points closes
without asking (plan's delegated choice); the import uses its own error variant to name the view, same code and data;
an old `medium` becomes `low` (the plan's recorded choice).

**Hard constraints.** H1–H8 hold: no external write; no RAW touched; pixel work stays in `crates/illustrate` (08D's
engine); commands thin (`dimension_guide_line_add` calls the service); height words are core vocabulary, no Shopify
concept in core. HD1 (numbers drawn by code), HD6 (style words in `crates/illustrate`/`research`, not core), HD7
(`palette.rs` uses only `image`) hold. No test calls OpenAI, Shopify, Capture One, a camera or the phone.

## Findings

### B1-1 · route: production · A stacked line leaves an empty hole in the line it was moved off
**What is wrong.** `compose` clears line pixels inside each number's box (`label_regions`, `compose.rs`) using
`layout(ends, &line.spec, …)` — the line's **stored** row — while `line_svg` draws the line at its **stacked** row
(`stacked_rows`). When an older guide holds two drawn lines on one side and row with different ends (a gap or spots
line, or human points), the outer line's number is drawn one row out, but a number-sized hole is cut into the inner
line at the stored row where no number is. Reviewer probe (`sideboard_front.v2`, line A extent across the whole
bottom, line B over the left third, both bottom row 0): A alone has 258 columns without `LINE` in one run (its own
gap); with B stacked, 469 columns in **two** runs — an extra 211-px hole in A at x ≈ 323–534 with no number in it
(image inspected). The same clearing also runs when `numbers` is false (no caller passes labels with numbers off
today; fix it in the same place).
**Authority.** 08D §16 items 2 and 4 (number in a gap of its line; older guides stacked outward instead of drawn over
each other); master plan LS.2 (two segments around the number's gap), LS.3, LS.7 (the row drawn is the stacked row).
**Correction.** Compute the clearing boxes from the same spec `line_svg` draws (row replaced by `stacked_rows`), and
only when numbers are drawn. Cover it in the repaired C3(a) test at the `compose` boundary: with the plan's input
(extent and gap on bottom row 0) the extent line still meets C2(a) on its own row.
**Files the fix may touch.** `crates/illustrate/src/compose.rs`, `crates/illustrate/tests/engine/ic1_look.rs`.

### B1-2 · route: production · Nudging a point with an arrow key throws away Place points and changes the photo
**What is wrong.** Unit 4 removed the arrow keys from `DimensionStage`'s held keys. Place points nudges a focused end
with the arrow keys (`PlacePoints.tsx` `NUDGE`, a window capture listener that calls `preventDefault` only); the
workspace keyboard (`useWorkspaceKeyboard`, window bubble listener) ignores `defaultPrevented`, so the same key press
now also runs `step(1)` → `setActiveId` → `photoChoice` changes → `DimensionsStrip` closes the large view and Place
points. Reviewer probe (temporary Vitest file built from `ic1_large_view.test.tsx`, deleted after): Place points open
on "Width", end 1 focused, `ArrowRight` → the active tile became photo 2 (`expected 2 to be 1`). The photographer's
unsaved points are lost and the stage jumps to another photo.
**Authority.** 08D §16 "Unchanged: … Place points"; 08D §16 item 5 closes the view on a **photo choice** — a nudge is
not one; plan U4 task 3 ("the photo under it is not approved or deleted by them" — the keys the large view uses stay
its own).
**Correction.** An arrow key that Place points consumed for a focused end must not reach the workspace (for example,
stop its propagation in Place points' handler when it nudges, or have the large view hold the arrows while an end
has focus). Arrows with no end focused still choose a photo (C10(b)). Add one test in `ic1_large_view.test.tsx`
under C11(b) (keys the large view uses stay held): with an end focused, `ArrowRight` moves the end and leaves the
large view open and the active photo unchanged.
**Files the fix may touch.** `apps/desktop/src/features/workspace/{PlacePoints.tsx, DimensionStage.tsx}`,
`apps/desktop/src/features/workspace/__tests__/ic1_large_view.test.tsx`.

### B2-1 · route: production · C3(a)'s test cannot fail if `line_svg` ignored stacking
**What is wrong.** `ic1_c3a_duplicate_place_stacks_without_mutating_spec` checks that the SVG contains
`data-line-id="height"`, that `ls[1].spec.row` is unchanged (it cannot change: `line_svg` takes `&[DrawnLine]` — the
assertion checks the fixture), and calls `stacked_rows` directly (C3(b)'s mechanism). Nothing reads the drawn offsets;
drawing both lines at row 0 stays green. It also uses two extent lines instead of the row's extent + gap.
**Authority.** Plan C3(a) (extent at row 0's offset, gap at `base + step`); flow §5 B2.
**Correction.** With the row's input, read the two dimension paths from `line_svg` and assert their offsets below the
outline box (`base`, `base + step`); keep the B1-1 `compose` check beside it.
**Files.** `crates/illustrate/tests/engine/ic1_look.rs`.

### B2-2 · route: production · C2(c)'s test cannot tell slash ticks from arrowheads, nor see the gap
**What is wrong.** `ic1_c2c_slash_ticks_and_gap` counts paths stroked `#3B3430` (4) and data-line-ids (2). The pre-E9
arrowheads (one three-point path per end) recoloured to `TICK` give the same count; a dimension line drawn without a
gap passes too. The row's own outcomes — one straight segment through the line end, `|dx| = |dy|`, length
`2 × tick × √2 ± 1`, two segments whose gap contains the number's anchor — are not asserted. (Production is right:
reviewer probe printed `M331.46 1264.78 L356.54 1239.7` for an end at `(344, 1252.24)` with `tick 12.54`.)
**Authority.** Plan C2(c); 08D §16 item 2 ("slash ticks … instead of arrowheads", "centred in a gap"); flow §5 B2.
**Correction.** Parse the `TICK` paths and the two `LINE` segments of each line and assert the row's geometry.
**Files.** `crates/illustrate/tests/engine/ic1_look.rs`.

### B2-3 · route: production · C2(e)'s test passes with dark ticks and a grey number on a highlighted line
**What is wrong.** `ic1_c2e_highlight_all_and_none` checks the highlighted bottom line's columns and "> 100 `HIGHLIGHT`
pixels" in the whole image — the line alone supplies that. The row's end boxes (≥ 6 `HIGHLIGHT` each), the number
(≥ 30), and "the right line still meets C2(a)" are not asserted, and it runs on `sideboard_front` only, not the 15 line
fixtures. The re-derived `id2_c0c` was weakened to "≥ 30 rows" of the right line, so nothing else holds that clause.
**Authority.** Plan C2(e); LS.6 (line, extension lines, ticks and number in `HIGHLIGHT`); flow §5 B2.
**Correction.** Over the 15 fixtures with the width highlighted, assert both end boxes, the number count and the right
line's C2(a) coverage; keep the "nothing highlighted → zero `HIGHLIGHT`" half.
**Files.** `crates/illustrate/tests/engine/ic1_look.rs` (and `id1_render.rs` only if `id2_c0c` is restored instead).

## Notes written to backlog
`docs/implementation/backlog_illustrator/IC1_look_and_defects.md` (the plan's named file; 8 notes): C2(a) exclusion
wider than the gap; C2(b) window narrower than the number; C2(d) aligned angles; C3(d) at `stacked_rows`; C5(d) starts
empty; refusal without the holder's name; a dead `L0 0 L` assertion; visual check through `compose` (plan lesson).

## Lessons for the plans
- A row at `line_svg` whose outcome is geometry should name the attribute to read (`d` of the path with
  `data-line-id`), or the test drifts to counting elements.
- A unit that releases keys from a modal surface should list the surface's own key users (Place points' nudge) in its
  Read first; the regression was invisible from the Unit 4 file list.
- Review mode's "open one composed WebP (the CLI)" needs the CLI's view/values file shape, or should say `compose` is
  enough.

## Write perimeter (this session)
- Written: this handoff; `docs/implementation/backlog_illustrator/IC1_look_and_defects.md` (new); the plan's
  **Tracker** line and one Review log entry in `docs/implementation/plans/IC1_look_and_defects.md`.
- Probes (created, run, deleted; `git status --porcelain` clean after each): `crates/illustrate/examples/
  zz_review_probe.rs` (and the `examples/` folder it needed) and `apps/desktop/src/features/workspace/__tests__/
  zz_review_probe.test.tsx`. Output image `/tmp/ic1_review_stacked.png` (outside the repo). No production file was
  edited, not even temporarily. No database or settings state touched (tests use their own temporary apps).
- No commit (the runner commits).
