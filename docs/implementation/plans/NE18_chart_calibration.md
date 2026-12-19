---
phase: NE18_chart_calibration
title: Calibrate from chart — patch centres from four corners, median sampling on the neutral linear develop, the constrained matrix fit, ΔE2000, and a baseline revision saved only on confirmation
difficulty: high
projection: yes
implementer: default
depends_on: [NE13_native_outputs, NE16_perspective_core]
---
# NE18 — Chart calibration (book `10M` MC-ND16 §A; `10K` ND2, NS3, M-ND2)

**Tracker:** NOT_STARTED

(This line is the phase's tracker row. Sessions change only this line of this file. Gates: the Tracker lines of
`plans/NE13_native_outputs.md` and `plans/NE16_perspective_core.md` read APPROVED; **and**
`docs/intention/evidence/native_develop_r0_r1.md` has the section "ColorChecker reference" with 24 rows and the table
"ΔE2000 check pairs", each with a named source and a date (master plan §7.6). Without them: stop, `STATE: BLOCKED`.)

## Goal
The camera baseline from one chart shot: the arithmetic of MC-ND16 §A in core, a measure step that returns the result
without saving, and a confirm step that writes a new baseline revision.
**Not here:** the card and dialog (NE19); the optional 3D LUT (not in the first build); the tone curve (identity until
the person sets one: no control in this track).

## Read first
`docs/process/flow.md` §4, §4A, §6 · `master_plan_native.md` §3, §4.3, §4.8, **§7.6** · book `10M` **MC-ND16 §A**,
MC-ND8 §7–§8, MC-ND9 §3 · book `10K` ND2, NS3 · **`docs/intention/evidence/native_develop_r0_r1.md` §ColorChecker
reference** (the only source of the 24 values and of the ΔE2000 check pairs) · `crates/core/src/mechanisms/perspective.rs`
(`validate_points`, NE16) ·
`crates/core/src/services/looks.rs` (`put_baseline`), `crates/core/src/ports/develop.rs`.

## Files expected to change
`crates/core/src/mechanisms/chart.rs` (new), `crates/core/src/mechanisms/chart_cases.json` (new: the ΔE2000 check
pairs, copied from the evidence), `crates/core/src/mechanisms/mod.rs`, `crates/core/src/services/looks.rs` (`chart_measure`, `chart_confirm`),
`crates/core/src/domain/develop.rs` (`ChartResult`), `crates/core/src/ports/develop.rs` (a develop request for the
neutral linear frame), `apps/desktop/src-tauri/src/commands/looks.rs` (`chart_measure`, `chart_confirm`),
`apps/desktop/src-tauri/src/lib.rs`, `apps/desktop/src/services/{bindings.ts, looks.ts}`,
`apps/desktop/src/lib/query/readGuard.ts`, `crates/testkit/src/fake_develop.rs` (`SyntheticScene::chart`),
`crates/testkit/tests/suite/native/{mod.rs, ne18_chart.rs}`, `docs/guide/02_architecture.md`.

## Core mechanisms (the only functions that may have unit tests)
In `mechanisms/chart.rs`: `patch_centres(corners) -> [Point; 24]`, `sample_patches(frame, corners) -> [[f64; 3]; 24]`,
`reference_linear_srgb(edition) -> [[f64; 3]; 24]` (Lab D50 → Bradford → D65 → linear sRGB), `fit_matrix(samples,
reference) -> (scale, [[f64; 3]; 3])`, `delta_e2000(lab1, lab2)`, `evaluate(samples, scale, matrix, reference) ->
(per_patch, mean, max)`.

## Tasks (in order)
1. `REFERENCE_LAB_D50`: the 24 rows copied from the evidence section, with a comment naming it; `chart_edition` values
   `"2014"` (default) and any other edition the evidence lists (none → only `"2014"`).
2. `patch_centres`: bilinear interpolation of the four corners over the 4 × 6 grid, with patch 1 at the first corner and
   patch 19 at the fourth (the order the person places: top-left, top-right, bottom-right, bottom-left as seen).
3. `sample_patches`: per-channel median of each patch's central 40 % × 40 %.
4. `fit_matrix` (§A.4): exposure scale from patch 22; least squares over the 24 patches with each row constrained to sum
   to 1.
5. `delta_e2000` (checked on `chart_cases.json`) and `evaluate`.
6. `chart_measure(photo_id, corners, edition)`: the corners must pass NE16's `validate_points` (else
   `perspective_invalid`); then the engine's develop in linear light with lens correction on, as-shot
   white balance, exposure 0, no baseline, no look (purpose preview size is not enough: the frame is developed at a
   long edge of 2560 and sampled there) → the mechanisms → `ChartResult { token, camera_key, mean, max, per_patch }`,
   held in memory under the token. `chart_confirm(token)` → `put_baseline` (a new revision for that camera key with the
   matrix, `chart_edition`, mean and max) → `looks_changed`, `readiness_changed`; photos re-resolve by MC-ND9 §3.
