---
phase: CR32_database_stays_fast
title: The app's database stays fast as it grows — every frequent question answered by an index (one migration and the ensure steps) and a suite check that asks SQLite for the plan of every query on a year-sized database; finished and failed jobs (and the Capture One hook log) cleared after two weeks in small batches, keeping what is still needed; a render retry reuses its row; synchronous=NORMAL and PRAGMA optimize; the jobs table's size, the clearing and a slow job claim logged
difficulty: high
projection: no
depends_on: [CR31_phone_reads_one_client]
blocked_on: none
---
# CR32 — The app's database stays fast as it grows (changelog E15; book 11 "The app's database stays fast as it grows", rules 1–5)

**Tracker:** APPROVED (2026-12-09, opus: re-review r2, APPROVED_WITH_NOTES; CR32-R1-B1 resolved as corrected (`illustrate_runs_of_item` + `research_runs_item(item_id, id)`, explained not allowed: `collected=541 explained=498 allowed=22 findings=0`); fix perimeter = 4 allowed code paths + plan (0c2ab338); no blocking item left; open notes in `backlog_corrections/CR32_database_stays_fast.md`; handoff `handoffs/reviewer/handoff_CR32_database_stays_fast_review_r2.md`)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
`master_plan_corrections.md` §5 **DB** (DB1–DB5): (U1) the indexes the app's frequent questions need — one numbered
migration `023_query_indexes.sql` for tables the numbered migrations made, `CREATE INDEX IF NOT EXISTS` in the ensure
steps for tables those steps make — the job claim split so an index serves each form, and the suite check that asks SQLite
for the plan of every query the app runs on a year-sized database (DB1); (U2) the store call that clears finished and
failed jobs and old hook-log rows in small batches, keeping what is still needed (DB2), the hash question read from the
result, and a render retry that reuses its row (DB3); (U3) the housekeeping thread (once after the kept views are ready,
then daily), `synchronous=NORMAL` and `PRAGMA optimize`, the `db.size` / `db.cleared` lines and the job claim under
`store.slow` (DB4, DB5).
**Not here:** what the app shows, stores for an item or publishes (book: "Nothing here changes…"); `VACUUM` (the file
does not shrink, freed pages are reused, §8 v18); `session_changes` (bounded by unpublished sessions, §8 v18); a settings
UI; the phone, the window, the kept views' content.

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 3 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths. **`023_query_indexes.sql` is complete in U1's checkpoint**
(guide 03 §Persistence rules: never rewritten once committed): every index the check needs goes in U1.
- **Row ids** are `CR32·C<n>(<row>)`. Tests are named after their row (`cr32_c1a_<slug>`).
- **Open details:** book `11` "The app's database stays fast as it grows" (rules 1–5), `master_plan_corrections.md`
  §5 **DB**, §4.27, §8 v18, ML1 (the guard and `store.slow`), KV2 (`kept.ready`); then the smallest option. Record each
  under **Assumptions** in the Review log.
