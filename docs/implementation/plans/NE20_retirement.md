---
phase: NE20_retirement
title: Retirement — capture roots as a list with an app-owned root for new sessions, and Capture One's provisioning, hooks, folder routing and colour tags out of the path of a native studio
difficulty: high
projection: yes
implementer: default
depends_on: [SC12_beyond_the_edge_editors]
---
# NE20 — Retirement of Capture One from the default path (book `10K` §Migration step 5, M-ND7; `10M` MC-ND14 §3, §5, §6)

**Tracker:** NOT_STARTED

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

## Review log
