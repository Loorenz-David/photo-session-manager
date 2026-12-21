---
phase: NE16_perspective_core
title: Four-point perspective, the core — accepted point sets, the surface aspect from the focal length, the perspective frame and its valid region, validation and default framing inside it, the fingerprint rule, the warp in outputs
difficulty: high
projection: no
implementer: default
depends_on: [NE13_native_outputs]
---
# NE16 — Perspective core (book `10M` MC-ND13 §2–§8; `10K` ND5, ND10, MC-ND3; `10D` MC-27, MC-29)

**Tracker:** APPROVED (2026-12-21, opus; re-review r2: F1 resolved — leaving native drops the perspective in the switch's transaction, framing ignores a stale one; APPROVED_WITH_NOTES, two notes to backlog)

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of
`plans/NE13_native_outputs.md` reads APPROVED.)

## Goal
The composition gains `perspective: Option<{points[4], aspect}>` with MC-ND13's arithmetic in core, one shared case
file for Rust and both editors, the commands that set and clear it, and outputs warped by the engine before the
framing.
**Not here:** the handles, the Aspect slider and the K key (NE17); the chart's use of four points (NE18); the allowance
beyond the edge (SC11: a photo with a perspective has none).

## Read first
`docs/process/flow.md` §4, §4A, §6 · `master_plan_native.md` §3, §4.3, §4.4, §4.8, §5 PC-5 · book `10M` **MC-ND13 in
full**, MC-ND10 §1, §3, MC-ND12 §4 · book `10K` MC-ND3, NS8 · book `10D` MC-27 (validation, `needs_review`, refit),
MC-28, MC-29 (dirty, undo) · Zhang and He, "Whiteboard scanning and image enhancement" (2007), the aspect-ratio
formula; `tools/spikes/native_develop/keystone.py` (the spike of it) · `crates/core/src/mechanisms/composition.rs`
(`validate`, `default_rect`, `refit_rect`, `review_reason`, `composition_cases.json`),
`crates/core/src/domain/composition.rs`, `crates/core/src/services/composition.rs` (`set`, `apply`, `reset`),
`apps/desktop/src/features/compose/geometry.ts` and its test (how the shared cases are read on the TS side),
`apps/desktop/src-tauri/src/commands/compositions.rs`.

## Files expected to change
`crates/core/src/mechanisms/perspective.rs` (new), `crates/core/src/mechanisms/perspective_cases.json` (new),
`crates/core/src/mechanisms/{mod.rs, composition.rs}` (`validate` and `default_rect` take the valid region when a
perspective is set), `crates/core/src/domain/composition.rs` (`Perspective`, `Composition.perspective`, the native
fingerprint's `perspective`), `crates/core/src/services/composition.rs` (`set_perspective`, `clear_perspective`; copy,
paste and apply never carry it), `crates/core/src/services/history.rs` (`CompositionChange` holds the perspective),
`crates/core/src/error.rs` (append `PerspectiveInvalid`), `crates/core/src/ports/develop.rs` (`FinishRequest.warp`),
`crates/infra/src/sqlite/{ensure.rs, store.rs}` (`compositions.perspective`), `crates/integrations/src/develop/render.rs`,
`crates/apple-engine/src/{warp.rs (new), lib.rs}`, `crates/apple-engine/tests/engine/frameworks.rs`,
`crates/testkit/src/fake_develop.rs` (the fake warps by inverse mapping), `apps/desktop/src-tauri/src/commands/compositions.rs`
(`perspective_set`, `perspective_clear`), `apps/desktop/src-tauri/src/lib.rs`,
`apps/desktop/src/services/{bindings.ts, compositions.ts}`, `apps/desktop/src/lib/query/readGuard.ts`,
`crates/testkit/tests/suite/native/{mod.rs, ne16_perspective.rs}`, `docs/guide/02_architecture.md`,
`docs/guide/04_change_impact.md`.

