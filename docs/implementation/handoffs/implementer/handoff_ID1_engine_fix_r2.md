---
plan: ID1_engine
role: fix
round: 2
state: DONE
date: 2026-12-07
actor: codex
---

# ID1 engine — fix r2

## Finding → what changed → files

- **F1 · colour reduction erased dimension lines and numbers.** The palette now reserves `LineStyle::INK`, `HIGHLIGHT`, `HALO`, and transparent, and opaque source pixels are matched only against opaque entries. Added a chest fixture boundary test that composes the bottom dimension, reduces the palette, encodes lossless WebP, decodes it, and checks ink pixels on the bottom line remain `[38, 38, 38, 255]`. Files: `crates/illustrate/src/encode.rs`, `crates/illustrate/tests/engine/id1_render.rs`.
- **F2 · Vision failure returned a guessed cut-out.** Removed `local_fallback` and the ANE error special case; every Vision error now returns `IllustrateError::Cutout`. The C2(b) test fails in this sandbox with the ANE model-load error, as the review finding anticipated. File: `crates/illustrate/src/vision.rs`.
- **F3 · line offsets used extent ends or the frame instead of the silhouette.** `compose` derives the nontransparent drawing bounds and passes that `PxBox` into `line_svg`; `line_svg` now accepts the outline explicitly. Added a `dchairA_side` seat-height-only test that asserts the x offset starts at silhouette `x1 + 30`. Files: `crates/illustrate/src/compose.rs`, `crates/illustrate/src/layer.rs`, `crates/illustrate/tests/engine/id1_render.rs`.

## Divergences

- **F3 registry delta for ID2:** `line_svg` now requires an `outline: PxBox` argument. Callers must provide the silhouette bounds; `compose` derives them from the cleared drawing's alpha. The current CLI calls `compose` and requires no call-site change.
- **F2 environment limit:** The required direct Vision error behavior means C2(b) cannot pass in this sandbox, which reports `failed to load ANE model`. The review handoff directs re-review of C2(b) on the host where Vision runs.
- **Checkpoint command blocked:** Exact command:
  `git diff --check && git add crates/illustrate/src/compose.rs crates/illustrate/src/encode.rs crates/illustrate/src/layer.rs crates/illustrate/src/vision.rs crates/illustrate/tests/engine/id1_render.rs docs/implementation/plans/ID1_engine.md && git commit -m "CHECKPOINT (not approved): fix ID1 engine review findings" -- crates/illustrate/src/compose.rs crates/illustrate/src/encode.rs crates/illustrate/src/layer.rs crates/illustrate/src/vision.rs crates/illustrate/tests/engine/id1_render.rs docs/implementation/plans/ID1_engine.md`
  Error: `fatal: Unable to create '/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager/.git/worktrees/Photo-Session-Manager-illustrator/index.lock': Operation not permitted`
  No alternate commit path was attempted.

## Files changed

- `crates/illustrate/src/compose.rs`
- `crates/illustrate/src/encode.rs`
- `crates/illustrate/src/layer.rs`
- `crates/illustrate/src/vision.rs`
- `crates/illustrate/tests/engine/id1_render.rs`
- `docs/implementation/plans/ID1_engine.md`
- This handoff

## Orchestrator note (2026-12-07)
The block was environmental only. The orchestrator ran `cargo test -p psm-illustrate` on the host: **54 passed, 0
failed** (incl. `id1_clearing::id1_c2b_vision_cutout`, Apple Vision works outside the Codex sandbox) and committed the
fix as `a5494f5f`. State set to DONE so the re-review runs.

## Checkpoint SHA

None. Git refused the checkpoint command above; source, test, and plan changes remain uncommitted.

## Stamp

| Command | Result |
|---|---|
| `cargo test -p psm-illustrate --test engine id1_render::` | pass: 14/14 |
| `cargo test -p psm-illustrate` | 53 passed, 1 failed: `id1_clearing::id1_c2b_vision_cutout`, ANE model load error in this sandbox |
| `cargo clippy -p psm-illustrate --all-targets -- -D warnings` | pass |
| `cargo fmt --all -- --check` | pass |
| `cargo check --workspace` | pass |

## ⚠ OWNER DECISIONS REQUIRED (0)

none
