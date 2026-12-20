---
phase: NE3_apple_engine
title: The Apple adapter crate — RAW stage on Apple's RAW engine with the decoder pinned, the camera baseline, one render geometry per purpose, the analysis rendition and the Subject mask, bound in the app
difficulty: high
projection: done (r0 2026-12-20 AMENDMENTS_REQUIRED; L1–L19 folded in Amendments v2 by the orchestrator; no new round)
implementer: default
depends_on: [NE2_engine_ports_and_lane]
---
# NE3 — The Apple engine (book `10M` MC-ND11, MC-ND12 §1, §3, MC-ND13 §1; `10K` NS1, MC-ND2 step 1, MC-ND6)

**Tracker:** APPROVED (2026-12-20, opus; review r1 APPROVED_WITH_NOTES: 17 rows verified, class A/B/C 16/16 on `$PSM_TEST_RAW` re-run by the reviewer, `ne3_c8a`, clippy, fmt, typecheck green, H7 grep clean; 4 backlog notes)

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of
`plans/NE2_engine_ports_and_lane.md` reads APPROVED.)

## Goal
`crates/apple-engine`: `AppleEngine` (`DevelopEngine`) and `AppleAnalysis` (`Analysis`) on Core Image's RAW filter and
Vision, with everything MC-ND11 §3 needs for repeatable bytes, bound to the process's `DevelopRuntime` when the app
starts on macOS.
**Not here:** the adjustment stack beyond what the RAW stage itself takes (exposure, white balance, noise reduction,
sharpening, lens correction, the baseline matrix); curves, colour balance, the colour editor, masks used in a render
and the matched transform (NE7); the perspective warp (NE16); any file written into the data directory (PC-6: the
adapter returns pixels; NE4 writes files).

## Read first
`docs/process/flow.md` §4, §4A, §6, §6A · `master_plan_native.md` §3 (H7, public repository), §4.1, §4.2, §5 PC-6, PC-7,
**§7.4, §7.5** · book `10M` **MC-ND11, MC-ND12, MC-ND13 §1**, MC-ND8 §7–§8 · book `10K` §The adjustment set, MC-ND2 ·
evidence `native_develop_r0_r1.md` (§R0, §Work Mac timing, **§Inventory probes IP1–IP11**) ·
`tools/spikes/native_develop/inventory/` (`det.js`, `info.js`, `mask.js`, `hook.js`: the calls that were measured) ·
`crates/illustrate/src/vision.rs` (Vision through `objc2-vision`, the pattern to follow) ·
`~/.cargo/registry/src/*/objc2-core-image-0.3.2/src/generated/{CIRAWFilter.rs, CIContext.rs, CIImage.rs}`.

## Files expected to change
`Cargo.toml` (workspace member `crates/apple-engine`, appended), `Cargo.lock`, `crates/apple-engine/Cargo.toml` (new),
`crates/apple-engine/src/{lib.rs, raw.rs, context.rs, params.rs, info.rs, vision.rs}` (new),
`crates/apple-engine/tests/engine/{main.rs, pure.rs, frameworks.rs, real_raw.rs}` (new),
`crates/apple-engine/examples/develop_check.rs` (new), `apps/desktop/src-tauri/Cargo.toml` (depends on
`psm-apple-engine`), `apps/desktop/src-tauri/src/lib.rs` (`run()`: `set_engine` then `start_lane`),
`docs/guide/README.md` (line 3 of "six lines"; the repo map), `docs/guide/02_architecture.md`,
`docs/guide/03_rules_and_principles.md`, `docs/guide/05_working.md`.

