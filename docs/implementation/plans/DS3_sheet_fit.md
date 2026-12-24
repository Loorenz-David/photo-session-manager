---
phase: DS3_sheet_fit
title: The sheet's engine, part 1: the piece fitted exactly to its size, its place on the sheet, the path of a point, the PNG file
difficulty: high
projection: no
depends_on: []
---
# DS3 — The exact fit (book `08D` MC-DI8, MC-DI13 "Bytes", §32 points 6, 7)

**Tracker:** IMPLEMENTED (2026-12-24, claude-opus: `sheet/{mod,fit,png}.rs`; 9 engine tests `ds3_fit::`, `ds3_png::` green, one per row)

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: none; books 08D and 10I RATIFIED.)

## Goal
Given a cleared drawing, its framing, a size and a scale, the engine puts the piece on a 1600 × 1600 sheet at exactly the
right size and place, carries points there and back, and writes the PNG.
**Not here:** lines and numbers (DS4); any caller in the app (DS7, DS8); a change to `compose.rs` or `layer.rs` (PC-6).

## Read first
`flow.md` §4 · `master_plan_sheet.md` §4.2, §4.6, §5 (PC-6), §7 (`png`) · book `08D` MC-DI8, MC-DI13 "Bytes", §16, §28.2,
§28.5 · `crates/illustrate/src/{compose.rs, mask.rs, frame.rs, encode.rs, clear.rs, lib.rs}`,
`crates/illustrate/tests/engine/{main.rs, common.rs, cr35_frame.rs, uce_frame.rs}`.

## Files expected to change
`crates/illustrate/Cargo.toml`, `Cargo.lock`, `crates/illustrate/src/lib.rs`,
`crates/illustrate/src/sheet/{mod.rs, fit.rs, png.rs}` (new), `crates/illustrate/tests/engine/main.rs`,
`crates/illustrate/tests/engine/{ds3_fit.rs, ds3_png.rs}` (new), `docs/guide/02_architecture.md`. A helper of `compose.rs` or
`frame.rs` may become `pub(crate)`.

## Core mechanisms (the only functions that may have unit tests)
`sheet/fit.rs`: `silhouette_box`, `fit`, `to_sheet`, `from_sheet`.

## Tasks (in order)
1. `silhouette_box`: alpha > 127, connected parts under 0.05 % of the silhouette's pixels removed first.
2. `fit`: target size, `x0`, `y0` for each `Position`, with the factors of x and y.
3. `place_piece`: framing → box → resize to exactly the target → house palette → sheet. Everything outside is transparent.
4. `to_sheet` and `from_sheet`: a point of the unframed drawing through the framing and the box, and the exact inverse. A
   point the crop removed has no place.
5. A detail view without a size: proportions kept, fitted in 1020 × 1060.
6. `sheet_png` with the `png` crate. Guide.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| DS3·C1 | `silhouette_box` | a drawn piece with a soft edge (alpha 60, 127, 128); a speck of 0.04 % beside it; a part of 1 % beside it | the edge at the first pixel above 127; the speck ignored; the part kept in the box | MC-DI8 |
| DS3·C2 | `place_piece` (table) | the fixture pieces at the `s0` of master plan §4.6; a size of 0.1 cm | the drawn boxes are the table's `W' × H'`; never less than 1 × 1 | MC-DI8, M-DI8 |
| DS3·C3 | `place_piece` | sideboard front, side, top; round table top; a detail view of 40 × 30 | front x 290, y 907; side x 657, y 907; top x 290, y 657; round top x 290, y 290; the detail centred on (800, 800) | MC-DI8, M-DI9 |
| DS3·C4 | `place_piece` | drawings 5 % too wide and 5 % too tall, both 160 × 71 at 6.375 | both 1020 × 453; `factor_x / factor_y` about 0.952 and 1.05 | §32 6, M-DI8 |
| DS3·C5(a) | `to_sheet` on the drawn sheet | a marked pixel, with crop, quarter turn, flip and 3° straighten | the mark lies within 1 px of its mapped point | MC-DI8 |
| DS3·C5(b) | `from_sheet` | those points back; a point outside the box; a point the crop removed | the first within 0.01 px of the original; the second carried on by the same formula; the third has no place | MC-DI8 |
| DS3·C6 | `sheet_png` bytes, read chunk by chunk | the sideboard front | 1600 × 1600, 8-bit RGBA, not interlaced, `sRGB` = 0; no `tEXt`, `zTXt`, `iTXt`, `tIME`, `pHYs`; every pixel outside the box has alpha 0 | MC-DI13, M-DI11 |
| DS3·C7 | `sheet_png` twice | the same input | the same bytes | MC-DI13, M-DI11 |
| DS3·C8 | `place_piece` | a detail view without a size, 800 × 400 px | 1020 × 510, centred on (800, 800) | MC-DI7, §32B 5 |

## Delegated choices
- The resampling filter (Lanczos3, as `compose.rs`), and how specks are found (4 or 8 neighbours).

## Manual try-out
Nothing on screen. The orchestrator may look at the sheet the test writes to the temp folder.

## Guide files
`02_architecture.md` (§ the drawing engine: the sheet beside the old composition).

## Notes
- `Mask::from_alpha` uses > 0 and stays as it is for the old composition and the backstop. The sheet has its own box.
- The engine has no logging. It returns the factors, and DS7 logs `illustrator.sheet.fit`.
- Rounding is half away from zero, `x0` and `y0` use floor (MC-DI8).

## Review log
- **2026-12-24 implement r1 (claude-opus).** Built `crates/illustrate/src/sheet/`: `mod.rs` (constants, `Position`, `Fit`),
  `fit.rs` (`silhouette_box`, `fit`, `place_piece`, `to_sheet`, `from_sheet`), `png.rs` (`sheet_png`); direct dependency
  `png = "0.18"` (lock: one line); guide `02_architecture.md`. Tests: `tests/engine/ds3_fit.rs` (C1–C5(b), C8) and
  `ds3_png.rs` (C6, C7), 9 tests, drawings drawn by the test. No inline unit tests.
  Judgment calls: specks found with 8 neighbours; Lanczos3; `fit` takes the size in cm as `Option<(f64, f64)>` and the scale in
  px/cm (`None` = a detail without a size, which fills 1020 × 1060 with its proportions kept); the piece is copied onto the
  sheet with `imageops::replace` (not blended), so the palette's 0/255 alpha is the sheet's; `from_sheet` returns
  `Option` and answers `None` for a sheet point that falls outside the framed drawing (where the crop removed it), the
  inverse of `to_sheet`'s `None`; `sheet_png` only `debug_assert`s 1600 × 1600. A draft of the three `sheet/` files and
  the `main.rs`, `lib.rs`, `Cargo.toml` lines was already uncommitted in the tree at the start; it was checked against
  MC-DI8 / MC-DI13 and rewritten (blend → replace, `from_sheet` → `Option`, formatting).
  Observation: Lanczos3 on non-premultiplied RGBA (as `compose.rs`) leaves a 1 px dark rim where the piece meets a
  transparent opening (it snaps to the outline colour); the old composition does the same. Not changed (PC-6, delegated
  filter).
