---
plan: SC5_evening_and_set_extension
role: fix
round: 2
state: DONE
date: 2026-12-21
actor: claude-opus (pipeline-implementer)
---

# SC5 fix 1 (round 2)

Gate: the Tracker line read `CHANGES_REQUESTED` (review r1, 2 blocking findings, both routed production).

## Finding → what changed → files

### F1 (B1): with Even background on, set extension put the floor's fall-off back
- **What changed.** `extend_set` now takes the fitted floor surface as `Option<&[f64; 6]>`. `apply_decisions` passes
  `None` when `decisions.evening` is on, which makes the continuation's fall-off factor 1. The replaced area then
  stays at the evened level: reference white × the carried S. The shade and grain are unchanged. With evening off,
  `Some(surface)` keeps the earlier `F(target)/F(source)` continuation exactly, so C5(a), C5(b) and C5(c) are
  unchanged.
- **Test added.** `sc5_c5a_evened_set_continues_without_the_fall_off`. It uses C5(a)'s registering set with
  surroundings on `lit_floor(0.9 → 0.6)`, with the set's Even background on. It asserts that `evening` is true and
  the status is `applied`. It then checks mean linear Y over rows 300–360: the replaced area 460–640, and its far
  band 610–640, each within 3 % of the adjacent evened set at 447–460.
- **The test can fail.** With the call site temporarily set back to `Some(&decisions.surface)`, the test failed:
  replaced 0.831 against the adjacent evened set's 0.925. After the run the file was restored from a copy, and
  `git diff` shows only the fix.
- **Files:** `crates/infra/src/imaging/studio/pixels.rs`, `crates/testkit/tests/suite/native/sc5_evening.rs`,
  `crates/testkit/src/fake_develop.rs` (the builder that takes the gradient).

### F2 (B2): C1(b)'s wide plate did not register
- **What changed.**
  - `fake_develop.rs`: `set_with_surroundings` is split into `with_features()` (the coloured registration squares)
    and `with_surroundings(piece)` (features, stand, wall, then the optional piece). `set_with_surroundings` keeps
    its exact pixels.
  - C1(b)'s scene is now `lit_floor(640, 400, 0.9 → 0.7, shadow (80, 280, 60, 35) × 0.6, tiles).with_features()`
    with the piece, and no stand or wall. The plate is the same floor without the shadow or the piece.
  - In the plate set, `studio_set_outline` sets the outline to the whole frame. The test then asserts:
    - the registration is `Registered`;
    - `decisions.set_region` is present and covers every pixel of the photo, so L15's fit domain equals the
      no-plate one;
    - the two S PNGs' decoded words are bit-equal.
- **Files:** `crates/testkit/tests/suite/native/sc5_evening.rs`, `crates/testkit/src/fake_develop.rs`.

## Divergences
- **F2: the whole-floor outline is a person's outline, not the automatic one.** The correction expected the
  automatically found outline to cover the whole floor. It cannot, for a photo framed exactly like its plate.
  `find_set_region` gives the outline's left points `y/h` and its right points `(y+1)/h`, so the polygon closes its
  first and last rows on a slant. After carrying, the region misses the right half of row 0 and the left half of
  the last row. I measured 2,560 pixels uncovered at analysis size 2560 × 1600. Row 0 is a fit sample (stride 8), so
  the two S fields differed, as the reviewer's lesson anticipated.
- **What I tried first.** A photo framed slightly closer than the plate would have pushed the slanted rows outside
  the frame. Neither version registered on this sparse feature scene: 1 % closer gave 13 inliers and a 1 px shift
  gave 29, against the 40 required (outcome `Stale`). Identical framing registers exactly (rms ≈ 1e-12).
- **Why this alternative is sound.** The person's outline is the product's own path for the set's outline
  (`studio_set_outline`, C4(b)). With it the carried region is the full photo, the plate registers, and the row's
  input holds: "a set whose wide plate registers".
- **Not fixed here.** The slant in `find_set_region` is outside this fix's perimeter. It is an observation for the
  backlog, below.

## Observations for the coordinator (not fixed; outside the findings)
- **`find_set_region` slant.** It leaves half of the first and last rows of a full-frame set outside the carried
  region. On a real photo this is one analysis row at the frame's top and bottom edges. Those pixels count as
  off-set, so set extension may replace them, and they drop out of the fit's domain. Suggested note: emit the top
  and bottom corners at the same y (for example, the right side's first point at `y0/h` and the left side's last
  point at `(y_last+1)/h`).
- **Registration on sparse scenes.** On the feature-square scenes it does not survive a 1 % scale or a 1 px shift.
  Any future test that needs a plate framed differently from the photo should use SC2's `textured_floor`.

## Files changed
This session's perimeter (cycle-scoped):
- `crates/infra/src/imaging/studio/pixels.rs` (F1)
- `crates/testkit/src/fake_develop.rs` (F1/F2 builders)
- `crates/testkit/tests/suite/native/sc5_evening.rs` (F1 new test, F2 test rewritten)
- `docs/implementation/plans/SC5_evening_and_set_extension.md` (Tracker line and Review log entry only)
- This handoff (left for the runner's commit).

**Probe files (applied and reverted, not part of the fix):** `crates/infra/src/imaging/studio/pixels.rs`. The call
site was set to `Some(&decisions.surface)` for one run of the F1 test, then restored from a copy. While I was
working out C1(b), temporary diagnostics in `sc5_evening.rs` printed region coverage; they were removed before the
commit. The docs guide is unchanged: its §Studio clean-up does not describe the continuation's fall-off.

## Checkpoint SHA
`89619f16`: CHECKPOINT (not approved): SC5_evening_and_set_extension fix 1 (round 2).

## Stamp
Dev Mac, tree `89619f16`. Run one command at a time. The fix changed no shared code (no store, migrations or shared
services), so the full suite was not run (flow.md §4A).

| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite -- native::sc5_evening::` | 20 passed (19 earlier + the new F1 case) |
| `cargo test -p psm-infra --lib` | 31 passed (includes the SC5 units C1(a), C4(a)) |
| `cargo test -p psm-testkit --test suite -- native::` | 226 passed, 0 failed (SC4 and the rest of the studio pipeline that `apply_decisions` serves) |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `cd apps/desktop && npm run typecheck` | exit 0 |

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
