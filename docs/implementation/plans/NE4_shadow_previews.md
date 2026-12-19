---
phase: NE4_shadow_previews
title: Native previews beside Capture One's — a develop row for every photo, a durable native render after each arrival at the lowest priority, files named per photo and render key, publish and export untouched
difficulty: high
projection: yes
implementer: default
depends_on: [NE3_apple_engine]
---
# NE4 — Shadow previews (book `10K` §Migration step 1; `10M` MC-ND10 §1, §2, §4, MC-ND9 §4 (staleness), MC-ND15 §3)

**Tracker:** NOT_STARTED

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

## Review log
