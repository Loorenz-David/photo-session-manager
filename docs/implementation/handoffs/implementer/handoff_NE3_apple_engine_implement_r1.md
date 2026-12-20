---
plan: NE3_apple_engine
role: implement
round: 1
state: DONE
date: 2026-12-20
actor: claude-opus-5.5 (pipeline-implementer)
---
# NE3_apple_engine — implement r1

## What was built
- **The app can now develop a RAW itself on a Mac.** A new adapter crate, `crates/apple-engine`
  (`psm-apple-engine`), opens a RAW with Apple's RAW engine and returns pixels. The decoder is pinned
  to version `"8"`, lens correction is on, and every tone setting is fixed at a neutral value, so the
  result is flat, scene-linear light. Exposure, white balance (absent = as shot), noise reduction,
  detail, moiré and sharpening come from the recipe. The camera baseline's colour matrix is applied
  in linear light. A preview is the whole photo at 2560 px on the long edge; an output is the whole
  photo at full size, never in bands. `finish` turns the linear frame into sRGB pixels: 8-bit for a
  preview, 16-bit for an output.
- **The analysis picture and the Subject mask.** One 2560 px neutral rendition per RAW. Vision's
  foreground mask (request revision 1, all instances) is computed on it as a soft 8-bit mask. When
  Vision finds nothing, the mask is all zeros; when Vision fails, the result is an error.
- **The engine identity**: `{adapter: 1, raw_decoder: "8", vision:
  "VNGenerateForegroundInstanceMaskRequest@1", os_build: <macOS build>}`. Building the engine and
  asking its identity touch no framework. The frameworks open at warm-up or first use.
- **The app binds it at start.** `run()` calls `bind_platform_engine(&app.develop)` right after
  `App::open`. On an error the lane keeps `NoEngine`. `DevelopRuntime::identity()` was added.
- **`develop_check`**, an example binary for checking a real RAW by hand.
- **Guide updated**: README line 3 and the repo map, `02` native section, `03` H3/H7, `05` test commands.

## Tests → criterion rows
Commands: `PSM_APPLE_TESTS=1 PSM_TEST_RAW=$PSM_TEST_RAW cargo test -p psm-apple-engine` → **16 passed**
(the frameworks were *not* refused in this session, so class B and C ran here);
`cargo test -p psm-desktop --lib ne_tests::` → 1 passed.

| Row | Test | Class | Shape as the row specifies? |
|---|---|---|---|
| C1(a) | `pure::ne3_c1a_raw_stage_maps_recipe_units` | A | yes: `exposure_ev == 31.0_f32/100.0`, `Some(4500.0)`, `Some(-2.0)`, `"8"`, lens on, draft off |
| C1(b) | `pure::ne3_c1b_absent_white_balance_is_as_shot` | A | yes: both `None` (as shot) |
| C1(c) | `pure::ne3_c1c_preview_and_output_geometry` | A | yes: scale `2560/9504`, 2560 × 1707; output scale 1, 9504 × 6336 |
| C1(d) | `pure::ne3_c1d_portrait_preview_size` | A | yes: 1707 × 2560 |
| C2(a) | `pure::ne3_c2a_identity_is_the_adapters` | A | yes: the whole canonical object equals `{adapter, "8", vision, sw_vers -buildVersion}` |
| C3(a) | `frameworks::ne3_c3a_identity_matrix_leaves_the_pixels` | B | yes: bit-equal (L3) |
| C3(b) | `frameworks::ne3_c3b_cyclic_matrix_permutes_the_channels` | B | yes: bit-equal to the input permuted r←g, g←b, b←r (L4). Stronger than "≤ 1/65535" |
| C3(c) | `frameworks::ne3_c3c_no_baseline_is_an_empty_chain` | B | yes: `output == input` |
| C4(a) | `frameworks::ne3_c4a_plain_white_rendition_gives_an_all_zero_mask` | B | yes: size, 8-bit length, every value 0, `Ok` |
| C5(a) | `real_raw::ne3_c5a_raw_info_reads_the_cameras_facts` | C | yes (L15): `camera_key ≠ UNKNOWN`, `f35 > 0`, orientation 1…8, as-shot temperature > 0 |
| C5(b) | `real_raw::ne3_c5b_preview_is_2560_on_the_long_edge` | C | yes: long 2560, short = round(2560 × short / long) |
| C5(c) | `real_raw::ne3_c5c_output_frame_is_the_native_size` | C | yes |
| C6(a) | `real_raw::ne3_c6a_one_recipe_renders_the_same_twice` | C | yes: preview ≤ 1 (8-bit), output ≤ 257 (16-bit, L9) |
| C6(b) | `real_raw::ne3_c6b_another_exposure_renders_differently` | C | yes |
| C6(c) | `real_raw::ne3_c6c_the_baseline_matrix_reaches_the_develop` | C | yes (L5) |
| C7(a) | `real_raw::ne3_c7a_the_subject_mask_repeats` | C | yes: byte-equal, the rendition's size, long edge 2560, at least one value non-zero (L6) |
| C8(a) | `apps/desktop/src-tauri/src/ne_tests.rs::ne3_c8a_start_binds_the_platform_engine` | app | yes: starts with no engine and the Health `engine` entry present; after `bind_platform_engine`, `identity()` has `adapter` = `DEVELOP_ENGINE_VERSION` and `raw_decoder = "8"`, and the Health entry is gone. The Vision string is not asserted (L19) |

Reverse direction: every test in these files is in the table; there are no orphan tests. **No red
baseline was recorded**: I wrote the tests after the production code first compiled, and I did not
reconstruct one.

