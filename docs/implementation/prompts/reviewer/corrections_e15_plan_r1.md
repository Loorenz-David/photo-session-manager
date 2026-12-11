---
plan: corrections_e15
role: plan
round: 1
date: 2026-12-09
---
# Plan CR32: the app's database stays fast as it grows (changelog E15)

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager` (branch `feature/corrections-e13`,
clean; CR26–CR31 are APPROVED). Read code, never edit it; touch only the files named under Write. The build runs
unattended after you.

## Authority
Book `docs/intention/book/11_architecture_and_packaging.md` §"The app's database stays fast as it grows" (rules 1–5)
and `16_changelog.md` E15. The guide's persistence rules (`docs/guide/03_rules_and_principles.md` §Persistence rules:
migrations are never rewritten, add the next numbered file) and §"Fast data, one understanding" (never hold the store
across a slow step, `store.held_across`, `store.slow`).

## What the orchestrator measured (verify, do not trust)
- Store: `crates/infra/src/sqlite/store.rs` (`SqliteStore { conn: Mutex<Connection> }`, `open_with_default_shape`:
  WAL, migrations 001…022, then `ensure::*` incl. `ensure_view_indexes`), `ensure.rs`, `guide.rs`, `conversations.rs`,
  `labels.rs`, `saved_pages.rs`, `session_delete.rs`, `timing.rs`; research tables in `crates/research/src/store.rs`
  (and `schema.rs`, `runs.rs`, `spending.rs`, `writer/`, `illustrator/`).
- Explain-query-plan over ~400 SQL strings found in `crates/{infra,integrations,research,core}/src` against a copy of
  the dev database (script: `/private/tmp/claude-501/s/313115384358/scratchpad/eqp.py`, may be gone; rewrite it as the
  suite check): ~100 full scans. On a copy at a year's size (3,000 sessions, 60,000 photos, 400,000 jobs):
  - **Job claim** `job_due` (store.rs ~3479: `WHERE status='queued' AND next_attempt_at<=?1 … ORDER BY
    next_attempt_at,id LIMIT 1`): full scan + temp sort, 8 ms at 400k rows; polled by three workers every 50 ms
    (`crates/integrations/src/lib.rs` ~1095–1130: background, publish, render loops) under the store mutex. With an
    index `jobs(status, next_attempt_at)`: ~0 ms.
  - Other unindexed frequent paths: `photos WHERE raw_path=?` (~15 sites: arrival, render, hash, preview paths;
    2 ms at 60k), `jobs WHERE kind=? AND target=?` (mirror_tag dedupe ~1219, `hash` exists ~3697, publish_step
    ~2323/~4014, render_export waiting ~2764), `count_jobs` (~3517, used by `camera/direct/take_back.rs`),
    `requeue_failed_jobs`, `sessions WHERE item_id=?` (only the partial unique index `WHERE item_id IS NULL` exists),
    `publish_items WHERE session_id=?`, `photo_links WHERE item_id=?`, `notifications WHERE session_id=?`,
    `research_runs WHERE session_id=?` (only partial indexes), `illustrations WHERE view_id=?`/`webp_sha`,
    `illustration_drawings` by sha, `session_changes WHERE raw_path=?`, `camera_deliveries` subqueries via `photos.raw_path`.
  - Jobs are never cleared (only `session_delete.rs` deletes them). Dev DB: 5,877 jobs for 99 photos; 5,174 failed
    `render_preview`, one file 1,131 rows: `new_render_job` (~3341) INSERTs a new `'running'` row on every attempt.
  - Readers of old job rows that clearing must respect: `hash` exists check at photo insert (~3697: skips enqueuing a
    hash if any hash job ever existed for the file); `render_export` payload read by id (~4112, `export_run_id`, the
    `publish_export:{item}` setting ~4101); `set_export_waiting`; `requeue_failed_jobs` (retry failed renders);
    `take_back.rs` counts. Inventory every reader yourself (`grep -rn "jobs" crates`).
  - `capture_events` (hook log, 1,549 rows in dev) and `session_changes` (cleared at publish ~4183): check whether
    they grow without bound and whether anything reads them by a non-indexed column; include them under rule 2 only if
    a reader needs it or they grow per photo, else record why not.

## What the plan must settle (delegated choices, record them)
- **One milestone `CR32_database_stays_fast`**, `depends_on: [CR31_phone_reads_one_client]`, difficulty medium (high
  if the clearing's references make it so), units ≤ 8 criteria each, in order:
  - **U1 indexes + the plan check (rule 1):** migration `023_…sql` (new file; earlier ones are never edited) with the
    indexes the inventory needs (each named after its query sites; partial indexes where a status filter makes them
    small, e.g. jobs waiting/running). Prefer moving `ensure_view_indexes`' two indexes into it only if harmless (they
    use IF NOT EXISTS). Rewrite queries only where an index cannot serve them as written (e.g. the `(?2 IS NULL OR
    kind=?2)` / `NOT IN json_each` shape of the claim, and the `UPDATE raw_state … WHERE EXISTS` flag migration ~3295 if
    it runs at every start). The **suite check**: a Rust test that collects the SQL the app runs (a registry, or
    extraction from sources: decide; it must not silently skip a query it cannot explain: count and list them), seeds a
    year-sized database in a `TempDir` (seeding fast: one transaction, recursive CTE), runs `ANALYZE`, asks
    `EXPLAIN QUERY PLAN` for each and fails on `SCAN <growing table>` or `AUTOMATIC … INDEX`, with an allow-list
    `(site, reason)` for lists shown on purpose. Define "growing table" as a list in the test with a reason each.
  - **U2 clearing + single-row retry (rules 2, 3):** a store call that clears finished/failed jobs older than 14 days in
    batches (e.g. 500 rows per transaction, the connection released between batches), keeping: queued/running always;
    `render_export` rows of a session not yet published or referenced by an unconfirmed publish item / the
    `publish_export:*` settings; `publish_step` rows of unconfirmed items; the newest row per (kind, target) for a photo
    of a session not yet published. Run once at start-up (after the kept views are ready, never before the first screen,
    on the background thread) and then once a day while the app runs. The `hash` check reads the photo's `raw_hash` or a
    waiting/running hash job, not history. `new_render_job` reuses the file's existing `render_preview` row (reset to
    running) instead of inserting; check the render worker's callers (`crates/integrations/src/editing/capture_one/`)
    keep their ids right. Decide how `requeue_failed_jobs` behaves when a cleared photo is retried (it was already
    published: nothing to retry; state it).
  - **U3 housekeeping + measurement (rules 4, 5):** `synchronous=NORMAL` at open; `PRAGMA optimize` at open (after
    migrations) and after a clearing; log lines `db.size jobs=<n> photos=<n>` at start-up and `db.cleared jobs=<n> ms=<n>`
    (names in the master plan's registry); the claim's time under `store.slow` (verify it is already covered by
    `timing.rs`; add only what is missing). No new settings UI.
- **Tests:** behaviour tests at the store boundary in `TempDir`s (flow §4): the plan check; claim order unchanged
  (same job picked as before on a fixed seed); clearing keeps each kept case and removes the rest; a re-hash is not
  queued for a file already hashed after its old hash job is cleared; a retried render leaves one row; a migration test
  over a database at 022 with rows (the existing migration-test pattern: `SqliteStore::migrations()` stopped early).
- **Guide:** 03 §Persistence rules (the plan check, the clearing's keep rules, "a question about the past reads the
  result, not a job row"), 04 (adding a query ↔ the plan check; a new job kind ↔ the clearing's keep rules), 05 §How to
  add a capability on the fast system step 1 (index the read; the plan check names it).

## Write
- `docs/implementation/plans/CR32_database_stays_fast.md` (Tracker NOT_STARTED, empty Review log, the same layout as
  `plans/CR31_phone_reads_one_client.md`: Goal, How to work this plan, units with criteria rows `CR32·C<n>(<row>)`,
  Unit test commands, Assumptions).
- `master_plan_corrections.md` → **v18** (header line citing E15; a §5 contract family **DB** with DB1… for rules 1–5;
  §4 names: migration file, index names, log lines, store calls; §6 none; §8 points; §10 sequencing line).
- `docs/implementation/phases_corrections.txt`: append a comment line for E15 in the style of the E14 line and the line
  `CR32_database_stays_fast`.
- Handoff `docs/implementation/handoffs/reviewer/handoff_corrections_e15_plan_r1.md`: files written, CR32 in five plain
  lines, size, `⚠ OWNER DECISIONS REQUIRED (n)` (expected 0).
Commit nothing. Change no code. Do not edit the book.

Final message, first line exactly:
`HANDOFF: docs/implementation/handoffs/reviewer/handoff_corrections_e15_plan_r1.md | STATE: <DONE|OWNER_DECISIONS_PENDING|BLOCKED> | OWNER_CARDS: <n>`
