---
phase: SC3_finders_and_methods
title: Finders and methods — roller kinds with a role, the colour and shape finders, merging, the location gate and the threshold, Mark roller, the surrounding-floor method in the set's order (the plate method reserved, N14), and the clean-up preset of a template shot
difficulty: high
projection: no
implementer: default
depends_on: [SC2_registration]
---
# SC3 — Finders and methods (book `10M` MC-SR9; `10L` SR8, SR11, SR17, SRS8, MC-SR3; M-SR10; amended N14)

**Tracker:** APPROVED (2026-12-21, opus — review r1 APPROVED_WITH_NOTES: perimeter = the handoff's declared paths over `542b9c25^..afa0fcfd` (deviations disclosed); reviewer run: SC3 suite 7/7, Tauri `ne_tests::sc3` 2/2, core `studio_cleanup` + `mechanisms::template` 33/33, infra studio 4/4, touched template/storage suite modules 201/201, clippy `-D warnings`, fmt, typecheck, UI services 29/29 green; implementer's full-suite stamp stands; every row's test bites; H1–H8 hold; 4 backlog notes)

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of
`plans/SC2_registration.md` reads APPROVED.)

## Goal
Finding what to remove and choosing how: the `StudioFinder` and `StudioMethod` ports, the first build's two finders
and its one method (the surrounding floor) as neutral Rust, the acceptance rules as pure functions, the person's Mark roller, and the per-shot
`CleanupPreset`.
**Not here:** putting any of it into a photo's rendering (SC4: this phase's pixel rows call the methods directly on a
frame); the shift and contact shadow (SC4); calibrating a kind from a shot (SC7: kinds are created with given values);
AI finders and inpainting, and set marks (not built: `role` exists with one value); the per-shot plate method (N14:
anticipated, not built; `plate` is a reserved method id, 10L SR17).

## Read first
`docs/process/flow.md` §4, §4A, §6 · `master_plan_native.md` §3 (two words), §4.2–§4.8, **§5 PC-5** · book `10M`
**MC-SR9**, MC-SR10 §2 · book `10L` SR8, SR11, SR16, SR17, SRS1, SRS8, §Domain model (`roller_kinds`,
`CleanupPreset`, `photo_cleanup`), MC-SR3 · book `10G` §7, §11 (presets, rules) · `crates/core/src/ports/studio.rs`,
`crates/core/src/domain/template.rs` (`Presets`, `ShotChange`, `AddedShot`), `crates/infra/src/imaging/studio/` (SC2),
`crates/infra/src/sqlite/ensure.rs` (`ensure_template_columns`).

## Files expected to change
`crates/core/src/ports/studio.rs` (`StudioFinder`, `StudioMethod`), `crates/core/src/domain/studio.rs` (`RollerKind`,
`RemovableRole`, `StudioCandidate`, `Region`, `CleanupPreset`, `Margins`), `crates/core/src/domain/template.rs`
(`Presets.cleanup`, `ShotChange.cleanup`, `AddedShot.cleanup`), `crates/core/src/mechanisms/studio_cleanup.rs`
(`merge_candidates`, `location_gate`, `accepted`, `choose_method`), `crates/core/src/services/{studio.rs, templates.rs}`,
`crates/infra/src/imaging/studio/{finders.rs, methods.rs}` (new), `crates/infra/src/sqlite/{ensure.rs, studio.rs,
store.rs}` (`roller_kinds`, `photo_cleanup` with `photo_id`, `set_id`, `enabled`, `marks`, `rev`; the `cleanup`
columns), `crates/infra/src/settings_file.rs` (`studio.surround.max_texture`), `crates/integrations/src/studio/mod.rs`,
`apps/desktop/src-tauri/src/commands/{studio.rs, templates.rs}`, `apps/desktop/src-tauri/src/lib.rs`,
`apps/desktop/src/services/{bindings.ts, studio.ts, templates.ts}`, `apps/desktop/src/lib/query/readGuard.ts`,
`crates/testkit/tests/suite/native/{mod.rs, sc3_finders.rs}`, `docs/guide/02_architecture.md`,
`docs/guide/04_change_impact.md`.

