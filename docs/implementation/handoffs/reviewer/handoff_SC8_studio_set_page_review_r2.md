---
plan: SC8_studio_set_page
role: review
round: 2
verdict: APPROVED
state: DONE
date: 2026-12-21
actor: opus (pipeline-reviewer)
---
# SC8_studio_set_page — re-review r2 (after fix 1)

**Gate:** passed. The tracker read `IMPLEMENTED` with the fix 1 note. Checkpoint `107edc9f` is in `git log`.

**History.** Review r1 settled the whole phase. The perimeter of `be86fd56` + `ab4523e9`, all 16 rows, the core
settings merge, the assumptions and H1–H8 were verified there. It raised one blocking finding, SC8-R1-B1: the plate
folder was missing from the window's asset scope. This round covers only that delta.

## Perimeter check
- `git show --stat 107edc9f` lists three files:
  - `apps/desktop/src-tauri/src/lib.rs` (the scope list and the `cr15_c1a` expectation)
  - `docs/guide/02_architecture.md` (one row)
  - `docs/implementation/plans/SC8_studio_set_page.md` (the tracker line and the Review log)
- All three are allowed by the finding.
- `git diff 107edc9f HEAD --stat` shows only the fix handoff and this re-review prompt (runner commits).
- Verdict: no out-of-perimeter file.

## Findings resolved
- **SC8-R1-B1: resolved as the correction said.**
  - `asset_scope_dirs` now ends with `paths.plates()`, which is `root.join("plates")` (`crates/infra/src/paths.rs:72`).
  - `PlateFiles::analysis_path` puts `<plate>-analysis-<key>.png` beside the plate copy (`<root>/plates/<set>/…`,
    `media_store.rs:420`). That file is the `preview_path` `OutlineDialog` loads.
  - The setup allows every listed folder recursively (`allow_directory(dir, true)`, `lib.rs:4141`), so files inside
    set subfolders are readable.
  - `cr15_c1a` pins `/d/plates` in the exact list. `cr15_c1b` (one call site, only this list) is unchanged.
  - The guide row now names all six folders. That also fixes the stale row the finding pointed at.
- **Checks (each run once, in the foreground):**
  - `cargo test -p psm-desktop`: 203 passed, 0 failed, including `cr15_c1a` and `cr15_c1b`.
  - `cargo clippy --workspace --all-targets -- -D warnings`: exit 0.
  - `cargo fmt --all -- --check`: exit 0.
  - `npm run typecheck`: exit 0.
  - No UI or shared core file changed, so no vitest run and no full suite (flow §4A).
- **Changed seam, read adversarially.** Adding the folder widens read-only access for the window. That access also
  covers the plate RAW copies and masks in that folder. This matches the existing pattern for `previews/` and grants
  no writes, so it is not a finding. Nothing else changed.

## Triage
No blocking item remains, so there is nothing to triage. Verdict: `APPROVED`. No notes are new. r1's three backlog
notes stay as they are.

## Remaining findings
None.

## Write perimeter
- `docs/implementation/plans/SC8_studio_set_page.md` (the Tracker line → APPROVED, and the Review log entry)
- `docs/implementation/narratives/SC8_studio_set_page.md` (new)
- This handoff

No production or test file was touched. No probes (flow §4). Nothing committed.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
