---
plan: CR32_database_stays_fast
role: review
round: 2
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-09
actor: opus
---

# CR32 — The app's database stays fast as it grows · re-review r2 (after fix 1)

**Verdict: APPROVED_WITH_NOTES.** The one blocking finding of r1, CR32-R1-B1, is resolved exactly as its correction
said. The fix stayed inside its allowed files. All the checks are green, and the changed seam shows nothing new. The
notes still open are the four from r1 and one added here, all in the phase's backlog file.

**Review history.** r1 verified all 59 rows, DB1–DB5, the reader inventory, the query rewrites, H1–H8 and the guides.
That ground is settled and was not re-verified. The one finding was that `all_runs(conn, None)` was `ALLOWED` as the
export's Report while the illustrator asked it during work. This round checks only that fix.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Perimeter check
- **Gate.** The Tracker said `IMPLEMENTED` with the fix note. Fix checkpoint `0c2ab338` exists.
- `git show --stat 0c2ab338` lists:
  - `crates/research/src/store.rs`, `crates/research/src/illustrator/trigger.rs`, `crates/research/src/illustrator/actions.rs`:
    all on the finding's list.
  - `crates/testkit/tests/suite/cr32_indexes.rs`: allowed "only to list the new ensure index", and that is its only change
    (+1 line, `ENSURE_INDEXES`).
  - `docs/implementation/plans/CR32_database_stays_fast.md`: the Tracker line and the Review log entry, as the process allows.
- `git diff --stat 0c2ab338 HEAD` holds only the runner's fix handoff and this re-review prompt. The working tree was clean.
- `cr32_query_plans.rs` and the guides were not touched. They did not need to be: the guide 02 line "`store::all_runs` (the
  export)" is now true.
- **Nothing outside the perimeter.**

## Findings resolved

### CR32-R1-B1 → resolved as corrected
- **The new read.** `store::illustrate_runs_of_item(conn, item_id)` runs `SELECT {RUN_COLUMNS} FROM research_runs WHERE
  item_id=?1 AND trigger='illustrate' ORDER BY id`. `RunTrigger::Illustrate` is stored as `"illustrate"`
  (`domain.rs:258`). So it returns the same rows in the same order as the old `illustrate_runs(None)` (`all_runs` `ORDER
  BY id`, then a trigger filter) followed by `r.item_id == item_id`.
- **The three callers.** `queue_illustrate_with`'s busy check, `scan_session`'s item runs and `corrections_today` keep all
  their other filters unchanged: state, the job's photo, the kind. They run in the same transaction as before. Only the
  item filter moved into SQL.
- **The index.** `research_runs_item ON research_runs(item_id, id)` is in research's `TABLES` with `IF NOT EXISTS`, so
  an existing database gets it at open. C5(c) now lists it.
- **The check.** The tree's report reads `collected=541 explained=498 allowed=22 unexplained=21 findings=0`. r1 read
  540/497, so the new statement is counted as **explained**, not allowed, as the verification asked.
- **Remaining callers.** `grep` of `all_runs(` and `illustrate_runs(` in production code:
  - `all_runs(conn, None)`: one caller, `export.rs:147`. The export's `ALLOWED` Report reason now holds for every caller.
  - `illustrate_runs`: only `Some(session)` callers (`actions.rs:144`, and `open_runs` from `actions.rs:419` and `:636`).
  - `None` is asked only by tests (`id2_runs.rs:431`).
- **The rules still hold.** The tests that cover them ran green:
  - the daily correction limit: `id2_c26b_correction_limit_per_local_day`;
  - "not queued again" after a run that ended: the `id2_runs` R1-1 test;
  - the busy check: the `id2_runs` and `illustrator::` suites.

### Checks (one cargo command at a time, foreground, on `855c8424`)
| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite -- --nocapture cr32_query_plans:: cr32_indexes::` | 29 passed; report above |
| `cargo test -p psm-research` | lib 306, engine 466, doc 1: green |
| `cargo test -p psm-testkit --test suite -- illustrator::` | 103 passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | green |
| `cargo fmt --all -- --check` | green |
| `cd apps/desktop && npm run typecheck` | green |

The full suite was not run (flow.md §4A). The fix changed only the research crate's own store and the illustrator.
The implementer's full-suite stamp from implement r1 stands for the rest.

## Triage
No blocking item remains, so there was nothing to classify as MUST or DROP.

| Item | Class | Why |
|---|---|---|
| — | — | no blocking item after fix 1 |

## Remaining findings
None blocking. One note was added to `docs/implementation/backlog_corrections/CR32_database_stays_fast.md`:
- **The illustrator backlog item "the trigger reads every illustrate run app-wide on each scan" is now resolved.** It
  is in `backlog_illustrator/ID2_guide_runs_strip.md`, 2026-12-07 r2. The orchestrator can close it.

### Carry-forward dispositions (open notes)
| Note | Destination |
|---|---|
| r1 · `item_sessions` `ALLOWED` reason understates its callers | backlog (CR32 file); next change to conversations' reads |
| r1 · `calls(None)` purge kinded `Start` but hourly | backlog (CR32 file); next change to MC-A11 purge |
| r1 · `p33_split_grid` C4(d) flaky under full parallel `npm test` | backlog (CR32 file); watch at the next closing gate |
| r1 · lesson: an `ALLOWED` reason must hold for every caller of the function | orchestrator → plan template (DB1 (g) review item) |
| r2 · the illustrator backlog item is resolved by this fix | orchestrator → close it in `backlog_illustrator/ID2_guide_runs_strip.md` |

## Lessons for the plans
- None new. r1's lesson stands: check an `ALLOWED` entry against every caller of its function. This fix is that lesson
  applied.

## Mutation-probe declaration
- No probes ran (flow.md §4: no mutation regime). No production or test file was touched.
- Command outputs are in `/tmp/cr32rev2/`.
- No database or app state was involved: the suites use TempDirs.

## Write perimeter
- `docs/implementation/plans/CR32_database_stays_fast.md`: the Tracker line → APPROVED, and the Review log entry
  "re-review r2".
- `docs/implementation/backlog_corrections/CR32_database_stays_fast.md`: the "Re-review r2 notes" section (1 note).
- `docs/implementation/narratives/CR32_database_stays_fast.md` (new).
- This handoff.

No commits made. The runner commits these files and makes the approval commit.
