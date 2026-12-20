---
plan: NE7_adjustment_stack
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-20
actor: opus
---
# NE7_adjustment_stack: review r1

**Gate.** The plan's Tracker line read IMPLEMENTED, and checkpoint `d0ea4d39` exists in `git log`. Passed.
**Mode.** First review. Process per `docs/process/flow.md`: no mutation probes and no production edits. Authority order: the plan's Amendments v2 (L1–L24) over its text, and book 10K/10M.
**Verdict.** CHANGES_REQUESTED, with two blocking findings:
- F1 (B4): C2(c) is red when the class B tests run outside the sandbox.
- F2 (B1): the adjustment stack runs as a CPU loop, not as L1's Metal kernels, and is an order of magnitude slower.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. Both findings follow from the plan and the book.

## Verified correct
- **Perimeter.** `git show --stat d0ea4d39` lists exactly the 30 paths the handoff declares, including its disclosed deviations: `domain/develop.rs`, `mechanisms/develop.rs`, `sqlite/store.rs`, `apple-engine/Cargo.toml`, `p05_capture_arrival.rs` and `ne4_shadow.rs`. HEAD differs from the checkpoint only by the implement handoff and the review prompt.
- **Checks I ran** (outside the sandbox, one cargo command at a time, in the foreground):
  - `PSM_APPLE_TESTS=1 PSM_TEST_RAW=<A7R V .ARW, outside the repo> cargo test -p psm-apple-engine` → 28 passed, **1 failed** (F1).
    - Class A: C1(a–c).
    - Class B: C2(a), C2(b), C3(a–d), C4(a–b).
    - Class C: C8(a) and every NE3 row.
  - `cargo test -p psm-testkit --test suite native::ne7_masks::` → 6/6.
  - `cargo test -p psm-testkit --test suite cr32_` → 59/59 (the new SQL literals pass the query-plan guard).
  - `develop_check --look` with the try-out look, in a debug build and with `--release`.
  - The implementer's stamps for clippy, fmt, typecheck and the UI suite stand: the tree is unchanged since the checkpoint.
- **C1.** `tonal()` maps every `CONTROLS` id. Unknown ids are `ControlOutOfRange` (L2). C1(b) iterates `CONTROLS` at both endpoints, with composite kinds per L6 and vibrance excluded per L3. `curve_at(…, 0.5) = 0.7` per L7, and the table is monotone and in range.
- **C2–C4 outcomes** come from `raw::finish` → `tonal::apply`:
  - global stack first, then Subject and Background through the mask and `1 − mask`;
  - matched last, in the runtime-compiled Metal kernel (L1, ten terms per channel, clamped on encoded values, MC-ND17 §3).

  The tests compare against the unmasked render and against known answers, so each fails on a wrong outcome:
  - C3(c) fails if the mask is indexed unscaled;
  - C4(b) fails if values wrap.
- **L4.** Global exposure and white balance stay in the RAW stage. The local gain is `2^EV`. The local white balance shifts from `LinearFrame.white_balance`, which holds the filter's effective neutral.
- **Other amendments verified:**
  - L5: the baseline tone curve comes first;
  - L8: the levels formula is exact, on encoded values per L21;
  - L11: `needs_mask` compares each value with its registry default;
  - L19/L20: `shift` −180…180 is validated, and colour balance and the colour editor are allowed on local layers;
  - L22: centre-aligned bilinear sampling;
  - L23: the `DerivedStore` port, with `DerivedFiles` writing temp + rename;
  - L24: the job never writes `analysis_key`.
- **C5–C7 at `TestApp`.**
  - L13: `analyse_native` is queued in the arrival transaction and in `resolve`'s first queue, at the develop row's purpose. A duplicate queued or running row is deduplicated.
  - The lane drains analysis rows before render requests.
  - L12: a render that needs a mask reads the stored file, or makes it on the lane first.
  - C6(b) holds with analysis failing every call.
  - L14: the launch repair rebuilds only `pinned` rows that need a mask, and Health `derived` reads "1 file rebuilt". The repair runs once per runtime and only after hooks, the engine and the binding are all present, which the production order satisfies.
- **Hard constraints H1–H8.**
  - H7: the grep finds no `objc2_core_image`, `objc2_vision`, `CIRAW` or `VNGenerate` in `crates/{core,infra,integrations}/src` or `apps/desktop/src-tauri/src`.
  - H2: RAWs are only read.
  - H4: mask writes are atomic, and the job is a no-op when the file exists.
  - No secrets and no personal paths in the diff.
- **Version and guide.** `DEVELOP_ENGINE_VERSION` is 2. The guide rows in `02_architecture.md` and `04_change_impact.md` are present.
- **Assumptions.** None contradicts the intention:
  - C1(b)'s "an endpoint equal to the default is neutral" is the only satisfiable reading of the row;
  - the formulas and mask sampling are delegated choices.

## Findings