## Core mechanisms (the only functions that may have unit tests)
`psm_apple_engine::params` (pure, no framework call): `raw_stage(recipe, info, geometry) -> RawStageParams` (recipe
units → the RAW filter's values), `scale_for(geometry, native_size)`, `preview_size(native_size)`.

## Tasks (in order)
1. The crate (master plan §4.1), macOS dependencies under `cfg(target_os = "macos")`; on another target `AppleEngine::new`
   returns `Error::EngineUnavailable` (compiles, never called here).
2. `context.rs`: one `CIContext` created with the working colour space (extended linear sRGB) and working format
   (`RGBAh`) set explicitly (MC-ND11 §3).
3. `info.rs`: `raw_info` — the oriented `nativeSize`, orientation, EXIF Make, Model and `FocalLengthIn35mmFormat`, as-shot
   temperature and tint.
4. `params.rs` + `raw.rs`: `develop` builds the RAW filter from the request: decoder version set explicitly to the
   identity's (`"8"`), lens correction on, draft mode off, exposure, temperature and tint (absent = as shot), noise
   reduction, detail, moiré, sharpening; the camera baseline's matrix applied in linear light through the RAW filter's
   linear-space hook (IP9: it runs in the lens-corrected frame); `baseline: null` applies nothing. Geometry: preview =
   the whole image at `scaleFactor = 2560 / long edge`; output = the whole image at full size, never in bands.
   `finish` in this phase converts the linear frame to the requested 8-bit or 16-bit pixels (its stack arrives in NE7).
5. `vision.rs`: `rendition` (MC-ND12 §1: pinned decoder, lens correction on, as-shot white balance, exposure 0, the
   adapter's fixed neutral settings, no baseline, 2560 on the long edge) and `subject_mask` (all foreground instances,
   request revision set explicitly to 1, 8-bit, the rendition's size; no instance → an all-zero mask, not an error).
6. `identity()`: `{adapter: DEVELOP_ENGINE_VERSION, raw_decoder: "8", vision: "VNGenerateForegroundInstanceMaskRequest@1",
   os_build: <the macOS build string>}`; `warm_up` opens the frameworks once (the ~5 s of the evidence).
7. `examples/develop_check.rs`: `develop_check <RAW> <out dir> [--full]` prints the identity, the RAW's info and the
   milliseconds of each step, and writes `preview.jpg`, `mask.png` (and `full.jpg` with `--full`) into the out dir.
8. Bind in `run()`. Guide: README line 3, the crate, the gated test classes, the H7 grep.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| NE3·C1(a) | `params::raw_stage` (class A) | a recipe with exposure 31, temperature 4500, tint −20, no baseline; the identity's decoder | `exposure_ev = 0.31`, `temperature = 4500`, `tint = −2.0`, `decoder = "8"`, `lens_correction = true`, `draft = false` | MC-ND8 §2, MC-ND11 §1 |
| NE3·C1(b) | same | temperature and tint absent | the params carry "as shot" for both (no neutral value is set) | MC-ND8 §2 |
| NE3·C1(c) | `params::scale_for`, `preview_size` | native 9504 × 6336, purpose preview; purpose output | preview: scale `2560 / 9504`, size 2560 × 1707; output: scale 1, size 9504 × 6336 | MC-ND11 §3, IP5 |
| NE3·C1(d) | same | native 6336 × 9504 (a portrait frame) | preview size 1707 × 2560 | MC-ND13 §1 |
| NE3·C2(a) | `AppleEngine::identity` (class A) | — | `adapter` = `DEVELOP_ENGINE_VERSION`, `raw_decoder = "8"`, `vision = "VNGenerateForegroundInstanceMaskRequest@1"`, `os_build` a non-empty string equal to `sw_vers -buildVersion` | MC-ND11 §1 |
| NE3·C3(a) | `develop` on the linear-space chain (class B: the chain applied to an image the test draws) | a baseline whose matrix is the identity | output pixels equal the input's | MC-ND16 §A.4, 10K NS3 |
| NE3·C3(b) | same | a baseline matrix that swaps red and blue | each output pixel is the input with red and blue swapped (≤ 1 of 65535 per channel) | MC-ND16 §A.4 |
| NE3·C3(c) | same | `baseline: null` | the chain is empty: output equals input exactly | MC-ND8 §8, M-ND16 |
| NE3·C4(a) | `AppleAnalysis::subject_mask` (class B) | a rendition the test draws: plain white | a mask of the rendition's size, 8-bit, every value 0; no error | MC-ND12 §3 |
| NE3·C5(a) | `raw_info` (class C, `PSM_TEST_RAW`) | the RAW | width × height equal the oriented native size the RAW filter reports; `camera_key(make, model)` is not `UNKNOWN` | MC-ND13 §1, MC-ND8 §7 |
| NE3·C5(b) | `develop` + `finish`, purpose preview (class C) | default recipe | long edge 2560; short edge = round(2560 × short / long) | MC-ND11 §3, IP5 |
| NE3·C5(c) | `develop`, purpose output (class C) | default recipe | the frame's size equals `raw_info`'s native size | MC-ND13 §1 |
| NE3·C6(a) | `develop` + `finish` twice in one process (class C) | one recipe (exposure 31, temperature 4500), purpose preview; then purpose output | each pair differs by at most 1 per 8-bit channel at every pixel | MC-ND11 invariant, M-ND11, M-ND5 |
| NE3·C6(b) | same (class C) | exposure 31 against exposure 32 | the two previews differ (so C6(a) cannot pass on a constant image) | M-ND11 |
| NE3·C7(a) | `rendition` + `subject_mask` twice (class C) | the RAW | the two masks are byte-equal; size = the rendition's (long edge 2560) | MC-ND12 §3, M-ND12, IP7 |
| NE3·C8(a) | the desktop app's start on a Mac (`ne_tests.rs`, the mock Tauri app) | `run()`'s engine binding with `AppleEngine` | `DevelopRuntime`'s identity is the adapter's (`raw_decoder = "8"`); Health has no `engine` entry | 10K MC-ND5, MC-ND15 §5 |

## Delegated choices (decide the smallest option; record under Assumptions)
- The adapter's fixed neutral settings for the analysis rendition (they are part of `DEVELOP_ENGINE_VERSION`); record
  the values in the crate's `lib.rs` doc comment.
- How recipe units map to Apple's 0…1 or 0…N amounts for sharpening, noise reduction, detail and moiré (monotonic;
  0 = off); record the table in `params.rs`.
- Pixel format of `LinearFrame` (16-bit float or 16-bit integer), as long as the repeat rows hold.
- How `os_build` is read (`sysctl kern.osversion` or Foundation).

## Manual try-out (owner or orchestrator; this Mac or the work Mac; about 5 minutes)
1. Pick one RAW from a real session (it is only read): `cargo run -p psm-apple-engine --example develop_check -- <path to a .ARW> ~/Desktop/develop-check --full`
2. Open `~/Desktop/develop-check/preview.jpg`: the photo, lens-corrected, in neutral colour (no look yet).
3. Open `mask.png`: white where the piece is.
4. The printed lines show the decoder (`8`), the size (9504 × 6336) and the times; on the work Mac a preview should take
   well under 2 s after the first one.
5. If you have a photo taken with the camera turned on its side, run step 1 on it too and tell the orchestrator whether
   the preview is upright (the evidence has not checked such a file yet).
6. Start the app: Health no longer shows "Photo engine".

## Guide files
`docs/guide/README.md` (six lines, line 3: the app develops RAWs itself through `crates/apple-engine`; Capture One is the
other source until retired; repo map row), `docs/guide/02_architecture.md` (the crate, PC-6), `docs/guide/03_rules_and_principles.md`
(H3 as rewritten; H7 grep), `docs/guide/05_working.md` (the test classes and `develop_check`).

## Notes
- **Test classes** (master plan §7.4): rows marked class B need `PSM_APPLE_TESTS=1`; class C also `PSM_TEST_RAW`. The
  implementer runs `PSM_APPLE_TESTS=1 cargo test -p psm-apple-engine`; if its sandbox refuses the frameworks it quotes
  the refusal in the handoff and the orchestrator runs it outside. Class C is run by the orchestrator on the dev Mac
  before review; the command and its result go into this Review log.
- Projection: every row's shape against master plan §7.5; whether a row asserts Apple's behaviour instead of our seam
  (C4(a) asserts our "no instance → zeros" rule, not what Vision finds).
- Rule 13: no row pins the owner's camera model, a file name or a pixel value of a real photo.
- IP6: orientation 6/8 is unprobed; C1(d) fixes our arithmetic only. Try-out step 5 collects the fact.

## Amendments v2 (projection r0, 2026-12-20; orchestrator; these win over the text above where they differ)
Source: `handoffs/reviewer/handoff_NE3_apple_engine_projection_r0.md` (L1–L19). Every proposed routing is accepted as
written there, with the recommended option where it offers two; the points below are the binding wording.

- **L1 (scene-linear develop; book 10K MC-ND2 step 1, 10M MC-ND16 §A.2).** Every float property of the RAW filter is
  **set explicitly** on every filter, and the values are listed in `lib.rs`'s doc comment (they belong to
  `DEVELOP_ENGINE_VERSION`): `boostAmount = 0`, `localToneMapAmount = 0`, `boostShadowAmount`, `contrastAmount`,
  `extendedDynamicRangeAmount` at stated neutral values. The `LinearFrame` is scene-linear; tone comes from the baseline
  tone curve and the look (NE7). Try-out step 2 reads: "flat, low contrast: the look adds tone in a later phase".
  NE5's native preview stays flat until NE7 (note carried to NE5).
