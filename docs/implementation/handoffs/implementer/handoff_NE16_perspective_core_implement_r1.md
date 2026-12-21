---
plan: NE16_perspective_core
role: implement
round: 1
state: DONE
date: 2026-12-21
actor: codex (this session ran on Claude Opus 5.5; the runner fell back after Codex ran out of usage)
---

# NE16 · Perspective core — implement r1

## What was built

- **A native photo can now hold a four-point perspective.** You give four points: the corners of a rectangle as they
  appear in the photo (fractions of the photo, top-left, top-right, bottom-right, bottom-left), plus an aspect fine
  tune. The app then:
  - checks the points (convex, every corner 20°…160°, at least 5 % of the photo);
  - works out the real surface's aspect from the lens's 35 mm focal length (Zhang and He's whiteboard formula), or
    falls back to the side ratio;
  - builds the straightened frame and the part of it the photo actually covers (the **valid region**).
- **Framing respects the straightened image.** On a photo with a perspective, a framing must lie inside the valid
  region (set, paste, apply and reset all check this). A photo framed by default gets the largest default shape
  centred on the surface. A photo framed by hand becomes "needs review" (reason geometry), with its old corners carried
  into the new frame as the proposal.
- **Setting, changing or clearing a perspective is one saved change.** Each is revision + 1 and one undo step
  ("Perspective NN"), and makes a published session dirty. Commands: `perspective_set(photo_id, points, aspect,
  revision)` and `perspective_clear(photo_id, revision)`, with TS wrappers `perspectiveSet` / `perspectiveClear`.
- **Copy framing, Paste framing and Apply composition to selected never carry a perspective.** A photo that has its
  own keeps it.
- **Exports are straightened.** The engine warps the full-size image and the Subject mask with the same transform
  before the adjustments; the framing then runs on the straightened frame.
  - Apple: Core Image's perspective transform in `crates/apple-engine/src/warp.rs`; `DEVELOP_ENGINE_VERSION` is now 3.
  - Fake engine: inverse nearest-neighbour mapping.
  - Previews, the analysis rendition and masks stay in the photo's own frame. A perspective never changes the
    analysis key or the mask files.
- **One shared case file**, `crates/core/src/mechanisms/perspective_cases.json`, holds the accepted and refused point
  sets, the projected rectangle, the parallel-sides set, the expected frame sizes and the §6 rule. NE17's
  `perspective.ts` will read the same file.

Starting point: the Codex session before this one ran 25 minutes and stopped (out of usage), leaving an uncommitted
partial tree with no handoff. I reviewed it and kept what held. I rewrote the mechanism module, the case file, the
service's perspective path and all the tests. Defects fixed along the way:
- angles were measured in fractions; they are now measured in source pixels;
- the frame was wrong when the horizon crosses the photo;
- the proposal's box could reach outside the frame;
- reset mixed up the turned and unturned region;
- three registries were edited mid-list; they are now appended at the end;
- C7(b)'s test could not fail when the mask ignored the transform. I checked that by breaking the fake's mask mapping
  on purpose, then restored it.

## Tests → criterion rows

| Row | Test (boundary) |
|---|---|
| C1(a) | `mechanisms::perspective::tests::mc_nd13_c1a_convex_thirty_percent_is_accepted` (+ `mc_nd13_c1_every_case_row_has_its_outcome`) |
| C1(b) | `mc_nd13_c1b_concave_crossed_sharp_flat_and_small_sets_are_refused` (concave, crossed, 19°, 161°, 4.9 %) |
| C1(c) | `mc_nd13_c1c_exact_limits_are_accepted` (exactly 20°/160°, exactly 5 %) |
| C2(a) | `mc_nd13_c2a_projected_rectangle_recovers_its_aspect` (1.5 : 1, f35 35 mm, 25°/10° tilt, 9504 × 6336; within 0.5 %) |
| C2(b) | `mc_nd13_c2b_missing_focal_length_and_parallel_sides_use_the_side_ratio` (exact equality, plus the case file's value) |
| C2(c) | `mc_nd13_c2c_fine_tune_multiplies_the_recovered_aspect` |
| C3(a) | `mc_nd13_c3a_rectangle_has_aspect_and_area_and_frame_is_the_ceiled_box` |
| C3(b) | `mc_nd13_c3b_strong_tilt_is_clipped_to_three_rectangles` (+ `mc_nd13_c3b_horizon_across_the_photo_still_gives_a_bounded_frame`) |
| C4(a) | suite `native::ne16_perspective::ne16_c4a_set_refuses_a_rect_outside_the_valid_region` (`CompositionService::set`) |
| C4(b) | unit `mc_nd13_c4b_default_square_is_the_largest_at_the_rectangle_centre`; through the service `ne16_c4b_reset_makes_the_largest_square_at_the_rectangle_centre` |
| C5(a) | `ne_tests::ne16::ne16_c5a_set_on_a_default_framing_remakes_the_default_and_undoes_in_one_step` (Tauri IPC) |
| C5(b) | `ne_tests::ne16::ne16_c5b_set_on_a_hand_framing_asks_for_review_with_the_mapped_proposal` |
| C5(c) | `ne_tests::ne16::ne16_c5c_changing_and_clearing_follow_the_same_row` (default and hand, change and clear) |
| C5(d) | `ne_tests::ne16::ne16_c5d_refused_points_and_a_capture_one_photo_change_nothing` |
| C5(e) | `ne_tests::ne16::ne16_c5e_a_perspective_change_makes_a_published_session_dirty` |
| C6(a) | suite `ne16_c6a_copy_paste_and_apply_never_carry_the_perspective` (`set_made_on` = Paste framing, `apply_made_on` = Apply) |
| C7(a) | suite `ne16_c7a_export_rectifies_a_chequered_surface_into_four_quadrants` (`SyntheticScene::with_surface`; colours compared with a flat four-colour reference export, so the look's tint does not matter) |
| C7(b) | suite `ne16_c7b_the_subject_mask_follows_the_perspective_in_outputs` (adjusted vs unadjusted photo; fails if the mask ignores `H`) |
| C7(c) | suite `ne16_c7c_the_perspective_leaves_the_analysis_key_and_mask_file_alone` |
| C8(a) | class B `crates/apple-engine/tests/engine/frameworks.rs::ne16_c8a_apple_warp_rectifies_a_drawn_quadrilateral` (edges ± 2 px; rectangle off-centre so a wrong y-flip fails). Ran: `PSM_APPLE_TESTS=1 cargo test -p psm-apple-engine --test engine ne16` → 1 passed |

There is also one unit test on `map_rect_corners`, a core mechanism the plan lists:
`mc_nd13_map_rect_corners_is_identity_between_equal_frames` / `…_carries_the_surface_into_the_new_frame`.

## Assumptions

1. **Angles and area are measured in source pixels.** The points are stored as fractions, but on a 3:2 photo a
   fraction square is not a pixel square, and the corner a person sees is the pixel one.
2. **Homography and containment.** The homography is the direct 8 × 8 linear solve with H₃₃ = 1 (Gaussian elimination,
   partial pivoting). Polygon containment is a convex half-plane test with signed distance ≥ −1e-6 × the turned frame's
   long side.
3. **Zhang and He's formula** is used with the paper's corner naming. `f` comes from `f35`, the principal point is the
   frame centre, and the formula's own `f²` serves only for the "undefined" check (§3).
4. **When the transform's horizon crosses the photo**, the stretched photo has no bounding box, so the frame is the
   bounding box of the valid region. Otherwise it is literally the box of `H`(photo) clipped to 3× the rectangle.
5. **Default framing with a perspective (§6).** Scale 1 is 10D's default size in the frame, and the bisection runs
   until the interval is ≤ 1e-4. A free shape keeps the frame's ratio. Straighten is not considered: §6 speaks only
   of the region, and defaults carry no straighten.
6. **The hand-framing proposal.** The rect's corners are taken as seen (straighten included), carried through the old
   and new transforms, boxed (bounding box clipped to the frame) and then refitted. If nothing valid remains, the
   region's default is used.
7. **A Capture One photo is refused with `invalid_value`** ("only a natively developed photo takes a perspective"),
   not `perspective_invalid`, whose text talks about the four points. A native photo whose native frame is not adopted
   yet gets `frame_unknown`.
8. **No-op changes save nothing.** Setting the same perspective, or clearing when there is none, makes no revision and
   no undo step.
9. **Storage form.** `compositions.perspective` holds `[x0,y0,x1,y1,x2,y2,x3,y3,aspect]`, with `-0` written as `0`.
   `CompositionDto.perspective` is left out when there is none, so existing payloads are unchanged.
10. **The Apple warp samples bilinearly** (Core Image's own sampler). Task 6 says "bicubic", but task 7 names Core
    Image's perspective transform and the plan's delegated choices give the interpolation to the implementer. The
    choice is part of `DEVELOP_ENGINE_VERSION` 3.
11. **A copied photo keeps its perspective** (05A copy to another session), together with its frame and fingerprint.
    MC-ND13 §8 is about Copy framing, not copying a photo.

## Deviations

- **Files beyond the plan's list**, each required by a listed change:
  - `crates/core/src/domain/develop.rs`: `FinishRequest`, `Warp` and `LaneRequest.warp` live there, not in the ports.
  - `crates/core/src/mechanisms/develop.rs`, `crates/apple-engine/examples/develop_check.rs` and
    `crates/apple-engine/tests/engine/real_raw.rs`: constructors gained `warp: None`.
  - `crates/core/src/ports/store.rs`: `StoreTx::save_perspective_composition`.
  - `crates/integrations/src/develop/mod.rs`: the lane carries the warp; new port method
    `DevelopLane::render_now_warp`.
  - `crates/integrations/src/instant.rs`: the commands go through instant actions, as the composition commands do.
  - `crates/apple-engine/src/raw.rs`: `finish` applies the warp.
  - `apps/desktop/src-tauri/src/ne_tests.rs`: the C5 command rows, where master plan §4.9 puts them.
  - `crates/testkit/tests/suite/p01_storage_identity.rs`: the declared `compositions.perspective` column.
- **"`validate` and `default_rect` take the valid region"** is implemented as `validate_in` and `refit_rect_in`
  (`validate` and `refit_rect` keep their signatures for their many callers) plus `default_rect_in` in
  `mechanisms/perspective.rs`.
- **C5's rows are tested at the Tauri command**, as the rows name it. The suite module and the core unit tests carry
  the other rows.
- **The closing gate's `cargo test --workspace` ran as two foreground commands**: `--exclude psm-testkit`, then
  `-p psm-testkit`. One run takes longer than a session tool's 10-minute foreground limit.
- **Notes for the backlog (outside the perimeter, not fixed).** Three paths remake a default framing with plain
  `default_rect`, which on a photo with a perspective can reach past the valid region:
  - Back to template and template re-placement (`services/template_placement.rs`, and the template restore in
    `services/history.rs`);
  - Re-develop with a new decoder (`infra/src/sqlite/develop.rs` `redevelop_frame`).

  Ordinary framing undo still validates with plain `validate`. That is consistent because undo runs in order (a
  perspective step is undone before older framing steps).

## Files changed

The code commit `f1d9073c` holds exactly these paths:
- **Frontend:** `apps/desktop/src-tauri/src/{commands/compositions.rs, lib.rs, ne_tests.rs}`,
  `apps/desktop/src/lib/query/readGuard.ts`, `apps/desktop/src/services/{bindings.ts (regenerated), compositions.ts}`.
- **Apple engine:** `crates/apple-engine/{examples/develop_check.rs, src/lib.rs, src/raw.rs, src/warp.rs (new),
  tests/engine/frameworks.rs, tests/engine/real_raw.rs}`.
- **Core:** `crates/core/src/{domain/composition.rs, domain/develop.rs, error.rs, mechanisms/composition.rs,
  mechanisms/develop.rs, mechanisms/mod.rs, mechanisms/perspective.rs (new), mechanisms/perspective_cases.json (new),
  ports/develop.rs, ports/store.rs, services/composition.rs, services/history.rs}`.
- **Infra and integrations:** `crates/infra/src/sqlite/{ensure.rs, store.rs}`,
  `crates/integrations/src/{develop/mod.rs, develop/render.rs, instant.rs}`.
- **Testkit:** `crates/testkit/src/fake_develop.rs`,
  `crates/testkit/tests/suite/{native/mod.rs, native/ne16_perspective.rs (new), p01_storage_identity.rs}`.
- **Docs:** `docs/guide/{02_architecture.md, 04_change_impact.md}`,
  `docs/implementation/plans/NE16_perspective_core.md` (Tracker line and Review log only).

This handoff file is written after the commit; the runner commits it.

No mutation-probe files. No archgraph delta (not used in this project).

## Checkpoint SHA

`f1d9073c`: CHECKPOINT (not approved): NE16 perspective core — four-point perspective, valid region, warped outputs

## Stamp

| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ✓ built |
| `cargo test --workspace --no-fail-fast --exclude psm-testkit` | 25 result lines, all ok |
| `cargo test -p psm-testkit --no-fail-fast` | 2 968 passed, 33 failed → see below |
| ↳ re-run of the failing modules alone: `p01_storage_identity:: p50_camera_settings_and_support:: p54_camera_cable_and_take_back:: p55_camera_setup_polish:: p57_camera_auto_take_back_and_run2_fixes:: p60_take_back_and_self_healing:: p63_final_check_fixes::` | 71 passed, 0 failed (p01 after the declared column was added to its expected list) |
| ↳ `ucn_settings_log::` alone | 3 passed (master plan §7.7's descriptor issue when run detached) |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `cd apps/desktop && npm run typecheck` | exit 0 |
| `npm test` | 364 files, 2 514 tests passed |
| `PSM_APPLE_TESTS=1 cargo test -p psm-apple-engine` (class B) | 30 passed (NE16·C8(a) included) |
| After the last code edits (homography loop for clippy, `Error` moved to the end): `cargo test -p psm-core perspective`, `--test suite -- native::ne16_perspective::`, `-p psm-desktop ne16`, class-B `ne16` | 13 · 6 · 5 · 1 passed |

The 29 camera failures in the full run (p50, p54, p55, p57, p60, p63) are timing tests under full-suite load; NE16
changes nothing they use, and they pass alone.

## Manual try-out

The handles, the Aspect slider and the K key come with NE17, so there is nothing to see on screen yet. About 2
minutes:
1. `cargo test -p psm-testkit --test suite -- native::ne16_perspective::`: 6 lines `ok` (framing inside the valid
   region, default square, copy/paste/apply, the straightened four-colour export, the mask following the warp, mask
   file unchanged).
2. `cargo test -p psm-core perspective`: 13 lines `ok` (the point rules, the aspect from the focal length, the frame).
3. `cargo test -p psm-desktop ne16`: 5 lines `ok` (the two commands, undo, review, dirty).
4. On this Mac with Core Image: `PSM_APPLE_TESTS=1 cargo test -p psm-apple-engine --test engine ne16`: 1 line `ok`
   (the real engine straightens a drawn quadrilateral).

## ⚠ OWNER DECISIONS REQUIRED (0)

None.
