---
phase: SC2_registration
title: Registration — aligning the set's wide plate to a photo on their analysis renditions, the three outcomes with their thresholds as settings, and feature sources kept as a list (amended N14)
difficulty: high
projection: no
implementer: default
depends_on: [SC1_sets_and_plates]
---
# SC2 — Registration (book `10M` MC-SR8 §1–§3, §6; R-N14; `10L` MC-SR2, SR17; M-SR9; amended N14)

**Tracker:** APPROVED (2026-12-21, opus — review r1 APPROVED_WITH_NOTES: perimeter = the 24 declared paths (`9cd41cee`, deviations disclosed); SC2 + p01 + cr32 51/51, full workspace run 2,995 + all other crates green except the known 42-test camera-module load flake (those 11 modules 118/118 alone), clippy, fmt, typecheck green; every row's test bites; H1–H8 hold; 5 backlog notes)

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of
`plans/SC1_sets_and_plates.md` reads APPROVED.)

## Goal
The set's current wide plate is aligned to each native photo: `registered` with a homography, `stale` (the scene does
not match) or `unregistrable` (nothing to hold on to), stored per (photo, plate).
**Amended by N14 (owner, 2026-12-20; 10L SR17, R53):** there is no plate per shot, so no plate state per shot and no
"camera moved". The wide plate is the only plate registered; `stale` and `unregistrable` both mean "not registered" for
its users (the set region, SC5; the coverage past the edge, SC11).
**Not here:** using the registration (SC5, SC11); set marks (not built: the feature sources are a list of one).

## Read first
`docs/process/flow.md` §4, §4A, §6 · `master_plan_native.md` §3, §4.2–§4.7, §5 PC-5 · book `10M` **MC-SR8**, MC-ND12
§1–§3 · book `10L` MC-SR2, SR16, SR17 · the inventory's note on a featureless white set
(`docs/implementation/handoffs/reviewer/handoff_native_inventory_r1.md`) · `crates/core/src/ports/studio.rs` (SC1),
`crates/integrations/src/develop/jobs.rs` (`analyse_native`, `studio_cleanup`), `crates/infra/src/imaging/` (pixel
helpers), `crates/testkit/src/fake_develop.rs` (`SyntheticScene`).

