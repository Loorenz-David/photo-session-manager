---
plan: SC12_beyond_the_edge_editors
role: fix
round: 2
state: DONE
date: 2026-12-22
actor: opus (pipeline-implementer)
---

# Fix 1 (round 2): SC12 beyond the edge in the editors

Gate: the plan's Tracker line read `CHANGES_REQUESTED` (review r1, 2026-12-22). Passed.

## Finding → what changed → files

**F1 (B1, route: production): Centre sends a framing past a side that has no allowance.**
- `refit` `{ kind: 'centre' }` now builds the centred rect as `clampRect({ ...rect, x: (1 − w) / 2, y: (1 − h) / 2 },
  allowance)` and only then runs the straighten shrink. Centre now centres as far as the allowance permits. With left
  0.3 and right 0, a rect of w 1.3 stays at x −0.3, not −0.15.
- `shrinkInside`'s centred fallback, used when even the minimum size at the current centre falls outside the
  straightened image, applies the same clamp. Its stop check (`rect.x === centred.x && rect.y === centred.y`) still
  ends the recursion after one step, because `clampRect` is deterministic.
- Zero allowance gives the old result. A rect no wider than the photo, centred at `(1 − w) / 2`, already lies in
  `[0, 1 − w]`, so `clampRect` leaves it unchanged.
- New test, in the file the finding names: `SC12·C1(a)/C3 Centre with the allowance on one side only`. It uses
  allowance left 0.3 / right 0, frame 2560×1707 and rect (−0.3, 0.15, 1.3, 0.7), which is accepted before the change.
  After Centre, `validate` accepts the result, x is −0.3, the right edge is 1.0 and y is 0.15. The old code gave x −0.15
  and right edge 1.15, which `validate` answers `rect_outside`, so the test fails on the old code.
- Files: `apps/desktop/src/features/compose/refit.ts`,
  `apps/desktop/src/features/compose/__tests__/sc12_geometry_allowance.test.ts`.

## Divergences
None. The correction was applied as written.

## Files changed (declared write perimeter)
- `apps/desktop/src/features/compose/refit.ts` (production)
- `apps/desktop/src/features/compose/__tests__/sc12_geometry_allowance.test.ts` (test, one case added)
- `docs/implementation/plans/SC12_beyond_the_edge_editors.md` (only the Tracker line, plus a Review log entry)
- `docs/implementation/handoffs/implementer/handoff_SC12_beyond_the_edge_editors_fix_r2.md` (this file, not in the
  checkpoint; the runner commits handoffs)

No Rust, no migrations, no shared store code, no guide change. The guide's SC12 section describes the allowance in
every bound, and that is unchanged. No mutation-probe files, and no tool-recorded state.

## Checkpoint SHA
`e938195f`: `CHECKPOINT (not approved): SC12 fix 1 — Centre stays within the allowance` (the three paths above).

## Stamp
Run one after the other, on the working tree that became `e938195f`:
- `npx vitest run src/features/compose/__tests__/sc12_geometry_allowance.test.ts`: 1 file, 26 tests, green.
- `npx vitest run src/features/compose src/phone src/features/workspace`: 151 files, 1 196 tests, green. That is the
  review's 1 195 plus the new case.
- `npm run typecheck` (`tsc --noEmit`): clean.
- The UI has no lint or format script. Clippy and fmt were not run, because no Rust file changed. The full suite was not
  run either: the fix is local to `refit.ts` and touches no shared code (flow.md §4A).

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