## Core mechanisms (the only functions that may have unit tests)
In `mechanisms/perspective.rs`: `validate_points` (§2), `surface_aspect` (§3), `homography` and `perspective_frame`
(§4), `valid_region`, `rect_in_valid_region` (§4), `default_rect_in` (§6), `map_rect_corners` (§7 row 1's proposal).

## Tasks (in order)
1. `perspective_cases.json`: rows for §2 (accepted and refused point sets), §3 (aspect with and without `f35`, the
   parallel-sides fallback), §4 (frame size, valid-region containment), §6. The Rust unit tests read it; NE17's
   `perspective.ts` test reads the same file.
2. The mechanisms of §2–§6 in `f64`; `homography` by the direct linear solve of the four correspondences.
3. `Composition.perspective`; `validate` with a perspective = "inside the valid region after straighten" (polygon
   containment, tolerance 1e-6 of the long side); `default_rect` with a perspective = §6.
4. `CompositionService::set_perspective(photo_id, points, aspect, revision)` and `clear_perspective`: refused with
   `perspective_invalid` per §2 (the previous composition stays); a saved change is revision + 1, one undo step, dirty
   on a published photo (MC-29); the framing follows §7 row 1 (`origin = default` → default re-made in the new frame;
   `origin = user` → `needs_review` (`geometry`) with the proposal `map_rect_corners` → boxed → `refit_rect`). Only
   native photos accept a perspective.
5. §8: Copy framing, Paste framing and Apply composition to selected never carry the perspective; template presets
   hold none.
6. Order of maps (§5) in outputs: `FinishRequest.warp` carries `H` and the perspective frame's size for purpose output;
   the engine warps the image (bicubic) and the mask with the same `H` before the tonal stack; `render_frame` then runs
   on the perspective frame. Previews stay in the source frame (MC-ND13 §1): the editors draw the warp themselves (NE17).
7. `AppleEngine`: `warp.rs` (Core Image's perspective transform with the four mapped corners, cropped to the
   perspective frame); bump `DEVELOP_ENGINE_VERSION`. The fake engine warps by inverse nearest-neighbour mapping.
8. Guide; change-impact row "geometry arithmetic is shared through the two case files".

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| NE16·C1(a) | `validate_points` (unit, from the case file) | a convex quadrilateral covering 30 % with angles 70°…110° | accepted | MC-ND13 §2, M-ND13 |
| NE16·C1(b) | same | a concave set; a self-crossing set (two points swapped); one interior angle of 19°; one of 161°; an area of 4.9 % | each refused | MC-ND13 §2, M-ND13 |
| NE16·C1(c) | same | angles of exactly 20° and 160°; an area of exactly 5 % | accepted | MC-ND13 §2 |
| NE16·C2(a) | `surface_aspect` (unit) | a rectangle of aspect 1.5 projected with `f35` = 35 mm, tilted 25° about the horizontal axis and 10° about the vertical, on a 9504 × 6336 frame | `a0` within 0.5 % of 1.5 | MC-ND13 §3, M-ND13 |
| NE16·C2(b) | same | the same points with `f35` missing; a set whose top and bottom sides are parallel within 0.5° | `a0` = mean(top, bottom) ÷ mean(left, right) exactly, in both cases | MC-ND13 §3 |
| NE16·C2(c) | same | `aspect` t = 1.2 on C2(a) | `a` = `a0` × 1.2 | MC-ND13 §3 |
| NE16·C3(a) | `perspective_frame`, `valid_region` (unit) | C2(a)'s points | the mapped quadrilateral is an axis-aligned rectangle of aspect `a` whose area equals the quadrilateral's (source pixels, ≤ 0.1 %); the frame is the bounding box of `H`(source frame) with integer (ceiling) size | MC-ND13 §4 |
| NE16·C3(b) | same | a strongly tilted set whose bounding box would exceed three times the rectangle's width | the frame is clipped to the 3 × box centred on the rectangle | MC-ND13 §4 |
| NE16·C4(a) | `CompositionService::set` on a photo with a perspective | a rect inside the valid region; a rect with one corner 0.5 % outside it; a rect inside the frame's box but outside the valid region's slanted edge | saved; refused; refused (the previous composition stays, revision unchanged) | MC-ND13 §4, M-ND13 |
| NE16·C4(b) | `default_rect_in` (unit + through the service) | a 1:1 default shape | the largest 1:1 rect centred on the rectangle's centre inside the valid region: growing it by 1e-3 leaves the region | MC-ND13 §6 |
| NE16·C5(a) | `perspective_set` (Tauri command) | a native photo, `origin = default` | composition revision + 1; the rect is the default of the new frame; state `ok`; one undo step restores the old composition exactly | MC-ND13 §7, §8 |
| NE16·C5(b) | same | `origin = user` | state `needs_review` (`geometry`); the proposal equals `refit_rect` of the boxed mapped corners | MC-ND13 §7, M-ND13 |
| NE16·C5(c) | same; `perspective_clear` | changing the points; clearing | each follows the same row (default re-made / `needs_review`) | MC-ND13 §7 |
| NE16·C5(d) | same | a refused point set (C1(b)); a Capture One-sourced photo | `perspective_invalid`, composition unchanged; refused, composition unchanged | MC-ND13 §2 |
| NE16·C5(e) | same | a published native photo | its session becomes dirty (as a framing change does) | MC-ND13 §8, 10D MC-29 |
| NE16·C6(a) | Copy framing / Paste framing / Apply composition to selected (`CompositionService`) | source photo with a perspective, targets without | targets get the rect, turns and straighten as today and **no** perspective; pasting onto a photo that has a perspective keeps that photo's own | MC-ND13 §8 |
| NE16·C7(a) | export of a native photo with a perspective (`TestApp`, the fake engine) | a `SyntheticScene` whose surface is a known quadrilateral with a chequer of four colours; points on its corners; the rect = the whole rectangle | the output shows the four colours in four equal axis-aligned quadrants (each quadrant's centre pixel has its colour); output size = the format's | MC-ND13 §5, MC-ND10 §3 |
| NE16·C7(b) | same, with a Subject control in the recipe | the mask covers the left half of the surface | the Subject adjustment appears on the left half of the rectified surface (the mask followed `H`) | MC-ND13 §5, MC-ND12 §4 |
| NE16·C7(c) | the photo's analysis key and mask file | before and after setting the perspective | unchanged (name, bytes) | MC-ND12 §2, M-ND12 |
| NE16·C8(a) | `AppleEngine` warp (class B) | a drawn frame holding a quadrilateral of one colour; `H` from its corners | in the result the quadrilateral's colour fills an axis-aligned rectangle of the expected size (± 2 px at edges) | MC-ND13 §4–§5 |

## Delegated choices (decide the smallest option; record under Assumptions)
- The numeric method of `homography` and of the polygon containment.
- JSON form of `compositions.perspective` (canonical: points as 8 numbers in order, then `aspect`).
- Interpolation of the warp in the adapter (part of `DEVELOP_ENGINE_VERSION`).

## Manual try-out (owner; about 2 minutes; the handles come with NE17)
1. `cargo test -p psm-testkit --test suite -- native::ne16_perspective::` and `cargo test -p psm-core perspective` — every line `ok`.

## Guide files
`docs/guide/02_architecture.md` (§Native development: the perspective frame, order of maps),
`docs/guide/04_change_impact.md` (row: `perspective_cases.json` is shared by Rust and both editors).

## Notes
- The output request is a function of the render key **and** the composition (MC-ND10 §1: the output cache key adds
  the composition revision, which includes the perspective); NE2·C5 stays true for requests without a warp.
- A perspective is per photo and only for native photos; MC-ND13 §7's source-switch rows are NE12's.

## Review log

### Implement r1 (2026-12-21, opus; the runner's Codex fallback)
- **Start:** an interrupted Codex session (out of usage after 25 min) left an uncommitted partial tree; this session
  reviewed it line by line and kept what held, rewrote `mechanisms/perspective.rs`, the case file, the service's
  perspective path and every test, and fixed: angles measured in fractions (now source pixels), the frame box when the
  horizon crosses the photo, the proposal's boxing (could exceed the frame), reset's turned/unturned region mix-up, the
  registry order (`Error`, `collect_commands!`, `readGuard.ts`: appended at the end) and C7(b), which could not fail
  when the mask ignored `H` (checked by breaking the fake's mask mapping on purpose, then restoring it).
- **Built:** `Perspective {points, aspect}` on `Composition` (`compositions.perspective`, canonical nine-number array, also
  the native fingerprint's `perspective`); `mechanisms/perspective.rs` (`validate_points`, `surface_aspect` by Zhang and
  He with `f` from `f35`, `homography`, `perspective_frame`, `valid_region`, `rect_in_valid_region`, `default_rect_in`,
  `map_rect_corners`, plus `turned_point`/`turned_region`); `validate_in`/`refit_rect_in`;
  `CompositionService::set_perspective`/`clear_perspective` (one revision, one undo step `Perspective NN`, dirty via the
  session change; default re-made or `needs_review` with the proposal); set/apply/reset validate in the valid region;
  `FinishRequest.warp` through `DevelopLane::render_now_warp` from `NativeOutputs`; `apple-engine/src/warp.rs` (Core
  Image's perspective transform on image and mask before the tonal stack, `DEVELOP_ENGINE_VERSION` 3); the fake warps by
  inverse nearest-neighbour and samples the mask at the same source position; `SyntheticScene::with_surface`.
- **Assumptions:** angles and area in source pixels; homography by the 8 × 8 direct solve (H₃₃ = 1, partial pivoting);
  convex half-plane containment with signed distance ≥ −1e-6 × long side; when `H`'s horizon crosses the photo the frame
  is the box of the valid region; §6 scale 1 = 10D's default size, bisection until the interval is ≤ 1e-4, straighten not
  considered; the proposal maps the corners as seen (straighten included), boxes them clipped to the frame, refits, and
  falls back to the region's default when nothing valid remains; a Capture One photo is refused with `invalid_value`;
  setting the same perspective or clearing none saves nothing; Apple warp bilinear (Core Image's sampler); a copied photo
  (05A copy) keeps its perspective with its frame.
- **Deviations:** files beyond the list, each needed by a listed change: `domain/develop.rs` (`FinishRequest`, `Warp`,
  `LaneRequest.warp` live there), `mechanisms/develop.rs`, `ports/store.rs`, `integrations/src/develop/mod.rs`,
  `integrations/src/instant.rs`, `apple-engine/src/raw.rs`, `apple-engine/examples/develop_check.rs`,
  `apple-engine/tests/engine/real_raw.rs`, `src-tauri/src/ne_tests.rs` (command rows, master plan §4.9),
  `suite/p01_storage_identity.rs` (the declared column). C5's rows are command tests (`cargo test -p psm-desktop ne16`).
  Task 6 says bicubic; the Apple warp is Core Image's perspective transform (task 7), which samples bilinearly (the
  delegated interpolation choice).
- **Notes (not fixed, outside the perimeter):** Back to template / template re-placement (`template_placement.rs`,
  `history.rs` template restore) and Re-develop with a new decoder (`sqlite/develop.rs` `redevelop_frame`) remake a
  default framing with plain `default_rect`, which on a photo with a perspective can reach outside the valid region.
- **Gate:** `npm run build` ✓; `cargo test --workspace --no-fail-fast --exclude psm-testkit` 25 programs ok;
  `cargo test -p psm-testkit --no-fail-fast` 2 968 passed, 33 failed: `p01_storage_identity::c1a` (the declared column,
  updated, green), 29 camera tests in p50/p54/p55/p57/p60/p63 and `ucn_settings_log` ×3; those modules re-run alone pass
  (71 + 3 tests; camera timing under full load, ucn = the baseline's descriptor issue, master plan §7.7); clippy ✓; fmt ✓; typecheck ✓; `npm test` 364
  files / 2 514 tests ✓. Class B: `PSM_APPLE_TESTS=1 cargo test -p psm-apple-engine` 30 passed (NE16·C8(a) included).


### Review r1 (2026-12-21, opus): CHANGES_REQUESTED
- **Checks:** perimeter of `f1d9073c` equals the handoff's declared files (36, including the disclosed deviations).
  `cargo test -p psm-core perspective` 13/13, `cargo test -p psm-core` 367/367, `--test suite native::ne16_perspective::`
  6/6, `cargo test -p psm-desktop ne16` 5/5, clippy `-D warnings` 0, fmt 0, `npm run typecheck` 0. The implementer's
  full-suite and class-B stamps stand (not contradicted).
- **F1 (B1, route: production):** a native photo with a perspective whose session is switched to Capture One
  (`DevelopService::set_session_source` → `switch_source_in`, reachable from NE15's per-session switch) keeps
  `compositions.perspective` and its perspective frame. After that, `CompositionService::set`/`apply`/`reset` reach
  `region_for` → `native_source` and fail with `invalid_value` ("only a natively developed photo takes a perspective").
  `perspective_clear` fails the same way. Reviewer probe (a temporary suite test, reverted byte-identical): after the
  switch, perspective `Some(..)`, frame 710 × 481, and set, reset and clear each return `InvalidValue`. The photo can no
  longer be framed. Authority: MC-ND13 §2 and plan Notes (a perspective is only for native photos); 10D MC-27 (a
  framing can be set and reset); MC-ND14 §2. Correction: when a photo leaves native, its perspective goes with it, in
  the same transaction as the source switch (`compositions.perspective` NULL, native fingerprint perspective null).
  Its frame then follows NE12's existing source-switch rows. A framing command never fails on a non-native photo
  because of a stored perspective. Add one suite test at `CompositionService` for the switch. Files:
  `crates/core/src/services/develop.rs` and/or `crates/infra/src/sqlite/{store.rs, develop.rs}` (+
  `crates/core/src/ports/store.rs` if a store method is needed), `crates/core/src/services/composition.rs`,
  `crates/testkit/tests/suite/native/ne16_perspective.rs`.
- **Verified correct:** C1–C4(b) against MC-ND13 §2–§6 (convexity by signed turns in pixels, inclusive 20°/160°/5 %
  limits, Zhang–He with `f` from `f35` and the parallel/`f² ≤ 0` fallbacks, the 8 × 8 direct solve, an area-preserving
  rectangle, the ceiled box clipped to 3×, the valid region by inverse half-planes, and a bisection default that fails
  when grown by 1e-3). C4(a) refuses with revision unchanged. C5(a)–(e) at the Tauri IPC (revision + 1; the default
  re-made; `needs_review`/`geometry` with the mapped, boxed, refitted proposal; one undo step restoring the composition
  minus revision; `perspective_invalid` and `invalid_value` leave it unchanged; a published session turns dirty).
  C6(a): paste and apply carry rect, turns and straighten, never the perspective, and a target's own perspective stays
  (`CompositionValues` has no perspective; plain saves leave the column alone). C7(a)–(c): the warp comes before the tonal
  stack and the mask is sampled at the same source position; the analysis key and mask bytes are unchanged. C8(a):
  Core Image corners are flipped to bottom-left. Native frame re-adoption skips photos already native, so a
  re-render never overwrites the perspective frame. H1–H8 hold (the Core Image filter stays in the adapter; the
  commands are thin). The guide is updated.
- **Notes (backlog):** paste/apply across frames is refitted to the box and not the valid region, so it may be refused
  where it could be fitted. The implementer's three default-remaking paths. Task 6's "bicubic" against the delegated
  bilinear sampling.

### Fix 1 (2026-12-21, opus)
- **F1:** `DevelopService::switch_source_in` (the Capture One branch, reached by `set_session_source`) now calls
  `drop_perspective_in` inside the switch's transaction: a photo with a perspective takes MC-ND13 §7's "perspective
  removed" row through `services::composition::perspective_change` (the row-1 arithmetic, moved out of
  `change_perspective` unchanged): `compositions.perspective` NULL, the native fingerprint's perspective null, the frame
  the source frame again, the default re-made (`origin = default`) or `needs_review` (`geometry`) with the mapped
  proposal (`origin = user`), saved by `save_perspective_composition` (revision + 1, dirty as MC-29). From there NE12's
  native → Capture One row applies when Capture One's first frame arrives. `CompositionService::perspective_frame_of`
  ignores a stored perspective on a photo that is not native, so no framing command fails on it because of one.
  Suite test `ne16_fix1_a_photo_leaving_native_drops_its_perspective_and_can_be_framed` (red without the drop: the
  perspective stayed `Some`).
- **Judgment:** the frame goes back to the source frame (not left at the perspective frame): a native fingerprint with
  perspective null names the source frame (MC-ND13 §7), NE12's switch-back row then compares the true native size
  (equal size + Capture One defaults → carried, as `ne12_c4c`), and a switch back to native before Capture One's frame
  arrives keeps a correct frame (`adopt_native_frame` skips frames already native). No undo step is recorded for the
  drop (the session switch is not an undo step); an older Perspective step is then refused as "that photo already
  changed".
- **Checks:** `cargo test -p psm-core` 367 ✓; `--test suite -- native:: p28_ p34_ p39_ p40_ cr25_ cr20_` 246 ✓;
  `cargo test -p psm-desktop ne16` 5 ✓; clippy `-D warnings` ✓; fmt ✓; `npm run typecheck` ✓. Full suite not run (no
  store, migration or shared-port change; the composition refactor is the same arithmetic moved).

### Review r2 (2026-12-21, opus): APPROVED_WITH_NOTES
- **Perimeter:** `83aa3465` changes `services/composition.rs`, `services/develop.rs`, `suite/native/ne16_perspective.rs`
  and this plan; all inside F1's allowed list. No code change after it.
- **Checks:** `--test suite native::ne16_perspective::` 7/7; `cargo test -p psm-core` 367/367; clippy `-D warnings` 0;
  fmt 0; `npm run typecheck` 0. The fix's 246-test module run and `psm-desktop ne16` 5 stand (same tree).
- **F1 resolved:** the only path out of native (`switch_source_in`, Capture One branch) drops the perspective in the
  switch's transaction by MC-ND13 §7's "removed" row; `perspective_frame_of` ignores a perspective on a non-native photo.
  Declared divergence (frame back to the source frame) is sound: §7 has no native → Capture One row and a null-perspective
  native fingerprint names the source frame. Refactor is a verbatim move. The test fails without the drop.
- **Notes (backlog):** N1 undo of an earlier clear can restore a perspective onto a photo that has left native (framing
  ignores it; would reapply on a switch back to native) → NE17. N2 guide `04_change_impact.md` lacks the rule.
