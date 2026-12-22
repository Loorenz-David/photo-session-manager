---
phase: NE20_retirement
title: Retirement — capture roots as a list with an app-owned root for new sessions, and Capture One's provisioning, hooks, folder routing and colour tags out of the path of a native studio
difficulty: high
projection: done (r0 2026-12-22 AMENDMENTS_REQUIRED; L1–L17 folded as Amendments v2; no new round)
implementer: default
depends_on: [SC12_beyond_the_edge_editors]
---
# NE20 — Retirement of Capture One from the default path (book `10K` §Migration step 5, M-ND7; `10M` MC-ND14 §3, §5, §6)

**Tracker:** APPROVED (2026-12-22, opus, review r1 APPROVED_WITH_NOTES: perimeter = the 37 declared paths (`af347737`); ne20 12/12, ne12_source 15/15, core ne20 8/8, settings UI 490/490, clippy, fmt, typecheck green; implementer full-suite stamp stands (known sidecar load flake); every row has a boundary test that fails on a wrong outcome; H1–H8 hold; 5 backlog notes)

(This line is the phase's tracker row. Sessions change only this line of this file. Gates: the Tracker line of
`plans/SC12_beyond_the_edge_editors.md` reads APPROVED; **and** the orchestrator has confirmed with the owner that
native is their default (`development.source = native` in daily use). **Confirmed by the owner 2026-12-21 (N18):**
native from the start, Capture One not kept; this phase runs right after SC12.)

