# Dimension illustrator spike — 2026-12-06

Pre-ratification spike for chapter 08D, run on the dev Mac (macOS 26.5, Rust 1.99.1) with no provider key: no
Keychain read, no paid call. Scratch code only (a throw-away cargo project in the session scratchpad, about 700
lines); nothing in the repo was built or changed except this file.

**Short answer.** The free toolchain works and is fast (under 1 s per photo). Apple Vision cuts the piece out
well but **fills the open space between legs**, so a second, colour-based clean-up step is needed and it worked on
three of four pieces. Dimension lines and text render cleanly into small transparent WebP files. The plain
code-made drawing is clean but loses doors, drawers and handles, which confirms the owner's view: a style step is
needed. The image-edit request for that step is written and ready, not run. Shape overlap (IoU) alone does **not**
catch a missing leg; a row-profile check does.

## Test photos

Four adjusted previews (2560 × 1707) of real pieces from the app's `previews/` folder, copied read-only:
sideboard on legs (front), open shelf cabinet on legs (front), cabinet on a leg frame (3/4 view), dining chair
with bouclé seat and back (3/4 view, cream fabric against a cream wall). None was shot as a dimension view;
the 3/4 views are deliberately the hard case.

## S1 — Apple Vision cutout from Rust

| Question | Result |
|---|---|
| Crate fit | **Pass.** `objc2-vision 0.3.2` + `objc2-core-video 0.3.2` work with the repo's `objc2 0.6` / `objc2-foundation 0.3` (resolved `objc2 0.6.5`, `objc2-foundation 0.3.2`). No Swift helper needed. |
| Code | About 110 lines: `VNImageRequestHandler(url)`, `VNGenerateForegroundInstanceMaskRequest`, `performRequests`, pick the largest instance from `instanceMask` (8-bit labels), `generateScaledMaskForImageForInstances` (32-bit float, full photo size), threshold at 0.5. |
| Output | Mask at full photo resolution plus bounding box. Every photo gave 1 instance (the light stand and reflector in some frames were not picked). |
| Time | First call after boot 1.77 s (model load), then **46 ms** warm in-process; 160–210 ms per fresh process. |
| Defect found | **Vision fills the see-through space between legs.** On the sideboard and shelf the area under the body (wall, skirting, floor) is labelled foreground at confidence 254/255, so a higher threshold does not help. Subject lift is made for stickers, not for silhouettes with holes. |

## S2 — Outline and line rules

Clean-up added (S2 fix, ~110 lines, pure Rust): a colour model in Lab from a ring just outside the Vision mask
(background) and from the upper half of the piece (foreground); mask pixels that look like background **and**
connect to the outside through background-like pixels are removed; then a small morphological opening. Time
~155 ms per photo.

| Piece | Removed from Vision mask | Gap rule (row at 10 % height, widest empty span, ≥ 15 % of width) |
|---|---|---|
| Sideboard (front) | 20.9 % | **Found**, between the legs (shown as 105 cm with the placeholder width 120 cm). Legs slightly thinned near the floor (shadow). |
| Shelf cabinet (front) | 16.3 % | **Found**, between the legs. |
| Cabinet (3/4 view) | 1.8 % | Found a span, but between the **front and back** leg of one side (18 cm): in a 3/4 view "between the legs" is ambiguous. |
| Chair (3/4 view) | 13.7 % | **Failed.** The cream bouclé seat and back were removed as "background" (same colour as the wall); one leg cut short. No gap reported. |

Outer outline: `imageproc 0.27` `find_contours` + `approximate_polygon_dp`; holes (open shelf, chair frame) as
separate paths. Extents come straight from the cleaned mask's box.

## S3 — Drawing and WebP

`resvg 0.50` (`usvg 0.50`, `tiny-skia 0.12`, `fontdb 0.24`) with **Inter 4.1 Regular** (OFL, loaded from file).
Extension lines, dimension lines with open arrowheads, centred labels ("120 cm"), height label rotated. Text is
crisp at 1600 px wide. Encoded with `image 0.25.10` lossless WebP (`image-webp 0.2.5`), transparent background.

| Piece | Simplified drawing WebP | Same as PNG | Outline-from-photo WebP |
|---|---|---|---|
| Sideboard | 15 KB | 67 KB | 31 KB |
| Shelf | 18 KB | 69 KB | 38 KB |
| Cabinet | 29 KB | 90 KB | 36 KB |
| Chair | 59 KB | 162 KB | 184 KB |

Drawing plus encoding took about 0.2 s per variant. The SVG of a drawing is 3.5–4.5 KB.

## S4-prep — Style step

**(a) Code-made "simplified" variant.** Smoothed silhouette, flat warm-grey fill, one uniform outline, holes,
and only long straight interior edges (Canny inside the eroded mask, each edge group fitted to a straight line,
snapped to horizontal/vertical within 4°). Result: clean and calm, but it **loses the character of the piece**
(door split, handles, drawer fronts mostly missing; a few stray lines from wood grain). The outline-from-photo
variant keeps the details but is noisy (fabric texture becomes scribble). Neither is the owner's minimal look.

