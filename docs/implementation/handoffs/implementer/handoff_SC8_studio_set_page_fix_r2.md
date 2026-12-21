---
plan: SC8_studio_set_page
role: fix
round: 2
state: DONE
date: 2026-12-21
actor: claude opus 5.5 (pipeline-implementer, fix)
---
# SC8_studio_set_page — fix r2 (fix 1)

**Gate:** passed. The tracker line read `CHANGES_REQUESTED` (review r1, one blocking finding).

## Finding → what changed → files
- **SC8-R1-B1 (B1, route: production).** The outline editor could not load the wide plate's picture.
  - **What changed.** `asset_scope_dirs` now ends with `paths.plates()` (`<data>/plates`). The window's asset
    protocol may now read `<data>/plates/<set>/<plate>-analysis-<key>.png`, which is the `preview_path` that
    `OutlineDialog` loads through `convertFileSrc`. The doc comment of `asset_scope_dirs` now names every folder.
  - **Test.** `cr15_c1a_asset_scope_has_previews_templates_and_quick` expects `/d/plates` last in the exact list.
    `cr15_c1b` (the setup allows only this list) is unchanged and green.
  - **Guide.** The `apps/desktop/src-tauri` row in `docs/guide/02_architecture.md` now names all six scoped folders.
    Before, it named only `previews/` and `templates/`.
  - **Files:** `apps/desktop/src-tauri/src/lib.rs`, `docs/guide/02_architecture.md`.

## Divergences
None. The correction was applied as written. `tauri.conf.json` still has `assetProtocol.scope: []`, because the
scope is built only from the runtime list. That needed no change.

## Files changed (write perimeter)
- `apps/desktop/src-tauri/src/lib.rs` (production list plus the `cr15_c1a` expectation)
- `docs/guide/02_architecture.md` (one guide row)
- `docs/implementation/plans/SC8_studio_set_page.md` (the Tracker line and a Review log entry only)
- `docs/implementation/handoffs/implementer/handoff_SC8_studio_set_page_fix_r2.md` (this file, not in the checkpoint;
  the runner commits handoffs)

Mutation-probe files: none (flow §4).

## Checkpoint SHA
`107edc9f` — CHECKPOINT (not approved): SC8_studio_set_page fix 1 — plates folder in the window's asset scope (SC8-R1-B1)

## Stamp
Each command was run once, one after the other, in the foreground:
- `cargo test -p psm-desktop -- cr15_`: 2 passed.
- `cargo test -p psm-desktop`: 203 passed, 0 failed.
- `cargo clippy --workspace --all-targets -- -D warnings`: exit 0.
- `cargo fmt --all -- --check`: exit 0.
- `npm run typecheck` (in `apps/desktop`): exit 0.
- The full suite was not run, because no shared code changed (flow §4A). No UI file changed, so no vitest run.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
