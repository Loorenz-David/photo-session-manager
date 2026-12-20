---
plan: NE6_following_and_pinning
role: implement
round: 1
state: DONE
date: 2026-12-20
actor: opus
---
# NE6_following_and_pinning — implement r1

Gate: intention RATIFIED; `plans/NE4_shadow_previews.md` Tracker reads APPROVED (NE5 also APPROVED); NE6 was
NOT_STARTED. Passed. Authority order used: the plan's Amendments v2 (L1–L24) over the plan's text, the plan over the
prompt.

## What was built
- **The look a photo starts with (MC-ND9 §1).** A template shot can name a look (`Presets.look`, stored in
  `template_containers.look_id`), and a property rule can change it for one shot (`ShotChange.look`,
  `template_rule_changes.look_id`: NULL inherit, 0 no look, an id) or give an added shot one
  (`template_rule_shots.look_id`). When a photo arrives into a template, `place_arrival` stamps the arrived photo with
  its shot's look, falling back to Settings' main look. A photo placed as Condition gets the condition look. Every
  other new photo row (untemplated arrival, import, bring back) gets the main look when the row is created. Changing
  the classification never changes a look. Back to template re-stamps the photos it re-applies, inside its own undo
  step. Editing a shot's other presets keeps its look (L7). Services: `TemplatesService::container_look_set`,
  `TemplateRulesService::{rule_shot_look_set, rule_added_shot_look_set}`.
- **Settings.** `development.main_look` and `development.condition_look` (a look id or null), validated, and applied
  without a rebuild (`DevelopService::set_settings`).
- **The three states (MC-ND9 §2).** `mechanisms/develop.rs::next_pin_state` is the one 12-cell table. Its events are:
  a person writes, Back to look, confirmation, Re-develop. Each cell gives the new state, the mark, the overrides and
  the four pins. `reaches` says which states a new revision reaches. `counters_for` says which counters move.
- **Person actions** on `DevelopService` are `write_photo_layer`, `back_to_look`, `set_look`, `redevelop_one` and
  `copy_develop`. Each runs:
  - one transaction under the History lock;
  - one undo step `StepKind::Develop`, holding the row's full state before and after, so undo and redo put it back
    exactly with no engine call;
  - `DevelopChanged`, plus a session announce when the session's `change_seq` moved.
- **Propagation (MC-ND9 §3).** `DevelopService::{save_look, put_baseline, set_session_layer}` save through
  `LooksService`, then re-resolve every reached photo, each in its own transaction. `reaches` is checked again inside
  that transaction. A failure is logged and never fails the save. An engine identity change alone re-resolves nobody.
- **Counters (MC-ND9 §4, PC-2).** `adjusted_gen` moves on every hash change. `retouch_gen` and the session's
  `change_seq` move only for a person's change on a native photo. A Capture One shadow recipe never touches
  `raw_state`.
- **Pinning (R-N2).** `PublishService::confirm` pins every photo of the frozen main and condition lists inside its
  transaction (`DevelopService::pin_for_confirmation`, no engine call). Export never pins. A pinned photo renders from
  its stored recipe and re-resolves only on its own pins.
- **Copies.** A copy keeps the original's look, overrides and mark. It is `look_pinned` on the original's look
  revision when the original was changed by hand, else `following`, and it is never pinned. While shadow previews are
  on, it queues a native preview (L21).
- **`develop_get` (`view`) no longer creates a row** (L21, NE5 note 2).
- **Indexes** `photo_develop_look(look_id, pin_state)` and `photo_develop_pin(pin_state)`, so the new queries pass
  `cr32_query_plans`.
- **Guide.** `02_architecture.md` §Native development gets "Following and pinning"; `04_change_impact.md` gets three
  rows: a person's action on a recipe, a new place a photo is created or copied, a new event that changes a recipe.

## Tests → criterion rows
All in `crates/testkit/tests/suite/native/ne6_pinning.rs` (`TestApp`, fake engine), except the C2 unit half.

