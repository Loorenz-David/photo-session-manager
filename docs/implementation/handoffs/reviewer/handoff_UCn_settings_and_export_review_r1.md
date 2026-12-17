---
plan: UCn_settings_and_export
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-17
actor: opus
---
# UCn settings and export — review r1

**Gate:** plan Tracker line read `IMPLEMENTED`; checkpoints `dad98762` (U1), `1dff5ec0` (U2), `02d9855a` (closing)
exist in `git log`. Passed.

## Verified correct

- **Perimeter.** `git diff --stat dad98762^ 02d9855a` = exactly the handoff's declared files (22 paths: U1 + U2 files,
  `crates/research/tests/engine/export.rs` for the `folder_key` signature, three guide files, plan Tracker line, the
  implementer handoff). No extra or missing path.
- **Checks (reviewer run, tree `02d9855a`).** `npx vitest run src/features/settings` 69 files / 435 passed ·
  `npm run typecheck` ok · `cargo test -p psm-testkit --test suite ucn_settings_log::` 3/3 ·
  `cargo test -p psm-research --test engine` 778/778 · `cargo test -p psm-research-tool --test tool` 37/37 ·
  `cargo test -p psm-desktop ucn_c7` 1/1 · `cargo clippy --workspace --all-targets -- -D warnings` ok ·
  `cargo fmt --all -- --check` ok. Implementer's full-suite stamp stands (its only failures are the known sandbox-only
  `cr18_` process cases and Vision model loads, in code this phase does not touch).
- **TS.1 / C1(a)–C2(c).** `researchSaved` (reads.ts) cancels and writes `research` only over an existing
  `qk.settings()` answer; `save`, `saveTrust`, `changeSites`, `reset` each end with it. C1(a) renders `LegacyPages`
  twice and asserts `getSettings` once, so a stale kept answer would show Country off and fail. C2(b)/(c) cover the
  site answer and Reset answer surviving leave/return.
- **TS.2 / C1(b), C3(b).** One `saveQueue` promise chain; each queued task reads `currentResearch` at send time;
  `mergeDraft` keeps later unsent edits over an earlier answer. C3(b) holds the first answer, asserts no second call
  before release, then the set `{country, wood}`.
- **TS.3 / C3(a).** Refusal restores the switch and shows `[data-trust-error]` as the next sibling of the trust list
  (test checks `previousElementSibling` holds the list); reopen shows Country off (kept answer untouched). The ucj_c3c
  re-derivation matches master plan §8.
- **TS.4 / C4.** The line is emitted in `SettingsSetContext::prepare`, which `App::settings_set` and
  `AppState::settings_set` both call; every research command (`research_settings_reset`, site add/remove/reorder) goes
  through `save_research` → `AppState::settings_set`, so no command logs and no save path is missed. Keys sorted,
  `code_and_data` code only; C4(c) asserts `s3cr3t-ucn` never appears.
- **EX.1–EX.3 / C5–C8.** `folder_key` → `Result<Option<String>>`; `export_run` picks `setup/` for `item_id == 0`,
  `<id>-<key>/` when the item exists, `<id>/` when gone; `selected_runs` unchanged (range includes setup runs, items
  never select id 0). C5(a)/(d) assert the exact run-folder set; C5(b) byte-equality with a single-item export; C5(c)
  discriminates `<id>/` from `<id>-<key>/`. `research_export` runs in `spawn_blocking`; C7 drives the real command
  through the mock app with a setup run (an empty selection errors, so the zip proves the run was exported).
  `pickFolder` is inside the `try`; C8(a)/(b) check the error text, no export call, button enabled, then success clears.
- **Assumptions** (log emitted in `prepare`; FK-off deletion to fake a gone item; hand-built zip for the reader):
  none contradicts 08A §7B.7 or §10A.
- **H1–H8.** No external write (H1); export reads only (H2); no pixel work (H3); export/log logic in crates, Tauri
  command stays thin (H8); `setup` is not a platform concept (H7); no secret or value in the log; no live service in
  tests.
- **Guide** updated: export layout (02), two change-impact rows (04), the `settings.saved` line (05).

## Findings

None blocking (no B1–B4).

## Notes written to backlog

In `docs/implementation/backlog_uc_1217/UCn_settings_and_export.md` (the plan's named file; the prompt's
`backlog.md` was not used so lanes do not share one file):
- N1 two quick switches + a refused save can leave the first switch shown on though unsaved (click-time `before` and
  `trusted_keys` closures in `saveTrust`); reopen shows the truth.
- N2 `ucn_c7` hardcodes `19700101` against the ManualClock at 0 ms: red (not silent) west of UTC.
- N3 C6 runs the reader on a hand-built zip, so the engine ↔ reader coupling is only guarded by the guide row.
- N4 `outcome=saved` is logged before `apply_settings`, which can still fail.
- N5 notes-path discrepancy between prompt and plan.

## Lessons for the plans

- A queued UI save whose payload is a toggle should say "toggle the key against the state at send time" in the
  contract; "built from the section's state then" was met for the whole block but not for the switch's own keys.
- Rows on a fixed test clock should name the date to use (or "derived from the clock"), not `<today>`.

## Probe declaration

No file edited by probes; no production code touched. Files written: this handoff, the narrative, the backlog file,
the plan's Tracker line and Review log entry.

## ⚠ OWNER DECISIONS REQUIRED (0)

None.
