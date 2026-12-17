---
plan: UCn_settings_and_export
role: implement
round: 1
state: DONE
date: 2026-12-17
actor: codex
---
# UCn settings and export — implement r1

Settings › Research now retains trust switches, cost edits, site changes, and Reset when the page is reopened. Saves are serialised; a refused trust switch returns to its former state and shows the refusal beside the list. Settings saves emit one value-free outcome line. Export research now includes setup runs and runs whose item row is gone, uses a blocking worker, and shows folder-picker errors.

## ⚠ OWNER DECISIONS REQUIRED (0)

None.

## What was built

- Research saves update the window's kept settings answer. Concurrent saves send in order from the latest section draft, with later edits preserved while an earlier save answers. The site commands and Reset also update the kept block.
- Trust refusals appear directly after the trust list. The shared settings save path logs sorted patch block names and saved/refused status, plus an error code for refusals, without values.
- Export folders use `setup/run-<id>/` for setup runs, `<item id>-<folder key>/run-<id>/` for existing items, and `<item id>/run-<id>/` when the item is gone. The Tauri command runs in `spawn_blocking`; a failed picker leaves Export enabled and shows its error.
- Updated the architecture, change-impact, and working guides.

## Tests → criterion rows

| Row | Boundary test |
|---|---|
| UCn·C1(a) | `ucn_c1a_first_switch_stays_after_reopen` (LegacyPages; one settings read) |
| UCn·C1(b) | `ucn_c1b_second_switch_keeps_first` |
| UCn·C2(a) | `ucn_c2a_save_keeps_switch_and_amount` |
| UCn·C2(b) | `ucn_c2b_site_answer_is_kept_for_next_switch` |
| UCn·C2(c) | `ucn_c2c_reset_answer_is_kept` |
| UCn·C3(a) | `ucn_c3a_refusal_restores_switch_and_says_why_beside_it` |
| UCn·C3(b) | `ucn_c3b_saves_wait_and_second_contains_both` |
| UCn·C4(a) | `ucn_c4a_valid_research_logs_one_save` |
| UCn·C4(b) | `ucn_c4b_invalid_research_logs_one_refusal` |
| UCn·C4(c) | `ucn_c4c_multiple_blocks_log_names_only` |
| UCn·C5(a) | `ucn_c5a_range_has_item_and_setup_folders` |
| UCn·C5(b) | `ucn_c5b_setup_identity_and_item_bytes_stay` |
| UCn·C5(c) | `ucn_c5c_deleted_item_uses_numeric_folder` |
| UCn·C5(d) | `ucn_c5d_item_selection_excludes_setup` |
| UCn·C6 | `ucn_c6_reader_finds_setup_run` |
| UCn·C7 | `ucn_c7_research_export_command_writes_setup_zip` |
| UCn·C8(a) | `ucn_c8a_picker_failure_shows_text_and_keeps_button_enabled` |
| UCn·C8(b) | `ucn_c8b_success_clears_picker_failure` |

## Assumptions

- `settings.saved` is emitted from `SettingsSetContext::prepare` after validation, file write, and any runtime rebuild; this is the shared boundary both app and Tauri callers use. A failure there is logged as refused.
- A missing-item run is a historical or damaged-data state: the test opens a separate SQLite connection with foreign keys disabled to delete the item, because the current schema prevents that deletion normally.
- The research-tool reader test constructs a small zip in the engine's exact folder layout; the tool crate does not own the engine harness.

## Deviations

- U2's checkpoint includes formatting of U1 Rust files caused by `cargo fmt --all`; no behaviour changed there.
- After the closing UI test found an existing Designer/Manufacturer suggestion path bypassed the new section draft ref, the closing correction fixed that path and reran only its failing file. The C1(a) test was also made to render `LegacyPages` and assert one settings read; the C5 file assertions were tightened to the exact run-folder set.
- Declared re-derivation: `ucj_c3c_a_failed_save_puts_the_switch_back_and_says_why` previously checked the section's bottom alert; it now checks the same text in the adjacent `data-trust-error` alert.

## Files changed

