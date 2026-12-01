---
plan: CR10_rule_sets_and_order_per_set
role: implement
round: 1
state: DONE
date: 2026-11-30
actor: claude-opus-5.5 (pipeline-implementer, PSM_IMPLEMENTER=claude)
---
# Handoff — CR10 implement r1

Gate: intention RATIFIED; `CR9_rule_editor_and_session_fields` Tracker APPROVED; CR10 was NOT_STARTED. Three units worked
in order, each with its unit test commands and a checkpoint commit.

## What was built
- **Sets have their own order (U1).** A set (code: a rule) can keep its own final (publishing) order and its own
  shooting order. Until the Original's shots are reordered in a set, the set follows the Original (moving only an added
  shot just moves that shot); after that the order is the set's own until "Use the Original's order". A shot added to
  the Original later goes last in a set's own order; a removed shot leaves it (even though SQLite reuses the removed
  shot's row id). Placement, Next, the Main/publish order, the Mac's views and the phone all follow the set in use,
  because they all read the one order code (`mechanisms/template.rs::sequences`). A change of set mid-session keeps
  every placed photo in its shot, also when the two orders differ. An older database gains the two columns on open.
  The `template.rule` log line is now written only once the change is saved (`StoreTx::after_commit`), so a failed
  action logs nothing and the next read logs it. A set with no complete condition is called "New set" (older rows
  stored as "New rule" read "New set" without a data rewrite). New command `template_rule_order_reset`.
- **The set bar (U2).** Settings → Shooting templates → a type: above the cards a bar shows the open set (the
  **Original** first, "Used when no set matches"; a set shows its name, sentence and "n shots changed"),
  **Previous set** / **Next set** (stop at the ends), **Choose set** (a list: Original, then the sets in priority
  order with sentence and count; press one to jump; drag to change the priority), **+ Set**. The open set's name,
  conditions and **Delete set** (with "Delete the set “…”?", Keep / Delete) are edited in the bar; on the Original the
  bar shows the hint. In a set the cards are framed and a line says "Editing set …: changes apply only to … · Original"
  ("Original" goes back; an incomplete set says "not used until its conditions are complete"). × says what it does:
  **Delete shot** (with a confirmation) on the Original and on a set's added shot, **Leave out … in this set** (no
  confirmation) on a type shot in a set. The old Rules list under the cards and "Back to the template" are gone. A
  failed read says "Sets could not be read." quietly; the Original stays usable.
- **Order in a set, the word "set", quick crop (U3).** In a set every card but a left-out one can be dragged in either
  order; "Own order" and "Use the Original's order" show for the order on screen when it is the set's own. The Mac's
  Template window says "Set in use: <name>" / "Set in use: Original"; the phone's ⋯ drawer row is **Set**; the New
  session step says "These decide which set of the <type> template you shoot." A crop dragged right after moving the
  zoom slider is kept, and a preset changed while the zoom save was pending is not undone.

