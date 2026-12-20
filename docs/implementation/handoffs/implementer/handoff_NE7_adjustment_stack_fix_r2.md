---
plan: NE7_adjustment_stack
role: fix
round: 2
state: DONE
date: 2026-12-20
actor: opus
---

# NE7 adjustment stack: fix r2 (re-run on Opus, fix 1)

**Gate.** The plan's Tracker line read `CHANGES_REQUESTED`. Passed. The earlier Codex run of this round ended
BLOCKED: it fixed F1 in the test (commit `78800937`), did not attempt F2, and could not run class B tests in its
sandbox. This session ran outside that sandbox, so the class B and C tests ran for real.

## ⚠ OWNER DECISIONS REQUIRED (0)

None.

## Finding → what changed → files

### F1 (B4): the C2(c) black-level fixture
- **What changed.** No new change. Codex's fixture change from `78800937` stands: the black +100 case renders a
  frame at linear 0.03125 (about 0.19 encoded, below L8's 0.25 input black point) and asserts `[0, 0, 0]`. The
  white −100 case is unchanged.
- **Result.** It now runs on the frameworks and passes: `ne7_c2c_known_tonal_answers` is ok.
- **Files.** `crates/apple-engine/tests/engine/frameworks.rs` (in `78800937`; not touched by this session).

### F2 (B1): the stack runs on the GPU as L1's kernels
**What changed.** `finish` no longer reads frames back to the CPU.

- **The graph.** `tonal::apply_stack` builds the whole stack as one Core Image graph on the shared `CIContext`.
  `raw::finish` then uploads the linear frame once and renders once, in the purpose's format (RGBA8 for a preview,
  RGBA16 for an output). There is no per-pixel CPU loop and no intermediate read-back.
- **The kernels.** Every step is a runtime-compiled Metal colour kernel in `src/kernels/adjustments.metal`, in the
  order of the version-2 stack:
  - `to_encoded`: linear → clamped sRGB values (L21);
  - `local_gain`: a layer's own exposure, temperature and tint (L4);
  - `curves`: the baseline curve (L5), the RGB curve, and the R, G and B curves;
  - `tone_levels`: contrast, brightness, highlights and shadows, then the levels (L8);
  - `luma_curve`;
  - `balance`: colour balance;
  - `editor`: one call per colour-editor range, including `shift` (L19/L20);
  - `saturation`;
  - `blend`: Subject through the mask, Background through `1 − mask`;
  - `luma_of`, `box`, `sharpen`: the luminance unsharp step (L3);
  - `matched`: the matched transform (MC-ND17 §3).
- **The mask** is an 8-bit L8 image with no colour space. It is clamped to its edges, scaled per axis by
  frame / mask, sampled bilinearly and centre-aligned (L22), then cropped to the frame.
- **Skipped steps.** A step whose values are neutral is left out of the graph. A layer that is neutral on both
  sides adds no blend. A neutral recipe is one encode kernel plus the render.

**Formulas are unchanged.** C2–C4 keep their outcomes. Before deleting the CPU code, I ran a throwaway class B
comparison: the old `tonal.rs` (from git) against the new graph, on a 24 × 12 drawn frame.
- Every global step (each tonal control, each curve, balance, two editor ranges, saturation) was **exact**: 0
  difference at 8 bits.
- Local exposure, local temperature, Background saturation through a scaled mask, sharpening, and one recipe
  combining everything (baseline curve plus both layers) were **within 1 level**.

The comparison test was removed afterwards; no test file changed in this session.

**Two Core Image behaviours, found while doing this and handled in the code.** They matter to anyone touching
these kernels, so both are written in the source comments and the guide:
1. **A Metal string with several functions runs its first function for every kernel it returns.** Each kernel
   is now compiled from its own string. The string is made of the file's shared helpers, then the kernel's
   `// kernel: <name>` section, then the closing line (`kernels::sources`). `compile` checks that each compiled
   kernel carries the expected name. The NE7 implement round's single `matched` kernel only worked because it
   was alone in its string.
2. **Core Image evaluates a colour kernel beyond the extent it is given.** `luma_of` therefore multiplies by the
   input's alpha, so taps outside the frame are transparent and the box mean stays clipped to the frame, as in
   the CPU formula. Without this, the frame border was up to 61 levels off.

**Files.** `crates/apple-engine/src/{context,kernels,lib,raw,tonal}.rs`,
`crates/apple-engine/src/kernels/adjustments.metal`, `docs/guide/02_architecture.md`.

### Timings (what review r1 asked the re-review to compare)
`develop_check` built `--release`, on the dev Mac (M4 Pro), with the same A7R V RAW and try-out look as review r1
(`{"global":{"contrast":30,"saturation":-20},"subject":{"exposure":20}}`):

