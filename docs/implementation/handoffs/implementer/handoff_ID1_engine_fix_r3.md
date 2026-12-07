---
plan: ID1_engine
role: fix
round: 3
state: DONE
date: 2026-12-07
actor: codex
---

# ID1 engine — fix r3

## Finding → what changed → files

### R2-1 · highlight colour bleeds into furniture pixels

`reduce_colours` now reserves the highlight colour only when the composed image contains an exact pixel of it. Opaque pixels that do not exactly match a line-only ink or highlight colour cannot be mapped to those palette entries. The lossless WebP boundary test covers `chest_front` and `easychair_main`: without a highlighted line, no decoded pixel is the highlight colour; with the bottom line highlighted, highlight pixels remain around that line, its extensions and label. F1's ink-survival check remains in place.

Files: `crates/illustrate/src/encode.rs`, `crates/illustrate/tests/engine/id1_render.rs`.

## Divergences

None. The full closing suite could not be green in this sandbox because the real Apple Vision C2(b) test cannot load its ANE model. The same test passed on the unsandboxed host during re-review r2. No attempt was made to bypass the sandbox.

## Files changed

- `crates/illustrate/src/encode.rs`
- `crates/illustrate/tests/engine/id1_render.rs`
- `docs/implementation/plans/ID1_engine.md` (tracker and Review log)
- `docs/implementation/handoffs/implementer/handoff_ID1_engine_fix_r3.md`

## Checkpoint SHA

This handoff is included in the checkpoint commit; identify its SHA from the commit history.

## Stamp

| Command | Result |
|---|---|
| `cargo test -p psm-illustrate --test engine id1_render::id1_c12d_line_colours_do_not_recolour_drawings` | pass: 1 targeted regression; both drawings and both highlight states |
| `cargo test -p psm-illustrate` | blocked by the sandboxed Apple Vision test; 54 passed, 1 failed |
| `cargo clippy -p psm-illustrate --all-targets -- -D warnings` | pass |
| `cargo fmt --all -- --check` | pass (after formatting the changed Rust files) |
| `cargo check --workspace` | pass |

The exact full-suite failure was:

```text
thread 'id1_clearing::id1_c2b_vision_cutout' panicked at crates/illustrate/tests/engine/id1_clearing.rs:96:62:
called `Result::unwrap()` on an `Err` value: Cutout("perform: Could not build inference plan - ANECF error: failed to load ANE model file:///System/Library/Frameworks/Vision.framework/Resources/subject_lifting_gen1_rev5_gv8dsz6vxu_multihead_int8.espresso.net Error= (DESIGN)")
```

## ⚠ OWNER DECISIONS REQUIRED (0)

none

## Orchestrator note (2026-12-07)
Environmental block only. Host run of `cargo test -p psm-illustrate`: **55 passed, 0 failed** (incl. the Apple Vision
test). State set to DONE so the re-review runs.