## Tests → criterion rows
| Row | Test |
|---|---|
| C1(a)–(e) | `crates/core/src/mechanisms/template.rs` `cr10_c1a_own_final_order`, `cr10_c1b_own_shooting_order_only`, `cr10_c1c_a_shot_added_to_the_original_later_goes_last`, `cr10_c1d_unknown_ids_and_repeats_are_dropped`, `cr10_c1e_a_left_out_shot_keeps_its_place_unnumbered` |
| C2(a)–(f) | suite `cr10_set_orders.rs` `cr10_c2a_…` – `cr10_c2f_…` |
| C3(a)–(d) | `cr10_c3a_a_matching_session_follows_the_set_orders`, `cr10_c3b_placement_and_the_main_order_follow_the_set`, `cr10_c3c_the_phone_follows_the_set_orders`, `cr10_c3d_the_original_is_unchanged_beside_it` |
| C4(a)–(b) | `cr10_c4a_a_change_of_set_keeps_photos_in_their_shots_across_orders`, `cr10_c4b_the_next_shots_follow_the_new_set_order` |
| C5(a) | `cr10_c5a_a_removed_original_shot_leaves_the_own_orders` |
| C6(a) | `cr10_c6a_an_older_database_gains_the_order_columns` |
| C7(a)–(b) | `cr10_c7a_the_log_line_is_written_only_after_commit`, `cr10_c7b_a_set_without_a_complete_condition_reads_new_set` |
| C8(a)–(b) | Vitest `cr10_set_bar.test.tsx` `cr10_c8a_…`, `cr10_c8b_…` |
| C9(a)–(b) | `cr10_c9a_…`, `cr10_c9b_…` |
| C10(a)–(d) | `cr10_c10a_…` – `cr10_c10d_…` |
| C11(a) | `cr10_c11a_dragging_in_the_list_sets_the_priority_at_once` |
| C12(a)–(c) | `cr10_c12a_…` – `cr10_c12c_…` |
| C13(a)–(c) | `cr10_c13a_…` – `cr10_c13c_…` |
| C14(a)–(d) | Vitest `cr10_set_orders.test.tsx` `cr10_c14a_…` – `cr10_c14d_…` |
| C15(a) | `features/workspace/__tests__/cr8_rule_in_use.test.tsx` `cr10_c15a_the_template_window_names_the_set_in_use` |
| C15(b) | `phone/__tests__/cr8_rule_in_use.test.tsx` `cr10_c15b_the_item_drawer_names_the_set_or_the_original` |
| C15(c) | `features/sessions/__tests__/cr9_new_session_properties.test.tsx` `cr10_c15c_the_new_session_hint_says_set` |
| C16(a)–(b) | Vitest `cr10_zoom_then_drag.test.tsx` `cr10_c16a_…`, `cr10_c16b_…` |

45 rows, 45 tests (5 inline, 16 suite, 24 Vitest). Core mechanism unit tests: only C1 (`effective`/`sequences`).

## Assumptions
1. **C3(c), the phone's shot list.** The phone lists its shots in **shooting order** (PH6, `phone_view.rs` via
   `current_shot::order`), so under `own` the list is T, C, B, A. The row's "shots ids in order C, A, T, B with
   `final_no` 1–4" is asserted as that list sorted by `final_no` (C1, A2, T3, B4), plus the list itself with its
   `(final_no, shoot_no)`, plus the current shot T. Changing the phone to list in final order would change PH6's
   behaviour outside this milestone. (Also under Deviations.)
2. Own lists are stored as JSON arrays of ids (`[3,1,1099511627777,2]`); `template_rule_save` writes both columns on
   every save (Delegated choice).
3. After-commit closures are `Box<dyn FnOnce() + Send>` and run after `commit()` succeeded **and** the connection lock
   is released (so a closure may use the store); `research_transaction` runs its queue the same way.
4. `rule_order_reset` only clears the list; the added shots keep their anchors (so the set falls back to ET2's order
   with the added shots where they were last anchored). A reset on an order that is not own is a harmless write.
5. Set bar layout (Delegated choices): the open-set block is separate from the "Choose set" button; the count sits under
   the sentence; Previous/Next stop at the ends (no wrap); the bar sits at the top of the template, above the toolbar.
6. The set colour is `--color-accent` (frame of `.template-cards`, the line's "Original", the open row in the list and an
   accent edge on the bar while a set is open).
7. The Original's row in the list also shows "Used when no set matches" and has an empty spacer where a set's handle is.
8. "Own order" (a small badge) and "Use the Original's order" sit beside the order switch; a left-out card shows no
   handle (Delegated choices).
9. `display_name`: a name always wins; with no name and no ready condition it is "New set"; otherwise `auto_name`.
10. C16 drives the shape dropdown without `@/test/select`'s polling (`waitFor` cannot poll under fake timers): the same
    clicks, the option found at once.

## Deviations
- **C3(c)** asserted in the phone's own (shooting) order, as Assumption 1.
- **`cr8_c11b_a_rule_cannot_reorder_the_type_shots` deleted** (the plan allowed rewrite or delete): `[B, A, T, C]` is now
  an accepted own order; CR10·C2(b) covers acceptance and C2(e) the new refusal.
- **`research_transaction`** (in `store.rs`, a declared file) also runs the after-commit queue, so no `StoreTx` path
  drops a queued line.