### F1: C2(c) is red (B4) · route: production
- **What.** `frameworks::ne7_c2c_known_tonal_answers` fails at `frameworks.rs:270`: black +100 on patch 1 gives `[47, 47, 47]`, but the test expects `[0, 0, 0]`. Patch 1 is linear 0.125, which is sRGB-encoded 0.388. L8 puts the input black point at 0.25 **on encoded values** (L21), so (0.388 − 0.25)/0.75 · 255 ≈ 47 is the correct output. The production formula is right; the test's patch does not meet L8's "a patch at input ≤ 0.25". The implementer could not run class B in its sandbox, so this was never seen.
- **Authority.** Plan C2(c) as amended by L8 and L21; flow.md §5 B4.
- **Correction.** In C2(c), use a patch whose encoded value is ≤ 0.25, for example linear 0.03125 (exact in half, about 0.19 encoded), and assert `[0, 0, 0]` there. A patch at linear 0 cannot fail and does not qualify. Keep the white −100 case as it is; it passes.
- **Files.** `crates/apple-engine/tests/engine/frameworks.rs`.

### F2: the adjustment stack is a CPU loop, not L1's kernels (B1) · route: production
- **What.**
  - **The binding route.** Amendment L1 settled PC-7: curves, colour balance and the colour editor are Metal kernels compiled at run time, with no fallback. Book 10K §The adjustment set says the same: "Core Image filters; three small Metal kernels (colour balance, hue-range editor, curve LUT)".
  - **What was built.** Only `matched` is a kernel. `raw::finish` reads every frame back to the CPU as 16-bit and converts it to `Vec<[f32; 3]>`. `tonal::apply` then runs the whole stack per pixel on one thread: global, then Subject and Background (three stacks per pixel when a mask is present), then a box-blur sharpening of up to 11 × 11. Then it uploads again for `matched` and reads back again. This runs on **every** render, including a neutral recipe.
  - **The implementer disclosed this as a deviation** ("needs explicit review").
  - **Measured on the dev Mac** (M4 Pro, faster than the work Mac), `develop_check` built `--release`, on the A7R V RAW:

    | Recipe | Preview finish | Full-size finish |
    |---|---|---|
    | before NE7 (NE3 review log) | 9 ms | — |
    | no adjustments | 178 ms | 2.5 s |
    | the plan's try-out look | 720 ms | 9.6 s |

    In a debug build the try-out look takes 4.1 s per preview finish and 57 s full size. Peak memory for the full run is 2.9 GB.
  - **Effect.** Every slider step and output gets slower. The book's targets are 150 ms per interactive step and 3 s per output (10K M-ND4, failure mode "a slower app than with Capture One"). The finish stage alone now exceeds them several times over, on a faster machine than the work Mac. This is not a measurement verdict (M-ND4 stays an owner try-out). It is the observable consequence of not building the route the plan binds.
- **Authority.** Plan Amendments v2 L1 (and L3 for sharpening, "threshold by a small kernel"); book 10K §The adjustment set; master plan native PC-7.
- **Correction.** Run the stack on the shared `CIContext` and render once at the end in the purpose's format:
  - curves (with the baseline curve), colour balance and the colour editor as L1's runtime-compiled kernels;
  - contrast, brightness, highlights, shadows, levels and saturation as kernels or built-in filters;
  - Subject and Background as the same chain, blended through the mask, given as an image and sampled per L22 (a blend kernel with the mask as a second sampler);
  - sharpening as a GPU luminance unsharp pass (L3).

  Keep the formulas, so C2–C4's outcomes stay the same. The re-review reruns `develop_check --release` and compares against the numbers above. No timing assertion is added to any test.
- **Files.** `crates/apple-engine/src/{raw,tonal,kernels,context,params,lib}.rs`, `crates/apple-engine/src/kernels/*.metal`, `crates/apple-engine/tests/engine/frameworks.rs` (only if a helper changes), `docs/guide/02_architecture.md`.

## Mutation-probe declaration
None. No production or test file was touched. Probe outputs went to `/tmp/ne7rev/` only. The release build of `develop_check` is in the shared target directory.

## Notes written to backlog
Seven notes, in `docs/implementation/backlog.md` under "NE7_adjustment_stack reviewer r1":
1. Comment versus code: `curve_at` and `hue_range_weight`.
2. The launch mask repair runs off the lane, synchronously (→ NE14).
3. Close-up masks select the hand, not the piece; still unanswered (→ NE8/NE9 or an owner card).
4. NE3 notes 1 and 3 were carried to NE7 and not addressed (→ NE14).
5. C5(c) does not assert "exactly one file".
6. A Vision failure makes a masked render retry forever (→ NE14).
7. Two listed files did not change (planning accuracy).

## Lessons for the plans
- A phase whose rows are proven only by class B or C should not reach review on a sandbox-only "compiles" stamp. The orchestrator's outside-sandbox run (master plan §7.4) should happen **before** the review prompt is compiled, so a red framework test is caught by the implementer's own round.
- A plan that binds a route for performance reasons (L1) should give its try-out a rough timing line ("preview finish in tens of ms on the dev Mac"). The implementer then sees for itself that a deviation is not neutral.
