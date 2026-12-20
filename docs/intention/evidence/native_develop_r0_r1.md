# Native develop — first evidence (R0 decode, R1 colour), 2026-12-19

**For:** `docs/intention/improved-session-manager/native_image_engine_assessment.md` §10 (proofs R0, R1).
**Scripts:** `tools/spikes/native_develop/`.
**Data:** two reference packages made on the work Mac with `tools/capture_one_package/collect.sh` (kept outside the
repo):
- 6 items, 107 RAWs, with their Capture One settings files and Capture One's 2560 px adjusted previews;
- 1855 catalogue thumbnails.

**Machine for timings:** dev Mac (M4 Pro, 24 GB, macOS 26.5.2). The work Mac is an **M1 Pro, 16 GB, macOS 26.6.2**,
running Capture One 16.9.2.24; it has not been timed yet.

## What the work Mac really applies (from the package)

- **Camera and files:** ILCE-7RM5 firmware 4.00, FE 20-70 mm F4 G. `Exp_Format = RAW lossless compressed`,
  9504 × 6336, ~77 MB per file. The studio light is constant: every RAW's as-shot white balance is 4788 K / tint
  −3.6.
- **Session Manager settings:** `style_name = BEYO 2026`, default shape 1:1, output 2048 px q90.
- **`BEYO 2026` Style**, global part:
  - ProStandard ICC + Auto film curve;
  - exposure +0.31, contrast +7.5, brightness −4, highlight recovery −48, shadow recovery −36;
  - three-way colour balance; 8-range colour corrections;
  - unsharp mask 478 / radius 1.97 / threshold 0.5; NR 50, colour NR 50, **AI denoise 50**, moiré 8;
  - WB 3581 K / 0.34;
  - **5 fixed dust spots** (sensor dust).
- **The Style's three layers:**
  - **Background** (AI background mask, MaskType 3): exposure +0.05, brightness +8, contrast −8, WB 4119 K.
  - **Subject** (AI subject mask, MaskType 2): exposure +0.15, brightness +2.4, contrast −13.5, HR −10, WB 3825 K.
  - **"Match Look"** (full-image layer, `AIColorGrade = 1`): saturation +22, shadow +27, black +32, curves,
    colour balance, colour corrections.

  These layers are "the retouch already set". There is no healing or object removal in these items.
- **Profile oddity:**
  - The Style names the **ZV-E10** profile and curve (`SonyZVE10-ProStandard.icm`, `SonyZVE10-Auto.fcrv`),
    carried over from the old camera.
  - Each photo's own adjustments name `SonyA7RM5-ProStandard.icm`.
  - Which one Capture One renders with is not settled here. Worth checking in Capture One's Base
    Characteristics panel.
- **Geometry:**
  - Every keystone value is 0 in all 120 settings files. **No four-point keystone was applied in these items.**
  - Session Manager's own straighten was used 3 times (−0.3° … −0.6°).
  - Capture One's lens correction is on: distortion curve (`LensGeoAbr`), chromatic aberration, light fall-off
    data.
- **Capture One's support folder** on the work Mac holds **270 GB of `Backups`** and a 3.4 GB batch queue. Not
  ours, but disk.

## Settings-file structure and the four-point keystone (package `…-0911`, item T2-151226)

**Structure.** A photo's `.cos` holds, inside `<VAR>`:
- `DL`: camera defaults, with `SonyA7RM5-ProStandard.icm`;
- `AL`: the person's own changes (colour tag, keystone, rotation);
- `LA` × 3: the Style's layers;
- `SL`: the applied Style, with `SonyZVE10-ProStandard.icm` and the Style's values converted to this camera's WB
  multipliers.

The Style overrides the defaults, so the **effective profile is very likely the ZV-E10's** (to confirm in Capture
One's Base Characteristics).

**Keystone sample (DSC09640, a top-down tabletop from a ladder, Split into two 2048 px squares):**
- `AL` holds `GeometryKeystoneTiltY 10.58°`, `TiltX −2.69°`, `Skew 0.41`, `Rotation 1.30°`, `Amount 100`; `DL`
  holds `GeometryKeystoneFocalLength 0.7237` (≈ focal / sensor diagonal; EXIF 31 mm).
