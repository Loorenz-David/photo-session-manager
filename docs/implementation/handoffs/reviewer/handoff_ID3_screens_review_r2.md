---
plan: ID3_screens
role: review
round: 2
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-07
actor: opus (pipeline-reviewer)
---
# Re-review — ID3_screens, round 2 (after fix 1)

**Gate.** Tracker showed `IMPLEMENTED` with the fix-1 note; fix checkpoint `f2ec096f`
(`CHECKPOINT (not approved): ID3 fix 1 — needs-points words name the spot (R1-1)`) exists. Gate passed.

**History.** Round 1 verified U1–U5 (C1–C28), the review-mode reads and H1–H8, and raised one blocking finding,
R1-1 (B1, production: needs-points words named the dimension, not the spot). Those settled areas were not
re-verified. This round is scoped to the fix delta.

**Verdict: APPROVED_WITH_NOTES.** R1-1 is resolved as its correction said. The perimeter is exact, and no blocking
item remains. The six round-1 notes stay open in `docs/implementation/backlog_illustrator/ID3_screens.md`.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Perimeter check
`git show --stat f2ec096f` lists 4 paths:
| Path | Allowed by |
|---|---|
| `apps/desktop/src/features/workspace/DimensionCard.tsx` | R1-1 files |
| `apps/desktop/src/features/workspace/__tests__/id3_strip.test.tsx` | R1-1 files |
| `docs/implementation/plans/ID3_screens.md` (Tracker line + one Review log entry only, diff read) | session closing |
| `docs/implementation/handoffs/implementer/handoff_ID3_screens_fix_r2.md` | session closing |

The fix touched nothing else. `id3_place_send_keep.test.tsx` was correctly left alone because its fixtures already
use line names. The only commit after the fix is the runner's prompt commit `2342efdb`. The tree was clean at review
start.

## Findings resolved
**R1-1 — resolved.**
- `wordsOf` now returns `card.reason ?? 'Show where the line goes'` for `needs_points`, and `card.unplaced` is no
  longer read for the words. `wordsOf` has two callers, `DimensionCard` and `DimensionStage`, so the card and the
  large view are both corrected.
- **Engine side, verified by reading.** The only place that produces `IllustrationState::NeedsPoints` is
  `crates/research/src/illustrator/place.rs::view_outcome`. It always sets a reason: `show_where(first_missing_spot)`
  or `"Place the points of a line"`, plus `"; unknown unit"` when DI1.5 applies. So the frontend fallback is a guard
  and never runs today. Fix assumption 1, which shows the no-spot reason as it comes, is the engine's own ID2 wording
  and is sound.
- **Tests can fail on the wrong outcome.** C17(c) and the needs-points half of C20(c) now carry the DTO's shape:
  `unplaced: ['Seat height']` holds the line names and `reason: 'Show where "Seat top" is'` holds the spot. Each
  asserts the spot text. The pre-fix code would render `Show where "Seat height" is` and fail both. The implementer
  recorded that red before the edit, and the code confirms it. The leftover `id3_c22b` fixture with
  `unplaced: ['Seat top']` asserts pills only and is harmless.

## Runs (once each, in sequence; tree `2342efdb`, clean)
| Command | Result |
|---|---|
| `cd apps/desktop && npx vitest run src/features/workspace/__tests__/id3_strip.test.tsx src/features/workspace/__tests__/id3_place_send_keep.test.tsx` | 2 files, 40 tests passed |
| `npm run typecheck` | clean |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
No Rust file changed, so no Rust test was run. Implement r1's full-suite stamp still covers everything outside the two
touched frontend files.

## Triage
No blocking item remains, so there is nothing to classify as MUST or DROP.

| Item | Class | Reason |
|---|---|---|
| — | — | — |

## Remaining findings
None blocking and no new notes. The passing-glance read of the changed seam found nothing wrong. The six r1 notes
are unchanged in `docs/implementation/backlog_illustrator/ID3_screens.md`.

**Carry-forward dispositions**
| Note | Destination |
|---|---|
| r1 strip actions fail silently | backlog (illustrator track), next strip touch |
| r1 Place points only lists unplaced lines | backlog |
| r1 line editor schematic, no drag | backlog, next line-editor touch |
| r1 needs-check band outline | backlog, needs a DTO field first |
| r1 missing example copy → broken thumbnail | backlog |
| r1 large view not modal | backlog |

## Lessons for the plans
None new. Round 1's lesson stands: a carried item that depends on which DTO field holds a value should name the field.

## Write perimeter and probe declaration
No production file was edited, not even temporarily, and no probe was run. No database or tool-recorded state was
touched. This session wrote:
- `docs/implementation/plans/ID3_screens.md`: the Tracker line and one Review log entry
- `docs/implementation/narratives/ID3_screens.md`: new
- `docs/implementation/handoffs/reviewer/handoff_ID3_screens_review_r2.md`: this file

Nothing was committed.
