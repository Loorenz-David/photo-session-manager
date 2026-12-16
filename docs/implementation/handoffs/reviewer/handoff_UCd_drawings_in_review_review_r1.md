---
plan: UCd_drawings_in_review
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-16
actor: claude-opus-5.5 (pipeline-reviewer)
---
# Review — UCd_drawings_in_review, round 1

**Gate:** tracker was `IMPLEMENTED`; checkpoint `3d517cce` exists in `git log`. Passed.

## Verified correct
- **Perimeter.** `git show --stat 3d517cce` = the 10 declared paths exactly (3 new, 4 edited app files, 3 guide files).
  The tracker, review log and handoff are in `0aa158ff`. Nothing extra and nothing missing.
- **Checks (reviewer, clean tree at `0d2cf962`).** `npx vitest run src/features/form src/features/workspace`: 71 files,
  459 passed. `npm run typecheck`: clean. The diff is frontend only, so the implementer's stamp stands for
  `cargo test --workspace` (4716), clippy, fmt and `npm test` (2383).
- **RV.1.** `reviewDrawings` lists needs_points and failed always, needs_check when not approved, and to_check when not
  approved **only while** `needs_approval`. It keeps view order and excludes everything else. The same function feeds
  the section and `useReviewDrawingsCount`, so the listed drawings and the counted drawings always agree.
- **RV.2.** The section is rendered after `ReviewBody` in `AiReviewTab`, so it is the panel's last element in all three
  branches. It is absent when nothing is listed. The cards are `DimensionCard` with the shared `useDimensionStage`
  handlers. The shared-file rule held: the suggestion rows, `allChecked`, `requestTexts` and `waitingSuggestions` are
  unchanged.
- **RV.3.** The badge and "n to review" read `reviewEntries.length + drawingsToReview`. The landing adds
  `drawingsToReview > 0`, still runs once, and a field position still wins.
- **RV.4.** `DimensionStage` portals to `container ?? #dimension-stage-root ?? body`. The form passes a
  `[data-drawings-stage]` layer in a `relative` wrapper around `MediaColumn`. The Esc handler is registered on window
  in the capture phase, so it runs before Radix's document-capture Esc. It now ignores only the dialog that contains
  the view, so Esc closes the view and not the form, and the Remove and Send back dialogs still own the keys.
- **Refactor.** `useDimensionStage` is a faithful move of the strip's state and handlers. The strip's tests are
  unchanged and green.
- **Tests (one per row, at the row's boundary, each fails on a wrong outcome).**
  - C1(a)/(b): exact name lists, plus the cards' outerHTML compared with the strip's.
  - C2(a)–(c): `lastElementChild` and document order per branch. C2(d): the section is absent.
  - C3: drives both the section and the strip and compares the exact call arguments and the placing view.
  - C4: exact counts 5 and 1, with matching header labels.
  - C5(a)–(c): checks which tab is selected.
  - C6: `requestTexts` calls are exactly `[[7,'all_checked']]`.
  - C7: the view is inside the container, not in the workspace root and not directly in body. Close and Esc both leave
    the form open on AI review.
- **Assumptions 1–8** are consistent with 08D §29. None contradicts the intention. They are explained to the owner in
  the narrative.
- **H1–H8.** No backend, command, event, external write, pixel work or Tauri coupling. All hold.
- **Guide.** `01_product`, `02_architecture` and `04_change_impact` (appended) describe the change.

## Findings
None blocking (B1–B4).

## Notes written to backlog
These are in `docs/implementation/backlog_uc_illustrator/UCd_drawings_in_review.md`, as the plan names. They are not
in `backlog.md`.
1. **The landing misses drawings that are read after the form.** The landing effect runs once, on the first `form`
   answer. I confirmed this with a scratch test (in `src/features/form/__tests__/`, deleted afterwards; no production
   file was touched): when the drawings read resolves after the form, the badge shows 1 but the tab stays on Details.
   This is rare because the strip and the read-ahead keep the key warm. Destination: the next corrections round, or
   UCe if it touches the form.
2. **Two "Waiting…" lanes for one session** (the section and the strip behind the form). Cosmetic. Destination: the
   backlog.
3. **`useDrawingNotes(sessionId ?? -1)`** subscribes to `drawings:-1` when there is no session. Harmless. Destination:
   the backlog.

## Lessons for the plans
- A landing condition that reads two independent sources should say when the landing decision is made (after both
  first answers). The C5 row seeded the key beforehand, so it could not show the race.

## Probe declaration
I did not touch any production file. I created one scratch test file,
`apps/desktop/src/features/form/__tests__/zz_reviewer_probe.test.tsx`, ran it twice and deleted it. `git status` was
clean afterwards. There were no database or state side effects.

## Write perimeter
- `docs/implementation/plans/UCd_drawings_in_review.md`: the Tracker line and a Review log entry.
- `docs/implementation/narratives/UCd_drawings_in_review.md`: replaces the planner's draft.
- `docs/implementation/backlog_uc_illustrator/UCd_drawings_in_review.md`: new.
- This handoff.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
