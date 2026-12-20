---
plan: NE7_adjustment_stack
role: review
round: 2
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-20
actor: opus
---
# NE7_adjustment_stack: re-review r2 (after fix 1)

**Gate.** The Tracker line read `IMPLEMENTED (… fix 1: F1 …, F2 …; awaiting re-review)`. Fix checkpoint `4dcc5960` exists, and so does Codex's earlier fix commit `78800937`. Passed.

**Review history.** Review r1 settled the following:
- C1, C3–C8 and the `TestApp` rows C5–C7;
- every amendment except L1;
- H1–H8, the guide rows and the engine version.

It raised F1 (B4, C2(c) red) and F2 (B1, a CPU stack instead of L1's kernels). This round covers only those two and the changed seam: the Apple adapter's finish stage. Process per `docs/process/flow.md`: no mutation probes, no production edits, B1–B4 only.

## Perimeter check
- **`78800937`** (Codex, F1) touched:
  - `crates/apple-engine/tests/engine/frameworks.rs`, allowed by F1;
  - the fix handoff and the plan's Review log (pipeline files).
- **`4dcc5960`** (Opus, F2) touched:
  - `crates/apple-engine/src/{context,kernels,lib,raw,tonal}.rs`;
  - `src/kernels/adjustments.metal`;
  - `docs/guide/02_architecture.md`;
  - the plan file: Tracker line and Review log only, checked in the diff.

  F2 allowed every one of these. `params.rs` and `frameworks.rs` were allowed and left untouched.
- **`4dcc5960..HEAD`** holds only the fix handoff and the re-review prompt.

No file is outside the perimeter. **No finding.**

## Checks run
All outside the sandbox, one cargo command at a time, in the foreground. The tree equals the checkpoint plus docs.

| Command | Result |
|---|---|
| `PSM_APPLE_TESTS=1 PSM_TEST_RAW=<A7R V .ARW outside the repo> cargo test -p psm-apple-engine` | **29 passed**, 0 failed (C1–C4 and C8(a), plus every NE3 row) |
| `cargo fmt --all -- --check` | ok |
| `cargo clippy --workspace --all-targets -- -D warnings` | ok |
| `npm run typecheck` (`apps/desktop`) | ok |
| `develop_check --release --full`, try-out look | preview finish **10 ms**, again 9 ms; full size **171 ms**; preview repeats byte-equal |
| the same, empty recipe | preview finish 8 ms; full size 162 ms |
| the same, `{"subject":{"exposure":20}}` only, compared with the empty recipe at 160 × 107 | inside the mask **+4.4 levels** (mean), outside **0.00** |

The +4.4 levels matches +0.2 EV on encoded ≈ 61. The mask image lines up with the table, and it is not flipped.

No testkit run: the fix did not touch the fake engine or any `TestApp` path. Review r1's 6/6 `ne7_masks` and 59/59 `cr32_` stand.

## Findings resolved
### F1 (B4): resolved
C2(c)'s black +100 case now draws a frame at linear 0.03125, which is about 0.19 encoded, below L8's 0.25 input black point on encoded values (L21). It asserts `[0, 0, 0]`. The white −100 case is unchanged. The test passes on the frameworks.

### F2 (B1): resolved as the correction specified
`raw::finish` now does this:
1. uploads the linear frame once;
2. `tonal::apply_stack` builds global → Subject/Background blended through the mask → sharpening as one Core Image graph on the shared context;
3. `kernels::apply_matched` follows;
4. one render, RGBA8 for a preview and RGBA16 for an output.

There is no per-pixel CPU loop and no intermediate read-back. Every step is a runtime-compiled Metal colour kernel, with no fallback, as L1 requires.

**Formulas.** I read each kernel line by line against the r1 CPU `tonal.rs` (`git show 4dcc5960^`), and they are equal:
- the sRGB encode and decode;
- tone with levels (L8: `max(white_in − black_in, 0.01)`, clamps);
- `curve_at` piecewise-linear over ≤ 5 points, with the clamped input, the first-point and last-point holds, and count 0 as the identity;
- the luma curve (`after / before`, the `before ≤ 1e-7` branch);
- the colour-balance zone weights;
- HSL to and from, with `rem` = `rem_euclid`;
- the editor's ±60° triangle weight, and its `w > 0 && s > 0` guard;
- saturation;
- the local gain (L4);
- the blend, with Background as `1 − mask`;
- sharpening: the `threshold / 2550` scale, and radius rounded and clamped 1…5.

**Behaviour.**
- **The box mean.** It is two separable passes. The luma image's alpha is 1 inside the frame and 0 outside, so `mean.r / mean.a` is exactly the CPU's mean over the box clipped to the frame.
- **The mask (L22).** It is scaled per axis by frame / mask, clamped to its edges, sampled bilinearly and centre-aligned. C3(c) passes.
- **Layer order.** The baseline curve runs on the global layer only, and a local layer starts from the global result, as the CPU did.
- **The mask check.** The `needs_mask` check moved before the first framework call, with the same error and condition.

**Speed.** The try-out look's preview finish went from 720 ms to 10 ms, and full size from 9.6 s to 171 ms. This is now at the level NE3 had before any adjustments (9 ms).

**Declared divergences, all sound:**
1. **Curves are computed from their points, not a 256-entry table.** This is exact `curve_at`, which is better than a LUT approximation. L1 binds "Metal kernels", which this is, and `curve_table` stays the C1(c) mechanism.
2. **The box mean sums translated copies instead of a built-in blur.** L3 names no blur filter, and this keeps the CPU's clipped-mean formula exactly.
3. **`to_encoded` takes an unread `branch` argument.** It keeps the two masked sides as distinct sub-graphs, so a neutral side equals the unmasked render exactly, which C3(a)/(b) demand. It relies on undocumented Core Image merging; see the note.
4. **The final render has no colour matching.** The graph already holds encoded values.

**Assumption:** `DEVELOP_ENGINE_VERSION` stays 2. This is sound: version 2 is this unapproved phase's own, and no render was stored under it.

## Seen in passing
These were checked and are not findings:
- the output alpha now comes from the graph instead of a forced 255, and it is 1 inside the frame for every kernel path;
- `Kernels` lives in `Shared`, whose `Send`/`Sync` justification (immutable Core Image objects) covers colour kernels too;
- `compile` rejects a section that compiles to a function with another name, so the one-function-per-string rule fails loudly.

The guide row in `02_architecture.md` matches the code.

## Triage
No blocking item remains, so there is nothing to triage.

| Item | Class | Disposition |
|---|---|---|
| F1 | was B4 | resolved |
| F2 | was B1 | resolved |
| N1: C3's exactness rests on undocumented Core Image graph merging (and one function per string) | note | `backlog.md`, NE7 reviewer r2 (carry to NE14's macOS-update check) |

