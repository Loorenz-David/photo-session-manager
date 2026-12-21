---
phase: NE19_chart_card
title: The Camera baseline card — Calibrate from chart with the four corners placed on the chart shot, the ΔE result, and Save as this camera's baseline
difficulty: normal
projection: no
implementer: opus
depends_on: [NE17_perspective_compose, NE18_chart_calibration]
---
# NE19 — The chart card (book `10K` §What the photographer gets 5, §Design 4; `10M` MC-ND16 §A.1, §A.5)

**Tracker:** NOT_STARTED

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker lines of
`plans/NE17_perspective_compose.md` and `plans/NE18_chart_calibration.md` read APPROVED.)

## Goal
Settings › Looks' Camera baseline card becomes active: "Calibrate from chart…" opens a dialog where the owner picks the
chart shot, places four corners, sees mean and maximum ΔE and the 24 patches, and saves the baseline.
**Not here:** anything about the fit (NE18); a tone-curve or LUT control.

## Read first
`docs/process/flow.md` §4, §6 · `master_plan_native.md` §3, §4.8, §6 · book `10M` MC-ND16 §A.1, §A.5 · book `10K`
§Design 4, NS3 · `docs/intention/evidence/design/10K_looks.dc.html` (the Camera baseline card) ·
`apps/desktop/src/features/settings/looks/{BaselineCard.tsx, LooksPage.tsx}` (NE11),
`apps/desktop/src/features/compose/FourPointHandles.tsx` (NE17), `apps/desktop/src/components/settings-kit/`.

## Files expected to change
`apps/desktop/src/features/settings/looks/{BaselineCard.tsx, ChartDialog.tsx (new), ChartPatches.tsx (new)}`, tests
`apps/desktop/src/features/settings/__tests__/{ne19_baseline_card.test.tsx, ne19_chart_dialog.test.tsx}` (new),
`docs/guide/01_product.md`.

## Core mechanisms (the only functions that may have unit tests)
None.

## Tasks (in order)
1. `BaselineCard`: per camera a row (name, "Calibrated <date> · ΔE mean … · max …" or "Not calibrated") and the button
   **Calibrate from chart…**; the card's note "The camera's colour is set here, never inside a look."
2. `ChartDialog`, three steps: (1) choose the chart shot (the native photos of the open session; a Capture One photo is
   listed disabled with "Develop it natively first"); (2) place the corners with `FourPointHandles` on the photo's
   preview, with the instruction "Put the four corners on the chart's outer corners. Start at the brown patch (dark
   skin), then go clockwise." and an overlay of the 24 sampling squares that follows the handles; (3) **Measure** →
   `chartMeasure`; the result shows mean and max ΔE, a pass or fail line against 2.0 / 4.0, and the 24 patches each as
   reference | measured with its ΔE; **Save as this camera's baseline** → `chartConfirm(token)`; **Place again**
   returns to step 2.
3. After saving: the card's row updates (the `looks_changed` invalidation), and a toast "Baseline saved. Unpublished
   photos of this camera follow it."
4. Guide: the product page's line on the camera baseline.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| NE19·C1(a) | `BaselineCard` (DOM) | one camera without a baseline; one with (mean 1.4, max 3.2) | "Not calibrated" and the button; "ΔE mean 1.4 · max 3.2" with its date and the button | 10K §Design 4, NS3 |
| NE19·C2(a) | `ChartDialog` step 1 | a session with two native photos and one Capture One photo | the two are selectable; the third is disabled with "Develop it natively first" | MC-ND16 §A.2 |
| NE19·C2(b) | step 2 | the handles moved | the overlay shows 24 squares in a 4 × 6 grid inside the handles, each at the central 40 % of its cell, following the handles | MC-ND16 §A.1–§A.2 |
| NE19·C2(c) | step 3 | Measure | one `chartMeasure(photoId, corners, '2014')` with the corners as fractions of the source frame in the placed order | MC-ND16 §A.1 |
| NE19·C3(a) | result | a result with mean 1.4, max 3.2; one with mean 2.6, max 5.0 | "Within the target (mean ≤ 2.0, max ≤ 4.0)"; "Above the target" — Save is enabled in both (the person decides) | MC-ND16 §A.5, M-ND2 |
| NE19·C3(b) | same | 24 per-patch values | 24 swatch pairs in chart order, each with its ΔE to one decimal | MC-ND16 §A.5 |
| NE19·C4(a) | same | Save as this camera's baseline | one `chartConfirm(token)`; the dialog closes; the toast text of task 3 | MC-ND16 §A.5 |
| NE19·C4(b) | same | the dialog closed or Place again chosen without saving | no `chartConfirm` call | MC-ND16 §A.5 |
| NE19·C5(a) | `ChartDialog` | `chartMeasure` rejects with `perspective_invalid` | the message "Those four points do not form a usable rectangle"; step 2 is shown again | MC-ND13 §2 (the shared control) |

## Delegated choices (decide the smallest option; record under Assumptions)
- Swatch rendering (sRGB from the result's values).
- Whether the edition select is shown when the evidence lists only one edition (hidden then).

## Manual try-out (owner; about 6 minutes; needs a ColorChecker Classic shot — the real one on the chart day)
1. In a native session shoot the chart under the studio light, filling about a third of the frame, without glare.
2. Settings › Looks › Camera baseline → **Calibrate from chart…**. Choose the chart photo.
3. Drag the four handles to the chart's outer corners, starting at the brown patch and going clockwise. The 24 small
   squares should sit inside the patches.
4. **Measure**. Read "ΔE mean" and "max". The target is mean ≤ 2.0 and max ≤ 4.0.
5. **Save as this camera's baseline**. Unpublished photos of this camera re-develop with it; published ones stay.
6. Settings › Capture One › readiness: "Colour from the chart" now shows the figures.

## Guide files
`docs/guide/01_product.md` (the camera baseline, once per camera).

## Notes
- This try-out is M-ND2's measurement; it can only be done for real on the chart day (master plan §9). Any chart photo
  proves the flow before that.

## Orchestrator notes from NE18's projection (2026-12-21)
- The card's instruction text asks for the **outer corners of the 24-patch area** (patches 1, 6, 24, 19), never the
  card's edges (NE18 Amendments v2 L4).
- A chart shot small in a wide frame can be refused by `validate_points` (area under 5 % of the frame): the narrative
  and instruction text say to fill a good part of the frame with the chart (NE18 projection N2).
- Try-out step to add (NE18 projection N1): after confirming, develop the chart photo **with** the new baseline,
  measure it again, and compare with the confirmed mean; a large gap means the baseline is applied in a different
  colour space than it was measured in (class-C `develop_check` may do this instead).

## Review log