## Core mechanisms (the only functions that may have unit tests)
`mechanisms::studio_cleanup::{merge_candidates, location_gate, accepted, choose_method}`; in infra
`imaging::studio::finders::{ColourFinder, ShapeFinder}::find`, `methods::SurroundMethod::{available, rebuild}` and
`methods::floor_texture`.

## Tasks (in order)
1. `roller_kinds` (ensure) with `role` (default and only value `roller`), `height_mm`, `finders` (ordered ids:
   `colour`, `shape`, `location`), `params` (hue band and minimum saturation; outline; `location.radius_px`),
   `threshold` (default 0.8), `rev` (+ 1 on every save). Commands `roller_kind_create`, `roller_kind_save`,
   `roller_kind_remove`.
2. Finders (§1): each returns candidates `{region (mask at analysis size), foot_point, confidence 0…1, finder}`.
   `ColourFinder`: connected regions inside the kind's hue band and saturation, inside the Subject mask's lower part;
   confidence from how much of the region lies in the band. `ShapeFinder`: the kind's outline matched in the strip
   under each bottom segment of the Subject mask; confidence = the match score. `location` is never a finder.
3. `merge_candidates` (§2), `location_gate` (§3), `accepted` (§4).
4. Mark roller (§5): `cleanup_mark_roller(photo_id, kind_id, box)` stores the box in `photo_cleanup.marks`
   (creating the row); `cleanup_unmark(photo_id, index)`; a mark is an accepted candidate of that kind, confidence 1,
   finder `mark`, gate not applied, used only on that photo.
5. Methods (§6, N14): the port is `StudioMethod::{available, rebuild(region, analysis, plate: Option<…>)}` (the
   optional plate stays; the first build always passes none). No `PlateMethod` (anticipated with per-shot plates).
   `SurroundMethod` — available when `floor_texture`
   (the high-pass luminance standard deviation in a ring 3 % of the long edge wide around the region, outside the
   Subject mask) ≤ `studio.surround.max_texture`; rebuilds from the ring by a smooth fill with matched noise seeded by
   the caller. `choose_method`: the first available in the set's order (`studio_sets.methods`, default `["surround"]`, changed by
   the command `studio_set_methods(order)`, which refuses an unknown or repeated name and the reserved `plate`),
   recorded `name@version`; none → the region stays and the reason is `no_method`.
6. §7: the shift and the contact shadow are requested only for `role == roller` (the branch exists; SC4 uses it).
7. `CleanupPreset { rollers: bool, set_extension: bool, margins: Option<Margins> }` on `Presets`, `ShotChange`
   (`Option<Option<…>>`) and `AddedShot`; stored as JSON columns; carried by the template commands; absent = all on,
   no margins.