| Recipe | Preview finish | Full-size finish |
|---|---|---|
| review r1, CPU loop, try-out look | 720 ms (696 ms re-measured here) | 9.6 s (9.67 s here) |
| review r1, CPU loop, no adjustments | 178 ms | 2.5 s |
| **now, try-out look** | **33 ms first call, then 10 ms** | **185 ms** |
| **now, no adjustments** | **8 ms** | **158 ms** |

- The first preview call includes Core Image building its Metal pipeline for that graph.
- `preview repeats byte-equal: true`.
- The new `preview.jpg` and `full.jpg` differ from the CPU-path images by a mean of about 0.1 of a level per
  channel. Pixels off by more than 3 levels: 0.06 % (preview) and 0.05 % (full size). That is JPEG-level noise.

## Divergences
- **Curves are evaluated from their points inside the kernel, not looked up in a 256-entry table.**
  - Book 10K says "curve LUT", and L1 says "Metal kernels".
  - The kernel computes `params::curve_at`'s piecewise-linear interpolation through the ≤ 5 points itself (passed
    as three `float4`), so it is exact rather than a table approximation.
  - `curve_table` stays the class A mechanism C1(c) tests.
- **Sharpening's box mean uses translated copies, not a built-in blur.**
  - L3 says "one luminance unsharp mask … threshold by a small kernel". It names no blur filter.
  - A built-in filter's edge handling and radius semantics are not documented, so they could not keep the CPU
    formula: the mean over a `(2r + 1)²` box clipped to the frame.
  - Instead, two passes of up to 11 integer-translated copies are summed in a `box` kernel. Transparency outside
    the frame makes alpha count the taps inside it.
- **`to_encoded` takes a `branch` argument that it does not read.**
  - Core Image merges identical sub-graphs. When the global chain feeds both sides of a masked render, it is stored
    once in a half-float buffer, which put a neutral side one 8-bit level off. C3(a)/(b) caught this; they demand
    exact equality with the unmasked render.
  - Building each side with a distinct `branch` value keeps the graphs apart, so each side fuses into the final pass
    at full precision. The global chain is then computed twice per pixel on the GPU, which is negligible.
- **The final render has no colour matching** (`colorSpace` nil). The graph already holds sRGB-encoded values, as
  the CPU path did after its sRGB read-back.

## Assumptions
- **`DEVELOP_ENGINE_VERSION` stays 2.**
  - Version 2 is NE7's own and is not yet approved or shipped.
  - The formulas and order are unchanged, and outputs equal the reviewed CPU path within 1 level.
  - A re-review that wants a bump can ask for it; it is a one-line change.
- **The `needs_mask` check now runs before any framework call** in `finish`. Same error, same condition.

## Files changed
- `crates/apple-engine/src/context.rs`
- `crates/apple-engine/src/kernels.rs`
- `crates/apple-engine/src/kernels/adjustments.metal`
- `crates/apple-engine/src/lib.rs`
- `crates/apple-engine/src/raw.rs`
- `crates/apple-engine/src/tonal.rs`
- `docs/guide/02_architecture.md`
- `docs/implementation/plans/NE7_adjustment_stack.md` (Tracker line and Review log only)
- `docs/implementation/handoffs/implementer/handoff_NE7_adjustment_stack_fix_r2.md` (this file; it replaces Codex's
  BLOCKED handoff of the same round, which remains in `78800937`; left for the runner's documentation commit)

`params.rs` and `tests/engine/frameworks.rs` were allowed by F2 and not touched.

**Temporary edits, all removed before the checkpoint:**
- probe `#[cfg(test)]` modules in `kernels.rs` and `tonal.rs`;
- `zz_debug` and `zz_equivalence` tests in `frameworks.rs`;
- `PROBE` environment switches in `tonal.rs`.

Scratch outputs are in `/tmp/ne7fix/` only. The test RAW was only read.

## Checkpoint SHA
`4dcc5960`: `CHECKPOINT (not approved): NE7 fix 1 — adjustment stack as one Core Image graph of Metal kernels`.

## Stamp
Each command was run outside any sandbox, one cargo command at a time, in the foreground.

| Command | Result |
|---|---|
| `PSM_APPLE_TESTS=1 PSM_TEST_RAW=<A7R V .ARW outside the repo> cargo test -p psm-apple-engine` | **29 passed**, 0 failed. Class A: C1(a–c). Class B: C2(a–c), C3(a–d), C4(a–b), every NE3 row. Class C: C8(a) and every NE3 row. Rerun after fmt: same. |
| `cargo run --release -p psm-apple-engine --example develop_check -- <RAW> <out> --full --look <look>` (look and empty) | Timings above. |
| `cargo fmt --all -- --check` | Passed. |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed. `-p psm-apple-engine` was re-forced after a touch: passed. |
| `npm run typecheck` (`apps/desktop`) | Passed. |
| `git diff --check` | Passed. |

- **No full suite.** The fix changed no shared code: no store, migrations or services, only the Apple adapter's
  internals behind the unchanged `DevelopEngine` port.
- **No `testkit` run.** The `TestApp` rows use the fake engine, which this fix does not touch.