## Goal
With native as the source, the app runs without Capture One installed: new session folders go to an app-owned capture
root, the Capture One root stays scanned while photos still live there, and nothing in start-up, session selection,
arrival, classification, export or publish calls the editing provider unless a photo that is not pinned is still
Capture One-sourced.
**Not here:** deleting the Capture One adapter's code or its tests (10K: "later deleted"); converting Capture
One-sourced photos (the person's Develop natively does that, NE15).

## Read first
`docs/process/flow.md` §4, §4A, §6 · `master_plan_native.md` §3, §4.7, **§5 PC-8** · book `10K` §Migration step 5,
M-ND7, H3 as rewritten · book `10M` **MC-ND14 §3, §5, §6** · book `05A` MC-1, MC-2 (the startup scan; canonical paths) ·
book `10E` (the direct camera adapter delivers into the capture root) · `crates/core/src/services/{arrival.rs
(`with_capture_root`, `capture_root`, `scan`), sessions.rs (the `ensure` and `set_capture_folder` steps),
editing_startup.rs, editing_events.rs, camera_ledger.rs (`capture_root`), bring_back.rs, photos.rs, remote.rs, review.rs
(`mirror_tag` callers), health.rs}`, `crates/integrations/src/lib.rs` (where the capture root source and the editing
start-up are wired), `apps/desktop/src/features/settings/StorageSection.tsx`.

## Files expected to change
`crates/core/src/services/{arrival.rs, sessions.rs, editing_startup.rs, editing_events.rs, camera_ledger.rs,
bring_back.rs, photos.rs, remote.rs, review.rs, health.rs, develop.rs}`, `crates/core/src/domain/develop.rs`
(`editing_needed`), `crates/infra/src/settings_file.rs` (`capture.root`), `crates/core/src/services/settings.rs`,
`crates/infra/src/paths.rs`, `crates/integrations/src/lib.rs`, `apps/desktop/src-tauri/src/lib.rs`,
`apps/desktop/src/features/settings/StorageSection.tsx`,
`apps/desktop/src/features/settings/__tests__/ne20_capture_folder.test.tsx` (new),
`crates/testkit/src/test_app.rs` (`TestApp::without_editing()`: the provider fails every call),
`crates/testkit/tests/suite/native/{mod.rs, ne20_retirement.rs}`, `docs/guide/README.md` (the six lines),
`docs/guide/01_product.md`, `docs/guide/02_architecture.md`, `docs/guide/03_rules_and_principles.md`,
`docs/guide/04_change_impact.md`.

## Core mechanisms (the only functions that may have unit tests)
`services::develop::editing_needed(setting_source, unpinned_capture_one_photos) -> bool`; `arrival::capture_roots(…)
-> Vec<PathBuf>` (the list and its order).

## Tasks (in order)
1. `editing_needed` = `development.source == capture_one` ∨ some photo that is not pinned (and whose item is not
   cleared) is Capture One-sourced. It is read at start-up and after each change that can flip it.
2. Capture roots as a list (MC-ND14 §6): `[app-owned root (`capture.root`, default `~/Pictures/Session
   Manager/Capture`, created on first use), the Capture One document's capture root]`. New session folders are created
   under the app-owned root when the session is native; the startup scan and the watcher cover every root of the list;
   the Capture One root is in the list only while a photo that is not cleared has its RAW there (and is read without
   the provider: its path is remembered in the app's `settings` table from the last successful inspection). Paths stay
   canonical (MC-1); a RAW is never moved between roots (H2).
3. The direct camera adapter's deliveries for a native session go into that session's folder under the app-owned root
   (`LedgerService.capture_root`).
4. While `editing_needed` is false: `EditingStartup::run` is not run (no launch, provisioning, hook install or document
   check); session creation and selection skip the `ensure` and `set_capture_folder` steps; `mirror_tag` is not called
   for native photos at any time (MC-ND14 §3) and not at all in this state; provider events are ignored; Health shows no
   Capture One entry (MC-ND14 §5).
5. While it is true, everything behaves as before this phase for Capture One-sourced sessions and photos.
6. Settings › Storage: "Capture folder" (the app-owned root) with Change… (a folder picker; existing sessions keep their
   folders; refused when the folder is inside the app's data directory or not writable).
7. Guide: Capture One is an optional external editor for old sessions. (`CLAUDE.md`'s Capture One bullet is the
   owner's file: the session proposes the new sentence in its handoff and does not edit it.)

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| NE20·C1 | `editing_needed` (unit), one test per row | setting `capture_one`, no photos; setting `native`, no photos; `native` with one unpinned Capture One photo; `native` with only pinned Capture One photos; `native` with an unpinned Capture One photo whose item is cleared | true; false; true; false; false | MC-ND14 §5, 10K §Migration step 5 |
| NE20·C2(a) | `TestApp::without_editing()` with setting `native`: app start, create and select a session, three arrivals through the camera adapter, classify, frame, export, publish (`with_fake_shop`) | the provider fails every call | every step completes; the shop holds the images; the provider's recorded operation list is **empty from app start** | MC-ND14 invariant, M-ND7, M-ND14 |
| NE20·C2(b) | the same run | — | Health has no Capture One entry and no `editing` warning; no hook file is installed | MC-ND14 §5 |
| NE20·C3(a) | session creation | a native session; setting `capture.root` = a temp folder | its folder is created under that root; the camera delivery lands in it; the photo's canonical path is inside it | MC-ND14 §6, 05A MC-1 |
| NE20·C3(b) | `capture_roots` + the startup scan | an older Capture One session with one RAW (not cleared) in the Capture One root, the provider failing | the list holds both roots; the scan finds no new photo and loses none; the old photo still opens (Original) and its RAW is untouched | MC-ND14 §6, 05A MC-2, H2 |
| NE20·C3(c) | same | every item with RAWs in the Capture One root is cleared | the list holds the app-owned root only | MC-ND14 §6 |
| NE20·C3(d) | a RAW dropped into the Capture One root by another program while it is still scanned | — | it arrives as today (Unassigned or its session by folder), with the source of MC-ND14 §1 | MC-ND14 §1, §6 |
| NE20·C4(a) | `ReviewService::classify` on a native photo, provider recording | Main → Condition | no `mirror_tag` call | MC-ND14 §3 |
| NE20·C5(a) | the existing Capture One suites (unchanged test files) with setting `capture_one` | — | pass unchanged: provisioning, hooks, folder routing, renders and colour tags behave as before | 10K ND12, MC-ND14 |
| NE20·C5(b) | setting `native` with one unpinned Capture One photo left, `TestApp::with_fake_document` | app start and a render of that photo | start-up runs the editing start-up; the photo renders through the provider; Health shows Capture One | MC-ND14 §4–§5 |
| NE20·C6(a) | Settings › Storage (DOM) + `settings_set` | the capture folder shown; Change… to a writable folder; to a folder inside the data directory | the current path; one `settingsSet({capture: {root: …}})`; refused with "Choose a folder outside Session Manager's own data" and nothing saved | PC-8, MC-ND14 §6 |
| NE20·C7(a) | `TestApp::kill_and_restart` in the C2(a) configuration, mid-arrival | — | the arrival completes after the restart with no provider call (the startup scan covers the app-owned root) | 05A MC-2, H4 |

## Delegated choices (decide the smallest option; record under Assumptions)
- A session folder's name under the app-owned root (the existing naming of session folders).
- Where the last known Capture One capture root is remembered.
- Whether `editing_needed` flipping to true while the app runs starts the editing start-up at once or at the next launch
  (at once is safer for a Develop-with-Capture-One switch; record the choice).

## Manual try-out (owner; the real test is two working weeks)
1. Quit Capture One. Start Session Manager: no Capture One window opens and Health does not mention it.
2. Settings › Storage shows the **Capture folder**. Leave the default.
3. Create a session, shoot an item with the camera connected to Session Manager, frame, publish. Capture One stays
   closed.
4. Open an old session from before the switch: its photos are still there. A published one shows as before; to change
   it, use **Develop natively** on it.
5. Work this way for two weeks. If nothing needed Capture One for a routine item, the retirement holds (M-ND7), and the
   Capture One licence is no longer needed for Session Manager.

## Guide files
`docs/guide/README.md`, `docs/guide/01_product.md`, `docs/guide/02_architecture.md` (capture roots; `editing_needed`),
`docs/guide/03_rules_and_principles.md` (H3 as rewritten), `docs/guide/04_change_impact.md`.

## Notes
- **Tethering:** with Capture One out of the path, photos reach the app through the direct camera connection (10E) or
  by import. A studio that still tethers through Capture One keeps `development.source = capture_one` or leaves this
  phase unrun; the projection checks this reading against 10E and reports if the owner's camera path still depends on
  Capture One's capture folder.
- Projection: every `editing.` call site in `crates/core/src/services` (`grep -rn "editing\." crates/core/src/services`)
  is either inside a Capture One-sourced photo's path or behind `editing_needed`; a call site with neither is a finding.
- C2(a) is M-ND7's behaviour test in its final form (NE13·C7 recorded operations from session selection on; this one
  from app start). The two production weeks are operational.

## Orchestrator note (2026-12-21, owner N18; binds this plan)
- **Native is the default source.** `DevelopSettings::default()` gives `development.source = native` (a settings file
  without the key reads native; one that says `capture_one` keeps it until the person switches). New installs therefore
  never launch Capture One. Add row **NE20·C-DEF:** a fresh `TestApp::without_editing()` with no settings file creates
  a session, receives a RAW and publishes it with the provider never called, and Settings reads `native`.
- The "two working weeks" of the manual try-out become the owner's test sessions; nothing else changes in the tasks.
- Clean-up logging (SC6/SC7 notes) applies here too: `tracing::info!(target: "psm::develop", "editing.skipped reason=not_needed")`
  once at start-up when `editing_needed` is false, and `editing.needed photos=<n>` when it is true, so a log shows why
  Capture One was or was not started.

## Amendments v2 (projection r0, 2026-12-22; orchestrator; these win over the text above where they differ)
Source: `handoffs/reviewer/handoff_NE20_retirement_projection_r0.md`. Line numbers there are the evidence; read them.

- **A1 (L1) The default flip and the old suites.** (a) The existing `TestApp` constructors (`new`, `with_fake_document`,
  `with_fake_shop`, `with_camera`, and any other that predates this phase) write `development.source = "capture_one"` into
  the settings file they create, because those suites were written for Capture One. `without_editing()` writes no `development`
  key. That makes C5(a) "unchanged test files, setting `capture_one`" true. (b) `crates/testkit/tests/suite/native/ne12_source.rs`
  joins Files. NE12·C1's "missing key → capture_one" case is superseded by N18 and becomes "missing → native", with a comment
  naming N18. Check `ne12_c8a_default_arrival…` the same way. (c) The master plan §4.7 is already updated (default native).
  Fix the stale comment at `settings_file.rs:64`.
- **A2 (L2) The direct camera's root.** Files gain `crates/integrations/src/camera/runtime.rs`,
  `crates/integrations/src/camera/direct/take_back.rs`, `crates/core/src/services/storage.rs`,
  `crates/core/src/services/storage/{photo_files.rs, session_delete.rs}`, `crates/core/src/mechanisms/{arrival.rs, capture_ledger.rs}`,
  `crates/integrations/src/lib.rs`. Rule: while `editing_needed` is false, the runtime's capture root and the arrival root are the
  app-owned root (`capture.root`). The `document_present` gate is replaced by "the root exists or can be created". Staging is
  `<that root>/.incoming/sdk-<run>`, on the same volume as the destination, so the ledger's rename never crosses devices.
  `StorageLocations.capture_root`, `.duplicates` and the free-space check use the app-owned root while `editing_needed` is false;
  while it is true they behave as today. Arrival attribution (`is_candidate`) takes the list from `capture_roots`, not one root.
  `without_editing()` creates **no** Capture One document folder and no `.cosessiondb`. That is now part of C2(a)'s Input, so the
  row can fail.
- **A3 (L3) Start-up must run in the rows.** `without_editing()` opens with `run_startup = true`. C5(b) uses
  `restart_with_startup()`. Task 4's callers of `EditingStartup`, each following `editing_needed`: `App::startup()`, the open-time
  spawn in `lib.rs`, `App::health_check` (Health re-runs it today: it must not while the flag is false), and Take the camera back
  (`take_back.rs`, which skips the Capture One launch while the flag is false).
- **A4 (L4, L5) One predicate, the book's wording.** `editing_needed` lives in `services::develop`, and `DevelopService::capture_one_shown`
  becomes a call of it (one predicate). The **"item is not cleared" clause is dropped**: the book (MC-ND14 §5) says "some photo
  that is not pinned is Capture One-sourced", and nothing more. C1 row 5 is deleted, leaving C1 with four rows.
  `crates/infra/src/sqlite/develop.rs` is not touched. (Whether cleared items should stop counting is queued in `backlog.md` for
  the owner.)
- **A5 (L6) Bring-back and remote.** Brought-back pictures go into the root that already holds the item's folder, or the app-owned
  root for a new item. `editing.sync_folder` runs only for a Capture One-sourced session while `editing_needed` is true. `remote.rs`'s
  `capture_root` follows the same rule as A2. No new row: C2(a)'s empty provider list covers it, so C2(a)'s flow includes one
  bring-back of a native item.
- **A6 (L7) The Capture One root.** It is the remembered value of the last successful inspection, with a fallback to the document
  formula `canon(<document>/Capture)`. It is never computed by calling the provider. `capture_roots(app_root, c1_root, c1_needed)`
  dedupes by canonical path (05A MC-1) and keeps the order [app-owned, Capture One]. C3(b)'s fixture uses distinct paths, in this
  order: one successful inspection, then `fail_all`, then restart.
- **A7 (L8) Sessions.** Activating or deactivating a **native** session never calls the editing provider. That holds even while
  `editing_needed` is true (MC-ND14 §3's spirit). Unassigned deliveries follow the setting's source (R-N13): the app-owned root
  when native. A Capture One-sourced session behaves as today. Recorded reading: new session folders go under the app-owned root
  when the session is native, and MC-ND14 §6's silence is read this way, consistent with Task 5 and the Tethering note.
- **A8 (L9) Colour tags of pinned Capture One photos.** `crates/integrations/src/editing/capture_one/mirror.rs` joins Files.
  `MirrorTag::run` finishes without a provider call while `editing_needed` is false, and the job is done, not retried. C2(a)'s
  flow includes one pinned Capture One photo whose review changes, so the clause is observed.
- **A9 (L10) C2(b) reworded:** "Health has no item for which `is_capture_one_code` is true (`health.rs:92`)". The hook clause is
  dropped: C2(a)'s empty provider list already covers `set_hook`, and `hooks::compile_all` (osacompile, not Capture One) may stay.
- **A10 (L11) `TestApp::without_editing()`** = the camera sidecar (direct camera) + the fake shop + scripting `fail_all` + no
  Capture One document + export folder in the temp dir + camera ports 0, written to the settings file without a `development`
  key. C-DEF reads "no `development` key in the settings file", not "no settings file".
- **A11 (L12) `capture.root`.** It is added to `settings_file.rs::Settings` and to `SettingsService::set`'s accepted keys. The
  refusal is a backend rule at `settings_set`. It needs a new `Error` variant appended (`CaptureRootRefused`, code
  `capture_root_refused`) whose text is the row's sentence for the data-directory case. The not-writable text is delegated
  (plain, one sentence). A change applies **at the next launch**, and the Settings line says so ("Takes effect the next time
  Session Manager starts."). Add Rust row **NE20·C6(b)**: `settings_set` with a root inside the app data directory → that error;
  with an unwritable path → refused; with a writable temp path → stored. The DOM half of C6(a) asserts the path shown, one
  `settingsSet({capture:{root}})`, and the error text shown when the mocked call rejects with code `capture_root_refused`.
  Picker: the existing `pickFolder`.
- **A12 (L13) C3(d)'s exact outcome:** one photo row in session S (or in Unassigned) with source `capture_one` (or the setting's
  source for Unassigned). The editing start-up does **not** run at once; it runs at the next launch (the delegated choice, decided
  here: smallest). The row asserts that no start-up call was recorded.
- **A13 (L14) C7(a) "mid-arrival":** a delivery filed by the ledger into the app-owned root (final path, `file_photo`) and not yet
  taken in, then `kill_and_restart` (`run_startup = false`; the path under test is the open-time `arrival.scan()`).
  `TestApp::file_photo` stages under the app-owned root when the app was built with `without_editing()`.
- **A14 (L15) Delegated as well:** the not-writable text. The `.duplicates`, staging and live-versus-next-launch choices are
  decided in A2 and A11.
- **A15 (L16)** `10M` MC-ND14 §1 now carries the N18 pointer (changelog N18a). No semantic change.
- **A16 (L17) Manual try-out step 0:** "Settings › Development source: choose **Native** if it does not already say so. A settings
  file from before this build may still say Capture One." The narrative's "Choices made for you" must say this.
- **A17 Criteria count:** 12 rows + C-DEF + C6(b) = 14, which is above flow §9's 8. The phase is kept whole on purpose: splitting
  it leaves a build where native is the default but the camera still needs Capture One's folder (A2), and that build loses shots.
  This is recorded as the reason.

## Review log

- 2026-12-22 implement r1 (codex actor; Claude Opus 5.5, pipeline-implementer), **IMPLEMENTED**. Built: N18's default
  (`DevelopSettings::default()` = native; the old `TestApp` constructors write `capture_one`, `without_editing()` writes no
  key, A1/A10); `services::develop::editing_needed` (A4, four rows) as one predicate behind `capture_one_shown`; the build
  snapshot `App.editing_needed` gating the open-time start-up, `App::startup`, Health's re-run and Take the camera back's
  relaunch (A3, A12); live checks for provider events, `MirrorTag` (done, not retried; A8), session switches (a native
  session never switches; A7), bring-back's `sync_folder` (A5) and Move photos' `sync_folder`; capture roots as a list
  (`arrival::capture_roots`, A6) scanned and watched, the Capture One root remembered from the last inspection, the
  app-owned root created on first use and used for filing, staging, `.duplicates`, free space and new remote folders (A2);
  `capture.root` with `CaptureRootRefused` (A11); Settings › Storage › Capture folder; guide pages. Assumptions: the
  remembered Capture One root is the file `<data>/capture_one_root` (Task 2 said the `settings` table; the Store port has
  no key-value accessor and is not in Files); `editing.needed source=… unpinned_capture_one=<bool>` instead of
  `photos=<n>` (the store answers existence only, A4 keeps `sqlite/develop.rs` untouched); the not-writable sentence
  "Session Manager cannot write to that folder"; Unassigned follows the setting's source. Deviations (outside Files, each
  needed): `crates/core/src/error.rs` (the A11 variant), `integrations/{session_switch.rs, session_delete.rs}` (pass the
  develop service), `integrations/photo_files.rs` (the Move photos guard), `research-tool/src/accept.rs` (its scratch app
  pins `capture_one` like A1, else four acceptance tests wait for native previews), `src-tauri/commands/settings.rs` +
  bindings (the DTO fields). Handoff: `handoffs/implementer/handoff_NE20_retirement_implement_r1.md`.

- 2026-12-22 review r1 (opus, pipeline-reviewer), **APPROVED_WITH_NOTES**. Gate: Tracker IMPLEMENTED, `af347737` in the
  log. Perimeter: `git show --stat af347737` = the handoff's 37 paths exactly (deviations outside Files each disclosed
  and each needed: `error.rs`, `session_switch.rs`/`session_delete.rs`, `photo_files.rs`, `accept.rs`, the Tauri DTO +
  bindings). Checks (reviewer run, code tree = `af347737`): `native::ne20_retirement::` 12/12, `native::ne12_source::`
  15/15, `psm-core --lib ne20` 8/8, clippy `-D warnings` clean, fmt clean, typecheck clean, `vitest src/features/settings`
  490/490; the implementer's full-suite stamp stands (first-run failures = the known sidecar "Bad file descriptor" load
  family, re-run green; `u4_accept` fixed in `accept.rs`). Verified by reading: `editing_needed` is one predicate behind
  `capture_one_shown` (A4); the build snapshot gates the open-time start-up, `App::startup`, Health's re-run and Take
  back's step 5 (A3, A12); events, `MirrorTag` (done, no retry), session switches (A7), bring-back and Move photos'
  `sync_folder` (A5) ask live; native photos never enqueue a colour tag (`enqueue_mirror_tag` `is_native`); capture roots
  [app-owned, Capture One] deduped canonical, the Capture One root listed only while a non-cleared session holds a RAW
  there, read from `<data>/capture_one_root` or the formula, never the provider (A6); the camera runtime, staging
  (`<root>/.incoming/sdk-<run>`), `.duplicates`, free space and remote folders use the app-owned root while not needed
  (A2); existing folders stay in the root that holds them (H2); `capture.root` refused in the data dir / unwritable with
  `capture_root_refused` before anything is saved (A11); default `native` (N18) with the old constructors pinned to
  `capture_one` (A1). Each row's test observes its outcome at its boundary and fails on a wrong one (C2(a) on any start-up,
  switch or Health call and on a retried colour tag; C3(b)/(c) on the list; C6(b) on code + sentence + stored file).
  H1–H8 hold (no RAW moved; no new Capture One concept in core beyond NE4's `DevelopSource`; logic in services). No
  assumption contradicts the book; assumption 3 (app-owned root only while not needed) follows A2 but is narrower than
  MC-ND14 §6, recorded as note 2. Notes (backlog, NE20 reviewer r1): fake `check_id` hides calls under `fail_all`;
  app-owned root vs book while needed; C3(b) "opens (Original)" not observed; `deactivate` with tether + native; roots
  query cost. Handoff: `handoffs/reviewer/handoff_NE20_retirement_review_r1.md`.
