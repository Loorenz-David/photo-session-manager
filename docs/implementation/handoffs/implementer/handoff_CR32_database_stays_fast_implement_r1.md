---
plan: CR32_database_stays_fast
role: implement
round: 1
state: DONE
date: 2026-12-09
actor: codex
---
# CR32 — The app's database stays fast as it grows: implement r1

(The runner's actor is `codex`. This session was run by Claude Opus 5.5. It continued Codex's uncommitted work found
in the tree. See Deviations.)

## What was built
- **Every frequent question the app asks its database is answered by an index.** One new migration,
  `023_query_indexes.sql`, holds 25 `CREATE INDEX IF NOT EXISTS` lines and nothing else. The tables the ensure steps
  create (research feedback, illustrator, held framings) and the research store get theirs in their own steps. The job
  claim now has two forms ("one kind" and "every kind but these"), so an index serves each one. Twenty-odd queries were
  rewritten so an index answers them, and their results are unchanged. Every index and rewrite is named in the plan's
  Review log.
- **A suite check asks SQLite how it would run every query the app runs, on a database the size of a year**
  (`cr32_query_plans`). The year is 3,000 sessions, 60,000 photos and 400,000 jobs. A full read of a growing table, or
  an index SQLite has to build on the fly, is reported with its file and line. The exceptions are a short `ALLOWED`
  list (lists, startup, housekeeping, reports), each with its reason. None of them is a question asked during work.
- **Old finished and failed jobs, and the Capture One hook log, are cleared after two weeks.** The clearing
  (`clear_finished`) works in batches of 500 rows. Each batch takes the database only briefly, and the clearing can
  stop between batches. It keeps what is still needed:
  - the export of a session that is not published or has changed since;
  - an export a publish still names;
  - the steps of a publish that has not finished;
  - the last job of each photo file of such a session.
- **Asking "is this file already hashed?" reads the photo's hash, not old job rows.** Clearing the history therefore
  never causes a second hash.
- **A preview render retry reuses its row** instead of adding one per attempt.
- **Housekeeping runs in the background.** A thread named `db-housekeeping` runs a first pass once the kept views are
  ready (at most 2 min after start), then once a day. Each pass logs the table sizes (`db.size jobs=… photos=…`), clears,
  runs SQLite's `PRAGMA optimize`, then logs `db.cleared jobs=… capture_events=… ms=…`. The thread starts only on a
  normal app start and ends with the app.
- **Writes use `synchronous=NORMAL`**, SQLite's usual setting for WAL.
- **A slow job claim is logged.** A claim over 5 ms writes `store.slow … scope=job_claim`. Other work keeps its existing
  threshold.

## Tests → criterion rows
There are 59 tests, one per row, in `crates/testkit/tests/suite/`.

