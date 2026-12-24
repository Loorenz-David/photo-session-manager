---
plan: DS3_sheet_fit
role: implement
round: 1
state: DONE
date: 2026-12-24
actor: claude-opus (pipeline-implementer)
---
# Handoff — DS3_sheet_fit, implement r1

**Gate:** intention RATIFIED; books 08D and 10I RATIFIED; `depends_on: []`; DS3 tracker was `NOT_STARTED`. Passed.

## What was built
- **The drawing sheet's exact fit.** Given a cleared drawing, its framing, a size in cm and the group's scale, the engine puts
  the piece on a transparent 1600 × 1600 sheet at exactly `round(W·s) × round(H·s)` pixels (never under 1 × 1), with width and
  height scaled separately. A drawing whose proportions are a little off is stretched to its numbers, and the x and y factors
  come back for DS7 to log.
- **Its place.** Standing views are centred at x = 800 with their feet on y = 1360. Views seen from above and detail views are
  centred on (800, 800). A detail view without a size keeps its proportions and fills 1020 × 1060.
- **The silhouette box** counts pixels with alpha > 127 and drops loose specks (connected parts under 0.05 % of the silhouette)
  first, so one stray speck can't shrink the piece.
- **The path of a point.** `to_sheet` carries a point stored on the unframed drawing through the framing and the box onto the
  sheet. `from_sheet` is the exact inverse. A point the crop removed has no place either way.
- **The PNG file.** `sheet_png` writes 8-bit RGBA, not interlaced, with an `sRGB` chunk (perceptual) and no text, time or
  physical-size chunk. Compression and filter are fixed, so the same sheet gives the same bytes.
- Code: `crates/illustrate/src/sheet/{mod.rs, fit.rs, png.rs}`, all names as in master plan sheet §4.2. Nothing in the app calls
  it yet (DS7). `compose.rs`, `layer.rs` and `frame.rs` are unchanged (PC-6): `frame`'s public `frame_drawing`, `map_point`,
  `unmap_point`, `framed_size` and `palette::snap_house` are called, not copied.

## Tests → criterion rows
One behaviour test per row. No inline unit tests. All 9 are green (`cargo test -p psm-illustrate --test engine ds3_`).

| Row | Test | Assertion shape |
|---|---|---|
| DS3·C1 | `ds3_fit::ds3_c1_silhouette_box_soft_edge_speck_and_part` | `silhouette_box == Some(PxBox{100,50,379,289})`: left edge at alpha 127 excluded, right column at 128 included, top row at 127 excluded, 16 px speck (0.039 %) ignored, 400 px part (0.98 %) inside the box. Exact, as specified |
| DS3·C2 | `ds3_fit::ds3_c2_drawn_boxes_are_the_target_sizes` | for all 9 fixture views of §4.6 at their `s0`: the drawn box on the sheet and `Fit.width × height` equal the table's `W' × H'` exactly; 0.1 cm and 0.04 cm → target 1 × 1 and drawn box `(800, 1359, 1, 1)`. Exact |
| DS3·C3 | `ds3_fit::ds3_c3_positions_on_the_sheet` | drawn box top-left exactly front (290, 907), side (657, 907), top (290, 657), round top (290, 290); standing feet `y0 + h == 1360`; the 40 × 30 detail is exactly (290, 418, 1020, 765), centre within 1 px of (800, 800). Exact |
| DS3·C4 | `ds3_fit::ds3_c4_off_proportions_are_fitted_to_the_numbers` | 336 × 142 and 320 × 149 drawings at 160 × 71, 6.375 → both drawn 1020 × 453; `factor_x/factor_y` within 0.005 of 0.952 and 1.05 |
| DS3·C5(a) | `ds3_fit::ds3_c5a_a_marked_pixel_lies_under_its_mapped_point` | crop + quarter turn + flip + 3°: the centre of the sheet's outline-coloured mark lies within 1 px of `to_sheet(mark)` on each axis |
| DS3·C5(b) | `ds3_fit::ds3_c5b_from_sheet_is_the_exact_inverse` | 5 points back within 0.01 px; a point outside the box (inside the crop) lands outside the target box and comes back within 0.01 px; a crop-removed point: `to_sheet == None`, and a sheet point in the cut area: `from_sheet == None` |
| DS3·C6 | `ds3_png::ds3_c6_sheet_png_bytes` | chunks parsed: IHDR 1600 × 1600, depth 8, colour type 6, interlace 0; exactly one `sRGB` with data `[0]`; none of `tEXt zTXt iTXt tIME pHYs`; IEND last; decoded file: no pixel outside the target box has alpha ≠ 0 |
| DS3·C7 | `ds3_png::ds3_c7_same_input_same_bytes` | two full runs (place + encode) give byte-equal files |
| DS3·C8 | `ds3_fit::ds3_c8_detail_without_a_size_keeps_its_proportions` | 800 × 400 detail with no size → `Fit` 1020 × 510 and drawn box exactly (290, 545, 1020, 510), centred on (800, 800) |

Every test in the two files is in this table. There are no orphan tests.

## Assumptions
- **Specks use 8 neighbours** (delegated): a diagonal touch counts as connected, so a thin diagonal leg isn't mistaken for specks.
- **Resampling Lanczos3** (delegated, as `compose.rs`).
- **`fit(source_box, size: Option<(f64, f64)>, scale, position)`:** size in cm, scale in px per cm. `None` means a detail view
  without a size. The registry fixes the name, not the signature. The caller (DS7) passes cm from tenths.
- **`from_sheet` returns `Option`.** `None` when the sheet point falls outside the framed drawing, i.e. where the crop removed
  it. This is the inverse of `to_sheet`'s `None` (MC-DI8 "a point the owner's crop removed leaves its line unplaced"; DS3·C5(b)
  "the third has no place"). Inside it, no clamping, so the inverse stays exact.
