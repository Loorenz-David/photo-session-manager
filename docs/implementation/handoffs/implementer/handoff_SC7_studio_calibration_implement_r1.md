---
plan: SC7_studio_calibration
role: implement
round: 1
state: DONE
date: 2026-12-21
actor: claude (pipeline-implementer, Opus 5.5)
---
# SC7 — Studio calibration: implement r1

## What was built
- **Calibrate roller.** A roller kind is now measured from a shot of the roller alone: the app reads the colour band
  that finds it (a band around its hue, with the least saturation), its outline and its height in pixels, and saves them
  as a new revision of the kind. The height in millimetres the person typed is kept. A photo where nothing stands out
  from the floor, or where the roller is cut by the frame, is refused with "Shoot the roller alone, fully in the frame".
  The calibrated kind finds both rollers of SC3's table scene.
- **Calibrate contact shadow.** From three or more photos of pieces standing without rollers, the app fits how dark and
  how wide the shadow is where a foot touches the floor, and saves it as a new calibration revision of the set. From then
  on, cleaned photos get that shadow under each foot (density 0.3 darkens the floor at the foot by 0.7). Fewer than three
  photos: "Choose at least three photos of pieces without rollers".
- **Reference white from the wide plate.** The white the background is evened to is measured on the set's wide plate
  (inside the set's outline) and saved as a set revision. Without a wide plate: "Take the wide plate first, or set the
  white by hand" (typing it still works).
- **Each change is a new revision**, so photos still following the studio are cleaned again (job cause `calibration`,
  which SC6 reserved); published (pinned) photos keep their decisions, decision file and output.
- **Trace lines** (`psm::studio`): `calibration.roller`, `calibration.shadow`, `calibration.white` (also `plate=typed`
  for a typed white) and `calibration.refused`, as the orchestrator note asks.
- Code: `infra/imaging/studio/calibrate.rs` (`measure_roller`, `fit_contact_shadow`, `measure_white`, `white_spread`);
  `StudioService::{roller_kind_calibrate, contact_shadow_calibrate, reference_white_measure}` over the new port
  `CalibrationSource` (in `services/studio.rs`), implemented by `integrations/studio::AppCalibration`; table
  `studio_calibration(set_id, rev, contact_shadow)`; `StudioStore::{studio_calibration_add, studio_calibration}`;
  domain `RollerMeasure`, `StudioCalibration`, `ShadowFit`, `ContactShadow.fit` (skipped when absent, so existing
  decision files keep their bytes); Tauri commands + bindings + `services/studio.ts` + read guard (ACTION).

## Tests → criterion rows
| Row | Test |
|---|---|
| SC7·C1(a) | `psm-infra` `imaging::studio::calibrate::tests::mc_sr5_c1a_a_drawn_roller_gives_its_band_height_and_outline` |
| SC7·C1(b) + C5 | `native::sc7_calibration::sc7_c1b_roller_kind_calibrate_saves_the_band_and_outline` |
| SC7·C1(c) + C5 | `native::sc7_calibration::sc7_c1c_an_empty_or_cut_roller_is_refused` |
| SC7·C1(d) | `native::sc7_calibration::sc7_c1d_the_calibrated_kind_finds_both_rollers` |
| SC7·C2(a) | `psm-infra` `imaging::studio::calibrate::tests::mc_sr5_c2a_the_fit_recovers_radius_and_density` |
| SC7·C2(b) + C5 | `native::sc7_calibration::sc7_c2b_three_photos_make_a_calibration_revision` |
| SC7·C3(a) + C5 | `native::sc7_calibration::sc7_c3a_the_white_is_measured_on_the_wide_plate` (service level); pixel unit `mc_sr5_c3a_the_white_is_the_set_regions_median_colour` |
| SC7·C3(b) + C5 | `native::sc7_calibration::sc7_c3b_without_a_wide_plate_the_white_is_refused` |
| SC7·C4(a) | `native::sc7_calibration::sc7_c4a_each_calibration_recleans_following_photos_only` |
| SC7·C4(b) | `native::sc7_calibration::sc7_c4b_the_calibrated_contact_shadow_darkens_the_floor_at_each_foot` |

Counts: suite stem `native::sc7_calibration::` 8/8; `calibrate` unit tests 3/3.

## Assumptions
1. Hue band = circular median hue ± (95th percentile of the distance from it + 2°); least saturation = 0.8 × the 5th
   percentile. Pixels below saturation 0.1 carry no hue; a roller whose pixels are mostly below it is neutral: no colour
   band (`params.colour` cleared), it is found by its shape.
2. Outline = the mask's row-by-row contour (each row's left and right edge), straight-line points dropped, relative to
   the bottom-centre, in analysis pixels (the form `ShapeParams` already holds).
3. The pixel height is logged and is implicit in the outline; no new `params` field.
4. Calibration replaces only `params.colour` and `params.shape`; name, `height_mm`, the finders list, the location radius
   and the threshold stay as the person set them (calibration does not switch finders on).
