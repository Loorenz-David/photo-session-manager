---
plan: NE20_retirement
role: implement
round: 1
state: DONE
date: 2026-12-22
actor: codex (Claude Opus 5.5, pipeline-implementer)
---
# NE20 — Retirement of Capture One from the default path: implement r1

Gate: intention RATIFIED; `SC12_beyond_the_edge_editors` Tracker APPROVED; NE20 Tracker NOT_STARTED; the owner's
confirmation (N18) recorded in the plan. Tree clean at `0fbaa372`. Passed. Amendments v2 (A1–A17) applied over the
earlier plan text.

## What was built
- **Native by default (N18).** `DevelopSettings::default()` reads `native`; a settings file without a `development` key
  develops natively. The test constructors that predate this phase (`new`, `with_fake_document`, `with_fake_shop`,
  `with_camera`, …) write `capture_one` (A1); `TestApp::without_editing()` (A10) writes no `development` key, makes no
  Capture One document, puts exports in the temp folder, uses the direct camera and the fake shop, and sets the fake
  Capture One to fail every call.
- **One predicate (A4).** `services::develop::editing_needed(setting_source, unpinned_capture_one_photos)` = the setting
  says Capture One, or some photo that is not pinned is Capture One-sourced. `DevelopService::editing_needed()` reads it
  live; `capture_one_shown()` is now that call, so Health hides every Capture One entry while it is false.
- **Capture One out of the path while it is false.**
  - Build snapshot `App.editing_needed` (logged `editing.needed …` or `editing.skipped reason=not_needed`) gates the
    open-time start-up thread, `App::startup()`, Health's re-run of the start-up, and Take the camera back's relaunch
    step (A3). If the flag turns true while the app runs, the start-up waits for the next launch (A12).
  - Live checks:
    - Provider events are ignored (`editing.event_ignored`).
    - `MirrorTag` finishes as done, not retried, without a call (A8).
    - A native session, or any session while the flag is false, only moves the filing target. There is no `ensure` and
      no `set_capture_folder` (A7, `capture_one.switch_skipped`).
    - Bring-back's `sync_folder` runs only for a Capture One session while the flag is true (A5).
    - Move photos' `sync_folder` follows the same check.
- **Capture roots as a list (A2, A6).** `arrival::capture_roots(app_root, capture_one_root, needed)` returns
  [app-owned, Capture One], deduplicated. The details:
  - **App-owned root.** It is `capture.root`, default `~/Pictures/Session Manager/Capture`. It is created on first use
    (a filed delivery or an import), never when the app opens.
  - **Capture One root.** It is the value remembered from the last successful inspection (`<data>/capture_one_root`),
    else the document formula. Capture One is never asked for it.
  - **When the Capture One root is listed.** While the flag is false, only while a photo of an item that is not cleared
    has its RAW there.
  - **Scanning and arrival.** Every root is scanned at start and watched. A candidate is a RAW under any root, and it is
    attributed to the root that holds it.
  - **Filing while the flag is false.** These use the app-owned root: the ledger, the camera runtime's capture folder,
    staging (`<root>/.incoming/sdk-<run>`), `.duplicates`, the free-space check and a remote item's new folder.
  - **Existing folders.** A session folder stays in the root that holds it (`StorageLocations::root_holding`). The RAW
    size total counts every root.
- **Setting `capture.root` (A11).** `SettingsService` accepts `{"capture": {"root": <absolute path>}}`. At
  `settings_set`, `check_capture_root` refuses two cases with the new `Error::CaptureRootRefused` (code
  `capture_root_refused`):
  - a folder inside the data directory: "Choose a folder outside Session Manager's own data";
  - a folder the app cannot write to: "Session Manager cannot write to that folder".
  The change applies at the next launch and does not rebuild the App. `settings_get` adds `effective_capture_root`.
- **Settings › Storage › Capture folder.** The line shows the path in effect. **Change…** uses `pickFolder` and makes one
  `saveSettings({capture: {root}})`. A refusal's sentence is shown inline, and the note says "Takes effect the next time
  Session Manager starts." The Tauri DTO gains `capture` and `effective_capture_root`, and the bindings were regenerated.
- **Guide.** README (the six lines), `01_product.md` (Shoot row, Development default, the new "Capture One out of the
  path" paragraph, the standing decisions), `02_architecture.md` (new §Capture One out of the path; start-up, arrival,
  take-back, remote and persistence notes), `03_rules_and_principles.md` (H3 row: NE20), `04_change_impact.md` (new row
  for any Capture One call or capture-root user).