- **The piece is copied onto the sheet (`imageops::replace`), not blended,** so the palette's 0/255 alpha is exactly what the
  sheet holds.
- **`sheet_png` debug-asserts 1600 × 1600** rather than refusing at run time. Its input always comes from the sheet functions.
- The C1 and C5 fixtures and the "fixture pieces" of C2/C3 are drawn by the tests (body + two legs, or solid blocks), at 2 px per
  cm of the §4.6 sizes. The "detail view of 40 × 30" in C3 is read as 40 × 30 cm at its own `s0 = min(1020/40, 1060/30)`.

## Deviations
- **A draft was already in the tree.** At session start, uncommitted draft versions of the three `sheet/` files and of the
  `Cargo.toml`, `lib.rs` and `main.rs` lines were present (not from this session's context; `main.rs` named test files that
  did not exist). I checked them against MC-DI8 / MC-DI13 and rewrote them: blending replaced by an exact copy, `from_sheet` made
  `Option`, IEND written by `finish()`, rustfmt. Everything committed is this session's reviewed version.
- **Actor.** The prompt names actor `codex`; this session ran on Claude Opus, so the tracker and frontmatter say `claude-opus`.
- **Suite split into two commands** so that each stays under the 10-minute foreground limit: `--workspace --exclude psm-testkit`,
  then `-p psm-testkit`. Together these are exactly `cargo test --workspace`. Each test ran once.
- **Red baseline** (Task 0): not captured as a separate run. The test files were written against the draft functions, so the
  first run was already green. No baseline is reconstructed here.

## Observation for the reviewer and DS7
Lanczos3 on non-premultiplied RGBA, as `compose.rs` does it, leaves a 1 px dark rim where the piece meets a transparent opening
(visible inside the leg gap in the temp sheet; it snaps to the outline colour). The old composition behaves the same, and real
drawings carry an outline there anyway. Not changed (PC-6, delegated filter). The temp sheet of the sideboard front is 13.7 kB
(the 2 MB note of §6 does not apply).

## Files changed (write perimeter; checkpoint commit)
- `Cargo.lock` (one line: `png` under `psm-illustrate`)
- `crates/illustrate/Cargo.toml` (`png = "0.18"`)
- `crates/illustrate/src/lib.rs` (`pub mod sheet;`)
- `crates/illustrate/src/sheet/mod.rs`, `fit.rs`, `png.rs` (new)
- `crates/illustrate/tests/engine/main.rs` (`mod ds3_fit; mod ds3_png;`)
- `crates/illustrate/tests/engine/ds3_fit.rs`, `ds3_png.rs` (new)
- `docs/guide/02_architecture.md` (§ `crates/illustrate`: the sheet beside the old composition)
- `docs/implementation/plans/DS3_sheet_fit.md` (Tracker line; Review log entry)
- This handoff (not in the commit; the runner commits handoffs)

No mutation probes (flow.md §4). No archgraph in this project. No declared re-derivations: no older test changed.

## Checkpoint SHA
`ba593e029681f7e226c849677f44cc06047fbd25` (on `feature/drawing-sheet`, parent `8c4f6a49`). Clean tree after it.

## Stamp (closing gate, once, one command after the other, foreground, on the tree of the checkpoint)
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | built (the usual chunk-size warning) |
| `cargo test --workspace --no-run` | built, 38 s |
| `cargo test --workspace --no-fail-fast --exclude psm-testkit` | exit 0: 25 programs, 2 328 passed, 0 failed (5 min 55 s) |
| `cargo test -p psm-testkit --no-fail-fast` | 3 030 passed, **106 failed** (9 min 45 s): `p45` 4, `p46` 24, `p48` 30, `p49` 1, `p50` 15, `p51b` 4, `p53` 1, `p54` 6, `p55` 2, `p57` 6, `p60` 5, `p63` 2, `ucn_settings_log` 3, `native::ne4_shadow` 1, `p29_master_and_output_render` 1, `p43_ftp_receiver` 1. Messages: "Bad file descriptor" |
| re-run alone directly after: `cargo test -p psm-testkit --test suite --no-fail-fast -- native::ne4_shadow p29_master_and_output_render p43_ftp_receiver p45_ p46_ p48_ p49_ p50_ p51b_ p53_ p54_ p55_ p57_ p60_ p63_ ucn_settings_log` | **223 passed, 0 failed**. So all 106 are the known environment failure (master plan sheet §7 rule). None is in a module this phase touches: the phase changed only `psm-illustrate`, with no new caller |
| `cargo clippy --workspace --all-targets -- -D warnings` | first run: 1 error in my test (`type_complexity` on the C2 case table), fixed with a `type SizeCase`; re-run exit 0; DS3 tests re-run 9/9 |
| `cargo fmt --all -- --check` | exit 0 |
| `cd apps/desktop && npm run typecheck` | exit 0 |
| `cd apps/desktop && npm test` | 389 files, 2 676 tests passed |

Note for the orchestrator: three failing modules (`native::ne4_shadow`, `p29`, `p43`) are outside the list in master plan §7
("camera modules p45–p63 and ucn_settings_log"). They have the same "Bad file descriptor" message and pass alone, so I counted
them as the known failure under the §7 rule.

## Manual try-out
Nothing on screen (the app does not call the sheet until DS7).
1. `cargo test -p psm-illustrate --test engine ds3_`. 9 tests pass in a few seconds.
2. Open `$TMPDIR/ds3_sideboard_front.png` (macOS: `open "$TMPDIR/ds3_sideboard_front.png"`). It shows a 1600 × 1600
   transparent sheet with a drawn sideboard front of 1020 × 453 px, its top-left at (290, 907) and its feet on y = 1360.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
