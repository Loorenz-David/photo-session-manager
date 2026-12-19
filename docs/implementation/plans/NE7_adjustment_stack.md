---
phase: NE7_adjustment_stack
title: The adjustment stack in the Apple adapter — every control of the registry, Subject and Background through the stored mask, the matched transform, and masks stored once per analysis key
difficulty: high
projection: yes
implementer: default
depends_on: [NE3_apple_engine, NE6_following_and_pinning]
---
# NE7 — The adjustment stack (book `10K` §The adjustment set, MC-ND2 step 4, MC-ND6; `10M` MC-ND12 §3–§5, MC-ND17 §3)

**Tracker:** NOT_STARTED

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker lines of
`plans/NE3_apple_engine.md` and `plans/NE6_following_and_pinning.md` read APPROVED.)

## Goal
`finish` renders the whole "Must ship" adjustment set: the global stack, then the same stack for Subject and for
Background through the stored mask, then the look's matched transform; and the app stores one Subject mask per
analysis key and uses that file for every render.
**Not here:** the fit of a matched transform (NE10); the perspective warp of the image and mask (NE16); commands and
screens (NE8, NE9); vibrance and a hand-drawn mask (not planned).

## Read first
`docs/process/flow.md` §4, §4A, §6, §6A · `master_plan_native.md` §3 (H7), §4.1, §4.5, **§5 PC-5, PC-6, PC-7**, §7.4,
§7.5 · book `10K` **§The adjustment set**, MC-ND2, MC-ND6 · book `10M` MC-ND8 §2, **MC-ND12**, MC-ND11 §1, §3, MC-ND17
§3 · evidence `native_develop_r0_r1.md` (§R0: which controls map to which filters; IP7) ·
`crates/apple-engine/src/` (NE3), `crates/integrations/src/develop/jobs.rs` (`analyse_native`),
`~/.cargo/registry/src/*/objc2-core-image-0.3.2/src/generated/{CIKernel.rs, CIFilter.rs, CIFilterBuiltins.rs}`.

## Files expected to change
`crates/apple-engine/src/{lib.rs, tonal.rs, kernels.rs, params.rs, vision.rs}` (`tonal.rs`, `kernels.rs` new),
`crates/apple-engine/src/kernels/` (new: kernel sources or table builders), `crates/apple-engine/tests/engine/{pure.rs,
frameworks.rs, real_raw.rs}`, `crates/apple-engine/examples/develop_check.rs` (`--look <json>`),
`crates/core/src/ports/develop.rs` (`FinishRequest` carries the mask), `crates/core/src/services/develop.rs`
(mask lookup), `crates/infra/src/media_store.rs` (`DerivedFiles`), `crates/infra/src/paths.rs` (`derived`),
`crates/integrations/src/develop/{mod.rs, jobs.rs}` (`analyse_native` handler; a render waits for its mask),
`crates/testkit/src/fake_develop.rs` (Subject and Background arithmetic through the mask),
`crates/testkit/tests/suite/native/{mod.rs, ne7_masks.rs}`, `docs/guide/02_architecture.md`, `docs/guide/04_change_impact.md`.

## Core mechanisms (the only functions that may have unit tests)
`psm_apple_engine::params`: `tonal(recipe_layer) -> TonalParams` (units → filter values), `curve_table(points) ->
[f32; 256]` (monotone interpolation through up to 5 points), `hue_range_weight(hue, range)`; `kernels::source()` /
table builders (pure).

## Tasks (in order)
1. **First: settle the kernel route (PC-7).** Under `PSM_APPLE_TESTS=1`, try compiling a one-line colour kernel from a
   Metal source string at run time. If it compiles and renders: curves, colour balance and the colour editor are
   kernels. If not: each becomes a table computed in Rust applied with Core Image's built-in colour-cube filter
   (dimension 64, linear input). Record the outcome in the handoff and in the crate's `lib.rs` doc comment. The
   criteria below hold for either.
2. `params.rs`: every `CONTROLS` entry maps to an engine value; a control with no mapping is a compile error (an
   exhaustive `match` on `ControlId`).
3. `tonal.rs`: the stack in a fixed order (part of `DEVELOP_ENGINE_VERSION`): exposure and white balance are the RAW
   stage's; then contrast, brightness, highlights, shadows, black and white levels, curves (luma, RGB, R, G, B), colour
   balance, colour editor, saturation; sharpening, noise reduction and moiré are the RAW stage's. Global first; then the
   Subject layer blended through the mask and the Background layer through `255 − mask`; then `matched` (MC-ND17 §3:
   ten terms per channel on sRGB-encoded values, clamped 0…1).
4. The mask is given to `finish` as pixels read from the stored file and sampled bilinearly through the render's
   geometry (MC-ND12 §4); the adapter never computes a mask inside a render.
5. `analyse_native` job: `rendition` → `subject_mask` → `derived/<pk2>/<pk>/mask-subject-<key12>.png` (written by
   `DerivedFiles`, temp + rename); `photo_develop.analysis_key` set. Queued with the photo's first develop; a render
   whose recipe holds any Subject or Background control waits for the mask (the job runs first in the lane); a recipe
   without them renders without reading a mask.