## Tests → criterion rows
| Row | Test | Assertion shape |
|---|---|---|
| NE20·C1 (4 rows, A4) | `crates/core/src/services/develop.rs` › `ne20_editing_needed::{ne20_c1_setting_capture_one_no_photos_is_needed, ne20_c1_setting_native_no_photos_is_not_needed, ne20_c1_native_with_an_unpinned_capture_one_photo_is_needed, ne20_c1_native_with_only_pinned_capture_one_photos_is_not_needed}`; at the store boundary `native/ne20_retirement.rs` › `ne20_c1d_only_pinned_capture_one_photos_keep_capture_one_out` | true; false; true; false. Store level: a pinned Capture One photo → `editing_needed()` false; the same photo set back to following → true |
| Core mechanism `capture_roots` | `crates/core/src/services/arrival.rs` › `ne20_capture_roots::{…both_in_order_app_owned_first, …capture_one_root_left_out_when_not_needed, …equal_roots_listed_once, …unknown_capture_one_root}` | the list and its order; dedup with a trailing `/` |
| NE20·C2(a) | `ne20_c2a_every_step_completes_and_the_provider_is_never_called_from_app_start` (`m_nd7_run`: `without_editing()`, start-up + Health, a pinned Capture One photo, session select, 3 camera deliveries, classify, a Condition change on the pinned photo, framing, export (file `<fk>_03_main.jpg`), publish, 4 days → clear → bring back, Health) | `App.editing_needed` false; the shop holds 3 media; the publish is Done; the pinned photo's mirror-tag jobs are all `done` with ≤ 1 attempt; the fake's recorded operations are **empty from app start** |
| NE20·C2(b) (A9) | `ne20_c2b_health_has_no_capture_one_entry` | after the same run, the Health report has no item with `is_capture_one_code` |
| NE20·C-DEF (A10) | `ne20_cdef_a_fresh_install_is_native_and_never_calls_the_provider` | the settings file has no `development` key; `settings_get` says `native`; a delivered photo is native; publish → 1 media; no provider operation |
| NE20·C3(a) | `ne20_c3a_a_native_sessions_folder_and_delivery_go_under_the_app_owned_root` | `capture.root` = a temp folder outside the data dir; the session folder does not exist before the delivery and is created under that root; the delivery's final path is in it; the photo's canonical `raw_path` is inside the root; no provider operation |
| NE20·C3(b) (A6 order) | `ne20_c3b_the_capture_one_root_stays_listed_and_scanned_without_the_provider` | fixture: one inspection, then a native setting and an app root, then `fail_all`, then restart. `capture_roots()` = [app root, Capture One root]; the scan adds no photo (count unchanged); the old photo is still in its session view, `raw_path` unchanged, RAW hash unchanged; no provider operation |
| NE20·C3(c) | `ne20_c3c_once_every_item_there_is_cleared_only_the_app_owned_root_is_listed` | after the item is cleared and a restart, `capture_roots()` = [app root] |
| NE20·C3(d) (A12) | `ne20_c3d_a_raw_dropped_into_the_capture_one_root_arrives_in_its_session_as_capture_one` | a RAW dropped into the old session's folder in the Capture One root arrives in that session with source `capture_one`; `editing_needed()` is now true; after a Health read, no start-up operation is recorded (`editor_info`, `launch`, `set_captures:`, `set_hook:`, `get_hook:`, `ensure_recipe:`, `front:`) |
| NE20·C4(a) | `ne20_c4a_classifying_a_native_photo_calls_no_colour_tag` | Main → Condition on a native photo: no `mirror_tag`/colour-tag operation |
| NE20·C5(a) | the existing Capture One suites, test files unchanged (A1 pins `capture_one` in the constructors) | the whole `psm-testkit` suite green (3 129 tests, see Stamp) |
| NE20·C5(b) | `ne20_c5b_an_unpinned_capture_one_photo_keeps_the_editing_start_up_and_its_renders` | setting `native` with one unpinned Capture One photo, `restart_with_startup()`: `App.editing_needed` true; the start-up's `document_info` is recorded; `request_initial` issues a render through the provider; Health shows a Capture One entry |
| NE20·C6(a) | `apps/desktop/src/features/settings/__tests__/ne20_capture_folder.test.tsx` (3 tests) | the path in effect is shown; Change… → exactly one `saveSettings({capture: {root}})` and the new path is shown; a rejection with code `capture_root_refused` shows "Choose a folder outside Session Manager's own data" in an alert, the shown path stays, one call; a cancelled picker saves nothing |
| NE20·C6(b) (A11) | `ne20_c6b_the_capture_folder_refused_inside_the_data_directory_or_unwritable` | inside the data dir → `capture_root_refused` + the data sentence, nothing stored; a 0555 folder → `capture_root_refused` + the not-writable sentence, nothing stored; a writable folder → stored, `effective_capture_root` is it, the probe left nothing behind |
| NE20·C7(a) (A13) | `ne20_c7a_a_filed_delivery_is_taken_in_by_the_startup_scan_after_a_restart` | a ledger delivery filed into the app root and not taken in; `kill_and_restart`; the open-time scan takes it in, in its session; no provider operation |
| NE12·C1 update (A1 b) | `native/ne12_source.rs` › `ne12_c1a_a_new_session_takes_the_setting_through_both_paths` | the "missing key" case now expects native (comment names N18) |

