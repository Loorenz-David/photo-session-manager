---
plan: ID2_guide_runs_strip
role: implement
round: 1
state: DONE
date: 2026-12-07
actor: codex (run on Claude Opus 5.5)
---

# ID2 guide, runs and a simple strip — implement r1

> **Orchestrator note (2026-12-07):** the C12(d) plan defect below was accepted as proposed. The plan row is
> re-worded; `adapters::build` now gives `Some(OpenAiImages)` for the OpenAI model provider without reading the key,
> and the C12(d) test checks that (and `None` for another provider). Host: research engine `id2_` 65/65,
> `adapter_openai` 15/15, `psm-testkit` 1696/1696 (P50 C5(e) passes again), fmt and clippy pass. State set to DONE.

## Why BLOCKED (plan defect, ID2·C12(d))
Every unit is built and checkpointed. The closing gate fails on one existing test because of a plan row.
- **Row C12(d)** says `adapters::build` gives `Providers.image` *only with a model key*. `adapters::build` runs inside `App::build`, so the app now reads the Keychain (`research-model-key`) at every open.
- **What it breaks:**
  - `p50_camera_settings_and_support::c5e_no_support_does_not_read_keychain_secrets` fails (`get_count` 1, expected 0). P50 settled that the app reads no Keychain secret at start without the camera support.
  - Desktop `p25_tests::c6a_startup_marker_is_written_before_app_open` (real Keychain) hangs inside `SecItemCopyMatching` on a Keychain prompt. The stack sample shows `App::build → build_research → psm_research::adapters::build → KeychainSecrets::get`. Plain `cargo test --workspace` therefore never finishes on this Mac.
- **Why the row is not needed:** master plan §4.3 does not ask for the key condition, and the run's gate (`illustrator/run.rs::gate`) already turns "no key" into the code drawing (C18(a) passes).
- **Proposed re-wording:** "`Some(OpenAiImages)` whenever the research model provider is OpenAI, `None` for another provider; the key is read at the call."
- **The fix** is one condition in `crates/research/src/adapters/mod.rs` and the C12(d) test (second half: another provider → `None`). With it, `id2_calls`, `id2_runs` and `adapter_openai` keep passing; only the current C12(d) test fails, as expected.
- The code is left **as the plan wrote it**, pending the orchestrator's route (doctrine: a plan defect stops the row and is reported, not improvised around).

## What was built
The dimension illustrator now runs inside the app:
- An item type has a **dimension guide**: dimensions (eligible Dimension fields), views (each on a template shot, or a detail of another view), lines (a rule per view and dimension) and kept reference drawings. It can be edited through the guide service and its commands, or imported whole with `psm-research guide-set`.
- When a shot's photo has its adjusted preview and the quiet time has passed, an **illustrate run** queues and starts before any research run. It runs as resumable units: cut-out → style (up to two attempts) → check → code drawing fallback → spots → result. Every call goes through the call gateway, under the illustrator's own prices and the day limit.
- The run delivers one drawing per photo and one illustration per view, as a WebP with the item's dimension numbers. No key, offline, the day limit, or a style failure falls back to the code drawing. A spot that cannot be found leaves the view `needs_points`.
- **After the run:**
  - a changed value redraws the WebP with no call, and approval is kept;
  - a replaced or moved-out photo makes the view `out of date`;
  - the card actions are approve/unapprove, remove, draw, redraw, cancel, use other attempt, points set/reset, send back (a per-local-day limit), keep as guide (asks before replacing) and render;
  - Delete session and retention drop the illustration rows and any files no row still references; kept references stay.
- **App:**
  - 14 guide commands and 15 illustration/settings commands. All of them answer `research_unavailable` without the engine.
  - The `illustrations_changed` event.
  - `AppHandles::illustrator`.
  - Vision cut-out on macOS, with a test seam.
  - Value events forwarded to the illustrator.
  - The asset scope gains `illustrations/` and `dimension_guide/`.
  - A simple **Dimensions** strip below Condition: one card per view with its name, its shot, the state's words, the drawing, and Approve/Unapprove/Redraw/Cancel/Draw/Remove (Remove asks first). The strip reloads on the event.
- U0 carried over the ID1 review fix: lines and labels stay readable after colour reduction, and the highlight colour appears only on a highlighted line.

