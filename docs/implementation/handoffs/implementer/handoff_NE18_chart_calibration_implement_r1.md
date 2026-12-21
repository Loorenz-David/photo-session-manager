---
plan: NE18_chart_calibration
role: implement
round: 1
state: DONE
date: 2026-12-21
actor: claude-opus (pipeline-implementer, Claude Opus 5.5)
---
# NE18 — Calibrate from chart: implement round 1

## What was built
- **Calibrate from chart, the arithmetic and the two actions.** Given a photo of a ColorChecker Classic and the four
  outer corners of its 24-patch area (placed patch 1 → 6 → 24 → 19 as seen), the app develops the photo neutrally
  (linear light, preview size, lens correction on, as-shot white balance, exposure 0, no baseline, no look, no layer),
  reads each patch's median colour, fits the camera's 3 × 3 colour matrix (exposure scaled on neutral 5, each row
  summing to 1 so greys stay grey), and reports the ΔE2000 per patch with mean and maximum. Nothing is saved until the
  person confirms; confirming writes a new camera-baseline revision (matrix, chart edition, mean, max), the photos that
  follow it re-resolve, and Settings hears `looks_changed` (and `readiness_changed` when M-ND2 flips).
- `crates/core/src/mechanisms/chart.rs`: `REFERENCE_LAB_D50` (generated from the evidence section, never typed),
  `CHART_EDITIONS = ["2014"]`, `reference_lab`, `reference_linear_srgb`, `patch_centres`, `chart_uv` (inverse
  bilinear), `sample_patches`, `fit_matrix`, `evaluate`, `delta_e2000`, `luminance`; `chart_cases.json` (the 34
  Sharma–Wu–Dalal pairs, generated from the evidence table).
- `domain/develop.rs` `ChartResult { token, camera_key, mean, max, per_patch }`.
- `ports/develop.rs` `DevelopLane::develop_now(photo_id, LanePurpose, DevelopRequest) -> Result<LinearFrame>`;
  implemented on `DevelopRuntime` (`crates/integrations/src/develop/mod.rs`).
- `services/develop.rs` `DevelopService::chart_measure(photo_id, corners, edition, lane)` and `chart_confirm(token)`
  (one pending measurement per process, held in the service).
- Tauri `chart_measure(photo_id, corners, edition) -> ChartResultDto` and `chart_confirm(token) -> BaselineDto`
  (`commands/looks.rs`, appended to `collect_commands!`); `bindings.ts` regenerated; TS `chartMeasure` / `chartConfirm`
  (+ types `ChartResult`, `ChartCorners`) in `services/looks.ts`, both in `readGuard.ts` ACTION.
- `crates/testkit/src/fake_develop.rs` `SyntheticScene::chart(width, height, corners, distortion, border)` and
  `ChartPaint`, `CHART_DARK`.
- Guide: `docs/guide/02_architecture.md` §Native development (NE1–NE18), paragraph "Camera baseline from a chart".