6. A missing mask file for a stored key is recomputed (job) and Health `derived` counts it (MC-ND12 §5).
7. Bump `DEVELOP_ENGINE_VERSION` to 2. Guide.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| NE7·C1(a) | `params::tonal` (class A) | every entry of `CONTROLS` at its default | the neutral parameter set (the stack applied with it is the identity: asserted in C2(a)) | MC-ND8 §2 |
| NE7·C1(b) | same | each entry of `CONTROLS` in turn at its minimum and at its maximum | a finite parameter set that differs from the neutral one; no entry is unmapped (the test iterates `CONTROLS`) | MC-ND8 §2, 10K §The adjustment set |
| NE7·C1(c) | `params::curve_table` | points (0,0), (1000,1000); points (0,0), (500,700), (1000,1000) | the identity table (≤ 1e-6); a table that is non-decreasing, passes through 0.7 at 0.5 (≤ 1e-3) and stays in 0…1 | MC-ND8 §2 |
| NE7·C2(a) | `AppleEngine::finish` on a drawn linear frame (class B) | all controls at default, no mask, no matched | output equals the frame's plain sRGB encoding (≤ 1 per 8-bit channel) | 10K MC-ND2 |
| NE7·C2(b) | same (class B) | each tonal control in turn moved to a non-default value | each output differs from C2(a)'s and from the others' | 10K §The adjustment set |
| NE7·C2(c) | same (class B) | exposure-free checks with a known answer: saturation −100 → every pixel has r = g = b (≤ 1); an R curve (0,0),(1000,0) → red channel 0 everywhere; white level and black level swapped ends → inverted luminance order of two patches | exactly those outcomes | 10K §The adjustment set |
| NE7·C3(a) | same (class B) | a frame of two halves; a mask that is 255 on the left half, 0 on the right; Subject saturation −100, Background untouched | left half grey (r = g = b ≤ 1), right half equal to C2(a)'s right half exactly | 10K MC-ND6, MC-ND2 step 4 |
| NE7·C3(b) | same (class B) | the same with Background saturation −100 and Subject untouched | the mirror outcome (Background = 255 − Subject) | MC-ND12 §3 |
| NE7·C3(c) | same (class B) | a mask of 2560 px used for a frame of 5120 px | the transition between the halves lies at the frame's centre column ± 2 px (sampled through the geometry, not recomputed) | MC-ND12 §4 |
| NE7·C4(a) | same (class B) | `matched` = the identity polynomial | output equals the render without `matched` (≤ 1) | MC-ND17 §3 |
| NE7·C4(b) | same (class B) | `matched` = coefficients that swap red and blue; a polynomial that would exceed 1 | red and blue swapped (≤ 1); values clamped at 255, never wrapped | MC-ND17 §3, M-ND17 |
| NE7·C5(a) | `TestApp` (fake analysis): arrival + `tick` | a native-recipe photo | one `derived/<pk2>/<pk>/mask-subject-<key12>.png`, `<key12>` = the first 12 characters of the row's `analysis_key`; 8-bit; the rendition's size | MC-ND12 §3, M-ND12 |
| NE7·C5(b) | same | then: exposure changed; the look changed; (the perspective row arrives in NE16) | `analysis_key` and the mask file (name, bytes, modification time) unchanged; the fake analysis received no second call | MC-ND12 §2, M-ND12 |
| NE7·C5(c) | same | a preview render and an output-purpose render of one photo with a Subject control | both requests reference the same mask file | MC-ND12 invariant, M-ND12 |
| NE7·C6(a) | same | a recipe with a Subject control; the mask not yet made | the lane runs `analyse_native` before the render; the render's request carries the mask | MC-ND12 §4, MC-ND11 §3 |
| NE7·C6(b) | same | a recipe with no Subject or Background control | the render does not wait for and does not read a mask | 10K NS4 |
| NE7·C7(a) | app start (`restart_with_startup`) | the mask file of a `pinned` photo deleted by the test | it is recomputed under the same name; Health `derived` reads "1 file rebuilt" | MC-ND12 §5 |
| NE7·C8(a) | `develop` + `finish` twice (class C, `PSM_TEST_RAW`) | a recipe using a curve, colour balance, a colour-editor range, Subject contrast and a matched transform | the two 8-bit results differ by at most 1 per channel everywhere | MC-ND11 invariant, M-ND11 |

## Delegated choices (decide the smallest option; record under Assumptions)
- The formulae of contrast, brightness, highlights, shadows and the levels (monotone, neutral at default; documented in
  `tonal.rs`), and the colour editor's range falloff.
- Mask refinement: none in this build (MC-ND12 §3 allows it).
- Kernel route (task 1) and, for the table route, the cube size.

## Manual try-out (owner or orchestrator; about 5 minutes)
1. Save a small look file, for example `{"global":{"contrast":30,"saturation":-20},"subject":{"exposure":20}}`, as
   `~/Desktop/look.json`.
2. `cargo run -p psm-apple-engine --example develop_check -- <a .ARW> ~/Desktop/develop-check --look ~/Desktop/look.json`
3. `preview.jpg` now shows more contrast, less colour, and a brighter piece against an unchanged background.
4. The printed "interactive" time is the time of one slider step on this Mac (target on the work Mac: under 150 ms).

## Guide files
`docs/guide/02_architecture.md` (§Native development: the stack's order, masks stored once),
`docs/guide/04_change_impact.md` (row "a change to a kernel, the order or a formula bumps `DEVELOP_ENGINE_VERSION`").

## Notes
- Projection: task 1's two routes against master plan §7.5 (the kernel call is UNPROBED); that no row asserts a
  formula's numbers beyond the known-answer cases (rule 13).
- The class B rows are run with `PSM_APPLE_TESTS=1`; C8(a) by the orchestrator with `PSM_TEST_RAW` (master plan §7.4).
- M-ND4's 150 ms is measured, not asserted (NE14 records it; the work Mac decides).

## Review log
