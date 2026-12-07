---
plan: ID1_engine
role: review
round: 3
verdict: CHANGES_REQUESTED
state: OWNER_DECISIONS_PENDING
date: 2026-12-07
actor: opus
---

# ID1 engine — re-review r3 (after fix 2)

**Summary.** R2-1 is resolved as its correction asked: with nothing highlighted, no output pixel is the highlight
colour on any of the 15 fixture drawings. But the fix's mechanism (a pixel may use the ink or highlight entry only if
it is **exactly** that colour) breaks the line layer, because `compose` draws the lines at canvas size and then
Lanczos-shrinks the whole image to 1600 px, so almost no line pixel stays exactly ink or copper. **R3-1 (MUST):** on
5 of 15 drawings the dimension lines and their numbers come out pale grey (≈ 210–230 of 255) on white, which is F1
back in a new form; with a highlight, the highlighted line keeps 1–35 copper pixels on every drawing, and on the
try-out drawing (`sideboard_front`) both lines and both numbers turn pale. Two fixes are spent (flow §5: never more
than two), so this goes to the owner: one card below.

## ⚠ OWNER DECISIONS REQUIRED (1)

**Card 1 — Allow a third, narrow fix to the drawing engine's colours?**
- **Question:** May the engine get one more fix (beyond the two-fix limit) so dimension lines and numbers stay dark and the highlight stays copper?
- **Story:** You run the engine on the chest drawing with width 120 cm. The line and "120 cm" come out light grey on white, almost invisible, while the sideboard looks fine. Ask for the width line highlighted on the sideboard, and both lines and both numbers fade, with no copper anywhere. Once ID2 is built, a third of shop drawings would carry numbers a buyer can barely read.
- **Branches:** *Yes* → one narrow fix in this engine (draw lines after shrinking, check all 15 drawings), then a re-review. *Defer to ID2* → ID1 is approved as is and ID2's render step must fix it first. *No* → ID1 stays blocked.
- **Recommendation:** Yes. The fix is small and local, and ID2 should start from an engine that draws readable lines.
- **On silence:** the gate holds; ID1 stays CHANGES_REQUESTED and ID2 does not start.
- **Trace:** ID1·C12, review R3-1, flow.md §5, 08D §5.3, §5.4, §6.3 stage 4, §8.

**Review history.** r1 settled HD7, port constants, CL clearing and silhouette, `cm_label`, `place` (DI2.3–DI2.7),
`layout`, `accept`, `iou_by_box`, the code drawing, the row trace for the 52 original rows and guide rows. r2 settled
F2 (no Vision fallback) and F3 (lines offset from the silhouette box) and found F1 resolved (lines dark on 15/15).
Not re-verified here. This round covers the fix seam: `encode::reduce_colours` and the new test
`id1_c12d_line_colours_do_not_recolour_drawings`, plus F1 regression on the same seam.

## Gate
Tracker: `IMPLEMENTED (fix 2, 2026-12-07, codex)` with a fix note. Fix checkpoint `e89e10c8` exists. The fix handoff's
sandbox block (Vision C2(b)) was overridden by the orchestrator's host run (`2deb5f0e`, handoff state DONE). Passed.

## Perimeter check
`git show --stat e89e10c8`: `crates/illustrate/src/encode.rs`, `crates/illustrate/tests/engine/id1_render.rs`,
the fix handoff, and the plan's tracker line + one Review log line. Both code files are in R2-1's allowed list
(encode, compose, layer, cli, id1_render). `2deb5f0e` (orchestrator) touches only the fix handoff and ID2–ID4 plan
notes, which is the orchestrator's lane, not the fix's. Nothing outside the perimeter.

## Checks (tree `39fc538f`, `git status --porcelain` empty; one cargo command at a time)
| Command | Result |
|---|---|
| `cargo test -p psm-illustrate` | 55 passed, 0 failed (15.3 s), incl. `id1_clearing::id1_c2b_vision_cutout` with real Apple Vision and the new `id1_c12d_…` |
| `cargo clippy -p psm-illustrate --all-targets -- -D warnings` | clean (exit 0) |
| `cargo fmt --all -- --check` | exit 0 |

The prompt's `psm-testkit --test suite` form does not apply: this crate's tests are its own `engine` target, run in
full above. Typecheck: clippy `--all-targets` type-checks the crate and its tests; no other crate depends on
`psm-illustrate` (r2), and no frontend file changed.

**Variation (new evidence, outside the suite).** The CLI binary built above drew all 15 fixture drawings with r2's view
(extent bottom 120 cm, extent right 45.5 cm), once plain and once with `--highlight w`, into `/tmp/id1rev3/`. Compared
against r2's outputs in `/tmp/id1rev2/` and the source drawings (Python/PIL, scripts in `/tmp/id1rev3_tools/`).

## Findings resolved
- **R2-1 · resolved as stated.** `reduce_colours` reserves `#B26B39` only when the composed image holds an exact pixel
  of it, and an opaque pixel may select the ink or highlight entry only when it equals it. Plain renders: 0 pixels of
  (178,107,57,255) on all 15 drawings (r2: 1 017–10 764). The new test fails on r2's code (the plain decoded image
  held copper there). **But the mechanism causes R3-1.**

