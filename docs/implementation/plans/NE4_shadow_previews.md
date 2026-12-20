---
phase: NE4_shadow_previews
title: Native previews beside Capture One's — a develop row for every photo, a durable native render after each arrival at the lowest priority, files named per photo and render key, publish and export untouched
difficulty: high
projection: done (r0 2026-12-20 AMENDMENTS_REQUIRED; L1–L17 and criteria folded in Amendments v2 by the orchestrator; no new round)
implementer: default
depends_on: [NE3_apple_engine]
---
# NE4 — Shadow previews (book `10K` §Migration step 1; `10M` MC-ND10 §1, §2, §4, MC-ND9 §4 (staleness), MC-ND15 §3)

**Tracker:** APPROVED (2026-12-20, opus; review r1 APPROVED_WITH_NOTES: perimeter = the 29 declared paths (`abf74b15`); native + touched suites 161/161, core/infra/integrations lib 559, clippy, fmt, typecheck green (reviewer run, code tree `abf74b15`); all 13 rows have a boundary test that fails on a wrong outcome; H1–H8 hold; 4 backlog notes)

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of
`plans/NE3_apple_engine.md` reads APPROVED.)

## Goal
Every arriving photo gets a `photo_develop` row and, when `development.shadow_previews` is on, a native preview and
thumbnail made in the background beside Capture One's, named by photo and render key. The owner's workflow is
unchanged: Capture One still makes the Adjusted preview, the master and every output.
**Not here:** showing the native preview (NE5); looks stamped on photos, pins and the person's actions (NE6, NE8: here
a photo resolves with the camera baseline and the session layer only, `look_id` empty); masks (NE7); native as a
source and native outputs (NE12, NE13).

## Read first
`docs/process/flow.md` §4, §4A, §6 · `master_plan_native.md` §3, §4.3–§4.7, **§5 PC-1, PC-2, PC-6**, §7 · book `10M`
**MC-ND10**, MC-ND9 §4, MC-ND11 §2, MC-ND15 §3 · book `10K` §Migration step 1, NS7 · book `10F` rule 2 (the previous
generation is deleted after the new path is committed) · book `05A` MC-2 (rows and copies) ·
`crates/core/src/services/arrival.rs`, `crates/core/src/services/previews.rs` (`check_missing_files`: the pattern for a
missing preview), `crates/infra/src/media_store.rs`, `crates/infra/src/previews_store.rs`,
`crates/core/src/ports/images.rs` (`uid12`), `crates/integrations/src/develop/` (NE2).

## Files expected to change
`crates/core/src/domain/develop.rs` (`PhotoDevelop`, `DevelopSettings`), `crates/core/src/services/develop.rs` (new),
`crates/core/src/services/mod.rs`, `crates/core/src/services/arrival.rs` (the row and the job in the arrival
transaction), `crates/core/src/ports/develop.rs` (`DevelopStore` methods), `crates/core/src/ports/store.rs` (the
transaction hook the row needs), `crates/core/src/events.rs` (append `DevelopChanged`),
`crates/infra/src/sqlite/{ensure.rs, develop.rs, store.rs}` (`photo_develop`), `crates/infra/src/media_store.rs`
(`NativePreviewFiles`), `crates/infra/src/paths.rs`, `crates/infra/src/settings_file.rs` (`development`),
`crates/core/src/services/settings.rs` and `crates/integrations/src/lib.rs` (`SettingsSetContext::prepare`: the key
`development` never rebuilds; wiring), `crates/integrations/src/develop/{mod.rs, jobs.rs}`,
`apps/desktop/src-tauri/src/lib.rs` (`TauriEvents`: `develop_changed`), `crates/testkit/src/{fake_develop.rs, develop.rs}`,
`crates/testkit/tests/suite/native/{mod.rs, ne4_shadow.rs}`, `docs/guide/02_architecture.md`, `docs/guide/04_change_impact.md`.

## Core mechanisms (the only functions that may have unit tests)
None new (the keys are NE2's; the resolve is NE1's).

## Tasks (in order)
1. `photo_develop` (master plan §4.4) in `ensure_develop_tables`; PC-1: the row is written in the transaction that
   creates the photo row (`source = capture_one`, `pin_state = following`, generations 0); an older photo gets its row
   on first read.
