---
phase: NE19_chart_card
title: The Camera baseline card — Calibrate from chart with the four corners placed on the chart shot, the ΔE result, and Save as this camera's baseline
difficulty: normal
projection: no
implementer: opus
depends_on: [NE17_perspective_compose, NE18_chart_calibration]
---
# NE19 — The chart card (book `10K` §What the photographer gets 5, §Design 4; `10M` MC-ND16 §A.1, §A.5)

**Tracker:** APPROVED (2026-12-21, opus: review r1 APPROVED_WITH_NOTES; perimeter = the 21 declared paths (`568e2edf`); UI 16/16 (ne19 + ne11), typecheck, `native::` 162, psm-core lib 374, clippy, fmt green; all 9 rows have a boundary test that fails on a wrong outcome; H1–H8 hold; no assumption contradicts the book; 2 backlog notes)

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

### 2026-12-21 — implement r1 (opus)
- **Built.** `BaselineCard`: one row per camera ("Calibrated <date> · ΔE mean … · max …" or "Not calibrated"), one
  **Calibrate from chart…** button for the card, and the note "The camera's colour is set here, never inside a look."
  `ChartDialog`, three steps: (1) the open session's photos, native ones selectable, Capture One ones disabled with
  "Develop it natively first" (from each photo's `develop_get` source); (2) the photo's preview with NE17's
  `FourPointHandles`, the instruction text, and an overlay of the 24 sampling squares (4 × 6 grid, central 40 % of each
  cell, bilinear in the corners, so they follow the handles); arrow keys nudge the focused handle; (3) **Measure** →
  `chartMeasure(photoId, corners, '2014')`, the result (ΔE mean/max, "Within the target (mean ≤ 2.0, max ≤ 4.0)" /
  "Above the target", Save enabled in both), 24 patches in chart order as reference | measured swatches with ΔE to one
  decimal (`ChartPatches`); **Save as this camera's baseline** → `chartConfirm(token)`, the card's row updates, toast
  "Baseline saved. Unpublished photos of this camera follow it."; **Place again** back to step 2. `perspective_invalid`
  → "Those four points do not form a usable rectangle" (plus a hint to fill more of the frame), step 2 again.
- **Deviations (outside the Files list; additive).** The plan needs data the NE18 boundary did not deliver: (a) the
  baseline's date — `CameraBaseline.created_at: Option<i64>` (`#[serde(default)]`, read from the existing column; not in
  `ResolvedBaseline`, so no recipe hash moves), `BaselineDto.created_at`; (b) the swatches' colours —
  `ChartResult.{reference, measured}` (linear sRGB per patch; `mechanisms/chart.rs` `corrected`, the same
  `M · (scale · sample)` `evaluate` scores), `ChartResultDto` the same; bindings regenerated. Construction sites of
  `CameraBaseline` in five suite files and `readiness.rs`'s test helper gained `created_at: None` (compiler-required).
  `ne11_looks_list.test.tsx`'s card assertion changed with the card's line (the revision is no longer shown). The
  bridge's `looks_changed` does not re-read `qk.baselines()`; the dialog writes the confirmed baseline into that answer
  instead (no bridge edit). Guide: `02_architecture.md`'s chart paragraph as well as `01_product.md`.
- **Assumptions.** One button per card (the camera comes from the chart photo); the edition select is hidden (one
  edition); swatches are the result's linear sRGB encoded to sRGB, clamped; "a camera without a baseline" is a
  `baselines_list` row without ΔE (the read lists only cameras with a revision; with none the card keeps its "No camera
  baseline yet…" line and the button); the date uses the Mac's medium date style.
- **Stamp.** `npm run build` ok · `cargo test --workspace --no-fail-fast` 5 183 passed, 36 failed — all "Bad file
  descriptor"/child-process tests (§7.7: the tool moved the run to the background); those 9 modules re-run in the
  foreground: 90 passed, 0 failed · clippy `-D warnings` ok · fmt ok · typecheck ok · `npm test` 371 files, 2 544 tests
  passed.

### 2026-12-21 — review r1 (opus): APPROVED_WITH_NOTES
- **Gate.** Tracker IMPLEMENTED; checkpoint `568e2edf` in `git log`; its 21 paths equal the handoff's declared perimeter
  (the plan's UI files plus the declared additive backend deviations, compiler-required literals, the NE11 test line,
  two guide files, this plan).
- **Checks (reviewer run, tree `568e2edf` + prompt/handoff commits).** vitest `ne19_baseline_card`, `ne19_chart_dialog`,
  `ne11_looks_list`: 16/16 · `npm run typecheck` ok · `cargo test -p psm-testkit --test suite native::` 162 passed ·
  `cargo test -p psm-core --lib` 374 passed · clippy `-D warnings` ok · fmt ok. Implementer's full-suite stamp stands
  (36 known child-process failures re-run green in the foreground; none in modules this diff touches).
- **Verified correct.** C1(a) `baselineLine` gives "Calibrated <date> · ΔE mean … · max …" from the new
  `created_at` (ms, written by `put_baseline` from `clock.now_ms()`, read by `baseline_read`), "Not calibrated" without
  ΔE; one button per card matches the design board (`10K_looks.dc.html` l.48). C2(a) selectability from
  `develop_get`'s `source`. C2(b) `patchSquares` = bilinear in corners (patch 1, 6, 24, 19 as `a,b,c,d`, the same
  convention as `mechanisms/chart.rs::patch_centres`), window 0.3…0.7 of each cell; the test recomputes from the book,
  before and after drags. C2(c) the preview is the unwarped source frame (perspective is applied to outputs only,
  `domain/develop.rs` NE16), so box fractions = source fractions; placed order kept (quarter-turned chart). C3(a)
  within = mean ≤ 2.0 **and** max ≤ 4.0; Save enabled in both; max-only breach tested. C3(b) 24 pairs in chart order,
  ΔE `toFixed(1)`, swatches sRGB-encoded linear values; `corrected` = `M·(scale·sample)`, the value `evaluate` scores.
  C4(a) one `chartConfirm(token)`, close, toast text verbatim, card row updated through `qk.baselines()`. C4(b) Place
  again + Cancel → no confirm. C5(a) `ServiceError.code === 'perspective_invalid'` → the exact text, step 2 shown.
  Recipe untouched: `resolve` builds `ResolvedBaseline` from matrix/LUT/tone curve only. No new `services/*.ts` export
  (read guard unchanged). H1–H8 hold; H7 grep clean.
- **Notes (backlog).** (1) The bridge's `looks_changed` does not refresh `qk.baselines()`; only the dialog writes it.
  (2) Cancel while **Measuring…** then reopening lets the late answer land on the new dialog's step.