- The guide points themselves are not stored.
- Session Manager recorded `keystoneVertical 10.58`, `keystoneHorizontal −2.69`, `rotation 1.30` in the
  composition fingerprint. Its own straighten on top was 1.2°.

**Re-applying the angles natively** (`tools/spikes/native_develop/keystone.py`):
- Model: virtual camera rotation H = K·R·K⁻¹, with f = 0.7237 × the image diagonal, then the largest centred 3:2
  crop.
- This moves the native render towards Capture One's (edge correlation 0.59 → 0.70; best signs tiltY +, tiltX +,
  rotation +, order Rz·Ry·Rx).
- Even after the best extra scale and shift, Capture One's table stays slightly wider. Its aspect/skew handling
  is not reproduced.
- **Conclusion:** the native tool should work from the four points directly, not reproduce Capture One's
  parameters.

**Catalogue hue count** (1856 thumbnails from the work Mac; saturation ≥ 0.35):
- red to orange (0–45°): ~72 % of saturated pixels;
- violet 270–285°: in 0 photos; purple and magenta 285–330°: in ≤ 4 photos; blue 225–255°: in ≤ 40 photos.

## R0: Apple's RAW engine on the real files

All 9 tested RAWs (4 items) open with `CIRAWFilter`:
- decoder version 8;
- native size 9504 × 6336;
- `isLensCorrectionSupported = true`, and lens correction is on by default.

| Measure (M4 Pro) | Result |
|---|---|
| First open in a process | 4.6 s (one-time framework start-up), then 0.03–0.19 s per file |
| Full-resolution develop, forced render to RGBA16 | **0.61–0.67 s** per 61 MP photo |
| 2560 px preview (`scaleFactor`), warm | **~50 ms** |
| Peak memory, 3 photos in one process | 3.4 GB (includes a 482 MB full-resolution buffer per render) |

Geometry: Apple's lens-corrected frame and Capture One's frame have the same size and field of view. Content sits
about 10 px apart at 2560 px (~0.4 %): the two distortion corrections differ slightly.

## R1: colour against Capture One (first pass)

- **Raw difference:** Apple's defaults (as-shot WB, no Style) differ from Capture One's `BEYO 2026` rendering by
  ΔE2000 ≈ **14.5 mean / 19 p95**. Native is cooler, flatter and less saturated.
- **One fit:** a single global second-order RGB transform was fitted on **one** photo (Sd5 DSC00257) and tested
  on 8 others from 4 items, including 3 items it never saw. Previews downscaled to 384 × 256.

| Photo | Item | Defaults mean / p95 | Fitted mean / p95 |
|---|---|---|---|
| DSC00257 (train) | Sd5 | 14.5 / 18.8 | 1.1 / 2.8 |
| DSC00259 | Sd5 | 14.5 / 18.9 | 1.4 / 4.6 |
| DSC00263 | Sd5 | 14.6 / 19.0 | 1.1 / 2.7 |
| DSC09962 | Bsh4 | 14.4 / 18.8 | 1.1 / 2.7 |
| DSC09968 | Bsh4 | 14.5 / 18.8 | 1.2 / 3.3 |
| DSC00390 | PRE-ORDER_32 | 15.5 / 19.1 | 1.6 / 4.5 |
| DSC00391 | PRE-ORDER_32 | 15.3 / 18.6 | 1.3 / 3.7 |
| DSC00081 | Sd2 | 14.6 / 18.9 | 1.2 / 3.1 |
| DSC00079 | Sd2 | 14.3 / 19.0 | 1.3 / 4.2 |

**On the furniture only:**
- Boxes around the piece, at 1000 px: DSC09962 **2.5 mean / 6.0 p95**; DSC00390 **3.8 / 9.7**.
- Lightness L* differs by under 1.
- Seen side by side, the wall, floor and fabric match. Teak is slightly darker and redder in the native version.
  That is the Subject layer (+0.15 EV, brighter, less contrast), which a global transform cannot reproduce.
- **Detail at 2560 px:** Capture One is crisper in the wood grain. The Style sharpens strongly; Apple's defaults
  barely do. No demosaic artefacts seen at this size; full-resolution detail needs a master (the package had
  none).

