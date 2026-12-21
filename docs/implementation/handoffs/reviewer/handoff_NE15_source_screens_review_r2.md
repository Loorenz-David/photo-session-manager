---
plan: NE15_source_screens
role: review
round: 2
verdict: APPROVED
state: DONE
date: 2026-12-21
actor: opus (pipeline-reviewer)
---
# NE15 source screens: re-review r2 (after fix 1)

**Review history.** Round 1 verified C1(a)–C5(a) at their boundaries, the implementer's assumptions against `10M` MC-ND14
§1–§4 and `10K` ND11–ND12, H1–H8 and the guide. It raised one blocking finding: F1 (B4), the touched features'
test run exited 1 with 185 unhandled rejections from `useRenderErrors`. Those settled areas are not re-verified here.

**Gate.** The plan's Tracker line read `IMPLEMENTED` with a fix note. The fix checkpoint `452eb85a` exists. Passed.

## Perimeter check
`git show --stat 452eb85a`: `apps/desktop/src/features/workspace/PhotoTile.tsx` (+3/−1) and
`docs/implementation/plans/NE15_source_screens.md` (Tracker line and Review log, the fix session's own lane). F1 allowed
exactly this production file (and `services/export.ts`, which was not touched). No test file was mocked or changed.
Nothing outside the perimeter.

## Checks run (one at a time, in `apps/desktop`; no Rust changed, so no cargo, clippy or fmt)
| Command | Result |
|---|---|
| `npm test` (full `vitest run`) | 364 files, 2 514 tests passed, **0 unhandled errors, exit 0** |
| `npm run typecheck` | exit 0 |

## Findings resolved
- **F1: resolved as its correction said.** The `onExportProgress(...)` chain in `useRenderErrors` now ends with
  `.catch(() => undefined)`. I read the seam adversarially:
  - In the app window, `listen` resolves. The `.then` still stores or calls `stop`, so subscription and cleanup are
    unchanged.
  - With no bridge, the rejection is swallowed. `exportNeeded` stays `false`, and the tile still learns
    `capture_one_needed` from the publish error. This is the documented fallback.
  - The catch sits after `.then`, so it would also swallow an error thrown by `stop()` on an unmount race. That is
    harmless, because the subscription is already gone.
  - The hook's dependencies and return value are unchanged. C5(a)'s test still passes in the full run.

## Triage
No blocking item remains, so no triage is needed (flow.md §5).

| Item | Class | Why |
|---|---|---|
| (none) | — | — |

## Remaining findings
None. The four round-1 notes are already in `docs/implementation/backlog.md` (NE15 r1 entry). This round adds no new note.

## Probe declaration
This review edited only its own files: this handoff, the plan's Tracker line and a Review log entry, and the narrative
`docs/implementation/narratives/NE15_source_screens.md`. No production or test file was touched, and no state changed.
Nothing was committed.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
