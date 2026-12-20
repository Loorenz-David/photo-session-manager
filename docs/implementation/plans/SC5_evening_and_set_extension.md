---
phase: SC5_evening_and_set_extension
title: Evening and set extension — the shadow ratio, the remembered Even background switch with a photo's override, the set's outline on the wide plate carried to each photo, and what lies outside the set replaced by its continuation
difficulty: high
projection: yes
implementer: default
depends_on: [SC4_decisions_and_audit]
---
# SC5 — Evening and set extension (book `10M` MC-SR10 §2–§3, §7, MC-SR8 §5, MC-SR11 §5; `10L` SR13–SR15, SR17, SRS5, MC-SR6a; M-SR6, M-SR11; amended N14)

**Tracker:** NOT_STARTED

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of
`plans/SC4_decisions_and_audit.md` reads APPROVED.)

## Goal
The two background operations: evening (background = reference white × the shot's shadow ratio, so shadows stay) behind
the set's remembered switch and a photo's override; and set extension (lights, stands and other walls outside the white
set replaced by the set's continuation), both inside the zone and under the audit.
**Not here:** pinning of the evening value at confirmation and the re-clean when the switch turns (SC6); filling beyond
the frame's edge (SC11); measuring the reference white from the wide plate (SC7: here it is a stored value with a
default);
the outline's editor (SC8).

## Read first
`docs/process/flow.md` §4, §4A, §6 · `master_plan_native.md` §3, §4.3–§4.8, §5 PC-3, PC-5 · book `10M` **MC-SR10 §2,
§3, §7**, **MC-SR8 §5**, **MC-SR11 §5**, MC-SR12 §2 · book `10L` SR6, SR13, SR14, SR15, SRS5, MC-SR6a, §Domain model
(`studio_sets`) · `crates/infra/src/imaging/studio/{pixels.rs, audit.rs}` (SC4),
`crates/core/src/mechanisms/studio_cleanup.rs`, `crates/core/src/services/studio.rs`.

## Files expected to change
`crates/core/src/mechanisms/studio_cleanup.rs` (`effective_evening`, the zone's background part),
`crates/core/src/domain/studio.rs`, `crates/core/src/services/studio.rs`,
`crates/infra/src/imaging/studio/{pixels.rs (`shadow_ratio`, `even_background`, `extend_set`), set_region.rs (new),
audit.rs}`, `crates/infra/src/sqlite/studio.rs`, `crates/integrations/src/develop/{jobs.rs, render.rs}`,
`apps/desktop/src-tauri/src/commands/studio.rs` (`studio_set_even_background`, `studio_set_reference_white`,
`studio_set_outline`, `cleanup_set_evening`), `apps/desktop/src-tauri/src/lib.rs`,
`apps/desktop/src/services/{bindings.ts, studio.ts}`, `apps/desktop/src/lib/query/readGuard.ts`,
`crates/testkit/src/fake_develop.rs` (`SyntheticScene::set_with_surroundings`),
`crates/testkit/tests/suite/native/{mod.rs, sc5_evening.rs}`, `docs/guide/02_architecture.md`.

## Core mechanisms (the only functions that may have unit tests)
`mechanisms::studio_cleanup::effective_evening(override, pinned, set_switch)`; in infra
`imaging::studio::pixels::{shadow_ratio, even_background, extend_set}` and `set_region::{find_set_region, carry}`.

## Tasks (in order)
1. `shadow_ratio` (§7, N14): luminance of photo ÷ a second-order surface fitted to the floor outside the masks, at
   analysis size, Gaussian σ = 4 px, clamped 0…1.2. This is the first build's only path: the wide plate is not used
   for `S`, and dividing by a registered per-shot plate is anticipated (10L SR17). Stored in the decision file.
2. Evening (10L SRS5): inside the background part of the zone (outside the Subject mask dilated by 0.5 % of the long
   edge), background = reference white × `S`. `studio_sets.even_background` (default off) and `reference_white`
   (default: the set's stored value, initially neutral white at linear 0.9); `photo_cleanup.even_override`.
   `effective_evening` = the override when set, else the set's switch (the pinned branch is SC6's).
3. Set region: `find_set_region` on the wide plate's analysis rendition (white, neutral, connected to the floor: one
   polygon); stored in `studio_sets.set_region` when the wide plate arrives; `studio_set_outline(points)` replaces it by
   the person's polygon (set revision + 1).
4. Carry (MC-SR8 §5): the outline is mapped into a photo by the wide plate's registration; when that is not
   `registered`, set extension does not run for the photo, and if the shot's preset has set extension on and the set
   has a wide plate, the reason `set_region_unknown` is recorded.
5. `extend_set` (10L MC-SR6a): background pixels outside the carried set region and outside the Subject mask dilated by
   0.5 % are replaced by the set's continuation (floor and wall extended by a fitted gradient plus matched noise seeded
   from the render key, with the shot's shadow ratio where it reaches). Runs when the shot's preset allows it (SR15:
   automatic), after evening, in §2's order.
6. The zone gains, for these two operations only, the background outside the dilated Subject mask (§3); the audit
   covers both.
7. Commands of the file list; each set-level change is a set revision (so the decision key changes). Guide.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| SC5·C1(a) | `shadow_ratio` (unit) | a floor with a linear brightness gradient and a soft shadow of factor 0.6 under the piece | `S` ≈ 0.6 in the shadow's core and ≈ 1.0 elsewhere (± 0.05): the fitted surface took the gradient; never above 1.2 | MC-SR10 §7 |
| SC5·C1(b) | the `studio_cleanup` job | C1(a)'s scene in a set whose wide plate registers to the photo; the same scene in a set without a wide plate | the two stored `S` fields are bit-equal (the wide plate is not used for `S`) | MC-SR10 §7 (N14), 10L SR17 |
| SC5·C2(a) | `TestApp` output render | a scene whose background falls off from 0.9 to 0.6 across the frame, with a shadow of factor 0.7; the set's Even background on | the background's luminance away from the shadow is uniform (max − min ≤ 2 % of the reference white); inside the shadow it is 0.7 × the reference white (± 3 %); the audit passes; `status = applied` | 10L SRS5, SR6, SR14, MC-SR10 §2 |
| SC5·C2(b) | same | the switch off, no override | byte-identical to the render before this phase's stage existed (clean-up result unchanged; with no roller: byte-identical to clean-up off) | 10L SR14, PC-3 |
| SC5·C2(c) | same | the switch on | every pixel of the piece (Subject mask minus rollers, not dilated) is bit-equal to the switch-off render | MC-SR10 §3, §6, 10L SR15 |
| SC5·C3 | `effective_evening` (unit) + `cleanup_set_evening`, one test per row | switch off, override none; switch on, override none; switch on, override `false`; switch off, override `true`; override cleared again (`null`) with switch on | off; on; off; on; on | MC-SR11 §5, 10L SR14 |
| SC5·C3(f) | `studio_set_even_background`, restart | the switch turned on, the app restarted | still on (`studio_get`) | 10L SR14 |
| SC5·C4(a) | `find_set_region` (unit) | a wide-plate scene: a white floor and wall, with a dark stand at the left and a grey wall at the right | one polygon covering the white area (IoU ≥ 0.9 with the drawn set) and excluding both | 10L MC-SR6a |
| SC5·C4(b) | `studio_set_outline` | a hand-drawn polygon | stored instead; the set's revision + 1; `studio_changed` | 10L MC-SR6a, MC-SR10 §1 |
| SC5·C5(a) | `TestApp` output render (`SyntheticScene::set_with_surroundings`, a textured floor so the wide plate registers) | a big piece with a stand and a coloured wall visible outside the set region; the preset's set extension on | no pixel of the stand's or the wall's colour remains outside the Subject mask; the replaced area continues the set's brightness (mean within 3 % of the adjacent set); the piece is bit-equal to the clean-up-off render; the audit passes | 10L SR13, SR15, MC-SR6a, M-SR6, M-SR11 |
| SC5·C5(b) | same | the preset's `set_extension` off | the stand and wall remain; nothing outside the roller zone changes | 10L §Domain model (`CleanupPreset`) |
| SC5·C5(c) | same, rendered twice; rendered after an exposure change | — | the two renders are byte-equal (noise seeded from the render key); after the change the render key and the noise seed differ and the decision key does not | MC-ND11 §3, MC-SR10 §1 |
| SC5·C6(a) | the `studio_cleanup` job | the wide plate does not register to the photo (a white-field pair); the shot's set extension on | set extension does not run; `status = check`, reasons hold `set_region_unknown` | MC-SR8 §5, MC-SR12 §2 |
| SC5·C6(b) | same | the set has no wide plate at all | set extension does not run; no reason is recorded for it | MC-SR8 §5 |
| SC5·C7(a) | `audit` | an `extend_set` result in which one pixel inside the Subject mask's 0.5 % dilation band was altered (planted) | the audit fails: `check` (`outside_zone`), clean-up dropped | MC-SR10 §3, §6, M-SR3 |

## Delegated choices (decide the smallest option; record under Assumptions)
- The second-order surface fit and the gradient-plus-noise continuation (deterministic; their versions are method
  versions).
- The thresholds of "white, neutral, connected to the floor" in `find_set_region` (the person corrects the outline).
- The stored form of `reference_white` (linear RGB triple).

## Manual try-out (owner; about 2 minutes; nothing on screen yet)
1. `cargo test -p psm-testkit --test suite -- native::sc5_evening::` — every line ends `ok`.

## Guide files
`docs/guide/02_architecture.md` (§Studio clean-up: shadow ratio, evening, the set region and its extension).

## Notes
- Projection: the zone's background part against the audit's checks (the piece's edge is protected by the dilation);
  C2(b)'s "byte-identical" against PC-3.
- M-SR6 (no light, stand or wall left, on ≥ 15 real big-piece shots) is the owner's judgement on the first studio day.
- On a plain white set the wide plate may not register (SC2's note): then set extension is off for those photos and
  they are marked Check clean-up; the day-1 try-out shows how often.
- N14 (2026-12-20): the shadow ratio's plate branch is anticipated with per-shot plates; C1(a) is now the fitted-surface
  row and C1(b) shows the wide plate is not used for it. The criteria count is unchanged.

## Review log