## Work Mac timing (M1 Pro 16 GB, macOS 26.6.2, 2026-12-19)

Run with `tools/spikes/native_develop/time_work_mac.sh` on the 8 newest production RAWs in the capture root
(ILCE-7RM5, lossless compressed L).

| Step | First photo (engine start-up) | Warm (7 photos) | M4 Pro dev Mac, warm |
|---|---|---|---|
| Full size 9504 × 6336, develop + lens correction + JPEG | 5.46 s | 0.82–0.92 s | 0.59–0.71 s |
| 2560 px preview (opening the RAW included) | 0.65 s | 0.59–0.65 s | ~0.39 s |
| One exposure change on an open preview, rendered | 12 ms | 10–12 ms (worst 12 ms) | ~7 ms |
| Peak memory (whole run) | | 1.4 GB | 1.4 GB |

Against 10K's M-ND4 and M-ND6 on the work Mac:
- preview after arrival 0.6 s (target ≤ 2 s);
- one slider change 12 ms (target ≤ 150 ms);
- full output 0.9 s (target ≤ 3 s);
- peak 1.4 GB (target ≤ 4 GB).

All are inside their targets, with headroom.

**What this does not cover yet:**
- the full adjustment stack (curves, colour kernels, Subject/Background masks);
- clean-up (10L, budget ≤ 3 s);
- a capture burst.

**Engine start-up:** about 5 s once per launch. The engine lane warms up at launch (10K MC-ND5), not on the first
arrival.

**Conclusion:** the M1 Pro is enough; no new Mac is needed for development speed.

## Owner decision after this evidence (2026-12-19)

- **The colour baseline is the A7R V's own profile.** The ZV-E10 profile carried by the `BEYO 2026` Style is
  treated as a mistake and will not be reproduced.
- The R1 comparison above measured agreement with Capture One's **current** rendering. It shows the fitting
  method works. **It is not the target.** The target is a ColorChecker-measured A7R V baseline plus the
  owner's re-tuned look.
- **ISO 100** for main shots; AI denoise is no longer required.

## What this settles and what it does not

**Settled:**
- R0: the owner's RAW mode decodes natively, lens corrections included.
- Speed: full-resolution develop is fast enough to drop the master TIFFs (on the dev Mac; the M1 Pro is
  expected to be 2–3× slower).
- Interactive previews are realistic.
- Wall and floor colour is matched closely by one global transform from one photo.

