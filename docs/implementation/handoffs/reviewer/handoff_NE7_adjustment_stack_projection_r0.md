---
plan: NE7_adjustment_stack
role: projection
round: 0
verdict: AMENDMENTS_REQUIRED
date: 2026-12-20
actor: claude-opus-5.5 (pipeline-projectionist)
---
# Projection of NE7_adjustment_stack (round 0)

The adjustment stack can be built. The plan's one open technical question is now answered: this Mac compiles
the small colour programs at run time with no extra tools installed, so the slower lookup-table fallback is not
needed. The plan is not ready to hand to the implementer yet. Several controls have no stated meaning or no
place in the stack: Subject exposure and white balance, sharpening radius and threshold, vibrance, the camera's
tone curve, and what the colour-balance and colour-editor numbers mean. The plan also does not say how a render
waits for its mask. Six of the 18 test rows cannot be written as worded. Two questions about the colour editor
need the owner. The rest are paragraph amendments the orchestrator can make before the implementer prompt is
compiled.

## ⚠ OWNER DECISIONS REQUIRED (2)

**Card 1: what a colour-editor range can do**
- **Question:** Should each colour-editor range be able to *turn* a colour's hue, as Capture One's editor does,
  or only change that colour's saturation and lightness?
- **Story:** Your BEYO style uses the colour editor to correct furniture colour. The app stores each range as
  three numbers: hue, saturation and lightness. Nothing says whether "hue" chooses *which* colour is affected
  or how far to *turn* it. If it only chooses, a walnut table that reads too orange can be made paler or darker
  but never less orange. You would find this out on the first studio day, while matching your style.
- **Branches:** **A**: each range gets four numbers: which colour, how far to turn it, saturation, lightness.
  This matches Capture One. The stored shape changes slightly, and no saved look uses it yet. **B**: hue only
  chooses the colour, so ranges change saturation and lightness and cannot turn a hue. Nothing changes.
- **Recommendation:** A. Turning a hue is what the style uses the editor for, and today is the cheapest moment to
  add it.
- **On silence:** the gate holds. NE7 is not dispatched, because its colour editor cannot be built without the
  meaning.
- **Trace:** 10M MC-ND8 §2 (units only); 10K §The adjustment set; `CONTROLS` `colour_editor`; NE7 C2(b), C8(a); ledger L19.

**Card 2: colour tools on the Subject and Background**
- **Question:** May the Subject and Background layers use colour balance and the colour editor too, or only the
  light controls, curves and saturation?
- **Story:** In the white studio you may want to warm only the piece, or calm one cushion's colour, without
  touching the white floor. As built so far, a Subject layer accepts exposure, contrast, curves and saturation,
  but refuses colour balance and the colour editor. Colour fixes can then only apply to the whole photo.
- **Branches:** **Yes**: Subject and Background get both colour tools. The same stack runs three times, which
  costs little now. **No**: colour corrections stay whole-photo only.
- **Recommendation:** Yes. The stack is one piece of code run three times, and furniture colour is the studio's
  main job.
- **On silence:** the gate holds and nothing changes: NE7 builds the approved control list (colour tools global
  only) and proceeds.