- **L2.** Seam: `psm_apple_engine::raw::apply_linear_chain(frame: &LinearFrame, baseline: Option<&ResolvedBaseline>)
  -> Result<LinearFrame>` (`pub`, class B); `develop` builds its `linearSpaceFilter` through the same function. C3's
  Boundary is this function.
- **L3.** C3 fixture: an RGBA half-float image whose values are exactly representable in half, in the seam's colour
  handling (extended linear sRGB tag, or untagged with colour management off: record which), compared in the
  `LinearFrame`'s own units. C3(a) and C3(c) bit-equal; C3(b) bit-equal to the permuted input.
- **L4.** Convention `out_i = Σ_j m[i][j] · in_j` (row *i* = output channel *i*). C3(b) uses the cyclic permutation
  `[[0,1,0],[0,0,1],[1,0,0]]` (r←g, g←b, b←r).
- **L5.** New row **C6(c)** (class C): one recipe with the cyclic-permutation baseline vs `baseline: null`, purpose
  preview → the previews differ.
- **L6.** C7(a) adds: "and at least one value is non-zero".
- **L7.** Task 5: Vision's three "nothing found" shapes (nil results, empty array, observation with empty
  `allInstances`) give the all-zero mask; a perform or scaled-mask error is `Err`, never zeros.
