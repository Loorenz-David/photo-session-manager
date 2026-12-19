---
phase: SC2_registration
title: Registration — aligning a plate to a photo on their analysis renditions, the three outcomes with their thresholds as settings, the plate state per shot, and feature sources kept as a list
difficulty: high
projection: no
implementer: default
depends_on: [SC1_sets_and_plates]
---
# SC2 — Registration (book `10M` MC-SR8 §1–§4, §6; R-N14; `10L` MC-SR2; M-SR9)

**Tracker:** NOT_STARTED

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of
`plans/SC1_sets_and_plates.md` reads APPROVED.)

## Goal
A plate is aligned to each photo of its shot: `registered` with a homography, `stale` (the camera moved) or
`unregistrable` (nothing to hold on to), stored per (photo, plate), and the shot's plate state follows.
**Not here:** using the registration to rebuild anything (SC3, SC4); the set region carried by the wide plate's
registration (SC5: the wide plate is registered here like any plate; its use is there); set marks (not built: the
feature sources are a list of one).

## Read first
`docs/process/flow.md` §4, §4A, §6 · `master_plan_native.md` §3, §4.2–§4.7, §5 PC-5 · book `10M` **MC-SR8**, MC-ND12
§1–§3 · book `10L` MC-SR2, SR9, SR16 · the inventory's note on a featureless white set
(`docs/implementation/handoffs/reviewer/handoff_native_inventory_r1.md`) · `crates/core/src/ports/studio.rs` (SC1),
`crates/integrations/src/develop/jobs.rs` (`analyse_native`, `studio_cleanup`), `crates/infra/src/imaging/` (pixel
helpers), `crates/testkit/src/fake_develop.rs` (`SyntheticScene`).

