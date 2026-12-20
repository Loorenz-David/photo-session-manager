---
plan: NE4_shadow_previews
role: projection
round: 0
verdict: AMENDMENTS_REQUIRED
date: 2026-12-20
actor: opus
---
# Projection of NE4_shadow_previews (round 0)

The plan for the background native previews is sound in what it wants, but it cannot yet be built without the
implementer inventing several important rules. The biggest ones: how a finished background render learns which
recipe it was made from (so the file gets the right name), who asks for a new render after a recipe changes, what
happens while the RAW's fingerprint (hash) is not computed yet, and how the test app stops overriding the real
renderer with its old stand-in. Four of the thirteen test rows cannot be written as worded (two compare things
that always differ between two test apps or cannot fail, one waits on a step that does not run). Nothing here
needs the owner: every item is a paragraph the orchestrator can add to the plan, and the implementer prompt
should be compiled after that.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner: every ledger row is settled by the book (10M) or is a plan or delegation amendment.

## Gate check
- Intention map **RATIFIED** (2026-10-24); `10K`, `10M` RATIFIED 2026-12-19 (N10, N13), amended N14 (not touching NE4).
- `depends_on: [NE3_apple_engine]`: `plans/NE3_apple_engine.md` Tracker line reads APPROVED (2026-12-20).
- No upstream NE4 handoff in `OWNER_DECISIONS_PENDING` (`handoffs/*/` hold no NE4 file).
- Criteria: 8 criteria, 13 rows (≤ 8, flow §9). Gate passes.