- `apps/desktop/src/features/settings/ResearchSection.tsx`, `apps/desktop/src/features/settings/__tests__/{ucj_trust_switches,ucn_trust_saved,ucn_export_picker}.test.tsx`, `apps/desktop/src/lib/query/reads.ts`
- `apps/desktop/src-tauri/src/{commands/research.rs,lib.rs}`
- `crates/integrations/src/lib.rs`, `crates/testkit/tests/suite/{main.rs,ucn_settings_log.rs}`
- `crates/research/src/{export.rs,store.rs}`, `crates/research/tests/engine/{main.rs,export.rs,ucn_export.rs}`
- `crates/research-tool/tests/tool/{main.rs,ucn_setup_export.rs}`
- `docs/guide/{02_architecture.md,04_change_impact.md,05_working.md}`
- `docs/implementation/plans/UCn_settings_and_export.md`, this handoff

## Checkpoint SHA

1. U1: `dad98762382524c38cdeaf52b79f088e292b467f`
2. U2: `1dff5ec027e24a56016ae2254ec506c7cd429a80`
3. Closing correction and handoff: the final `CHECKPOINT (not approved):` commit following this file.

## Stamp

| Command | Result |
|---|---|
| `cd apps/desktop && npx vitest run src/features/settings/__tests__/ucn_trust_saved.test.tsx src/features/settings/__tests__/ucj_trust_switches.test.tsx src/features/settings/__tests__/r6_research_settings.test.tsx` | 19 passed after U1 |
| `cargo test -p psm-testkit --test suite ucn_settings_log::` | 3 passed |
| `cargo check -p psm-integrations` | passed |
| `cargo test -p psm-research --test engine ucn_export::` | 4 passed; rerun after tightening exact folders also passed |
| `cargo test -p psm-research --test engine export::` | 21 passed |
| `cargo test -p psm-research-tool --test tool ucn_setup_export::` | 1 passed |
| `cargo test -p psm-desktop ucn_c7` | 1 passed |
| `cd apps/desktop && npx vitest run src/features/settings/__tests__/ucn_export_picker.test.tsx src/features/settings/__tests__/r7_research_export.test.tsx` | 4 passed |
| `cd apps/desktop && npm run build` | passed |
| `cargo test --workspace --no-fail-fast` | SANDBOX-ONLY: `psm-illustrate --test engine` Apple Vision ANE model loads (`ic4_piece`, `id1_clearing`); `psm-testkit --test suite` `cr18_smooth_updates` process cases denied `/bin/ps`. All UCn tests passed. |
| `cargo test -p psm-testkit --test suite cr18_smooth_updates::` | SANDBOX-ONLY: `cr18_c6a`, `cr18_c6b`, `cr18_c7b`, `cr18_c7c`, `cr18_c7f` failed in the process sandbox; 14 passed. |
| `cargo clippy --workspace --all-targets -- -D warnings` | passed |
| `cargo fmt --all -- --check` | passed |
| `cd apps/desktop && npm run typecheck` | passed |
| `cd apps/desktop && npm test` | 2427 passed, 1 failed: `r11_research_pickers::a25_c28b` (suggested field lost on Save). Corrected; `npx vitest run src/features/settings/__tests__/r11_research_pickers.test.tsx` passed 13/13. |
| `cd apps/desktop && npx vitest run src/features/settings/__tests__/ucn_trust_saved.test.tsx` | 7 passed after the C1(a) test update |

The full suite ran once. The wrapper's known sandbox failures are the only Rust failures; the UI failure was corrected and its file rerun passed. No live service or hardware was used.

## Manual try-out

1. Start the dev app, open Settings › Research, and turn on “Doesn't need my approval” for Country.
2. Close Settings, visit another page, then reopen Research. Country remains on. Turn on Wood and reopen again; both remain on.
3. Change “Per run (USD)” and save. Reopen Research; the amount and switches remain. Research an item and confirm those trusted fields fill without waiting for review.
4. In Settings › Research, export runs started today after using the Dimensions › Views assistant. Open the zip and find its `setup/` folder with the assistant runs.