- **Earlier tests changed in behaviour, each with its clause (all listed by the plan):**
  - `t1_templates_editor.test.tsx` `t1_c6j`: × "Delete shot Container 2", confirmation "Delete shot" (RE4 amended).
  - `cr9_rules_editor.test.tsx`: C2(a)–(c), C5(a), C6(a)–(b) deleted (replaced by CR10·C8–C11); C3, C4, C7(a)–(e) open the
    set through the bar; C7(a) reads the sentence in the bar, C7(e) reads it there and "Name of set" (RE5).
  - `cr9_rule_shots.test.tsx`: `selectRule2` opens through the bar; C8(b) goes back with "Show the Original"; C9(b),
    C9(c) "Leave out … in this set" / "Delete shot Front" absent; C10(b) "Delete shot Top view" / "Delete shot"; the
    captured `DndContext` id is `template-sets`; C11(b): in U2 its handle list became `['Drag Top view']` (the set list's
    handle now lives in the closed popover), and in U3 its second half was removed and the test renamed
    `cr9_c11b_dragging_an_added_card_in_shooting_order` (the type card's drop is CR10·C14(c)) (RE4, RE6).
  - `features/workspace/__tests__/cr8_rule_in_use.test.tsx` → CR10·C15(a); `phone/__tests__/cr8_rule_in_use.test.tsx` →
    CR10·C15(b), and `cr8_c23c` keeps its assertion with the label "Set" (renamed `…_no_set_row`) (RU7 amended).
  - `phone/__tests__/lv3_drawers.test.tsx`: row `['Set', 'Original']` (RU7 amended).
  - `mechanisms/property_rules.rs` `cr8_c7d_rule_text_from_conditions`: "New set" (PR6 amended).
- **Construction-only edits (§3 Perimeter rule):** `p01_storage_identity.rs` (`template_rules` gains `final_order`,
  `shoot_order`); the two Rust `Rule {` literals (`store.rs` production read, `mechanisms/template.rs` test helper); the
  two TS `@/services/templateRules` mocks gain `templateRuleOrderReset` and the two base `rule2` fixtures gain
  `own_final: false, own_shooting: false` (the other four fixtures the plan counted spread `rule2`).
- `crates/core/src/ports/store.rs` also got its doc line for `template_rule_insert` reworded ("New set").

## Files changed
**U1 (`b75cab62`):** `crates/core/src/domain/template.rs`, `crates/core/src/mechanisms/template.rs`,
`crates/core/src/mechanisms/property_rules.rs`, `crates/core/src/services/template_rules.rs`,
`crates/core/src/ports/store.rs`, `crates/infra/src/sqlite/ensure.rs`, `crates/infra/src/sqlite/store.rs`,
`apps/desktop/src-tauri/src/commands/templates.rs`, `apps/desktop/src-tauri/src/lib.rs`,
`apps/desktop/src/services/bindings.ts` (regenerated), `apps/desktop/src/services/templateRules.ts`,
`crates/testkit/tests/suite/cr10_set_orders.rs` (new), `crates/testkit/tests/suite/main.rs`,
`crates/testkit/tests/suite/cr8_template_rules.rs`, `crates/testkit/tests/suite/p01_storage_identity.rs`,
`apps/desktop/src/features/settings/__tests__/cr9_rule_shots.test.tsx`,
`apps/desktop/src/features/settings/__tests__/cr9_rules_editor.test.tsx`, `docs/guide/02_architecture.md`,
`docs/guide/04_change_impact.md`, `docs/guide/05_working.md`.
**U2 (`ce5dae97`):** `apps/desktop/src/features/settings/SetBar.tsx` (new),
`apps/desktop/src/features/settings/RulesList.tsx` (removed), `apps/desktop/src/features/settings/TemplatesSection.tsx`,
`apps/desktop/src/styles/globals.css`, `apps/desktop/src/features/settings/__tests__/cr10_set_bar.test.tsx` (new),
`…/__tests__/cr9_rules_editor.test.tsx`, `…/__tests__/cr9_rule_shots.test.tsx`, `…/__tests__/t1_templates_editor.test.tsx`,
`docs/guide/01_product.md`, `docs/guide/02_architecture.md`.
**U3 (`791ede8e`):** `apps/desktop/src/features/settings/TemplatesSection.tsx`, `apps/desktop/src/styles/globals.css`,
`apps/desktop/src/features/workspace/TemplateInfoDialog.tsx`, `apps/desktop/src/phone/state.ts`,
`apps/desktop/src/features/sessions/SessionProperties.tsx`,
`apps/desktop/src/features/settings/__tests__/cr10_set_orders.test.tsx` (new),
`apps/desktop/src/features/settings/__tests__/cr10_zoom_then_drag.test.tsx` (new),
`…/settings/__tests__/cr9_rule_shots.test.tsx`, `…/workspace/__tests__/cr8_rule_in_use.test.tsx`,
`apps/desktop/src/phone/__tests__/cr8_rule_in_use.test.tsx`, `apps/desktop/src/phone/__tests__/lv3_drawers.test.tsx`,
`apps/desktop/src/features/sessions/__tests__/cr9_new_session_properties.test.tsx`, `docs/guide/01_product.md`,
`docs/guide/02_architecture.md`, `docs/guide/04_change_impact.md`.
**Close:** `docs/implementation/plans/CR10_rule_sets_and_order_per_set.md` (Tracker line, Review log), this handoff.
No tool-recorded state (no archgraph in this project). No mutation-probe files (flow §4: no mutation regime).

## Checkpoint SHA
1. U1 `b75cab62` — order per set, reset, `template.rule` after commit, New set.
2. U2 `ce5dae97` — set bar, set frame and line, × wording.
3. U3 `791ede8e` — order in a set, the word "set", zoom-then-drag fix.
4. Close — the checkpoint commit containing the plan's Tracker/Review log and this handoff (its SHA is the commit after
   `791ede8e` on this branch).

