---
plan: CR1_quick_fixes
role: fix
round: 2
state: DONE
date: 2026-11-28
actor: codex
---

# CR1 quick fixes — fix r2

Resolved both blocking production findings from review r1. The tracker is now `IMPLEMENTED` (fix 1).

## Finding → what changed → files

- **F1 (B1):** Updated the `find`, `read` and `write` stage labels to the exact §6 texts: “Visual search”, “Read pages” and “Write texts”. File: `apps/desktop/src/features/settings/SpendingSection.tsx`.
- **F2 (B2):** Replaced the permissive stylesheet regex with declaration parsing. C2(e) now requires a declaration whose property is exactly `width`, plus `flex: none`; a `min-width` declaration alone does not satisfy it. File: `apps/desktop/src/features/shell/__tests__/cr1_header_steady.test.tsx`.

## Divergences

None.

## Files changed

- `apps/desktop/src/features/settings/SpendingSection.tsx`
- `apps/desktop/src/features/shell/__tests__/cr1_header_steady.test.tsx`
- `docs/implementation/plans/CR1_quick_fixes.md` (tracker and Review log)
- This handoff.

## Checkpoint SHA

**Orchestrator (2026-11-28):** committed the two files as the fix checkpoint (the sandbox could not take the git lock); state set DONE.

No checkpoint SHA: commit was blocked. Exact attempted command:

`git add apps/desktop/src/features/settings/SpendingSection.tsx apps/desktop/src/features/shell/__tests__/cr1_header_steady.test.tsx && git commit -m "CHECKPOINT (not approved): CR1 quick fixes fix r2" -- apps/desktop/src/features/settings/SpendingSection.tsx apps/desktop/src/features/shell/__tests__/cr1_header_steady.test.tsx`

Exact error: `fatal: Unable to create '/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager/.git/worktrees/Photo-Session-Manager-corrections/index.lock': Operation not permitted`

Per the session wrapper, I did not retry or route around the blocked Git command.

## Stamp

- `cd apps/desktop && npx vitest run src/features/settings src/features/shell` — passed, 35 files / 192 tests.
- `cd apps/desktop && npm run typecheck` — passed.
- `cargo clippy --workspace --all-targets -- -D warnings` — passed.
- `cargo fmt --all -- --check` — passed.
- Workspace suite not rerun: no shared Rust code changed.
- Commit gate blocked by the exact Git error above; the tracker and handoff files are also pending the runner's commit.

## ⚠ OWNER DECISIONS REQUIRED (0)

None.