Synthetic chart through the C5(a) distortion, end to end on the fake engine: **mean ΔE2000 0.2249, max 0.4730**
(the projection's simulated figures, to four places).

## Tests → criterion rows
| Row | Test | Shape of the assertion |
|---|---|---|
| NE18·C1(a) | `psm_core` `mechanisms::chart::tests::mc_nd16_c1a_axis_aligned_corners_give_the_4_by_6_grid` | every centre at its grid position (1e-9); nearest centres to the four corners are 1, 6, 24, 19 — as the row |
| NE18·C1(b) | `mc_nd16_c1b_turned_charts_keep_patch_1_on_dark_skin_and_19_on_white` | chart painted upright then its pixels turned 90/180/270°; corners in the turned chart's 1→6→24→19 order; the pixel under centre 1 is dark skin's colour and under centre 19 white's — as the row |
| NE18·C2(a) | `mc_nd16_c2a_median_of_the_central_window_ignores_border_and_salt` | 10 % dark border, 5 % salt; every sample equals the patch's value exactly, once as `Rgba16Unorm`, once as `Rgba16Float` (L5) |
| NE18·C3(a) | `mc_nd16_c3a_reference_whites_round_trip_and_neutrals` | L8 (i)–(iv) exactly: white → (1,1,1) ≤ 1e-4; round trip ΔE ≤ 1e-6 on all 24; luminance strictly decreasing 19→24; patch 22 within 1 % |
| NE18·C3(b) | `mc_nd16_c3b_delta_e2000_matches_every_published_pair` | all 34 pairs of `chart_cases.json` within 1e-4 |
| NE18·C4(a) | `mc_nd16_c4a_known_distortion_and_exposure_are_recovered` | L9's non-negative mix × 0.8: mean ≤ 0.5, scale within 1 % of 1/0.8 |
| NE18·C4(b) | `mc_nd16_c4b_fitted_rows_sum_to_one_and_keep_neutrals_neutral` | L11's input (rows 1.1, 1.0, 1.1): fitted rows sum to 1 within 1e-9; neutral in → neutral out (1e-9) |
| NE18·C5(a) | `psm-testkit` `native::ne18_chart::ne18_c5a_measure_develops_neutral_linear_and_stores_nothing` | L10's fixture (camera has a baseline; photo on a look with exposure 31 and temperature 6500 plus a photo override — asserted present in the photo's own recipe). Exactly one new `started()` request: purpose preview, exposure 0, temperature/tint null, every layer equal to the registry defaults, `baseline: None`, `matched: None`, lens correction on; mean ≤ 0.5; `camera_baselines` count stays 1 |
| NE18·C5(c) | `ne18_c5c_crossing_corners_are_refused_before_any_develop` | `Error::PerspectiveInvalid` / `perspective_invalid`; no new `started()` request; count stays 1 |
| NE18·C5(b) | `ne18_c5b_confirm_writes_one_revision_and_refuses_unknown_or_used_tokens` | unknown token → `invalid_data`, count 1; confirm → count 2, stored row = returned row, rev 2, edition `2014`, mean/max equal the result's, matrix rows sum to 1 and `M·D ≈ I` (≤ 0.03); re-used token → `invalid_data`, count stays 2 |
| NE18·C6(a) | `ne18_c6a_confirmed_baseline_reaches_following_and_look_pinned_of_that_camera_only` | following and look_pinned: hash changes, `baseline_rev` = new rev, recipe's matrix = saved; pinned: hash and JSON unchanged; other camera: hash unchanged, `baseline` null |
| NE18·C7(a) | `ne18_c7a_confirmed_chart_passes_readiness_with_its_own_figures` | L12: `nd2.camera_key` = the chart's camera, mean and max exactly the result's, `passed` true |

Every test in the two new test places maps to a row; no orphan test. **Red baseline:** not captured — tests and
production code were written together; I am saying so rather than reconstructing one.

## Assumptions
1. **`develop_now`** takes the lane's serial lock (`serving`) and the same memory admission as a render, then calls the
   engine's `develop` alone, between two lane steps. It does not queue behind waiting lane requests (a `LaneRequest`'s
   completion carries `Finished`, not a linear frame); the purpose (`VisiblePreview`) is logged only.
