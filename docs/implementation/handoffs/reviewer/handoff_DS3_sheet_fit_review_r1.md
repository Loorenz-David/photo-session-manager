---
plan: DS3_sheet_fit
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-24
actor: opus (pipeline-reviewer)
---
# Handoff — DS3_sheet_fit, review r1

**Gate:** the plan's Tracker read `IMPLEMENTED`; checkpoint `ba593e029681f7e226c849677f44cc06047fbd25` exists (on
`feature/drawing-sheet`). Passed.

## Verified correct
- **Perimeter.** `git show --stat ba593e02` = exactly the 11 declared paths: `Cargo.lock` (one line), `crates/illustrate/Cargo.toml`
  (`png = "0.18"`, as registry §4.2), `src/lib.rs` (`pub mod sheet;`), `src/sheet/{mod,fit,png}.rs`, `tests/engine/main.rs`,
  `tests/engine/{ds3_fit,ds3_png}.rs`, `docs/guide/02_architecture.md`, the plan file. No extra, none missing.
- **Checks (reviewer, one at a time, foreground).** `cargo test -p psm-illustrate`: lib 16, engine 178 (169 before + 9 DS3)
  passed. `cargo clippy -p psm-illustrate --all-targets -- -D warnings`: 0. `cargo fmt --all -- --check`: 0. No UI file
  changed, so the implementer's typecheck / `npm test` stamp stands.
- **Full-suite stamp.** 106 testkit failures ("Bad file descriptor"), all passing alone directly after. Three modules are
  outside master plan sheet §7's named list; I re-ran them alone:
  `cargo test -p psm-testkit --test suite --no-fail-fast -- native::ne4_shadow p29_master_and_output_render p43_ftp_receiver`
  → 65 passed, 0 failed. The phase adds an uncalled module and a dependency already in the lock, so these cannot be its
  doing. Not B4 (backlog note 1 for the rule's wording).
- **Rows (production read, then test).** Every row has one test at its boundary with exact values re-derived from master
  plan §4.6 / MC-DI8:
  - C1 `silhouette_box`: `alpha > 127`; 8-connected parts below `0.0005 ·` solid count dropped before the union box. Test
    asserts the exact box (100, 50, 379, 289): would fail for `≥ 127` (x0 99, y0 49), `> 0` (x0 98), no speck removal (x0 10)
    or part removal (x1 299).
  - C2 `place_piece` sizes: `W' = max(1, round(W·s))` per axis (`f64::round` = half away from zero). All nine §4.6 boxes
    asserted both as `Fit` and as the drawn box on the sheet; 0.1 cm and 0.04 cm → 1 × 1 at (800, 1359).
  - C3 positions: `x0 = 800 − W'/2` (integer floor), standing `1360 − H'`, from above / detail `800 − H'/2`. Exact
    top-lefts (290, 907), (657, 907), (290, 657), (290, 290); detail 40 × 30 at 25.5 px/cm → (290, 418, 1020, 765).
  - C4: both off-proportion drawings drawn 1020 × 453; ratios 0.9516 and 1.0484 (test tolerance 0.005 around 0.952 / 1.05).
  - C5(a): the mark's position is measured from the sheet's pixels, independently of `to_sheet`; a missed flip, turn or
    the 3° straighten (≈ 5 px here) would fail the 1 px bound.
  - C5(b): `from_sheet` is the algebraic inverse (factors = `W'/box.width` with `PxBox`'s inclusive width, the same
    quantity the resize maps); round trips within 0.01 px; the point outside the box is asserted to land outside the target
    box, so a clamping `to_sheet` fails; crop-removed point → `None` in both directions (same tolerance as `map_point`).
  - C6 `sheet_png`: chunks parsed from bytes — IHDR 1600 × 1600 / 8 / 6 / interlace 0, one `sRGB` = 0, none of the five
    forbidden chunks, IEND last; the decoded file has no non-transparent pixel outside the target box. Production sets
    only colour, depth, sRGB, compression `Balanced`, filter `Adaptive` (§6 delegated choice).
  - C7: two full runs give equal bytes.
  - C8: no size → `min(1020/bw, 1060/bh)` keeps proportions: 800 × 400 → 1020 × 510 at (290, 545).
- **No orphan tests**: the two files hold exactly the nine row tests. No inline unit tests (Core mechanisms allowed them).
- **PC-6:** `compose.rs`, `layer.rs`, `frame.rs` unchanged; `frame_drawing`, `map_point`, `unmap_point`, `framed_size`,
  `snap_house` are called, not copied. Registry §4.2 names and constants match.
- **Assumptions** (handoff): 8 neighbours, Lanczos3 (both delegated); `fit` taking cm + px/cm with `None` for a sizeless
  detail; `from_sheet → Option`; `replace` instead of blending onto an empty sheet (equivalent there); `debug_assert` of
  1600 × 1600; fixtures drawn by the tests; the C3 detail read as cm at its own `s0`. None contradicts 08D MC-DI7, MC-DI8,
  MC-DI13 or §32B. Reported in the narrative.
- **Hard constraints H1–H8:** pure engine with no I/O, no external call, no Tauri, no `psm-*` dependency; deterministic
  output (H4 spirit, C7). Hold.
- **Guide:** `02_architecture.md` § `crates/illustrate` describes `sheet/` accurately.

## Findings
None blocking (B1–B4: none).

## Notes written to backlog
Appended under **DS3_sheet_fit reviewer r1** in `docs/implementation/backlog.md`:
1. Master plan sheet §7's known-failure list omits `native::ne4_shadow`, `p29`, `p43`, which fail the same way and pass
   alone; read strictly, the next closing gate stops on them.
2. Lanczos3 on non-premultiplied RGBA leaves a 1 px dark (outline-coloured) rim where the piece meets transparency inside
   its box; check on a real sheet in DS7, resize premultiplied in `sheet/` if seen.

| Note | Destination |
|---|---|
| 1 | orchestrator (amend master plan sheet §7 before DS4's closing gate) |
| 2 | DS7_product_plan (first real sheet) |

## Write perimeter (this session)
- `docs/implementation/plans/DS3_sheet_fit.md` (Tracker line; Review log entry)
- `docs/implementation/backlog.md` (appended notes)
- `docs/implementation/narratives/DS3_sheet_fit.md` (new)
- this handoff
No production or test file touched; no probes; the only side effect of running tests is the test's own
`$TMPDIR/ds3_sideboard_front.png`. Nothing committed.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
