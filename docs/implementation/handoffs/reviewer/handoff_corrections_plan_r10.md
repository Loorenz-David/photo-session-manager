---
plan: corrections
role: plan
round: 10
state: DONE
date: 2026-12-01
actor: pipeline-planner (Claude Opus 5.5)
---
# Handoff — corrections track, plan round 10: milestone CR18 (changelog D29; book 11 "Updating to a new version")

**Summary.**
- **Gate.** Passed. The intention map reads **RATIFIED** (2026-10-24); D29's book entries are committed (`3a990c78`,
  "intention D29 …": book 11 "Updating to a new version" decisions 1–4, changelog D29). CR17's Tracker line reads APPROVED
  (2026-12-01); every CR1–CR17 Tracker line reads APPROVED. Worktree clean at `3a990c78` before this session.
- **What can hold up quit today, verified** (each with `file:line` in the plan's "What planning found"): the exit hook
  runs on the main thread with no overall bound — (1) `AppState::handles`' read lock can wait behind a settings save's
  `App::reopen`, which joins five background threads without a bound; (2) `CameraRuntime::shutdown` takes the
  `supervisor` mutex, held by the tick thread across the helper copy's `codesign` (no timeout) and across restarts;
  (3) the FTP receiver's tokio runtime is dropped without `shutdown_timeout` (waits for blocking tasks); (4) `kill` +
  `wait()` after the 3 s grace has no bound; (5) the phone server's stop can wait 5 s behind a `restart`. Also found:
  **no code logs a quit, and the log's `WorkerGuard` is never dropped** (a local of `run()`; Tauri's run does not return
  on macOS), so the last lines are lost — "no exit line" in the work Mac's log proves nothing either way; QT3 fixes it.
- **The helper** queues `quit` at stdin's end but acts on it only after the current SDK step, then releases the SDK with
  no bound; SIGTERM only sets a flag. **Leftovers:** the helper is always `<data>/camera/sony/<ver>/camera-sidecar`
  started by full path, so its first argument identifies it; the frame socket's stale file is already removed; nothing
  else of an earlier run blocks a start. **Signing:** ad hoc today (`"signingIdentity": "-"`); the keychain's access lists
  name the app by its designated requirement (ad hoc = code hash, new every build; certificate = identifier +
  certificate leaf, stable); the helper never touches the keychain (credentials on stdin), so its ad hoc re-sign does not
  matter there. Tauri CLI 2.12.4's `--config` merge (checked with `--help`) carries the identity without editing
  `tauri.conf.json`.
- **Milestone.** One, three units, counted with `grep` on `^| CR18·C<k>(<row>)`:

  | Milestone | Unit | What | Criteria | Rows |
  |---|---|---|---|---|
  | `CR18_smooth_updates` | U1 | quitting always finishes: hard deadline, stops side by side, `app.quit` line and log flush, TERM = ⌘Q (QT1–QT5) | 4 | 6 |
  | | U2 | the helper ends within 2 s of its input closing; `version` names its build; leftovers ended at start, nothing else (HE1–HE2, LO1–LO3) | 2 | 5 |
  | | U3 | the installer, the release command (`--dry-run`, `--package`), the local signing identity (IN1–IN8, RS1–RS4, SG1–SG3) | 2 | 10 |
  | **Total** | | | **8** | **21** |
- **Settings.** `depends_on: [CR17_shop_values_review_and_writer]`, `difficulty: high`, `projection: no` (reason in
  master plan §3 v10: every row's observable is ours; the OS tools' shapes are held by starting the suite's fakes through
  the same OS calls, and no row asserts a tool, the keychain or signing). Implementer Claude (`PSM_IMPLEMENTER=claude`, no
  `implementer:` key). U2 changes the helper: the work-Mac build after CR18 is made with `tools/release/release.sh --sdk`.
- **Totals after v10** (recounted over all plan files): 18 milestones, 60 units, 245 criteria, 711 rows.
- **Not touched.** Code and book are untouched. Nothing is committed.
- **Limits of this session.** The work Mac's log was not available here (the orchestrator's reading is used as given).
  One process-listing check could not be run (permission denied for an ad hoc shell experiment); LO1 therefore matches on
  the path the process was started by (its first argument), which is ours by construction and does not depend on how
  `ps` resolves links.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner. Book 11 decisions 1–4 settle the behaviour. Readings beyond the book's words are recorded in
master plan §8 (v10) for the narrative, not as cards: quit gets 4 s clean and ends by 6 s; the installer asks with the
standard terminate signal (an Apple Event would add a "Terminal wants to control Session Manager" question), so the
first install over today's version ends it at once (safe by H4); the installer copies first, then asks; the installer's
first open may need "Open Anyway"; one data folder per running app; the keychain asks one last time with the first
signed version.

## Files written (full write perimeter)
| File | Change |
|---|---|
| `docs/implementation/plans/CR18_smooth_updates.md` | New: the milestone plan in CR17's format (frontmatter; Tracker `NOT_STARTED`; units table; read first; what planning found, with `file:line` and fixtures by type; per unit: goal, read first, files, earlier tests expected to change (none), ordered tasks, criteria with trace cells, delegated choices, notes, unit test commands; guide files; closing gate; review mode; manual try-out; empty Review log). |
| `docs/implementation/master_plan_corrections.md` | v10. **Header:** the v10 note. **§1** goal and what D29 opens. **§2** a D29 row; contracts and plans lists. **§3** the CR18 delta (units, gate, implementer, projection off and why, perimeter). New **§4.19** (names, constants, env variables, log lines, stems). **§5** (dated v10, citing D29): **QT1–QT5**, **HE1–HE2**, **LO1–LO3** with the M39 reading, **IN1–IN8**, **RS1–RS4**, **SG1–SG3**. **§6** v10 texts (installer, release, identity script). **§7** tracker (v10). **§8** points (v10, incl. the quit blockers found and left under the bound, and the orchestrator's release recipe). **§9** two rows (build Mac facts, release). **§10** the CR18 row, totals (18 / 60 / 245 / 711) and sequencing. |
| `docs/implementation/phases_corrections.txt` | One header comment (CR18) and the id appended. |
| `docs/implementation/handoffs/reviewer/handoff_corrections_plan_r10.md` | This file. |

Nothing else was touched: no code; no book chapter; no guide file (the plan orders `02`, `03`, `04`, `05`; no
`docs/process/` release file exists); no other track's file; no tracker row of another phase; no `STATUS*.md`; no
archgraph state (none in this repo); no scratch files.

## The milestone in plain words
**CR18 — installing a new version just works.**
- Quitting always ends within a few seconds: the app stops the phone server and the camera side by side and waits at most
  4 s; whatever still runs, the app is gone by 6 s. The log says how the quit went, and its last lines now reach the file.
- The camera helper ends within 2 s once the app is gone, even mid-search. When the app starts, a helper left by an
  earlier run is ended before the new one starts; nothing else on the Mac is ever touched.
- The zip holds "Install Session Manager" beside the app: it copies the new version next to the old one, asks the open
  app to quit (ends it after 10 s if it does not), swaps the two, clears the download mark and opens the new version,
  saying in plain words what it did. Moving the app by hand still works.
- One command makes a release (helper with the Sony SDK, app, signature and build checks, the zip). A one-time script
  makes a local signing identity on the build Mac; every release signed with it is the same app to macOS, so the
  keychain asks one last time and then never again.
