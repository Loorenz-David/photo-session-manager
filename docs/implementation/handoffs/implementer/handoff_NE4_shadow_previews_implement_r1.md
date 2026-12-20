---
plan: NE4_shadow_previews
role: implement
round: 1
state: DONE
date: 2026-12-20
actor: claude-opus-5.5 (pipeline-implementer)
---
# NE4_shadow_previews — implement r1

## What was built
- **Every photo now has a development record.** A new `photo_develop` table holds one row per photo:
  its source (Capture One for now), look, by-hand changes, pin state, the resolved recipe and its
  keys, the generation counters, the native preview and thumbnail paths, and a cached `raw_info`
  (camera, size, orientation). The row is written in the same transaction that creates the photo:
  arrival, the older `photo_insert_or_get` path, copy to another session (the copy takes the
  original's `source`) and bring-back. A photo made before this phase gets its row the first time it
  is read. It is `pinned` when a confirmed publish run of its session froze it, `following` when not.
  Deleting a session deletes its photos' rows. Their files were already under the photo's previews
  folder, which goes to the Trash.
- **Shadow previews.** With the switch on and an engine bound, each new photo queues one
  `develop_native` job (purpose `background`) on the NE2 lane. `DevelopService` resolves the recipe
  (baseline from the camera key, the session's newest layer, an empty look) into an `analysis_key`
  and a `render_key`. `adjusted_gen` moves only when the render key changes. The lane renders the
  photo and writes `previews/<pk2>/<pk>/native-<uid12>-<render12>.jpg` and its `-thumb.jpg`
  (640 px). The paths and `rendered_gen` are committed only if that key is still the row's. The
  previous files are deleted after the commit, and only when their names differ. Then
  `DevelopChanged` is sent; the window receives it as `develop_changed {photo_id}`. Nothing feeds
  Capture One, exports or outputs.
- **Recovery.** At app start, and whenever an engine is bound later, rows whose native file is
  missing are queued again. A killed app finishes its queued jobs after the restart. An engine
  failure is retried by the runner's backoff. "Engine unavailable" fails the job (L12).
- **The switch.** `settings.json` → `"development": {"shadow_previews": bool, "source":
  "capture_one"|"native"}`. It is applied without an App rebuild; new arrivals and starting jobs read
  it. When the switch is off, a job ends `done` without calling the engine (L16).
- Guide: `02_architecture.md` §Native development (NE1–NE4) and two `04_change_impact.md` rows.

## Tests → criterion rows
All tests are in `crates/testkit/tests/suite/native/ne4_shadow.rs`; 13 passed.

| Row | Test |
|---|---|
| NE4·C1(a) | `ne4_c1a_arrival_writes_the_row_in_its_transaction`: an abort trigger on `photo_develop` makes the arrival fail, leaving neither row; without the trigger the row is `capture_one`/`following`/`by_hand 0` |
| NE4·C1(b) | `ne4_c1b_older_photos_get_their_row_on_first_read` (`pinned` under a confirmed run, `following` otherwise, both `capture_one`) |
| NE4·C2(a) | `ne4_c2a_native_preview_and_thumbnail_named_by_row_and_render_key` (names, paths, `rendered_gen = adjusted_gen`, one `DevelopChanged`, payload purpose `background`) |
| NE4·C2(b) | `ne4_c2b_switch_off_no_file_no_job_no_engine_call` |
| NE4·C2(c) | `ne4_c2c_capture_one_work_identical_with_shadow_previews_on_and_off` (Capture One operations, `adjusted_preview_path`, `raw_state` counters, existing job kinds) |
| NE4·C3(a) | `ne4_c3a_two_rows_on_one_raw_have_their_own_files` |
| NE4·C4(a) | `ne4_c4a_session_layer_change_renders_a_new_file_old_gone_after_commit` (lane held: the old file is still there while the new one is pending, and gone after the commit) |
| NE4·C4(b) | `ne4_c4b_resolve_with_nothing_changed_moves_nothing` |
| NE4·C5(a) | `ne4_c5a_export_byte_equal_with_and_without_shadow_previews` |
| NE4·C6(a) | `ne4_c6a_queued_row_runs_once_after_a_kill` |
| NE4·C6(b) | `ne4_c6b_engine_failure_retried_capture_one_flow_unaffected` |
| NE4·C7(a) | `ne4_c7a_missing_native_preview_queued_again_at_start` |
| NE4·C8(a) | `ne4_c8a_switch_saved_without_rebuild_stops_new_jobs` (amended wording: `Simple`, then no new job) |

No unit tests (no new core mechanism). No red baseline was recorded before the production code: the
tests use APIs this phase adds, so they were written after the first compile.

## Assumptions
- Thumbnail: 640 px long edge (Lanczos3), never enlarged. JPEG quality 90 for the preview and the
  thumbnail. Files are written to a temporary name and then renamed.
- Camera key, frame size and orientation are cached in one new JSON column, `photo_develop.raw_info`.
  `RawInfo::preview_size` is the one rounding shared by the lane and the analysis key size (L6).
- The missing-file check lives in `DevelopService::check_missing_previews`. It runs when the hooks are
  installed (App build, after `previews.on_startup()`) and at every `set_engine`, only when an engine
  answers `identity()`.
- The switch lives on `DevelopService` (`set_shadow_previews`, an AtomicBool). Arrival asks it for each
  photo, and a job reads it when it starts (L9). "Engine available" means `identity()` is `Ok` (L12).
- `hash_pending` is the source's `ShadowStart::Wait` (the job is retried by backoff), not a new error
  variant. A public `resolve` with no hash answers `not_found: hash_pending: photo N` (L5).
- A resolve whose render key is unchanged stores nothing and queues nothing. Refreshing pins is NE6.
- Files written for a key that went stale before the commit are removed again. A leftover row under
  a reused photo id is reset by the insert (upsert). A copied photo's row takes the copy's
  `created_at` as `updated_at`.
- Pinned-on-read checks only the publish items of the photo's own session.
- Errors other than `EngineUnavailable` retry by backoff with no cap. That matches the NE2 lane
  behaviour. Existing tests whose fake RAWs are not scenes retry quietly as `invalid_data`.
- `develop_changed` payload is `{photo_id}`. Bring-back writes the row only and queues no job.
- L15 settings patch: only `shadow_previews` (bool) and `source` (`capture_one` | `native`) are
  accepted, and the given fields replace the stored ones. Any other patch is refused as
  `InvalidValue("development")`. The `development` block now appears in the settings JSON.

## Deviations
- **Outside the Files list, needed by existing tests or the compiler:**
  `crates/infra/src/sqlite/session_delete.rs` deletes the develop rows with their session. Without
  it `a17_delete_session` failed with "rows still name the deleted session: photo_develop".
  `p05_capture_arrival.rs` c5c now lists the extra `develop_native` job (L13, declared).
  `cr32_clearing.rs` passes the new `arrival_insert` argument. `cr32_query_plans.rs` adds
  `photo_develop` to GROWING and one Start entry for the missing-file query. `p01_storage_identity.rs`
  lists the new table. `native/ne2_lane.rs` calls `use_stand_in()` in c3a/c3b (L8).
- **In the Files list but unchanged:** `paths.rs`, `test_app.rs`, `fake_develop.rs`, testkit `lib.rs`,
  `review.rs`. Nothing in them needed to change.
- `ShadowStart::Render` carries a `Box<RenderSpec>` (clippy `large_enum_variant`).
- The tracker actor is `opus`, because this session ran on Claude Opus 5.5 (the prompt says `codex`).
- **Registry fold notes** (new names for the master plan registry):
  - New column `photo_develop.raw_info`.
  - New types: `DevelopResolve`, `DevelopSettings`, `ShadowStart` and `HASH_PENDING` in
    `services/develop.rs`, the `NativePreviewStore` port, `NativePreviewFiles`, and
    `DevelopJobHooks.check`.
  - `DevelopStore` gains `photo_develop`, `photo_develop_or_create`, `set_develop_raw_info`,
    `store_develop_resolve`, `commit_native_preview` and `native_preview_rows`.
  - `Store::arrival_insert` gains `shadow_job: bool`.
  - Integrations: `App.develop_service`, `DevelopRuntime::engine()` and `develop::shadow_hooks`.
  - Testkit: `TestDevelop::use_stand_in`.

## Files changed
Production: `apps/desktop/src-tauri/src/lib.rs`, `crates/core/src/domain/develop.rs`,
`crates/core/src/events.rs`, `crates/core/src/ports/develop.rs`, `crates/core/src/ports/store.rs`,
`crates/core/src/services/arrival.rs`, `crates/core/src/services/develop.rs` (new),
`crates/core/src/services/mod.rs`, `crates/core/src/services/settings.rs`,
`crates/infra/src/media_store.rs`, `crates/infra/src/settings_file.rs`,
`crates/infra/src/sqlite/develop.rs`, `crates/infra/src/sqlite/ensure.rs`,
`crates/infra/src/sqlite/session_delete.rs`, `crates/infra/src/sqlite/store.rs`,
`crates/integrations/src/develop/jobs.rs`, `crates/integrations/src/develop/mod.rs`,
`crates/integrations/src/lib.rs`.
Tests/testkit: `crates/testkit/src/develop.rs`, `crates/testkit/tests/suite/native/ne4_shadow.rs`
(new), `crates/testkit/tests/suite/native/mod.rs`, `crates/testkit/tests/suite/native/ne2_lane.rs`,
`crates/testkit/tests/suite/cr32_clearing.rs`, `crates/testkit/tests/suite/cr32_query_plans.rs`,
`crates/testkit/tests/suite/p01_storage_identity.rs`,
`crates/testkit/tests/suite/p05_capture_arrival.rs`.
Docs: `docs/guide/02_architecture.md`, `docs/guide/04_change_impact.md`,
`docs/implementation/plans/NE4_shadow_previews.md` (Tracker line + Review log entry), this handoff
(not in the checkpoint commit).
No mutation-probe files. Architecture graph: none in this repo.

## Checkpoint SHA
`abf74b15` — `CHECKPOINT (not approved): NE4_shadow_previews implement r1`. The tree was clean after
it, apart from this handoff.

## Stamp
Closing gate, one command after the other:
1. `cd apps/desktop && npm run build` → built (chunk-size warning only).
2. `cargo test --workspace --no-fail-fast` → the tool moved this run to the background at its
   600 s limit; I did not choose that. Every program was green except the suite: 2896 passed,
   5 failed. The failures:
   - `ucn_settings_log::ucn_c4a/b/c` ("Bad file descriptor", the detached-run case of master plan
     §7.7).
   - `p05_capture_arrival::c5c_three_followup_jobs` (the declared extra job; test updated).
   - `a17_delete_session::a17_delete_removes_every_row_and_sends_the_files_to_the_trash` (develop
     rows outlived the session; fixed in `session_delete.rs`).

   I re-ran only those files plus `cr32_query_plans` in the foreground:
   `cargo test -p psm-testkit --test suite -- a17_delete_session:: p05_capture_arrival:: cr32_query_plans:: ucn_settings_log::`
   → **66 passed, 0 failed**.
3. `cargo clippy --workspace --all-targets -- -D warnings`: two lints in the new code
   (`large_enum_variant`, `chunks_exact_to_as_chunks`) were fixed, then exit 0. After those edits:
   `cargo test -p psm-testkit --test suite -- native::` → 56 passed, and `cargo test -p psm-infra --lib`
   → 20 passed.
4. `cargo fmt --all -- --check` → exit 0.
5. `cd apps/desktop && npm run typecheck` → exit 0.
6. `npm test`: 1 failed / 2456 passed on the first run. The failing test was not captured, and two
   re-runs gave **2457 passed**. No frontend file was changed in this phase, so I read it as a flake.

## Manual try-out
(From the plan; owner, about 5 minutes.)
1. Start the app and shoot or import two photos into a session as usual. Everything behaves as before.
2. In Finder, open `~/Library/Application Support/com.loorenz.sessionmanager/previews/` and search
   for files starting with `native-`. There should be one preview and one small thumbnail per photo,
   made a few seconds after each arrival.
3. Open one. The photo should be in neutral colour, because there is no look yet. The next phase
   shows it inside the app.
4. Settings is unchanged. To stop these background renders, set
   `"development": {"shadow_previews": false}` in `settings.json` (a switch arrives with NE15).

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
