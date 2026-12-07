---
plan: ID1_engine
role: review
round: 2
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-07
actor: opus
---

# ID1 engine — re-review r2 (after fix 1)

**Summary.** F1, F2 and F3 from r1 are resolved as their corrections said. Fix 1 introduced one new blocking defect
(**R2-1**): the colour palette now always contains the highlight colour, and the drawing's mid-tone outlines snap
to it, so every fixture drawing comes out with copper outlines even when no line is highlighted. Triage: **MUST**
(user-visible wrong outcome on every delivered illustration). The fix budget is spent, so the orchestrator decides:
`FIX2_AUTHORISED` or an owner card.

## ⚠ OWNER DECISIONS REQUIRED (0)
none (flow §5: a MUST after fix 1 goes to the orchestrator, who authorises fix 2 or writes the card)

**Review history.** r1 (CHANGES_REQUESTED) settled: HD7, port constants byte-equal to the spike, CL clearing and
silhouette, `cm_label`, `place` (DI2.3–DI2.7), `layout` given the right box, `accept`, `iou_by_box`, code drawing,
test-to-row trace for the 52 original rows, guide rows. Those areas are not re-verified here. This round covers the
fix seam: `encode.rs`, `compose.rs`, `layer.rs`, `vision.rs` and the two new tests.

## Gate
Tracker showed `IMPLEMENTED (fix 1, …)` with a fix note. Fix checkpoint `a5494f5f` exists (committed by the
orchestrator because the Codex sandbox could not take the worktree index lock; recorded in the fix handoff). Passed.

## Perimeter check
`git show --stat a5494f5f`: `crates/illustrate/src/{compose,encode,layer,vision}.rs`,
`crates/illustrate/tests/engine/id1_render.rs`. All five are inside the allowed lists (F1: encode, compose, layer,
id1_render; F2: vision; F3: layer, compose, cli, id1_render, id1_cli). The plan's tracker and Review log lines
landed in the runner's commits. `bfe985d0` touches only the fix handoff (orchestrator note). Nothing outside the
perimeter.

