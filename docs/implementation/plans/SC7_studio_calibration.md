---
phase: SC7_studio_calibration
title: Studio calibration — a roller kind measured from a shot of the roller alone, the contact shadow fitted from roller-free shots, the reference white from the wide plate or by hand, each as a new revision
difficulty: normal
projection: no
implementer: default
depends_on: [SC6_cleaning_rules_and_check]
---
# SC7 — Studio calibration (book `10L` MC-SR5, SRS3, SR17; `10M` MC-SR10 §5, MC-SR11 §3, §6; amended N14)

**Tracker:** APPROVED (2026-12-21, opus — review r1 APPROVED_WITH_NOTES: perimeter = the 20 declared paths (`41ae1e3b`); sc7_calibration 8/8 + p01/cr32 = 50 passed, infra studio units 13/13, clippy/fmt/typecheck/read guard green; every row C1–C5 has a boundary test that fails on a wrong outcome; H1–H8 hold; 4 backlog notes)

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of
`plans/SC6_cleaning_rules_and_check.md` reads APPROVED.)

## Goal
The three calibrations the Studio set page offers, computed from photos the owner chooses: a roller kind's hue band,
outline and pixel height from a shot of the roller alone; the contact shadow's radius and density from three or more
roller-free shots; the reference white from the wide plate or typed by the person (N14: there is no plate per shot).
**Not here:** the page (SC8); any change to finders or methods themselves.

## Read first
`docs/process/flow.md` §4, §4A, §6 · `master_plan_native.md` §3, §4.4, §4.8 · book `10L` **MC-SR5**, SRS3, SR6, §Rollers:
what to buy, §White studio, day 1 · book `10M` MC-SR9 §1, §3, MC-SR10 §1, §5, MC-SR11 §3, §6 ·
`crates/infra/src/imaging/studio/{finders.rs, pixels.rs}`, `crates/core/src/services/studio.rs`.

## Files expected to change
`crates/core/src/services/studio.rs`, `crates/core/src/domain/studio.rs` (`ContactShadow`, `RollerMeasure`),
`crates/infra/src/imaging/studio/calibrate.rs` (new), `crates/infra/src/imaging/studio/mod.rs`,
`crates/infra/src/sqlite/{ensure.rs, studio.rs}` (`studio_calibration`),
`apps/desktop/src-tauri/src/commands/studio.rs` (`roller_kind_calibrate`, `contact_shadow_calibrate`,
`reference_white_measure`), `apps/desktop/src-tauri/src/lib.rs`, `apps/desktop/src/services/{bindings.ts, studio.ts}`,
`apps/desktop/src/lib/query/readGuard.ts`, `crates/testkit/tests/suite/native/{mod.rs, sc7_calibration.rs}`,
`docs/guide/02_architecture.md`.

## Core mechanisms (the only functions that may have unit tests)
`imaging::studio::calibrate::{measure_roller(rendition, mask) -> RollerMeasure, fit_contact_shadow(shots) ->
ContactShadow, measure_white(wide_plate_rendition, set_region) -> [f64; 3]}`.

