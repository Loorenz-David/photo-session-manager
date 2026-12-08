---
plan: CR26_batch_and_compare
role: review
round: 2
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-08
actor: opus
---
# CR26 re-review r2: APPROVED_WITH_NOTES

Fix 1 resolves both r1 blocking findings exactly as corrected, inside the allowed files. The sessions and settings UI
suites are green, and so are typecheck, fmt and clippy. No new finding. The r1 notes N1–N3 stay open in the backlog
(carry-forward below). Tracker → APPROVED; narrative written.

## ⚠ OWNER DECISIONS REQUIRED (0)

None.

## Review history

r1 settled the whole milestone: the engine batches BA1–BA4, the sessions list BA5–BA7, CP v15 and all 29 rows. It
blocked on F1 (B4: `h2_c9f_a` red because of CR26, a race in the test's mock) and F2 (B1: Review & publish in screen
order, not selection order). This round checks only the fix delta.

## Perimeter check

- **Gate.** Tracker `IMPLEMENTED` with the fix note. Fix checkpoint `53ca60ca` is in `git log`. Tree clean at
  `54278d8a`, which is `53ca60ca` plus the runner's re-review prompt commit.
- `git show --stat 53ca60ca` changes 5 paths:
  - `apps/desktop/src/features/sessions/SessionsPage.tsx` (F2 allowed);
  - `apps/desktop/src/features/sessions/__tests__/cr26_batch_actions.test.tsx` (F2 allowed);
  - `apps/desktop/src/features/sessions/__tests__/h2_list_pages_and_pictures.test.tsx` (F1 allowed, only
    `h2_c9f_a` changed);
  - `docs/implementation/plans/CR26_batch_and_compare.md` (tracker line + Review log, the fix session's own rows);
  - `docs/implementation/handoffs/implementer/handoff_CR26_batch_and_compare_fix_r2.md`.

  Nothing outside the perimeter. The list equals the handoff's Files changed.
- **Checks (once each, one at a time):**

  | Command | Result |
  |---|---|
  | `cd apps/desktop && npx vitest run src/features/sessions src/features/settings` | 67/67 files, 391/391 (r1: 390/391) |
  | `npx vitest run …/h2_list_pages_and_pictures.test.tsx …/cr26_batch_actions.test.tsx` ×3 | 22/22 each run. Variation: r1 saw `h2_c9f_a` fail 3/3, so this repeat checks the race is gone |
  | `npm run typecheck` | green |
  | `cargo fmt --all -- --check` | green |
  | `cargo clippy --workspace --all-targets -- -D warnings` | green |

  No Rust file changed and no Rust test was named, so no cargo test ran. The implementer's full-suite stamp stands
  (flow.md §4A).

## Findings resolved

- **F1 (B4): resolved as corrected.**
  - The mock sets `clamped = true` on the page-3 answer (page 2 of 2, 30 sessions), and every later read answers 2
    pages / 30 sessions. So the mock now describes one consistent shrunken list.
  - The test waits for the third `sessionsPage` call (the MC-H2.1 re-read; calls `[1, 3, 2]`, as on the parent) before
    asserting that "Page 3" is absent.
  - The row's outcome is unchanged: Page 2 is `aria-current`, and no Page 3 button.
  - The row can still fail on a wrong outcome. If the clamped page were not taken as current, the `aria-current`
    wait fails. If a third read never happened, the wait fails too. That read is MC-H2.1 behaviour, so it is not
    implementation coupling.
  - No production change.
- **F2 (B1): resolved as corrected.**
  - `publishable` is now `[...selected].filter(id => rows.get(id) !== undefined && isPublishable(row))`. The bar count
    and `setBatchIds` both use it.
  - `selected` is a `Set`, so insertion order is tick order. `toggle` (add/delete) and the prune effect (filter over
    `[...previous]`) both keep that order, so the ids reach the confirmation in the order ticked (BA6, BP v15).
  - The prune keeps the selection to visible selectable rows, so `rows.get` never drops a still-selected id.
  - C5(a) now ticks Lamp (23), Sofa (21, in progress), Table (22) and asserts `sessionIds [23, 22]`. Screen order is
    `[22, 23]`, so the row now fails on the old behaviour.
  - The ⋯ actions still send `[...selected]`, unchanged from r1.
- **Divergences:** none declared and none found.

## Triage

No blocking item remains, so the triage table (flow.md §5) is empty: no MUST and no DROP.

## Remaining findings

None new. Seen in passing: nothing wrong.

**Carry-forward dispositions** (r1 notes, unchanged, in
`docs/implementation/backlog_corrections/CR26_batch_and_compare.md`):

| Note | What | Route → destination |
|---|---|---|
| N1 | `cr26_c1a` does not assert exactly one new run per session | verification → the next phase touching research batches (the fix did not touch the file) |
| N2 | `psm-illustrate` Vision ANE test stops `cargo test --workspace` on this Mac | environment → orchestrator |
| N3 | Check a "pre-existing" failure on the phase's parent commit before calling it pre-existing | process → orchestrator (implement prompt template) |

## Lessons for the plans

None new. r1's lesson stands: a row that promises an order needs an input whose order differs from screen order.

## Write perimeter of this session

- `docs/implementation/plans/CR26_batch_and_compare.md`: Tracker line → APPROVED, and the r2 Review log entry
  (appended).
- `docs/implementation/narratives/CR26_batch_and_compare.md`: new.
- This handoff.
- **Probes:** none. No file was edited for a probe, and no database or state was touched. The tests ran on the
  checked-out tree as is. Nothing was committed.