5. The fit: the floor's own level at each contact point = median linear luminance 120–160 px away; samples = floor
   pixels within 120 px of their nearest contact point; radius searched 1–40 px (analysis size) in 0.5 px steps, then
   ± 0.5 px in 0.05 px steps; density in closed form, clamped 0…1. The stored radius is at analysis size; the decisions
   scale it to full resolution.
6. "Pieces without rollers" is the person's choice and is not checked; distinct photo ids are counted (≥ 3).
7. The white is measured inside the set's outline; while the set has no outline, over the whole plate.
8. A photo the app does not develop natively is refused (`invalid_value` "calibration needs a photo the app develops").
9. Refusals are `invalid_value` carrying the plan's sentences.
10. Calibrations queue following photos with cause `calibration`; the typed white keeps `set_changed` (SC6's list).
11. C1(b)'s "Tauri command on `TestApp`" is tested on the command's whole body (`integrations/studio::roller_kind_calibrate`);
    the suite has no Tauri IPC on `TestApp`.

## Deviations
Files outside the plan's list, each required (master plan §3 Perimeter rule):
- `crates/integrations/src/studio/mod.rs` — Task 4 needs the calibration in the decision key and in the decisions
  (`decide_photo`, `decisions_of`, `write_decided`); the commands' bodies and `AppCalibration` live with the app wiring.
- `crates/core/src/ports/studio.rs` — the two `StudioStore` methods the new table needs.
- `crates/infra/src/imaging/studio/finders.rs` — `hue_saturation` made `pub(crate)` so the calibration reads hue exactly
  as the colour finder does.
- `crates/testkit/tests/suite/p01_storage_identity.rs` (the new table's columns) and
  `crates/testkit/tests/suite/cr32_query_plans.rs` (`studio_calibration` classified SETTLED) — fail only because of the
  declared table.
No contract deviation.

## Files changed
Write perimeter (all in the checkpoint commit):
`apps/desktop/src-tauri/src/commands/studio.rs`, `apps/desktop/src-tauri/src/lib.rs`, `apps/desktop/src/lib/query/readGuard.ts`,
`apps/desktop/src/services/bindings.ts` (regenerated), `apps/desktop/src/services/studio.ts`, `crates/core/src/domain/studio.rs`,
`crates/core/src/ports/studio.rs`, `crates/core/src/services/studio.rs`, `crates/infra/src/imaging/studio/calibrate.rs` (new),
`crates/infra/src/imaging/studio/finders.rs`, `crates/infra/src/imaging/studio/mod.rs`, `crates/infra/src/sqlite/ensure.rs`,
`crates/infra/src/sqlite/studio.rs`, `crates/integrations/src/studio/mod.rs`, `crates/testkit/tests/suite/cr32_query_plans.rs`,
`crates/testkit/tests/suite/native/mod.rs`, `crates/testkit/tests/suite/native/sc7_calibration.rs` (new),
`crates/testkit/tests/suite/p01_storage_identity.rs`, `docs/guide/02_architecture.md`,
`docs/implementation/plans/SC7_studio_calibration.md` (Tracker line, Review log entry).
Plus this handoff (committed by the runner). No mutation probes (flow §4: regime off). No architecture graph in this project.

## Checkpoint SHA
`41ae1e3b` — CHECKPOINT (not approved): SC7_studio_calibration (on `feature/native-development`, parent `2bd0d0ac`).

## Stamp
Tree: the checkpoint's content (formatting applied before the gate; nothing changed after it but the plan's Tracker and
Review log text).
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | built |
| `cargo test --workspace --no-fail-fast` | 5 318 passed, 80 failed. The run was moved to the background by the session tool's 10-minute limit (not chosen): the 80 are 79 camera/sidecar/isolated-process tests (`p46`, `p48`–`p51b`, `p53`–`p57`, `p60`, `p63`, `ucn_settings_log`: "Bad file descriptor", `SidecarUnavailable`, no spawn) — master plan §7.7's detached-terminal family — and one timing assertion (`manager::mg7_row::mg7_c6a`, "with Manager 210 ms, without 52 ms" under load). |
| re-run of those 13 stems in the foreground: `cargo test -p psm-testkit --test suite -- p48_camera_ownership:: p50_… p57_… p54_… p60_… p51b_… p46_… ucn_settings_log:: p63_… p55_… p53_… p49_… manager::mg7_row::` | 161 passed, 0 failed |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | clean |
| `cd apps/desktop && npm run typecheck` | clean |
| `npm test` | 371 files, 2 544 tests passed |
Earlier, while working: `native::sc7_calibration::` 8/8, `calibrate` unit 3/3, `p01_storage_identity::` + `cr32_query_plans::`
42/42, `cr30_read_guard.test.ts` 15/15.

## Manual try-out
The page comes with SC8; today the calibrations are visible through the tests:
1. `cargo test -p psm-testkit --test suite -- native::sc7_calibration::` — every line ends `ok` (about 1½ minutes; the
   published-photo test is the long one).
2. Optional: `cargo test -p psm-infra --lib imaging::studio::calibrate` — the three measurement checks end `ok`.
On the studio's first day (10L §White studio, day 1): one shot of each roller kind alone, three or more pieces without
rollers, and the wide plate; the calibrations then run from the Studio set page (SC8).

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