## Files expected to change
`crates/core/src/ports/studio.rs` (`FeatureSource`), `crates/core/src/domain/studio.rs` (`RegistrationOutcome`,
`PlateState`, `StudioSettings.registration`), `crates/core/src/mechanisms/studio_cleanup.rs` (new:
`registration_outcome`, `plate_state`), `crates/core/src/mechanisms/mod.rs`, `crates/core/src/services/studio.rs`,
`crates/infra/src/imaging/studio/{mod.rs, features.rs, register.rs}` (new), `crates/infra/src/imaging/mod.rs`,
`crates/infra/src/sqlite/{ensure.rs, studio.rs}` (`plate_registrations`), `crates/infra/src/settings_file.rs`
(`studio.registration`), `crates/core/src/services/settings.rs`, `crates/integrations/src/studio/mod.rs`,
`crates/integrations/src/develop/jobs.rs` (the `studio_cleanup` job: registration step; plates get their analysis),
`crates/infra/src/media_store.rs` (`PlateFiles`: the plate's analysis and mask files beside it),
`crates/testkit/src/fake_develop.rs` (`SyntheticScene::textured_floor`, `::warped_by`),
`crates/testkit/tests/suite/native/{mod.rs, sc2_registration.rs}`, `docs/guide/02_architecture.md`.

## Core mechanisms (the only functions that may have unit tests)
`mechanisms::studio_cleanup::registration_outcome(features_a, features_b, matches, inliers, rms, &thresholds)` (MC-SR8
§2, first match) and `plate_state(current_plate, newest_registration)` (§4); in infra:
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
6. When: the `studio_cleanup` job of a native photo, after its mask exists, registers the shot's current plate and the
   set's wide plate to it (when they exist) and stores the rows; a new current plate re-registers the shot's `following`
   photos.
7. `plate_state` (§4) in `plates_state` and the phone feed: `missing` / `stale` / `unchecked` / `present`.
8. Guide.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| SC2·C1(a) | `StudioService` on `TestApp` (a textured-floor `SyntheticScene`; the plate = the empty scene; the photo = the scene with a piece, warped by a known homography of 3 % shift and 2° rotation) | photo arrival + `tick` | `registered`; RMS ≤ 0.5 px; `h` maps the plate's corner points to within 1 px of the known homography's | MC-SR8 invariant, M-SR9 |
| SC2·C1(b) | same | the plate of a different scene (another floor texture) | `stale` | MC-SR8 §2, M-SR9 |
| SC2·C1(c) | same | a featureless white field for plate and photo | `unregistrable` | MC-SR8 §2, M-SR9 |
| SC2·C2 | `registration_outcome` (unit), one test per row | (39, 500 features) ; (40, 40 features, 39 inliers); inliers 40 of 81 matches (ratio 0.494); inliers 40 of 80, RMS 1.01; inliers 40 of 80, RMS 1.0 | `unregistrable`; `stale`; `stale`; `stale`; `registered` | MC-SR8 §2 |
| SC2·C3(a) | same scene as C1(a), run twice in two `TestApp`s | — | identical `h` (bit-equal JSON), RMS and inlier count (the seed comes from the two analysis keys) | MC-SR8 §1, MC-ND11 §3 |
| SC2·C3(b) | `LooseFeatures::find` | a scene whose only texture lies inside the piece's mask (dilated) | fewer than 40 features → `unregistrable` (features inside the masks are not used) | MC-SR8 §1 |
| SC2·C4(a) | `settings_set` then a re-run | `studio.registration.max_rms_px` lowered to 0.1 on C1(a)'s pair (RMS about 0.3) | the stored outcome becomes `stale`; the row's `key` differs from before | MC-SR8 §2 |
| SC2·C5(a) | `plates_state` / `plate_state` (unit + command) | no current plate; a plate and the newest photo of the shot `registered`; newest `stale`; newest `unregistrable`; a plate with no photo taken after it | `missing`; `present`; `stale`; `unchecked`; `present` | MC-SR8 §4 |
| SC2·C5(b) | same | the newest photo `stale`, then a new plate is taken | `present` (the state looks only at photos registered after the current plate was taken) | MC-SR8 §4, 10L SR9 |
| SC2·C5(c) | same | a white-set pair (`unregistrable`) | the state is `unchecked`; it never reads `stale` ("camera moved") | MC-SR8 §3, M-SR9 |
| SC2·C6(a) | the registration call's feature sources | the service's configured list | exactly one source, `LooseFeatures`; `register` takes the list (a second source can be appended without changing its signature) — structurally held, see Notes | MC-SR8 §6, 10L SR16 |
| SC2·C7(a) | a new plate for a shot with three photos: `following`, `following`, `pinned` | plate arrival + `tick` | the two following photos have a row for the new plate; the pinned photo has none (its rows are unchanged) | MC-SR11 §6, 10L SRS7 |

## Delegated choices (decide the smallest option; record under Assumptions)
- The feature detector and descriptor (for example Harris corners with a binary patch descriptor), as long as C1 and C3
  hold; its parameters are part of the finder-and-method versions (`LooseFeatures::version()`).
- Whether a linear-algebra crate already in `Cargo.lock` is used for the homography solve or it is written by hand.
- Whether the photo's analysis rendition is kept as a file (`derived/<pk2>/<pk>/analysis-<key12>.png`) or re-made from
  the engine when needed (equal keys must give equal pixels either way).

## Manual try-out (owner; about 2 minutes; the states are shown by SC9)
1. `cargo test -p psm-testkit --test suite -- native::sc2_registration::` — every line ends `ok`.

## Guide files
`docs/guide/02_architecture.md` (§Studio clean-up: registration, the three outcomes, plate state).

## Notes
- **White set (day 1):** on a plain white floor `unregistrable` may be the usual outcome; then the plate method is not
  available and the surrounding-floor method does the work (10L SR11). That is by design and is observed on the
  studio's first day (master plan §9), not asserted here.
- C6(a) is the structural hold for set marks: no behaviour of a second source is built or tested.

## Review log
