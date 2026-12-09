---
plan: corrections_e15
role: plan
round: 1
state: DONE
date: 2026-12-09
actor: opus (Claude Opus 5.5, pipeline-planner)
---
# Handoff — plan CR32: the app's database stays fast as it grows (changelog E15)

**Summary.** The gate passed: `intention.md` reads **RATIFIED** (2026-10-24); book 11 carries "The app's database stays
fast as it grows" (rules 1–5) and changelog E15 names CR32 after CR31. `master_plan_corrections.md` §5 stands in for the
mechanism inventory on this track; v18 adds the contracts before any row uses them (§5 **DB1–DB5**). One milestone on
`feature/corrections-e13`: `CR32_database_stays_fast`, `depends_on: [CR31_phone_reads_one_client]`, `difficulty: high`,
projection off, the runner's default implementer (no `implementer:` key). 3 units, 13 criteria, 59 rows (5/5/3); every
unit has at most 8 criteria. Track totals, counted with `grep` in the plan files: 32 milestones, 104 units, 409
criteria, 1,229 rows. I changed no code, committed nothing and did not edit the book.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. Every choice the prompt delegated is recorded in `master_plan_corrections.md` §8 (v18). Three belong in the
narrative: a build from before CR32 will not open the database once CR32 has opened it (as for every earlier numbered
migration; the start-up copy is the way back); the Capture One hook log is cleared after two weeks too; the file does
not shrink (no `VACUUM`), it stops growing.

## Files written (full write perimeter)
- New: `docs/implementation/plans/CR32_database_stays_fast.md` (Tracker NOT_STARTED, empty Review log).
- Edited: `docs/implementation/master_plan_corrections.md` → v18 (header paragraph; §1 v18; §2 E15 row, §5 list, plan
  list; §3 CR32 bullet and a v18 note on the **Data** line; §4.27; §5 **DB** (DB1–DB5) and the v18 notes; §6 v18 (none);
  §7 v18 line; §8 v18 points; §10 row, totals, per-unit list, sequencing and try-out lines).
- Edited: `docs/implementation/phases_corrections.txt` (the E15 comment line and `CR32_database_stays_fast`).
- New: this handoff.
- No code, no book, no other track's documents, no archgraph state. No commit.

## CR32 in five plain lines
1. Every question the app asks often gets an index: one new migration file for the app's tables, and the same lines in
   the setup steps that make the research and drawing tables.
2. A suite check reads every SQL statement in the app's code, asks SQLite how it would answer each on a database the
   size of a year's work, and fails when one reads a whole growing table, unless it is a list shown on purpose.
3. Finished and failed background jobs (and the Capture One hook log) older than two weeks are cleared in small
   batches, keeping exports and publish steps still needed and the last job of each photo of an open session.
4. Rendering a preview again reuses its job row, so a file that keeps failing no longer adds a row per try.
5. SQLite is kept in shape (`synchronous=NORMAL`, `PRAGMA optimize`), and the log says the jobs table's size, how much
   was cleared, and any job claim slower than 5 ms.

## Size
3 units: U1 indexes and the plan check (5 criteria, 29 rows), U2 the clearing, the hash question, the render retry's
row (5, 22), U3 housekeeping, pragmas, log lines, the slow claim (3, 8). `difficulty: high`: the clearing deletes rows
publishing reads back by id, and the retry reuse changes which row the render queue's tracking id names.

## What planning verified, and where it differs from the prompt's measurements
- **Confirmed:** `jobs` has no index; `job_due` (store.rs :3468) is one statement with `(?2 IS NULL OR kind=?2)` and
  `json_each`; four pollers call it (background, publish, render, research); `photos WHERE raw_path=?` at 16+ sites;
  `new_render_job` (:3341) inserts per attempt; the `hash` check (:3697); `export_retouch_gen` (:4110) and
  `publish_export:<item>` (:4101); `count_jobs` read by `take_back.rs`; `mark_previews_stale_once` runs its `UPDATE`
  once ever (flag in `settings`), so it is allowed as `Start`, not rewritten.
- **New: indexes cannot all go in 023.** Research's tables (`psm_research::schema::ensure`, run in `build_research`),
  the illustrator's (`ensure_illustrator_tables`) and `research_feedback` are made after the numbered migrations: on a
  fresh database they do not exist when 023 runs. Their indexes go in those ensure steps (§4.27, DB1 (a)).
- **New: `requeue_failed_jobs` has no production caller**, and the app's "retry failed renders" is in memory
  (`PreviewService` `failed_generation` / `retry_after` and the Health line); it never reads a job row. K4 (the last job
  of each photo of an open session) is kept anyway as the book says (§8 v18).
- **New: publishing reads an export run's row by id** (`publish.rs` :1367, :1471–1474, `store.job(export_id)`), the id
  kept in `publish_export:<item>` — the reason for keep rule K2.
- **New: reusing a render row needs care.** The background runner holds the `queued` order row (`running`) while its
  handler asks for the render; reusing that row would let the runner mark it `done` mid-render. DB3 reuses only the
  newest finished row.
- **New: the hash rule change is the book's reading, not new behaviour:** a hash job never ends `failed` (no
  `max_attempts`) and a done one hashes every photo of its file, so "a job ever existed" and "hashed or waiting" agree.
- **`capture_events`** grows by about 15 rows per photo and nothing reads an old row: cleared after two weeks (the prompt's
  condition "grows per photo" holds); a book row is added to the guide's §Book pending updates by U2.
  **`session_changes`** is deleted at publish (bounded by open sessions): not cleared, `SETTLED`.
- **`store.slow`'s 50 ms threshold** is far above the claim's 8 ms: DB5 adds `timing::scope_slow` (a 5 ms work threshold
  for `job_claim`; the wait threshold unchanged, or every claim queued behind a view build would log).
- **§3's Data line said "no numbered migration on this branch"**; the book and the prompt ask for one. I followed them
  and amended §3 for CR32: `origin/main` and this branch both end at 022 (`git log origin/main -- …/migrations`, last
  L1·U3 = 022) and no other branch exists, so numbers cannot collide.

## Could not verify in this session (stated in the plan, not guessed)
- I could not run SQLite (the CLI and Python's `sqlite3` needed approval): index shapes are predicted from SQLite's
  documented planner rules; the suite check is the arbiter, and §4.27's naming rule covers an index it finds missing.
- I could not open the installed `rusqlite_migration` 2.6.0 source (outside the allowed folders): the downgrade note
  (an older build refuses a database at 23) is from its public contract.
- The bundled SQLite version (`libsqlite3-sys` 0.38.2) is not read: DB4 (a) has the implementer check
  `rusqlite::version_number() ≥ 3.46` once and stop and report if not.

## For the orchestrator
- Folds this round does not make: `master_plan_research.md` and `master_plan_illustrator.md` gain their tables' new
  indexes (§5 v18 notes); the book row "the hook log cleared after two weeks" (book 11 rule 2) once CR32·U2 adds it to
  `01_product.md` §Book pending updates.
- The runner line: `tools/pipeline/run_phase.sh phase CR32_database_stays_fast` once CR31 is APPROVED (it is).