**(b) Image-edit request, ready, not run:** `s4_style_request.sh` in the spike folder. It sends the cut-out piece
(photo with mask applied, cropped, ≤ 1536 px) to `POST /v1/images/edits` with `model=gpt-image-2`,
`background=transparent`, `output_format=png` (webp also accepted), `quality=medium`, `size=auto`, `n=1`, a prompt
fixing pose, proportions and every part, and forbidding text, numbers and dimension lines. The key comes only
from the environment variable `OPENAI_API_KEY`. It strips the image from the saved response, keeps `usage`, and
runs the guard below.

Facts from OpenAI's docs (December 2026; verify before the first live call): transparent background is a
**preview** feature of `gpt-image-2` and needs png or webp output; `input_fidelity` cannot be set on
`gpt-image-2` (always high); a mask must be a PNG of the same size and the model may not follow its exact shape;
newer `gpt-image-2.5` (Flare, Sunburst) and `2.6` models exist at the same $30 per million output-token rate,
and whether they support transparency is not confirmed. Price for `gpt-image-2` at 1024 × 1024 output: low
≈ $0.006, medium ≈ $0.053, high ≈ $0.211, plus input image tokens ($8 per million). **Estimate: about $0.06 per
illustration at medium**, $0.01 at low.

**Guard.** `iou(generated alpha, Vision mask)`, comparing both shapes in the mask's box so a moved or rescaled
drawing is not punished. Self-check of the simplified drawing against its own mask: IoU 0.99 (cabinets), 0.93
(chair, thin parts smoothed). **Blind spot:** erasing one leg of the sideboard still scored **0.986**. A second
check counts solid runs on 19 rows (5 %–95 % of the height); it flagged the missing leg (rows 80–95 %). It also
flagged rows 70–80 % on two faithful drawings where smoothing merged a leg edge, so it should raise "needs
check", not reject on its own.

## What failed or stays open

- Vision alone cannot produce a silhouette with see-through gaps; the colour clean-up works on contrasting wood
  but fails when the piece and the wall share a colour (light upholstery).
- Gap and outline rules assume a straight front or side view; 3/4 views give ambiguous gaps.
- Interior detail from code is not good enough for the wanted look; the image-edit step is untested.
- The guard thresholds (IoU, profile rows) are calibrated on four photos only.

## Recommendations

1. **S1:** use Apple Vision through `objc2-vision` (no new native code, no model download). Keep segmentation
   behind a port so a dedicated model (BiRefNet through `ort`) can replace it without other changes.
2. **S2:** keep the colour clean-up as a second step, and make the **photographer's points** the reliable
   fallback: a "remove this area" or "this is the piece" tap must exist from the first version, because light
   upholstery against a light wall will fail. Dimension views should be shot **straight on** (template
   guidance), and the gap rule needs a "which pair" choice (outermost legs by default).
3. **S3:** `resvg` + one embedded OFL font + `image` lossless WebP is enough; no `webp` crate needed. Store the
   SVG layers and render the WebP on demand.
4. **S4:** run the prepared request on 5–10 straight-on photos with the owner present (≈ $0.50 at medium), judge
   the look, and keep both guards (IoU ≥ ~0.9 and the row profile) as automatic "needs check" flags.