- **L8 (delegated, recommended).** The Subject mask's float → 8-bit rule is soft, `round(clamp(v,0,1)·255)`; part of
  `DEVELOP_ENGINE_VERSION`; recorded in `lib.rs`.
- **L9.** C6(a): output pairs (16-bit) compare `|a−b| ≤ 257`; preview pairs compare 8-bit values as written.
- **L10.** `run()` calls `bind_platform_engine(&app.develop)`: on macOS it builds `AppleEngine`/`AppleAnalysis` and
  calls `set_engine`; on an error it keeps `NoEngine`. Add `DevelopRuntime::identity() -> Result<EngineIdentity>`;
  `crates/integrations/src/develop/mod.rs` and `apps/desktop/src-tauri/src/ne_tests.rs` (with its
  `#[cfg(test)] mod ne_tests;` line) join Files. C8(a): the test builds `TestApp`, calls the same function, and asserts
  `identity()` is the adapter's (`adapter`, `raw_decoder = "8"`).
- **L11.** `AppleEngine::new()` and `identity()` make no Core Image or Vision call; the `CIContext` and the Vision
  request are created lazily at `warm_up` or first use; `identity()` reads constants and the OS build only.
- **L12.** The decoder set on the filter is the adapter's constant `RAW_DECODER = "8"` (the one `identity()` reports);
  `recipe.engine` only feeds the key. C1(a)'s input loses "the identity's decoder".
- **L13.** Fixed control → property table: `noise_luma→luminanceNoiseReductionAmount`,
  `noise_colour→colorNoiseReductionAmount`, `noise_detail→detailAmount`, `moire→moireReductionAmount`,
  `sharpening_amount→sharpnessAmount`; `sharpening_radius`/`threshold` are NE7's (ignored here). Only the scale stays
  delegated (monotonic, 0 = off, always set explicitly).
- **L14.** Not here: the baseline's tone curve (NE7's curve stage) and LUT (not in the first build); NE3 ignores both.
- **L15.** C5(a) reads: `camera_key(make, model)` ≠ `UNKNOWN`; `f35` is `Some(> 0)`; `orientation` in 1…8; the
  as-shot temperature is `Some(> 0)`. (Size is proven by C5(b), C5(c).)
- **L16 (delegated).** Field types of `RawStageParams` are the implementer's; tests compare with the same expression
  type (e.g. `31.0_f32/100.0`); "as shot" = `None`.
- **L17 (delegated).** `libc` may be a macOS dependency; `image` and `serde_json` may be dev-dependencies; record them.
- **L18.** Task 8: `run()` binds the platform engine after `App::open`; the lane is already started there and re-warms
  on `set_engine`. No `start_lane` call.
- **L19.** `ne_tests.rs` asserts `raw_decoder = "8"` and `adapter`, never the Vision string (H7 grep).
- **Real RAW for class C rows:** the orchestrator provides `PSM_TEST_RAW` (an A7R V landscape RAW outside the repo).
  Never write its path into a committed file; refer to it as `$PSM_TEST_RAW`.

## Review log

