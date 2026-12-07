---
plan: CR21_instant_standard
role: fix
round: 2
state: DONE
date: 2026-12-06
actor: opus
---
# CR21 — The instant standard — fix 1 (round 2)

**Gate.** The plan's Tracker line read `CHANGES_REQUESTED` (review r1). The review has one blocking finding, F1, routed
`production`. No notes were worked on.

## Finding → what changed → files

### CR21·R1·F1: a change announced during a read that brings nothing newer is never read
- **What changed.** I took the correction's first option: restore rule 3 exactly. `RevisionedRead.read` no longer
  lowers `wanted` after a read that brought no newer `rev`. When a read returns, its view is offered (rule 1), and then
  one more read starts iff `wanted > shown` (IA8, SY3 (3)).
  - A signal that arrives during a read is now always read. This holds for the lists (`revisionedLoad`), the workspace's
    session and template readers, and the phone's `SessionSync`.
  - `SessionSync` is again exactly the pre-CR21 reader, as the v12 PL note requires.
  - The header comment of `revisioned.ts` now states rule 3 as IA8 says it, and why it cannot loop: every read answers
    at a `rev` ≥ every signal sent before it.
  - Assumption 17 and Deviation 4 of implement r1 are withdrawn.
  - File: `apps/desktop/src/lib/instant/revisioned.ts`.
- **Construction (test fakes that relied on the guard).** With rule 3 restored, five test files crashed: their worker ran
  out of memory in a read loop. The cause was fakes answering a fixed `rev` (0 or 10) below the revisions they signalled.
  Each fake now answers at the current revision, as the Mac does. No assertion changed.
  - `apps/desktop/src/features/workspace/__tests__/t2_template_containers.test.tsx`: the fake session view answers
    `signals.at` (10, then 11 when the test signals 11). It is reset after each test.
  - `apps/desktop/src/features/workspace/__tests__/p08_workspace_ui.test.tsx`: `view()`'s `rev` is a getter on the
    file's signalled revision (`delivered.rev`).
  - `apps/desktop/src/features/compose/__tests__/harness.tsx`: the same `view()` change. This fixed `p41_editor_sync` and
    `p58_compose_on_camera_preview`, which use the harness.
  - `apps/desktop/src/features/compose/__tests__/cr16_quick_framing.test.tsx`: the template view's `rev` is the same
    getter (it imports `delivered` from the harness).
- **Core-mechanism case** (`RevisionedRead` is a listed core mechanism).
  - New file: `apps/desktop/src/lib/instant/__tests__/cr21_revisioned_read.test.ts`.
  - Test: `cr21_ia8_a_signal_during_a_read_that_brings_nothing_newer_is_still_read`.
  - Steps: rev 10 is shown. A message without a revision starts a read that answers 10. Signal 11 arrives during that
    read.
  - Assertion: exactly one more read starts, it shows 11, and nothing reads after it (3 reads in total).
  - Under the old guard the count stays at 2 and `shownRev` at 10, so the test fails on the bug.
- **Guide.** `docs/guide/02_architecture.md` (~:1374) now says this: one more read whenever a signal newer than what is
  shown arrived, even when the read in flight brought nothing newer. It also states the fixture rule: a fake Mac answers
  at a `rev` ≥ its signals.

## Divergences
- **New test file, not a case in an existing one.** The finding allows "one added case in a `lib/instant/__tests__/`
  test". The only test in that folder is `cr21_mac_prediction.test.ts`, which covers prediction parity, not the reader.
  So the one case went into a new file in the same folder. It is still one case.

## Files changed
In checkpoint `8ce7c331`:
- `apps/desktop/src/lib/instant/revisioned.ts` (production)
- `apps/desktop/src/lib/instant/__tests__/cr21_revisioned_read.test.ts` (new)
- `apps/desktop/src/features/workspace/__tests__/t2_template_containers.test.tsx`
- `apps/desktop/src/features/workspace/__tests__/p08_workspace_ui.test.tsx`
- `apps/desktop/src/features/compose/__tests__/harness.tsx`
- `apps/desktop/src/features/compose/__tests__/cr16_quick_framing.test.tsx`
- `docs/guide/02_architecture.md`

These are left uncommitted for the runner, as in implement r1:
- `docs/implementation/plans/CR21_instant_standard.md` (the Tracker line and a Review log entry);
- this handoff.

Not changed:
- anything under `apps/desktop/src/phone/__tests__/`;
- any Rust file;
- `prediction_cases.json`.

No mutation-probe files were made.

## Checkpoint SHA
`8ce7c331`: CHECKPOINT (not approved): CR21 fix 1 — IA8 rule 3 restored (F1)

## Stamp
Run once each, one command at a time, from `apps/desktop`:

| Command | Result |
|---|---|
| `npx vitest run src/lib/instant src/features src/phone` (first run, before the fakes were fixed) | 5 files crashed (out of memory in read loops, the fakes above) |
| the five crashed files plus the new test, re-run individually | all green |
| `npm test` (the whole UI suite, since `revisioned.ts` is read by every list and the phone; it covers the review's re-run set) | 218 files / 1584 tests ✓ |
| `npm run typecheck` | ✓ |

No Rust file changed, so there was no cargo, clippy or fmt run.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
