---
plan: CR26_batch_and_compare
role: fix
round: 2
state: DONE
date: 2026-12-08
actor: codex
---
# CR26 fix 1

## ⚠ OWNER DECISIONS REQUIRED (0)

None.

## Finding → what changed → files

- **F1 (B4):** The clamped pagination test could receive a later mock response claiming there were three pages. The mock now reports two pages and 30 sessions for every response after the clamp, and the test waits for the third `sessionsPage` request before asserting Page 3 is gone. **File:** `apps/desktop/src/features/sessions/__tests__/h2_list_pages_and_pictures.test.tsx`.
- **F2 (B1):** Review & publish now filters selected IDs in selection order against the current rows and their publishable status. C5(a) ticks Lamp before Sofa and Table and asserts IDs `[23, 22]`, which distinguishes selection order from screen order. **Files:** `apps/desktop/src/features/sessions/SessionsPage.tsx`, `apps/desktop/src/features/sessions/__tests__/cr26_batch_actions.test.tsx`.

## Divergences

None. Both corrections were implemented as written.

## Files changed

- `apps/desktop/src/features/sessions/SessionsPage.tsx`
- `apps/desktop/src/features/sessions/__tests__/cr26_batch_actions.test.tsx`
- `apps/desktop/src/features/sessions/__tests__/h2_list_pages_and_pictures.test.tsx`
- `docs/implementation/plans/CR26_batch_and_compare.md` (tracker and Review log)
- This handoff.

## Checkpoint SHA

This handoff is included in the checkpoint commit; its SHA is shown in the final session handoff.

## Stamp

| Command | Result |
|---|---|
| `npx vitest run src/features/sessions/__tests__/h2_list_pages_and_pictures.test.tsx src/features/sessions/__tests__/cr26_batch_actions.test.tsx` | 2 files, 22 tests passed |
| `npx vitest run src/features/sessions` | 18 files, 95 tests passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | passed |
| `cargo fmt --all -- --check` | passed |
| `npm run typecheck` | passed |

The change is UI-only, so the shared-code full-suite condition does not apply. No Rust module changed.
