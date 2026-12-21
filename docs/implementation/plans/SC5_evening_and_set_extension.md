---
phase: SC5_evening_and_set_extension
title: Evening and set extension — the shadow ratio, the remembered Even background switch with a photo's override, the set's outline on the wide plate carried to each photo, and what lies outside the set replaced by its continuation
difficulty: high
projection: done (r0 2026-12-21 AMENDMENTS_REQUIRED; L1–L29 folded in Amendments v2 by the orchestrator; L30 owner card 1 answered Yes (N17); no new round)
implementer: default
depends_on: [SC4_decisions_and_audit]
---
# SC5 — Evening and set extension (book `10M` MC-SR10 §2–§3, §7, MC-SR8 §5, MC-SR11 §5; `10L` SR13–SR15, SR17, SRS5, MC-SR6a; M-SR6, M-SR11; amended N14)

**Tracker:** APPROVED (2026-12-21, opus — re-review r2: APPROVED_WITH_NOTES; F1 and F2 resolved; sc5_evening 20/20, native:: + p01 246/246, clippy/fmt/typecheck green; 2 new notes to backlog)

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

## Amendments v2 (projection r0, 2026-12-21; orchestrator; these win over the text above where they differ)
Source: `handoffs/reviewer/handoff_SC5_evening_and_set_extension_projection_r0.md` (L1–L30, owner card 1). Every
proposed routing is accepted; the binding wording:

- **L1.** Files adds `crates/integrations/src/studio/mod.rs` (`decide_photo`, F7 status, `cleanup_render`, `plate_copy`),
  `crates/integrations/src/develop/mod.rs` (`render_with_cleanup`), `crates/core/src/ports/studio.rs`,
  `crates/testkit/tests/suite/native/sc4_decisions.rs` (L5), `crates/infra/src/media_store.rs` (L10),
  `crates/integrations/src/lib.rs` if needed, and `crates/testkit/src/fake_develop.rs` (L16).
- **L2.** `Decisions` gains a separate `background_zone` (analysis size) used only by evening and `extend_set`. Rebuild,
  shift and contact shadow keep `zone`. `FramePlan::exempt` = `zone` ∪ `background_zone` ∪ (when shifting, the piece's
  old and shifted area). C5(b)'s "roller zone" names `zone`.
- **L3.** `background_zone` is non-empty only when effective evening is on or set extension runs for the photo;
  otherwise empty and the audit is exactly SC4's.
- **L4.** `studio_set_outline`, `studio_set_reference_white` and the automatic outline (L13) bump `studio_sets.rev`;
  `studio_set_even_background` does **not** (it reaches keys only through `effective_evening`).
- **L5.** SC4·C7(a)'s fixture places the photo in a shot whose preset has `set_extension: false`
  (`TemplatesService::container_cleanup_set`), keeping its `Applied` assertion. Declared change to an approved test.
- **L6.** Luminance = Rec. 709 Y of the rendition **decoded to linear**. C1(a)/C2(a) state gradient levels and shadow
  factors in linear light.
- **L7.** One robust step: fit, drop pixels whose ratio < 0.9, refit once. C1(a)/C2(a)'s cast shadow covers ≤ 5 % of the
  floor. The order of the σ = 4 px blur (on Y or on the ratio) is delegated.
- **L8 (book SRS5 reading, "a flat-field division, not a replacement"; R-N6).** Evened pixel = frame pixel ×
  (reference-white Y ÷ F), F the fitted surface evaluated at the frame's size; the floor's grain and the photo's own
  exposure and white balance are kept. C2(a) adds: after exposure +1 EV the evened background's linear luminance doubles
  (± 3 %). A narrative "choice made for you".
- **L9.** The decision file holds `evening: bool` and `reference_white: [f64; 3]` as decided; `cleanup_render` reads
  nothing else from the set.
- **L10.** `S` is stored as a 16-bit PNG `cleanup-<key12>-shadow.png` (`S / 1.2 · 65535`); the JSON records its SHA-256, so
  `result_hash` covers it. C1(b) compares the two PNGs' decoded words.
- **L11.** `S` is computed always, at decision time, for every decided photo.
- **L12.** Outline points are fractions 0…1 of the wide plate's frame, at least 3, finite, within [0, 1], else
  `InvalidData`; refused without a current wide plate. Self-crossing is delegated.
- **L13.** `find_set_region` runs in `plate_copy` after the copy, on the plate's analysis rendition (made and stored
  there); it writes `set_region` and bumps `rev`. A new wide plate replaces any earlier outline (the old coordinates
  belong to the old plate); a narrative "choice made for you".
- **L14.** A registered wide plate with no outline (none found, or still copying) = set region unknown: no extension,
  and `set_region_unknown` under the same preset-and-plate condition.