**Next steps:**
1. **Two-region fit** (subject and background separately, with Apple Vision's subject mask, the same split
   Capture One's Style uses).
2. **Sharpening and noise reduction** set to match.
3. Repeat the timing on the M1 Pro.
4. Full-resolution 100 % comparison against a Capture One master.

**Caveat:**
- The studio changes to **all-white floor and wall** the week after 2026-12-19, and the Style will likely be
  re-tuned for it.
- The fit above is for the old set. Shoot a ColorChecker on day 1 in the new studio and set the target look
  there, as an owner-approved reference rather than "whatever Capture One does".

## Inventory probes (mechanism inventory, 2026-12-19, changelog N11)

**Machine:** dev Mac (M4 Pro, 24 GB, macOS 26.5.2, build 25F84). **Files:** A7R V RAWs from the work-Mac reference
packages (outside the repo; the session capture root is not present on the dev Mac), mainly item T2-151226 file
DSC09640 (9504 × 6336, 31 mm). Opened read-only through `CIRAWFilter`; outputs written to a scratch folder and deleted.
Scripts and exact commands: `tools/spikes/native_develop/inventory/README.md`. Contracts that rely on these rows are
in `book/10M_native_contracts.md`.

| ID | Question | Result |
|---|---|---|
| IP1 | Same recipe twice in one process: identical bytes? (decoder 8, exposure +0.31, 4500 K / −2, sharpening 0.6, NR 0.3 / 0.5) | **Yes.** Full-resolution RGBA16 TIFF (481 794 444 B), 2560 px PNG and 2560 px JPEG: SHA-256 equal on both renders. |
| IP2 | Same recipe in two separate processes | **Yes**, all three files SHA-256 equal to IP1's. |
| IP3 | Software renderer (`kCIContextUseSoftwareRenderer`) vs default (GPU), with a Core Image chain after the RAW stage (colour controls + unsharp mask) | **Identical bytes** (2560 px PNG). Recorded as observed; the option may not move the RAW decode itself off the GPU. |
| IP4 | `decoderVersion` 7 vs 8 (both supported; 8 is the default) | **Different:** max difference 155 / 255 per channel, 58 % of pixels differ by more than 1. The decoder version must be set explicitly and recorded; a macOS default change would otherwise re-render every photo differently. |
| IP5 | Lens-corrected frame size vs the RAW's | Lens correction on and off both give **9504 × 6336 = `nativeSize`** (correction rescales inside the frame). Preview at `scaleFactor = 2560/9504`: **2560 × 1707** (1706.67 rounded). The preview is the full frame scaled: best alignment with a downscaled full render at shift (0, 0), mean difference 1.15 levels. |
| IP6 | Orientation | 60 of 60 sampled RAWs carry orientation 1 (tripod, landscape). **Portrait (orientation 6/8) UNPROBED**: `osascript -l JavaScript info.js <portrait.ARW>`. |
| IP7 | Vision foreground mask (`VNGenerateForegroundInstanceMaskRequest`, revision 1) | **Repeatable:** 4 runs in 2 processes, PNG bytes equal; 46 ms warm at 2560 px, 401 ms warm at full size (1.4 s first). **Size-dependent:** masks computed from 9504 or 4752 px inputs, resized to 2560, differ from the 2560 mask on 0.21 % of pixels by more than 8 levels (max 128, at edges). One analysis size must be fixed. |
| IP8 | A 1024-row band rendered alone vs the same rows of a whole full-resolution render (with sharpening, NR, unsharp mask) | **Not identical:** max 2 levels, on 1 × 10⁻⁷ of pixels. One render geometry per purpose is needed for byte-identical repeats. |
| IP9 | Does `linearSpaceFilter` run before lens correction (sensor coordinates)? | **No.** An 80 × 80 marker drawn by the hook lands at the same position with lens correction on and off: the hook works in the corrected frame. |
| IP10 | How far lens correction moves edge content, by focal length (26 mm and 70 mm files) | Textured mid-edge patches move **≈ 60–80 px** (full resolution) between correction off and on; the move differs by **≈ 10–20 px** between 26 and 70 mm at the same position. Rough: low-texture patches gave unreliable matches (search bound hit), so only the order of size is settled. A sensor dust spot therefore lands up to ~20 px apart in the corrected frame at different zoom settings (owner card D1). |
| IP11 | Peak memory while writing two full-resolution RGBA16 TIFFs and two previews in one process | Peak footprint **3.95 GB** (1.93 GB resident): full-resolution 16-bit encode copies come close to M-ND6's 4 GB on their own (MC-ND15). |

**UNPROBED (commands for the work Mac):**
- Byte equality between the M1 Pro and the M4 Pro for the same recipe: on each Mac,
  `osascript -l JavaScript det.js <out> <same.ARW> A gpu && shasum -a 256 <out>/A-prev0.png`, then compare. Not needed
  by any contract (determinism is required per machine and engine identity), recorded for information.
- Whether a macOS update changes decoder 8's output: re-run IP1 after the next update and compare with the stored hash.
- Registration on the white set (10L MC-SR2): needs plates from the new studio (day 1).

## ColorChecker reference (for NE18; MC-ND16 §A.3; added 2026-12-20 by the orchestrator)
**Edition:** ColorChecker Classic 24, the formulation sold since November 2014 (X-Rite: "ColorChecker24 - November2014
edition and newer", measured 2015-04-28 on an i1Pro 2, M0, no filter; "generic, averaged" reference values).
**Source:** X-Rite support page "New color specifications for ColorChecker SG and Classic Charts" (2015-10-23, modified
2016-06-02), file `ColorChecker24_After_Nov2014.txt` (in `ColorChecker24_After_Nov2014.zip`, dated 2015-08-13). The live
page answers HTTP 403; fetched 2026-12-20 from the Internet Archive:
https://web.archive.org/web/20170714094615id_/http://xritephoto.com/documents/literature/EN/ColorChecker24_After_Nov2014.zip
(page: https://web.archive.org/web/20181127114223/http://xritephoto.com/ph_product_overview.aspx?ID=938&Action=Support&SupportID=5884).
**Cross-check:** colour-science (`colour/characterisation/datasets/colour_checkers/chromaticity_coordinates.py`,
`DATA_COLORCHECKER24_AFTER_NOV2014_CIE_LAB`, develop branch, commit 094a45cb, 2025-08-24): all 72 values equal.
**Illuminant:** the X-Rite file does not state it; D50, CIE 1931 2° observer is the reading of i1Profiler reference files
and of colour-science (ICC D50). Decimal commas converted to points; values as stored. Patch n = (row − 1)·6 + column
(X-Rite field = column letter A–F, row 1–4). Table generated from the downloaded file, not typed.

| # | Name | X-Rite field | L* | a* | b* |
|---|---|---|---|---|---|
| 1 | dark skin | A1 | 37.54 | 14.37 | 14.92 |
| 2 | light skin | B1 | 64.66 | 19.27 | 17.5 |
| 3 | blue sky | C1 | 49.32 | -3.82 | -22.54 |
| 4 | foliage | D1 | 43.46 | -12.74 | 22.72 |
| 5 | blue flower | E1 | 54.94 | 9.61 | -24.79 |
| 6 | bluish green | F1 | 70.48 | -32.26 | -0.37 |
| 7 | orange | A2 | 62.73 | 35.83 | 56.5 |
| 8 | purplish blue | B2 | 39.43 | 10.75 | -45.17 |
| 9 | moderate red | C2 | 50.57 | 48.64 | 16.67 |
| 10 | purple | D2 | 30.1 | 22.54 | -20.87 |
| 11 | yellow green | E2 | 71.77 | -24.13 | 58.19 |
| 12 | orange yellow | F2 | 71.51 | 18.24 | 67.37 |
| 13 | blue | A3 | 28.37 | 15.42 | -49.8 |
| 14 | green | B3 | 54.38 | -39.72 | 32.27 |
| 15 | red | C3 | 42.43 | 51.05 | 28.62 |
| 16 | yellow | D3 | 81.8 | 2.67 | 80.41 |
| 17 | magenta | E3 | 50.63 | 51.28 | -14.12 |
| 18 | cyan | F3 | 49.57 | -29.71 | -28.32 |
| 19 | white 9.5 (.05 D) | A4 | 95.19 | -1.03 | 2.93 |
| 20 | neutral 8 (.23 D) | B4 | 81.29 | -0.57 | 0.44 |
| 21 | neutral 6.5 (.44 D) | C4 | 66.89 | -0.75 | -0.06 |
| 22 | neutral 5 (.70 D) | D4 | 50.76 | -0.13 | 0.14 |
| 23 | neutral 3.5 (1.05 D) | E4 | 35.63 | -0.46 | -0.48 |
| 24 | black 2 (1.5 D) | F4 | 20.64 | 0.07 | -0.46 |

## ΔE2000 check pairs (for NE18's ΔE2000 implementation; added 2026-12-20 by the orchestrator)
**Source:** G. Sharma, W. Wu, E. N. Dalal, "The CIEDE2000 color-difference formula: implementation notes, supplementary
test data, and mathematical observations", Color Research and Application 30(1), 21–30, February 2005; the authors' data
file https://hajim.rochester.edu/ece/sites/gsharma/ciede2000/dataNprograms/ciede2000testdata.txt (fetched 2026-12-20,
HTTP 200, 34 rows). Columns: L*, a*, b* of colour 1; L*, a*, b* of colour 2; ΔE00 (kL = kC = kH = 1). Row numbers follow
the file order. Table generated from the downloaded file, not typed.

| # | L1 | a1 | b1 | L2 | a2 | b2 | ΔE00 |
|---|---|---|---|---|---|---|---|
| 1 | 50.0000 | 2.6772 | -79.7751 | 50.0000 | 0.0000 | -82.7485 | 2.0425 |
| 2 | 50.0000 | 3.1571 | -77.2803 | 50.0000 | 0.0000 | -82.7485 | 2.8615 |
| 3 | 50.0000 | 2.8361 | -74.0200 | 50.0000 | 0.0000 | -82.7485 | 3.4412 |
| 4 | 50.0000 | -1.3802 | -84.2814 | 50.0000 | 0.0000 | -82.7485 | 1.0000 |
| 5 | 50.0000 | -1.1848 | -84.8006 | 50.0000 | 0.0000 | -82.7485 | 1.0000 |
| 6 | 50.0000 | -0.9009 | -85.5211 | 50.0000 | 0.0000 | -82.7485 | 1.0000 |
| 7 | 50.0000 | 0.0000 | 0.0000 | 50.0000 | -1.0000 | 2.0000 | 2.3669 |
| 8 | 50.0000 | -1.0000 | 2.0000 | 50.0000 | 0.0000 | 0.0000 | 2.3669 |
| 9 | 50.0000 | 2.4900 | -0.0010 | 50.0000 | -2.4900 | 0.0009 | 7.1792 |
| 10 | 50.0000 | 2.4900 | -0.0010 | 50.0000 | -2.4900 | 0.0010 | 7.1792 |
| 11 | 50.0000 | 2.4900 | -0.0010 | 50.0000 | -2.4900 | 0.0011 | 7.2195 |
| 12 | 50.0000 | 2.4900 | -0.0010 | 50.0000 | -2.4900 | 0.0012 | 7.2195 |
| 13 | 50.0000 | -0.0010 | 2.4900 | 50.0000 | 0.0009 | -2.4900 | 4.8045 |
| 14 | 50.0000 | -0.0010 | 2.4900 | 50.0000 | 0.0010 | -2.4900 | 4.8045 |
| 15 | 50.0000 | -0.0010 | 2.4900 | 50.0000 | 0.0011 | -2.4900 | 4.7461 |
| 16 | 50.0000 | 2.5000 | 0.0000 | 50.0000 | 0.0000 | -2.5000 | 4.3065 |
| 17 | 50.0000 | 2.5000 | 0.0000 | 73.0000 | 25.0000 | -18.0000 | 27.1492 |
| 18 | 50.0000 | 2.5000 | 0.0000 | 61.0000 | -5.0000 | 29.0000 | 22.8977 |
| 19 | 50.0000 | 2.5000 | 0.0000 | 56.0000 | -27.0000 | -3.0000 | 31.9030 |
| 20 | 50.0000 | 2.5000 | 0.0000 | 58.0000 | 24.0000 | 15.0000 | 19.4535 |
| 21 | 50.0000 | 2.5000 | 0.0000 | 50.0000 | 3.1736 | 0.5854 | 1.0000 |
| 22 | 50.0000 | 2.5000 | 0.0000 | 50.0000 | 3.2972 | 0.0000 | 1.0000 |
| 23 | 50.0000 | 2.5000 | 0.0000 | 50.0000 | 1.8634 | 0.5757 | 1.0000 |
| 24 | 50.0000 | 2.5000 | 0.0000 | 50.0000 | 3.2592 | 0.3350 | 1.0000 |
| 25 | 60.2574 | -34.0099 | 36.2677 | 60.4626 | -34.1751 | 39.4387 | 1.2644 |
| 26 | 63.0109 | -31.0961 | -5.8663 | 62.8187 | -29.7946 | -4.0864 | 1.2630 |
| 27 | 61.2901 | 3.7196 | -5.3901 | 61.4292 | 2.2480 | -4.9620 | 1.8731 |
| 28 | 35.0831 | -44.1164 | 3.7933 | 35.0232 | -40.0716 | 1.5901 | 1.8645 |
| 29 | 22.7233 | 20.0904 | -46.6940 | 23.0331 | 14.9730 | -42.5619 | 2.0373 |
| 30 | 36.4612 | 47.8580 | 18.3852 | 36.2715 | 50.5065 | 21.2231 | 1.4146 |
| 31 | 90.8027 | -2.0831 | 1.4410 | 91.1528 | -1.6435 | 0.0447 | 1.4441 |
| 32 | 90.9257 | -0.5406 | -0.9208 | 88.6381 | -0.8985 | -0.7239 | 1.5381 |
| 33 | 6.7747 | -0.2908 | -2.4247 | 5.8714 | -0.0985 | -2.2286 | 0.6377 |
| 34 | 2.0776 | 0.0795 | -1.1350 | 0.9033 | -0.0636 | -0.5514 | 0.9082 |
