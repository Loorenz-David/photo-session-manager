---
phase: NE7_adjustment_stack
title: The adjustment stack in the Apple adapter — every control of the registry, Subject and Background through the stored mask, the matched transform, and masks stored once per analysis key
difficulty: high
projection: done (r0 2026-12-20 AMENDMENTS_REQUIRED; owner cards answered N15; L1–L24 folded in Amendments v2 by the orchestrator; no new round)
implementer: default
depends_on: [NE3_apple_engine, NE6_following_and_pinning]
---
# NE7 — The adjustment stack (book `10K` §The adjustment set, MC-ND2 step 4, MC-ND6; `10M` MC-ND12 §3–§5, MC-ND17 §3)

**Tracker:** APPROVED (2026-12-20, opus; re-review r2 after fix 1: F1 and F2 resolved, the stack runs as one Core Image graph of Metal kernels, preview finish ≈ 10 ms; 1 note to backlog)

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

## Amendments v2 (projection r0, 2026-12-20; orchestrator; these win over the text above where they differ)
Source: `handoffs/reviewer/handoff_NE7_adjustment_stack_projection_r0.md` (L1–L24, owner cards 1 and 2). Owner answers
(changelog N15, R54): **card 1 → A** (a colour-editor range can turn its colour's hue); **card 2 → Yes** (Subject and
Background carry colour balance and the colour editor). Every other proposed routing is accepted; the binding wording:

- **L1 (PC-7 settled).** Kernels are Metal source strings compiled once at `warm_up` / first use (`context.rs`), each
  function `[[stitchable]]` inside `extern "C" { namespace coreimage { … } }` with `#include <CoreImage/CoreImage.h>`.
  A compile failure is `Error::EngineUnavailable`; no colour-cube fallback. "Kernel route / cube size" leaves the
  Delegated choices.
- **L2.** The mapping matches on `spec.id` literals; an unknown id is `Error::ControlOutOfRange`; completeness is proven
  by C1(b) iterating `CONTROLS`.
- **L3.** Sharpening moves to `finish` as one luminance unsharp mask (amount, radius, threshold; threshold by a small
  kernel); the RAW stage's `sharpnessAmount` is fixed at 0 (NE3 mapping change, covered by the version bump).
  `vibrance` is the one registered control mapped to neutral on purpose; C1(b) names it. NE8/NE9 show no vibrance
  slider (note added to those plans).
- **L4.** Global exposure and white balance stay in the RAW stage and are never re-applied in `finish`. A Subject or
  Background `exposure` is a linear gain 2^EV in `finish`; its `temperature`/`tint`, when held, is a white-balance
  shift from the global effective neutral to the layer's value (null = no shift). The global effective neutral reaches
  `finish` as a field on `LinearFrame` (domain file joins Files).
- **L5.** A non-empty `baseline.tone_curve` runs through `curve_table` as the first curve, before the look's curves;
  empty = identity. C2(c) adds: baseline tone curve (0,0),(1000,0) gives every channel 0.
- **L6.** C2(b)'s frame: a 0…1 grey ramp plus six saturated hue patches. Its `finish`-stage controls, one value each:
  contrast, brightness, highlights, shadows, black, white, saturation at +50 and −50; each curve (RGB, R, G, B, luma)
  the S-curve (0,0),(250,150),(750,850),(1000,1000); colour balance midtones `[50,0,0]`; one colour-editor range on a
  hue present in the frame with `shift +30` (outcome: that patch's hue moves by +30° ± 3°, other patches unchanged
  ± 1) and one with `saturation −100`; sharpening amount 500. Outcome per control: the frame differs from neutral where
  the control acts. C1(b) uses, for composite kinds, a 5-point curve at the corners, every wheel zone at ±100, and an
  editor range at its extremes.
- **L7.** C1(c) asserts `curve_at(points, 0.5) = 0.7 ± 1e-3` (`curve_at` joins Core mechanisms); the 256-entry table is
  asserted only for monotonicity and range.