## Assumptions
- **Neutral tone settings (L1):** `boostAmount`, `boostShadowAmount`, `localToneMapAmount`,
  `contrastAmount` and `extendedDynamicRangeAmount` are all 0. Gamut mapping and highlight recovery
  are set explicitly to on (the filter's own defaults). `baselineExposure` and `shadowBias` keep the
  decoder's per-camera values. They are camera calibration and change only with the decoder or the
  macOS build, both of which are in the identity. A reviewer who reads L1's "every float property"
  strictly may want them pinned too. The values listed in L1 are all set.
- **Detail scale (L13):** noise, detail and moiré use control / 100; sharpening uses control / 1000.
  The scale is monotonic, 0 = off, and always set.
- **The linear frame** is half float (`Rgba16Float`) in extended linear sRGB. C3's fixture is tagged
  extended linear sRGB.
- **The analysis rendition's neutral settings** are the develop's neutral RAW stage: exposure 0, as
  shot, every detail amount 0, scene-linear tone, sRGB 8-bit, 2560 px. On the test RAW Vision masked
  the foreground well on this flat picture.
- **`os_build`** comes from `sysctl kern.osversion` and is cached for the process.
- **The oriented size** is the RAW filter's output extent at scale 1 with lens correction on. For
  orientation 1 this equals `nativeSize` (IP5). Portrait files (orientation 6/8) are still unprobed;
  try-out step 5 covers them.
- **Warm-up** creates the context, loads the RAW engine's camera list, and runs the mask once on a
  small grey picture.

## Deviations
- `objc2-core-foundation` was added to the crate's macOS dependency list (master plan §4.1 lists the
  others). The code needs it for `CGRect`, `CGSize` and `CFString`. No new package entered
  `Cargo.lock` besides `psm-apple-engine`: the lock change is only feature unification of crates
  that were already locked.
- The Tracker actor is `opus`, because this session ran on Claude Opus 5.5. The prompt template
  says `codex`.

## Files changed
Production and tests (checkpoint `5cf48442`, exactly these 23 paths): `Cargo.toml`, `Cargo.lock`,
`crates/apple-engine/{Cargo.toml, src/{lib,params,context,info,raw,vision}.rs,
tests/engine/{main,pure,frameworks,real_raw}.rs, examples/develop_check.rs}`,
`apps/desktop/src-tauri/Cargo.toml`, `apps/desktop/src-tauri/src/lib.rs` (`#[cfg(test)] mod ne_tests;`,
`bind_platform_engine`, the call in `run()`), `apps/desktop/src-tauri/src/ne_tests.rs`,
`crates/integrations/src/develop/mod.rs` (`identity()`), `docs/guide/{README,02_architecture,
03_rules_and_principles,05_working}.md`, `docs/implementation/plans/NE3_apple_engine.md` (Tracker line,
Review log). This handoff is outside the commit; the runner commits it.
Mutation-probe files: none (flow §4). Scratch output went only to `/private/tmp/claude-501/ne3probe/`
(a JXA defaults probe, the develop_check output, the suite log), outside the repo.
Architecture graph: none in this repo.

## Checkpoint SHA
`5cf48442` — `CHECKPOINT (not approved): NE3_apple_engine implement r1`. The tree was clean after it.

## Stamp
Closing gate, run once, one command after the other (master plan native §7.3), on tree `5cf48442`'s
contents before the commit:
1. `cd apps/desktop && npm run build` → built.
2. `cargo test --workspace --no-fail-fast` (stdout to a file) → exit 101. All lines were green
   except the suite program: 2884 passed, 4 failed. The failures were
   `ucn_settings_log::ucn_c4a/b/c` ("Bad file descriptor", master plan §7.7's descriptor case) and
   `p29_master_and_output_render::c8b_condition_label_and_unreviewed_photos_do_not_block`
   (`NotFound("job-2")`, a Capture One render job path that this phase does not touch). I re-ran
   only those files in the foreground:
   `cargo test -p psm-testkit --test suite -- p29_master_and_output_render:: ucn_settings_log::`
   → **29 passed, 0 failed**. The apple-engine program passed 16, `psm-desktop` lib passed 174, and
   `p01_storage_identity` was green.
3. `cargo clippy --workspace --all-targets -- -D warnings` → exit 0.
4. `cargo fmt --all -- --check` → exit 0.
5. `cd apps/desktop && npm run typecheck` → exit 0.
6. `npm test` → 351 files, 2 457 tests passed.

H7 grep (`objc2_core_image|objc2_vision|CIRAW|VNGenerate` over core, infra, integrations and
src-tauri src) → no match.

## Manual try-out
On the test RAW in this session: decoder 8, 9504 × 6336, warm preview 366 ms develop + 9 ms finish,
the repeat preview was byte-equal, mask 66 ms, full size 0.67 s. The preview was upright and
lens-corrected, and the mask lined up with the foreground.
1. `cargo run -p psm-apple-engine --example develop_check -- <path to a .ARW> ~/Desktop/develop-check --full`
2. Open `~/Desktop/develop-check/preview.jpg`. You should see the photo, lens-corrected and flat with
   low contrast; the look adds tone in a later phase.
3. Open `mask.png`: it is white where Vision sees the foreground.
4. The printed lines show decoder `8`, the size, and each step's milliseconds.
5. If you have a photo taken with the camera on its side, run step 1 on it and say whether the
   preview is upright. This has not been checked yet.
6. Start the app: Health no longer shows "Photo engine".

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
