---
plan: CR32_database_stays_fast
role: fix
round: 2
state: DONE
date: 2026-12-09
actor: claude opus
---

# CR32 — The app's database stays fast as it grows · fix r2 (fix 1)

**Gate.** The plan's Tracker line said `CHANGES_REQUESTED` (review r1), so the gate passed. The one blocking finding
is CR32-R1-B1, routed `production`.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Finding → what changed → files

**CR32-R1-B1.** The illustrator read every research run during work, and the export's `ALLOWED` Report entry let that
read through.
- **What changed.** I applied the correction clause as written.
  - New `psm_research::store::illustrate_runs_of_item(conn, item_id)` runs
    `SELECT {RUN_COLUMNS} FROM research_runs WHERE item_id=?1 AND trigger='illustrate' ORDER BY id`.
  - The new index `research_runs_item ON research_runs(item_id, id)` in research's `TABLES` backs it.
- **The three during-work callers now use it:**
  - `trigger.rs` `queue_illustrate_with`: the busy check.
  - `trigger.rs` `scan_session`: the item's runs, in any state.
  - `actions.rs` `corrections_today`: the daily correction limit.
- **What each caller still does.** The `r.item_id == item_id` filter moved from Rust into SQL. The other filters are
  unchanged: state, the job's photo, the kind and "not cancelled".
- **What stays.**
  - `illustrate_runs` stays for its `Some(session)` callers (`open_runs`, the view at `actions.rs:144`). Only tests
    still ask it with `None`.
  - The export's `ALLOWED` entry (`FROM research_runs ORDER BY id`, Report) is unchanged. Its reason is now true:
    `all_runs(conn, None)` has one production caller, `export.rs:147`.
- **Test.** `cr32_indexes.rs` `ENSURE_INDEXES` lists `research_runs_item`, so C5(c) checks that the index is made.
- **Files.**
  - `crates/research/src/store.rs`
  - `crates/research/src/illustrator/trigger.rs`
  - `crates/research/src/illustrator/actions.rs`
  - `crates/testkit/tests/suite/cr32_indexes.rs`

## Divergences
None. `cr32_query_plans.rs` needed no change: the new statement is explained by the index, and no list entry or C3 row
changed. The guides needed no change: none of them names the changed functions or indexes.

## Files changed
- `crates/research/src/store.rs`: the `research_runs_item` index and `illustrate_runs_of_item`.
- `crates/research/src/illustrator/trigger.rs`: two callers, plus formatting by `cargo fmt`.
- `crates/research/src/illustrator/actions.rs`: one caller.
- `crates/testkit/tests/suite/cr32_indexes.rs`: one list entry.
- `docs/implementation/plans/CR32_database_stays_fast.md`: the Tracker line and the Review log entry.
- This handoff, which is not in the checkpoint because the runner commits handoffs.

No mutation probes were run, and no database other than test TempDirs was touched.

## Checkpoint SHA
`0c2ab338`: `CHECKPOINT (not approved): CR32 fix 1 — illustrator reads one item's runs (illustrate_runs_of_item,
research_runs_item)`. It holds the five paths above.

## Stamp
Commands were run one at a time, in the foreground, in this order:
- `cargo test -p psm-testkit --test suite -- --nocapture cr32_query_plans:: cr32_indexes::`: 29 passed. The tree's
  report reads `collected=541 explained=498 allowed=22 unexplained=21 findings=0`. Review r1 read 540/497: the new
  statement is counted as explained, not allowed.
- `cargo test -p psm-research`: the lib (306), the engine tests (466) and the doc test (1) all passed. The engine tests
  include the illustrator run tests `id2_runs`, `id2_after` and `id2_calls`.
- `cargo test -p psm-testkit --test suite -- illustrator:: research::`: 249 passed. These cover the busy check, the
  trigger's "never queued again" rule and the daily correction limit.
- `cargo clippy --workspace --all-targets -- -D warnings`: green.
- `cargo fmt --all -- --check`: green.
- `cd apps/desktop && npm run typecheck`: green.

I did not run the full suite. The fix changed no shared app code (store, migrations, services): it changed only the
research crate's own store and the illustrator.