2. The `chart_measure` command **awaits the lane** as `look_match` does (L2's accepted exception to MC-ND15 §6).
3. **sRGB matrix:** derived in code from the IEC 61966-2-1 primaries and L7's D65 white. The standard's printed
   four-decimal inverse misses L8(i)'s 1e-4 on blue by 1.7e-4; the derived matrix maps the white within 1e-12. Lab uses
   the CIE 6/29 form in both directions (exact inverses).
4. The **exposure scale** is a fitting normalisation only: the baseline stores the matrix (no LUT, identity tone curve),
   not the scale (exposure stays the person's control).
5. **Corners** are fractions of the photo's oriented source frame, checked with `validate_points` at `aspect` 1 against
   the RAW's size; `sample_patches` reads the same fractions of the developed (preview-size) frame.
6. **Token** (L14): `uuid` v4; an unknown token leaves the pending measurement in place; a failed `put_baseline` puts it
   back; a new measure replaces it; the App rebuild drops it (it lives in the build's `DevelopService`).
7. **L13 "nothing stored"** for an `UNKNOWN` camera or an unknown edition: no baseline and no develop. Reading the RAW's
   facts for the camera key still caches them on the photo's develop row (as every resolve does). The edition is
   checked first, before anything is read.
8. `chart_confirm` answers the saved baseline (`BaselineDto`), the same DTO `baselines_list` uses.

## Deviations
- None from the plan's Files list (as amended: `services/develop.rs` and `integrations/src/develop/mod.rs` in,
  `services/looks.rs` untouched). `crates/core/src/mechanisms/chart.rs` also exports `chart_uv`, `luminance`,
  `reference_lab`, `CHART_EDITIONS`, `DEFAULT_CHART_EDITION`, `D50`, `D65` (helpers; no unit tests of their own).
- The tracker actor reads `claude-opus`, not `codex`: this session ran on Claude Opus 5.5.

## Files changed (write perimeter; all in checkpoint `e1eb1935`)
`apps/desktop/src-tauri/src/commands/looks.rs`, `apps/desktop/src-tauri/src/lib.rs`,
`apps/desktop/src/lib/query/readGuard.ts`, `apps/desktop/src/services/bindings.ts` (regenerated),
`apps/desktop/src/services/looks.ts`, `crates/core/src/domain/develop.rs`, `crates/core/src/mechanisms/mod.rs`,
`crates/core/src/mechanisms/chart.rs` (new), `crates/core/src/mechanisms/chart_cases.json` (new),
`crates/core/src/ports/develop.rs`, `crates/core/src/services/develop.rs`, `crates/integrations/src/develop/mod.rs`,
`crates/testkit/src/fake_develop.rs`, `crates/testkit/tests/suite/native/mod.rs`,
`crates/testkit/tests/suite/native/ne18_chart.rs` (new), `docs/guide/02_architecture.md`,
`docs/implementation/plans/NE18_chart_calibration.md` (Tracker line, Review log).
This handoff file is left for the runner to commit. No archgraph in this project; no tool-recorded state.

**Applied and reverted (not part of the perimeter):** two scratch checks, each restored byte-for-byte from a copy
before the commit: a temporary `scratch_uv_round_trip` test appended to `chart.rs` (inverse bilinear on a
non-parallelogram: worst error 3.3e-16) and an `eprintln!` of the C5(a) figures in `ne18_chart.rs`. No mutation
probes (flow §4: none).

## Checkpoint SHA
`e1eb1935` — `CHECKPOINT (not approved): NE18_chart_calibration implement r1` (tree clean after it).

## Stamp
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ok |
| `cargo test --workspace --no-fail-fast` (tree = `e1eb1935` minus the one clippy edit below) | 5 183 passed, 36 failed. The tool moved this run to the background after 10 minutes, so it ran detached from the terminal: all 36 are tests that start a child process (`p48`, `p50`, `p51b`, `p54`, `p55`, `p57`, `p60`, `p63` camera modules and `ucn_settings_log`, "Bad file descriptor" / "the first spawn did not happen"), master plan §7.7's documented detached-run failure |
| `cargo test -p psm-testkit --test suite -- p48_camera_ownership:: p50_camera_settings_and_support:: p51b_fingerprint_exact_confirm:: p54_camera_cable_and_take_back:: p55_camera_setup_polish:: p57_camera_auto_take_back_and_run2_fixes:: p60_take_back_and_self_healing:: p63_final_check_fixes:: ucn_settings_log::` (foreground) | 90 passed, 0 failed → suite **5 219 passed, 0 failed** |
| `cargo clippy --workspace --all-targets -- -D warnings` | first run: 1 `needless_range_loop` in `ne18_chart.rs` (fixed); second run exit 0 |
| `cargo test -p psm-testkit --test suite -- native::ne18_chart::` (after the clippy edit) | 5 passed |
| `cargo test -p psm-core --lib chart` | 7 passed (`mc_nd16_*`) |
| `cargo fmt --all -- --check` | exit 0 |
| `cd apps/desktop && npm run typecheck` | exit 0 |
| `cd apps/desktop && npm test` | 2 532 passed, 1 failed: `p33_split_grid.test.tsx` C4(d), the known full-suite flake (backlog "P35 → P33", "P37 → P33"); the file re-run alone twice: 7/7 passed each time |
| `npx vitest run src/lib/query/__tests__/cr30_read_guard.test.ts` | 15 passed (unchanged test) |

Pre-existing failures: none beyond the two environment effects named above.

## Manual try-out
1. `cargo test -p psm-core chart` — the seven `mc_nd16_…` lines read `ok`.
2. `cargo test -p psm-testkit --test suite -- native::ne18_chart::` — five lines `ok`.
(The card and its dialog arrive with NE19; there is nothing to click yet.)

## Notes for the orchestrator (not blocking)
- The full suite now takes over 10 minutes on this Mac, so the agent tool moves it to the background, which detaches
  it from the terminal and fails the 36 child-process tests every time. A runner-side note (or a `--test-threads`/
  terminal-attached invocation for the gate) would keep future stamps clean.
- N1 of the projection still stands for NE19: the reported ΔE comes from our samples × the matrix; a class-C check that
  re-samples the chart photo developed **with** the new baseline would prove the engine applies the matrix in the same
  space.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
