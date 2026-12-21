---
phase: NE18_chart_calibration
title: Calibrate from chart — patch centres from four corners, median sampling on the neutral linear develop, the constrained matrix fit, ΔE2000, and a baseline revision saved only on confirmation
difficulty: high
projection: done (r0 2026-12-21 AMENDMENTS_REQUIRED, no owner cards; L1–L16 folded in Amendments v2 by the orchestrator; no new round)
implementer: default
depends_on: [NE13_native_outputs, NE14_readiness_and_redevelop, NE16_perspective_core]
---
# NE18 — Chart calibration (book `10M` MC-ND16 §A; `10K` ND2, NS3, M-ND2)

**Tracker:** APPROVED (2026-12-21, opus; review r1 APPROVED_WITH_NOTES: perimeter = the 17 declared paths (`e1eb1935`); reviewer run on code tree `e1eb1935`: `psm-core --lib` 374/0 (`mc_nd16_` 7/7), suite `native::` 162/0 (`ne18_chart::` 5/5), `psm-integrations --lib` 202/0, `psm-desktop --lib` 196/0 (bindings regenerate byte-identical), clippy, fmt, typecheck, `cr30_read_guard` 15/15 green; implementer's full-suite stamp stands; all 12 rows have a boundary test that fails on a wrong outcome; reference table and the 34 ΔE2000 pairs equal the evidence value by value; H1–H8 hold; 3 backlog notes)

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

## Amendments v2 (projection r0, 2026-12-21; orchestrator; these win over the text above where they differ)
Source: `handoffs/reviewer/handoff_NE18_chart_calibration_projection_r0.md` (L1–L16, notes N1–N3; no owner cards).
Every proposed routing is accepted; the binding wording:

- **L1.** `chart_measure` and `chart_confirm` live on `DevelopService` (`crates/core/src/services/develop.rs`, added to
  Files); `services/looks.rs` leaves Files unless a helper lands there. `chart_confirm` calls
  `DevelopService::put_baseline` (which propagates `LayerChange::Baseline` and calls `readiness.announce_from`), then
  emits `AppEvent::LooksChanged`. `readiness_changed` is emitted only when a readiness pass flips.
- **L2.** A lane method is added to `ports/develop.rs`: `develop_now(photo_id, LanePurpose, DevelopRequest) ->
  Result<LinearFrame>`, served under the same serial lock and memory admission as `render_now`, implemented in
  `crates/integrations/src/develop/mod.rs` (added to Files), purpose `VisiblePreview`. The command awaits it as
  `look_match` does (the same accepted exception to MC-ND15 §6; record under Assumptions).
- **L3.** The neutral develop is `DevelopRequest { purpose: RenderPurpose::Preview, … }` (already 2560 on the long
  edge). Delete the "Purpose preview size is not enough" sentence and the third delegated choice.
- **L4.** The four corners are **the outer corners of the 24-patch area** (outer corners of patches 1, 6, 24 and 19),
  never the card's edges. `SyntheticScene::chart` is built the same way.
- **L5.** The sampling window is the cell's bilinear `(u, v) ∈ [0.3, 0.7]²`; a pixel counts when its centre is inside.
  Per channel the median is the lower middle for an even count; alpha is ignored. Both `LinearPixels` kinds are read
  (Unorm ÷ 65 535; Float decoded from IEEE half). A window with no pixels → `invalid_data`. C2(a) runs the same synthetic
  chart once as `Rgba16Unorm` and once as `Rgba16Float`, with the same exact outcome.
- **L6.** `Y = 0.2126 r + 0.7152 g + 0.0722 b` on linear sRGB; `scale = Y(ref₂₂) / Y(sample₂₂)`; `Y(sample₂₂) ≤ 0` →
  `invalid_data`.
- **L7.** D50 = (0.96422, 1, 0.82521), D65 = (0.95047, 1, 1.08883), the standard Bradford cone matrix, the IEC 61966-2-1
  sRGB matrix. `evaluate` is the exact inverse of `reference_linear_srgb`: corrected = `M · (scale · sample)` → XYZ D65 →
  Bradford → D50 → Lab, compared with `REFERENCE_LAB_D50`.
- **L8.** C3(a)'s outcome is replaced by: (i) Lab D50 (100, 0, 0) → linear sRGB (1, 1, 1) within 1e-4; (ii) each of the
  24 reference values converted to linear sRGB and back gives ΔE2000 ≤ 1e-6 against its row; (iii) luminance strictly
  decreases from patch 19 to patch 24; (iv) patch 22's r, g, b are within 1 % of each other.
- **L9.** C5(a)'s distortion is non-negative with rows summing to 1:
  `[[0.8,0.15,0.05],[0.1,0.8,0.1],[0.05,0.15,0.8]]`; every distorted patch value lies in 0…1. `SyntheticScene::chart`
  takes the patch-area corners, the distortion, a dark border fraction, and paints linear → 8-bit sRGB.
- **L10.** C5(a)'s fixture: the camera already has a baseline (a non-identity matrix); the photo follows a look with
  exposure ≠ 0 and a set `temperature`, plus a photo override. The recorded request (read from
  `FakeDevelopEngine::started()`) still shows exposure 0, `temperature`/`tint` absent, `baseline: None`, `matched: None`,
  every layer at the registry defaults, and `lens_correction: true`. The `camera_baselines` count stays 1 until confirm.
- **L11.** C4(b)'s input: `[[0.9,0.15,0.05],[0.1,0.8,0.1],[0.05,0.15,0.9]]` (row sums 1.1, 1.0, 1.1); outcome the fitted
  rows sum to 1 within 1e-9 and neutral in → neutral out on that same fit.
- **L12.** C7(a): input after C5(b) confirms C5(a)'s token, with the chart photo's camera as the newest photo with RAW
  facts; outcome `ReadinessService::get().nd2` reports exactly the `ChartResult`'s `mean` and `max`, and `passed` is
  true.
- **L13–L16 (delegated).** L13: an unknown `edition` or a camera key `UNKNOWN` → `invalid_data` at `chart_measure`, with
  no engine request and nothing stored. L14: the token is an opaque string; one pending result per process in
  `DevelopService` memory; a new measure replaces it; a successful confirm consumes it; an App rebuild may drop it.
  L15: `master_plan_native.md` §4.2/§4.3 updated by the orchestrator in this commit; `depends_on` gains NE14. L16:
  constrained least squares as the plan says (eliminate one column per row, `f64`).
- **N3.** Patch 18 (cyan) is outside sRGB; the real engine's half-float frame keeps negative values. Never clip samples.

## Review log
- 2026-12-21, implement r1 (claude-opus). **Built:** `mechanisms/chart.rs` (`REFERENCE_LAB_D50`
  generated from the evidence table; `CHART_EDITIONS = ["2014"]`; `reference_lab`, `reference_linear_srgb`,
  `patch_centres`, `chart_uv` (the inverse bilinear, also used by the fake's painter), `sample_patches`, `fit_matrix`,
  `evaluate`, `delta_e2000`, `luminance`) with `chart_cases.json` (the 34 pairs, generated from the evidence table);
  `ChartResult` (domain); `DevelopLane::develop_now` (port) and its `DevelopRuntime` implementation;
  `DevelopService::{chart_measure, chart_confirm}`; commands `chart_measure` / `chart_confirm` (`commands/looks.rs`,
  registered last); TS `chartMeasure` / `chartConfirm` (ACTION); `SyntheticScene::chart`; guide paragraph. Tests:
  `mc_nd16_c1a…c4b` (7, inline in `chart.rs`), `native::ne18_chart::ne18_c5a/c5c/c5b/c6a/c7a` (5). Synthetic chart
  figures (C5(a) fixture): mean ΔE2000 0.2249, max 0.4730 — the projection's simulated figures exactly.
  **Assumptions:** (1) `develop_now` takes the lane's serial lock (`serving`) and the same admission estimate and calls
  the engine's `develop` directly, between two lane steps: it does not queue behind waiting lane requests (the
  `LaneRequest` completion type carries `Finished`, not a linear frame); the purpose is logged only. (2) The command
  awaits the lane as `look_match` does (L2's accepted exception to MC-ND15 §6). (3) The sRGB matrix is derived in code
  from IEC 61966-2-1's primaries and the D65 white of L7 (the standard's four-decimal inverse misses L8(i)'s 1e-4 on
  blue by 1.7e-4); Lab uses the CIE 6/29 form both ways. (4) The exposure scale is a fitting normalisation only: the
  baseline stores the matrix (no LUT, identity tone curve), never the scale. (5) Corners are fractions of the photo's
  oriented source frame, validated with `validate_points` at `aspect` 1 against `raw_info`'s size; `sample_patches`
  takes the same fractions of the developed (preview-size) frame. (6) Token: `uuid` v4; an unknown token leaves the
  pending one in place; a failed `put_baseline` restores it. (7) L13's "nothing stored" for an `UNKNOWN` camera: no
  baseline and no engine develop; reading the RAW's facts still caches them on the photo's develop row (as every resolve
  does). **Deviations:** none from the Files list; the tracker actor is `claude-opus` (this session ran on Claude, not
  Codex). **Red baseline:** not captured before the production edits (tests and code were written together); every test
  was run green after.
- 2026-12-21, review r1 (opus, pipeline-reviewer). **APPROVED_WITH_NOTES.** **Verified correct:** perimeter = the 17
  declared paths of `e1eb1935` (tree clean, HEAD differs only in pipeline files). Checks on that code tree: `cargo test
  -p psm-core --lib` 374/0, `--test suite native::` 162/0 (NE18 5/5), `psm-integrations --lib` 202/0, `psm-desktop --lib`
  196/0 (`export_bindings` rewrites `bindings.ts` byte-identical), clippy `-D warnings`, fmt, typecheck, `cr30_read_guard`
  15/15. `REFERENCE_LAB_D50` equals the evidence section's 24 rows (72 values, compared by script) and `chart_cases.json`
  holds its 34 pairs with tolerance 1e-4. Per row: C1(a) exact grid + nearest-centre order; C1(b) turned pixels, only
  dark skin and white coloured, so a swapped axis or order lands on the wrong colour; C2(a) exact equality in both pixel
  kinds with 5 % salt; C3(a) L8 (i)–(iv); C3(b) every published pair; C4(a)/(b) L9/L11 inputs; C5(a) the L10 fixture
  (camera baseline, look with exposure and temperature, photo override all present in the photo's own recipe) yet the
  recorded request is all registry defaults, `baseline`/`matched` None, lens on, preview purpose, and no row written —
  mean ≤ 0.5 also proves sampling order and fit end to end; C5(c) no engine request; C5(b) unknown → nothing written,
  confirm → rev 2 with M·D ≈ I, re-use refused; C6(a) four photos, pinned and other camera untouched (`baseline` null);
  C7(a) `nd2` equals the result's figures. Constrained fit (third column eliminated) gives rows summing to 1 by
  construction; Bradford/sRGB/Lab inverse pair exact; `develop_now` under `serving` with the same admission, refuses the
  lane's own thread. H1–H8: RAW read only (H2); token consumed once (H4); commands thin, logic in `DevelopService` (H8);
  no device/app concept added to core (H7). Assumptions 1–8 sit inside L1–L16 and the delegated choices; none
  contradicts 10M/10K. **Notes** (backlog): small chart refused as `perspective_invalid` by the 5 % area floor (→ NE19
  wording); reported ΔE is the fit's, not re-sampled through the engine (projection N1 → NE19 try-out); L13 refusals
  untested (delegated). No probes; no file edited outside this log, the Tracker line, the backlog, the narrative and the
  handoff.