- **Trace:** 10K §The adjustment set ("their own stack of the controls above"); 10M MC-ND8 §2 ("the same tonal
  controls"); `mechanisms/develop.rs` `CONTROLS` `tonal` flag; ledger L20.

## Gate check
- Intention: `docs/intention/intention.md` **RATIFIED**; 10K and 10M RATIFIED 2026-12-19 (N10, N13), amended N14.
- `depends_on`: `plans/NE3_apple_engine.md` Tracker **APPROVED** (2026-12-20); `plans/NE6_following_and_pinning.md`
  Tracker **APPROVED** (2026-12-20). No upstream handoff for NE7 is in `OWNER_DECISIONS_PENDING`.
- Size: 8 criteria (C1–C8), 18 rows, within flow §9.
- Branch `feature/native-development` at `9d20504c`, clean.

## PC-7 settled: the kernel route (master plan §5 PC-7, §7.5 "UNPROBED")
Probe on this Mac (macOS 26.5.2, Command Line Tools only, `xcrun -f metal` absent). It was a throwaway Swift
program in `/tmp/ne7-probe/`, outside the repository. It used the same framework call that `objc2-core-image`
0.3.2 exposes as `CIKernel::kernelsWithMetalString_error` (`CIKernel.rs` 42).
- A Metal source string compiles at run time and renders. The kernel `swapRB` returned a `CIColorKernel`, and an
  input of (0.8, 0.2, 0.1) rendered with red and blue swapped (`pixel0 25 51 204 255`). It was repeatable across
  two runs.
- **Required form:** `#include <CoreImage/CoreImage.h>`, `extern "C" { namespace coreimage { … } }`, and the
  function marked **`[[stitchable]]`**. Without the marker the call fails with `CIKernel Code=12 "Cannot find a
  valid stitchable Metal function in the source"`. That failure looks like "the route does not work" but is not.
- Consequence: **the kernel route is the route.** The colour-cube fallback and its runtime branch are dead code.
  See L1.

## Decision ledger

| # | Decision point | Class | Proposed routing |
|---|---|---|---|
| L1 | Task 1 makes the implementer choose the kernel route at run time and keep two routes. PC-7 says the projection settles it. | plan gap (settled here) | Amend Task 1: kernels are Metal source strings compiled once at `warm_up` / first use (`context.rs`), in the form above (`[[stitchable]]`). A compile failure is `Error::EngineUnavailable`, and nothing falls back. Drop "kernel route / cube size" from Delegated choices. Orchestrator updates master plan §7.5 (UNPROBED → probed 2026-12-20, this handoff) and PC-7. |
| L2 | Task 2: "a control with no mapping is a compile error (an exhaustive `match` on `ControlId`)". `ControlId` is `String` (`domain/develop.rs:7`), so no `match` on it can be exhaustive. | plan gap | Amend Task 2: the mapping matches on `spec.id` literals; an unknown id is `Error::ControlOutOfRange`. Completeness is proven by C1(b) iterating `CONTROLS` (class A), not by the compiler. |
| L3 | Controls in `CONTROLS` with no stated engine value: `sharpening_radius` and `sharpening_threshold` (the RAW filter has only `sharpnessAmount`; NE3 `params.rs` doc hands both to NE7; Task 3 calls sharpening "the RAW stage's"), and `vibrance` (master plan §1: not planned). C1(b) cannot pass for these three. | plan gap | Decide in the plan. Recommended: sharpening moves to `finish` as one luminance unsharp mask (amount, radius, threshold; assessment §5A "`CIUnsharpMask` (threshold via a small kernel)"), and the RAW stage's `sharpnessAmount` is fixed at 0. This is an NE3 mapping change, covered by the version bump. Vibrance: C1(b) names it as the one registered control mapped to neutral on purpose. Tell NE8/NE9 not to show a vibrance slider. |
| L4 | Subject and Background `exposure`, `temperature` and `tint` are `tonal: true` and so are held by Subject layers. The try-out uses `"subject":{"exposure":20}`. Task 3 gives exposure and WB only to the RAW stage, which develops once with the **global** values, so `finish` has no operation for a layer's own. If `tonal()` maps them the same way for every layer, the global exposure is applied twice. | plan gap | Amend Task 3. Global exposure and WB stay in the RAW stage and are never re-applied in `finish`. A Subject/Background `exposure` is a linear gain 2^(EV) in `finish`. Its `temperature`/`tint`, when held, is a white-balance shift from the global effective neutral to the layer's value; null means no shift. The global effective neutral (the recipe's, or the as-shot value the RAW filter reports) needs a carrier into `finish`, for example a field on `LinearFrame`. The plan names it. |
| L5 | The baseline's `tone_curve`: NE3 projection L14 and NE3 plan line 160 say "NE7's curve stage". NE7 never mentions it. | plan gap | Amend Task 3: a non-empty `baseline.tone_curve` runs through `curve_table` as the first curve, before the look's curves. An empty curve is the identity (NE18: no writer in this track). Add a known-answer case to C2(c): baseline tone curve (0,0),(1000,0) gives every channel 0. |
| L6 | C2(b) "each tonal control": by the registry's `tonal` flag this includes exposure, temperature and tint (RAW stage, so `finish` on a drawn frame ignores them and the row fails) and excludes colour balance and colour editor. C1(b) "at its minimum and at its maximum" has no meaning for `Curve`, `Wheel` or `EditorRanges` values. Neither row names its frame or its values. | plan gap | Amend C2(b) with the enumerated list of `finish`-stage controls and one stated value each: e.g. contrast, brightness, highlights, shadows, black, white, saturation ±50; each curve a stated S-curve; the wheel midtones [50,0,0]; one editor range on a hue present in the frame; and sharpening if L3 moves it. Name the frame: a 0…1 grey ramp plus six saturated hue patches. Amend C1(b) with the extreme value of each composite kind. |
| L7 | C1(c) "passes through 0.7 at 0.5 (≤ 1e-3)" on a `[f32; 256]` table: x = 0.5 is not an index (i/255). A monotone cubic through (0,0),(0.5,0.7),(1,1) gives about 0.6984 at i = 127, so the row fails a correct implementation. | plan gap | Either a 257-entry table (x = i/256, so 0.5 = index 128), or the row asserts the interpolant at x = 0.5 (`curve_at(points, x)`, listed under Core mechanisms) and the table only for monotonicity and range. |
| L8 | C2(c) "white level and black level swapped ends → inverted luminance order": the outcome depends on the levels formula, which is delegated. With ordinary endpoints (black +100 and white −100 meeting at one point) the result is degenerate, not inverted. The plan's own Note says no row asserts a formula beyond known answers. | plan gap | Either state the black/white endpoint map in the plan (what ±100 maps to) and assert those endpoints, or replace the case with "black +100: a patch at or below the stated black point → 0; white −100: a patch at or above the stated white point → 255". |
| L9 | C3(a) "right half equal to C2(a)'s right half **exactly**". The mask size is not stated, the boundary columns are interpolated, and C2(a) itself carries a tolerance of 1. | plan gap (minor) | State that the mask is the frame's size and compare columns at least 2 px from the boundary, with a tolerance of 1 per channel, as everywhere else. State the Subject control used in C3(c) (Subject saturation −100) and its frame height. |
| L10 | Task 4 / Files: "`ports/develop.rs` (`FinishRequest` carries the mask)". `FinishRequest` lives in `crates/core/src/domain/develop.rs:174`. C5(c) "both requests reference the same mask file" cannot be observed if the request carries only pixels. | plan gap | Name the field, e.g. `FinishRequest.mask: Option<MaskInput { analysis_key: String, mask: Mask }>` (domain file). C5(c) asserts that both recorded requests carry `Some` with the row's `analysis_key` and pixels equal to the stored PNG's, and that exactly one mask file exists. Fix the Files entry. |
| L11 | "A recipe that holds any Subject or Background control" (Task 5, C6). `merge` emits every registered control (`mechanisms/develop.rs:300`), so every resolved recipe "holds" all of them, every render would wait, and C6(b) fails. | plan gap | Define "needs a mask" as any value in the resolved `subject` or `background` that differs from its registry default. Put it in one named function (a Core mechanism, so its unit test is allowed). |
| L12 | How a render waits. `LaneQueue::take_next` serves by purpose rank (`engine_lane.rs:75`), so a higher-ranked render overtakes a queued analysis. `LaneRequest` has no work kind and `step()` always renders (`develop/mod.rs:336`). `claim_jobs` claims only `develop_native` (`:249`). "The job runs first in the lane" is not a mechanism the lane has. Getting this wrong renders without the mask, or fails. | plan gap | Recommended: a render that needs a mask (L11) and finds no file for its `analysis_key` makes it on the lane first (rendition → `subject_mask` → `DerivedFiles` temp + rename), then renders. The `analyse_native` row is the durable prefetch: claimed by the runtime and done at once when the file exists. That one path serves C6(a) and C7(a). If the plan instead adds a work kind to `LaneRequest`, the domain file joins Files. |
| L13 | Which photos get `analyse_native`, and at what lane purpose. "A native-recipe photo" (C5(a)): before NE12 every photo is `capture_one` with a shadow native recipe (PC-2). | plan gap (minor) | Queue it in the same transaction as the photo's first `develop_native` row (shadow or native), at that row's purpose. C5(a)'s input is "an arrival with shadow previews on". |
| L14 | C7(a) / Task 6: the startup missing-mask check. (i) Which rows? MC-ND12 §5 says pinned; Task 6 says "a stored key". (ii) "Missing" versus "never made": since NE4 every photo row has `analysis_key` set but no mask file. A check over all rows would report thousands of "rebuilt" files after the upgrade and queue Vision for every photo. (iii) The Health text form and level, and whether the count is per launch. (iv) The `derived` display name ("Rebuilt files") goes in the Health names table `apps/desktop/src/features/health/HealthPage.tsx:33`, which is not in Files. | plan gap | Scan only `pinned` rows whose recipe needs a mask (L11; no look holds Subject controls before NE8, so no false count). Text `"<n> file rebuilt"` / `"<n> files rebuilt"`, per launch, at the level the plan names. Add `HealthPage.tsx` (append one entry) to Files. |
| L15 | C5(c) needs an output-purpose render, but native outputs are NE13 and NE7 has no trigger for one. | plan gap (minor) | Name the trigger: `DevelopLane::render_now(photo_id, LanePurpose::Output, spec)` with `RenderPurpose::Output`, through `TestApp`'s develop handle. |
| L16 | `FakeAnalysis` (`testkit/src/fake_develop.rs:410`) has no call record, no failure and no hold. C5(b) "received no second call" and C6(b) "does not wait" need them. | plan gap (minor) | Name `FakeAnalysis::calls() -> usize` and `fail_all()` (or `hold()`). C6(b)'s fixture: analysis fails every call, the render completes, and its request has `mask: None`. |
| L17 | The 30 `matched` numbers: their order is never fixed. NE10 fits them and NE7 applies them first. A channel-versus-term mismatch silently swaps colours, and C4(b) "coefficients that swap red and blue" cannot be written without it. | plan gap (cross-phase) | Master plan §4.3/§5: channel-major `[R: 1,r,g,b,r²,g²,b²,rg,rb,gb][G: …][B: …]` (MC-ND17 §2's term order). A length other than 30 makes `finish` return `InvalidData`. NE10's plan inherits it. |
| L18 | `colour_balance` = `{shadows, midtones, highlights}` of three integers −100…100 each, with no stated meaning (hue cannot be −100…100). | plan gap | Registry meaning in master plan §4.3: per zone [r, g, b] shifts. The weighting formula stays delegated. |
| L19 | `colour_editor` range `{hue 0…359, saturation, lightness}`: is hue the chosen colour or a turn? | intention gap | **Owner card 1.** Then amend 10M MC-ND8 §2 (home artifact), `CONTROLS` / `valid`, and NE7's `hue_range_weight` signature. |
| L20 | Subject and Background cannot hold `colour_balance` or `colour_editor` (`tonal: false`), while 10K gives them "their own stack of the controls above". | intention gap | **Owner card 2.** On silence NE7 builds the approved registry; Goal wording "the same stack" stays true for the controls those layers can hold. |
| L21 | What encoding curves, levels, colour balance and the colour editor act on (linear or sRGB-encoded), and how values above 1 enter a curve. | free choice | Delegate explicitly and record it in `tonal.rs`. Recommended: sRGB-encoded and clamped to 0…1, like `matched` (MC-ND17 §3), so curve points read as on screen. |
| L22 | Mask sampling through the geometry: per-axis scale (output 9504/2560 ≠ 6336/1707 exactly) and the pixel-centre convention. | free choice | Delegate explicitly: per-axis scale = frame size / mask size, centre-aligned, bilinear. C3(c)'s ±2 px tolerates either convention. |
| L23 | Files says "`services/develop.rs` (mask lookup)", but core cannot read files and §4.2 names no port for derived files. | plan gap (minor) | Name a port in `ports/develop.rs` (e.g. `DerivedStore { mask(raw, key12) -> Option<Mask>, write_mask(…) }`) implemented by infra `DerivedFiles`, following the `NativePreviewStore` precedent, or say that the integrations lane reads `DerivedFiles` directly. |
| L24 | Task 5 "`photo_develop.analysis_key` set" by the job. It is already set at resolve (`services/develop.rs:763`, `:793`, since NE4). | plan gap (wording) | The job reads the row's key and never writes it. Two writers could diverge. |

## Reality checks
- **Files list.** (a) `FinishRequest` is in `crates/core/src/domain/develop.rs`, not `ports/develop.rs` (L10). (b)
  `crates/apple-engine/src/raw.rs` is missing: `finish` is `raw::finish` (`lib.rs` → `raw::finish`), and the stack is
  called from there. (c) `context.rs` is missing (kernel compile at warm-up, L1). (d)
  `crates/integrations/src/lib.rs` is missing (hooks and `DerivedFiles` wiring next to `shadow_hooks`, `:1140`). (e)
  `crates/infra/src/sqlite/develop.rs` is missing (L13 same-transaction enqueue; L14 query). (f)
  `apps/desktop/src/features/health/HealthPage.tsx` is missing (L14). (g) `tonal.rs`, `kernels.rs`, `kernels/`,
  `ne7_masks.rs`, `DerivedFiles` and the `derived` path are correctly marked new or absent today. The perimeter rule
  covers (d) and (e) as construction edits, but the plan should list them.
- **Read first.** "evidence `native_develop_r0_r1.md` (§R0: which controls map to which filters)": §R0 holds decode
  facts only. The control→filter mapping is in `docs/intention/improved-session-manager/native_image_engine_assessment.md`
  §5A, which 10K §The adjustment set cites. Fix the pointer.
- **Version bump.** `tests/engine/pure.rs:89` asserts `"adapter": DEVELOP_ENGINE_VERSION` (the constant), so bumping it
  to 2 breaks no test. The fake engine's identity stays `adapter: 1` (it is a fake).
- **Tests named in Files exist:** `tests/engine/{pure.rs, frameworks.rs, real_raw.rs}`, `examples/develop_check.rs`
  (no `--look` flag yet), and `suite/native/mod.rs`. Both guide files exist.
- **Trace.** C4(b) traces M-ND17, but the M-ND17 invariant (fit within 1e-6, equal before and after relaunch) is
  served by NE10 C4(a) and C6(a). C4 serves MC-ND17 §3 only, so trim the trace cell. M-ND12 (master plan §10 → NE7)
  is served by C5(a)–(c), with the perspective clause in NE16 as the row says. No claimed entry is unserved.
- **Sandbox.** Whether Codex's sandbox allows runtime Metal compilation is unknown. Master plan §7.4's existing
  fallback (the orchestrator runs class B outside the sandbox) covers it.

## Criteria decidability (can the test be written now? is the fixture producible?)
| Row | Writable now | Producible | Blocking ledger |
|---|---|---|---|
| C1(a) | yes, once `TonalParams::NEUTRAL` exists (class A) | pure | L4 (which controls `tonal()` maps per layer) |
| C1(b) | no | pure | L2, L3, L6 |
| C1(c) | no (fails a correct implementation) | pure | L7 |
| C2(a) | yes | yes: drawn half-float frame into `finish` | — (L5 adds a case) |
| C2(b) | no | yes | L6 |
| C2(c) | saturation and R-curve cases yes; levels case no | yes | L8 |
| C3(a) | after L9 | yes (`CIBlendWithMask` or a kernel; mask from the test) | L9, L10 |
| C3(b) | yes, as C3(a) | yes | L10 |
| C3(c) | after L9 (control and frame height) | yes (5120 px, output purpose, about 140 MB) | L22 |
| C4(a) | no: "identity polynomial" needs the layout | yes | L17 |
| C4(b) | no | yes | L17 |
| C5(a) | yes, once L13 defines the input | yes (`FakeAnalysis` rendition 2560) | L13, L23 |
| C5(b) | no: no call record | yes | L16 |
| C5(c) | no | yes | L10, L15 |
| C6(a) | after L12 | yes | L10, L11, L12 |
| C6(b) | no | yes | L11, L16 |
| C7(a) | after L14 | yes (`restart_with_startup` exists, `test_app.rs:904`) | L14 |
| C8(a) | yes, once the matched layout and the editor range meaning exist | yes (class C; the mask via `AppleAnalysis` in the test) | L17, L19 |

Rule 17 (shapes owned by Apple): runtime kernel compile and the returned `CIColorKernel` were **grounded by the probe**
above. The 8-bit Vision mask was grounded by NE3. Mask blending and bilinear resampling use built-in Core Image
(`CIBlendWithMask`, linear sampling) and are not probed. Both are long-standing public filters and no row depends on
their edge numbers beyond the ±2 px of C3(c).

## Write perimeter
- Written: this file only.
- Outside the repository: `/tmp/ne7-probe/` (`probe.swift`, `probe`), the throwaway kernel probe.
- Nothing committed, no code, plan, intention or tracker line edited, no archgraph (absent).