| Row | Test |
|---|---|
| CR32·C1(a) | `cr32_query_plans` `cr32_c1a_every_statement_explained_allowed_or_listed` |
| CR32·C1(b) | `cr32_c1b_every_list_entry_is_live_with_a_reason` |
| CR32·C1(c) | `cr32_c1c_every_table_classified_once` |
| CR32·C1(d) | `cr32_c1d_the_seed_is_a_year` |
| CR32·C2(a) | `cr32_c2a_a_planted_scan_is_one_finding` |
| CR32·C2(b) | `cr32_c2b_a_scan_behind_an_alias_is_one_finding` |
| CR32·C2(c) | `cr32_c2c_an_automatic_index_is_one_finding` |
| CR32·C2(d) | `cr32_c2d_a_placeholder_it_cannot_resolve_fails_the_check` |
| CR32·C2(e) | `cr32_c2e_a_placeholder_it_resolves_is_explained` |
| CR32·C2(f) | `cr32_c2f_test_code_is_not_collected_and_settled_tables_are_no_finding` |
| CR32·C3(a)–(l) | `cr32_c3a_the_claim_of_one_kind` · `c3b_the_claim_of_other_kinds` · `c3c_a_photo_by_its_file` · `c3d_a_job_of_a_file` · `c3e_running_jobs_of_a_kind` · `c3f_a_sessions_item` · `c3g_a_sessions_publish_items` · `c3h_an_items_photo_links` · `c3i_a_sessions_notifications` · `c3j_a_sessions_research_runs` · `c3k_a_drawing_by_its_view` · `c3l_a_drawing_by_its_file` |
| CR32·C4(a)–(d) | `cr32_indexes` `cr32_c4a_claim_order_unchanged` · `c4b_one_kind` · `c4c_kinds_left_out` · `c4d_due_later` |
| CR32·C5(a) | `cr32_c5a_an_older_database_gains_the_023_indexes_and_keeps_its_rows` |
| CR32·C5(b) | `cr32_c5b_the_moved_camera_indexes_open_unchanged` |
| CR32·C5(c) | `cr32_c5c_the_ensure_steps_add_their_indexes_to_existing_tables` |
| CR32·C6(a)–(f) | `cr32_clearing` `cr32_c6a_old_and_done_is_removed` · `c6b_old_and_failed_is_removed` · `c6c_two_weeks_old_exactly_is_kept` · `c6d_a_waiting_job_is_never_removed` · `c6e_a_running_job_is_never_removed` · `c6f_the_hook_log_is_cleared_after_two_weeks` |
| CR32·C7(a)–(h) | `cr32_c7a_the_export_of_an_open_session_is_kept` · `c7b_the_export_of_a_settled_session_is_removed` · `c7c_an_export_a_publish_still_names_is_kept` · `c7d_a_step_of_an_unfinished_publish_is_kept` · `c7e_a_step_of_a_finished_publish_is_removed` · `c7f_the_last_job_of_a_photo_is_kept` · `c7g_the_last_job_of_a_settled_photo_is_removed` · `c7h_a_photo_changed_after_publishing_keeps_its_last_job` |
| CR32·C8(a)–(b) | `cr32_c8a_the_clearing_takes_the_connection_in_small_batches` · `c8b_the_clearing_stops_between_batches` |
| CR32·C9(a)–(b) | `cr32_c9a_a_hashed_file_needs_no_hash_job_after_its_history_is_cleared` · `c9b_a_waiting_hash_is_not_queued_twice` |
| CR32·C10(a)–(d) | `cr32_c10a_a_finished_row_is_reused` · `c10b_a_held_row_is_never_reused` · `c10c_a_waiting_row_is_never_reused` · `c10d_five_failed_rounds_add_no_rows` (drives the previews flow through `TestApp`) |
| CR32·C11(a)–(c) | `cr32_housekeeping` `cr32_c11a_the_first_pass_waits_for_the_kept_views` · `c11b_then_once_a_day` · `c11c_the_thread_ends_with_the_app` |
| CR32·C12(a) | `cr32_c12a_writes_use_synchronous_normal` |
| CR32·C13(a)–(d) | `cr32_c13a_a_slow_claim_is_logged` · `c13b_a_quick_claim_is_not` · `c13c_waiting_is_not_working` · `c13d_outside_the_claim_the_threshold_is_unchanged` (log rows run `in_own_process`) |

No existing test was re-derived. `p06_live_previews`, `p17_real_run_fixes` and `p56_camera_claim_and_render_loop`
pass unchanged.

## Assumptions
These are recorded in full in the plan's Review log.
- "Settled" means `published_at IS NOT NULL AND change_seq<=published_seq`.
- K4 keeps only the newest row of each (kind, target) pair.
- The 14 days are measured on `jobs.updated_at` and `capture_events.received_at`.
- A batch that examines fewer than 500 rows ends the walk.
- The first pass waits for `kept.ready` for at most 2 min.
- `optimize=0x10002` is guarded by SQLite ≥ 3.46 (the bundled version is 3.53.2).
- `scope_slow` changes only the work threshold.
- C2(c) uses the jobs/photos `MATERIALIZED` CTE as its probe for an automatic index.

