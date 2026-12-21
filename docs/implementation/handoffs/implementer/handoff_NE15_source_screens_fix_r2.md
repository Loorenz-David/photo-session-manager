---
plan: NE15_source_screens
role: fix
round: 2
state: DONE
date: 2026-12-21
actor: opus (pipeline-implementer)
---
# NE15 source screens: fix r2 (fix 1)

**Gate.** Plan Tracker line read `CHANGES_REQUESTED` (review r1). Passed.

## Finding → what changed → files
| Finding | What changed | Files |
|---|---|---|
| **F1** (B4, production): `useRenderErrors` left `onExportProgress(...)` rejection unhandled where no Tauri event bridge exists, so the workspace tests reported 185 unhandled errors and `npm test` exited 1 | The subscription chain now ends with `.catch(() => undefined)` (with a one-line comment): with no event bridge there is nothing to listen to, so no export reason is learned and the tile falls back to the publish error alone. No test file mocked; `services/export.ts` not touched. | `apps/desktop/src/features/workspace/PhotoTile.tsx` |

## Divergences
None. The correction was applied as written.

## Files changed
- `apps/desktop/src/features/workspace/PhotoTile.tsx` (production, F1)
- `docs/implementation/plans/NE15_source_screens.md` (Tracker line → `IMPLEMENTED`, Review log entry "Fix r2")
- `docs/implementation/handoffs/implementer/handoff_NE15_source_screens_fix_r2.md` (this handoff; committed by the runner)

No probe files; no tool-recorded state.

## Checkpoint SHA
`452eb85a`: `CHECKPOINT (not approved): NE15 fix 1 — useRenderErrors handles a missing event bridge (review r1 F1)`

## Stamp
Run one after another in `apps/desktop`, after the last edit:
| Command | Result |
|---|---|
| `npx vitest run src/features/settings src/features/workspace` | 123 files, 773 tests passed, no unhandled errors, exit 0 |
| `npm test` (full, once, as the finding asks) | 364 files, 2 514 tests passed, exit 0 |
| `npm run typecheck` | exit 0 |

No Rust file changed, so no cargo, clippy or fmt run. The frontend has no lint script.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
