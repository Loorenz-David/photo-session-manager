---
plan: CR30_window_reads_one_client
role: fix
round: 3
state: DONE
date: 2026-12-09
actor: claude-opus (pipeline-implementer, fix 2)
---

# CR30 — The window reads one client · fix r3 (fix 2)

**Gate.** The plan's Tracker line read `CHANGES_REQUESTED` (re-review r2), and the plan carries the orchestrator's
`FIX2_AUTHORISED` line (2026-12-09). Passed.

## Finding → what changed → files
**CR30-R2-B4 (MUST, test-only): `cr15_quick_readers` c2b raced since U3.**
- **What changed.** Both renders used to wait only for the `pinned-photo` container and then assert its image at once.
  Each now waits for the image itself, with the expected `src`:
  `await waitFor(() => expect(within(screen.getByTestId('pinned-photo')).getByRole('img')).toHaveAttribute('src', …))`.
  The first render expects `'asset:/q/51.jpg'` and the second `'asset:/a.jpg'`.
- **Meaning unchanged.** Without an adjusted preview the pinned photo shows the quick picture. With one, it shows the
  adjusted preview. The exact `src` is still asserted, so a wrong picture still fails, once `waitFor` times out.
- **Files.** `apps/desktop/src/components/photo/__tests__/cr15_quick_readers.test.tsx`.
- **Done-when met.**
  - The file passes alone (2/2).
  - c2b passed in 4 consecutive full `npm test` runs. The finding asked for 3.

## Divergences
None. The correction was applied as written.

## Files changed
- `apps/desktop/src/components/photo/__tests__/cr15_quick_readers.test.tsx`: the finding's file.
- `docs/implementation/plans/CR30_window_reads_one_client.md`: the Tracker line (`IMPLEMENTED`, fix 2) and the
  Review log entry "fix 2".
- This handoff.

No production file was touched. Run logs were written outside the repository:
`/tmp/cr30_fix3_full_{1..4}.log`. No database, app state or archgraph was involved.

## Checkpoint SHA
`31b58bf0`: `CHECKPOINT (not approved): CR30 fix 2 — cr15 c2b waits for the pinned photo's image (CR30-R2-B4)`.
It holds only the test file and the plan. This handoff is left for the runner to commit, as in fix 1.

## Stamp
Commands were run one after the other: npm from `apps/desktop`, cargo from the repository root.
- `npx vitest run src/components/photo/__tests__/cr15_quick_readers.test.tsx`: 2/2.
- Full `npm test`, four times in a row. **c2b was green in all four.**
  - Runs 1, 2 and 4: 264 files / 1916 tests green.
  - Run 3: only `p33_split_grid` C4(d) failed. This is the flake already known since 2026-11-05 (re-review r2, note
    3, in the backlog) and does not come from CR30. The file then passed alone (7/7), and run 4 was fully green.
- `npm run typecheck`: clean.
- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace` was not run. No Rust and no shared code changed (flow §4A, fix).

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