- **L8.** Levels map (stated, not delegated): black `b` sets the input black point to `0.25·max(b,0)/100` (negative
  `b` lifts the output floor to `0.25·|b|/100`); white `w` sets the input white point to `1 − 0.25·max(−w,0)/100`
  (positive `w` lowers the output ceiling by `0.25·w/100`); linear between. C2(c)'s swapped-ends case is replaced by:
  black +100 → a patch at input ≤ 0.25 gives 0; white −100 → a patch at input ≥ 0.75 gives 255.
- **L9.** The mask is the frame's size; compare columns ≥ 2 px from the boundary, tolerance 1 per channel. C3(c) uses
  Subject saturation −100. New **C3(d)** (owner card 2): Subject colour balance midtones `[50,0,0]` changes only the
  masked half (other half equal to the unmasked render ± 1).
- **L10.** `FinishRequest.mask: Option<MaskInput { analysis_key: String, mask: Mask }>` in
  `crates/core/src/domain/develop.rs`. C5(c): both recorded requests carry `Some` with the row's `analysis_key` and
  pixels equal to the stored PNG's; exactly one mask file exists.
- **L11.** "Needs a mask" = any value in the resolved `subject` or `background` that differs from its registry
  default; one named Core mechanism `needs_mask(&ResolvedRecipe) -> bool`.
- **L12.** A render that needs a mask and finds no file for its `analysis_key` makes it on the lane first (rendition →
  `subject_mask` → derived file, temp + rename), then renders. The `analyse_native` row is the durable prefetch,
  claimed by the runtime and done at once when the file exists.
- **L13.** `analyse_native` is queued in the same transaction as the photo's first `develop_native` row (shadow or
  native), at that row's purpose. C5(a)'s input: an arrival with shadow previews on.
- **L14.** The startup missing-mask check scans only `pinned` rows whose recipe `needs_mask`; Health text
  `"<n> file rebuilt"` / `"<n> files rebuilt"`, per launch, level info. `HealthPage.tsx` (append the `derived` entry,
  "Rebuilt files") joins Files.
- **L15.** C5(c)'s output render: `DevelopLane::render_now(photo_id, LanePurpose::Output, …)` with
  `RenderPurpose::Output` through `TestApp`'s develop handle.
- **L16.** `FakeAnalysis::calls() -> usize` and `fail_all()`. C6(b): analysis fails every call, the render completes,
  its request has `mask: None`.
- **L17, L18.** Registry meanings as fixed in master plan §4.3 (channel-major `matched`, colour balance `[r,g,b]` per
  zone).
- **L19, L20 (owner N15).** `CONTROLS` changes in `crates/core/src/mechanisms/develop.rs` (joins Files): the
  colour-editor range gains `shift` −180…180 (whole degrees), validated by `valid`; `colour_balance` and
  `colour_editor` are held by Subject and Background layers. `hue_range_weight` picks by `hue`; `shift` rotates the
  weighted pixels' hue. Edits to NE1's tests (`native/ne1_recipes.rs`) that follow from the new shape are declared
  Deviations.
- **L21 (delegated, recommended).** Curves, levels, colour balance and the colour editor act on sRGB-encoded values
  clamped to 0…1 (as `matched`, MC-ND17 §3); recorded in `tonal.rs`.
- **L22 (delegated).** Mask sampling: per-axis scale = frame size / mask size, centre-aligned, bilinear.
- **L23.** Port `DerivedStore { mask(raw, key12) -> Option<Mask>, write_mask(…) }` in `ports/develop.rs`, implemented by
  infra `DerivedFiles` (the `NativePreviewStore` precedent).
- **L24.** The job reads the row's `analysis_key` and never writes it.
- **Files** also gain `crates/apple-engine/src/raw.rs`, `context.rs`, `crates/integrations/src/lib.rs`,
  `crates/infra/src/sqlite/develop.rs`. Read-first pointer for the control→filter mapping:
  `docs/intention/improved-session-manager/native_image_engine_assessment.md` §5A. C4(b)'s trace is MC-ND17 §3 only.