7. Guide.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| NE18·C1(a) | `patch_centres` (unit) | corners of an axis-aligned chart | 24 centres on the 4 × 6 grid; centre 1 nearest the first corner, 6 nearest the second, 24 nearest the third, 19 nearest the fourth | MC-ND16 §A.1 |
| NE18·C1(b) | same | the same chart rotated by 90°, 180° and 270° with its corners placed in the "as seen" order of the chart's own patch 1 → 6 → 24 → 19 | in each rotation centre 1 lies on the dark-skin patch and centre 19 on the white patch (the synthetic chart's colours prove it) | MC-ND16 §A.1, M-ND16 |
| NE18·C2(a) | `sample_patches` (unit) | a synthetic chart whose patches have a 10 % dark border and 5 % of salt noise inside | each sample equals the patch's true value exactly (median of the central 40 %) | MC-ND16 §A.2 |
| NE18·C3(a) | `reference_linear_srgb` (unit) | the six neutral patches (19…24) | each has r, g, b within 2 % of each other; patch 19 is the brightest and 24 the darkest | MC-ND16 §A.3 |
| NE18·C3(b) | `delta_e2000` (unit, `chart_cases.json`) | every check pair of the evidence table | each within 1e-4 of the value the table gives | MC-ND16 §A.5 |
| NE18·C4(a) | `fit_matrix` + `evaluate` (unit) | the reference values passed through a known 3 × 3 distortion whose rows sum to 1, and an exposure factor 0.8 | mean ΔE2000 ≤ 0.5 after the fit; the scale within 1 % of 1 / 0.8 | MC-ND16 §A.4, M-ND16 |
| NE18·C4(b) | same | any input | each row of the fitted matrix sums to 1 (≤ 1e-9); applying scale and matrix to a neutral input gives a neutral output | MC-ND16 §A.4 |
| NE18·C5(a) | `chart_measure` on `TestApp` (the fake engine, `SyntheticScene::chart`) | a chart scene distorted by a known matrix, its corners | the fake engine's recorded request has exposure 0, as-shot white balance, lens correction on, `baseline: null` and no look; the result's mean ≤ 0.5; **no** `camera_baselines` row is written | MC-ND16 §A.2, §A.5 |
| NE18·C5(c) | `chart_measure` | corners that cross (a self-crossing set) | `perspective_invalid`; no engine request | MC-ND13 §2, MC-ND16 §A.1 |
| NE18·C5(b) | `chart_confirm` | the token of C5(a) | one new baseline revision for the photo's camera key holding the matrix, edition, mean and max; an unknown or re-used token → `invalid_data`, nothing written | MC-ND16 §A.5, MC-ND8 §1 |
| NE18·C6(a) | after `chart_confirm`, each photo's `resolved_hash` | photos of that camera: `following`, `look_pinned`, `pinned`; a `following` photo of another camera | the first two re-resolve with the new baseline; the pinned one and the other camera's photo are unchanged (the other camera still resolves `baseline: null`) | MC-ND9 §3, MC-ND16 invariant, M-ND16 |
| NE18·C7(a) | `ReadinessService::get` after C5(b) | a baseline with mean 1.4, max 3.2 | M-ND2 passed, with those figures | M-ND2, PC-9 |

## Delegated choices (decide the smallest option; record under Assumptions)
- The constrained least-squares method (eliminate one column per row; `f64`; no new dependency needed).
- How long an unconfirmed token lives (until the app quits or the next measure).
- The size the neutral frame is developed at (2560 on the long edge gives hundreds of pixels per patch).

## Manual try-out (owner; about 2 minutes; the card comes with NE19)
1. `cargo test -p psm-core chart` and `cargo test -p psm-testkit --test suite -- native::ne18_chart::` — every line `ok`.

## Guide files
`docs/guide/02_architecture.md` (§Native development: the camera baseline from a chart; where the reference table lives).

## Notes
- **Rule 17:** the reference numbers are the chart maker's, never typed from memory. The projection compares
  `REFERENCE_LAB_D50` with the evidence section value by value and checks the source named there.
- M-ND2's real figure (mean ≤ 2.0, max ≤ 4.0 under the studio light) is measured on the chart day through NE19; here
  the arithmetic is proven on a synthetic chart.
- C3(a) asserts a property of the table (neutrals are neutral), not its literals (rule 13).

## Review log