## Checks (tree `9f2a1d62`, `git status --porcelain` empty; one cargo command at a time)
| Command | Result |
|---|---|
| `cargo test -p psm-illustrate` | 54 passed, 0 failed (9.2 s), incl. `id1_clearing::id1_c2b_vision_cutout` with real Apple Vision on the host |
| `cargo clippy -p psm-illustrate --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | exit 0 |

The prompt's `psm-testkit --test suite` form does not apply: this crate's tests are its own `engine` target, run
in full above. No workspace check: no other crate depends on `psm-illustrate` (only its own manifest names it),
and clippy `--all-targets` type-checks the crate and its tests. No frontend changed.

**Variation (new evidence, outside the suite).** The CLI binary built by the run above
(`apps/desktop/src-tauri/target/debug/psm-illustrate`) drew all 15 fixture drawings with r1's view (extent bottom
120 cm, extent right 45.5 cm) into `/tmp/id1rev2/`, plus r1's seat-height-only view on `dchairA_side` with the
recorded spots answer. Outputs were compared against r1's outputs in `/tmp/id1rev/`.

## Findings resolved
- **F1 · resolved.** `reduce_colours` reserves ink, highlight, halo and transparent, and an opaque pixel matches only
  entries with alpha > 127. On all 15 drawings every pixel column along the bottom line holds a dark pixel at alpha
  ≥ 241 (exactly 255 on 14; `table_extended` uses a kept (36,36,36,241) entry). r1 measured alpha 0–8 on three of
  them. The new test `id1_c12b_chest_dimension_ink_survives_lossless_webp` goes through compose → reduce → WebP →
  decode on `chest_front` and would fail on r1's code (no pixel equals ink there). **But see R2-1:** reserving the
  highlight colour unconditionally created a new defect.
- **F2 · resolved.** `local_fallback` and the "failed to load ANE model file" match are deleted;
  `cutout(path).map_err(IllustrateError::Cutout)?`. No other fallback path in the crate (`grep fallback src/` empty).
  C2(b) passes on the host with real Vision (the orchestrator's host run and mine).
- **F3 · resolved.** `compose` takes the bounding box of alpha > 0 pixels of the drawing it composes and passes it as
  `line_svg(…, outline: PxBox)`. For a cleared drawing this box equals the silhouette's: edge-touching white is alpha
  0 and outside the silhouette; non-white and small enclosed white are alpha 255 and inside; large enclosed white is
  alpha 0 but lies inside the box by construction. The CLI passes `cleared.drawing` (cli.rs `compose(&cleared.drawing,
  …)`), so no CLI change was needed. Measured end to end: the seat line on `dchairA_side` now sits at canvas x ≈ 1152
  = (silhouette x1 961 + 30 + margin 201) × scale; r1's position corresponds to 1434. The new test
  `id1_c11_seat_height_line_offsets_from_silhouette_box` asserts the path starts at `x1 + 30 + margin` and fails on
  r1's frame-box behaviour. Registry delta for ID2 (`line_svg` gains `outline: PxBox`) is declared in the fix
  handoff. Sound.

## Remaining findings

### R2-1 · B1 · MUST · route: production — the palette paints the furniture in the highlight colour
**What is wrong.** `encode::reduce_colours` now always puts `LineStyle::HIGHLIGHT` (`#B26B39`) in the palette, then
fills the other ~12 slots with the most frequent colours (fill, near-fill, white variants). Every opaque pixel maps
to the nearest entry by squared RGBA distance. The drawing's mid-tone outline pixels (anti-aliased greys from the
style drawing and the Lanczos resize) have no grey entry near them, and the copper entry is the closest. They are
drawn copper.
**Evidence.** CLI output with **no** `--highlight`, counting pixels exactly (178,107,57,255): cabinet_front 8 627,
cabinet_open 10 764, cabinet_side 1 863, chest_front 8 840, chest_side 2 418, dchairA_main 7 184, dchairA_side 2 614,
dchairB_main 6 689, dchairB_side 4 182, easychair_main 9 182, easychair_side 7 923, sideboard_front 7 781 (the
try-out drawing), sideboard_side 1 017, table_extended 5 288, table_main 5 138. r1's outputs of the same inputs: 0 on
all 15. The source drawings hold 0 warm pixels (R − B > 60). Viewed at full size: the chest's top edge and drawer
lines and the easy chair's frame are drawn with copper strokes beside the ink. With `--highlight` the palette is the
same, so the drawing is copper in the same places and the highlighted line is no longer the only copper thing.
**Why the suite is green.** C12(b) asserts ≤ 16 colours and a lossless round trip; C11(d) checks the highlight only
in the SVG text. No row looks at the drawing's colours after reduction.
**Authority.** 08D §6.3 stage 4 (the styled drawing is colour-reduced to cut anti-aliasing noise, not recoloured);
08D §8 (render "with dimension X highlighted": the highlight marks one dimension); master plan §6 (line style within
the spike's `detail.py` look); the style itself (`STYLE_INSTRUCTION`: dark grey outlines, light warm grey fill).
**Correction.** Drawing pixels must never map to a line-only colour. Smallest options: reserve a line colour only when
the line layer actually used it (highlight only when a line is highlighted) **and** keep drawing pixels from matching
line-only entries; or follow 08D's order (reduce the resized drawing first to 16 − k colours, then lay the line
layer on top with its colours snapped to the line palette). Either way F1 must stay fixed. Prove it at the
compose → reduce → WebP → decode boundary on at least two drawings (e.g. `chest_front`, `easychair_main`): with no
line highlighted, no decoded pixel equals the highlight colour; with the bottom line highlighted, every
highlight-coloured pixel lies within a few pixels of that line's path or its label; F1's ink check still holds.
**Files the fix may touch.** `crates/illustrate/src/encode.rs`, `src/compose.rs`, `src/layer.rs` (only to share style
colours or report which colours the layer used), `src/cli.rs` (call site only), `tests/engine/id1_render.rs`.

## Triage (flow §5)
| Item | Class | Reason |
|---|---|---|
| R2-1 highlight colour bleeds into every drawing | **MUST** | user-visible wrong outcome: every delivered illustration shows copper outlines the drawing never had; the highlight render loses its meaning |
| Faint fringe (alpha 1–127) forced opaque | DROP → backlog | finish quality, not a contradiction; revisit with R2-1 |
| F1's test checks a single ink pixel | DROP → backlog | "more tests"; it fails on r1's defect |
| No row guards the drawing's colours | DROP → backlog (lesson) | plan lesson |

## Verified correct this round (beyond the resolutions)
- `compose`'s empty-drawing fallback (`PxBox` 0,0,0,0) is reachable only with no silhouette, where no line can be
  placed; harmless.
- Output stays ≤ 16 colours on all 15 drawings (5–16 distinct values); sizes 10–80 KB except `cabinet_open` 195 KB
  (already noted in r1).
- Line positions, labels and arrowheads look right on `chest_front` and the chair seat view; text legible.

## Notes written to backlog
`docs/implementation/backlog_illustrator/ID1_engine.md`: three r2 lines (fringe forced opaque; F1's one-pixel test;
lesson: no row guards the drawing's colours).

## Lessons for the plans
A render row should assert what must **not** appear (the highlight colour when nothing is highlighted) on more than
one drawing; "≤ 16 colours" alone lets a palette recolour the furniture. Fold into ID1's C12 or ID2's render row and
into master plan §6's reduction description.

## Probe declaration
No production or test file edited. No mutation probes (flow §4). CLI runs wrote only to `/tmp/id1rev2/` and
`/tmp/id1rev2_line.py` (outside the repo). The cargo build wrote only to the existing target dir. Repo files written:
this handoff, the plan's Tracker line and a Review log entry in `docs/implementation/plans/ID1_engine.md`, three
lines appended to `docs/implementation/backlog_illustrator/ID1_engine.md`. Nothing committed.