- §3's Perimeter rule applies. Existing suites stay green unchanged, except tests that read `render_preview` rows by
  count (expected: none; `p06_live_previews` c1e, `p17_real_run_fixes`, `p56_camera_claim_and_render_loop` read the
  latest row and should pass as they are) — any re-derived test is named in the handoff.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR32_database_stays_fast.md`.
- **Implementer:** the runner default (Codex; Claude Opus when Codex is out). The plan sets no `implementer:` key.
- **Never in the suite:** the configured database (TempDirs only), Capture One, the camera, the network.
- **Fixtures are this repo's own rows** (inserted by SQL in a TempDir database, as `a17_delete_session` does) or the
  store's calls. The one externally owned shape is SQLite's `EXPLAIN QUERY PLAN` text (DB1): no row's fixture invents
  it — every plan detail the check judges, including the probes of C2, comes from the bundled SQLite running the
  statement (a boundary reproduction with the real dependency, charter rule 17).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The indexes (023 and the ensure steps), the claim split, the plan check (DB1) | 5 | 29 | yes (Rust; the suite) |
| U2 | The clearing, the hash question, the render retry's row (DB2, DB3) | 5 | 22 | yes (Rust; the suite) |
| U3 | Housekeeping thread, pragmas, log lines, the slow claim (DB4, DB5) | 3 | 8 | yes (Rust; the suite) |
| **Total** | | **13** | **59** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §5 **DB** (DB1–DB5) and the v18 notes, §4.27, §8 v18, §5 ML1 (the guard), KV2.
- Book `11` "The app's database stays fast as it grows"; `16_changelog.md` E15.
- `docs/guide/03_rules_and_principles.md` §Persistence rules and §Fast data, one understanding.
- `crates/infra/src/sqlite/{store.rs (open :58–79, migrations :83–108, `job_due` :3468–3495, `count_jobs` :3515,
  `requeue_*` :3519–3533, `new_render_job` :3341, `finish_render_job` :3365, `arrival_insert` :3665–3740,
  `mark_previews_stale_once` :3282, `set_export_waiting` :4020, `set_publish_export` / `export_retouch_gen` :4101–4113,
  `complete_publish_item` :4177, the RAW rename :4891–4905, `locked` :4921), ensure.rs, timing.rs, session_delete.rs
  (:172–215), migrations/002_domain.sql}`; `crates/research/src/{store.rs (TABLES :17–125), schema.rs}`;
  `crates/infra/src/jobs.rs`; `crates/integrations/src/{lib.rs (App fields :155–215, open :652–705, runners :880–946,
  the loops :1019–1132, `kept::start` :1426–1430, `shutdown` :1499), kept.rs (`run` :752–808, `start` :812)}`;
  `crates/core/src/services/previews.rs` (`request` :282–345, `tick` :574–618); tests
  `crates/testkit/tests/suite/{h1_remote_record.rs (:247–285, a database at an earlier version), a17_delete_session.rs
  (job rows by SQL), p06_live_previews.rs (c1e: a timed-out render), cr28_measured.rs (log capture)}`.

## What planning found (verified in code on this branch, 2026-12-09)
- **The store opens** with WAL, the 22 numbered migrations, then ten `ensure_*` steps (`ensure_view_indexes` makes two
  camera indexes); the research tables are made later by `psm_research::schema::ensure` (`build_research`,
  `lib.rs` :2190). **Tables made by an ensure step do not exist when the numbered migrations run on a fresh database**:
  their indexes cannot be in 023 (research's, the illustrator's, `research_feedback`).
- **`jobs` has no index** (`002_domain.sql` :140). The claim (`job_due`) is one statement with `(?2 IS NULL OR kind=?2)`
  and `kind NOT IN (SELECT value FROM json_each(?3))`: no index can use `kind` through the `OR` with a parameter. Four
  pollers call it: the background loop (all kinds but `publish_step`, `render_output`, research), the publish runner
  (`publish_step`), the render runner (`render_output`) every 50 ms, and research's runner (`research`).
- **`render_preview` rows:** one `queued` row per photo insert (the background runner's order, `RenderPreviewJob`), and
  one `running` **tracking row per attempt** inserted by `new_render_job` (`previews.rs` :310) and finished by
  `finish_render_job`. A tracking row's id travels with the render (`RenderCompletion.tracking_job_id`,
  `capture_one/adapter.rs` :628–708) and comes back through `expire_renders` / `refused_renders` (`previews.rs`
  :581–616, `store.job(id)`). While the runner holds the order row (`running`) the handler's own request makes a tracking
  row: reusing the held row would let the runner mark it `done` mid-render.
- **Readers of old job rows:** `arrival_insert`'s `hash` check (any hash job ever); publishing reads the export run's
  row by id (`store.job(export_id)` `publish.rs` :1367, :1471–1474; `export_retouch_gen`), the id kept in the setting
  `publish_export:<item>` (deleted at `complete_publish_item`); `set_export_waiting` (running only); `take_back.rs`
  counts `running` rows; `enqueue_publish_item` and the mirror-tag dedupe read `queued` rows. **`requeue_failed_jobs`
  has no production caller** (only the port and the store); the app's "retry" of a failed preview is in memory
  (`PreviewService` `failed_generation`, `retry_after`, the Health line) and reads no job row.
- **`hash` jobs never end failed** (`HashJob` has no `max_attempts`; it retries with back-off), and a done one has set
  `raw_hash` on every photo of the file (`set_raw_hash`): so "a hash job existed" and "the file is hashed or waiting"
  agree today; DB2's reading is the book's ("reads the result itself").
- **`capture_events`** (the Capture One hook log) gets a row per hook event (1,549 for 99 photos in dev: about 15 per
  photo), is never cleared, and is read only by `SqliteStore::event_rows` (no production caller) and by id right after
  its insert (`:3785`). **`session_changes`** rows are deleted at publish (`:4183`): bounded by the open sessions.
- **`store.slow`** is written when a guard waits or works ≥ `STORE_SLOW_MS` (50 ms); the job claim's 8 ms at a year's
  size is under it. No job-worker thread is named or scoped (only `kept-views`).
- **Owner-facing open:** `App::open_with_adapter_bind` starts `kept::start` last when `run_startup` (production and the
  App rebuilt after a settings save); `kept.ready` is written once when its queue first empties.

## Unit 1 — The indexes and the plan check

**Unit id:** `CR32·U1` · **Rows:** CR32·C1–C5 · **Changes app files:** yes

### Goal
DB1: the indexes of §4.27 (023 and the ensure steps), `ensure_view_indexes`' two indexes moved into 023 (the function
and its call removed), the claim split into its two forms, the plan check.

### Files
New: `crates/infra/src/sqlite/migrations/023_query_indexes.sql`; `crates/testkit/tests/suite/cr32_query_plans.rs`,
`cr32_indexes.rs` (+ two `mod` lines in `tests/suite/main.rs`). Edited: `crates/infra/src/sqlite/store.rs` (the `M::up`
line, `job_due`, `ensure_view_indexes`' call), `ensure.rs`, `crates/research/src/store.rs` (`TABLES`),
`crates/testkit/Cargo.toml` (dev-dependencies `syn` 2 with `full` and `visit`, `proc-macro2`; both already in
`Cargo.lock`). Any query rewritten or index added because the check found it: named in the handoff (§4.27's naming
rule).

### Core mechanisms
The check's collector and judge (`cr32_query_plans.rs`): C1, C2.

### Ordered tasks
1. `023_query_indexes.sql` with §4.27's 023 list (`CREATE INDEX IF NOT EXISTS`); its `M::up` line; `ensure_view_indexes`
   deleted with its call. The ensure-step indexes of §4.27 in `ensure_illustrator_tables`, `ensure_research_columns` and
   research's `TABLES`.
2. `job_due` (DB1 (c)): two statements, one per form; same answer as today (C4).
3. The check (DB1 (d)–(h)): the collector (syn over the five roots, `#[cfg(test)]` items skipped, format strings
   resolved through same-file `&str` consts, batches split at `;`), the year seed (one transaction, recursive CTEs),
   `ANALYZE`, `EXPLAIN QUERY PLAN` per statement, the judge, the lists (`GROWING`, `SETTLED`, `ALLOWED`, `UNEXPLAINED`)
   with their reasons; the report printed (`--nocapture` shows it). Run it; each finding becomes an index (§4.27 rule),
   a rewrite where no index can serve the statement as written, or an `ALLOWED` entry of DB1 (g)'s kinds.
4. Tests.

