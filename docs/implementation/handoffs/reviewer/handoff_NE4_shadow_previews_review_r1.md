---
plan: NE4_shadow_previews
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-20
actor: opus (pipeline-reviewer, Claude Opus 5.5)
---
# NE4_shadow_previews — review r1

**Gate.** The plan's Tracker line read `IMPLEMENTED`, and checkpoint `abf74b15` is in `git log`. The gate passed.

## Verified correct
- **Perimeter.** `git show --stat abf74b15` lists 29 paths, the same as the handoff's "Files changed". Six edits fall
  outside the plan's Files list, and the handoff discloses each one: `sqlite/session_delete.rs`, `p05_capture_arrival.rs`,
  `cr32_clearing.rs`, `cr32_query_plans.rs`, `p01_storage_identity.rs`, `native/ne2_lane.rs`. The last one is allowed by L8.
  `git diff --stat abf74b15 HEAD` shows only the implement handoff and this review's prompt.
- **Checks** (reviewer run on code tree `abf74b15`, one cargo command at a time):
  `cargo test -p psm-testkit --test suite -- native:: p01_storage_identity:: p05_capture_arrival:: cr32_clearing:: cr32_query_plans:: a17_delete_session::`
  → 161 passed. `cargo test -p psm-core -p psm-infra -p psm-integrations --lib` → 340 / 20 / 199 passed.
  `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check` and `npm run typecheck` are green.
  The implementer's full-suite stamp stands. Its failures were the declared ones, and they were fixed and re-run in the
  foreground. The detached `ucn_settings_log` case is master plan §7.7.
- **Rows, production then test:**
  - C1(a): `arrival_insert` writes `insert_photo_develop` (and the job, when on) inside its transaction. The test's
    `RAISE(ABORT)` trigger leaves no `photos` row and no `photo_develop` row. Without the trigger it gets exactly one
    `capture_one`/`following`/`0` row.
  - C1(b): `photo_develop_or_create` pins the photo when a confirmed run's `frozen_main` or `frozen_condition` holds
    it. The test checks pinned and following on two photos.
  - C2(a): name `native-<uid12>-<render12>.jpg` + `-thumb.jpg` under `previews/<pk2>/<pk>/`, `render12` from the row,
    `rendered_gen = adjusted_gen = 1`, exactly one `DevelopChanged`, payload `lane_purpose = "background"`.
  - C2(b): no file, no job, no engine call, and the row exists.
  - C2(c): the Capture One operations, `adjusted_preview_path`, the `raw_state` counters and the job rows (excluding
    `develop_native`) are the same with the switch on and off. Non-empty guards stop the comparison passing vacuously.
  - C3(a): different render keys, each file named with its own row's `uid12`, and both files exist.
  - C4(a): with the lane held, the old file and path are still in place. After release the new file is committed,
    the old preview and thumbnail are gone, and `adjusted_gen = rendered_gen = 2`.
  - C4(b): the unchanged key returns before any store (`resolve_with` and `store_develop_resolve`). No job and no
    engine call.
  - C5(a): the export bytes are equal with the switch on and off, with a `.jpg` guard.
  - C6(a): one engine call after `kill_and_restart`, one `done` job, one preview.
  - C6(b): `fail_next` makes the row retry (`attempts 1`), then it ends `done` with two files. The Capture One trace
    is equal with the switch on and off.
  - C7(a): a deleted file is made again under the same name, with a second job row.
  - C8(a): `PreparedSettings::Simple`, then no job after `apply_settings` (`development` is nulled in
    `SettingsSetContext`, and the switch is applied through `set_shadow_previews`).

  Each test observes its row's outcome at the boundary the row names, and would fail on a wrong outcome.
- **Amendments L1–L17 read in the code:**
  - L1: the source returns the spec and `g`, and the sink receives the rendered key.
  - L2: `commit_native_preview` refuses a stale key, and the sink then removes the files it wrote.
  - L3: `store_develop_resolve` increments and queues in one transaction.
  - L5: `hash_pending` makes the row wait.
  - L6: `RawInfo::preview_size` is shared by the lane and the analysis key.
  - L7: old files are deleted only when their names differ, only from the row's own paths, and only after the commit.
  - L8: `shadow_hooks` is installed per build.
  - L10: all four creation paths write the row.
  - L11: a pinned row is left alone and skipped by the start check.
  - L12: `EngineUnavailable` makes the row `job_fail`.
  - L14: the SQL filter covers `raw_missing`, cleared sessions, pinned rows and rows already waiting.
  - L16: with the switch off, the row ends `done` without an engine call.
- **Lane seam.** The `job_step` hand-off between `step` and the job's completion happens under the `serving` lock.
  Job requests are `durable`, so their completion always runs, and a step cannot leak to another row. The sink does
  not call `render_now`, which avoids NE2 note 4.
- **H1–H8.**
  - H1: no external write.
  - H2: the RAW is only read.
  - H4: arrival and the job are transactional, and kill/restart is tested (C6(a)).
  - H5, H6: not touched.
  - H7: no platform concept in core. The grep for `objc2_core_image|objc2_vision|CIRAW|VNGenerate` is clean in core,
    infra, integrations and src-tauri.
  - H8: the Tauri change is one `TauriEvents` arm.
  - No live services. Registries are appended at the end (`AppEvent`, `TauriEvents`, `ensure_develop_tables`). No bare
    `cleanup` symbol. The guide's `02`/`04` rows are updated.
- **Assumptions.** None contradicts 10K, 10M or the plan. They are told to the owner in the narrative.

## Findings
None blocking (B1–B4: none).

## Notes written to backlog
1. Some photos never get a native preview: a photo whose develop row has no native preview and no job is never caught
   up. This covers photos that arrived before the engine was bound (the arrival thread starts in `App::open`, before
   `bind_platform_engine`), copies, brought-back photos, `photo_insert_or_get` photos and photos from before NE4. The
   start check (L14) only looks at rows with `preview_path` set, so L12's "re-queues once an engine exists" does not
   hold for these rows. Carry to NE5/NE6.
2. An undecodable RAW retries every 60 s forever, with one `raw_info` call per attempt. Carry to NE14.
3. The arrival job's payload `gen` is 0 while the first resolve makes `adjusted_gen` 1. This affects logs only.
4. Five paths in the plan's Files list needed no change. This is about planning accuracy only.

**Carry-forward dispositions.** Note 1 → NE5 (try-out "compare on every photo") or NE6 (resolve at placement).
Note 2 → NE14. Notes 3 and 4 → no phase (informational).

**Lessons for the plans.** L12 and L14 disagree on rows that never had a preview. A start-check row should say which
rows it covers: "every row without a current native preview", not "a row with `preview_path` set".

**Probe declaration.** No production file was edited, and no probe was applied. The tests ran on their own temp
folders. Reviewer writes: this handoff, the plan's Tracker line and Review log entry, the narrative
`docs/implementation/narratives/NE4_shadow_previews.md`, and one line appended to `docs/implementation/backlog.md`.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
