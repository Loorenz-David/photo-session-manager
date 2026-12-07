---
plan: IC1_look_and_defects
role: fix
round: 2
state: DONE
date: 2026-12-07
actor: codex
---
# Handoff — IC1 look and defects, fix r2

## Finding → what changed → files

- **B1-1 — stacked line leaves a hole in the inner line.** Label clearing now uses the same stacked row that
  `line_svg` draws and is disabled when numbers are off. C3(a) checks both row offsets in SVG and verifies the
  composed extent line remains intact. Files: `crates/illustrate/src/compose.rs`,
  `crates/illustrate/tests/engine/ic1_look.rs`.
- **B1-2 — Place points arrow nudge changes the photo.** A consumed arrow nudge now stops propagation after it
  moves the focused end. The regression test confirms the point moves, the large view stays open, and the active
  photo stays selected. Files: `apps/desktop/src/features/workspace/PlacePoints.tsx`,
  `apps/desktop/src/features/workspace/__tests__/ic1_large_view.test.tsx`.
- **B2-1 — C3(a) cannot detect ignored stacking.** The test reads the extent and gap dimension path offsets and
  checks the composed extent row. File: `crates/illustrate/tests/engine/ic1_look.rs`.
- **B2-2 — C2(c) cannot distinguish ticks or assert the gap.** The test parses SVG path geometry, verifies each
  tick is a straight slash of the required length, and verifies two separated line segments with the number anchor
  between them. File: `crates/illustrate/tests/engine/ic1_look.rs`.
- **B2-3 — C2(e) misses highlight details and fixtures.** The test now checks each highlighted endpoint box, the
  highlighted number, and the unhighlighted right line across all 15 fixtures, plus zero highlight pixels when
  nothing is selected. File: `crates/illustrate/tests/engine/ic1_look.rs`.

## Divergences

None.

## Files changed

- `apps/desktop/src/features/workspace/PlacePoints.tsx`
- `apps/desktop/src/features/workspace/__tests__/ic1_large_view.test.tsx`
- `crates/illustrate/src/compose.rs`
- `crates/illustrate/tests/engine/ic1_look.rs`
- `docs/implementation/plans/IC1_look_and_defects.md` (tracker and Review log)
- `docs/implementation/handoffs/implementer/handoff_IC1_look_and_defects_fix_r2.md`

## Checkpoint SHA

This handoff is included in the checkpoint commit; use `git log -1 --format=%H` to read its SHA.

## Stamp

| Command | Result |
|---|---|
| `cargo test -p psm-illustrate --test engine ic1_look::ic1_c2c` | Passed |
| `cargo test -p psm-illustrate --test engine ic1_look::ic1_c3a` | Passed, including the final composed extent/gap fixture |
| `npx vitest run src/features/workspace/__tests__/ic1_large_view.test.tsx` | 7 passed |
| `cargo test -p psm-illustrate` | All 12 IC1 engine tests passed; crate total 70 passed and the existing `id1_clearing::id1_c2b_vision_cutout` could not load Apple's Vision model in this sandbox (the phase plan anticipates this environment failure) |
| `npx vitest run src/features/workspace` | 192 passed |
| `cargo clippy -p psm-illustrate --all-targets -- -D warnings` | Passed |
| `cargo fmt --all -- --check` | Passed |
| `npm run typecheck` | Passed |

No shared code changed, so the workspace suite was not run. The phase tracker is `IMPLEMENTED` with note `fix 1`.

## ⚠ OWNER DECISIONS REQUIRED (0)

None.