2. `DevelopService::resolve(photo_id)`: NE1's `resolve` with the photo's camera key (from the engine's `raw_info`,
   cached on the row), the newest baseline and session layer, the engine identity and the analysis key; stores
   `resolved_json`, `resolved_hash`, `render_key`; when the render key changed, `adjusted_gen += 1` in the same
   transaction (MC-ND9 §4; PC-2: nothing else moves for a shadow recipe).
3. After the arrival's own work, when `development.shadow_previews` is on: one `develop_native` job for the photo, lane
   purpose `background` (MC-ND15 §1). The job reads the photo's current state when it starts, renders purpose preview,
   and `psm-infra` writes `native-<uid12>-<render12>.jpg` and its thumbnail (temp + rename), then commits
   `preview_path`, `thumbnail_path` and `rendered_gen = max(rendered_gen, g)`, deletes the previous generation's files,
   and emits `DevelopChanged { photo_id }`.
4. A missing native preview file found at startup (beside `PreviewService::check_missing_files`) queues the job again.
5. `development.shadow_previews` (default `true`) and `development.source` (read only; default `capture_one`) in
   `Settings`; saving them never rebuilds the App.
6. Guide: the shadow path; change-impact row "a preview file name".

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| NE4·C1(a) | `TestApp` arrival (`file_photo` + hook), then the store | one RAW arrives in a session | one `photo_develop` row for the photo: `source = capture_one`, `pin_state = following`, `by_hand = 0`; written in the arrival's transaction (a failed arrival leaves neither row) | PC-1, MC-ND14 §1 |
| NE4·C1(b) | `DevelopService::get` | a photo made before this phase (its row deleted by the test), in a session with a confirmed publish run holding it; another never published | rows created on read: `pinned` for the first, `following` for the second; both `capture_one` | PC-1, R-N2 |
| NE4·C2(a) | arrival + `tick`, the files and the row | shadow previews on; a `SyntheticScene` RAW of 1000 × 800 | `previews/<pk2>/<pk>/native-<uid12>-<render12>.jpg` and its `-thumb.jpg` exist; `<render12>` = the first 12 characters of the row's `render_key`; `rendered_gen = adjusted_gen`; one `DevelopChanged` for the photo; the lane request's purpose was `background` | MC-ND10 §2, §4, MC-ND15 §1, M-ND10 |
| NE4·C2(b) | same | shadow previews off | no `native-*` file, no `develop_native` job, no engine call; the `photo_develop` row still exists | PC-2 |
| NE4·C2(c) | the fake Capture One's recorded operations and the photo row | the same arrival run twice in two `TestApp`s, shadow previews on and off | identical Capture One operation lists; identical `adjusted_preview_path`, `raw_state` counters and job rows of the existing kinds | 10K ND12, MC-ND10 §4 |
| NE4·C3(a) | copy to another session (`ReviewService`), then both rows' files | one RAW with two photo rows in two sessions, different session layers | two different native preview files, each named with its own row's `uid12`; neither row points at the other's file | MC-ND10 §2, M-ND10 |
| NE4·C4(a) | `LooksService::set_session_layer` + `DevelopService::resolve`, then `tick` | the session layer's exposure changed after the first preview exists | `adjusted_gen` = 2; a new file with a different `<render12>` is committed; the old file is gone after the commit, never before it | MC-ND10 §2, MC-ND9 §4, 10F rule 2 |
| NE4·C4(b) | same | `resolve` called again with nothing changed | hash, render key and `adjusted_gen` unchanged; no job, no engine call | MC-ND9 §4 |
| NE4·C5(a) | `ExportService` run on the session | a session whose photos have shadow native previews | every exported file is byte-equal to the export of the same session with shadow previews off (outputs still come from Capture One's master) | MC-ND10 §4, 10K step 1 |
| NE4·C6(a) | `TestApp::kill_and_restart` | the app killed after the `develop_native` job is queued and before it runs | after the restart the job runs once; exactly one native preview file exists for the photo | MC-ND15 §3, H4 |
| NE4·C6(b) | same | the fake engine fails the first call | the job is retried by the runner's backoff and the preview exists after the retry; the photo's Capture One preview flow is unaffected meanwhile | MC-ND15 §3, H4 |
| NE4·C7(a) | app start (`restart_with_startup`) | the native preview file deleted from disk by the test | a `develop_native` job is queued and the file exists again after `tick`, under the same name | MC-ND10 §2, H4 |
| NE4·C8(a) | `SettingsSetContext::prepare` | a patch `{development: {shadow_previews: false}}` | a simple save (no App rebuild); the lane keeps its warm engine (the fake's `warm_up` count stays 1) | MC-ND15 §5 |

## Delegated choices (decide the smallest option; record under Assumptions)
- Thumbnail long edge (the existing thumbnails' 640 px, `Imaging::thumbnail`, is the natural value) and JPEG quality of
  the preview.
- Where the camera key and frame size are cached on the row.
- Whether the missing-file check lives in `PreviewService` or `DevelopService`.

## Manual try-out (owner; this Mac or the work Mac; about 5 minutes)
1. Start the app and shoot or import two photos into a session as usual. Everything behaves as before.
2. In Finder open `~/Library/Application Support/com.loorenz.sessionmanager/previews/`, search for files starting with
   `native-`: one preview and one small thumbnail per photo, made a few seconds after each arrival.
3. Open one: the photo in neutral colour (no look yet). The next phase shows it inside the app.
4. Settings is unchanged; to stop these background renders, set `"development": {"shadow_previews": false}` in
   `settings.json` (a switch arrives with NE15).

## Guide files
`docs/guide/02_architecture.md` (§Native development: the develop row, the shadow path, file names),
`docs/guide/04_change_impact.md` (rows "a new photo-creating path must write the develop row", "preview file names").

## Notes
- Projection: MC-ND10's file-name rows against what `media_store.rs` can produce; PC-1's transaction claim against
  every place a photo row is created (arrival, import, copy, quick pictures, bring back: `grep -n "insert_photo\|NewPhoto"`).
- M-ND6: the job runs at `background`, below everything else; no criterion measures the burst here (NE14's try-out does).

## Amendments v2 (projection r0, 2026-12-20; orchestrator; these win over the text above where they differ)
Source: `handoffs/reviewer/handoff_NE4_shadow_previews_projection_r0.md` (L1–L17 and the criteria table). Every
proposed routing there is accepted as written; the points below are the binding wording.

**Tasks**
- **L1.** The job source returns the spec **and** `g` (the row's `adjusted_gen` read when the row starts); the sink
  receives `(photo_id, render_key, g, Finished)`; files are named from the rendered key; `rendered_gen = max(rendered_gen, g)`.
- **L2.** The sink commits only when the rendered key equals the row's current `render_key`; otherwise it writes
  nothing (temp files removed) and the row ends `done`.
- **L3.** When `resolve` changes the render key, `shadow_previews` is on and the row's source is `capture_one`, it
  queues one `develop_native` row at `background` in the same transaction as the counter.
- **L4.** The arrival transaction writes the `photo_develop` row (gens 0) and, when on, the job; the job's source calls
  `DevelopService::resolve` (one `raw_info`, then cached) and builds the spec from the stored recipe. A first resolve
  counts as a render-key change (`adjusted_gen` 0 → 1).
- **L5.** While `photos.raw_hash` is NULL the source fails with a retryable `hash_pending`; it never resolves with an
  empty hash.
- **L6.** `analysis_key`'s size = `raw_info` scaled to `PREVIEW_LONG_EDGE` with the lane's rounding; one shared
  function (placement delegated), no second copy.
- **L7.** After a commit, delete the row's previous `preview_path` / `thumbnail_path` only when they differ from the new
  ones; never touch another `uid12`.
- **L8.** Each App build installs the real develop-job hooks on `bind`; `TestApp` no longer installs the stand-in by
  default; NE2 rows that need it opt in explicitly. `crates/testkit/tests/suite/native/ne2_lane.rs` joins Files (edits
  listed under Deviations).
- **L9.** The switch takes effect without a rebuild: a setter on the arrival service from `apply_settings`, or the job
  and arrival read the current setting (implementer's choice, recorded).
- **L10.** All four creation paths write the row in their own transaction: `arrival_insert`, `photo_insert_or_get`,
  `StoreTx::copy_photo`, `bring_back`. A copy's row: `source` = the original's, `following`, gens 0 (NE6 copies
  overrides, `look_id`, `by_hand`). `crates/core/src/services/review.rs` joins Files if a core edit is needed.
- **L11.** In NE4, `resolve` leaves a `pinned` row unchanged and queues nothing; the startup check skips pinned rows.
- **L12.** No row is queued while the runtime has no engine; a row meeting `EngineUnavailable` ends `failed`
  (`engine_unavailable`), not retried; the startup check re-queues once an engine exists.
- **L13.** Shadow previews stay **on** in `TestApp` by default. Existing tests that now see an extra `develop_native`
  row or a failed fake `raw_info` are declared-addition deviations, listed in the handoff.
- **L14.** Startup check: a row with `preview_path` set whose preview **or** thumbnail is missing, photo not
  `RawMissing`, session not cleared, not pinned, switch on → one `develop_native` row unless one is already
  `queued`/`retry` for that photo.
- **L15–L17 (delegated; record under Assumptions).** `development` patch: given fields replace stored ones; `source`
  accepts only `capture_one`/`native`, stored, read by nothing before NE12. A row starting while the switch is off ends
  `done` without an engine call. Thumbnail size, JPEG quality, caches and the check's placement stay delegated; a new
  `photo_develop` column is named in the handoff for master plan §4.4.

**Criteria (rows reworded)**
- **C1(a).** Input: the test installs, through its own connection, a trigger `BEFORE INSERT ON photo_develop …
  RAISE(ABORT)`, then an arrival. Outcome: the arrival returns an error; `photos` has no row for the RAW;
  `photo_develop` is empty.
- **C2(a).** The arrival is of a `SyntheticScene` RAW written into the session's capture folder (`watcher_event` /
  `import`). Outcome clause: "the `develop_native` job row's payload has `lane_purpose = "background"`".
- **C2(c).** Compare after replacing each app's root with a placeholder; job rows compared on `(kind, status,
  attempts, payload, relativised target)`, `develop_native` excluded.
- **C3(a).** Input: copy → set the target session's layer → `resolve` both → `tick`. Outcome adds: both files exist
  after both renders.
- **C4(a).** Lane thread started, `fake_engine.hold()`: while held, the old file exists and `preview_path` is the old
  one; after `release`, the new file exists, the old one is gone, `adjusted_gen = 2`.
- **C6(b).** "Capture One flow unaffected" = after the hook, `adjusted_preview_path` and `raw_state.rendered_gen`
  equal those of the same arrival with shadow previews off; `tick(≥ 1000)` for the backoff.
- **C7(a).** "The file exists again once the lane has served the row" (wait, as NE2·C8(a) does).
- **C8(a).** Assert `prepare` returns `PreparedSettings::Simple`, and after `apply_settings` (off) a new arrival
  queues no `develop_native` row.

## Review log

### 2026-12-20 — implement r1 (Claude Opus 5.5, `pipeline-implementer`)
**Built.** `photo_develop` table (ensure, 21 columns incl. one new `raw_info` cache column); the row written in every
photo-creating transaction (`photo_insert_or_get`, `arrival_insert`, `copy_photo` with the original's `source`,
`bring_back`), on first read for older photos (pinned when a confirmed publish run froze it), deleted with its
session. `DevelopService` (`crates/core/src/services/develop.rs`): `get`, `resolve` (session layer, `analysis_key`,
`render_key`, `adjusted_gen` moves only on a key change), the shadow source/sink (L1, L2, L7), the missing-file check
(L14). `NativePreviewFiles` writes `native-<uid12>-<render12>.jpg` + `-thumb.jpg`. `DevelopRuntime::engine()` proxy,
`shadow_hooks`, `JobEnd` (EngineUnavailable fails the row, L12). Arrival queues `develop_native` only with the switch
on and an engine bound. `settings.development` (`shadow_previews`, `source`), applied without a rebuild.
`AppEvent::DevelopChanged` → `develop_changed`. Guide `02` §Native development, `04` two rows.

**Commands and results.** `cargo test -p psm-testkit --test suite -- native::ne4_shadow::` → 13 passed;
`-- native::` → 56 passed. `cargo test --workspace --no-fail-fast` → 5033 passed, 5 failed: `ucn_settings_log::`
×3 (the detached-run descriptor artefact, §7.7: the tool moved the long run to the background), `p05·c5c` (the
declared extra `develop_native` job) and `a17` (develop rows outlived a deleted session); after the fixes
`-- a17_delete_session:: p05_capture_arrival:: cr32_query_plans:: ucn_settings_log::` → 66 passed in the
foreground. `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`, `npm run
typecheck` green; `npm test` 2457/2457 (one unnamed failure on the first run, green on two re-runs; no frontend file
changed).

**Judgment calls.** Thumbnail 640 px long edge (Lanczos3, never enlarged), JPEG quality 90 for both files;
`raw_info` cached in one JSON column; preview size rounding shared through `RawInfo::preview_size` (L6); the switch
lives on `DevelopService` (arrival asks it per photo, the job reads it at start, L9); engine available =
`identity()` answers; `hash_pending` is a `ShadowStart::Wait` (no new error variant) and a public `resolve`
without a hash answers `not_found: hash_pending`; an unchanged render key stores nothing; files written for a key
that went stale before commit are removed; a reused photo id resets its leftover row; the copy row's `updated_at`
is the copy's `created_at`; pinned-on-read looks at the photo's own session's publish items; errors other than
`EngineUnavailable` retry by backoff; `develop_changed` payload `{photo_id}`; L15 patch fields `shadow_previews`
(bool) and `source` (`capture_one`/`native`); L16 a switch-off row ends `done` without an engine call.

**Deviations.** Outside Files: `sqlite/session_delete.rs` (develop rows go with their session; needed by `a17`),
`p05_capture_arrival.rs` (c5c lists the new job, L13), `cr32_clearing.rs` (new `arrival_insert` argument),
`cr32_query_plans.rs` (GROWING + one Start entry for the missing-file check), `p01_storage_identity.rs` (the new
table), `ne2_lane.rs` (`use_stand_in`, L8). Files listed but not changed: `paths.rs`, `test_app.rs`,
`fake_develop.rs`, testkit `lib.rs`, `review.rs`. Tracker actor `opus` (session on Claude Opus 5.5). No red
baseline recorded before the production code.

### 2026-12-20 — review r1 (Claude Opus 5.5, `pipeline-reviewer`): APPROVED_WITH_NOTES
**Verified correct.** Perimeter: `git show --stat abf74b15` = the 29 paths the handoff declares (deviations outside
Files disclosed: `session_delete.rs`, `p05`, `cr32_clearing`, `cr32_query_plans`, `p01`, `ne2_lane`); HEAD differs from
the checkpoint only by the implement handoff and this review's prompt. Checks (reviewer, one at a time):
`cargo test -p psm-testkit --test suite -- native:: p01_storage_identity:: p05_capture_arrival:: cr32_clearing::
cr32_query_plans:: a17_delete_session::` 161/161; `cargo test -p psm-core -p psm-infra -p psm-integrations --lib`
340/20/199; clippy `-D warnings`, `fmt --check`, `npm run typecheck` green; the implementer's full-suite stamp stands.
Production read against every row: PC-1 row in all four creating transactions (`arrival_insert`, `photo_insert_or_get`,
`copy_photo` with the original's source, `bring_back`) and on first read (pinned via a confirmed run's frozen
main/condition lists); `resolve` moves `adjusted_gen` only on a render-key change and queues in the same transaction
(L3); the source reads state at start (L1, L5, L16), the sink commits only for the current key (L2) and deletes the old
files after the commit, never another `uid12` (L7); `EngineUnavailable` fails, other errors retry (L12); the lane's
`job_step` is set and taken under the `serving` lock and job requests are durable, so a step cannot leak to another
row; the switch is read per arrival and per job start without a rebuild (L9, `development` nulled in
`SettingsSetContext`). Tests: each of C1(a)…C8(a) observes its row's outcome at the named boundary and would fail on a
wrong one (C1(a) abort trigger, C2(c)/C5(a)/C6(b) on/off equality with non-empty guards, C4(a) held lane, C7(a) same
name). H1–H8: no external write, RAW only read, no UI automation, kill/restart idempotent (C6(a)), no platform concept
in core, Tauri change is one event arm; H7 grep clean; no bare `cleanup` symbol; registries appended at the end.
Assumptions: none contradicts 10K/10M.
**Notes (backlog).** (1) a photo whose row has no native preview and no job (arrived while no engine was bound, a
copy, bring-back, `photo_insert_or_get`) is never caught up: the start check only looks at rows with `preview_path`
set (L14 vs L12) → NE5/NE6. (2) an undecodable RAW retries its `develop_native` row every 60 s forever (a `raw_info`
call each time) → NE14. (3) the arrival job's payload `gen` is 0 while the first resolve makes `adjusted_gen` 1
(logs only, MC-ND15 §3). (4) the plan's Files list named `paths.rs`, `test_app.rs`, `fake_develop.rs`, testkit
`lib.rs`, `review.rs`; none needed a change.
