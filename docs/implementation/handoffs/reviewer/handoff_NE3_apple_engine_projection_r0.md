---
plan: NE3_apple_engine
role: projection
round: 0
verdict: AMENDMENTS_REQUIRED
date: 2026-12-20
actor: claude-opus-5.5 (pipeline-projectionist)
---
# Projection of NE3_apple_engine (round 0)

The Apple engine phase can be built as planned, but the plan should not go to the implementer yet. In about fifteen
places it leaves a choice open that a builder would settle quietly in code. The biggest one: it never says whether the
engine's first step gives a truly flat ("linear") picture or Apple's usual finished-looking one. The looks phase, the
chart calibration and the side-by-side comparison with Capture One all depend on that answer. A few test rows could
also pass on a broken engine: a mask that is always empty, a colour swap whose direction can't be detected, and a
baseline that is never actually applied to the RAW. All of these are paragraph fixes for the orchestrator. Nothing
here needs the owner's decision. When the amendments are in, the implementer prompt can be compiled.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner: every item below is a plan amendment or a recorded delegation the orchestrator can make from
the book.

## Gate check
- Intention map `docs/intention/intention.md`: **RATIFIED**. Books 10K and 10M: **RATIFIED 2026-12-19** (N10, N13).
- `plans/NE2_engine_ports_and_lane.md` Tracker: **APPROVED** (2026-12-20; commit `82827ea5`).
- No upstream handoff for NE3 in `OWNER_DECISIONS_PENDING`. Tree: `feature/native-development` at `30596028`, clean.