### 2026-12-20 — implement r1 (Claude Opus 5.5, `pipeline-implementer`)
**Built.** `crates/apple-engine` (`psm-apple-engine`): `params.rs` (pure: `raw_stage`, `rendition_stage`, `scale_for`,
`preview_size`, `RAW_DECODER = "8"`, the neutral constants, the detail-amount table), `context.rs` (the one lazy
`CIContext`, working space extended linear sRGB, working format `RGBAh`), `info.rs` (`raw_info`), `raw.rs` (`develop`,
`finish`, `pub apply_linear_chain`; the baseline's `CIColorMatrix` hung on `linearSpaceFilter` through the same
`linear_chain` function), `vision.rs` (`rendition`, `subject_mask`), `lib.rs` (`AppleEngine`, `AppleAnalysis`,
`DEVELOP_ENGINE_VERSION = 1`, `VISION_REQUEST`, identity with `os_build` from `sysctl kern.osversion`; the doc comment
lists every value version 1 fixes). `examples/develop_check.rs`. `DevelopRuntime::identity()` (L10).
`bind_platform_engine` in the desktop `lib.rs`, called in `run()` right after `App::open` (L18: no `start_lane`).
Guide README line 3 + repo map, `02` §Native development, `03` H3 row and the H7 grep note, `05` test commands.

**Commands and results** (this session, dev Mac, macOS 25F84; `PSM_TEST_RAW` = the orchestrator's A7R V RAW, outside
the repo): `PSM_APPLE_TESTS=1 cargo test -p psm-apple-engine` → 16 passed (class A 5, B 4, C 7; 10.2 s); the
frameworks were not refused in this session. `cargo test -p psm-desktop --lib ne_tests::` → 1 passed.
`cargo run -p psm-apple-engine --example develop_check -- $PSM_TEST_RAW <scratch> --full` → decoder 8, 9504 × 6336,
orientation 1, preview develop 366 ms + finish 9 ms (warm), repeat preview byte-equal, rendition 373 ms, mask 66 ms
(2560 × 1707, 5 % set), full size 514 ms + 154 ms; preview upright and lens-corrected, mask aligned with the
foreground (looked at by eye).

**Judgment calls (delegated choices).**
- Neutral tone settings (L1): `boostAmount`, `boostShadowAmount`, `localToneMapAmount`, `contrastAmount`,
  `extendedDynamicRangeAmount` all 0. Gamut mapping and highlight recovery set explicitly on (the filter's defaults).
  `baselineExposure` and `shadowBias` are left at the decoder's per-camera values (they are the camera calibration of
  the pinned decoder; they move only with `raw_decoder` / `os_build`). Probed defaults on the test RAW: boost 1,
  boost shadow 0.9, local tone map 0 (unsupported), EDR 0, contrast 0, sharpness 1, colour NR 0.5.
- Detail scale (L13): noise, detail, moiré = control / 100; sharpening = control / 1000; all set explicitly (recipe
  default 0 = off).
- `LinearFrame` = `Rgba16Float` (half), extended linear sRGB; C3's fixture is tagged extended linear sRGB (L3).
- Analysis rendition's neutral settings = the develop's neutral RAW stage (exposure 0, as shot, detail amounts 0,
  scene-linear tone), sRGB RGBA8 at the preview geometry.
- `os_build` from `sysctlbyname("kern.osversion")` (`libc`, L17), cached per process.
- Oriented size = the RAW filter's output extent at scale 1 with lens correction on (= `nativeSize` for orientation
  1, IP5; oriented by construction for 6/8, which stays unprobed: try-out step 5).
- A preview's bounds are the `preview_size` rectangle at the extent's origin over the image clamped to its extent, so
  a fractional extent edge is never transparent (on the test RAW the extent is exactly 2560 × 1707).
- `warm_up` makes the context, loads the RAW engine's camera list and runs the mask request once on a 64 × 64 grey
  image (warm-up 362 ms in the example, after the first process start).
- Dependencies: `objc2-core-foundation` added to the crate's macOS list (needed for `CGRect`/`CGSize`/`CFString`);
  `libc`; dev `image` (jpeg, png) and `serde_json`. No new package in `Cargo.lock` besides `psm-apple-engine` (only
  feature unification of crates already locked).

**Deviations.** None from the rows. Tracker actor is `opus` (the session ran on Claude Opus 5.5; the prompt template
says `codex`). No red baseline was recorded before the production code (tests written after the first compile).