8. Guide; change-impact row "a finder or method change bumps its version and `DEVELOP_ENGINE_VERSION`" (PC-5).

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| SC3·C1(a) | Tauri commands `roller_kind_create` / `roller_kind_save` + `studio_get` | a kind "Violet roller", 60 mm, finders `[colour, location]`; then its hue band saved | `role = roller`, `threshold = 0.8`, `rev` 1 then 2; `studio_changed` each time | 10L §Domain model, MC-SR9 §7 |
| SC3·C2 | `merge_candidates` (unit), one test per row | two candidates of one kind with IoU 0.30; with IoU 0.29; two of different kinds with IoU 0.9; three results with foot points (5,9), (2,9), (2,3) | merged into one (union region, the higher confidence, both finders listed); two; two; ordered (2,3), (2,9), (5,9) | MC-SR9 §2, M-SR10 |
| SC3·C3 | `location_gate` + `accepted` (unit), one test per row | kind with `location` radius 30: foot point 29 px from a contact point; 31 px; kind without `location`: foot point 500 px away; confidence 0.80; 0.79; a mark far from any contact point | passes; fails; passes; accepted; not accepted; accepted (confidence 1, gate not applied) | MC-SR9 §3–§5, M-SR10 |
| SC3·C4(a) | `ColourFinder::find` on a `SyntheticScene` | a piece on two violet rollers (hue 280°) under its feet; the kind's band 270°…290° | two candidates whose regions cover the rollers (IoU ≥ 0.8 with the drawn rollers), confidence ≥ 0.8, foot points at their bases | MC-SR9 §1, 10L SR8 |
| SC3·C4(b) | same | the same piece without rollers; a piece with a violet cushion on top and no rollers | no candidate in the first; in the second any candidate fails the location gate (kind lists `location`) so nothing is accepted | MC-SR9 §3–§4, M-SR2 |
| SC3·C4(c) | `ShapeFinder::find` | grey rollers of the kind's outline under the feet; none | two candidates ≥ 0.8; none | MC-SR9 §1 |
| SC3·C5 | `choose_method` (unit), one test per row | order [surround]: floor plain; floor textured; order [m1, m2] of two test methods: m1 unavailable, m2 available; both available | `surround@1`; none (`no_method`); `m2@1`; `m1@1` | MC-SR9 §6, M-SR10 |
| SC3·C6(a) | `studio_set_methods` + `studio_get` | a new set; `["plate", "surround"]`; `["surround", "surround"]`; `["magic"]`; `["surround"]` | the new set's order is `["surround"]`; refused (`invalid_data`: `plate` is reserved); refused; refused; stored | MC-SR9 §6, 10L SR17 |
| SC3·C6(b) | `SurroundMethod` | a plain floor (texture 0.005); a wood-grain floor (texture 0.05) | available and the rebuilt region's mean is within 1 % of the ring's mean, pixels outside the region bit-equal; unavailable | MC-SR9 §6, 10L SR11 |
| SC3·C6(c) | `SurroundMethod::rebuild` twice | the same seed; another seed | bit-equal results; different noise | MC-ND11 §3 |
| SC3·C7(a) | `cleanup_mark_roller`, `cleanup_unmark` | a box on photo 1 | photo 1's `photo_cleanup.marks` holds it; photo 2 (same shot) has none; unmark removes it | MC-SR9 §5, 10L §What the photographer gets 4 |
| SC3·C8(a) | template command + store | a shot's preset `{rollers: false, set_extension: true, margins: {left: 0.2}}`; a rule's change with clean-up "unchanged"; a shot never edited | stored and read back equal; the rule leaves the shot's preset; the unedited shot reads all on, no margins | 10L §Domain model, SR12 |
| SC3·C8(b) | same | margins 0.6 | refused (`invalid_data`): margins are at most 0.5 | MC-SR13 §1 |

## Delegated choices (decide the smallest option; record under Assumptions)
- The colour finder's connected-region and confidence arithmetic; the shape finder's matching score.
- The surround fill's interpolation (for example a low-order surface through the ring) and noise model.
- `Region`'s stored form (a run-length mask or a polygon at analysis size).

## Manual try-out (owner; about 2 minutes; nothing on screen yet)
1. `cargo test -p psm-testkit --test suite -- native::sc3_finders::` and `cargo test -p psm-infra studio` — every line `ok`.

## Guide files
`docs/guide/02_architecture.md` (§Studio clean-up: kinds, finders, acceptance, methods),
`docs/guide/04_change_impact.md` (row: versions of finders and methods).

## Notes
- M-SR1 and M-SR2 (real rollers, real pieces) are measured on the studio's first day; C4 guards the two families on
  synthetic scenes.
- `studio.surround.max_texture` 0.015 is a first value (master plan §4.7); no row asserts that literal.
- Structurally held: `role = set_mark` (never shifts, no contact shadow, accepted only outside the Subject mask) —
  trigger: the build that adds set marks.
- Structurally held (N14, 10L SR17): the per-shot plate method (`plate`, its availability rule in MC-SR9 §6, the port's
  optional plate) — trigger: a textured floor that the surround method cannot fill (C6(b) shows it reports
  `unavailable` there).