## Tests → criterion rows
- U0, C0(a–c): `crates/illustrate/tests/engine/id1_render.rs` `id2_c0a…c0c` (3).
- U1, C1–C6:
  - `crates/testkit/tests/suite/illustrator/id2_guide.rs` (13: C1a, C2a–b, C3a–c, C4a–c, C5a–c, C6d–e);
  - `crates/research-tool/tests/tool/id2_guide.rs` (3: C6a–c, import).
- U2, C7–C12:
  - `illustrator/id2_settings.rs` (C7c–d);
  - `crates/research/tests/engine/id2_calls.rs` (17: C7a–b, C8–C12);
  - `p12_shopify_adapter.rs` (the drawings field key);
  - unit test `illustrator::config::defaults_tolerant_read_and_validation`.
- U3, C13–C20:
  - `crates/research/tests/engine/id2_runs.rs` (26: C13a–d, C14a–b, C15a–c, C16a–b, C17a–b, C18a–e, C19a–d, C20a–d);
  - unit tests `run_rules::id2_c14_illustrate_ignores_prerequisites_and_day_limit_waits_for_running`, `trigger::quiet_timer_rule`, `place::view_outcome_precedence`, `place::value_snapshot_comparison_reads_only_shown_values`.
- U4, C21–C28:
  - `crates/research/tests/engine/id2_after.rs` (22: C21a–e, C22a–c, C23a–c, C24a–c, C25a–b, C26a–c, C27a–c);
  - `crates/testkit/tests/suite/illustrator/id2_delete.rs` (3: C28a–c);
  - unit test `actions::correction_count_per_local_day`.