**Suite notes.** The one full run (`cargo test --workspace --no-fail-fast`, stdout to a file) had 4 red in the suite
program: `ucn_settings_log::ucn_c4a/b/c` ("Bad file descriptor", the §7.7 descriptor case) and
`p29_master_and_output_render::c8b…` (`NotFound("job-2")`, a Capture One render job; no file of this phase is on its
path). Re-run in the foreground: `cargo test -p psm-testkit --test suite -- p29_master_and_output_render::
ucn_settings_log::` → 29 passed. `p01_storage_identity::c1a` (NE2's note) was green.


### 2026-12-20 — review r1 (Claude Opus 5.5, `pipeline-reviewer`): APPROVED_WITH_NOTES
**Gate:** Tracker IMPLEMENTED; checkpoint `5cf48442` exists. **Perimeter:** `git show --stat 5cf48442` = the handoff's 23
paths (the plan's Files list plus L10's `crates/integrations/src/develop/mod.rs` and `ne_tests.rs`); nothing extra or
missing. HEAD `88d76563` adds only the implement handoff and this review's prompt.

**Commands and results** (dev Mac, macOS 25F84, one at a time, foreground; master plan §7.4 class C record):
`PSM_APPLE_TESTS=1 PSM_TEST_RAW=$PSM_TEST_RAW cargo test -p psm-apple-engine` → 16 passed (A 5, B 4, C 7; 7.75 s; no
`skipped` line). `cargo test -p psm-desktop --lib ne_tests::` → 1 passed. `cargo clippy --workspace --all-targets -- -D
warnings` → exit 0. `cargo fmt --all -- --check` → exit 0. `npm run typecheck` → exit 0. H7 grep over core, infra,
integrations, src-tauri src → no match. Full suite: the implementer's stamp stands (4 red re-run green in the
foreground; none on this phase's paths).

**Variation (new evidence).** `develop_check` on a second A7R V RAW (not `$PSM_TEST_RAW`, a session RAW under the
owner's Downloads, only read) with `--full`: decoder 8, 9504 × 6336, orientation 1, warm preview 388 ms + 9 ms, repeat
preview byte-equal, rendition 386 ms, mask 70 ms (40 % set), full 532 + 210 ms; preview upright, flat, lens-corrected;
mask aligned with the piece (looked at). Portrait search: Spotlight finds 1 629 `.ARW` under `~`, none portrait
(`kMDItemOrientation = 1` → 0 hits), so IP6 remains the owner's try-out step 5.

**Verified correct.** C1(a)–(d): `params::raw_stage`/`scale_for`/`preview_size` are pure and the tests compare exact
values (tint −20 → −2.0, as-shot = `None`, 2560 × 1707 and 1707 × 2560 by integer rounding half up). C2(a): identity
compared as the whole canonical object against `sw_vers -buildVersion`; `new()`/`identity()` touch no framework (L11:
`os_build` via `sysctlbyname`, context and Vision lazy). C3(a)–(c): `apply_linear_chain` is the same `linear_chain`
`stage_image` hangs on `setLinearSpaceFilter`; fixture tagged extended linear sRGB = the working space, half-exact
values, bit-equal compares; the cyclic matrix follows L4's row convention. C4(a): `subject_mask` returns zeros for the
three L7 "nothing" shapes and `Err` on a perform or scaled-mask error. C5(a)–(c), C6(a)–(c), C7(a): exact row shapes,
L9's 257 tolerance on the 16-bit pair, L6's non-zero clause, L5's baseline-vs-null row. C8(a): `run()` calls
`bind_platform_engine(&app.develop)` right after `App::open` (L18, no `start_lane`); the test calls the same function on
`TestApp::without_engine()` and observes identity and the Health `engine` entry disappearing; no Vision string (L19).
Every float property L1 names is set on every filter; the L13 table is in `params.rs`; the decoder is pinned at `open`
and refused when not offered. Defaults of the detail controls in core are 0, so "absent = off" matches the recipe's
own defaults. H1–H8: no external write; RAWs opened read-only (H2); pixel work behind the ports (H3); H7 clean;
`psm-core` gains no framework dependency (H8). Guide files updated (README line 3 + map, 02, 03, 05).

**Findings:** none blocking. **Notes (backlog):** (1) `baselineExposure`/`shadowBias` left at the decoder's per-camera
values (L1 says "every float property"; same bytes today, carry to NE7); (2) IP6 portrait still unprobed (no portrait
RAW on this Mac); (3) `raw::stage_info` builds a `RawInfo` with `orientation: 1` and no camera facts, used only for
the size (carry to NE7); (4) `p29…c8b` red once in the full run with `NotFound("job-2")`, green on re-run (watch).
Mutation-probe files: none (flow §4). Scratch output: `/tmp/ne3_review_out/` only.