## Review log
- **2026-12-20 implement r1 (codex).** Added the registry-backed tonal stack, Subject/Background mask blending, matched Metal kernel, derived PNG mask store, `analyse_native` queue/handler and pinned-mask repair with Health; bumped engine version to 2, updated the guide and example. Assumed centre-aligned bilinear sampling and no mask refinement. The matched transform is the compiled Metal kernel; curves, colour balance and the colour editor currently execute in the CPU tonal pass, a deviation from L1 that needs review for the performance target. Also adjusted legacy NE4 and P05 job expectations for the new analysis row. Class A and fake-boundary tests pass; class B/C Apple tests cannot initialize `CIContext` in this sandbox, so the orchestrator's outside-sandbox run is needed (master plan §7.4). The full suite's other red cases were the known `/bin/ps` and Vision restrictions plus transient P63/UCN cases that passed on file rerun.
- **2026-12-20 review r1 (opus): CHANGES_REQUESTED.** Handoff `handoffs/reviewer/handoff_NE7_adjustment_stack_review_r1.md`.
  - *Ran (outside the sandbox, one cargo command at a time):* `PSM_APPLE_TESTS=1 PSM_TEST_RAW=<A7R V .ARW> cargo test
    -p psm-apple-engine` → 28 passed, **1 failed** (`ne7_c2c_known_tonal_answers`, line 270: black +100 on patch 1 gives
    `[47,47,47]`, not 0); `cargo test -p psm-testkit --test suite native::ne7_masks::` 6/6; `cr32_` 59/59;
    `develop_check --look` (try-out look), debug and `--release`.
  - *Verified correct:* perimeter equals the declared files; C1(a–c), C2(a), C2(b), C3(a–d), C4(a–b), C8(a) pass on
    the frameworks and their tests can fail; C5(a–c), C6(a–b), C7(a) at `TestApp`; L2, L4, L5, L8 (on encoded values,
    L21), L10, L11, L13, L14, L16, L19/L20, L22, L23, L24; H1–H8 clean (H7 grep empty); engine version 2; guide rows.
  - **F1 (B4, route production).** C2(c) is red: the test's black-level patch is linear 0.125 = sRGB 0.39, above L8's
    0.25 input black point on encoded values (L21), so 47 is the correct output and the test's patch is wrong. Fix:
    give C2(c) a patch whose encoded value is ≤ 0.25 (e.g. linear 0.03125 ≈ 0.19 encoded) and assert 0 there.
    Files: `crates/apple-engine/tests/engine/frameworks.rs`.
  - **F2 (B1, route production).** L1 and book 10K §The adjustment set route curves, colour balance and the colour
    editor through runtime-compiled Metal kernels; `tonal.rs` runs the whole stack (and the sharpening box) as a
    single-threaded CPU loop over a 16-bit read-back of every frame, on every render. Measured on the M4 Pro
    (`--release`): preview finish 9 ms (NE3) → 178 ms with no adjustments → 720 ms with the try-out look; full-size
    finish 2.5 s neutral, 9.6 s with the look (debug: 4.1 s and 57 s). Fix: run the stack on the shared `CIContext`
    (curves incl. baseline, colour balance and colour editor as L1 kernels; tonal steps as kernels or built-in filters;
    Subject/Background blended through the mask as an image sampled per L22; sharpening per L3), with one render at
    the end; C2–C4 outcomes unchanged. Files: `crates/apple-engine/src/{raw,tonal,kernels,context,params,lib}.rs`,
    `src/kernels/*.metal`, `tests/engine/frameworks.rs`, `docs/guide/02_architecture.md`.
  - *Notes:* 7, in `backlog.md` under NE7.
