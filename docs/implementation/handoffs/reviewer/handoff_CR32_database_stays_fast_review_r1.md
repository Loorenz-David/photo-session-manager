---
plan: CR32_database_stays_fast
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-09
actor: opus
---

# CR32 — The app's database stays fast as it grows · review r1

**Verdict: CHANGES_REQUESTED.** There is one B1 finding, in the plan check's `ALLOWED` list. The illustrator reads every
research run during work, and that read passes the check under the export's `Report` entry. All 59 rows otherwise hold
at their boundaries, and the checks are green. Four notes went to the backlog.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Verified correct
- **Gate.** The Tracker said IMPLEMENTED. These commits exist: `c6eda978` (U1), `9f70e8e1` (U2), `03fd2899` (U3) and the
  close commit `7f121771`.
- **Perimeter.** `git diff --stat c6eda978^ 03fd2899` lists exactly the handoff's 29 declared paths: Rust in core,
  infra, integrations and research; the four new suite files, `main.rs`, `Cargo.toml` and `Cargo.lock`; guides 01–05.
  The close commit holds only the handoff and the plan.
- **Checks (the plan's Review mode), run once on clean `16f013f2`:**
  - `cargo test -p psm-testkit --test suite -- --nocapture cr32_query_plans:: cr32_indexes:: cr32_clearing::
    cr32_housekeeping::`: 59 passed, 0 failed. The report reads `collected=540 explained=497 allowed=22 unexplained=21
    findings=0`. C2(c)'s plan on the bundled SQLite holds `SEARCH m USING AUTOMATIC COVERING INDEX (r=?)`.
  - `cargo test -p psm-infra --lib`: 20 passed.
  - The implementer's full-suite stamp stands.
- **DB1:**
  - `023_query_indexes.sql` holds only `CREATE INDEX IF NOT EXISTS` lines (25 of them), and 001–022 are untouched.
  - `ensure_view_indexes` is deleted together with its call. Its two indexes are in 023, and C5(b) shows that an older
    database which already has them opens.
  - The ensure-step and research `TABLES` indexes sit beside their tables.
  - `job_due` is DB1 (c)'s two statements plus the "`k` in `excluded` → `None` without a query" short-cut, and it runs
    inside `scope_slow("job_claim", JOB_CLAIM_SLOW_MS)`.
- **The check (`cr32_query_plans.rs`):**
  - The collector uses `syn` over the five roots. It reads literals inside macro tokens, skips `#[cfg(test)]` items
    and impl/trait items, resolves same-file `&str` consts and `{{`/`}}`, and splits statements at `;` outside quotes.
  - The judge flags `SCAN` of a `GROWING` table after resolving aliases, and anything `AUTOMATIC`.
  - Each list is live in both directions: every entry matches exactly one collected statement and is still a finding.
  - C1–C3 observe their outcomes, and the C2 probes plant real statements beside the tree.
- **DB2:**
  - `CLEAR_JOBS` is DB2 (a)–(c) exactly. K2 compares `CAST(id AS TEXT)` with `set_publish_export`'s `to_string()`
    value. K3's `done` and `cancelled` are the store's step names.
  - The walk follows DB2 (d): 500 rows examined per transaction, the connection released between batches,
    `keep_going` asked before each batch, and `capture_events` walked after `jobs`.
  - `arrival_insert` follows DB2 (f).
  - The reader inventory, re-derived with `grep` over `.job(` and `FROM jobs` in the app crates, matches the implement r1
    list. Every remaining reader reads a `queued` or `running` row, or a row K1–K4 keep.
- **DB3.** `new_render_job` reuses only the newest `done` or `failed` `render_preview` row, in one transaction. C10(b),
  C10(c) and C10(d) observe the held and waiting rows unchanged, and no rows added over five failed rounds.
- **DB4–DB5:**
  - At open, `synchronous=NORMAL` comes after WAL. `analysis_limit=1000` and `optimize=0x10002` come after the ensure
    steps, guarded by version 3.46 (3.53.2 is bundled).
  - `housekeeping::start` and `pass` follow DB4 (b)–(c). The thread is started only with `run_startup`, after
    `kept::start`, and joined in `shutdown`, which sets `stop` first.
  - `scope_slow` lowers only the work threshold and restores it on drop. The wait threshold stays `STORE_SLOW_MS`.
- **Query rewrites have the same answers (read each against its caller):**
  - `session_folder_candidates`: an exact `folder_key` match. `LIMIT 2` is enough for `attribute`'s "exactly one".
  - `next_sku`: the `items_by_sku_range` bounds are `prefix-` and `prefix.`, and `sku` is BINARY.
  - The shop search: exact SKU, the same as `item.sku == sku`.
  - `items_colliding`: the stored `folder_key_ci` already covers the `folder_key(sku)` branch.
  - `session_for_sku`: `sku` is UNIQUE.
  - `outbox()`: reads all three `OutboxState`s.
  - `ledger_costs_since(now − 2 d)`: any local day starts less than two days back.
  - `calls_started_by`'s new order: it only feeds a set.
  - The `Option` splits answer the same with and without the filter.
  - `session_delete`'s five DELETEs run in the same transaction.
- **Criterion rows.** Each test observes its row's outcome at the row's boundary and would fail on a wrong outcome.
  Examples:
  - C8(a): a single long hold gives 2 locks, fewer than 3.
  - C8(b): ignoring `keep_going` leaves 0 rows.
  - C9(a): an arrival that ignores the photo's hash queues a job.
  - C11(a): a manual clock keeps the 2-min fallback out of play.
  - C13(c): a 20 ms holder and a 0 ms work.
- **H1–H8.** All hold. Only rows are deleted, never files. No platform writes. No platform-specific concept enters core
  ports. Housekeeping lives in integrations, not Tauri.
- **Guides.** 01, 02, 03, 04 and 05 carry the plan's lines.
- **Assumptions.** None contradicts the book. Assumptions 1–4, 6 and 7 restate DB2, DB4 and DB5. Assumption 5's 2-min
  fallback is DB4 (b)'s. Assumption 8 is C2(c)'s probe shape.

## Findings

### CR32-R1-B1 — the illustrator's during-work read of every research run is `ALLOWED` as the export's report · B1 · route: production
- **What is wrong.** `crates/research/src/store.rs` `all_runs(conn, None)` holds `SELECT {RUN_COLUMNS} FROM
  research_runs ORDER BY id`. `cr32_query_plans.rs` lists it as `ALLOWED`, kind `Report`, reason "The research export
  the owner starts writes every run". The same statement is also asked during work, through `illustrate_runs(conn,
  None)`:
  - `illustrator/trigger.rs` `queue_illustrate_with` (the busy check): on every drawing queued.
  - `trigger.rs` `scan_session`'s candidates: on every scan of a session noted after an arrival or a change, and on
    every session with an item during the first turn after start.
  - `illustrator/actions.rs` `corrections_today`: on each correction.

  Each call reads every research, writer, look and drawing run of every session, with its snapshot columns, under the
  one store connection. The caller then keeps only one item's runs. The check reports `findings=0` only because the
  export's entry matches the statement text.
- **Authority.**
  - `master_plan_corrections.md` §5 DB1 (g): "Nothing the app asks during work (an arrival, a render, a job claim, a
    screen's view, an action, a phone route) is allowed: it gets an index, or a rewrite".
  - Invariant DB1.
  - Book 11 "The app's database stays fast as it grows", rule 1.
  - This plan's Review mode: "every `ALLOWED` entry's kind and reason (DB1 (g): none for a question asked during work)".
- **Correction.** Give the item-scoped callers their own statement, for example `illustrate_runs_of_item(conn,
  item_id)` with `… FROM research_runs WHERE item_id=?1 AND trigger='illustrate' ORDER BY id`. Back it with an index in
  research's `TABLES`, for example `research_runs_item(item_id, id)`, so the check explains it. The export's `ALLOWED`
  entry stays, and its reason is then true.
- **Files the fix may touch.**
  - `crates/research/src/store.rs`
  - `crates/research/src/illustrator/trigger.rs`
  - `crates/research/src/illustrator/actions.rs`
  - `crates/testkit/tests/suite/cr32_query_plans.rs` (only if a list entry or a C3 row needs it)
  - `crates/testkit/tests/suite/cr32_indexes.rs` (only to list the new ensure index)
  - `docs/guide/03_rules_and_principles.md` or `04_change_impact.md`, only if their wording changes
- **Verification for the re-review.** The suite check stays at `findings=0`, with the new statement counted as
  explained, not allowed. `cargo test -p psm-research --lib` and `cr32_query_plans::` stay green. The illustrator suites
  that already cover the busy check, the trigger's "never queued again" rule and the daily correction limit stay green:
  the item filter is unchanged, it only moves into SQL.

## Notes written to backlog
`docs/implementation/backlog_corrections/CR32_database_stays_fast.md` (the plan's notes file):
1. `item_sessions` is `ALLOWED` as the Pricing panel's list, but it also feeds the conversation counts and the session
   badges. It is cheap at a year's size, but its reason understates the use.
2. `calls(None)` in the MC-A11 purge is kinded `Start`, but it runs at most hourly. `research_calls` is bounded by
   `record_days`, so the table does not grow with the year.
3. `p33_split_grid` C4(d) failed once under the full parallel `npm test` (frontend, untouched by CR32).
4. A lesson for plans: an `ALLOWED` reason must hold for every caller of the function that holds the statement.

## Lessons for the plans
- An `ALLOWED` entry is keyed by statement text, but a statement belongs to a function, and a function can have both
  report callers and during-work callers. DB1 (g)'s review item should say "for every caller of its function", and the
  implementer's audit should `grep` the function rather than reason from the statement.

## Mutation-probe declaration
No probes ran: flow.md has no mutation regime. No production or test file was touched. Two commands were run, both
read-only on the tree, with outputs in `/tmp/cr32rev/`. No database or app state was involved: the suite uses
TempDirs.

## Write perimeter
- `docs/implementation/plans/CR32_database_stays_fast.md` (Tracker line, Review log entry)
- `docs/implementation/backlog_corrections/CR32_database_stays_fast.md` (new)
- this handoff

No commits made (the runner commits these).