- N14 (2026-12-20): C5 re-scoped (no plate rows); C6(a) was `PlateMethod::rebuild`, now the order with `plate` reserved.
  The criteria count is unchanged.

## Orchestrator note (2026-12-20, owner N16, R55; binds this plan)
10L SR18 / 10M MC-SR9 §8: rollers are removed in any scene (hand-held, close-ups, other objects); the photographer
keeps roller-coloured things out of shot. A photo whose Subject mask is **untrusted** still gets its found roller
regions rebuilt (`surround`), but the location gate, the shift and the contact shadow do not run, Subject and
Background layers are not applied, and the status gains `mask_untrusted` (Check clean-up).
**This plan defines the untrusted test** as one named Core mechanism `mask_untrusted(mask, frame) -> bool`
(recommended: the mask touches the frame on 2 or more sides, or covers less than 2 % of the frame; record the numbers
as `studio.*` parameters) and applies §8 to acceptance (gate skipped). Add one criterion row with the close-up case: a
synthetic frame whose mask touches two sides → `mask_untrusted = true`, a violet roller region is still accepted.
Evidence: backlog "NE3 — orchestrator check on real RAWs".

## Review log

### 2026-12-21 — implement r1 (opus)
**Built.** Roller kinds per set (`roller_kinds` from `ensure_studio_tables`: `role` = `roller`, `height_mm`, ordered
`finders`, `params`, `threshold` 0.8, `rev` + 1 per save) with `roller_kind_create` / `_save` / `_remove`, listed by
`studio_get`, each announced by `studio_changed`. The `StudioFinder` and `StudioMethod` ports (`MethodContext`: analysis,
Subject mask, optional plate always `None`, seed, `max_texture`); `ColourFinder`, `ShapeFinder`, `SurroundMethod` and
`floor_texture` as neutral Rust in `infra/imaging/studio/`; `merge_candidates`, `location_gate` (contact points from
`bottom_segments`), `accepted`, `choose_method`, `mark_candidate` and **`mask_untrusted`** (orchestrator note, N16) in
`mechanisms/studio_cleanup.rs`. `studio_set_methods(order)` refuses an unknown or repeated name and the reserved
`plate`. Mark roller: `cleanup_mark_roller` / `cleanup_unmark` on `photo_cleanup.marks` (row created with `photo_id`,
`set_id`, `enabled`, `marks`, `rev`). `CleanupPreset` on `Presets`, `ShotChange` (`Option<Option<…>>`) and `AddedShot`,
stored as JSON `cleanup` columns, set by three template commands; a margin above 0.5 is `invalid_data`. The role
branch for the shift and contact shadow is `RemovableRole::shifts_and_shadows()` (SC4 uses it). Guide 02 and 04 rows.

**How the session ran.** The first r1 session wrote all of the above and passed the full suite, then lost its login
before closing (WIP `542b9c25`). This session re-checked every row against the plan, ran the closing gate once and
fixed four clippy lints in `finders.rs` / `methods.rs` (a type alias; two iterator loops; `is_multiple_of`); no
behaviour changed (the elimination loop reads a copy of the pivot row it never modifies).

**Choices (delegated).** Colour finder: 8-connected regions grown through pixels within 10° of the hue band at half
the least saturation, inside the lower 35 % of the Subject mask's box (padded 2 % of the long edge); confidence = the
share of the region's pixels inside the band itself; regions under 0.002 % of the rendition dropped. Shape finder: the
outline (a polygon at analysis size, relative to its bottom-centre) slid under each bottom segment; score = overlap
over union of outline and mask in a window widened by half the outline; best placement per segment, reported from
0.7. Contact points: the mask's lower outline cut where it jumps by more than 0.5 % of the long edge (≥ 2 px); a
stretch lower than its neighbours is a segment; its contact point is its lowest row at the mean column. `location`
listed without a radius passes nothing. `floor_texture`: luminance minus the mean of the floor pixels in a
(2k + 1)² box, k = max(2, long edge / 640), standard deviation over the ring; under 16 ring pixels = infinite
(unavailable). Surround fill: a second-order surface per channel fitted to the ring in the linear frame (falling back
to a plane, then the mean) plus Gaussian noise of the ring's residual spread, per-pixel hashed from (seed, index,
channel) so visiting order never matters. `Region`: run-length rows `[y, x0, x1)` at analysis size. Mark box: fractions
0…1 of the photo `{x, y, w, h}`. Untrusted mask: touches ≥ 2 frame sides or covers < 2 % (`studio.mask.untrusted_sides`
2, `studio.mask.min_coverage` 0.02). `roller_kind_save` without `threshold` keeps it. The untrusted-mask row is named
`SC3·C4(d)`.

