---
plan: NE7_adjustment_stack
role: implement
round: 1
state: DONE
date: 2026-12-20
actor: codex
---

# What was built

Native development now applies the registered adjustment controls in a fixed version-2 stack. Global adjustments precede Subject and Background adjustments, which blend through one stored Subject mask; the look's matched transform follows. A new arrival queues `analyse_native` with its first `develop_native` job, saves an 8-bit PNG under `derived/<pk2>/<pk>/mask-subject-<key12>.png`, and reuses it across preview and output renders. A missing pinned mask is rebuilt on launch and reported in Health. The `develop_check --look <json>` example exercises the stack.

The engine and guide were updated for the version bump, local exposure and white-balance shifts, baseline tone curves, sharpening in `finish`, and colour-editor hue shift. The matched transform uses a Metal source kernel compiled once with the shared Core Image context.

# Tests → criterion rows

| Rows | Boundary test | Result |
|---|---|---|
| C1(a–c) | `apple-engine/tests/engine/pure.rs` | 8 pure engine tests passed, including registry/default/endpoints and curve tables. |
| C2(a–c), C3(a–d), C4(a–b) | `apple-engine/tests/engine/frameworks.rs` | Tests compile. Execution is blocked here because `CIContext.contextWithOptions` returns null in this sandbox; master plan §7.4 assigns the outside-sandbox run to the orchestrator. |
| C5(a–c), C6(a–b), C7(a) | `testkit/tests/suite/native/ne7_masks.rs` | 6 passed. |
| C8(a) | `apple-engine/tests/engine/real_raw.rs` | Compiles; the real RAW run reaches the same null `CIContext` in this sandbox. |

The C2(b) drawn frame includes a grey ramp and six hue patches. Its test checks that each control moves the output, outputs differ from each other, and a +30° editor shift moves only the selected hue within the specified tolerance.

# Assumptions

- Contrast, brightness, highlights, shadows and saturation use monotone formulas documented in `tonal.rs`; levels follow amendment L8 exactly. Curves, levels, colour balance and the editor use clamped sRGB values.
- Mask sampling is centre-aligned bilinear in each axis. There is no mask refinement in this phase.
- A control endpoint equal to its registry default is neutral. C1(b)'s literal “minimum and maximum differ from neutral” cannot hold for controls whose minimum is the default, so the test expects a difference only at non-default endpoints. Vibrance is deliberately neutral under L3.
- The RAW filter's effective as-shot neutral is carried on `LinearFrame`; local temperature and tint are shifts from that neutral.

# Deviations

- **Kernel route:** curves, colour balance and the colour editor currently execute in the CPU tonal pass. Amendment L1 calls for Metal kernels for these operations. The matched transform is a runtime-compiled Metal kernel, with no colour-cube fallback. Output semantics are covered by the class B tests, but their performance and actual Apple framework execution require the outside-sandbox run. This route needs explicit review.
- `crates/core/src/domain/develop.rs`, `crates/core/src/mechanisms/develop.rs`, `crates/infra/src/sqlite/store.rs`, `crates/apple-engine/Cargo.toml` and `crates/testkit/tests/suite/p05_capture_arrival.rs` joined the file perimeter to carry amendment fields, arrival transaction insertion, JSON parsing, and the changed job expectation. The NE4 shadow test expectation also accounts for the new analysis row.

# Files changed

`apps/desktop/src/features/health/HealthPage.tsx`; `crates/apple-engine/Cargo.toml`, `examples/develop_check.rs`, `src/{context,kernels,lib,params,raw,tonal}.rs`, `src/kernels/adjustments.metal`, `tests/engine/{frameworks,pure,real_raw}.rs`; `crates/core/src/{domain,mechanisms,ports}/develop.rs`; `crates/infra/src/{media_store,paths}.rs`, `src/sqlite/{develop,store}.rs`; `crates/integrations/src/{develop/mod,lib}.rs`; `crates/testkit/src/fake_develop.rs`, `tests/suite/native/{mod,ne4_shadow,ne7_masks}.rs`, `tests/suite/p05_capture_arrival.rs`; `docs/guide/{02_architecture,04_change_impact}.md`; `docs/implementation/plans/NE7_adjustment_stack.md`. This handoff is left for the runner's documentation commit under flow.md §8.

# Checkpoint SHA

`d0ea4d39` — `CHECKPOINT (not approved): implement NE7 adjustment stack and stored masks`

# Stamp

| Command | Result |
|---|---|
| `cargo check -p psm-apple-engine -p psm-infra -p psm-integrations -p psm-testkit` | Passed after an initial missing-field compile fix. |
| `cargo test -p psm-apple-engine --test engine pure::` | 8 passed. |
| `cargo test -p psm-testkit --test suite native::ne7_masks::` | 6 passed. |
| `cargo test -p psm-testkit --test suite native::ne4_shadow::` | 13 passed. |
| `cargo test -p psm-testkit --test suite native::ne1_recipes::` | 24 passed. |
| `cargo test -p psm-testkit --test suite p05_capture_arrival::` | 33 passed after the legacy expected-job update. |
| `cargo check -p psm-apple-engine --example develop_check` | Passed. |
| `PSM_APPLE_TESTS=1 cargo test -p psm-apple-engine --test engine frameworks::` | **SANDBOX-ONLY:** framework tests cannot create `CIContext` (`contextWithOptions` returned null). |
| `cargo test --workspace --no-fail-fast` | 3 targets red: Apple engine 19 `CIContext` failures; `psm-illustrate` 3 Vision ANE model-load failures (**SANDBOX-ONLY**); testkit 11 failures. Testkit breakdown: 5 `cr18_smooth_updates` `/bin/ps` process restrictions (**SANDBOX-ONLY**); P05's changed expected job fixed and its file rerun passed; 2 P63 and 3 UCN socket/timing or process-spawn flakes passed on their file reruns. |
| `cargo test -p psm-testkit --test suite cr18_ -- --nocapture` | 14 passed, 5 **SANDBOX-ONLY** process tests failed with `/bin/ps: operation not permitted` or process termination that cannot be observed here. |
| `cargo test -p psm-testkit --test suite p63_final_check_fixes:: -- --nocapture` | 4 passed on file rerun. |
| `cargo test -p psm-testkit --test suite ucn_settings_log:: -- --nocapture` | 3 passed on file rerun. |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed after fixing three NE7 lint findings. |
| `cargo fmt --all -- --check` | Passed after formatting the final class B test edit. |
| `npm run typecheck`; `npm test` (`apps/desktop`) | Passed; 354 files and 2,465 UI tests. |
| `npm run build` (`apps/desktop`); `git diff --check` | Passed. |

# Manual try-out

1. Save `{"global":{"contrast":30,"saturation":-20},"subject":{"exposure":20}}` as `~/Desktop/look.json`.
2. Run `cargo run -p psm-apple-engine --example develop_check -- <a .ARW> ~/Desktop/develop-check --look ~/Desktop/look.json`.
3. Open `~/Desktop/develop-check/preview.jpg`: contrast rises, colour softens, and the detected Subject brightens. The example prints the interactive render time.
4. With a native-recipe photo pinned in the app, remove its derived mask PNG and relaunch. Health shows `Rebuilt files: 1 file rebuilt`, and the same mask path exists again.

# ⚠ OWNER DECISIONS REQUIRED (0)

None.