## Stamp
Unit commands (each green when run): U1 `cargo test -p psm-core --lib mechanisms::template::` (15 passed);
`cargo test -p psm-testkit --test suite -- cr10_set_orders:: cr8_template_rules:: cr8_rules_in_session::` (51 passed);
`cargo test -p psm-desktop export_bindings` (bindings regenerated; `npm run build` run after, see below);
`cargo clippy -p psm-core -p psm-infra -p psm-testkit -p psm-desktop --all-targets -- -D warnings` (clean). U2
`npx vitest run src/features/settings` (31 files / 181 tests), `npm run typecheck` (clean). U3 `npx vitest run
src/features/settings src/features/workspace src/features/sessions src/phone` (97 files / 699 tests), `npm run
typecheck` (clean).

Closing gate, once, one command after the other, on `791ede8e`:
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | built |
| `cargo test --workspace` | exit 0; suite 1775 passed, core 228, every crate green |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `tools/sidecar/build.sh --stub --test` | exit 0 (2/2 CTest) |
| `cd apps/desktop && npm run typecheck` | exit 0 |
| `npm test` | 194 files / 1417 tests passed |
Pre-existing failures: none.

## Manual try-out
On the dev app (`cd apps/desktop && PSM_DATA_DIR=$HOME/psm-corrections-dev npm run tauri -- dev`) or the work-Mac build:
1. Settings → Shooting templates → Armchairs. Above the cards the set bar shows **Original** ("Used when no set
   matches"). Press **Next set**: "Sets" opens, the cards get a frame and the line reads "Editing set Sets: changes apply
   only to Armchairs where Quantity is 1–5 · Original"; changed, added and left-out shots are marked. Press **Original**
   in the line: the Original's cards, no marks.
2. Press **+ Set** a few times (name each in "Name of set", give it a condition in the bar). **Choose set** → jump to
   one; drag a set above another in the list: that is its priority.
3. On the Original press × on a shot: "Delete … and its example photo?" (press **Keep**). In "Sets" press × on a shot:
   it is left out at once; **Bring back** returns it.
4. In "Sets", **Final order**: drag shot 4 before shot 2; **Shooting order**: drag the last shot first. "Own order" shows.
   Start a session for an armchair with Quantity 3: the Mac and the phone ask for the shots in the set's shooting order,
   and the Main photos (the publish order) follow its final order. An armchair with Quantity 8 uses the Original. In
   "Sets" press **Use the Original's order**: the set follows the Original again.
5. In the session the Template window says "Set in use: Sets"; the phone's ⋯ drawer row **Set** says "Sets" (or
   "Original").
6. Open an armchair session with Quantity empty, take two shots, set Quantity to 3: both photos stay in their shots
   with their framing; the next shots follow the set's order.
7. Move a shot's zoom slider and drag its crop at once: the crop stays where you dropped it.
8. The day's log (`~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log`) shows one
   `template.rule` line per change of set.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
