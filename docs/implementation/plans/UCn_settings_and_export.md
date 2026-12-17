---
phase: UCn_settings_and_export
title: Usage corrections 2026-12-17, Settings › Research — trust switches that stay saved, one log line per settings save, and an export that never fails on a setup run
difficulty: normal
projection: no
depends_on: none
blocked_on: none
---
# UCn — Trust switches stay, export with setup runs (book `08A` §7B.7, §10A; changelog E45; corrections UC25–UC26)

**Tracker:** APPROVED — 2026-12-17, opus: review r1 APPROVED_WITH_NOTES; perimeter = declared files across `dad98762`..`02d9855a`; all 18 rows have a boundary test that fails on a wrong outcome; checks green; 5 backlog notes.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on`:
none — this is the lane's first milestone.)

## Goal
Settings › Research: every save of the research block (Save, a trust switch, a site change, Reset) updates the window's
kept settings, saves run one after the other, a refused switch says why beside the switches; one `settings.saved` log
line per settings save (TS). Export research: setup runs go to `setup/run-<id>/`, a run whose item is gone to
`<item id>/run-<id>/`, the command runs off the async runtime, a folder-picker failure shows its text (EX).
**Not here:** anything of the illustrator (UCk–UCm); the writer's trust list (not affected, master plan §5).

## How to work this plan (flow.md §10; master_plan_uc_1217.md §3)
One runner phase of 2 units, **in order**. After each unit run its **Unit test commands**, then a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** `UCn·C<n>(<row>)`; tests named after their row (`ucn_c1a_<slug>`).
- **Open details:** book `08A` §7B (all), §10A; `master_plan_uc_1217.md` §4.1 (names), §6 TS, EX, §7 D1–D4;
  `master_plan_uc_review.md` §4.5, §6 D-R15 (UCj); then the smallest option. Record each under **Assumptions**.
- **Declared re-derivations** (`master_plan_uc_1217.md` §8, UCn): list each in the handoff with old and new outcome.
  Every other existing test stays green unchanged.
- **Never in the suite:** OpenAI, Shopify, Capture One, a real folder picker. Window rows mock services (as
  `features/settings/__tests__/ucj_trust_switches.test.tsx` does) and use the app's own window query client.
- **Reviewer notes** go to `docs/implementation/backlog_uc_1217/UCn_settings_and_export.md` (new).

| Unit | What it builds | Criteria | Changes app files |
|---|---|---|---|
| U1 | Kept settings after every research save, serialised saves, refusal beside the switches, the settings log line | 4 | yes |
| U2 | Export with setup runs and missing items, the tool reads it, the command off the runtime, picker failure | 4 | yes |
| **Total** | | **8** | |

## Read first (whole milestone)
- Book `08A` §7B (items 1–7), §10A (the export paragraph and the 2026-12-17 sentence); evidence
  `docs/intention/evidence/usage_2026-12-17.md` §3, §4.
- `master_plan_uc_1217.md` §4.1, §4.5, §5 (UC25, UC26), §6 TS, EX, §7 D1–D4, §8 (UCn), §11.
- `docs/guide/03_rules_and_principles.md` §Fast data; `docs/guide/05_working.md` (§Where the logs are).
- Code: `apps/desktop/src/features/settings/{ResearchSection.tsx (ExportResearch.run ~81, the section's state ~154–167,
  changeSites ~188, save ~222, saveTrust ~242, reset ~280, TrustList ~422, error line ~497), LegacyPages.tsx (~70–100,
  ~281), TrustList.tsx, PhoneSection.tsx (~98), StorageSection.tsx (~80)}`; `apps/desktop/src/services/{settings.ts,
  research.ts (~38–58)}`; `apps/desktop/src/lib/query/{reads.ts (writeAnswer ~256), client.ts, keys.ts (settings ~85),
  readGuard.ts}`; `apps/desktop/src-tauri/src/{state.rs (settings_set ~22), commands/settings.rs (settings_set ~246),
  commands/research.rs (save_research ~446, research_settings_reset ~456, sites ~463–488, research_export ~490)}`;
  `crates/integrations/src/lib.rs` (`SettingsSetContext::prepare` ~268, `App::apply_settings` ~665,
  `App::settings_set` ~1723); `crates/research/src/{export.rs (selected_runs ~144, export_run ~161, export ~331),
  store.rs (folder_key ~885), illustrator/setup.rs (setup_run ~1188, read only)}`;
  `crates/research-tool/src/export_reader.rs` (`open` ~223, `run_files` ~101); tests
  `crates/research/tests/engine/export.rs` (`finished_run` ~166, `dest`, `folder_of`, `tree`),
  `crates/testkit/tests/suite/cr32_housekeeping.rs` (log capture `global_log` ~36, `lines` ~47),
  `apps/desktop/src-tauri/src/lib.rs` (the mock-app test `a25_c23a_new_commands_reach_wired_app_and_bindings` ~90).

## Unit 1 — Trust switches stay; one log line per settings save

**Unit id:** `UCn·U1` · **Rows:** UCn·C1–C4 · **Changes app files:** yes

### Files
New: `apps/desktop/src/features/settings/__tests__/ucn_trust_saved.test.tsx`,
`crates/testkit/tests/suite/ucn_settings_log.rs`. Edited: `apps/desktop/src/features/settings/ResearchSection.tsx`,
`apps/desktop/src/lib/query/reads.ts` (`researchSaved`), `crates/integrations/src/lib.rs` (the log line),
`crates/testkit/tests/suite/main.rs`, the re-derived `ucj_trust_switches.test.tsx` row (§8).

### Core mechanisms
None (all rows at boundaries).

### Ordered tasks
1. `researchSaved(saved)` in `reads.ts` (§4.1): writes `research` into the kept `qk.settings()` answer when there is one.
2. `ResearchSection`: one save queue; `save`, `saveTrust`, `changeSites`' answer and `reset` end with `researchSaved`;
   `saveTrust` refusal → previous switch state + `data-trust-error` (TS.2–TS.3).
3. The `settings.saved` line in the shared save path (§4.1; TS.4).

### Criteria (4 criteria)
Fixture (window rows): `LegacyPages section="research"` rendered with `@/services/settings` mocked (`getSettings`
answers settings whose `research` block has `fill_keys: ['country','wood']`, `trusted_keys: []`,
`max_cost_per_run: '0.50'`; the save service the section calls echoes its input as saved), `@/services/research` and
`@/services/attributes` mocked as `ucj_trust_switches.test.tsx` does (definitions Country of origin, Wood). "Leave and
come back" = unmount, then render `LegacyPages section="research"` again on the same window client.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| UCn·C1(a) | window DOM + mocked services | switch Country's "Doesn't need my approval" on; wait for the save; leave and come back | the save received a research block with `trusted_keys: ['country']`; after coming back Country's switch is on and Wood's off; `getSettings` was called exactly once in the whole test | 08A §7B.7 "leaving Settings and coming back shows it as saved"; TS.1 |
| UCn·C1(b) | same | after C1(a), switch Wood on | the last save received `trusted_keys` equal (as a set) to `['country','wood']` | 08A §7B.7 "no later change … sends an older copy"; TS.1–TS.2 |
| UCn·C2(a) | same | switch Country on; type `0.75` in "Per run (USD)"; press "Save research settings"; leave and come back | the Save's block has `trusted_keys: ['country']` and `max_cost_per_run: '0.75'`; after coming back the field shows `0.75` and Country is on | 08A §7B.7 "(another switch, Save)"; TS.1 |
| UCn·C2(b) | same, `addResearchSite` mocked to answer the research text with `trusted_sites: ['pamono.com']` | add the site; leave and come back; switch Country on | after coming back `pamono.com` is listed; the switch's save holds `trusted_sites: ['pamono.com']` | TS.1 (master plan §5 "also found") |
| UCn·C2(c) | same, `resetResearchSettings` mocked to answer a block with `record_days: 30` (loaded had 45) | Confirm reset; leave and come back | "Keep research records (days)" shows `30` | TS.1 |
| UCn·C3(a) | same, the save service rejects `{ code: 'invalid_value', message: 'record_days must be at least 2' }` once | switch Country on | Country's switch is off again; the text "record_days must be at least 2" is in the `[data-trust-error]` element that directly follows the "Fields that need no approval" list; after leaving and coming back Country is off | 08A §7B.7 "a refused save says why beside the switches"; TS.3 |
| UCn·C3(b) | same, the first save's answer held until the test releases it | switch Country on, then Wood on before releasing; release | the save service was called twice, the second call only after the first answered, with `trusted_keys` equal (as a set) to `['country','wood']`; after leaving and coming back both are on | TS.2 |
| UCn·C4(a) | `TestApp::settings_set` + the global log (as `cr32_housekeeping.rs`) | a valid research block (`psm_testkit::research_test_settings()`) with `trusted_keys: ["country"]` | exactly one new line containing `settings.saved blocks=research outcome=saved` | 08A §7B.7 "each settings save is logged"; TS.4 |
| UCn·C4(b) | same | the same block with `record_days: 1` | `Err`; exactly one new line `settings.saved blocks=research outcome=refused code=<the error's code>`; `settings_get()["research"]["record_days"]` unchanged | TS.4 |
| UCn·C4(c) | same | a patch with `document_id` and `integration` (`client_secret: "s3cr3t-ucn"`) | one line with `blocks=document_id,integration`; no line of the log contains `s3cr3t-ucn` | TS.4; §4.1 "never a value" |