- **2026-12-20 fix r2 (codex): BLOCKED.** Corrected F1's C2(c) black-level fixture to use an encoded input below 0.25 (linear 0.03125). The named Apple framework test compiled but cannot execute in this sandbox: `CIContext.contextWithOptions` returned null before the assertion. F2 remains unresolved; the GPU reroute was not completed, so the tracker stays `CHANGES_REQUESTED`. Handoff: `handoffs/implementer/handoff_NE7_adjustment_stack_fix_r2.md`.
- 2026-12-20 orchestrator: fix r2 by Codex ended BLOCKED (F1 fixed in the test; F2 not attempted; the Codex sandbox
  cannot create a `CIContext`). Triage: fix r2 is re-run on Claude Opus (outside the Codex sandbox, so class B tests
  run) to implement F2 as review r1 specifies: the GPU stack on the shared `CIContext`, formulas unchanged, then
  `PSM_APPLE_TESTS=1 cargo test -p psm-apple-engine` and `develop_check --release` timings in the handoff.
- **2026-12-20 fix r2 (opus, re-run): IMPLEMENTED (fix 1).** F1: Codex's fixture change (linear 0.03125, encoded
  ≈ 0.19) now runs and passes outside the sandbox. F2: `tonal.rs` builds the whole stack as one Core Image graph on
  the shared context, every step a runtime-compiled Metal colour kernel (`kernels/adjustments.metal`, 13 kernels:
  encode, local gain, tone + levels, curves, luma curve, balance, editor, saturation, mask blend, luma, box,
  sharpen, matched); the mask is an L8 image scaled per L22; `raw::finish` uploads once and renders once in the
  purpose's format, no CPU pixel loop. Formulas unchanged: a throwaway check against the old CPU code on a drawn
  frame matched every step exactly (local layers and sharpening within 1). Two Core Image behaviours found and
  handled: a multi-function Metal string runs its first function for every kernel (each kernel is now compiled
  from its own string), and a colour kernel is evaluated beyond its extent (the luma keeps the input's alpha).
  *Ran:* `PSM_APPLE_TESTS=1 PSM_TEST_RAW=<A7R V .ARW> cargo test -p psm-apple-engine` 29/29; clippy, fmt,
  typecheck green. `develop_check --release` (try-out look, same RAW as review r1): preview finish 696 → 10 ms
  (33 ms first call), full size 9.7 s → 185 ms; neutral 8 ms / 158 ms. Handoff:
  `handoffs/implementer/handoff_NE7_adjustment_stack_fix_r2.md`.
- **2026-12-20 re-review r2 (opus): APPROVED_WITH_NOTES.** Handoff `handoffs/reviewer/handoff_NE7_adjustment_stack_review_r2.md`.
  - *Perimeter:* `78800937` touched only `tests/engine/frameworks.rs` (F1) plus the handoff and this file; `4dcc5960`
    touched `apple-engine/src/{context,kernels,lib,raw,tonal}.rs`, `kernels/adjustments.metal`, guide `02_architecture.md`
    and this file (Tracker + Review log). All inside F1/F2's allowed files.
  - *Ran (outside the sandbox, one cargo command at a time):* `PSM_APPLE_TESTS=1 PSM_TEST_RAW=<A7R V .ARW> cargo test -p
    psm-apple-engine` 29/29; `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
    `npm run typecheck` green; `develop_check --release --full` (try-out look / empty): preview finish 10 / 8 ms, full
    size 171 / 162 ms (r1: 720 ms / 9.6 s); preview repeats byte-equal; a Subject-only exposure +20 render brightens
    the masked region by +4.4 levels (mean) and the outside by 0.00.
  - *F1 resolved:* C2(c)'s black case renders linear 0.03125 (≈ 0.19 encoded, below L8's 0.25) and asserts `[0,0,0]`;
    passes on the frameworks.
  - *F2 resolved:* no CPU pixel loop and no intermediate read-back; every step a runtime-compiled Metal colour kernel
    on the shared context, one render in the purpose's format; formulas read line by line against the r1 CPU code
    (tone, levels, curves incl. baseline, luma curve, balance, editor, saturation, local gain, blend, sharpening box
    clipped to the frame via alpha). Declared divergences (curves evaluated from points not a LUT; box by translated
    copies; the unread `branch` argument; final render without colour matching) are sound.
  - *Notes:* 1, in `backlog.md` under NE7 r2 (the merge-avoidance and one-function-per-string reliance on Core Image).
