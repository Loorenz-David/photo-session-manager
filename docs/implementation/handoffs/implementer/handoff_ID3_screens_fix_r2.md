---
plan: ID3_screens
role: fix
round: 2
state: DONE
date: 2026-12-07
actor: claude (fable, pipeline-implementer)
---
# Handoff — ID3_screens, fix 1 (round 2)

Gate: intention RATIFIED; ID3 Tracker was `CHANGES_REQUESTED` (review r1, one blocking finding, R1-1, route
production). Working tree clean at start, HEAD `c5a42336`. Gate passed.

One finding, resolved as written. Nothing else changed.

## ⚠ OWNER DECISIONS REQUIRED (0)

None.

## Finding → what changed → files

| Finding | What changed | Files |
|---|---|---|
| **R1-1** (B1, production) — the needs-points words named the dimension, not the spot | `wordsOf` returns `card.reason` for `needs_points` (the engine's `Show where "<spot>" is`), and the generic "Show where the line goes" when `reason` is null. `card.unplaced` is no longer read for the words. The card and the large view both call `wordsOf`, so both are corrected by the one line. | `apps/desktop/src/features/workspace/DimensionCard.tsx` |
| R1-1, tests | `id3_c17c_needs_points_card` and the `needs_points` half of `id3_c20c_large_view_buttons_and_the_one_primary` carry the DTO's real shape (`unplaced: ['Seat height']`, `reason: 'Show where "Seat top" is'`) and assert `Show where "Seat top" is`. No test added, none removed. | `apps/desktop/src/features/workspace/__tests__/id3_strip.test.tsx` |

**Red, then green.** With the two fixtures changed and the production line untouched,
`npx vitest run src/features/workspace/__tests__/id3_strip.test.tsx` gave 2 failed / 20 passed: both rows rendered
`Show where "Seat height" is` (C17(c) on the card, C20(c) at line 213 in the large view). After the production edit:
22 passed.

## Assumptions

1. **A reason without a spot name is shown as it comes.** When the engine finds no spot to name it sets the reason to
   "Place the points of a line" (`place.rs`, the `map_or_else` beside `show_where`); the card shows that text. The
   correction says "show `card.reason`", and the frontend adds no wording of its own.
2. **The fallback text is unchanged**: "Show where the line goes", only when `reason` is null (the engine always sets
   a reason for `needs_points`, so this is a guard, not a path the engine takes today).

## Divergences

None. The correction clause was implemented as written.

Two things left alone on purpose, so the re-review does not have to ask:
- `id3_c22b_each_pill_carries_its_state_as_text` still has a fixture with `unplaced: ['Seat top']` (a spot name in
  the line-name field). The test asserts pills only and does not depend on the words; the finding names the two row
  tests, so this fixture was not touched.
- `id3_place_send_keep.test.tsx` was not touched: its `needs_points` cards already use line names
  (`unplaced: ['Seat height']`) and assert nothing about the words.

## Files changed

This session's whole write perimeter (cycle-scoped):

| Path | Kind |
|---|---|
| `apps/desktop/src/features/workspace/DimensionCard.tsx` | production, one `case` in `wordsOf` (+ a comment line) |
| `apps/desktop/src/features/workspace/__tests__/id3_strip.test.tsx` | test, two fixtures (+ a comment line) |
| `docs/implementation/plans/ID3_screens.md` | the Tracker line and one Review log entry |
| `docs/implementation/handoffs/implementer/handoff_ID3_screens_fix_r2.md` | this handoff (new) |

No Rust file, no generated binding, no guide file, no database or tool-recorded state. No probe edits: nothing was
applied and reverted. `/tmp/id3_fix_clippy.log` (outside the repo) holds the clippy output.

## Checkpoint SHA

One commit on top of `c5a42336`, subject
`CHECKPOINT (not approved): ID3 fix 1 — needs-points words name the spot (R1-1)`, containing exactly the four paths
above. A commit cannot carry its own SHA; it is in the session's final message and is `git log -1` on
`feature/illustrator` when this session ends.

## Stamp

Tree: `c5a42336` plus this session's four paths. Run on the host, one command after the other.

| Command | Result |
|---|---|
| `cd apps/desktop && npx vitest run src/features/workspace/__tests__/id3_strip.test.tsx` (before the production edit) | 2 failed (`id3_c17c`, `id3_c20c`), 20 passed |
| same, after the production edit | 22 passed |
| `cd apps/desktop && npx vitest run src/features/workspace` | 20 files, 154 tests passed |
| `npm run typecheck` | clean (no diagnostics) |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |

Not run, with the reason: `cargo test --workspace` and the full `npm test`. The fix changed one frontend component
of the workspace feature and its test; no Rust file and no shared code (store, migrations, services) changed, so
implement r1's full-suite stamp (workspace 2955 passed, `npm test` 1333 passed) stands for everything outside
`src/features/workspace`. `DimensionCard`'s `wordsOf` is imported only by `DimensionStage.tsx`, in the same feature.