## Deviations
1. The tree held Codex's uncommitted CR32 work. I continued from it:
   - its query splits were kept after reading;
   - its `ALLOWED` entries were audited against DB1 (g);
   - three questions asked during work were rewritten to be served by an index instead of being allowed: `ledger_costs`
     for today's spend, the conversation outbox, and `items()` in the SKU collision, `next_sku` and the shop-picture
     search;
   - `quick_picture_states` was restored to the original.
2. `items()` stays in `ALLOWED` (kind List) only for the local substring search.
3. In the closing gate, `npm test` failed once: `p33_split_grid` C4(d), during the full parallel run. That is a frontend
   file, and CR32 changed no frontend file. Re-run alone 3 times, it passed 7/7 each time. I recorded it and changed
   nothing.

## Files changed (write perimeter)
- Rust:
  - `crates/infra/src/sqlite/{store.rs,timing.rs,ensure.rs,session_delete.rs,conversations.rs}` and
    `crates/infra/src/sqlite/migrations/023_query_indexes.sql` (new)
  - `crates/core/src/ports/{store.rs,conversations.rs}` and
    `crates/core/src/services/{items.rs,arrival.rs,camera_ledger.rs,conversations.rs}`
  - `crates/integrations/src/{housekeeping.rs (new),kept.rs,lib.rs}`
  - `crates/research/src/{store.rs,runs.rs}`
- Suite: `crates/testkit/tests/suite/{cr32_query_plans.rs,cr32_indexes.rs,cr32_clearing.rs,cr32_housekeeping.rs}`
  (new), `crates/testkit/tests/suite/main.rs`, `crates/testkit/Cargo.toml` (dev-deps `syn`, `proc-macro2`),
  `Cargo.lock`.
- Guides: `docs/guide/01_product.md`, `02_architecture.md`, `03_rules_and_principles.md`, `04_change_impact.md`,
  `05_working.md`.
- Plan: `docs/implementation/plans/CR32_database_stays_fast.md` (Tracker line and Review log only); this handoff.
- No archgraph state. No mutation-probe files (flow.md has no mutation regime). No frontend file.

## Checkpoint SHA
1. U1: `c6eda978` (`CHECKPOINT (not approved): CR32·U1 query indexes, the claim split, the plan check`)
2. U2: `9f70e8e1` (`… CR32·U2 the clearing, the hash question, the render retry's row`)
3. U3: `03fd2899` (`… CR32·U3 housekeeping, pragmas, log lines, the slow claim`)
4. Close (plan Tracker and Review log, this handoff): the commit after U3 that carries this file.

## Stamp
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ok |
| `cargo test --workspace` | ok (exit 0): the suite 2267 passed; the other test binaries 466, 306, 273, 165, 142, 81, 34, 20, 11 and 1 passed; 0 failed |
| `cargo clippy --workspace --all-targets -- -D warnings` | ok (exit 0) |
| `cargo fmt --all -- --check` | ok (exit 0, no diff) |
| `cd apps/desktop && npm run typecheck` | ok |
| `npm test` | 1932/1933 passed. `p33_split_grid` C4(d) failed in the parallel run; re-run of that file alone 3× gave 7/7 |

## Manual try-out
This is from the plan. Do it on the work Mac, with real data; the backup taken at start is the safety net.
1. Install and open. The app opens on your data (the 023 migration runs), and the Sessions page shows as before.
2. After the first screen, the log has `db.size jobs=… photos=…`, then `db.cleared jobs=… capture_events=… ms=…`
   (target `psm::store`). The first run may clear many old rows.
3. Work a session (shots, previews, a publish). No `store.slow … scope=job_claim` line appears, and screens are as quick
   as before or quicker.
4. A held or failed publish from before still resumes, because its export is kept. "Export" of an open session still
   works.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
