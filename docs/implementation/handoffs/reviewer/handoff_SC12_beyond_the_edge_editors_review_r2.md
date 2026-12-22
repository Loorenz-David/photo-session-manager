---
plan: SC12_beyond_the_edge_editors
role: review
round: 2
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-22
actor: opus (pipeline-reviewer)
---

# Re-review r2: SC12 beyond the edge in the editors (APPROVED_WITH_NOTES)

**Gate:** the plan's Tracker line read `IMPLEMENTED` with the fix-1 note, and checkpoint `e938195f` is in `git log`.
Passed.

**Review history:** r1 settled C1–C6, the zero-allowance paths, the band geometry, H1–H8 and Assumptions 1–7. It raised
one blocking finding, F1 (Centre). This round looks only at the fix's delta.

## Perimeter check
`git show --stat e938195f` lists `apps/desktop/src/features/compose/refit.ts`,
`apps/desktop/src/features/compose/__tests__/sc12_geometry_allowance.test.ts` and
`docs/implementation/plans/SC12_beyond_the_edge_editors.md` (its Tracker line and Review log). These are exactly F1's
allowed files plus the plan's own line. After `e938195f`, only the runner's fix handoff and re-review prompt were
added. Nothing falls outside the perimeter.

**Checks** (reviewer run, code tree `e938195f`, one command at a time):
- `npx vitest run src/features/compose src/phone src/features/workspace`: 151 files / 1 196 tests, green on the third
  run. Runs 1 and 2 each failed one test only, `p33_split_grid.test.tsx` C4(d): the stage bar still read "Main 6 of 6"
  when the 1 s `waitFor` timed out. This is the known, pre-existing load flake (backlog rows P35 → P33, P37, P41 and P45).
  The file passed 3 of 3 runs alone. The fix touches no workspace code, and the test never calls `refit` Centre. It is
  not caused by this change, so it is recorded as a backlog note, not B4.
- `npm run typecheck`: clean.
- No Rust file changed, so there was no cargo, clippy or fmt run. The UI has no lint or format script.

## Findings resolved
- **F1 (B1): resolved as corrected.** `refit` `centre` now builds `clampRect({ …rect, x: (1 − w)/2, y: (1 − h)/2 },
  allowance)` before `shrinkInside`. `clampRect` (`geometry.ts:282`) bounds x to `[−left, 1 + right − w]`. A rect with
  w 1.3, allowance left 0.3 and right 0 therefore stays at x −0.3 (right edge 1.0), which `validate` accepts.
  `shrinkInside`'s centred fallback gets the same clamp. Its stop check (`rect.x === centred.x && rect.y === centred.y`)
  still ends the recursion, because re-centring an already clamped rect gives the same clamped rect. With zero
  allowance and w ≤ 1, `(1 − w)/2` already lies in `[0, 1 − w]`, so the old result is unchanged. The new case asserts
  `validate` = null on Centre's output, x −0.3, right edge 1.0 and y 0.15. The old even split (x −0.15) fails it, so the
  test bites on the exact defect.
- **Read in passing:** Flip still uses `clampRect(flipped)` with no allowance, which is consistent with Assumption 2
  (settled in r1). The phone's `reframe.ts` has no centre path with the same shape. Nothing else seen wrong.

## Triage
| Item | Class | Why |
|---|---|---|
| — | — | No blocking item remains. F1 is resolved. |

The one new observation (the C4(d) flake recurrence) is pre-existing, not caused by SC12, and passes on re-run. It goes
to the backlog as a note.

## Remaining findings
None blocking. Notes written to `docs/implementation/backlog.md` under "SC12_beyond_the_edge_editors (re-review r2)":
1. The `p33_split_grid.test.tsx` C4(d) flake recurred in 2 of 3 set runs. It is still unfixed since P35 and can turn any
   stamp red at random.

The r1 notes 1–4 were already in the backlog. Carry-forward: all go to the backlog (no named destination phase; the
paste/apply-with-allowance item is offered to the owner in the narrative).

## Write perimeter (this session)
- `docs/implementation/plans/SC12_beyond_the_edge_editors.md`: the Tracker line (→ APPROVED) and one Review log entry.
- `docs/implementation/backlog.md`: one appended entry.
- `docs/implementation/narratives/SC12_beyond_the_edge_editors.md`: new.
- This handoff.

There were no probe files and no production edits. No database or state was touched, and nothing was committed.

## Lessons for the plans
- None new. The r1 lesson stands: when a phase widens a bound, give every control that places the rect its own row.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