| Row | Test |
|---|---|
| NE6·C1(a) | `ne6_c1a_shot_names_look_a` |
| NE6·C1(b) | `ne6_c1b_shot_names_no_look_main_look` |
| NE6·C1(c) | `ne6_c1c_rule_change_look_wins` (quantity rule 7–12, value 8) |
| NE6·C1(d) | `ne6_c1d_condition_by_rule_4_gets_condition_look` |
| NE6·C1(e) | `ne6_c1e_shot_look_change_reaches_later_arrivals_only` (deny → next shot Condition → the one after refills the container, as T4·C2(b)) |
| NE6·C1(f) | `ne6_c1f_reclassify_keeps_look_back_to_template_restamps_in_its_step` (Main → Condition → Main keeps A; dropped on container 2; Back to template sets C; one undo restores A and both places) |
| NE6·C1(g) | `ne6_c1g_untemplated_arrival_gets_main_look` (watcher arrival) |
| NE6·C2 | unit: `mechanisms::develop::tests::mc_nd9_next_pin_state_every_cell`. Boundary: one test per cell, `ne6_c2_{following,look_pinned,pinned}_{person_writes,back_to_look,confirmation,redevelop}` (12). Each asserts state, `by_hand`, overrides, the four pins (current / unchanged) and the three counters on a native photo, after newer look, baseline and session revisions and a new `os_build` (L13, L14) |
| NE6·C3(a) | `ne6_c3a_look_revision_reaches_following_only` (+ unit `mc_nd9_reaches_every_state_and_change`) |
| NE6·C3(b) | `ne6_c3b_baseline_and_session_revisions_reach_following_and_look_pinned` (hash changes, revs = the new ones; the pinned row's `resolved_json` byte-identical) |
| NE6·C3(c) | `ne6_c3c_engine_identity_change_moves_nothing` (lane drained, files present; `set_os_build` + `restart_with_startup` + tick; hashes, render keys, counters, `change_seq`, native-lane job rows and preview files identical) |
| NE6·C4(a) | `ne6_c4a_person_write_on_published_native_photo_dirties_its_session` (P62's published flow; clean before, dirty after) |
| NE6·C4(b) | `ne6_c4b_same_value_again_moves_nothing_records_no_step` |
| NE6·C4(c) | `ne6_c4c_look_revision_on_native_following_photo_moves_adjusted_only` (+ unit `mc_nd9_counters_for_each_origin`) |
| NE6·C4(d) | `ne6_c4d_shadow_recipe_write_moves_adjusted_only` (`raw_state` gens unchanged) |
| NE6·C4(e) | `ne6_c4e_write_on_one_copy_dirties_only_its_session` |
| NE6·C5(a) | `ne6_c5a_confirmation_pins_the_frozen_lists_only` (real `confirm_as_shown`; following main, look-pinned condition with an older look revision, a Deleted third photo untouched) |
| NE6·C5(b) | `ne6_c5b_export_does_not_pin` |
| NE6·C5(c) | `ne6_c5c_pinned_photo_re_resolves_on_its_pins` (expected bytes = `mechanisms::develop::resolve` over the pinned revisions + the new layer + the current engine; a later look save leaves the hash) |
| NE6·C6(a) | `ne6_c6a_undo_redo_of_a_photo_layer_write` (state, hash, counters and `change_seq` after undo and after redo, step counts) |
| NE6·C6(b) | `ne6_c6b_undo_of_look_picker_on_pinned_photo` |
| NE6·C7(a) | `ne6_c7a_copies_follow_or_keep_the_look_revision_never_pinned` (four sources incl. pinned without mark → following, L18) |
| (L7, no row) | `ne6_l7_preset_edit_keeps_the_shots_look`: a supporting test for the amendment that guards C1's stamp |

## Assumptions
1. **L23 (delegated).** A Settings look id that no longer exists is stamped as it is, and the photo resolves with no
   look layer.
2. A null condition look stamps no look.
3. **A person's action on a photo the engine cannot resolve now** (no engine, hash pending, unreadable RAW) fails and
   stores nothing. **Back to template's re-stamp** in the same situation still writes:
   - the look and its current revision;
   - the state and mark the table gives;
   - a cleared stored recipe, so the next resolve computes it.

   It logs a warning unless the cause is no engine or hash pending. Back to template must never fail because of a
   photo's RAW: template arrival photos in tests are not readable scenes.
4. The undo check ("that photo already changed") compares only the person's fields: look, overrides, mark and pin
   state. The step itself restores the full state, including recipe, hash and keys.
5. `DevelopService::get` keeps PC-1's create-on-first-read for photos made before NE4 (NE4·C1(b) depends on it). Only
   `view` stopped creating.
6. A photo pinned before it was ever resolved and without cached `raw_info` gets a NULL baseline pin.
7. An automatic resolve emits no `DevelopChanged`, as in NE4: the window hears when the native preview lands.
   Person actions and propagation do emit it.
8. Tracker actor written as `opus`: this session runs on Claude Opus 5.5, as NE4 and NE5 did. The prompt's template
   said `codex`.

## Deviations
- **`Presets {` literal sites (L22, compile-required):** `core/services/phone_view.rs`, `core/mechanisms/template.rs`
  (tests), `apps/desktop/src-tauri/src/{lib.rs, commands/templates.rs}`, and 16 suite files: `cr10_set_orders`,
  `cr11_all_fields`, `cr11_comparisons`, `cr16_quick_framing`, `cr20_split_reframe`, `cr22_instant_commands`,
  `cr7_frame_position`, `cr8_rules_in_session`, `cr8_template_rules`, `lv2_current_shot`, `lv2_phone_http`,
  `lv2_phone_ops`, `t1_templates`, `t2_template_placement`, `t3_template_hand`, `t4_template_retake_shift`. Each adds
  only `look: None`. `bindings.ts` has no `Presets` type, so it was not regenerated.
- **Outside the Files list:**
  - `core/services/settings.rs`: the `development` validator must accept `main_look` and `condition_look`.
  - `testkit/tests/suite/p01_storage_identity.rs`: three `look_id` columns added to the expected schema.
- **Files listed but unchanged:**
  - `core/services/looks.rs`: propagation lives in `DevelopService` per L2.
  - `infra/settings_file.rs`: `DevelopSettings` is in `domain/develop.rs`, and the file already carries it.
- **`StoreTx` grew beyond L3's four methods:** `restore_photo_develop`, `bump_photo_develop`,
  `set_photo_develop_raw_info`, and the reads `develop_look`, `develop_baseline`, `develop_session_layer`. `Store`
  gained `template_container_look_set`. `DevelopStore` gained `set_new_photo_look` and `develop_rows_in`.
- `StepKind::Develop` boxes its two states (clippy `large_enum_variant`).
- **C3(c) compares only the native lane's job rows** (`develop_native`, `analyse_native`, `studio_cleanup`). A restart
  alone starts Capture One's `render_master` preparation, whether or not the engine identity changed. I checked this
  by running the test with `set_os_build` removed: the same job appears.
- `copy_develop` has no criterion row and no test.
- The `develop_get` command's write lock in src-tauri was left as is (outside Files). The service no longer writes on
  that read.

## Files changed (declared write perimeter, checkpoint `eb05b7bd`, 44 paths)
- **Production:**
  - `crates/core/src/domain/{develop.rs, template.rs}`
  - `crates/core/src/mechanisms/{develop.rs, template.rs}`
  - `crates/core/src/ports/{develop.rs, store.rs}`
  - `crates/core/src/services/{arrival.rs, develop.rs, history.rs, phone_view.rs, publish.rs, review.rs, settings.rs, template_placement.rs, template_rules.rs, templates.rs}`
  - `crates/infra/src/sqlite/{develop.rs, ensure.rs, store.rs}`
  - `crates/integrations/src/lib.rs`
  - `apps/desktop/src-tauri/src/{lib.rs, commands/templates.rs}`
- **Tests:**
  - `crates/testkit/tests/suite/native/{mod.rs, ne6_pinning.rs (new)}`
  - `crates/testkit/tests/suite/p01_storage_identity.rs`
  - the 16 literal-site suite files above
- **Docs:**
  - `docs/guide/{02_architecture.md, 04_change_impact.md}`
  - `docs/implementation/plans/NE6_following_and_pinning.md` (Tracker line, Review log)
- **Not in the checkpoint:** this handoff file.
- **Other state:** no archgraph in this repo, so no other recorded state. No mutation-probe files (flow.md: no
  mutation regime).

## Checkpoint SHA
`eb05b7bd` — `CHECKPOINT (not approved): NE6 following and pinning` (44 paths).

## Stamp
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | built (chunk-size notice only) |
| `cargo test --workspace --no-fail-fast` | 5 069 passed, 7 failed (see the four lines below) |
| ↳ `p01_storage_identity::c1a_open_creates_all_domain_columns` | Fixed: the schema list gained the three new `look_id` columns. The rule-table `look_id` ALTER moved after OP1's, so a fresh database puts it last. Re-run `p01_storage_identity::`: 20/20 |
| ↳ `native::ne4_shadow::ne4_c2a…` (2 `DevelopChanged`, want 1) | Fixed: the automatic resolve no longer emits, as NE4. Re-run `native::ne4_shadow::`: green |
| ↳ `p63_final_check_fixes::c1a`, `c3a` ("the claim did not happen: ops=[]") | Timing under the full-suite load. Re-run alone: green |
| ↳ `ucn_settings_log::ucn_c4a/b/c` | The known baseline: they fail only when cargo runs detached; this run was moved to the background at the 600 s tool limit |
| `cargo clippy --workspace --all-targets -- -D warnings` | 1 error, `large_enum_variant` on `StepKind`. Fixed by boxing the two states. Re-run: clean |
| `cargo fmt --all -- --check` | exit 0 |
| `cd apps/desktop && npm run typecheck` | clean |
| `npm test` | 354 files, 2 465 passed |
| After the fixes: `cargo test -p psm-testkit --test suite -- t1_templates:: t2_template_placement:: t3_template_hand:: t4_template_retake_shift:: cr8_ native:: cr32_query_plans p62_` | 225 passed |
| After the fixes: `cargo test -p psm-core` | 343 passed (incl. the 3 `mc_nd9_*` unit tests) |
| Final: `cargo test -p psm-testkit --test suite -- native::ne6_pinning::` | 34 passed. C1(g) was restored after the gate: a local edit had dropped it. C7(a)'s pin check was tightened to L18 |
| Final: `cargo clippy -p psm-testkit --all-targets -- -D warnings`; `cargo fmt --all -- --check` | clean; exit 0 |

## Manual try-out
This phase has no screen of its own. Picking a look, the Adjust controls and the look settings arrive with NE8, NE9
and NE11. What you can check now:
1. Start the app (`cd apps/desktop && npm run tauri -- dev`). Shoot or import into a session as usual: nothing
   changes on screen, and the Capture One workflow, export and publish behave as before.
2. Publish a session. Its photos are now pinned: in later phases, editing a look will no longer change how they
   look. Nothing is visible yet.
3. Undo and redo in a templated session (Back to template, reclassify) behave as before.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