## Tasks (in order)
1. `roller_kind_calibrate(kind_id, photo_id)`: on a native photo of the roller alone, the Subject mask is the roller:
   `measure_roller` gives the hue band (the median hue ± the spread that holds 95 % of the mask's pixels, with the
   minimum saturation), the outline (the mask's contour, normalised) and the pixel height; the kind's `params` are
   saved as a new `rev` (`height_mm` stays what the person typed). Refused when the mask is empty or touches the
   frame's edge ("Shoot the roller alone, fully in the frame").
2. `contact_shadow_calibrate(photo_ids)`: needs ≥ 3 native photos of pieces without rollers; `fit_contact_shadow` fits
   one `(radius_px at analysis size, density)` to the floor's darkening around the contact points (the lowest points of
   the Subject mask's bottom segments) by least squares on `1 − density · g(d)`; saved as a new `studio_calibration`
   revision. Fewer than 3 → refused.
3. `reference_white_measure()`: the median linear colour of the set region on the set's current wide plate; saved to
   `studio_sets.reference_white` (set revision + 1). Without a wide plate it is refused ("Take the wide plate first,
   or set the white by hand"; N14: no shot plate to fall back on). The typed value goes through
   SC5's `studio_set_reference_white`.
4. Each change is a new revision, so following photos' decision keys change and they are re-cleaned (SC6); published
   photos keep theirs.
5. Guide.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| SC7·C1(a) | `measure_roller` (unit) | a drawn roller of hue 280° (± 4° noise), 120 px high at analysis size | the band contains 276°…284° and is no wider than 20°; pixel height 120 ± 2; an outline whose bounding box matches the roller's | 10L MC-SR5, SRS3 |
| SC7·C1(b) | Tauri command `roller_kind_calibrate` on `TestApp` | a native photo of the roller alone | the kind's `params` hold the band and outline; `rev` + 1; `height_mm` unchanged; `studio_changed` | 10L MC-SR5 |
| SC7·C1(c) | same | a photo whose mask is empty; one whose mask touches the frame edge | each refused with the sentence; the kind unchanged | 10L MC-SR5 |
| SC7·C1(d) | the finder after calibration | the calibrated kind used on SC3·C4(a)'s scene | both rollers are found and accepted (the calibrated band works for the finder it feeds) | MC-SR9 §1, 10L SR8 |
| SC7·C2(a) | `fit_contact_shadow` (unit) | three synthetic shots whose floor is darkened by `1 − 0.3 · g(d)` with radius 12 px around each foot | density 0.3 ± 0.02, radius 12 ± 1 px | 10L MC-SR5, MC-SR10 §5 |
| SC7·C2(b) | `contact_shadow_calibrate` | two photos; three photos | refused ("Choose at least three photos of pieces without rollers"); a new `studio_calibration` revision | 10L MC-SR5 |
| SC7·C3(a) | `reference_white_measure` | a wide plate whose set region is linear (0.82, 0.80, 0.78) with noise | stored within 1 % per channel; the set's revision + 1 | 10L MC-SR5 |
| SC7·C3(b) | same | a set without a wide plate | refused with the sentence; `reference_white` and the set's revision unchanged | 10L MC-SR5 (N14), SR17 |
| SC7·C4(a) | after each of the three calibrations, with photos `following` and pinned | — | the following photo's decision key changes and it is re-cleaned after `tick`; the pinned photo's key, file and output are unchanged | 10L MC-SR5 "published ones keep theirs", MC-SR11 §3, §6 |
| SC7·C4(b) | a cleaned roller photo after the contact-shadow calibration | density 0.3 stored | the floor at each foot's contact point is darker than before the calibration by the factor 0.7 (± 0.02); the audit passes | MC-SR10 §5, 10L SR6 |

## Delegated choices (decide the smallest option; record under Assumptions)
- The spread rule of the hue band and the outline's normalisation.
- The fit's method (a small grid search over radius with a closed-form density is enough).

## Manual try-out (owner; about 2 minutes; the page comes with SC8)
1. `cargo test -p psm-testkit --test suite -- native::sc7_calibration::` — every line ends `ok`.

## Guide files
`docs/guide/02_architecture.md` (§Studio clean-up: calibration and revisions).

## Notes
- The real calibration shots (each roller kind alone; three or more pieces without rollers) are taken on the studio's
  first day (10L §White studio, day 1).
- N14 (2026-12-20): the reference white comes from the wide plate only; C3(b) added.

## Orchestrator note (2026-12-21, owner: trace logging; binds this plan)
Every calibration writes `tracing::info!(target: "psm::studio", …)` lines (ids and numbers only):
- `calibration.roller kind=<id> rev=<new> photo=<id> hue=<centre°> band=<lo°..hi°> min_sat=<0..1> height_px=<n>
  mask_px=<n> outline_points=<n>`;
- `calibration.shadow rev=<new> photos=[ids] contacts=<n> radius_px=<r> density=<d> rms=<residual of the fit>
  per_photo_rms=[…]` (so one odd photo shows);
- `calibration.white set=<id> rev=<new> plate=<id> rgb=<r,g,b linear, 4 decimals> spread=<per-channel MAD>`;
  the typed value writes the same line with `plate=typed`;
- `tracing::warn!` `calibration.refused what=<roller|shadow|white> reason=<the sentence's key> …` with the ids involved
  (e.g. `mask_px=0`, `touches_edge=<side>`, `photos=<n>`).
**Row SC7·C5:** with the log captured (the thread-scoped capture of `lv2_current_shot.rs`): C1(b), C2(b) (three photos)
and C3(a) each write their line with the stored values (the logged band, radius, density and white equal what is saved);
C1(c) and C3(b) each write `calibration.refused` and no calibration line.

## Review log

### 2026-12-21 — implement r1 (implementer)
**Built.** The three calibrations of the Studio set page, as `StudioService` actions over a new port
`CalibrationSource` (`services/studio.rs`), implemented by `integrations/studio::AppCalibration` (a native photo's
stored analysis files, the wide plate's analysis rendition, and the pixel work of the new
`infra/imaging/studio/calibrate.rs`: `measure_roller`, `fit_contact_shadow`, `measure_white`, plus `white_spread` for the
log). Commands `roller_kind_calibrate`, `contact_shadow_calibrate`, `reference_white_measure` (ACTION; TS
`rollerKindCalibrate`, `contactShadowCalibrate`, `referenceWhiteMeasure` in the read guard's ACTION class); each command's
body is `integrations/studio::{roller_kind_calibrate, contact_shadow_calibrate, reference_white_measure}`. New table
`studio_calibration(set_id, rev, contact_shadow)` in `ensure_studio_tables`; `StudioStore` gains
`studio_calibration_add` / `studio_calibration(set_id, rev?)`. `decide_photo` now reads the set's newest calibration (a
pinned row: its own `calibration_rev`) into the decision key, the decisions' contact shadow (radius scaled to full
resolution) and the row's `calibration_rev`. Calibrations queue following photos with cause `calibration` (the cause SC6
reserved); the typed white keeps `set_changed`. Trace lines of the orchestrator note, including `plate=typed` for the typed
white. Guide `02_architecture.md` §Studio clean-up gains "Calibration and revisions (SC7)".
**Assumptions.** (1) Hue band = circular median ± (95th percentile of |hue − median| + 2°); least saturation = 0.8 × the
5th percentile; pixels below saturation 0.1 carry no hue, and a roller whose pixels are mostly below it is neutral (no
band: `params.colour` cleared, found by shape). (2) Outline = the mask's row-by-row contour (each row's left and right
edge), collinear points dropped, relative to the bottom-centre, in analysis pixels — the form `ShapeParams` already
holds. (3) The pixel height is logged and implicit in the outline; no new `params` field. (4) Calibrating replaces only
`params.colour` and `params.shape`; name, `height_mm`, finders, location and threshold stay (the person chooses which
finders the kind lists). (5) The fit: floor level per contact = median linear luminance 120–160 px away; samples = floor
pixels within 120 px of their nearest contact; radius 1–40 px in 0.5 px steps then ± 0.5 px in 0.05 px steps; density in
closed form, clamped 0…1. (6) "Pieces without rollers" is not checked; distinct photo ids are counted (≥ 3). (7) The
white is measured over the set's outline; while the set has no outline, over the whole plate. (8) A photo the app does not
develop natively is refused (`invalid_value` "calibration needs a photo the app develops"). (9) Refusals are
`invalid_value` with the plan's sentences. (10) C1(b)'s "Tauri command on TestApp" is tested on the command's whole body
(`integrations/studio::roller_kind_calibrate`), as no other suite row drives Tauri's IPC on `TestApp`.
**Deviations (perimeter).** Edited outside the Files list, each required: `crates/integrations/src/studio/mod.rs` (Task 4:
the calibration must enter the decision key and the decisions, and the commands' bodies live with the app wiring);
`crates/core/src/ports/studio.rs` (the two store methods the table needs); `crates/infra/src/imaging/studio/finders.rs`
(`hue_saturation` made `pub(crate)` so the calibration reads hue exactly as the colour finder does);
`crates/testkit/tests/suite/{p01_storage_identity.rs, cr32_query_plans.rs}` (fail only because of the declared table:
column list, and `studio_calibration` classified SETTLED).
**Observations.** C4(b) is measured on the cleaned linear frame (decision file applied to the engine's develop, as the
output render does), one row under each foot point, so the factor is in linear light. The full suite run was moved to the
background by the session tool's 10-minute limit; its 80 failures were the camera/sidecar/isolation family of §7.7 and
one timing assertion (`mg7_c6a`), all 161 tests of those 13 stems pass in the foreground.


### 2026-12-21 — review r1 (opus): APPROVED_WITH_NOTES
**Verified correct.** Perimeter: `git show --stat 41ae1e3b` = the 20 declared paths (the five outside the Files list
are disclosed and needed). Checks: `cargo test -p psm-testkit --test suite -- native::sc7_calibration::
p01_storage_identity:: cr32_query_plans::` 50 passed; `cargo test -p psm-infra --lib imaging::studio` 13 passed
(the three `calibrate` units among them); clippy, fmt, `npm run typecheck`, `cr30_read_guard` 15/15 green; the
implementer's full-suite stamp stands (its 80 detached-run failures re-ran green in the foreground, §7.7 family).
Rows: C1(a) band holds 276°/284°, width ≤ 20°, height ±2, outline box exact; C1(b) params band/outline, `rev`+1,
`height_mm`, finders and location kept, `studio_changed`; C1(c) empty and left-edge masks refused with the sentence,
kind byte-equal; C1(d) calibrated kind on SC3's scene, two accepted, IoU ≥ 0.8 each; C2(a) density ±0.02, radius
±1; C2(b) two refused with no revision, three → rev 1; C3(a) within 1 % per channel, set rev +1; C3(b) refused, white
and rev unchanged; C4(a) following key changes and re-cleaned after each of the three, pinned key/file/output
byte-equal and `calibration_rev` stays None; C4(b) floor under each foot ×0.7 ±0.02, audit passes; C5 each line's
logged values equal the stored ones, refusals log `calibration.refused` and no calibration line. Read: pinned rows
read their own `calibration_rev` (none stays none), following rows the newest; radius scaled analysis → full
resolution in `decisions_of`; density applied only with contact points; the measured white goes through the typed
white's validation and revision path. Assumptions 1–11 do not contradict 10L MC-SR5 / 10M MC-SR10 §5, MC-SR11 §3, §6.
H7 grep clean; RAWs only read (H2); commands thin (H8).
**Notes (backlog):** (1) a fit with no usable floor stores density 0 silently; (2) the commands duplicate the
integration functions' two lines instead of calling them; (3) a neutral roller keeps `colour` in its finders list
with no band; (4) roller-free photos are not checked.