## Assumptions
1. **The remembered Capture One root is stored in the file `<data>/capture_one_root`.** Task 2 says the app's
   `settings` table. A6 only says "remembered". The Store port has no key-value accessor, and neither the port nor
   `sqlite/store.rs` is in Files. It is written after each successful inspection (`EditingStartup.remember_root`) and
   read once when the App is built, so a new inspection counts from the next launch.
2. **The start-up log says `editing.needed source=<s> unpinned_capture_one=<bool>`, not `photos=<n>`.** The store
   answers existence only (`unpinned_capture_one_exists`), and A4 keeps `sqlite/develop.rs` untouched.
3. **While the flag is true, the list holds the remembered Capture One root (else the formula), the app root once it
   exists, and the filing root of before.** For the tether adapter, the filing root is the one Capture One reports. So a
   studio that turns Capture One back on still scans the native sessions' folders.
4. **Unassigned follows the setting's source (R-N13).** New session folders use the existing `folder_key`.
5. **Take the camera back skips only the relaunch step (step 5)** while the flag is false. The USB claim works as before.
6. **The not-writable sentence is "Session Manager cannot write to that folder"** (delegated, A14). The check writes a
   probe file and removes it.
7. **The phone's error mapping (`wire.rs`) was not changed.** The phone never sets `capture.root`.
8. **The fake reads its Capture One root from the document formula,** because the real adapter's `inspect_document`
   returns `<document>/Capture`. C3's fixture therefore uses the formula root as the Capture One root, distinct from the
   app root (A6 "distinct paths").

## Deviations
- **Outside Files, each needed by a listed task:**
  - `crates/core/src/error.rs`: the A11 variant and its two sentences.
  - `crates/integrations/src/{session_switch.rs, session_delete.rs}`: pass the develop service to `SessionService`
    (A7).
  - `crates/integrations/src/photo_files.rs`: the Move photos `sync_folder` guard. Task 4's "never called while not
    needed" would otherwise have one hole.
  - `crates/core/src/services/storage.rs`, `storage/{photo_files.rs, session_delete.rs}`,
    `crates/integrations/src/camera/{runtime.rs, direct/take_back.rs}`,
    `crates/integrations/src/editing/capture_one/mirror.rs`: all named by A2, A3 or A8.
  - `crates/testkit/tests/suite/native/ne12_source.rs`: named by A1.
  - `apps/desktop/src-tauri/src/commands/settings.rs` + `apps/desktop/src/services/bindings.ts`: the DTO fields. The
    plan named `src-tauri/src/lib.rs`, which needed no change.
  - `crates/research-tool/src/accept.rs`: its scratch app drives a stand-in Capture One, so it now writes
    `development.source = capture_one`, as A1 does for the test apps. Without that, four `u4_accept` acceptance tests
    waited forever for native previews.
- **Listed but unchanged:** `services/{camera_ledger.rs, photos.rs, review.rs, health.rs}`,
  `mechanisms/{arrival.rs, capture_ledger.rs}` (the list check is in `ArrivalService::candidate`), `src-tauri/src/lib.rs`.
  `editing_needed` lives in `services::develop` (A4), not `domain/develop.rs`.
- **Task 1's "item is not cleared" clause is dropped** (A4; C1 has four rows).

## Files changed
Production:
- `crates/core/src/{domain/develop.rs, error.rs}`
- `crates/core/src/services/{arrival.rs, bring_back.rs, develop.rs, editing_events.rs, editing_startup.rs, remote.rs, sessions.rs, settings.rs, storage.rs, storage/photo_files.rs, storage/session_delete.rs}`
- `crates/infra/src/{paths.rs, settings_file.rs}`
- `crates/integrations/src/{lib.rs, photo_files.rs, session_delete.rs, session_switch.rs, camera/runtime.rs, camera/direct/take_back.rs, editing/capture_one/mirror.rs}`
- `crates/research-tool/src/accept.rs`
- `apps/desktop/src-tauri/src/commands/settings.rs`, `apps/desktop/src/services/bindings.ts` (generated), `apps/desktop/src/features/settings/StorageSection.tsx`