## Remaining findings

### R3-1 · B1 · MUST · route: production — dimension lines and numbers fade to pale grey; the highlight disappears
**What is wrong.** `compose` draws the line layer onto the full canvas (drawing + 16 % margin, e.g. 1656 px for a
1254 px drawing) and then Lanczos-resizes the whole image to 1600 px. After the resize almost no line or glyph pixel
is exactly `#262626` or `#B26B39`. The new exact-match filter (`p == c || (c != ink && c != highlight)`) therefore
sends those pixels to the nearest **other** opaque entry. When the ~12 frequency slots hold no dark grey (the fixture
drawings are pale, darkest pixel ≈ 200–228), that entry is a pale drawing grey. The highlight is reserved only if an
exact copper pixel survived the resize, and even then its anti-aliased stroke cannot use it.
**Evidence (CLI, tree `39fc538f`).**
- Exact ink pixels in the whole plain image: r2 522–48 777 → r3 9–886. Darkest opaque non-ink entry left in r3's
  output: (228,226,223) cabinet_front, (187,185,183) cabinet_open, (213,210,208) chest_front, (220,217,213)
  dchairA_main, (207,205,202) easychair_side.
- Share of pixel columns along the bottom line with a dark (luminance < 160, alpha > 127) pixel within ±4 rows: r2
  100 % on all 15. r3 plain: **0.0–0.1 %** on cabinet_front, cabinet_open, chest_front, dchairA_main, easychair_side;
  100 % on the other 10. r3 with `--highlight w`: the same five plus **sideboard_front** (the try-out drawing) at 0 %.
- Highlighted renders: exact copper pixels 1 (table_extended) to 35 (easychair_side) per image; the highlighted line
  is drawn dark grey or pale grey, not copper. Viewed at full size: chest_front's "120 cm" and its line are light grey
  outlines on white (r2: dark); the highlighted sideboard shows both lines and both numbers faint, no copper.
**Why the suite is green.** `id1_c12b_chest_dimension_ink_survives_lossless_webp` passes if any one pixel in a 7-row
band equals ink (chest_front keeps 45). `id1_c12d_…` asserts only that ≥ 1 highlight pixel exists and that all lie near
the bottom line (chest 7, easychair_main 23). Neither looks at how much of the line survives.
**Authority.** 08D §6.3 stage 4 (the line layer is composed with the drawing; reduction cuts the drawing's
anti-aliasing noise), §5.3 (labels carry a halo "to stay readable"), §5.4 / M-DI1 (the number on every delivered
illustration), §8 (render "with dimension X highlighted"); r1 F1 and the FIX2_AUTHORISED line ("keep F1 fixed").
**Correction.** Keep the two kinds of pixel apart by construction instead of by exact colour: shrink and reduce the
**drawing alone** first (to 16 − k colours, k = the line colours in use), then draw the line layer at the output scale
(a `Transform::from_scale` in `resvg::render` over the reduced, resized drawing), then map each pixel the line layer
changed to the nearest of the line colours (ink, halo, highlight when used) or the reduced drawing colour beneath it.
F1, R2-1 and this finding then hold on every drawing. Prove it at the compose → reduce → WebP → decode boundary on
all 15 drawings (they are loaded already by C5): every column along the bottom line holds an ink pixel (or a
highlight pixel when it is highlighted); nothing highlighted → no copper pixel. **Files:** `src/compose.rs`,
`src/encode.rs`, `src/layer.rs` (only if the scale must pass through), `src/cli.rs` (call site only),
`tests/engine/id1_render.rs`.

## Triage (flow §5)
| Item | Class | Reason |
|---|---|---|
| R3-1 lines, numbers and highlight fade after reduction | **MUST** | user-visible wrong outcome: on a third of the fixture drawings the dimension numbers are near-invisible light grey, and the highlight render shows no highlight on any drawing |

No DROP items this round. The three r2 backlog notes stand (the fringe one is now part of R3-1's area).

## Verified correct this round
- Plain renders contain no copper on any drawing (R2-1's stated outcome).
- On the 10 drawings whose frequent colours include a dark grey, lines and numbers stay dark (100 % of columns).
- Output stays ≤ 16 colours (5–16 distinct values) on all 15; C12(c) determinism still green.
- `has_highlight` reads the composed image only; no hidden state between renders.

## Lessons for the plans
1. A render row must measure **coverage** of the line, not the existence of one pixel: "every column along the
   line holds a line-colour pixel", on all fixture drawings, plain and highlighted. Single-pixel checks passed
   through F1 and R3-1. Fold into ID1·C12 (if a third fix runs) and ID2's render row.
2. Master plan §6 should state the composition order 08D implies: drawing resized and reduced first, line layer drawn
   at output scale on top. Two fixes in a row patched the palette because the order was left to the implementer.

## Probe declaration
No production or test file edited; no mutation probes (flow §4). CLI runs and analysis wrote only to `/tmp/id1rev3/`
and `/tmp/id1rev3_tools/` (outside the repo). The cargo build wrote only to the existing target dir. Repo files
written: this handoff, the plan's Tracker line and one Review log entry in `docs/implementation/plans/ID1_engine.md`.
Nothing committed.