- **L15.** The fit's domain is the floor outside the masks **and inside the carried set region** when there is one. In
  the replaced area `S` is never the pixel's own; it is carried from the set region's boundary (e.g. the nearest
  set-region pixel's `S` along the continuation) and applied only where it is < 1. The exact rule is delegated.
- **L16.** New fake builders, e.g. `SyntheticScene::lit_floor(gradient, shadow)` (linear gradient × shadow factor,
  optional neutral texture: tiles alternating 225/250, 28 px) and `set_with_surroundings`; for these scenes the fake
  mask is the piece colour only. C1(b)'s scene = C1(a)'s gradient and shadow over that neutral texture.
- **L17.** C2(a) measures linear Y after decoding the 16-bit output (as SC4's `output()`); thresholds relative to the
  reference white's Y (0.9).
- **L18.** C2(b): no roller → byte-identical to clean-up off (PC-3); with rollers → every pixel outside `zone` and the
  piece's areas is bit-equal to clean-up off.
- **L19.** `CleanupView` gains `even_override: Option<bool>` and `evening: bool` (effective). `cleanup_set_evening`
  writes the override and queues the photo's `studio_cleanup` job; a missing row → `NotFound`. C3's cases become
  C3(a)–(e), each asserting `effective_evening` and `cleanup_get().evening`.
- **L20.** C1(a) adds a bright patch outside the masks (ratio ≥ 1.4) and asserts `S = 1.2` there.
- **L21.** C4(a): the stand touches the frame's left edge; the grey wall is linear ≤ 0.35; the polygon has no holes.
- **L22.** C5(a): the fixture keeps stands and walls ≥ 1 % from the piece; the assertion reads "outside the dilated
  Subject mask"; "adjacent" = set-region pixels within 2 % of the long edge of the replaced area.
- **L23.** C5(c) asserts only render key ≠ and decision key = ("rendered twice" = two `render_now` calls).
- **L24.** C7(a): `audit` returns `Err(OutsideZone{x,y})` at the planted pixel (in the 0.5 % band, outside `zone`).
- **L25.** A task extends F7 and `Decisions::writes_pixels` so evening and set extension count as `applied`.
- **L26.** SC4's interim rule still enables clean-up per photo through the store (`cleanup_enable`) in SC5.
- **L27–L29 (delegated).** L27: `studio_set_reference_white` takes linear RGB, each finite and in (0, 1], else
  `InvalidData`; `rev + 1`; `studio_changed`; add it as a C4(b) case. L28: `effective_evening(over: Option<bool>,
  pinned: Option<bool>, switch: bool)`, `None` for pinned in SC5. L29: command rows tested in the suite through the
  service; `ne_tests.rs` only if a command adds logic.
- **L30 (owner card 1 → Yes, N17, 2026-12-21).** Evening also writes `zone ∧ ¬piece_now` (the rebuilt roller regions and
  the vacated strip; the protection the contact shadow already has); the 0.5 % ring around the piece stays protected.
  C2(a) adds: with rollers removed under a darker floor, the rebuilt roller regions' linear Y is within 3 % of the
  evened open floor.

## Review log
- **2026-12-21, codex, implement r1.** Built the fitted shadow field and its checked PNG, linear-light flat-field evening with set switch and photo override, automatic and manual set outlines, registration-based carry, deterministic set continuation, audit coverage, and desktop commands/bindings. Added one boundary test per criterion case and the two pure image-mechanism tests. Choices: a single robust refit with ratio blur, flood-connected neutral set finding, scanline polygon carry, adjacent-floor continuation with seeded grain and carried shadow, and linear RGB reference-white storage. The test fake now removes its default sharpening offset so C2(a) can compare exact linear-light white. Deviations: bumped `DEVELOP_ENGINE_VERSION` in `crates/apple-engine/src/lib.rs` as PC-5 requires, and added SQLite `even_override` migration; both sit outside the original file list. The set switch does not bump set revision; effective evening enters the decision key. Full closing-gate stamp is in the implementer handoff.
- **2026-12-21, claude opus (runner fallback after Codex went out of usage), implement r1 continued.** The Codex session had committed the phase (`f5ef787b`) and stopped BLOCKED only because its sandbox could not run the Core Image tests. Checked the build against the criteria and amendments; added the missing L30 assertion as its own C2(a) test (`sc5_c2a_rebuilt_rollers_are_evened_with_the_floor`: rollers removed on a floor at linear 0.7, Even background on → rebuilt roller pixels within 3 % of the evened open floor, `applied`). Ran the full closing gate on the dev Mac outside the sandbox; stamp in the handoff. The gate showed two regressions from r1, both fixed in test code: the fake engine's changed sharpening offset broke the approved NE16·C7(b) (restored; SC5's exact-white checks set the photo's sharpening radius to its minimum instead), and P01's schema test lacked the new `photo_cleanup.even_override` column (added). No production code changed in this continuation.
- **2026-12-21, opus, review r1: CHANGES_REQUESTED.**
  - **Verified.** The perimeter equals the declared files. Re-run on this tree: `sc5_evening` 19/19, infra SC5 units
    2/2, `native::` + `p01` 245/245, clippy, fmt and typecheck all green. Read correct against the amendments: L2–L4,
    L6–L15, L19, L25, L27, L28 and L30. Every row's test is able to fail except C1(b).
  - **F1 (B1, production).** `pixels.rs::extend_set` multiplies the continuation by the pre-evening surface ratio
    `F(t)/F(s)`. With Even background on, the replaced area falls off again: on a 0.9 → 0.6 floor the probe measured
    0.89 → 0.73 against an evened set at ~0.9. This breaks C5(a) ("continues the set's brightness, ±3 %") and
    MC-SR10 §2 / SRS5. Fix: when evening is on, do not apply that factor. Add a C5(a) case with evening on over a
    falling floor.
  - **F2 (B2, production/test).** C1(b)'s plate is `Unregistrable` (the photo is `check`, `set_region_unknown`), so the
    row's input "wide plate registers" is not met and the test cannot fail. Fix: use a registering fixture whose
    outline covers the floor, assert `Registered`, then compare.
  - **Notes.** Five, written to the backlog.
- **2026-12-21, claude opus, fix 1 (round 2).**
  - **F1 (production).** `pixels.rs::extend_set` now takes the floor surface as `Option`. `apply_decisions` passes
    `None` when `decisions.evening` is on. The continuation of an evened set then takes no `F(t)/F(s)` factor and
    stays at reference white × the carried S. With evening off, it still follows the fitted floor. New test
    `sc5_c5a_evened_set_continues_without_the_fall_off`: C5(a)'s set with surroundings on a floor falling from 0.9 to
    0.6, with Even background on. The replaced area (460–640, and its far band 610–640) is within 3 % of the adjacent
    evened set (447–460), `applied`. Against the old call site the same test fails: replaced 0.83, set 0.92.
  - **F2 (test).** C1(b)'s scene is now `lit_floor(0.9 → 0.7, shadow 0.6, tiles)` plus the feature squares
    (`SyntheticScene::with_features`, split out of `set_with_surroundings` together with `with_surroundings`; existing
    scenes unchanged). The scene has no stand or wall. The test asserts `Registered`, a carried `set_region` that
    covers every pixel of the photo, and bit-equal S words.
  - **Divergence (F2).** The outline that covers the floor is set by `studio_set_outline` to the whole frame. The
    automatically found outline cannot cover it: `find_set_region` closes its first and last rows on a slant (left
    points at `y/h`, right points at `(y+1)/h`). The carried region therefore misses half of row 0 and half of the
    last row, and row 0 is a fit sample, so the words differed. A photo framed 1 % closer, or 1 px lower, than the
    plate did not register with this sparse scene (13 and 29 inliers against the 40 required). `set_region.rs` is
    outside this fix's perimeter. The slant is an observation for the backlog.
- **2026-12-21, opus, re-review r2: APPROVED_WITH_NOTES.**
  - **Perimeter.** `git show --stat 89619f16`: `pixels.rs`, `fake_develop.rs`, `sc5_evening.rs` and this plan
    (Tracker line + Review log only), all within F1/F2's allowed files. Nothing else changed since.
  - **Checks (this tree).** `sc5_evening` 20/20; `psm-infra --lib` 31/31; `native::` + `p01_storage_identity::`
    246/246; clippy `-D warnings`, fmt `--check` and `npm run typecheck` exit 0.
  - **F1 resolved.** `apply_decisions` passes `None` for the surface when `decisions.evening`; `extend_set`'s
    fall-off is then 1, so an evened edge (ref × S) continues as ref × S (value / ratio × min(ratio, 1.1)). With
    evening off the `F(t)/F(s)` factor is the same expression as before, so C5(a)–(c) are unchanged. The new
    `sc5_c5a_evened_set_continues_without_the_fall_off` (0.9 → 0.6 floor, Even on, far band 610–640 ±3 % of the
    adjacent evened set) is the case r1's probe measured failing (0.73 vs 0.93), so it can fail.
  - **F2 resolved, divergence sound.** C1(b) now asserts `Registered`, a carried `set_region` covering every pixel, and
    bit-equal S words. The whole-frame outline is set through `studio_set_outline` (the product's own person-outline
    path, C4(b)) instead of the automatic one; the row's input ("a wide plate that registers") holds. A build that
    divided by the registered plate would cancel the feature squares and tiles in S and break bit-equality.
  - **`fake_develop` split.** `set_with_surroundings` = `lit_floor` → features → stand → wall → piece, the same order
    as before; its callers are unchanged.
  - **Notes.** Two new, to the backlog (the `find_set_region` row slant; an evened continuation sampling un-evened
    ring pixels when the piece is near the set's edge). Guide §Studio clean-up is not stale (it does not describe
    the fall-off).