Tests:
- `crates/testkit/src/test_app.rs`
- `crates/testkit/tests/suite/native/{mod.rs, ne12_source.rs, ne20_retirement.rs (new)}`
- `apps/desktop/src/features/settings/__tests__/ne20_capture_folder.test.tsx` (new)

Docs:
- `docs/guide/{README.md, 01_product.md, 02_architecture.md, 03_rules_and_principles.md, 04_change_impact.md}`
- `docs/implementation/plans/NE20_retirement.md` (Tracker line + Review log)

Runtime state the build writes: `<data>/capture_one_root` (one line, after a successful inspection). No probe edits
were made (no mutation regime). `CLAUDE.md` was not edited (see the proposal below).

## Checkpoint SHA
`af347737` — `CHECKPOINT (not approved): NE20 retirement — native by default, Capture One out of the path, capture roots
as a list` (the 37 paths above). This handoff is left for the runner to commit.

## Stamp
The closing gate was run once at the end, one command after another:
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ok (the usual chunk-size warning) |
| `cargo test --workspace --no-fail-fast` | first run: 5 336 passed, 107 failed. Failing files re-run alone: (a) `psm-testkit` suite: 103 failures in the camera/sidecar files (`p45`, `p46`, `p48`, `p50`, `p51b`, `p53`, `p54`, `p55`, `p57`, `p60`, `p63`, `p49`, `ucn_settings_log`). The root was `tools/sidecar/build.sh` failing with "Bad file descriptor" under full parallel load, and every camera test depends on that stub build. Re-run alone: `p45`+`p46` 40/40 green; the other eleven files 118/118 green, with no code change. (b) `psm-research-tool` `u4_accept` 4 failures, a real regression from the default flip, fixed in `accept.rs`; re-run 7/7 green |
| `cargo clippy --workspace --all-targets -- -D warnings` | first run: "items after a test module" in `arrival.rs`, `develop.rs` and `integrations/lib.rs`, from my additions. Modules moved; re-run clean |
| `cargo fmt --all -- --check` | first run: diffs in my files only, formatted with `rustfmt`; re-run clean |
| `cd apps/desktop && npm run typecheck` | clean |
| `npm test` | 387 files, 2 664 tests passed |
After the clippy and fmt moves: `cargo test -p psm-core --lib ne20` 8/8 and `native::ne20_retirement::` 12/12 green.

## Proposed `CLAUDE.md` sentence (owner's file, not edited)
Replace the "Capture One" bullet with:
"- **Capture One:** optional external editor for older sessions (NE20, N18). Native development is the default; Capture
  One (Pro 16.8.6.25 on the dev Mac) is started and addressed only while `editing_needed` holds (the setting says Capture
  One, or an unpinned photo is Capture One-sourced), and then only through its AppleScript dictionary
  (`docs/reference/capture_one_16.8.6.sdef`) via `osascript` from Rust."

## Manual try-out
0. Settings › Development source (Settings › Capture One › Development): choose **Native** if it does not already say
   so. A settings file from before this build may still say Capture One (A16).
1. Quit Capture One. Quit and reopen Session Manager. Capture One must not open. Health shows no Capture One entry. The
   log has `editing.skipped reason=not_needed` (or `editing.needed …` with the reason, if an older unpinned Capture One
   photo is still open).
2. Settings › Storage: "Capture folder" shows `~/Pictures/Session Manager/Capture`. Press Change… and choose a folder
   inside `~/Library/Application Support/com.loorenz.sessionmanager`: the refusal sentence shows. Choose a normal
   folder: it is saved, and the note says it takes effect at the next start. Change it back if you like.
3. Create a session, select it, and shoot three photos with the camera (Wi-Fi or cable). The photos arrive in
   `<capture folder>/<session folder>/`. Capture One is not woken, and Take the camera back does not relaunch it.
4. Classify, frame, export and publish as usual. Everything completes without Capture One.
5. Open an older Capture One session: its photos are still there and open. Its RAWs stay where they were.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. Two things to know, neither blocks:
- On a default install the app-owned capture folder and the Capture One document's `Capture` folder are **the same
  folder** (`~/Pictures/Session Manager/Capture`). The list then holds one root, and native sessions' folders sit beside
  the older ones. Nothing moves.
- Whether cleared items should stop counting toward `editing_needed` is queued in `backlog.md` by the orchestrator
  (A4). It is not decided here.
