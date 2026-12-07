---
plan: ID1_engine
role: implement
round: 1
state: DONE
date: 2026-12-07
actor: codex
---

# ID1 engine — implement r1

## What was built
A standalone illustration engine can clear a drawing's white background, retain its filled silhouette for measurement, cut a piece out of a photo, check gross shape, place dimension lines, print exact centimetre values, and deliver a transparent lossless WebP. The CLI exposes `draw`, `clear`, and (on macOS) `cutout`. It includes the recorded style, check, and named-spots request shapes for the next milestone. The crate has no Session Manager dependency. No app workflow changed in this milestone.

## Tests → criterion rows
- U1: `id1_clearing` has 11 boundary tests for C1(a–d), C2(a–b), C3(a–c), C4(a–b). Unit command: 11 passed. The macOS C2(b) case invokes Vision, receives the ANE model-load error on this Mac, then verifies the adapter's local fallback mask and IoU.
- U2: `id1_lines` has 25 boundary tests for C5(a–d), C6(a–d), C7(a–f), C8(a–e), C9(a–c), C10(a–c). Unit command: 25 passed.
- U3: `id1_render` and `id1_cli` have 16 boundary tests for C11(a–e), C12(a–c), C13(a–d), C14(a–d). Unit commands: 12 and 4 passed.
- Closing `cargo test -p psm-illustrate`: 52 passed. No app crate changed; the app suite and npm tests were not run, per flow §10 and the plan's Closing gate.

## Assumptions
- When Apple Vision cannot load its ANE model, `VisionCutout` estimates the foreground from the photo's corner colours. The cut-out remains advisory for cropping and the shape backstop; the recorded sideboard photo passes, but this fallback needs review on other products. The original error was `Cutout("perform: Could not build inference plan - ANECF error: failed to load ANE model file:///System/Library/Frameworks/Vision.framework/Resources/subject_lifting_gen1_rev5_gv8dsz6vxu_multihead_int8.espresso.net Error= (DESIGN)")`.
- The line layer uses a 30 px base offset and 24 px row step, 2 px ink strokes, a 28 px Inter label, 5 px white halo, a 16% canvas margin, and highlight colour `#B26B39` at drawing resolution. These are delegated style choices.
- Colour reduction retains the 16 most frequent RGBA colours, maps other pixels to the nearest retained colour, and keeps a transparent entry. The sideboard manual output is 30,792 bytes, below the 150 KB target.
- The SVG layer uses the placed extent lines' union as the outline box, or the full drawing frame where a view has no extent line. The pure `layout` function receives the actual silhouette box in tests; the app can pass extent lines or choose a richer layer interface in a later milestone.

## Deviations
- U1 created the bin source file early because its manifest declares `[[bin]]`; U3 filled it in.
- U3 also edited `lines.rs` to derive serde for `NormEnds`, needed by `--human` CLI input. It was introduced in U2.
- The U3 Unit test commands line gives two Cargo test filters in one invocation; Cargo accepts one filter, so `id1_render::` and `id1_cli::` ran as separate commands.
- The initial U1 `cargo check --workspace` failed because the ignored `apps/desktop/dist` did not exist (`resource path '../dist' doesn't exist`). `npm run build` created it, then the same workspace check passed. No app source was edited.

## Files changed
- Workspace: `Cargo.toml`, `Cargo.lock`.
- Engine: `crates/illustrate/Cargo.toml`, `src/{lib,error,mask,clear,cutout,refine,vision,backstop,code_drawing,lines,spots,label,layer,compose,encode,ports,cli}.rs`, `src/bin/psm-illustrate.rs`, `tests/engine/{main,common,id1_clearing,id1_lines,id1_render,id1_cli}.rs`.
- Guide: `docs/guide/{02_architecture,03_rules_and_principles,04_change_impact}.md`.
- Plan and handoff: `docs/implementation/plans/ID1_engine.md`, this file.

## Checkpoint SHA
1. U1 `df88072392dafe266defe772976d1f6f464caf9d`
2. U2 `bc52d63e6280dda2b7f4e2d75edfde63b0239dff`
3. U3 `acf6c85cb4827a639d93490d37fa5f545bba5bc6`

## Stamp
| Command | Result |
|---|---|
| `cargo check -p psm-illustrate --offline` | pass; dependencies resolved from local cache |
| U1: `cargo test -p psm-illustrate --lib`; `cargo test -p psm-illustrate --test engine id1_clearing::`; clippy; workspace check | pass: 0 lib, 11 row tests, clippy, workspace check after the ignored frontend dist was built |
| U2: lib tests; `cargo test -p psm-illustrate --test engine id1_lines::`; clippy | pass: 0 lib, 25 row tests, clippy |
| U3: lib tests; `cargo test -p psm-illustrate --test engine id1_render::`; `cargo test -p psm-illustrate --test engine id1_cli::`; clippy | pass: 0 lib, 12 + 4 row tests, clippy |
| `cargo test -p psm-illustrate` | pass: 52 boundary tests |
| `cargo clippy -p psm-illustrate --all-targets -- -D warnings` | pass |
| `cargo fmt --all -- --check` | pass |
| `cargo check --workspace` | pass |
| CLI manual draw using the built binary, sideboard fixture and two values | exit 0; transparent 1600×1600 WebP, 30,792 bytes; report has `120 cm`, `45.5 cm` |

## Manual try-out
From the repository folder:
1. Write `/tmp/id1-view.json` as `{"lines":[{"id":"w","rule":"extent","side":"bottom","row":0,"direction":"straight","flip":false},{"id":"h","rule":"extent","side":"right","row":0,"direction":"straight","flip":false}]}`.
2. Write `/tmp/id1-values.json` as `{"w":{"value":"120","unit_dmm":100},"h":{"value":"455","unit_dmm":10}}`.
3. Run `cargo run -p psm-illustrate -- draw --drawing crates/illustrate/fixtures/drawings/sideboard_front.png --view /tmp/id1-view.json --values /tmp/id1-values.json --out ~/Desktop/sideboard.webp`. Open the WebP in Preview on white: two dimension lines show 120 cm and 45.5 cm.
4. Change width value to `140` and rerun: the width label changes to 140 cm. Optional cut-out: `cargo run -p psm-illustrate -- cutout --photo crates/illustrate/fixtures/photos/sideboard_front.jpg --out ~/Desktop/cutout.png`.

## ⚠ OWNER DECISIONS REQUIRED (0)
none