## Decision ledger
| # | Decision point (where the artifacts stop deciding) | Class | Proposed routing |
|---|---|---|---|
| L1 | **What `develop` returns: scene-linear or Apple's toned image.** Task 4 lists the RAW-filter properties to set (decoder, lens, draft, exposure, WB, NR, detail, moiré, sharpening) and says nothing about the rest. `boostAmount` (default 1 = Apple's global tone curve, applied *after* `linearSpaceFilter`), `boostShadowAmount`, `localToneMapAmount`, `contrastAmount` and `extendedDynamicRangeAmount` (`CIRAWFilter.rs` 190, 289, 328) all change the frame. Book 10K MC-ND2 step 1 says "develop in linear light", and PC-5 says the frame is "the lens-corrected linear frame". With Apple's defaults the frame is linear-*encoded* but tone-mapped. NE7 (curves on that frame), NE18 (chart sampled "in linear light", MC-ND16 §A.2) and NE5's Native-vs-Capture One comparison all inherit the answer. Leaving these properties at Apple's defaults also lets a macOS default change move pixels without any identity field changing. | plan gap | Amend Task 4: every float property of the RAW filter is **set explicitly** on every filter, and the values are listed in `lib.rs`'s doc comment (they belong to `DEVELOP_ENGINE_VERSION`). Recommended, per MC-ND2 "linear light": `boostAmount = 0`, `localToneMapAmount = 0`, the others at stated neutral values. Then the `LinearFrame` is scene-linear and tone comes from looks (NE7). Reword try-out step 2: "flat, low contrast: the look adds tone in a later phase". Tell NE5's planner that the native preview stays flat until NE7. |
| L2 | **C3's seam does not exist.** `develop` takes a RAW path (`DevelopRequest.raw`), so "the chain applied to an image the test draws" cannot go through it. The tests in `tests/engine/` are an external crate, so they need a `pub` function. | plan gap | Name the seam in Task 4 and in C3's Boundary cell, e.g. `psm_apple_engine::raw::apply_linear_chain(frame: &LinearFrame, baseline: Option<&ResolvedBaseline>) -> Result<LinearFrame>` (class B). Require that `develop` builds its `linearSpaceFilter` through the same function. |
| L3 | **C3's fixture and tolerance are not determinable.** C3(a)/(c) say "equal", C3(b) says "≤ 1 of 65535", but the working format is `RGBAh` (half float, 11-bit mantissa). 16-bit unorm input does not survive it: a mid-grey loses about 30 levels of 65535. A colour-space tag on the drawn image would also add a conversion. | plan gap | State the fixture: the test draws an RGBA half-float image whose values are exactly representable in half, tagged extended linear sRGB (or untagged with colour management off, whichever the seam uses), and compares in the `LinearFrame`'s own units. Outcomes: C3(a) and C3(c) are bit-equal, and C3(b) is bit-equal to the permuted input (a permutation is exact in float). If the plan keeps a 16-bit unorm frame (Delegated choice 3), state the half-precision tolerance instead. |
| L4 | **C3(b) cannot detect a transposed matrix.** The red↔blue swap `[[0,0,1],[0,1,0],[1,0,0]]` is symmetric, so a row/column mix-up when filling `CIColorMatrix` `inputRVector…` passes. No artifact states the convention either; only MC-ND16 §A.4 implies it ("each row sums to 1"). | plan gap | State the convention: `out_i = Σ_j m[i][j] · in_j`, so row *i* becomes the output channel *i* vector. Replace the swap with a cyclic permutation (`r←g, g←b, b←r` = `[[0,1,0],[0,0,1],[1,0,0]]`), whose transpose is the opposite cycle. |
| L5 | **No row proves the baseline reaches a real develop.** C3 tests the chain on a drawn image, and C5–C7 run with no baseline or one baseline. A `develop` that never calls `setLinearSpaceFilter` passes every row. | plan gap | Add a class C row inside C6, so the criterion count stays at 8: "C6(c): one recipe with the cyclic-permutation baseline vs `baseline: null`, purpose preview → the previews differ." |
| L6 | **An always-zero mask passes C4(a) and C7(a)**: the bytes are equal, the size is right and no error is raised. Master plan §7.4 names "the mask of a drawn shape" as class B, but no row has one. | plan gap | Amend C7(a): "… byte-equal, size = the rendition's, **and at least one value is non-zero**". This is a contract, not a pinned pixel value, so it complies with rule 13. |
| L7 | **C4(a) does not say which Vision shapes count as "no instance".** Vision can return nil `results`, an empty array, or an observation with an empty `allInstances` (all three are handled in `crates/illustrate/src/vision.rs` 66–102). A `performRequests` error is a fourth path. If the white image were refused with an error, an implementer could "pass" the row by mapping every error to zeros, which would fail silently. | plan gap | Amend Task 5: the three "nothing found" shapes give the all-zero mask; a perform or scaled-mask error is `Err`. |
| L8 | **How Vision's float mask becomes 8-bit.** The scaled mask buffer is `OneComponent32Float` (`L00f`, illustrate `read_buffer`). A soft mask (`round(clamp(v)·255)`) and a thresholded one (≥ 0.5 → 255, as illustrate does) give different masks for NE7's blending. | free choice | Add to Delegated choices: "the float → 8-bit rule of the Subject mask (recommended soft, `round(clamp(v,0,1)·255)`); part of `DEVELOP_ENGINE_VERSION`; recorded in `lib.rs`". |
| L9 | **C6(a)'s output pair is 16-bit.** `RenderPurpose::Output` is finished as `Rgba16` (`domain/develop.rs` 126–129), but the row says "at most 1 per 8-bit channel". | plan gap | Amend C6(a): for output, compare `v >> 8` (or `|a−b| ≤ 257`); for preview, compare the 8-bit values as written. |
| L10 | **C8(a)'s boundary is not reachable as written.** (1) `run()` builds the real Tauri app and cannot be called from a test, so a named function shared by `run()` and the test is needed. (2) `apps/desktop/src-tauri/src/ne_tests.rs` (new) is missing from "Files expected to change" (master plan §4.9 names it). (3) `DevelopRuntime` has no public identity accessor (`crates/integrations/src/develop/mod.rs` has `pub fn` only at 105, 124, 139, 152, 158, 299, 314), so "the runtime's identity is the adapter's" cannot be observed, and `develop/mod.rs` is outside the perimeter. | plan gap | Amend Task 8 and C8(a): `run()` calls `bind_platform_engine(&app.develop)` (name it). On macOS that function builds `AppleEngine`/`AppleAnalysis` and calls `set_engine`; on an error it keeps `NoEngine`. The test builds `TestApp` (which binds the fakes), calls the same function, and asserts the outcome. Either add `DevelopRuntime::identity() -> Result<EngineIdentity>` and add `crates/integrations/src/develop/mod.rs` to Files (recommended), or restate the outcome as observable state: stored `engine.os_build` = `sw_vers -buildVersion` (the fakes' build differs) and Health has no `engine` entry. Add `ne_tests.rs` and its `#[cfg(test)] mod ne_tests;` line to Files. |
| L11 | **Does `AppleEngine::new` touch the frameworks?** C2 is class A ("no framework call"). C8 runs in the always-run app suite, but §7.4 says "nothing in … the app suite depends on these classes". If `new()` creates the `CIContext` (Task 2), both rules break, and the Codex sandbox may refuse Core Image (MT3 precedent). | plan gap | Amend Task 2/6: `AppleEngine::new()` and `identity()` make no Core Image or Vision call. The `CIContext` and the Vision request are created lazily, at `warm_up` or first use. `identity()` reads only constants and the OS build. |
| L12 | **Which decoder version is set: the adapter's or the recipe's?** `ResolvedRecipe.engine` carries `raw_decoder`, and Task 4 says "set explicitly to the identity's (`"8"`)". C1(a)'s input "the identity's decoder" implies it is passed in, but `raw_stage(recipe, info, geometry)` has no identity argument. MC-ND11 §2 says renders run "on the current engine". | plan gap | Amend Task 4 and C1(a): the decoder is the adapter's constant (`RAW_DECODER = "8"`, the same constant `identity()` reports). `recipe.engine` only feeds the key. C1(a)'s input loses "the identity's decoder". |
| L13 | **Registry controls vs the RAW filter.** The registry has `sharpening_amount/radius/threshold`, `noise_luma`, `noise_colour`, `noise_detail` and `moire` (`mechanisms/develop.rs` 164–209). `CIRAWFilter` has `sharpnessAmount`, `luminance-` and `colorNoiseReductionAmount`, `detailAmount` and `moireReductionAmount`, but nothing for radius or threshold. The plan does not say which control maps to which property, or where radius and threshold go. All registry defaults are 0, so "0 = off" makes the default recipe run with no NR and no sharpening at all (Apple's defaults are non-zero). | plan gap | Amend Delegated choice 2 into a fixed control → property table: `noise_luma→luminanceNoiseReductionAmount`, `noise_colour→colorNoiseReductionAmount`, `noise_detail→detailAmount`, `moire→moireReductionAmount`, `sharpening_amount→sharpnessAmount`; radius and threshold are NE7's (ignored here). Only the scale stays delegated (monotonic, 0 = off, set explicitly). |
| L14 | **The baseline's `tone_curve` and `lut_digest`.** `ResolvedBaseline` has both (`domain/develop.rs` 115–119). Task 4 applies only the matrix and never says where the tone curve goes. | plan gap | Add to "Not here": the baseline's tone curve is applied by NE7's curve stage, and the LUT is not in the first build (master plan §1). NE3 ignores both. |
| L15 | **C5(a)'s size clause has no independent expected value.** `raw_info` reads `nativeSize` from the RAW filter, so the test would have to re-read the same property: it would assert its own fixture. Meanwhile `f35`, which NE16's surface aspect depends on (MC-ND13 §3), is asserted nowhere. A wrong EXIF key path gives `None` and falls silently to the mean-sides aspect. | plan gap | Restate C5(a): `camera_key(make, model)` ≠ `UNKNOWN`; `f35` is `Some(> 0)`; `orientation` in 1…8; the as-shot temperature is `Some(> 0)`. The size is already proven by C5(c) (frame size = `raw_info` size) and C5(b). |
| L16 | **Number types in `RawStageParams`.** `setExposure` and `setScaleFactor` take `c_float` (f32). C1's exact `0.31`, `2560/9504` and `−2.0` depend on f32 vs f64 and on `31.0/100.0` vs `31.0*0.01`. "As shot" has no stated representation. | free choice | Delegate in writing: field types are the implementer's. The test compares with the same expression type (e.g. `31.0_f32/100.0`). "As shot" = `None`. |
| L17 | **Dependencies beyond §4.1's list.** `sysctl kern.osversion` (Delegated choice 4) needs `libc`. `develop_check` must encode JPEG/PNG (`image` as a dev-dependency, or ImageIO). Class-A tests comparing the identity need `serde_json` as a dev-dependency. §4.1 reads as exhaustive ("Depends on `psm-core` only, plus …"). | free choice | Delegate: `libc` (in `Cargo.lock` 0.2.191) may be a macOS dependency; `image` and `serde_json` may be dev-dependencies. Record them in the handoff. |
| L18 | **Task 8's "`set_engine` then `start_lane`" does not match the code.** `App::open` already calls `lanes.develop.start_lane()` when `run_startup` (`crates/integrations/src/lib.rs` 926–929), before `run()` can bind. `start_lane` is idempotent, and `set_engine` re-warms through `engine_generation`. | plan gap (wording) | Amend Task 8: "`run()` binds the platform engine after `App::open`; the lane is already started there and re-warms on `set_engine`". No `start_lane` call is needed. |
| L19 | **The H7 grep covers `apps/desktop/src-tauri/src`.** A C8 test that spells `VNGenerate…` trips the grep. | plan gap (note) | Add to Notes: `ne_tests.rs` asserts `raw_decoder = "8"` and `adapter`, never the Vision string. |

## Reality checks
- Every path marked new is absent (`crates/apple-engine` does not exist), and every existing path exists: root
  `Cargo.toml` (members line 2), `apps/desktop/src-tauri/Cargo.toml`, `apps/desktop/src-tauri/src/lib.rs` (`run()` at
  3865), and `docs/guide/{README.md, 02_architecture.md, 03_rules_and_principles.md, 05_working.md}`. README "six
  lines" has line 3 at `docs/guide/README.md` 14–16, as the plan says. **Missing from Files:**
  `apps/desktop/src-tauri/src/ne_tests.rs` (L10). **Possibly missing:** `crates/integrations/src/develop/mod.rs` (L10,
  if the accessor route is chosen).
- NE2's outputs used by NE3 were checked in code: `DevelopEngine`/`Analysis` (`crates/core/src/ports/develop.rs`),
  `RawInfo`, `LinearFrame`/`LinearPixels {Rgba16Unorm, Rgba16Float}`, `FinishedPixels {Rgba8, Rgba16}`,
  `AnalysisRendition`, `Mask`, `ResolvedBaseline` and `PREVIEW_LONG_EDGE` (`crates/core/src/domain/develop.rs`), and
  `engine_identity_canonical`, `camera_key` (`mechanisms/develop.rs` 393, 454). `DevelopRuntime::set_engine` and
  `start_lane` exist; `Error::EngineUnavailable` exists (`error.rs` 219). The Cargo `[[test]] name = "engine"` precedent
  is in `crates/illustrate/Cargo.toml` 24–26.
- The symbols the plan relies on are in the installed crates: `objc2-core-image-0.3.2` `CIRAWFilter.rs` has
  `setDraftModeEnabled` 136, `setDecoderVersion` 145, `setScaleFactor` 154, `setExposure` 163, `setBoostAmount` 190,
  the NR/sharpness/contrast/detail/moiré/local-tone setters 247–328, `setNeutralTemperature`/`Tint` 368/377 and
  `setLinearSpaceFilter` 386. `objc2-vision-0.3.2` has `VNRequest::setRevision` (`VNRequest.rs` 122) and
  `VNGenerateForegroundInstanceMaskRequestRevision1 = 1`.
- Cited sections resolve: 10M MC-ND8 §2/§7/§8, MC-ND11 §1/§3, MC-ND12 §1/§3, MC-ND13 §1 and MC-ND16 §A.4; 10K NS1,
  NS3 and MC-ND2; master plan §4.1, §5 PC-6/PC-7 and §7.4/§7.5; evidence IP1–IP11. They say what the plan claims, with
  one exception: MC-ND2's "develop in linear light" is stronger than the plan's Task 4 (L1).
- Spike parity: `det.js` sets tint `-2` for a recipe tint of −20 (1/10 unit), which agrees with C1(a). `mask.js`
  renders the rendition with Apple's defaults (boost on). If L1 sets boost to 0, the rendition's "neutral settings"
  differ from the probed IP7 rendition. Repeatability still holds (the same settings twice); only the IP7 *timing* and
  *mask content* came from a toned image.

## Criteria decidability (writable now? · fixture producible by the installed dependency?)
| Row | Writable now with one exact outcome | Producible (rule 17) | Finding |
|---|---|---|---|
| C1(a) | Yes, once the decoder source is fixed | pure | L12, L16 |
| C1(b) | Yes ("as shot" = `None`) | pure | L16 |
| C1(c) | Yes | pure; IP5 grounds 2560 × 1707 | — |
| C1(d) | Yes | pure; orientation 6/8 unprobed, row fixes our arithmetic only (as the plan says) | — |
| C2(a) | Yes, if `new()` is framework-free | `sw_vers` present | L11 |
| C3(a) | **No**: no public seam; precision undefined | `CIColorMatrix` in `RGBAh` is exact only for half-exact inputs | L2, L3 |
| C3(b) | **No**: same, and the fixture cannot fail on a transposition | as C3(a) | L2, L3, L4 |
| C3(c) | **No** (seam) | trivially producible | L2 |
| C4(a) | Yes, with "no instance" defined | Vision on a plain white image is unprobed, but class B runs the real request, so a wrong guess fails loudly unless errors are mapped to zeros | L7 |
| C5(a) | **No** for the size clause (it would assert its own fixture) | IP5/IP6 ground the size for orientation 1 | L15 |
| C5(b) | Yes | IP5 | — |
| C5(c) | Yes | IP5 | — |
| C6(a) | Preview yes; output **no** (16-bit vs "8-bit channel") | IP1/IP2 ground the equal bytes | L9 |
| C6(b) | Yes | IP1 (exposure is a filter input) | — |
| C7(a) | Yes, but it cannot fail on an always-zero mask | IP7 grounds repeatability | L6 |
| C8(a) | **No**: `run()` is not callable; the identity is not observable | — | L10, L11, L19 |

## Trace verification
Every row traces to an entry that supports it. C3's trace to MC-ND16 §A.4 is weak, because that section is the *fit*.
The matrix convention its test needs is only implied there (L4). Ledger entries the master plan assigns to NE3 (§10):
M-ND5 is served by C6, and M-ND11 by C6(a) and (b). NE3 also serves M-ND12 (C7, IP7) and M-ND16 (C3(c)). No entry the
phase claims is unserved.

## Phase size
8 criteria and 16 rows. L5 adds one row inside C6, so the criterion count stays at 8.

## Write perimeter of this session
This file only. Nothing else was edited, no code was touched, no commit was made, and no archgraph exists (§11).