## Files expected to change
`crates/core/src/ports/studio.rs` (`FeatureSource`), `crates/core/src/domain/studio.rs` (`RegistrationOutcome`,
`StudioSettings.registration`), `crates/core/src/mechanisms/studio_cleanup.rs` (new: `registration_outcome`), `crates/core/src/mechanisms/mod.rs`, `crates/core/src/services/studio.rs`,
`crates/infra/src/imaging/studio/{mod.rs, features.rs, register.rs}` (new), `crates/infra/src/imaging/mod.rs`,
`crates/infra/src/sqlite/{ensure.rs, studio.rs}` (`plate_registrations`), `crates/infra/src/settings_file.rs`
(`studio.registration`), `crates/core/src/services/settings.rs`, `crates/integrations/src/studio/mod.rs`,
`crates/integrations/src/develop/jobs.rs` (the `studio_cleanup` job: registration step; plates get their analysis),
`crates/infra/src/media_store.rs` (`PlateFiles`: the plate's analysis and mask files beside it),
`crates/testkit/src/fake_develop.rs` (`SyntheticScene::textured_floor`, `::warped_by`),
`crates/testkit/tests/suite/native/{mod.rs, sc2_registration.rs}`, `docs/guide/02_architecture.md`.

## Core mechanisms (the only functions that may have unit tests)
`mechanisms::studio_cleanup::registration_outcome(features_a, features_b, matches, inliers, rms, &thresholds)` (MC-SR8
§2, first match); in infra:
`imaging::studio::register::{ransac_homography, refine}` and `features::LooseFeatures::find`.

## Tasks (in order)
1. New table `plate_registrations(photo_id, plate_id, key TEXT, outcome TEXT, h TEXT, rms REAL, inliers INTEGER,
   matches INTEGER, at INTEGER)`, PK `(photo_id, plate_id)` (master plan §4.4).
2. A plate gets its analysis rendition and Subject mask when it arrives (`analyse_native` for a plate; files
   `plates/<set_id>/<plate_id>-analysis-<key12>.png` and `-mask-<key12>.png`).
3. `FeatureSource` (a list; one implementation, `LooseFeatures`: corner features with descriptors on the analysis
   rendition, outside both Subject masks dilated by 2 % of the long edge).
4. `register` (§1): matching, RANSAC homography with reprojection threshold, iteration count and a seed derived from
   the two analysis keys; least-squares refinement on the inliers.
5. `registration_outcome` (§2) with thresholds from `studio.registration.*` (defaults in master plan §4.7); the
   thresholds are part of the stored `key` (and later of the decision key).
6. When: the `studio_cleanup` job of a native photo, after its mask exists, registers the set's current wide plate to
   it (when the set has one) and stores the row; a new wide plate re-registers the set's `following` photos. No shot
   plate is looked for (N14).
7. Guide.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| SC2·C1(a) | `StudioService` on `TestApp` (a textured-floor `SyntheticScene`; the wide plate = the empty scene; the photo = the scene with a piece, warped by a known homography of 3 % shift and 2° rotation) | photo arrival + `tick` | `registered`; RMS ≤ 0.5 px; `h` maps the plate's corner points to within 1 px of the known homography's | MC-SR8 invariant, M-SR9 |
| SC2·C1(b) | same | a wide plate of a different scene (another floor texture) | `stale` | MC-SR8 §2, M-SR9 |
| SC2·C1(c) | same | a featureless white field for plate and photo | `unregistrable` | MC-SR8 §2, M-SR9 |
| SC2·C2 | `registration_outcome` (unit), one test per row | (39, 500 features) ; (40, 40 features, 39 inliers); inliers 40 of 81 matches (ratio 0.494); inliers 40 of 80, RMS 1.01; inliers 40 of 80, RMS 1.0 | `unregistrable`; `stale`; `stale`; `stale`; `registered` | MC-SR8 §2 |
| SC2·C3(a) | same scene as C1(a), run twice in two `TestApp`s | — | identical `h` (bit-equal JSON), RMS and inlier count (the seed comes from the two analysis keys) | MC-SR8 §1, MC-ND11 §3 |
| SC2·C3(b) | `LooseFeatures::find` | a scene whose only texture lies inside the piece's mask (dilated) | fewer than 40 features → `unregistrable` (features inside the masks are not used) | MC-SR8 §1 |
| SC2·C4(a) | `settings_set` then a re-run | `studio.registration.max_rms_px` lowered to 0.1 on C1(a)'s pair (RMS about 0.3) | the stored outcome becomes `stale`; the row's `key` differs from before | MC-SR8 §2 |
| SC2·C5(a) | the `studio_cleanup` job on `TestApp` | a native photo in a set with a wide plate; the same in a set without one | exactly one `plate_registrations` row, for (photo, the set's current wide plate); no row | MC-SR8 §1, MC-SR7 §5, 10L SR17 |
| SC2·C5(b) | same + `studio_get` | a photo whose wide-plate registration is `stale`; one that is `unregistrable` | the outcome is stored as is; `studio_get` still reads the wide plate `present` with its time (no state follows from a photo's registration) | MC-SR8 §3–§4, M-SR9 |
| SC2·C6(a) | the registration call's feature sources | the service's configured list | exactly one source, `LooseFeatures`; `register` takes the list (a second source can be appended without changing its signature) — structurally held, see Notes | MC-SR8 §6, 10L SR16 |
| SC2·C7(a) | a new wide plate (Retake wide plate) for a set with three photos: `following`, `following`, `pinned` | plate arrival + `tick` | the two following photos have a row for the new wide plate; the pinned photo has none (its rows are unchanged) | MC-SR11 §6, 10L SRS7 |

## Delegated choices (decide the smallest option; record under Assumptions)
- The feature detector and descriptor (for example Harris corners with a binary patch descriptor), as long as C1 and C3
  hold; its parameters are part of the finder-and-method versions (`LooseFeatures::version()`).
- Whether a linear-algebra crate already in `Cargo.lock` is used for the homography solve or it is written by hand.
- Whether the photo's analysis rendition is kept as a file (`derived/<pk2>/<pk>/analysis-<key12>.png`) or re-made from
  the engine when needed (equal keys must give equal pixels either way).

## Manual try-out (owner; about 2 minutes; nothing on screen)
1. `cargo test -p psm-testkit --test suite -- native::sc2_registration::` — every line ends `ok`.

## Guide files
`docs/guide/02_architecture.md` (§Studio clean-up: registration of the wide plate, the three outcomes).

## Notes
- **White set (day 1):** on a plain white floor `unregistrable` may be the usual outcome; then the set's outline is
  unknown for the photo (SC5) and past the edge the set is continued for at most 15 % per side (SC11). Rollers do not
  depend on it: the surrounding-floor method does that work on every shot (10L SR11, SR17). Observed on the studio's
  first day (master plan §9), not asserted here.
- N14 (2026-12-20): the plate state per shot (`plate_state`, `PlateState`, old C5(a)–(c)) is anticipated with per-shot
  plates and not built; C5 now holds the wide plate's registration rows; C7 re-scoped to the wide plate.
- C6(a) is the structural hold for set marks: no behaviour of a second source is built or tested.

## Review log

**2026-12-21 — codex, implement r1.** Added the plate analysis and mask files, deterministic `LooseFeatures` matching and homography fitting, keyed per-photo/per-plate registration rows, threshold settings, native-photo job sequencing, and re-registration of following photos on a new wide plate. The nine SC2 boundary tests and five outcome unit cases pass; C6(a) is held structurally as planned. The frontend build, targeted Clippy, formatting and typecheck pass. The one full gate run had sandbox framework failures (`psm-apple-engine` Core Image and `psm-illustrate` Vision), the known `/bin/ps` restriction in `cr18_smooth_updates`, and concurrent-suite timing failures; affected non-framework files passed in isolated reruns. The lone UI split-grid timing failure passed its isolated rerun. Assumptions: a deterministic local colour-corner descriptor and in-tree least-squares solver; photo analysis is re-rendered from the engine; the active set supplies the current wide plate because SC1 has no persisted photo-to-set association. Files beyond the plan's expected list are `integrations/src/lib.rs` and `infra/src/sqlite/develop.rs` for construction/arrival wiring, plus `cr32_query_plans.rs` and `p01_storage_identity.rs` for the inherited table-enumeration tests. No intention deviation; the set-affinity limitation is carried to review.

**2026-12-21 — opus, review r1: APPROVED_WITH_NOTES.** Perimeter: `git show --stat 9cd41cee` = the handoff's 24 paths;
the four outside the plan's list (`integrations/src/lib.rs`, `infra/src/sqlite/develop.rs` for wiring and the arrival
queue; `cr32_query_plans.rs`, `p01_storage_identity.rs` for the new table) are disclosed deviations under the perimeter
rule; the develop job lives in `develop/mod.rs` (disclosed). Checks (reviewer run, tree `9cd41cee` + runner commits):
`--test suite -- native::sc2_registration:: p01_storage_identity:: cr32_query_plans::` 51/51; `cargo test --workspace
--no-fail-fast` every crate green, the suite 2,995 passed / 42 failed, all in the known camera and isolated-process
modules (p48, p49, p50, p51b, p53, p54, p55, p57, p60, p63, ucn_settings_log), those 11 modules 118/118 run alone;
clippy `-D warnings`, fmt, typecheck green. Verified correct: `registration_outcome` is MC-SR8 §2's first-match order
with the five C2 rows at their exact boundaries; registration runs on both analysis renditions with features outside
both masks dilated by 2 % of the long edge (summed-area box), RANSAC at `reproj_px` / `iterations` with an xorshift seed
from FNV of the two analysis keys, least-squares refinement on the inliers, `h` plate → photo; the stored `key` carries
both analysis keys, the source ids/versions and the thresholds, so a threshold change gives a new key and a re-run
(C4(a)); `plate_registrations` from an idempotent ensure with PK `(photo_id, plate_id)`; plate analysis and mask PNGs
named per master plan §4.5; a new wide plate queues `following` native photos only (C7(a) asserts the pinned row is
unchanged); `studio_get` is untouched by outcomes (C5(b)); the feature sources are a `Vec<Box<dyn FeatureSource>>`
(C6(a) structural). Each row's test observes its outcome at the named boundary and fails on a wrong one (C1(a) checks
all four mapped corners against the known warp). Assumptions: none contradicts the book; the active-set choice is
reported to the owner. H1–H8 hold (H7 grep clean; no Apple framework outside `apple-engine`). Notes → backlog (5).
