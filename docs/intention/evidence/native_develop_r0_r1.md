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