## Decision ledger
| # | Decision point (where the artifacts stop determining the next step) | Class | Proposed routing |
|---|---|---|---|
| L1 | **The job's two ends do not carry the render key or the generation.** `DevelopSinkFn = Fn(i64, Finished)` (`crates/integrations/src/develop/jobs.rs:27`); the runtime computes `request.render_key` but never passes it on (`develop/mod.rs` `step`). Task 3 needs `<render12>` for the file name and `g` for `rendered_gen = max(rendered_gen, g)`. Re-reading the row at commit time would name pixels with a key they were not rendered from. | plan gap | Amend Task 3: the source returns the spec **and** `g` (the row's `adjusted_gen` read when the row starts); the sink receives `(photo_id, render_key, g, Finished)`; the file is named from the rendered key. `jobs.rs`/`mod.rs` are already in Files. |
| L2 | **A stale durable result.** MC-ND15 §2: "a finished result whose render key is no longer the photo's current one is discarded, never shown or committed". NE2's runtime always delivers durable results (`deliver = request.durable \|\| …`). The plan does not say what the sink does when the row's `render_key` moved during the render. | plan gap | Amend Task 3: the sink commits only when the rendered key equals the row's current `render_key`; otherwise it writes nothing (or removes its temp files) and the row is `done`; the newer job of L3 renders the current key. |
| L3 | **Who queues a render after a re-resolve.** Task 2 (`resolve`) queues nothing; Task 3 queues only at arrival. C4(a) ("…`resolve`, then `tick`: a new file") and C4(b) ("no job") imply that `resolve` queues when the key changed; C3(a) needs a job for the copy, which never arrives. | plan gap | Amend Task 2: when the render key changed and `shadow_previews` is on (and the row's source is `capture_one`), `resolve` queues one `develop_native` row at `background`, in the same transaction as the counter. |
| L4 | **Where the first resolve runs, and what it does to `adjusted_gen`.** The arrival transaction cannot resolve (`raw_info` and `identity` are engine calls; C2(b) requires no engine call when off). C4(a)'s `adjusted_gen = 2` only holds if the first resolve (render key NULL → value) counts as a change (0 → 1). | plan gap | Amend Tasks 1–3: the arrival transaction writes the row (gens 0) and, when on, the job. The job's source calls `DevelopService::resolve` (one `raw_info`, then cached) and builds the spec from the stored recipe. A first resolve counts as a render-key change (`adjusted_gen` 0 → 1). |
| L5 | **`raw_hash` missing at resolve.** `arrival_insert` stores `raw_hash = NULL` and queues a `hash` job (`crates/infra/src/sqlite/store.rs:4092–4101`). `analysis_key(raw_hash, …)` (`mechanisms/develop.rs:442`) needs it. In the app, the lane thread races the general runner. In `TestApp` the hash happens to run first because `tick` drains `jobs` before `pump`. | plan gap | Amend Task 3: while `photos.raw_hash` is NULL the source fails with a retryable error (code e.g. `hash_pending`), so the row is retried by the backoff; it never resolves with an empty hash. |
| L6 | **The `size` in `analysis_key`.** MC-ND12 §2 `size: [w, h]` is the analysis rendition's size (§1: 2560 on the long edge). The rounding that gives it is `render_size`, private to `psm-integrations` (`develop/mod.rs`). Core's `resolve` needs the same numbers. | plan gap (value determined; placement free) | Amend Task 2: size = `raw_info` scaled to `PREVIEW_LONG_EDGE` with the lane's rounding. Delegate where the shared rounding lives (one function, no second copy). |
| L7 | **Deleting the previous generation when the name has not changed.** C7(a) re-renders under the **same** name, so "deletes the previous generation's files" deletes the file just written. A sweep by `native-` prefix (the `MasterFiles::commit` pattern, `media_store.rs`) would also delete the copy's files in the same folder (C3: the two rows share `<pk2>/<pk>`). | plan gap | Amend Task 3: after the commit, delete the row's **previous** `preview_path` / `thumbnail_path` only when they differ from the new ones; never touch another `uid12`. |
| L8 | **The test app overrides the real handler.** `TestDevelop::new` and `rebind` install stand-in hooks on every `TestApp` and on every restart (`crates/testkit/src/test_app.rs:781, 923`; `testkit/src/develop.rs`). After NE4 these either replace the real hooks (so no NE4 row tests production) or are dead. NE2's tests use the stand-in (`set_spec` / `delivered`, 4 uses in `native/ne2_lane.rs`). | plan gap | Amend Task 3 and Files: each App build installs the real hooks on `bind`; `TestApp` no longer installs the stand-in by default; NE2 rows that need it opt in explicitly. Add `crates/testkit/tests/suite/native/ne2_lane.rs` to Files (edits declared under Deviations). |
| L9 | **The switch takes effect without a rebuild.** A simple save goes through `App::apply_settings` (`crates/integrations/src/lib.rs:696`), which updates `App.settings` and pushes values into services by setters (`prepare_masters.set_enabled`, `export.set_format`). The arrival service (core) keeps the value it was built with, so a saved "off" would not stop renders until restart. | plan gap | Amend Task 5: name the seam (a setter on the arrival service, or the job reads the setting when it starts) and extend C8(a) with the observable outcome (see D-C8a). |
| L10 | **Every place a photo row is created** (the plan's own projection note). Rows are inserted by `arrival_insert` (`store.rs:4043`: arrival, import, quick pictures through `ArrivalService::accept`), `photo_insert_or_get` (`store.rs:4005`: `TestApp::add_photo`, `research-tool` accept, the `manager_live` example), `StoreTx::copy_photo` (`store.rs:2239`: `ReviewService::copy_photos`, history redo `history.rs:916`) and `bring_back` (`store.rs:5170`). Task 1 names arrival only. PC-1 says every photo gets its row in the creating transaction. | plan gap | Amend Task 1: all four write the row in their own transaction. The copy's row: `source` = the original's (MC-ND14 §1), `following`, gens 0; NE6 adds the copying of overrides, `look_id` and `by_hand` (MC-ND9 §2). Also add `crates/core/src/services/review.rs` to Files if a core edit is needed (the SQL is in `store.rs`, already listed). |
| L11 | **A row created on read as `pinned`.** It has no stored `resolved_json`; MC-ND9 §3 says nothing automatic re-resolves a pinned photo, while MC-ND9 §6 renders a pinned photo from its stored recipe. The plan does not say what NE4's `resolve` does with it. | plan gap | Amend Task 2: in NE4, `resolve` leaves a `pinned` row unchanged and queues nothing (NE6 owns pin transitions); the startup check (Task 4) skips pinned rows that have no file. |
| L12 | **No engine on the Mac.** Shadow previews are on by default. With `NoEngine` every arrival leaves a `develop_native` row that fails `EngineUnavailable` and is retried for ever (backoff caps at 60 s, `crates/infra/src/jobs.rs:88`). | plan gap | Amend Task 3: no row is queued while the runtime has no engine (Health `engine` already says so, NE2·C8(b)); a row that meets `EngineUnavailable` ends `failed` (code `engine_unavailable`), not retried. The startup check re-queues once an engine exists. |
| L13 | **Effect on existing tests.** With the default on, every existing test arrival queues a `develop_native` row. `TestApp::file_photo` writes the file name as the RAW's bytes (`test_app.rs:267`), so the fake's `raw_info` fails and the row retries. 22 suite files query `jobs`. | plan gap | Amend the plan's Notes: such failures are declared-addition deviations (master plan §3 Perimeter rule), listed in the handoff. Shadow previews are **not** turned off in `TestApp` by default (rule 10: the default must reach the path). |
| L14 | **Startup check: what counts as missing, and duplicates.** The plan does not say whether a missing thumbnail counts, whether RAW-missing photos, cleared sessions or the off switch are skipped, or whether a second startup queues a second row while one is waiting. | plan gap | Amend Task 4: a row with `preview_path` set whose preview **or** thumbnail is missing, photo not `RawMissing`, session not cleared, not pinned (L11), switch on → one `develop_native` row unless one is already `queued`/`retry` for the photo. |
| L15 | Patch semantics of `development` and the read-only `source`. | free choice | Delegate: fields given replace the stored ones (the `storage` precedent, `services/settings.rs`). `source` accepts only `capture_one` / `native`, is stored, and nothing reads it before NE12. Record under Assumptions. |
| L16 | Switch turned off while a row waits. | free choice | Delegate: a row that starts while the switch is off ends `done` without an engine call. Record under Assumptions. |
| L17 | Thumbnail long edge, JPEG quality, where the camera key and frame size are cached, where the missing-file check lives. | free choice (already delegated) | Keep the plan's delegation. A new `photo_develop` column is a registry change (master plan §4.4 is "exact"): name it in the handoff so the coordinator folds it into §4.4. |

## Criteria decidability (two questions per row: can the test be written now with one exact outcome; can the fixture be produced)
Producibility (rule 17): no row's fixture is owned by an outside dependency. The engine, analysis and Capture One are
in-repo fakes (`testkit/src/fake_develop.rs`, `fake_capture_one.rs`), and the Apple classes are not used here. The
second question is answered against those fakes.

| Row | Writable now? | Finding / amendment |
|---|---|---|
| C1(a) | **no** (fixture) | "A failed arrival leaves neither row" names no failure. `arrival_insert` is one SQLite transaction in infra with no fault seam. Amend the input: the test installs, through its own connection, a trigger `BEFORE INSERT ON photo_develop … RAISE(ABORT)`; outcome: the arrival returns an error, `photos` has no row for the RAW, `photo_develop` is empty. With L10 the same fixture serves every creation path. |
| C1(b) | yes | Fixture: `TestApp::with_fake_shop`, `PublishService::confirm`. `frozen_main`/`frozen_condition` hold photo ids (`domain/publish.rs:280`). The row is deleted by raw SQL. Exact outcomes are given. |
| C2(a) | **no** (boundary) | "The lane request's purpose was `background`": `LaneRequest` is internal and the fake engine records only `RenderPurpose` (`fake_develop.rs:227`). Amend: "the `develop_native` job row's payload has `lane_purpose = "background"`". Also name the arrival of a `SyntheticScene` RAW: write the scene into the session's capture folder and call `arrival.watcher_event` / `import`. `file_photo` writes no scene. |
| C2(b) | yes | "No engine call" = `fake_engine.calls()` empty (`raw_info` is not recorded; that is consistent with L4). |
| C2(c) | **no** (always differs) | Two `TestApp`s have different temp roots. The fake's operations embed absolute paths (`listed:{raw}`, `set_captures:{path}`, `sync_folder:{folder}`, `fake_capture_one.rs:305, 710, 760`), and `adjusted_preview_path` and job `target`s are absolute. Amend: compare after replacing each app's root with a placeholder; job rows compared on `(kind, status, attempts, payload, relativised target)`, `develop_native` excluded. |
| C3(a) | **no** (steps) | The copy never arrives, so nothing renders it (L3, L10). Amend the input: copy → set the target session's layer → `resolve` both → `tick`. Add to the outcome: **both files exist after both renders** (guards the L7 sweep). |
| C4(a) | **no** ("never before it") | Not observable through `tick` (the render and commit happen inside one `pump`). Amend: lane thread started (`start_lane`), `fake_engine.hold()`: while held, the old file exists and `preview_path` is the old one; after `release`, the new file exists and the old one is gone. `adjusted_gen = 2` needs L4. |
| C4(b) | yes, after L3 | — |
| C5(a) | yes | The fake's job ids are counters (`fake_capture_one.rs:933`), so the two apps' Capture One outputs are byte-equal. Compare by file name and bytes, not absolute paths. |
| C6(a) | yes | `kill_and_restart` = `run_startup = false`, so no lane thread and `tick` pumps. Needs L8 (real hooks after `restart`). |
| C6(b) | **no** (one clause) | `fail_next` fails the next `develop` (`fake_develop.rs:266`); `backoff(1)` = 1 s, so `tick(≥ 1000)`. "The photo's Capture One preview flow is unaffected meanwhile" has no exact outcome. Amend: after the hook, `adjusted_preview_path` and `raw_state.rendered_gen` equal those of the same arrival with shadow previews off. |
| C7(a) | **no** ("after `tick`") | `restart_with_startup` starts the lane thread (`lib.rs:928` `if run_startup { start_lane() }`), so `pump` (and `tick`'s pump) is a no-op. Amend: "the file exists again once the lane has served the row (wait, as NE2·C8(a) does)". Needs L7 (same name not deleted) and L14. |
| C8(a) | **no** (cannot fail) | `TestApp` never starts the lane, so `warm_ups()` is 0. A rebuild keeps `Lanes.develop` and only `bind`s (no `set_engine`, no re-warm), so the count is 1 with or without a rebuild. Amend: assert `prepare` returns `PreparedSettings::Simple`, and after `apply_settings` a new arrival queues no `develop_native` row (L9; rule 10). |

## Trace verification
Every row's trace cell resolves to text that supports it (PC-1, PC-2, MC-ND9 §4, MC-ND10 §1/§2/§4, MC-ND14 §1,
MC-ND15 §1/§3/§5, R-N2, 10F rule 2, H4, 10K ND12). The claimed ledger entry M-ND10 is served by C2(a) and C3(a).
M-ND6 is declared unmeasured here (plan Notes), consistent with master plan §10. Note: MC-ND15 §3's list of durable
purposes does not name `background`, but master plan §4.6 makes `develop_native` durable (H4), so C6's trace holds
through H4.

## Reality checks
- Files: every path exists except the two marked new (`crates/core/src/services/develop.rs`,
  `crates/testkit/tests/suite/native/ne4_shadow.rs`). L8 adds `native/ne2_lane.rs`. `crates/infra/src/paths.rs` likely
  needs no change (`previews/` exists already); listing it is harmless.
- Read-first citation: `PreviewService::check_missing_files` (`services/previews.rs:169–231`) checks for **missing RAWs**
  and sets `RawMissing`, not missing previews. It is a placement precedent for Task 4 (called from `on_startup`,
  `previews.rs:803`), not a pattern for the check itself.
- "`ports/store.rs` (the transaction hook the row needs)" is ambiguous: `arrival_insert` owns its transaction in infra
  (`store.rs:4043`), so the row can be written there directly. Only `StoreTx::copy_photo` runs inside a core-driven
  transaction.
- NE2/NE3 outputs verified in code: `DevelopStore::enqueue_develop_job` (payload `{photo_id, lane_purpose, gen}`),
  `DevelopRuntime::set_develop_job_hooks`, `claim_jobs` (`develop_native` only), the general runner's
  `excluding_kinds` (`lib.rs:1117`), `render_key` / `spec_render_key` / `analysis_key` / `camera_key`,
  `ensure_develop_tables` (no `photo_develop` yet), `FakeDevelopEngine::{calls, fail_next, hold, warm_ups}`,
  `TestApp::{kill_and_restart, restart_with_startup}`. `DevelopChanged` / `develop_changed` do not exist yet
  (append, as planned).
- `development` is not yet accepted by `SettingsService::set` (`services/settings.rs:32–60`) nor listed among the
  keys that never rebuild (`lib.rs:384–399`); both edits are in the Files list.

## Write perimeter of this session
One file written: this handoff. No plan, intention, code or tracker edited; nothing committed.