**Deviations (perimeter rule).** Outside the Files list: `crates/core/src/{mechanisms/template.rs,
services/template_rules.rs, services/phone_view.rs, ports/store.rs}` (the `cleanup` field on `Presets` / `ShotChange`
and the store method its commands need), 18 suite files given `cleanup: None` by construction, `p01_storage_identity`
and `cr32_query_plans` (the new tables and columns, master plan §3), `apps/desktop/src-tauri/src/ne_tests.rs` (Tauri
rows C1(a), C6(a), master plan §4.9). `crates/infra/src/settings_file.rs` is unchanged: `StudioSettings` in core
already carries `studio.surround.max_texture` and the new `studio.mask.*`.

### 2026-12-21 — opus, review r1: APPROVED_WITH_NOTES
**Perimeter.** `git diff --stat 542b9c25^ afa0fcfd` (WIP + checkpoint, 50 paths) = the handoff's Files changed; the
paths outside the plan's list (`core/{mechanisms/template.rs, services/template_rules.rs, services/phone_view.rs,
ports/store.rs}`, 18 suite files given `cleanup: None`, `p01_storage_identity`, `cr32_query_plans`, `ne_tests.rs`) are
disclosed and compiler- or registry-required; `settings_file.rs` unchanged because `Settings.studio` already carries
`StudioSettings` (checked). **Checks (reviewer run, tree `b08cfee3`, clean):** `--test suite -- native::sc3_finders::`
7/7; `psm-desktop --lib ne_tests::sc3` 2/2; `psm-core --lib studio_cleanup mechanisms::template` 33/33; `psm-infra --lib
studio sqlite` 4/4; the touched suite modules (t1–t4, cr8 ×2, cr11, p01, cr32, `native::sc*`) 201/201; clippy
`-D warnings`, fmt, typecheck, vitest `src/services src/lib/query` 29/29. The implementer's full-workspace stamp stands
(its 46 failures are the known camera-module load flake). **Verified correct:** `merge_candidates` merges only one
kind's candidates at IoU ≥ 0.3 (exact 0.30 / 0.29 fixtures), keeps the higher confidence and its foot point, lists
finders once, repeats to a fixpoint and orders by foot x then y; `location_gate` passes everything without `location`
and within `radius_px` of a contact point otherwise; `accepted` skips the gate for a mark and for an untrusted mask
(MC-SR9 §5, §8) and is inclusive at the threshold; `choose_method` is the first available in the set's order, as
`name@version`; `set_methods` refuses `plate` (reserved), unknown and repeated names before writing or announcing; the
colour and shape finders return `{region, foot_point, confidence, finders}` at analysis size and `location` is never a
finder; `SurroundMethod` judges the floor in a 3 % ring outside the Subject mask, writes only the region's pixels and
its noise is a pure function of (seed, pixel, channel); `CleanupPreset` rides `Presets` / `ShotChange`
(`Option<Option<…>>`, kept on preset edits and by `change_of`) / `AddedShot`, margins > 0.5 refused; Tauri commands are
thin DTO mappings. Each row's test observes its outcome at the named boundary and fails on a wrong one (C4(b)'s gate
assertion runs over an empty list, see note 1; the row's outcome "nothing accepted" is still observed). **Assumptions:**
none contradicts 10L/10M; they go to the owner in the narrative. **H1–H8:** hold (H7 grep clean; no I/O, no external
call, no RAW write; business logic in core services). Notes → backlog (4).