- U5, C29–C33:
  - `crates/testkit/tests/suite/illustrator/id2_commands.rs` (6: C29a–b, C30a–b, C31a–b);
  - desktop `id2_c29c_illustrator_commands_without_the_engine_answer_research_unavailable` (C29c, and C31c's bindings check);
  - `apps/desktop/src/features/workspace/__tests__/id2_dimensions_strip.test.tsx` (7: C32a–c, C33a–d).
- C27(c) also checks what must not appear: a render with no highlighted line has zero pixels of the highlight colour (the orchestrator's review-log lesson).

## Assumptions
- Illustrate runs are research runs with trigger `illustrate`. They are left out of the research run lists, the sessions overview, the writer's busy check and the one-queued-run-per-session index. Research's own runs and screens are unchanged.
- `illustrations_changed` is emitted only after a commit: the result, an action, a value redraw, out of date. Queueing a run emits `research_changed`.
- The quiet time runs from when the change was heard. The wiring records the time of the event and tells the engine at the next runner turn. It never calls into the engine from inside an event, because the engine may be the one emitting it.
- A form save reaches the illustrator through `HistoryChanged`: the attributes service records an undo step. `PhotoAdded`, `PhotoChanged`, `SessionChanged` and `ResearchChanged` are forwarded as well (DI5.7).
- No general research cancel existed. `illustration_cancel` cancels the illustrator's own queued or running runs for the photo, and a run's `result` refuses a cancelled run.
- A WebP or PNG that no illustration or drawing row references any more is deleted at once (redraw, remove, session delete, retention). ID4 must keep a row reference for any file it links.
- Renders are written to `<data>/illustrations/render/<sha>.webp`.
- A `place` run on the same photo (use other attempt, draw after remove) keeps `approved`. A new drawing clears it.
- Corrections count the `correct` runs (not cancelled) of the drawing's (item, photo) whose start time, or queue time if not started, falls on today's local date.
- The guide commands also answer `research_unavailable` without the engine. §4.6 says "each answers"; the guide service itself would work without it.
- Retention (KG.3) clears the item's illustrations through `Store::clear_item_illustrations` after `mark_item_cleared`.

## Deviations
- `IllustratorApi::reference_render(view_id, highlight)` was added. ID3's guide screen needs a reference with a highlighted line. It has no command yet.
- `onIllustrationsChanged` is defined in `services/illustrations.ts` and re-exported from `services/events.ts`. Eighteen workspace tests mock `@/services/events` with fixed export lists; importing a new export from there would break them. `events.ts` still offers the listener.
- `TestApp`'s `ResearchFakes` gained `image` (`FakeImageEdit`) and `cutout` (`TestCutout`, switchable). `ResearchTestSeams` gained `cutout`, and `research-tool`'s `u4_accept.rs` passes `None`.
- `DeletedRows` lost `Copy` because it now carries `illustration_files: Vec<String>`.
- In C25(a) the second attempt has a small extra white patch. The plan's "C16(b) setup" uses two attempts that differ in one corner pixel, and clearing makes them identical, so "the WebP shows attempt 1" could not be observed.
- The U3 commit contains a `cargo fmt` pass, limited to files already in this phase's perimeter.

## Files changed
- Engine carry-over: `crates/illustrate/src/compose.rs`, `tests/engine/id1_render.rs`.
- Core:
  - `crates/core/src/domain/{dimension_guide,illustration,mod,storage}.rs`
  - `crates/core/src/{error,events}.rs`
  - `crates/core/src/ports/store.rs`
  - `crates/core/src/services/{dimension_guide,mod,settings,storage}.rs`
  - `crates/core/src/services/storage/session_delete.rs`
- Infra:
  - `crates/infra/src/settings_file.rs`
  - `crates/infra/src/sqlite/{ensure,guide,mod,session_delete,store}.rs`
- Research:
  - `crates/research/Cargo.toml`
  - `crates/research/src/{api_impl,browse,config,domain,fakes,gateway,images,lib,ports,runs,service,stages,store}.rs`
  - `crates/research/src/adapters/{mod.rs, openai/{adapter,images,mod,schema}.rs}`
  - `crates/research/src/rules/{cost,run_rules}.rs`
  - `crates/research/src/writer/{api,note,run}.rs`
  - `crates/research/src/illustrator/{mod,api,actions,config,files,images,place,run,trigger}.rs`
  - Tests: `crates/research/tests/engine/{main,harness,id2_calls,id2_runs,id2_after,adapter_openai,defaults,gateway,images_and_storage,photo_look,same_kind,settings_r11}.rs`
- Research tool:
  - `crates/research-tool/src/{guide,lib,replay}.rs`
  - `crates/research-tool/tests/tool/{main,id2_guide,u3_report_and_replay,u4_accept}.rs`
- Integrations: `crates/integrations/Cargo.toml`, `crates/integrations/src/{lib.rs, commerce/shopify/adapter.rs}`.
- Testkit:
  - `crates/testkit/src/{test_app.rs, fixtures/definitions.rs}`
  - `crates/testkit/tests/suite/{main,p01_storage_identity,p12_shopify_adapter,l1_labels_markers,l3_labels_generate}.rs`
  - `crates/testkit/tests/suite/research/r8_shop_facts.rs`
  - `crates/testkit/tests/suite/illustrator/{mod,id2_guide,id2_settings,id2_delete,id2_commands}.rs`
- Desktop:
  - `apps/desktop/src-tauri/src/{lib.rs, commands/{mod,items,dimension_guide,illustrations}.rs}`
  - `apps/desktop/src/services/{bindings (generated),events,illustrations,dimensionGuide}.ts`
  - `apps/desktop/src/features/workspace/{PhotoPanel.tsx, DimensionsStrip.tsx, useIllustrations.ts, workspace.css, __tests__/id2_dimensions_strip.test.tsx}`
- Workspace: `Cargo.lock`.
- Guide: `docs/guide/{02_architecture,03_rules_and_principles,04_change_impact}.md`.
- Plan and handoff: `docs/implementation/plans/ID2_guide_runs_strip.md` (tracker line, Review log entry) and this file.
- Database (created by `ensure` at open, no migration file):
  - guide tables `dimension_guide_dimensions`, `_views`, `_lines`, `_references`;
  - illustrator tables `illustration_drawings`, `illustrations`.
- Files at run time: `<data>/illustrations/`, `<data>/illustrations/render/`, `<data>/dimension_guide/`.
- No architecture-graph delta (the project does not keep one).

## Checkpoint SHA
1. U0 `f2378ef8fc98608bb844f260a16cbb81b69524d2`
2. U1 `815f2e93eecd296491e590cd7781797d9df91f49`
3. U2 `1318c134b104913c666f95cd776b139acec74254`
4. U3 `3d5dc818c3b2e05b390e345966f8c9d3b04aefba`
5. U4 `fd12899cb4463ab854be2f2dbba377911f7b9a20`
6. U5 `484ed092e2ae651af20e44445f478f2084acea10`
7. Close: this handoff, the plan's tracker line and Review log, the two label-column lists (`CHECKPOINT (not approved): ID2 close`).

## Stamp
| Command | Result |
|---|---|
| Unit commands U0–U5 (each unit, before its checkpoint) | pass (U4: research lib 5, engine `id2_after::`+`id2_runs::` 48, suite `illustrator:: a17_delete_session:: p62_retention_after_publish::` 38; U5: suite `illustrator::` 24, `export_bindings` 1, workspace vitest 114, typecheck, clippy) |
| 1. `cd apps/desktop && npm run build` | pass |
| 2. `cargo test --workspace` | **The unsplit run hung** in desktop `p25_tests::c6a_startup_marker…` (Keychain prompt, see "Why BLOCKED"); stopped. Re-run per package, skipping the five Keychain-reaching tests that P50 r3 names (`c6a_startup_marker…`, p00 `c1b_…`, `c4d_…`, p05 `c7a_…`, `c7b_…`). psm-core 182, psm-infra 20, psm-integrations 152, psm-illustrate 58 (incl. `id1_c2b_vision_cutout`, passes on the host), psm-research 682, psm-research-tool 33, psm-desktop 126: all pass. psm-testkit: **1691 passed, 1 failed** (`p50…::c5e_no_support_does_not_read_keychain_secrets`, the C12(d) defect), 4 skipped. |
| (in step 2) `l1_labels_markers::l1_c13f…`, `l3_labels_generate::l3_c8c…` | failed at first: their list of every `*label*` column lacked U1's `dimension_guide_dimensions.label` (a dimension's display name). Lists updated; 39 pass. |
| 3. `cargo clippy --workspace --all-targets -- -D warnings` | pass |
| 4. `cargo fmt --all -- --check` | pass |
| 5. `npm run typecheck` | pass |
| 6. `npm test` | 1244 of 1245; `p33_split_grid.test.tsx` C4(d) failed under the full parallel run, passed 3 of 3 re-running only that file (load-sensitive timing; the file passed in both earlier workspace runs too) |

## Manual try-out
Uses the real model key from Settings → Research. **Each drawing costs about $0.07–0.08** (one image edit plus one check; a retry doubles it).
1. Save this as `~/Desktop/dining_chairs_guide.json`. Use your shop's Dimension field keys: the import refuses an unknown key and names it. The width and height keys below are the ones the book uses; put your seat-height field's key in place of `custom.seat_height_dimension`.
   ```json
   {"dimensions": [
      {"key": "custom.width_dimension", "required": true},
      {"key": "custom.height_dimension", "required": true},
      {"key": "custom.seat_height_dimension"}],
    "views": [
      {"name": "Front", "shot": 1, "lines": [
        {"dimension": "custom.width_dimension", "rule": "extent", "side": "bottom"},
        {"dimension": "custom.height_dimension", "rule": "extent", "side": "right"}]},
      {"name": "Side", "shot": 2, "lines": [
        {"dimension": "custom.seat_height_dimension", "rule": "spots",
         "a": {"spot": "top of the seat at its front edge"}, "b": "floor", "side": "right"}]}]}
   ```
2. In Terminal, from the repository folder: `cargo run -p psm-research-tool -- guide-set --data-dir "<your data folder>" --item-type "Dining chairs" --file ~/Desktop/dining_chairs_guide.json`. The Dining chairs shooting template must have shots 1 and 2.
3. Start the app, open a Dining chairs session, take shot 1 and wait for Capture One's preview.
4. A few seconds later a **Dimensions** strip appears below Condition. Front shows "Drawing…", then the drawing with its width and height lines and your numbers. Side says "waiting for shot 2" until you take it.
5. Change the width in the form. The number on the drawing changes at once, at no cost.
6. Press **Approve** (a check mark appears), then **Redraw** (a new drawing comes; approval is needed again), then **Remove** (it asks first).
7. Settings → Research → the record shows the illustrator's calls and their cost.

The guide's settings screens come in ID3; until then the guide file is the way to set it.

## ⚠ OWNER DECISIONS REQUIRED (0)
none