**Unit test commands:** `cd apps/desktop && npx vitest run src/features/settings/__tests__/ucn_trust_saved.test.tsx
src/features/settings/__tests__/ucj_trust_switches.test.tsx src/features/settings/__tests__/r6_research_settings.test.tsx`
· `cargo test -p psm-testkit --test suite ucn_settings_log::` · `cargo check -p psm-integrations`.

## Unit 2 — Export with setup runs

**Unit id:** `UCn·U2` · **Rows:** UCn·C5–C8 · **Changes app files:** yes

### Files
New: `crates/research/tests/engine/ucn_export.rs`, `crates/research-tool/tests/tool/ucn_setup_export.rs`,
`apps/desktop/src/features/settings/__tests__/ucn_export_picker.test.tsx`. Edited: `crates/research/src/{export.rs,
store.rs}`, `crates/research/tests/engine/main.rs`, `crates/research-tool/tests/tool/main.rs`,
`apps/desktop/src-tauri/src/commands/research.rs`, `apps/desktop/src-tauri/src/lib.rs` (one test),
`apps/desktop/src/features/settings/ResearchSection.tsx` (`ExportResearch.run`), `docs/guide/{02_architecture.md,
04_change_impact.md, 05_working.md}`.

### Core mechanisms
None.

### Ordered tasks
1. `folder_key` → `Option`; `export_run` chooses the folder by §4.1 (`SETUP_FOLDER`).
2. `research_export` in `spawn_blocking`.
3. `ExportResearch.run`: `pickFolder` inside the `try`.
4. Guide: `02` (export layout gains `setup/`), `04` (append: "research export folders ↔ the R9 tool reader"; "settings
   saves ↔ the kept settings answer"), `05` (the `settings.saved` line).

### Criteria (4 criteria)
Fixture (engine rows): `Harness::chair()` with one finished research run R of its item (`finished_run(h, h.item_id,
h.session_id, t)`), one setup run S inserted as `setup_run` makes it (`item_id 0`, `session_id 0`, trigger `setup`,
state `finished`, `started_at t`; `store::insert_run` with those values), `t` a local time on 2026-12-17.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| UCn·C5(a) | `ResearchService::export` | `Range { from: 20261217, to: 20261217 }` | `Ok(zip)`; the unpacked folder holds exactly `<item>-<folder key>/run-<R>/run.json` and `setup/run-<S>/run.json` (plus their sibling files) | 08A §10A "setup/ sub-folder … never fails"; EX.2; evidence §4 |
| UCn·C5(b) | same | the zip of C5(a) | `setup/run-<S>/run.json`'s `run.item_id == 0`, `run.trigger == "setup"`; R's `run.json` byte-equal to an export of R alone (`Items([item])`) | EX.2 |
| UCn·C5(c) | same | R's item row deleted (`DELETE FROM items WHERE id=?`) before the export | `Ok`; R's folder is `<item>/run-<R>/` | 08A §10A "keeps its item id as the folder name"; EX.2 |
| UCn·C5(d) | same | `Items(vec![item])` | only R is exported (no `setup/`) | EX.1 |
| UCn·C6 | the research tool's `export_reader::open` (`crates/research-tool/src/export_reader.rs` ~223) on C5(a)'s zip | — | `.contents` is `Contents::Export` with 2 runs; the setup run's `item_dir == "setup"`, `id() == S` | 08A §10A "On the dev Mac. A command-line tool … reads an export"; EX.2 |
| UCn·C7 | the Mac command `research_export` through the mock app (as `a25_c23a`), `TestApp::with_research()` | a setup run started today and a destination in the test's folder; `{"selection": {"kind": "range", "from": <today>, "to": <today>}, "dest": <dir>}` | answers a path ending `.zip` that exists | EX.2–EX.3 |
| UCn·C8(a) | window DOM (`ResearchSection` with `pickFolder` and `exportResearch` mocked, as `r7_research_export.test.tsx`) | `pickFolder` rejects `new Error('The folder picker could not open')`; press "Export research" | the `[data-export-error]` line shows "The folder picker could not open"; `exportResearch` not called; the button is enabled | 08A §10A (the export works); EX.3 |
| UCn·C8(b) | same | then `pickFolder` resolves `/Users/me/Desktop`, `exportResearch` resolves a zip path; press again | the error line is gone and "Exported to <path>" shows | EX.3 |

**Unit test commands:** `cargo test -p psm-research --test engine ucn_export::` · `cargo test -p psm-research --test
engine export::` · `cargo test -p psm-research-tool --test tool ucn_setup_export::` · `cargo test -p psm-desktop
ucn_c7` · `cd apps/desktop && npx vitest run src/features/settings/__tests__/ucn_export_picker.test.tsx
src/features/settings/__tests__/r7_research_export.test.tsx`.

## Files expected to change
As U1 and U2 **Files**.

## Delegated choices (implementer decides; record under Assumptions)
- Where exactly the `settings.saved` line is emitted inside the shared path (§4.1), as long as both callers emit it
  once per save and no command does.
- How the save queue is held (a ref holding the last promise is enough).
- Whether `researchSaved` lives in `reads.ts` (named there) or beside `writeAnswer` — keep the name.

## Manual try-out (owner; this Mac, dev data, master plan §11)
1. Start the app on the dev data. Open Settings › Research, find "Fields that need no approval", turn on "Doesn't need
   my approval" for Country.
2. Close Settings, open another page, open Settings › Research again: Country is still on.
3. Turn on Wood too, close and reopen: both are on. Change "Per run (USD)" and press Save research settings, close and
   reopen: the switches are still on and the new amount is there.
4. Research an item: Country and Wood fill in without waiting for review.
5. Settings › Research › Export research: choose "Runs started between" with today's date (a day you used Settings ›
   Dimensions › Views' assistant) and export: a zip appears; inside it a `setup` folder holds the assistant's runs.

## Guide files
`docs/guide/02_architecture.md` (export layout), `04_change_impact.md` (append two rows, U2 task 4), `05_working.md`
(`settings.saved`).

## Review log

- 2026-12-17 implement r1 (codex): U1 keeps each research save in the window settings answer, serialises saves, restores a refused trust switch with its own adjacent error, and logs one value-free settings outcome in the shared save path. U2 exports setup runs under `setup/`, missing-item runs under the numeric id, runs the Tauri command off the async runtime, and shows picker failures. Checkpoints `dad98762`, `1dff5ec0`, plus the closing correction checkpoint in the handoff. Assumptions: a save is logged when `SettingsSetContext::prepare` has completed its file write and any rebuild; a missing-item test deletes an item on a separate SQLite connection with foreign keys disabled because the normal schema prevents this historical state. Deviations: U2 checkpoint also formats U1 Rust files; the tool reader test constructs a zip with the exported layout because the tool test crate has no engine harness. The closing UI gate found the old Designer/Manufacturer suggestion path bypassing the new draft ref; corrected and reran its file. Rust suite failures are the known sandbox-only `cr18_` process tests (`/bin/ps`) and `psm-illustrate` Vision ANE model loads. Clippy, fmt, frontend build/typecheck passed; UI gate has one corrected failure and its file now passes. No owner decision.
- 2026-12-17 review r1 (opus): **APPROVED_WITH_NOTES.** Perimeter: `git diff --stat dad98762^ 02d9855a` = the 22
  declared paths (U1, U2, closing correction; plan + handoff). Checks (reviewer run, tree `02d9855a`): vitest
  `src/features/settings` 69 files / 435 tests, typecheck, `ucn_settings_log::` 3/3, `psm-research --test engine`
  778/778, `psm-research-tool --test tool` 37/37, `psm-desktop ucn_c7` 1/1, clippy `-D warnings`, fmt — all green;
  implementer's full-suite stamp stands (sandbox-only `cr18_`/Vision failures, not touched here). Verified correct:
  `researchSaved` writes only over an existing `qk.settings()` answer after `cancelQueries` (TS.1, C1(a) asserts one
  `getSettings` across leave/return through `LegacyPages`); `save`, `saveTrust`, `changeSites`, `reset` all run in one
  `saveQueue` chain and send `currentResearch` at send time (TS.2; C3(b) holds the first answer and sees no second call);
  trust refusal restores and renders `data-trust-error` directly after `TrustList` (TS.3; ucj_c3c re-derivation as
  declared in §8); the log line is in `SettingsSetContext::prepare`, which both `App::settings_set` and
  `AppState::settings_set` call and every research command reaches via `save_research` (TS.4; sorted keys, code only,
  C4(c) checks the secret never appears); `folder_key` → `Option`, `setup/` for `item_id == 0`, numeric folder for a
  gone item (EX.2; C5(a)/(d) assert the exact run-folder set; C5(b) byte-equality); `selected_runs` unchanged (EX.1);
  `research_export` in `spawn_blocking` (EX.3); `pickFolder` inside the `try` (C8). Assumptions: none contradicts 08A
  §7B.7 / §10A. H1–H8 hold (export and log logic in crates, the command stays thin; no value in logs). Notes N1–N5 in
  `docs/implementation/backlog_uc_1217/UCn_settings_and_export.md` (N1: two quick switches + refusal can show an
  unsaved switch as on; N2: `ucn_c7` date is TZ-bound; N3: C6 on a hand-built zip; N4: `saved` logged before
  `apply_settings`; N5: notes path).