Sources (fetched 2026-12-06): [Create image edit](https://developers.openai.com/api/reference/resources/images/methods/edit/),
[Image generation guide](https://developers.openai.com/api/docs/guides/image-generation),
[GPT-Image-2.5 Flare](https://developers.openai.com/api/docs/models/gpt-image-2.5-flare),
[GPT-Image-2.5 Sunburst](https://developers.openai.com/api/docs/models/gpt-image-2.5-sunburst),
[mask and transparency thread](https://community.openai.com/t/understanding-how-gpt-image-models-on-edits-see-mask-and-transparency/1381752),
[transparent-background preview report](https://mlq.ai/news/openai-previews-native-transparent-backgrounds-for-gpt-image-2-api/).

## Live test (2026-12-06, owner's key, owner's 15 photos of 7 pieces)

Photos: sideboard (front, side), chest of drawers (front, side), cabinet (front, open, side), easy chair (3/4, side),
two dining chairs (3/4, side each), extending table (3/4; extended, a split photo joined). Fixtures and recorded
answers: `crates/illustrate/fixtures/`. Sheets: `design/08D_live_sheet_1.jpg`, `design/08D_live_sheet_2.jpg`
(photo | drawing with lines; **numbers on the sheets are placeholders**, not the pieces' sizes), `design/08D_points_sheet.jpg`.

- **Style call** (`gpt-image-2`, medium, `/v1/images/edits`, prompt `tools/spikes/dimension_illustrator/prompt_v2.txt`):
  `background=transparent` is refused ("Transparent background is not supported for this model"), so the drawing
  comes on white and code clears it. Per call ≈ 1 690 input tokens (1 520 image) and ≈ 2 060 output image tokens
  ≈ **$0.06**. All 15 drawings keep pose, angle, every leg, door, drawer and handle; no grain or fabric texture.
- **Background clearing:** flood fill of pure white from the frame edge works for case goods; a chair keeps enclosed
  white (30 % of one chair's opaque area), so enclosed pure-white regions must be cleared too.
- **Cutout-based checks** (IoU ≥ 0.90 and row profile against the Vision + clean-up mask): 12 of 15 flagged, nearly
  all false (chairs: IoU 0.62–0.87 because the photo cutout is wrong, not the drawing). Not usable as a gate.
- **Drawing check by a model** (`gpt-6.1-terra`, low, strict schema; `compare.py`): 2 660 input / 28–143 output tokens
  ≈ **$0.003**. Caught the tampered drawing (one leg erased: "Right front leg is missing"), passed the original;
  flagged 3 of 15 real drawings: sideboard side (an invented vertical handle on the side panel: a real
  hallucination), cabinet front (rear legs drawn that are barely visible), dining chair B side (a far rear leg
  missing). The last two are borderline; a photographer would look and approve.
- **Points call** (`gpt-6.1-terra`, low; `points.py`): seat front edge, armrest top and floor under the front leg on
  three chairs, ≈ 1 380 input / ~100 output tokens; all seven spots on target by eye (sheet), good enough as a
  proposal the photographer corrects.
- **Files:** lossless WebP of the styled drawing with lines: 250–800 KB at 1600 px (anti-aliasing noise; the clean
  code drawings were 15–59 KB). Colour-reduce before encoding.
- **3/4 views:** the style keeps the angle; horizontal/vertical lines read acceptably on case goods, the owner judges
  them on the chairs and the table. The `gap` rule on side and 3/4 views measures from a front to a back leg.
- Total spend of the live test ≈ **$1.05**.

## Detail views (2026-12-06, owner request)

Same six chair drawings (no new style call); spots located **on the drawing** by `gpt-6.1-terra` (low, strict schema;
`detail.py`), lines drawn by code. Main 3/4 views: backrest width (above), backrest height (right), seat width (at the
front edge). Side views: seat height (front, to the floor), seat depth (above the seat), armrest height (easy chair,
second row). **21 of 21 spots found**, on target by eye (`design/08D_detail_sheet.jpg`; numbers are placeholders).
≈ 1 400 input / 115–260 output tokens per view ≈ $0.003. Weak spots: a seat-width line on a 3/4 view runs across the
drawing and a stretcher crossed its label (fix: label halo); two front lines on the easy chair's side sit close
(rows). Recorded answers: `crates/illustrate/fixtures/responses/spots/`.

## Aligned lines (2026-12-06, owner question)

`detail.py` axis `aligned`: the line runs parallel to its two spots, offset along the normal away from the drawing's
centre, label rotated upright with a white halo. On the three 3/4 chairs and the 3/4 table (`design/08D_aligned_sheet.jpg`,
placeholder numbers): backrest widths and the table's length (140) and width (90) follow their edges cleanly. A
backrest *height* between two spots that are not one above the other comes out slanted (dining chair B), so heights
default to straight. One seat width's outer side is the seat itself, so its line crosses the seat: the per-line flip
and the halo handle it. 16 of 16 spots found; ≈ $0.003 per view.

## Cheaper style call (2026-12-07, owner: "let's test 2")
Same prompt (`prompt_v2.txt`), same model `gpt-image-2`, the 17 live-test inputs; each drawing judged by the
production-shape check (`gpt-6.1-terra`, low). Script `tools/spikes/dimension_illustrator/cheaper.py`. Sheets:
`local_illustrator/cheaper_style_{1,2,3}.jpg` (photo · today's medium · low · low with a smaller input).

| Setting | Input tokens | Output tokens | Cost per drawing | Time | Judge passed |
|---|---|---|---|---|---|
| Today: medium, input 1536 (2026-12-06 run) | ≈ 1 690 | ≈ 2 060 | ≈ $0.075 | ≈ 27 s | 12 / 15 |
| **A: low, input 1536** | 1 664 | 222 | **$0.020** | 11.8 s | 15 / 17 |
| B: low, input 1024 | 1 161 | 222 | $0.016 | 11.3 s | 15 / 17 |
| C: medium, input 1024 | 1 161 | 1 995 | $0.069 | 27.4 s | 15 / 17 |

Output size stays 1254 × 1254 (1774 × 887 for the wide table) in every setting. The judge's findings are the same
kinds for every quality (a half-hidden rear leg, an invented handle on the sideboard's side panel). By eye the low
drawings match medium: same outline, doors, drawers, handles, chair rails; lines a touch lighter. B dropped the far
front leg of chair A's side view. **Recommendation: quality `low`, input unchanged (A): −73 % per drawing, ~2× faster.**
Quality is already a setting (Settings → Illustrator → Models → Style quality); the default is `medium`
(`crates/research/src/illustrator/config.rs` `ImageModel::default`). Spend of this test ≈ $2.05 (51 drawings, 51
checks, 6 drawings of a first run lost to a script bug).