### Criteria (5 criteria, 29 rows)
Boundary: the check's public functions over sources and a TempDir database (C1–C3); `Store::job_due` (C4);
`SqliteStore::open` + `psm_research::schema::ensure` (C5).
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR32·C1(a) | the app as built | the five roots' sources; the year seed after `ANALYZE` | zero findings; every collected statement explained, `ALLOWED` or `UNEXPLAINED`; the printed report's four counts add up to the collected count | DB1 (d)–(f), rule 1 |
| CR32·C1(b) | the lists are live | every `ALLOWED` and `UNEXPLAINED` entry | each matches exactly one collected statement of its file and has a DB1 (g) kind (`ALLOWED`) and a non-empty reason | DB1 (g), rule 1 ("with a written reason") |
| CR32·C1(c) | every table classified | every table of the seeded schema (`sqlite_master`, not `sqlite_%` or rusqlite's) | each is in exactly one of `GROWING`, `SETTLED`, with a reason | DB1 (e) |
| CR32·C1(d) | a year's size | the seed | `sessions` 3,000, `items` 3,000, `photos` 60,000, `jobs` 400,000 (queued + running ≤ 1 %); every other `GROWING` table ≥ 1,000 rows | DB1 (d), rule 1 ("the size of a year's work") |
| CR32·C2(a) | a planted scan | the tree plus `crates/infra/src/sqlite/planted.rs` holding `"SELECT id FROM jobs WHERE payload=?1"` | exactly one finding: `planted.rs`, kind `scan`, table `jobs` | DB1 (f), rule 15 |
| CR32·C2(b) | a scan behind an alias | plus `"SELECT p.id FROM photos p WHERE p.provider_ref=?1"` | exactly one finding: kind `scan`, table `photos` | DB1 (f) (aliases resolved), rule 15 |
| CR32·C2(c) | an automatic index | plus a statement whose plan, on the bundled SQLite, holds `AUTOMATIC` (the implementer's shape, its plan printed in the handoff; e.g. a join on an unindexed key of a `MATERIALIZED` CTE) | exactly one finding, kind `automatic` | DB1 (f), rule 15 |
| CR32·C2(d) | a placeholder it cannot resolve | plus `format!("SELECT {unknown} FROM jobs WHERE id=?1")` | the check fails naming the statement as unexplained and not listed | DB1 (d) ("never skipped silently") |
| CR32·C2(e) | a placeholder it resolves | plus `const COLS: &str = "id, uid";` and `format!("SELECT {COLS} FROM photos WHERE id=?1")` in one file | the statement is explained; no finding | DB1 (d) |
| CR32·C2(f) | test code and settled tables | plus `#[cfg(test)] mod t { fn f() { let _ = "SELECT id FROM jobs WHERE payload=?1"; } }` followed by `fn g() { let _ = "SELECT key FROM settings WHERE value=?1"; }` | the first is not collected; the second is collected and is no finding (`settings` is `SETTLED`) | DB1 (d), (e) |
| CR32·C3(a) | the claim, one kind | `job_due`'s one-kind statement | its plan has no `SCAN jobs`, no `AUTOMATIC`, no `USE TEMP B-TREE`; not in `ALLOWED` | DB1 (c), rule 1, E15 ("8 ms an ask") |
| CR32·C3(b) | the claim, other kinds | `job_due`'s excluded-kinds statement | the same | DB1 (c), rule 1 |
| CR32·C3(c) | a photo by its file | `arrival_insert`'s `SELECT id FROM photos WHERE raw_path=?1 ORDER BY id LIMIT 1` | no `SCAN photos`, no `AUTOMATIC`; not in `ALLOWED` | DB1, rule 1 ("finding a photo by its file") |
| CR32·C3(d) | a job of a file | the mirror-tag dedupe (`kind='mirror_tag' AND target=?1 AND status='queued'`) | no `SCAN jobs`; not in `ALLOWED` | DB1 |
| CR32·C3(e) | running jobs of a kind | `count_jobs` | no `SCAN jobs`; not in `ALLOWED` | DB1 (take-back reads it) |
| CR32·C3(f) | a session's item | one `sessions … WHERE item_id=?` statement | no `SCAN sessions`; not in `ALLOWED` | DB1 |
| CR32·C3(g) | a session's publish items | one `publish_items WHERE session_id=?` statement | no `SCAN publish_items`; not in `ALLOWED` | DB1 |
| CR32·C3(h) | an item's photo links | `photo_links_for_item` | no `SCAN photo_links`; not in `ALLOWED` | DB1 |
| CR32·C3(i) | a session's notifications | the `notifications WHERE session_id=?` statement | no `SCAN notifications`; not in `ALLOWED` | DB1 |
| CR32·C3(j) | a session's research runs | one `research_runs WHERE session_id=?` statement | no `SCAN research_runs`; not in `ALLOWED` | DB1 |
| CR32·C3(k) | a drawing by its view | one `illustrations WHERE view_id=?` statement | no `SCAN illustrations`; not in `ALLOWED` | DB1 |
| CR32·C3(l) | a drawing by its file | one `illustration_drawings WHERE drawing_sha=?` statement | no `SCAN illustration_drawings`; not in `ALLOWED` | DB1 |
| CR32·C4(a) | claim order | jobs J1 `render_preview` queued next 100, J2 `hash` queued next 100 (id > J1), J3 `mirror_tag` queued next 50, J4 `publish_step` queued next 60, J5 `render_output` queued next 200, J6 `original_preview` failed next 10; `job_due(150, None, [])` until `None` | J3, J4, J1, J2, then `None`; each returned row is `running` | DB1 (c) (answer unchanged) |
| CR32·C4(b) | one kind | the same seed; `job_due(150, Some("publish_step"), [])` twice | J4, then `None` | DB1 (c) |
| CR32·C4(c) | kinds left out | the same seed; `job_due(150, None, ["mirror_tag","publish_step"])` until `None` | J1, J2, then `None` | DB1 (c) |
| CR32·C4(d) | due later | after (a), `job_due(200, None, [])` | J5 | DB1 (c) |
| CR32·C5(a) | an older database | a database at 022 (`SqliteStore::migrations()` taken to 22, `to_version(22)`) with a session, an item, a photo and three jobs (queued, running, done); then `SqliteStore::open` | `migration_version()` = 23; every 023 index of §4.27 in `sqlite_master`; the photo's `raw_path` and the jobs' `status`, `target`, `next_attempt_at` unchanged | DB1 (b), guide 03 §Persistence |
| CR32·C5(b) | the moved indexes | a database at 022 that already holds `camera_exposures_session` and `camera_deliveries_exposure` (as the CR31 build's ensure step made them); then open | it opens; each of the two names appears once in `sqlite_master` | DB1 (b) |
| CR32·C5(c) | the ensure-step indexes | a database whose research and illustrator tables and `research_feedback` exist without §4.27's ensure indexes; then `SqliteStore::open` and `psm_research::schema::ensure` | every ensure index of §4.27 in `sqlite_master` | DB1 (b) |

### Unit test commands
`cargo test -p psm-testkit --test suite -- cr32_query_plans:: cr32_indexes::` · `cargo test -p psm-infra --lib` ·
`cargo test -p psm-research --lib`

## Unit 2 — The clearing, the hash question, the render retry's row

**Unit id:** `CR32·U2` · **Rows:** CR32·C6–C10 · **Changes app files:** yes

### Goal
DB2: `SqliteStore::clear_finished(now_ms, keep_going)` (jobs and the hook log, batches of `CLEAR_BATCH` rows examined
per acquisition); `arrival_insert`'s hash question on the result; DB3: `new_render_job` reuses the file's newest
finished `render_preview` row. Each new statement passes U1's check (no new `ALLOWED` entry but DB1 (g)'s
`housekeeping` kind where the statement is the clearing's own walk).

### Files
New: `crates/testkit/tests/suite/cr32_clearing.rs` (+ `mod` line). Edited: `crates/infra/src/sqlite/store.rs`
(`clear_finished`, `Cleared`, the consts, `new_render_job`, `arrival_insert`); `cr32_query_plans.rs` (lists, only if
DB1 (g) needs an entry); guide `03`, `04`, `01_product.md` §Book pending updates.

### Core mechanisms
The keep rules (DB2 (c)) — C7; the batch walk (DB2 (d)) — C8.

### Ordered tasks
1. `clear_finished` per DB2; `Cleared { jobs, capture_events, batches }`; `CLEAR_AFTER_MS`, `CLEAR_BATCH`.
2. The hash question (DB2 (f)); `new_render_job` (DB3).
3. Guide: 03 §Persistence rules (the plan check, DB2's keep rules, "a question about the past reads the result, not a
   job row"); 04 §Persistence (adding a query ↔ the plan check and its lists; a new job kind or a reader of old job rows ↔
   DB2's keep rules; a new table ↔ `GROWING` / `SETTLED`); 01 §Book pending updates (book 11 rule 2 names jobs; the hook
   log is cleared too, §8 v18).
4. Tests.

### Criteria (5 criteria, 22 rows)
Boundary: `SqliteStore::clear_finished` over rows inserted by SQL in a TempDir (C6–C8); `Store::arrival_insert`,
`Store::set_raw_hash` (C9); `Store::new_render_job` and the previews service as `p06_live_previews` drives it (C10).
`N` = now; `OLD` = `N − CLEAR_AFTER_MS − 1`; `EDGE` = `N − CLEAR_AFTER_MS`. Every C6–C7 job row is `done` and `OLD`
unless the row says otherwise; "no photo" = no photo has the target as `raw_path`.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR32·C6(a) | old and done | a `mirror_tag` job, no photo | removed | DB2 (a), rule 2 |
| CR32·C6(b) | old and failed | a `failed` `render_preview` job, no photo | removed | DB2 (a), rule 2 |
| CR32·C6(c) | the age edge | the job of (a) at `EDGE` | kept | DB2 (a) (two weeks, inclusive) |
| CR32·C6(d) | waiting | a `queued` job, `updated_at` = `OLD`, no photo | kept | DB2 (b), rule 2 ("never cleared") |
| CR32·C6(e) | running | a `running` job, `updated_at` = `OLD`, no photo | kept | DB2 (b) |
| CR32·C6(f) | the hook log | two `capture_events` rows, `received_at` `OLD` and `EDGE` | the `OLD` one removed, the `EDGE` one kept; `Cleared.capture_events` = 1 | DB2 (e), §8 v18 |
| CR32·C7(a) | an export of an open session | `render_export` `session:S`, S never published | kept | DB2 (c) K1, rule 2 ("the export of a session not yet published") |
| CR32·C7(b) | an export of a settled session | `render_export` `session:T`, T published and unchanged since | removed | DB2 (c) K1 |
| CR32·C7(c) | an export a publish still names | the export of (b), its id the value of setting `publish_export:7` | kept | DB2 (c) K2 (`store.job(export_id)`) |
| CR32·C7(d) | a step of an unfinished publish | `publish_step` target `7`, publish item 7 at step `failed` | kept | DB2 (c) K3, rule 2 ("a publish step not yet confirmed") |
| CR32·C7(e) | a step of a finished publish | `publish_step` target `8`, publish item 8 at step `done` | removed | DB2 (c) K3 |
| CR32·C7(f) | the last job of a photo | two `render_preview` rows of file F (a photo of S, never published), ids f1 < f2 | f2 kept, f1 removed | DB2 (c) K4, rule 2 ("the last job of each kind") |
| CR32·C7(g) | the last job of a settled photo | one `render_preview` row of file G, G's only photo in T (published, unchanged) | removed | DB2 (c) K4 |
| CR32·C7(h) | changed after publishing | one `render_preview` row of file H, H's only photo in U (`published_at` set, `change_seq` > `published_seq`) | kept | DB2 (c) (settled), K4 |
| CR32·C8(a) | small batches | 1,200 removable jobs; `timing::measured(|| clear_finished(N, || true))` | `Cleared.jobs` = 1,200; the tally's `locks` ≥ 3 | DB2 (d), rule 2 ("never in one long hold") |
| CR32·C8(b) | stops between batches | the seed of (a); `keep_going` answers `true` once, then `false` | `Cleared.jobs` = 500; 700 rows remain | DB2 (d) |
| CR32·C9(a) | hashed, history cleared | file F arrives in session A, its hash job runs (`set_raw_hash`), is made `OLD` and cleared; F arrives in session B (`arrival_insert`, source not `capture`) | no `hash` job with target F exists | DB2 (f), rule 2 ("reads the result itself") |
| CR32·C9(b) | hash waiting | F arrives in A (its hash job `queued`); F arrives in B | exactly one `hash` job with target F | DB2 (f) |
| CR32·C10(a) | a finished row is reused | file F with one `failed` `render_preview` row R (`updated_at` `OLD`); `new_render_job(F, N)` | returns R's id; R is `running`, `error` NULL, `updated_at` N; F's `render_preview` count unchanged | DB3, rule 3 |
| CR32·C10(b) | a held row is never reused | F's only `render_preview` row is `running`; `new_render_job(F, N)` | returns a new id; the `running` row unchanged; count + 1 | DB3 (the runner holds it) |
| CR32·C10(c) | a waiting row is never reused | F's only `render_preview` row is `queued`; `new_render_job(F, N)` | returns a new id; the `queued` row unchanged | DB3 |
| CR32·C10(d) | five failed attempts | a photo's render times out twice (as `p06_live_previews` c1e), then four more rounds of adjusted → timed out | F's `render_preview` count after the last round equals the count after the first; the newest row is `failed` with `timeout` | DB3, rule 3 ("does not grow the table"), E15 (1,131 rows) |

### Unit test commands
`cargo test -p psm-testkit --test suite -- cr32_clearing:: cr32_query_plans:: p06_live_previews:: a17_delete_session::`
· `cargo test -p psm-infra --lib`

## Unit 3 — Housekeeping, pragmas, the log lines, the slow claim

**Unit id:** `CR32·U3` · **Rows:** CR32·C11–C13 · **Changes app files:** yes

### Goal
DB4–DB5: `crates/integrations/src/housekeeping.rs` (the thread `db-housekeeping`: one pass once the kept views are
ready, then one a day; a pass = `db.size`, `clear_finished`, `PRAGMA optimize`, `db.cleared`); the App starts it with
`run_startup` and joins it at `shutdown`; `synchronous=NORMAL`, `analysis_limit` and `PRAGMA optimize=0x10002` at open;
`timing::scope_slow` and the claim under it.

### Files
New: `crates/integrations/src/housekeeping.rs` (`pub mod housekeeping;`), `crates/testkit/tests/suite/cr32_housekeeping.rs`
(+ `mod` line). Edited: `crates/infra/src/sqlite/{store.rs (open, `synchronous`, `db_size`, `optimize`, `job_due`'s
scope), timing.rs}`, `crates/integrations/src/{lib.rs (the App's field, start, shutdown), kept.rs (`is_ready`)}`;
guide `05` (log lines), `02` (the thread).

### Core mechanisms
None (the rows are at the housekeeping thread, the store and `timing`).

### Ordered tasks
1. Open (DB4 (a)); `synchronous()`, `db_size()`, `optimize()`.
2. `timing::scope_slow`, `JOB_CLAIM_SLOW_MS`; `job_due` inside `scope_slow("job_claim", …)` (DB5 (b)).
3. `housekeeping::{start, pass}` (DB4 (b)–(d)); `KeptViews::is_ready`; the App's `housekeeping_background`, started
   after `kept::start` when `run_startup`, joined in `shutdown`.
4. Guide: 05 §Where the logs are (`db.size`, `db.cleared`, `store.slow … scope=job_claim`); 02 (the thread
   `db-housekeeping`); 04 (the App's threads ↔ `shutdown`).
5. Tests.

### Criteria (3 criteria, 8 rows)
Boundary: `housekeeping::start` with a manual clock, a `ready` closure over an `AtomicBool`, a stop flag, and the log
captured as `cr28_measured` captures it (C11); `SqliteStore` (C12); `timing::scope_slow` around
`SqliteStore::research_transaction` (a public acquisition) with the log captured (C13).
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR32·C11(a) | after the kept views | a store with 30 jobs and 12 photos, 20 of the jobs removable; `ready` false for 1 s, then true | no `db.size` line while false; then, within 2 s, `db.size jobs=30 photos=12` and after it `db.cleared jobs=20 capture_events=0 ms=<int>`; 10 jobs remain | DB4 (b), (c), rule 5, rule 2 ("in the background") |
| CR32·C11(b) | once a day | after (a), the clock moved by `HOUSEKEEPING_EVERY_MS − 1`, then by 1 more | no second `db.cleared` line within 1 s of the first move; one within 2 s of the second | DB4 (b) (once a day while the app runs) |
| CR32·C11(c) | ends with the App | the stop flag set while the thread waits | the thread's `join` returns within 1 s | DB4 (b), QT (the quit's bound) |
| CR32·C12(a) | writes in WAL's usual setting | `SqliteStore::open` on a TempDir | `synchronous()` = 1 (NORMAL) | DB4 (a), rule 4 |
| CR32·C13(a) | a slow claim is logged | inside `timing::scope_slow("job_claim", JOB_CLAIM_SLOW_MS, …)`, an acquisition that works 6 ms | one `store.slow … scope=job_claim … work_ms=<n ≥ 5>` line | DB5 (b), rule 5 |
| CR32·C13(b) | a quick claim is not | the same scope, an acquisition that works under 1 ms | no `store.slow` line | DB5 (b) |
| CR32·C13(c) | waiting is not working | the same scope, an acquisition that waits 6 ms for another thread's guard and works under 1 ms | no `store.slow` line | DB5 (b) (wait keeps `STORE_SLOW_MS`) |
| CR32·C13(d) | outside the claim | no scope; an acquisition that works 6 ms | no `store.slow` line | DB5 (b), ML1 (unchanged elsewhere) |

### Unit test commands
`cargo test -p psm-testkit --test suite -- cr32_housekeeping:: cr32_clearing:: cr28_measured:: cr28_kept_views::` ·
`cargo test -p psm-infra --lib` · `cargo test -p psm-integrations --lib`

## Closing gate (once, after the last unit; master_plan_corrections.md §9)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` ·
`cd apps/desktop && npm run typecheck` · `npm test`.

## Guide files (flow §7A)
- `docs/guide/03_rules_and_principles.md` §Persistence rules: every query the app runs passes the plan check (an index,
  or an `ALLOWED` entry with its kind and reason); DB2's keep rules; "a question about the past reads the result (the
  photo's hash, the preview's file), never a job row"; a retry reuses its row.
- `docs/guide/04_change_impact.md` §Persistence: a new or changed query ↔ the plan check (`cr32_query_plans`) and its
  lists; a new table ↔ `GROWING` / `SETTLED`; a new job kind, or code reading a finished job row ↔ DB2's keep rules
  (`clear_finished`); a new App thread ↔ `shutdown`.
- `docs/guide/05_working.md` §How to add a capability on the fast system step 1: index the read (023's successor or the
  ensure step that makes the table); the plan check names a missing one. §Where the logs are: `db.size`, `db.cleared`,
  `store.slow … scope=job_claim`.
- `docs/guide/02_architecture.md`: the thread `db-housekeeping`.
- `docs/guide/01_product.md` §Book pending updates: the hook log cleared after two weeks (book 11 rule 2 names jobs).

## Review mode
The reviewer runs, once: `cargo test -p psm-testkit --test suite -- --nocapture cr32_query_plans:: cr32_indexes::
cr32_clearing:: cr32_housekeeping::` (the check's report) · `cargo test -p psm-infra --lib`. The implementer's
full-suite stamp stands. Only B1–B4 block. Also check, by reading: every `ALLOWED` entry's kind and reason (DB1 (g):
none for a question asked during work); `023_query_indexes.sql` has only `CREATE INDEX IF NOT EXISTS` lines; `job_due`
runs inside `scope_slow`; the App starts housekeeping only with `run_startup`, after `kept::start`, and joins it in
`shutdown`; no reader of a cleared row was missed (the Review log's inventory against `grep -rn "jobs" crates`).

## Manual try-out (the narrative is built from this)
On the work Mac, with its real data (the backup at start is the safety net).
1. Install and open: the app opens on the owner's data (the 023 migration runs); the Sessions page shows as before.
2. After the first screen, the log has `db.size jobs=… photos=…` and then `db.cleared jobs=… capture_events=… ms=…`.
3. Work a session (shots, previews, a publish): no `store.slow … scope=job_claim` line; screens as quick as before or
   quicker.
4. A held or failed publish from before still resumes (its export is kept); "Export" of an open session still works.

## Review log

### 2026-12-09 — implement r1 (actor: codex runner; session run by Claude Opus)
**Built.** U1 (c6eda978): migration `023_query_indexes.sql` (25 `CREATE INDEX IF NOT EXISTS` lines, nothing else); the
ensure-step indexes for the tables those steps make; the job claim split into its two forms (`job_due`); the plan check
`cr32_query_plans` (syn collector over the five roots, the year seed, the judge, the `GROWING` / `SETTLED` / `ALLOWED` /
`UNEXPLAINED` lists) and `cr32_indexes`. U2 (9f70e8e1): `SqliteStore::clear_finished(now, keep_going)` (jobs, then
`capture_events`, by id, batches of `CLEAR_BATCH`=500 rows examined, one locked transaction each, `keep_going` asked
before each batch, keep rules K1–K4 in one `DELETE`); the hash question reads `queued`/`running` hash jobs only (the
past reads the photo's hash); `new_render_job` reuses the newest finished `render_preview` row of its file. U3
(03fd2899): `integrations::housekeeping` (thread `db-housekeeping`: first pass when `kept` is ready or 2 min after start,
then every 24 h; `db.size`, `db.cleared`, `db.housekeeping_failed` on `psm::store`), started only with `run_startup`
after `kept::start`, joined in `shutdown`; `synchronous=NORMAL`; `PRAGMA analysis_limit=1000; PRAGMA optimize=0x10002`
at open and in each pass; `timing::scope_slow` and `job_due` under it with `JOB_CLAIM_SLOW_MS`=5. Guides 01–05 updated.
59 tests, one per row (`cr32_c<n><row>_…`).

**Indexes added (every one named).** 023, from §4.27: `jobs_due(status,next_attempt_at)`,
`jobs_kind_due(kind,status,next_attempt_at)`, `jobs_target(target,kind)`, `photos_raw_path`, `sessions_item`,
`publish_items_session`, `publish_items_step`, `photo_links_item`, `notifications_session`, `attribute_values_key`,
`camera_exposures_session(session_id,exposed_at)`, `camera_deliveries_exposure` (the last two moved from the retired
`ensure_view_indexes`, which is deleted). 023, beyond §4.27 (each named by the check): `camera_deliveries_session`,
`camera_deliveries_state_completed(state,completed_at)`, `photo_denials_files_deleted_at(files_deleted_at,denied_at)`,
`item_retention_cleared_at(cleared_at,item_id)`, `template_containers_template_id`,
`attribute_values_provenance_status_item(provenance,ai_status,item_id)`, `item_links_integration_item`,
`items_folder_key`, `sessions_unpublished(published_at,id)`, `jobs_payload_photo_id` (expression:
`CASE WHEN json_valid(payload) THEN json_extract(payload,'$.photo_id') END`), `conversation_outbox_state(state,created_at)`,
`items_sku_lower` (expression `lower(sku)`). Ensure steps: `research_feedback_step`, `illustrations_view`,
`illustrations_webp`, `illustration_drawings_session`, `illustration_drawings_sha`, `illustration_drawings_other_sha`,
`held_framings_updated_at`. Research store (its own `TABLES` batch): `research_runs_session(session_id,id)`,
`research_runs_state(state,id)`, `writer_findings_session`, `writer_findings_state_type`,
`research_stage_outputs_reused_from_run_id`, `research_outbound_call_id`, `research_call_costs_run_id`,
`research_call_costs_started_at`, `research_call_costs_session`, `research_calls_started_at`, `research_outbound_run_id`.

**Queries rewritten so an index serves them (same results).** `session_delete`'s jobs `DELETE` with ORs → 5 statements;
`Option` filters (`?1 IS NULL OR col=?1`) split into two statements (research runs/all_runs/calls/outbound, the run
overview, notifications, the camera ledger's exposures + `exposure(id)`); `session_folder_candidates` by `folder_key`
with `LIMIT 2`; `session_for_sku`; the conversation outbox read by state (`outbox_pending` for flush and the view);
`today_spend` reads costs since now − 2 days (`ledger_costs_since`); item `next_sku`, the SKU collision and shop-picture
search read by an `items` range (`items_by_sku_range`, `items_colliding`) instead of every item; the Rust predicates
after the read are unchanged.

**Assumptions.** (1) "Settled" = `published_at IS NOT NULL AND change_seq<=published_seq` (§5 DB2, as the publish screen
reads it). (2) K4 keeps only the newest row of a (kind,target) whose target is a photo file of an unsettled session; older
rows of that pair go. (3) The 14 days compare `jobs.updated_at` and `capture_events.received_at`. (4) A batch that examines
fewer than 500 rows ends the table's walk. (5) The first housekeeping pass waits for `kept.ready` up to 2 min
(`HOUSEKEEPING_READY_WAIT_MS`), the smallest option that never blocks startup. (6) `optimize=0x10002` is guarded by
`version_number() >= 3.46` (bundled is 3.53.2). (7) `scope_slow` changes only the work threshold; the wait threshold stays
`STORE_SLOW_MS`. (8) The C2(c) probe that must give `AUTOMATIC` is
`WITH m AS MATERIALIZED (SELECT provider_ref AS r FROM photos WHERE session_id=?1) SELECT j.id FROM jobs j JOIN m ON m.r=j.payload WHERE j.target=?2`
(a `json_each` shape gave no automatic index on 3.53.2).

**Deviations.** (1) This session (Claude Opus; the runner's actor stays `codex`) continued Codex's uncommitted work
in the tree: its query splits were kept after reading; its `ALLOWED` entries were audited against DB1 (g), and three
questions asked during work were rewritten (`ledger_costs`, the outbox, `items()` in collision/next_sku/shop search) instead
of allowed; `quick_picture_states` was restored to the original. (2) `items()` stays `ALLOWED` (kind List) only for the local
substring search. (3) No existing test needed re-deriving; `p06`, `p17`, `p56` pass unchanged. (4) Closing gate `npm test`:
`p33_split_grid` C4(d) failed once under the full parallel run (frontend, no CR32 file touched); re-run alone 3× → 7/7
green.

**Inventory: readers of rows `clear_finished` removes (done/failed jobs older than 14 days; hook-log rows).**
- `publish.rs:1367` (`store.job(export_id).status`) and `publish.rs:1471/1474` (a failed export's reason) and
  `store.rs` export `retouch_gens` read (`json_extract … WHERE id=?1 AND kind='render_export'`): kept by K1 (the export of
  an unsettled session) and K2 (an export named by `publish_export:<item>`).
- Publish resume (`publish_step` rows): kept by K3 while the publish item is not done or cancelled.
- `previews.rs:585/606` (`store.job(id)` of the render just made) and `new_render_job`'s reuse: read the newest
  `render_preview` row of a file, which K4 keeps for unsettled sessions; the row read is a just-made one in any case.
- The hash question (`arrival_insert`): now reads only `queued`/`running` rows — never a cleared one.
- Readers of `queued`/`running` rows only (never cleared): the claim (`job_due`), `mirror_tag` queue, `publish_step`
  queued checks, `waiting_for_editor`, `count_jobs(…,"running")` (take-back), `requeue_running_jobs`.
- `requeue_failed_jobs` / `count_jobs(…,"failed")`: no app caller (tests only); a failed job older than 14 days is no
  longer retried by them — book 11 rule 2 clears it.
- `session_delete` and the target rename (`UPDATE jobs SET target`): write paths; a missing row is harmless.
- `capture_events`: `event_rows` (diagnostics/tests) and the hook insert/update; nothing reads an old hook row in work.

### 2026-12-09 — review r1 (opus): CHANGES_REQUESTED
**Verified correct.** Gate: Tracker IMPLEMENTED; checkpoints `c6eda978` (U1), `9f70e8e1` (U2), `03fd2899` (U3) and close
`7f121771` exist. Perimeter: `git diff --stat c6eda978^ 03fd2899` = the handoff's declared 29 paths exactly; the close
commit = handoff + plan. Review mode, once, on clean `16f013f2`: `cargo test -p psm-testkit --test suite -- --nocapture
cr32_query_plans:: cr32_indexes:: cr32_clearing:: cr32_housekeeping::` 59 passed (report: `collected=540 explained=497
allowed=22 unexplained=21 findings=0`; C2(c)'s plan holds `SEARCH m USING AUTOMATIC COVERING INDEX (r=?)`);
`cargo test -p psm-infra --lib` 20 passed. Full-suite stamp stands. By reading: 023 holds only `CREATE INDEX IF NOT
EXISTS` (25); `ensure_view_indexes` gone with its call; `job_due` = DB1 (c)'s two statements plus the `k ∈ excluded →
None` short-cut, inside `scope_slow("job_claim", JOB_CLAIM_SLOW_MS)`; `scope_slow` lowers only the work threshold and
restores it on drop; `CLEAR_JOBS` = DB2 (a)–(c) K1–K4 exactly (K2 matches `set_publish_export`'s text value; K3's
`done`/`cancelled` are the store's step names); the walk = DB2 (d) (500 examined per transaction, `keep_going` before
each, `capture_events` after); `arrival_insert` = DB2 (f); `new_render_job` = DB3; open = DB4 (a) (`synchronous=NORMAL`,
`analysis_limit`/`optimize=0x10002` behind 3.46); housekeeping = DB4 (b)–(c), started only with `run_startup` after
`kept::start`, joined in `shutdown` (which sets `stop` first). Query rewrites equivalent: `session_folder_candidates`
(exact `folder_key`, `LIMIT 2` suffices for `attribute`'s "exactly one"), `items_by_sku_range` for `next_sku` (`-`/`.`
bounds, BINARY `sku`) and the shop search (exact SKU), `items_colliding` (stored `folder_key_ci` covers branch 3),
`session_for_sku` (`sku` UNIQUE), `outbox()` (all three `OutboxState`s), `ledger_costs_since` (a local day starts < 2
days back), `calls_started_by`' order (feeds a set), the `Option` splits, `session_delete`'s five DELETEs (one tx).
Every row's test observes its outcome at its boundary and would fail on a wrong one (e.g. C8(a): one big batch gives 2
locks < 3; C9(a): an implementation that ignores the photo's hash queues a job). Reader inventory re-derived from
`grep` of `.job(` / `FROM jobs`: matches the implement r1 list. H1–H8 hold. No assumption contradicts the book.
**Findings.**
- **CR32-R1-B1 (B1, route: production).** The statement `SELECT {RUN_COLUMNS} FROM research_runs ORDER BY id`
  (`all_runs(conn, None)`, `crates/research/src/store.rs`) is `ALLOWED` as `Report` with the reason "the research export
  the owner starts writes every run", but the illustrator asks it during work through `illustrate_runs(conn, None)`:
  `trigger.rs` `queue_illustrate_with` (every drawing queued), `scan_session`'s candidates (every scan after an arrival
  or a change, and every session with an item on the first turn after start) and `actions.rs` `corrections_today`
  (each correction). Each reads every research run of every session, snapshots included, under the one connection,
  then keeps one item's runs. Authority: DB1 (g) ("Nothing the app asks during work (an arrival, … an action) is
  allowed: it gets an index, or a rewrite"), Invariant DB1, book 11 rule 1; this plan's Review mode ("every `ALLOWED`
  entry's kind and reason"). Correction: give the item-scoped callers their own statement (`… FROM research_runs WHERE
  item_id=?1 AND trigger='illustrate' ORDER BY id`, e.g. `illustrate_runs_of_item(conn, item_id)`) with an index in
  research's `TABLES` (e.g. `research_runs_item(item_id, id)`) so the check explains it; the export's `ALLOWED` entry
  stays, its reason then true. Files: `crates/research/src/store.rs`, `crates/research/src/illustrator/{trigger.rs,
  actions.rs}`, `crates/testkit/tests/suite/cr32_query_plans.rs` (only if an entry or a C3 row is touched),
  `crates/testkit/tests/suite/cr32_indexes.rs` (only to list the new ensure index), guide `03`/`04` only if wording
  changes.
**Notes** → `backlog_corrections/CR32_database_stays_fast.md` (4).

### 2026-12-09 — fix r2 (fix 1; actor: claude opus)
**CR32-R1-B1 → fixed.** New `psm_research::store::illustrate_runs_of_item(conn, item_id)`:
`SELECT {RUN_COLUMNS} FROM research_runs WHERE item_id=?1 AND trigger='illustrate' ORDER BY id`, backed by the new
`research_runs_item ON research_runs(item_id, id)` in research's `TABLES`. Its three during-work callers use it:
`trigger.rs` `queue_illustrate_with` (the busy check) and `scan_session` (the item's runs), `actions.rs`
`corrections_today`; the item filter moved from Rust into SQL, the other filters are unchanged. `illustrate_runs`
stays (its `Some(session)` callers; `None` is now asked only by tests). The export's `ALLOWED` entry stays unchanged and
is now true: `all_runs(conn, None)` has one production caller, `export.rs`. `cr32_indexes.rs` lists the new ensure index.
**Checks.** `cr32_query_plans:: cr32_indexes::` 29 passed; the tree's report `collected=541 explained=498 allowed=22
unexplained=21 findings=0` (r1: 540/497; the new statement is counted explained). `cargo test -p psm-research` (lib 306,
engine 466, 1) green; `--test suite illustrator:: research::` 249 passed; clippy `-D warnings`, `fmt --check`, `npm run
typecheck` green. Full suite not run: no shared app code changed (the research crate's store only).

### 2026-12-09 — re-review r2 (opus): APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED with the fix note; fix checkpoint `0c2ab338` exists. **Perimeter.** `git show --stat
0c2ab338` = `crates/research/src/store.rs`, `crates/research/src/illustrator/{trigger.rs, actions.rs}`,
`crates/testkit/tests/suite/cr32_indexes.rs` (all on the finding's list) + this plan (Tracker, Review log); after it only
the runner's fix handoff and re-review prompt. Working tree clean. **Checks** (one at a time, on `855c8424`):
`--test suite -- --nocapture cr32_query_plans:: cr32_indexes::` 29 passed, tree report `collected=541 explained=498
allowed=22 unexplained=21 findings=0` (r1 540/497: the new statement is explained, not allowed); `cargo test -p
psm-research` lib 306 + engine 466 + doc 1 green; `--test suite -- illustrator::` 103 passed; clippy `--workspace
--all-targets -D warnings`, `fmt --check`, `npm run typecheck` green.
**CR32-R1-B1 → resolved as corrected.** `illustrate_runs_of_item` = `SELECT {RUN_COLUMNS} FROM research_runs WHERE
item_id=?1 AND trigger='illustrate' ORDER BY id` (`RunTrigger::Illustrate` stores `"illustrate"`, `domain.rs:258`), the same
rows in the same order as the old `illustrate_runs(None)` + `item_id` filter; the busy check, `scan_session` and
`corrections_today` keep their other filters unchanged, in the same transaction. `research_runs_item(item_id, id)` is in
`TABLES` (`IF NOT EXISTS`, so an existing database gets it at open) and C5(c) lists it. `all_runs(conn, None)` now has one
production caller (`export.rs:147`), so the export's `ALLOWED` Report reason holds for every caller; `illustrate_runs`
keeps only `Some(session)` production callers (`open_runs` ×2 via `actions.rs:419/636`, `actions.rs:144`). The tests
covering the moved filter exist and ran green: `id2_c26b_correction_limit_per_local_day`, `id2_runs` "not queued
again" (R1-1), the busy check. No new finding.
**Triage.** No blocking item remains; nothing to classify.
**Notes** → `backlog_corrections/CR32_database_stays_fast.md` (1 added: the illustrator backlog's "trigger reads every
illustrate run app-wide" item is now resolved by this fix).