## Remaining findings
None blocking.

**Verdict: APPROVED_WITH_NOTES.** The single note is in `docs/implementation/backlog.md`.

Review r1's seven notes keep their carry-forward destinations:

| Note | Goes to |
|---|---|
| (1) comment versus code | tidy-up |
| (2) the mask repair runs off the lane | NE14 |
| (3) close-up masks select the hand | NE8/NE9 or an owner card |
| (4) NE3 notes 1 and 3 | NE14 |
| (5) C5(c) does not assert exactly one file | test detail |
| (6) a Vision failure retries forever | NE14 |
| (7) Files list accuracy | planning |

## Mutation-probe declaration
None. No production or test file was touched. Probe outputs are in `/tmp/ne7rev2/` only, and the test RAW was only read.

## Write perimeter
- `docs/implementation/plans/NE7_adjustment_stack.md`: the Tracker line → APPROVED, plus the Review log entry;
- `docs/implementation/backlog.md`: one NE7 r2 entry;
- `docs/implementation/narratives/NE7_adjustment_stack.md`: new;
- this handoff.

Nothing committed.

## Lessons for the plans
- The fix found two Core Image behaviours that any later kernel phase (NE10, NE16) must know:
  - a multi-function Metal string runs its first function for every kernel it returns;
  - colour kernels are evaluated beyond their extent.

  Both are now in the guide. The planner should cite that guide row in any plan that adds a kernel.
- Review r1's lesson held up. Once the class B tests ran outside the sandbox, the fix was verifiable in one round. Plans whose rows are class B should route the fix to a runner that can create a `CIContext`.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
