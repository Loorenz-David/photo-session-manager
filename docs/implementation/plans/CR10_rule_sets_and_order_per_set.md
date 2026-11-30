---
phase: CR10_rule_sets_and_order_per_set
title: Rule sets and order per set — the template's property rules shown and named as sets with the Original first; a set bar above the cards (Original, then the sets in priority order, each with its name, its condition sentence and how many shots it changes; previous/next; a list to jump and to drag the priority; + Set; the open set's name, conditions and delete edited there); the cards of a set framed under a line "Editing set … · Original"; × that says Delete shot (Original) or Leave out in this set; a set's own final and shooting order ("Own order", "Use the Original's order") that placement, Next, the Main/publish order and the phone follow; "Set in use" on the Mac and the phone; the template.rule line written after commit; a quick crop drag after the zoom slider kept
difficulty: high
projection: no
depends_on: [CR9_rule_editor_and_session_fields]
blocked_on: none
---
# CR10 — Rule sets and order per set (book 10G §12 rules 1–4, changelog D26)

**Tracker:** APPROVED (2026-11-30, opus; review r1 APPROVED_WITH_NOTES) — U1 `b75cab62`, U2 `ce5dae97`, U3 `791ede8e`; perimeter = declared files; Review-mode checks green (core 15, suite `cr10_set_orders` 16, Vitest 97 files / 699, typecheck); all 45 rows have a boundary test that fails on a wrong outcome; H1–H8 hold; 3 backlog notes.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
Book **10G §12 rules 1–4** (sets, moving through them, × that says what it does, order per set) on top of CR8/CR9, plus two
carry-overs:
(U1) **order per set and the service side** (§5 **ET6**, amended **ET4**, **RE1**, **RU5**, **PR6**): a set's own final and
shooting order stored as additive columns; the effective template uses them, so placement, Next, the Main/publish order
and the phone follow; a change of set mid-session still keeps every placed photo in its own shot; `template.rule` is
written only after the transaction commits (CR8 backlog); a new set is named "New set".
(U2) **the set bar** (§5 **RE5**, amended **RE4**): the Original first, then the sets; previous/next, the list (jump and
priority drag), + Set; the open set's name, conditions and delete in the bar; the set frame and the line; × wording.
The Rules list under the cards goes.
(U3) **order in a set, the word "set" and the zoom carry-over** (§5 **RE6**, amended **RU7**, **ZD**): every card of a set
can be dragged in either order ("Own order", "Use the Original's order"); "Set in use" on the Mac, "Set" on the phone,
the New session hint; a crop drag released within 300 ms of the zoom slider is kept (CR7 backlog).
**Not here:** all fields and "is any of" for every kind, comma decimals, "Fields could not be read" (10G §12 rule 5) and
the side-by-side comparison (rule 6): milestone `CR11_all_fields_and_comparison`. No design prototype (owner: the simple
style, existing components and tokens). Code and storage names stay `rule` (`template_rules`, `TemplateRulesService`,
`RuleDto`, the log line `template.rule`); only what the person reads says "set".

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 3 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR10·C<n>(<row>)`. Tests are named after their row (`cr10_c1a_<slug>`, Rust and TypeScript alike).
- **Open details:** read 10G §12 first, then `master_plan_corrections.md` §5 ET (ET4 amended, ET6), RE (RE1 amended, RE4
  amended, RE5, RE6), RU (RU5, RU7 amended), ZD, §6 (v7), §8 (v7); then pick the smallest option with the existing
  components and tokens. Record each under **Assumptions**.
- §3's Perimeter rule applies. It names the construction-only edits this plan expects.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR10_rule_sets_and_order_per_set.md`.
- **Implementer: Claude** (the orchestrator launches with `PSM_IMPLEMENTER=claude`). The plan sets no `implementer:` key.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Order per set (storage, effective template, service, older data), the reset command, `template.rule` after commit, "New set" (ET6, ET4, RE1, RU5, PR6) | 7 | 21 | yes (Rust core, infra, desktop commands; bindings; testkit; guide) |
| U2 | The set bar, the set frame and line, × wording (RE5, RE4) | 6 | 15 | yes (TypeScript Mac; CSS; guide) |
| U3 | Dragging in a set and Own order (RE6); "set" on the Mac, the phone and New session (RU7); the zoom-then-drag fix (ZD) | 3 | 9 | yes (TypeScript Mac and phone; guide) |
| **Total** | | **16** | **45** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §3, **§4.9, §4.10, §4.11, §5 PR (PR6 amended), ET (ET4 amended, ET6), RU (RU5, RU7
  amended), RE (RE1 amended, RE4 amended, RE5, RE6), ZD**, §6 (v7), §8 (v7), §9.
- Book `10G` **§12 whole** (it amends §11 rules 1, 2, 6), §11, §3; changelog D26.
- `plans/CR8_property_rules.md` and `plans/CR9_rule_editor_and_session_fields.md` §What planning found and their Review
  logs (their assumptions are binding here).
- `docs/implementation/backlog_corrections/CR7_simple_view_and_frame_position.md` (the zoom note) and
  `CR8_property_rules.md` (the log-line note).
- Guide: `02_architecture.md` §Shooting templates, `04_change_impact.md` §Shooting templates, `05_working.md` (the
  `template.rule` row).

## What planning found (verified in code)
- **The order of a rule is anchors only today.** `mechanisms/template.rs::sequence` (:113) places the base containers by
  `final_no`/`shoot_no` and each added shot after its anchor; `rule_shots_order_set` (`services/template_rules.rs:652`)
  refuses any list whose type ids are not in the base's order ("a rule cannot reorder the type's shots"). ET6 keeps the
  anchors as the path while a set follows the Original, and adds an own list per order.
- **Every reader goes through one door.** `current_shot::template_of` → `template_rules::settle` → `effective` (CR8 RU1),
  so placement, Next, Main renumbering (`main_positions`, P7) and the phone's session view follow whatever `effective`
  returns: ET6 only has to change `sequences`. The editor's `RuleShotView.final_index`/`shoot_index` come from the same
  `sequences` (`template_rules.rs:320`).
- **Container rowids are reused.** `template_containers.id` is `INTEGER PRIMARY KEY` without `AUTOINCREMENT`; removing the
  container with the largest id and adding one gives the new one the same id. So a removed container's id must leave
  every own list in the same transaction (ET4 amended, `store.rs::template_rules_forget_container` :362), or a later
  container would take the removed one's place instead of going last.
- **The remap is by container identity.** `remap` (`template_rules.rs:749`) maps each slot through the stored
  `(final_no, container_id)` pairs to the container's number in the new effective template; it never assumes the orders
  agree. CR10·C4 proves it with orders that differ.
- **The log line is written inside the caller's transaction** (`settle`, `template_rules.rs:822`); `SqliteStore::transaction`
  (`store.rs:2988`) is the only `Store` and `SqliteTx` (`store.rs:1124`) the only `StoreTx`, so an after-commit queue on
  `SqliteTx`, run by `transaction` after `commit()` succeeds, reaches every caller. `drop_on_container`
  (`template_placement.rs:808`) reads the template, then fails with `InvalidValue("no container <n>")` for an unknown
  number: a public action that rolls back after `settle` (CR10·C7(a)).
- **The stored auto name.** `template_rule_insert` writes `'New rule'` (`store.rs:1155`) and `rule_text` returns "New rule"
  (`mechanisms/property_rules.rs:253`). RE1 (amended) shows "New set" for a set with no ready condition at read, so no
  stored row needs rewriting.
- **The editor.** The Rules list (`RulesList.tsx`) sits under `.template-cards`; selecting a rule's row
  (`aria-pressed`) turns the cards into its shots (`TemplatesSection.tsx` `selectedRule`, `ruleCard`); "Back to the
  template" is a toolbar button; the type card's × is `RemoveButton` (popover "Remove <title> and its example photo?",
  Keep / Remove); a type card in a rule has no drag handle (`useSortable({disabled: typeInRule})`) and `dragEnd` ignores
  a drop whose active card is not `added`. `RuleConditions.tsx` renders the conditions and is reused unchanged inside
  the set bar (CR11 widens it).
- **Every place a person reads "rule"** (searched over `apps/desktop/src`, components and texts): `RulesList.tsx` (heading
  "Rules", hint, "+ Rule", "Name of rule n", "Drag rule …", "Delete rule …", "Delete the rule “…”?", "Rules could not be
  read."), `TemplatesSection.tsx` ("Back to the template"), `features/workspace/TemplateInfoDialog.tsx:26` ("Rule in
  use: …", "… template (no rule applies)"), `phone/state.ts:400` (row "Template"), `features/sessions/SessionProperties.tsx:40`
  (hint "These decide which of the … template's shots you take."), and the auto name "New rule". No other component
  renders a rule's name or the word.
- **Fixtures by type** (counted with `grep`): Rust `Rule {` literals: 2 (`store.rs:243` production read,
  `mechanisms/template.rs:491` inline test helper); `RuleView {` literals: 1 (production); TS `Rule` fixtures: lines
  with `display_name:` = 5 in `cr9_rules_editor.test.tsx`, 1 in `cr9_rule_shots.test.tsx`; `vi.mock('@/services/templateRules'`
  export lists: 2 (`cr9_rules_editor.test.tsx`, `cr9_rule_shots.test.tsx`); `p01_storage_identity.rs` `template_rules`
  column list: 1.

## Shared for all units
- **Suite (U1):** `crates/testkit/tests/suite/cr10_set_orders.rs` copies CR8's `cr8_rules_in_session.rs` fixtures
  (`app`, `templates`, `rules`, `def`, `shop`, `presets`, `table` = A "Front", B "Side" Square zoom 30, C "Detail" with
  ids ascending; `abc`, `cond`, `keep`, `rule`, `r2` = set "Extensions is 2": B zoom 10, added split T "Top view",
  anchors final after A and shooting after C, i.e. final A1 T2 B3 C4, shooting A1 B2 C3 T4; `session`, `value`, `view`,
  `phone`, `current`, `framed`, `place`, `main_order`, `hand`, `rect`, `numbers`, `logged`, `rule_lines`) and CR8's `db`
  (`cr8_template_rules.rs`). New helper `own(a, r, t)` = r2 plus `rule_shots_order_set(r, Final, [C, A, T, B])` and
  `rule_shots_order_set(r, Shooting, [T, C, B, A])`: effective final C1 A2 T3 B4, shooting T1 C2 B3 A4, i.e. `(id,
  final_no, shoot_no)` = C(1,2), A(2,4), T(3,1), B(4,3).
- **Vitest (U2, U3):** mocks as `cr9_rule_shots.test.tsx:16–40` (the `DndContext` capture keyed by `id`: `'template-sets'`
  for the set list, else the cards), with `templateRuleOrderReset` added to the `@/services/templateRules` mock.
  `getTemplate` → `t()` = `{id: 8, item_type: 'Armchairs', containers: [A = c(1, 'Front'), B = c(2, 'Side'), C =
  c(3, 'Detail')]}` (final and shooting 1–3). `T = 1099511627777`. Sets (`Rule` DTOs, `own_final: false`,
  `own_shooting: false` unless stated):
  - `sets`: id 41, position 1, name "Sets", `display_name` "Sets", `sentence` "Armchairs where Quantity is 1–5", usable,
    one condition `{key: custom.quantity, label: Quantity, kind: choice, test: any_of, values: ["1","2","3","4","5"],
    unit: null, state: ready, stale_values: []}`; shots (final order) A `template` (final_no 1, shoot_no 1, indexes 1/1),
    T `added` "Top view" (final_no 2, shoot_no 3, indexes 2/4), B `changed` zoom 10 (final_no 3, shoot_no 2, indexes
    3/2), C `left_out` (final_no 0, shoot_no 0, indexes 4/3): three shots changed.
  - `round`: id 42, position 2, name null, `display_name` "Shape is Round", `sentence` "Armchairs where Shape is Round",
    shots A, B, C all `template`: no changes.
  - `newSet`: id 46, `display_name` "New set", `sentence` "Armchairs: add a condition", usable false, no conditions,
    shots A, B, C `template`.
  - `five`: ids 41–45, positions 1–5, names "Sets", "Two", "Three", "Four", "Five" (each shots A, B, C `template`, Four's
    B `changed` zoom 20).
  - `ordered` (U3): id 41 "Sets", shots final A(1), T(2), B(3), C(4), shooting A1 B2 C3 T4, T `added`, the others
    `template`, no left-out.
- **Core mechanisms (unit tests allowed):** `mechanisms/template.rs::effective` / `sequences` with own lists (CR10·C1).

## Unit 1 — Order per set and the service side (10G §12 rule 4; ET6, ET4, RE1, RU5, PR6)

**Unit id:** `CR10·U1` · **Rows:** CR10·C1–C7 · **Changes app files:** yes

### Goal
A set keeps its own final and its own shooting order once its Original shots are reordered in it, and goes back with a
reset; the effective template (and so placement, Next, Main/publish order, the phone and the editor's view) uses the own
orders; a shot added to the Original later goes last; a shot removed leaves them; an older database opens; the change of
set remaps by identity; `template.rule` is written after commit; a new set reads "New set".

### Read first
- `crates/core/src/mechanisms/template.rs` (`sequence`, `sequences`, `effective`, its CR8 tests),
  `crates/core/src/domain/template.rs` (`Rule`, `RuleView`), `crates/core/src/services/template_rules.rs`
  (`rule_view`, `rule_shots_order_set`, `settle`, `remap`), `crates/core/src/ports/store.rs` (`StoreTx`).
- `crates/infra/src/sqlite/{ensure.rs (ensure_template_columns, ensure_template_rule_tables), store.rs
  (template_rules_read :227, template_rule_insert :1155, template_rule_save :1161, template_rules_forget_container :362,
  transaction :2988, SqliteTx)}`.
- `apps/desktop/src-tauri/src/commands/templates.rs` (`rules_run`, `RuleDto`), `src-tauri/src/lib.rs` (`specta_builder`).
- Tests `crates/testkit/tests/suite/{cr8_template_rules.rs (db, TABLES, c14a), cr8_rules_in_session.rs}`.

### Files
- **New:** `crates/testkit/tests/suite/cr10_set_orders.rs` (C2–C7) and its `mod` line.
- **Edited:**
  - `crates/core/src/domain/template.rs`: `Rule` + `final_order`, `shoot_order`; `RuleView` + `own_final`, `own_shooting`.
  - `crates/core/src/mechanisms/template.rs`: `sequences` with own lists (ET6); inline rows `cr10_c1…`.
  - `crates/core/src/mechanisms/property_rules.rs`: `rule_text` "New set" (PR6 amended).
  - `crates/core/src/services/template_rules.rs`: `rule_shots_order_set` (RE1 amended), `rule_order_reset`, the view's
    `own_final`/`own_shooting` and "New set" display, `settle` queues the log line (RU5).
  - `crates/core/src/ports/store.rs`: `StoreTx::after_commit`.
  - `crates/infra/src/sqlite/ensure.rs`: the two columns; `crates/infra/src/sqlite/store.rs`: read/write them, the insert's
    auto name, `template_rules_forget_container` (ET4 amended), the after-commit queue.
  - `apps/desktop/src-tauri/src/commands/templates.rs`: `RuleDto` + `own_final`, `own_shooting`; command
    `template_rule_order_reset`; `src-tauri/src/lib.rs` registration; `apps/desktop/src/services/bindings.ts`
    (regenerated); `apps/desktop/src/services/templateRules.ts` (`templateRuleOrderReset`).
- **Construction-only edits expected:** the 2 Rust `Rule {` literals gain `final_order: None, shoot_order: None`;
  `p01_storage_identity.rs`'s `template_rules` column list gains `final_order`, `shoot_order`; the 2 TS
  `@/services/templateRules` mocks gain `templateRuleOrderReset: vi.fn()` and the 6 TS `Rule` fixtures gain
  `own_final: false, own_shooting: false` (U2 changes those files anyway).
- **Earlier tests expected to change in behaviour:**
  - `cr8_template_rules.rs` `cr8_c11b_a_rule_cannot_reorder_the_type_shots`: the list `[B, A, T, C]` is now accepted (an
    own final order, ET6). Rewrite it as the new refusal (a list missing a shot), or delete it: CR10·C2(b), C2(e) cover
    both halves. Say which in the handoff.
  - `mechanisms/property_rules.rs` `cr8_c7d_rule_text_from_conditions`: the text with no ready condition is "New set".

Guide:
- `02_architecture.md` §Shooting templates: the effective template with a set's own orders (ET6), `rule_order_reset`,
  `StoreTx::after_commit`.
- `04_change_impact.md` §Shooting templates: "removing a type container ↔ its id leaves every set's own order (rowids are
  reused)"; "`template.rule` is queued with `after_commit`: a new caller of `settle` needs nothing more".
- `05_working.md`: the `template.rule` row says the line is written once the change is saved (a failed action writes
  none).

### Core mechanisms
`effective` / `sequences` with own lists (ET6): CR10·C1.

### Ordered tasks
1. **Domain and storage** (ET6): `Rule.final_order`, `Rule.shoot_order` (`Option<Vec<i64>>`, `#[serde(default)]`);
   `ensure_template_rule_tables` adds `template_rules.final_order TEXT` and `template_rules.shoot_order TEXT` when missing
   (`has_column` + `ALTER TABLE … ADD COLUMN`, as `ensure_template_columns`); `template_rules_read` reads them (NULL →
   `None`, else the JSON array), `template_rule_save` writes them.
2. **Sequences** (ET6): an order with an own list = its ids that are still shots of the set, in order, without
   duplicates, then the set's other shots in the anchored order; no list = today's anchored sequence. `effective` and
   `rule_view` use it unchanged otherwise.
3. **Service** (RE1 amended): `rule_shots_order_set` checks "every shot of the set exactly once"; keeps anchors when the
   set has no own list for that order and the base ids keep the Original's relative order; else stores `ids` as the own
   list. `rule_order_reset(rule_id, order)` clears it. The view gains `own_final`/`own_shooting`; `display_name` = name,
   else "New set" when no condition is ready, else `auto_name`. `rule_text` returns "New set"; `template_rule_insert`
   writes `'New set'`.
4. **Removal** (ET4 amended): `template_rules_forget_container` also removes the container id from every own list of the
   template's rules.
5. **After commit** (RU5 amended): `StoreTx::after_commit(&mut self, run: Box<dyn FnOnce() + Send>)`; `SqliteTx` keeps a
   queue; `SqliteStore::transaction` runs it in order after `commit()` returns `Ok`, and drops it when `op` or the commit
   fails. `settle` queues its `tracing::info!` (target `psm::templates`, text unchanged).
6. **Command and wrapper:** `template_rule_order_reset(rule_id, shooting: bool) -> Vec<RuleDto>`; `RuleDto.own_final`,
   `own_shooting`; registration; bindings (`npm run build` once, then `cargo test -p psm-desktop export_bindings`);
   `templateRuleOrderReset(ruleId, shooting)`.
7. Tests; guide.

### Criteria (7 criteria, 21 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR10·C1(a) | `effective` (inline, `mechanisms/template.rs`) | base A1 B2 C3 (shooting A1 B2 C3); a rule with added T (final after A, shooting after C), `final_order = [C, A, T, B]`, `shoot_order = None` | containers in final order with `(id, final_no, shoot_no)`: C(1,3), A(2,1), T(3,4), B(4,2) | ET6, Invariant ET |
| CR10·C1(b) | same | the same rule with `final_order = None`, `shoot_order = [T, C, B, A]` | A(1,4), T(2,1), B(3,3), C(4,2) | ET6 (each order on its own) |
| CR10·C1(c) | same | `final_order = [C, A, T, B]`; the base gains D (final_no 4, shoot_no 4), not in the list | final order C, A, T, B, D with `final_no` 1–5; D's `shoot_no` 5 | ET6 ("a shot added to the Original later goes at the end"), 10G §12 rule 4 |
| CR10·C1(d) | same | `final_order = [C, 99, A, T, B, C]` (99 is no shot of the set; C twice) | final order C, A, T, B (`final_no` 1–4) | ET6 (unknown ids and repeats are dropped) |
| CR10·C1(e) | same | B left out; `final_order = [C, B, A, T]` | final order C, A, T (`final_no` 1–3); B absent; `shoot_no` 1–3 without gaps | ET6, ET2 step 3 (left-out shots keep their place in the list and are not numbered) |
| CR10·C2(a) | `TemplateRulesService` (suite `cr10_set_orders.rs`) | `shop`; `table`; `r2`; `rule_shots_order_set(r, Final, [A, B, T, C])`; then the Original reordered `containers_reorder(t, [C, B, A])` | after the first call the set's view: `own_final` false, shots by `final_index` A, B, T, C; after the reorder: C, B, T, A (T still after B: the set follows the Original) | RE1 (amended: an added-only move keeps following), ET6 |
| CR10·C2(b) | same | `r2`; a second set `r3` (Extensions is 1, nothing else); `rule_shots_order_set(r, Final, [C, A, T, B])` | r2's view `own_final` true, `final_index` order C, A, T, B; the Original (`templates.get`) still A1 B2 C3; r3's view order A, B, C | RE1 (amended), 10G §12 A20 ("the Original and other sets are unchanged") |
| CR10·C2(c) | same | after (b): `rule_shots_order_set(r, Shooting, [T, C, B, A])` | `own_shooting` true; shots by `shoot_index` T, C, B, A; `own_final` still true | ET6 (two own orders) |
| CR10·C2(d) | same | after (c): `rule_order_reset(r, Final)` | `own_final` false; `final_index` order A, T, B, C (T back after A); `own_shooting` true and the shooting order unchanged | RE1 (reset), 10G §12 rule 4 ("Use the Original's order") |
| CR10·C2(e) | same | `r2`; each of `[A, T, B]`, `[A, T, B, C, C]`, `[A, T, B, C, 999]` as a Final order | each `InvalidValue("the order must list every shot of the set once")`; `rules(t)` equal before and after | RE1 (amended table) |
| CR10·C2(f) | same | `r2` with C left out (`rule_shot_set(r, C, {left_out: true, …})`); `rule_shots_order_set(r, Final, [C, A, T, B])` | accepted; view: C first (`final_index` 1, mark `left_out`, `final_no` 0); the effective template (`effective` through a session of a table with Extensions 2, `view(..).containers`) final A1 T2 B3 | ET6, RE1 (left-out shots are listed) |
| CR10·C3(a) | a session of a matching item (suite) | `own(a, r, t)`; a table item with Extensions 2 and its session; no arrival | `numbers(view.containers)` = `[(C,1,2), (A,2,4), (T,3,1), (B,4,3)]`; `view.next_shot` = `Some(1)`; `current(..)` is T | ET6, RU1 (Next follows the set's shooting order), 10G §12 A20 ("asks for … those orders") |
| CR10·C3(b) | same | then four photos arrive, each framed (`framed(a, s, 1, 4)`) | p1 in T (slot 3), p2 in C (slot 1), p3 in B (slot 4), p4 in A (slot 2), all Main; `main_order` = `[p2, p4, p1, p3]` | ET6, RU1, P7 (the Main list = the publish/export order, 10G §4 rule 2), 10G A20 ("publishes in those orders") |
| CR10·C3(c) | the phone's session view (suite `phone`) | as (a) | `shots` ids in order C, A, T, B with `final_no` 1–4; the current shot is T | ET6, RU7 (the phone shows the set in use's shots) |
| CR10·C3(d) | the Original beside it | same app; a table item with Extensions 1 and its session; three photos arrive (framed) | `current` was A before the first; photos in A, B, C (slots 1, 2, 3); `main_order` in that order | 10G A20 ("the Original … unchanged") |
| CR10·C4(a) | a change of set mid-session with different orders (suite) | `own(a, r, t)`; a table item with Extensions empty and its session; p1, p2 arrive (framed: A slot 1, B slot 2); then `value(item, extensions, 2)`; then `view` | p1 slot 2 and p2 slot 4 (A's and B's numbers in the set), both Main, `rect` of p2 still B's type framing (`b_type()`); `main_order` = `[p1, p2]`; `current` is C (held, in the set and untaken, CS1) | RU3 (verified with differing orders), Invariant RU, 10G A15 |
| CR10·C4(b) | same | then p3, p4 arrive (framed) | p3 in C (slot 1), p4 in T (slot 3); `main_order` = `[p3, p1, p4, p2]` | RU3, ET6, CS1 |
| CR10·C5(a) | removing and re-adding an Original shot (suite) | `own(a, r, t)` (C has the largest id); `container_remove(C)`; then `container_add(t, None)` → D | after the removal the set's view (`final_index`) is A, T, B and the shooting T, B, A; D's id equals C's old id (precondition, asserted); after the add the final order is A, T, B, D and the shooting T, B, A, D; `own_final` and `own_shooting` still true | ET4 (amended: the removed id leaves the own lists), ET6 ("goes at the end"), 10G §12 rule 4 |
| CR10·C6(a) | an older database (suite) | `table`; `r2`; then `ALTER TABLE template_rules DROP COLUMN final_order` and `… DROP COLUMN shoot_order` (CR7 precedent `c8a`); `kill_and_restart` | both columns exist again (`PRAGMA table_info`); `rules(t)` gives r2 with `own_final` false, `own_shooting` false and the shots as before the drop; a table session with Extensions 2 has final A1 T2 B3 C4 | ET5, ET6 (older data), §3 Data |
| CR10·C7(a) | the log line after commit (suite, `logged`) | `r2`; a table item with Extensions empty, its session, p1 arrives (framed); `value(item, extensions, 2)`; `drop_on_container(&hand(a), p1.id, 99)` | the drop returns `InvalidValue("no container 99")` and its captured log has no `template.rule` line; the next `view(a, s)` logs exactly `["template.rule session=<s> rule=<r> reason=first"]` | RU5 (amended), CR8 backlog note |
| CR10·C7(b) | the set's name (suite) | `rule_add(t)`; then a set whose stored `auto_name` is set to `'New rule'` by SQL (no condition) | the new set's `display_name` "New set" and `sentence` "Table: add a condition"; the older row's `display_name` "New set" | PR6 (amended), RE1 (view), 10G §12 rule 1 ("shown and named a set") |

### Delegated choices
- How the own list is stored in the JSON (`[1, 2, …]`) and whether `template_rule_save` writes the columns every time.
- Whether the after-commit closures are `Box<dyn FnOnce() + Send>` or `Box<dyn FnOnce()>` (one thread either way).

### Notes
- ET6's sequence is the only order code: the editor view, `effective` and so every session reader share it.
- A drag that reorders a set's own order **mid-session** moves no placed photo by number (RU2 "the same rule, other
  slots": 10G §7 as for the Original today); placement of new shots follows the new order (§8 v7).
- `own(a, r, t)` calls the service twice; the two writes are what the editor does (U3).

### Unit test commands
- `cargo test -p psm-core --lib mechanisms::template::`
- `cargo test -p psm-testkit --test suite -- cr10_set_orders:: cr8_template_rules:: cr8_rules_in_session::`
- `cd apps/desktop && npm run build` (once), then `cargo test -p psm-desktop export_bindings`
- `cargo clippy -p psm-core -p psm-infra -p psm-testkit -p psm-desktop --all-targets -- -D warnings`

## Unit 2 — The set bar, the frame and the line, × wording (10G §12 rules 1–3; RE5, RE4)

**Unit id:** `CR10·U2` · **Rows:** CR10·C8–C13 · **Changes app files:** yes

### Goal
Above the cards a set bar: the open set (name, condition sentence, number of changed shots), previous/next, "Choose set"
opening the list (Original first, then the sets in priority order; jump; drag the priority), "+ Set"; the open set's
name, conditions (`RuleConditions`, unchanged) and delete in the bar. In a set the cards are framed and a line says
"Editing set …: changes apply only to … · Original". × reads Delete shot (Original, with a confirmation) or Leave out in
this set (no confirmation). The Rules list under the cards and the "Back to the template" button go.

### Read first
- `apps/desktop/src/features/settings/{TemplatesSection.tsx, RulesList.tsx, RuleConditions.tsx}`, `components/ui/{popover.tsx,
  button.tsx, input.tsx}`; `styles/globals.css` (`.template-cards`, `.template-card[data-mark]`, tokens).
- `master_plan_corrections.md` §5 **RE5**, **RE4** (amended), §6 (v7).
- Tests `features/settings/__tests__/{cr9_rules_editor.test.tsx, cr9_rule_shots.test.tsx, t1_templates_editor.test.tsx}`.

### Files
- **New:** `apps/desktop/src/features/settings/SetBar.tsx` (`SetBar`); `apps/desktop/src/features/settings/__tests__/cr10_set_bar.test.tsx`
  (C8–C13).
- **Removed:** `apps/desktop/src/features/settings/RulesList.tsx` (its parts move into `SetBar.tsx`).
- **Edited:** `TemplatesSection.tsx` (renders `SetBar` above the cards, the line, `data-set-frame`, × wording; no "Back to
  the template"); `styles/globals.css` (`.set-bar`, `.set-line`, `.template-cards[data-set-frame]`, existing tokens).
- **Earlier tests expected to change in behaviour** (each listed in the handoff with its clause):
  - `t1_templates_editor.test.tsx` `t1_c6j…`: the × is "Delete shot Container 2" and the confirmation's button "Delete
    shot" (was "Remove Container 2" / "Remove").
  - `cr9_rules_editor.test.tsx`: the rules are reached through the set bar. C2(a)–(c), C5(a), C6(a)–(b) (the list's
    heading, "+ Rule", "Name of rule n", "Drag rule …", "Delete rule …", "Rules could not be read.") are replaced by
    CR10·C8–C11 and deleted; C3, C4, C7(a)–(e) keep their assertions on conditions and saves and open the set through
    the bar ("Choose set", the set's row).
  - `cr9_rule_shots.test.tsx`: `selectRule2` opens the set through the bar; C8(b) goes back with "Show the Original"; C9(b),
    C9(c) use "Leave out <title> in this set" and "Delete shot Front" (absent); C10(b) uses "Delete shot Top view" /
    "Delete shot"; the `DndContext` id is `template-sets`. C11(b)'s second half (a type card's drop makes no call, only T
    has a handle) changes in U3 (CR10·C14).

Guide: `01_product.md` (the Shooting template row: sets, the set bar, the frame and the line, × wording);
`02_architecture.md` §Shooting templates (`SetBar.tsx` replaces `RulesList.tsx`).

### Core mechanisms
None.

### Ordered tasks
1. **`SetBar`** (RE5): props from `TemplatesSection` (template, sets, failed, the open set id or `null` = Original,
   `onOpen`, `onSets`, `change`). Bar: "Previous set" / "Next set" (disabled at the ends), the open set's name, sentence
   and count, "Choose set" (a `Popover` with the list), "+ Set". List (`aria-label="Sets"`, its own `DndContext
   id="template-sets"`, vertical sortable over set ids): the Original row first (no handle), then each set (handle
   "Drag set <name>"); a row's button (accessible name = the set's name, `aria-current` on the open set) opens it and
   closes the list. The open set's panel (not the Original): "Name of set" input (as CR9's name input), `RuleConditions`,
   "Delete set <name>" with the confirmation. The Original's panel: the hint (§6). "Sets could not be read." (no alert)
   when the read fails, and no "+ Set".
2. **Cards in a set** (RE4 amended): `data-set-frame` on `.template-cards`; the line `data-testid="set-line"` above the
   cards with the button "Original" (`aria-label="Show the Original"`); × per §6: Original and added cards "Delete shot"
   (confirmation), type cards in a set "Leave out in this set" (no confirmation).
3. Remove `RulesList.tsx` and the toolbar's "Back to the template"; change the earlier tests listed; tests; guide.

### Criteria (6 criteria, 15 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR10·C8(a) | the set bar (Vitest `cr10_set_bar.test.tsx`, `TemplatesSection`, type "Armchairs") | `templateRulesList(8)` → `[sets, round]`; open; press "Choose set" | the bar shows "Original" and "Used when no set matches" as the open set; the list's rows in order "Original", "Sets", "Shape is Round"; the Sets row shows "Armchairs where Quantity is 1–5" and "3 shots changed", the Round row "No changes"; the cards are A, B, C with no `data-mark`, and `.template-cards` has no `data-set-frame` | RE5, 10G §12 rules 1–2 (Original first, each set's name, sentence and count) |
| CR10·C8(b) | same | `templateRulesList` rejects | the bar shows "Sets could not be read." and no element with `role="alert"`; no "+ Set"; the cards A, B, C are shown and editable (Shape picker present) | RE5 (a failed read never blocks the Original) |
| CR10·C9(a) | moving through the sets | `[sets, round]`; press "Next set", "Next set", then "Previous set" twice | after the first press the open set is Sets (cards A, T, B, C by `final_index`); after the second, "Shape is Round" and "Next set" is disabled; after the two "Previous set", the Original and "Previous set" is disabled | RE5, 10G §12 rule 2 ("arrows step to the previous/next set") |
| CR10·C9(b) | the list jumps | `five`; press "Choose set", then the row "Four" | the open set is Four (its name in the bar, its B card `data-mark="changed"`); the list is closed | RE5, 10G §12 A18 |
| CR10·C10(a) | + Set | `[]`; `templateRuleAdd` → `[newSet]`; press "+ Set" | `templateRuleAdd(8)` once; the open set is "New set"; "Name of set" has placeholder "New set" and value ""; one empty condition row ("Property of condition 1", nothing chosen) | RE5, 10G §12 rule 2 ("+ Set adds one") |
| CR10·C10(b) | naming in the bar | `[sets]`; open Sets; in "Name of set" type "Small sets", press Enter | `templateRuleNameSet(41, "Small sets")` once | RE5 (name edited in the set bar), RE1 |
| CR10·C10(c) | deleting in the bar | `[sets]`; open Sets; press "Delete set Sets"; "Keep"; again; "Delete" (`templateRuleDelete` → `[]`) | the popover reads "Delete the set “Sets”?"; after Keep no call; after Delete `templateRuleDelete(41)` once; the open set is the Original | RE5, 10G §12 rule 2 ("delete … in the set bar"), §11 rule 6 (with a confirmation) |
| CR10·C10(d) | the Original's panel | `[sets]` | with the Original open: no "Name of set", no "Property of condition 1", no "Delete set …"; the hint "A set changes the shots for items with given properties. Items that match no set use the Original." | 10G §12 rule 1 ("no conditions, always present, never deleted") |
| CR10·C11(a) | priority by drag | `[sets, round]`; "Choose set"; play the list's drag end `{active: 42, over: 41}` | `templateRulesReorder(8, [42, 41])` once; the rows show Original, Shape is Round, Sets at once; there is no "Drag set Original" | RE5, 10G §12 rule 2 ("priority (drag in the list)"), §11 rule 3 |
| CR10·C12(a) | the frame and the line | `[sets]`; open Sets | `.template-cards` has `data-set-frame`; `set-line` reads "Editing set Sets: changes apply only to Armchairs where Quantity is 1–5 · Original"; B "Changed", T "Added", C "Left out" with "Bring back Detail" | RE5, RE4, 10G §12 A17 |
| CR10·C12(b) | back to the Original | after (a): press "Show the Original" | cards A, B, C; no `data-set-frame`, no `set-line`, no `data-mark` | RE5, 10G §12 A17 ("stepping back shows the Original with no marks") |
| CR10·C12(c) | a set not used yet | `[newSet]`; open New set | `set-line` reads "Editing set New set: not used until its conditions are complete · Original" | RE5, RE1 (`usable`) |
| CR10·C13(a) | × on the Original | `removeContainer` → `t()` without A; press "Delete shot Front"; "Keep"; again; "Delete shot" | the popover reads "Delete Front and its example photo?"; after Keep no call; then `removeContainer(1)` once | RE4 (amended), 10G §12 rule 3, A19 |
| CR10·C13(b) | × in a set | `[sets]`; open Sets; press "Leave out Front in this set" | `templateRuleShotSet(41, 1, {left_out: true, split: false, shape: null, zoom: 0, frame_position: {x: 50, y: 50}})` once, with no popover | RE4 (amended), 10G §12 rule 3 ("no confirmation, Bring back undoes it"), A19 |
| CR10·C13(c) | an added card in a set | `[sets]`; open Sets; press "Delete shot Top view"; then "Delete shot" | `templateRuleShotRemove(1099511627777)` once, after the confirmation only | RE4 (amended: an added shot exists only in its set; its × deletes it) |

### Delegated choices
- The set colour token for the frame and the line (an existing one, e.g. the accent).
- Whether the count sits beside the sentence or under it; whether the bar's open-set block is itself the "Choose set" button.
- Whether "Previous set"/"Next set" wrap around (rows assume they are disabled at the ends).

### Notes
- The set bar holds no state of its own beyond the list's open/closed: the sets come from `TemplatesSection` and each
  write's returned list replaces them (as CR9).
- `RuleConditions` is unchanged in this milestone (CR11 widens it).

### Unit test commands
`cd apps/desktop && npx vitest run src/features/settings` · `npm run typecheck`

## Unit 3 — Order in a set, the word "set", the zoom-then-drag fix (10G §12 rules 1, 4; RE6, RU7, ZD)

**Unit id:** `CR10·U3` · **Rows:** CR10·C14–C16 · **Changes app files:** yes

### Goal
In a set every card but a left-out one has a drag handle in both orders; a drop sends every shown id; "Own order" and
"Use the Original's order" show for the shown order when it is the set's own. The Mac's Template window says "Set in use:
…", the phone's Item drawer has the row "Set", the New session hint says "set". A crop drag released within 300 ms of
the zoom slider is kept, and the zoom save carries the latest presets.

### Read first
- `TemplatesSection.tsx` (`dragEnd`, `TemplateCard`, `useZoomDraft`), `PresetPreview.tsx` (`useCropDrag`).
- `features/workspace/TemplateInfoDialog.tsx`, `phone/state.ts` (`itemRows`), `features/sessions/SessionProperties.tsx`.
- Tests `features/settings/__tests__/cr7_frame_position.test.tsx` (the crop drag with a stubbed
  `getBoundingClientRect`), `features/workspace/__tests__/cr8_rule_in_use.test.tsx`, `phone/__tests__/{cr8_rule_in_use.test.tsx,
  lv3_drawers.test.tsx}`.

### Files
- **New:** `apps/desktop/src/features/settings/__tests__/cr10_set_orders.test.tsx` (C14),
  `apps/desktop/src/features/settings/__tests__/cr10_zoom_then_drag.test.tsx` (C16).
- **Edited:** `TemplatesSection.tsx` (drag in a set, Own order, `useZoomDraft`); `TemplateInfoDialog.tsx`; `phone/state.ts`;
  `SessionProperties.tsx`.
- **Earlier tests expected to change in behaviour:**
  - `cr9_rule_shots.test.tsx` `cr9_c11b…`: the drop of a type card in a set now calls `templateRuleShotsOrderSet` (an own
    order) and every non-left-out card has a handle; its second half is replaced by CR10·C14(c).
  - `features/workspace/__tests__/cr8_rule_in_use.test.tsx` (CR8·C23(a)) and `phone/__tests__/cr8_rule_in_use.test.tsx`
    (CR8·C23(b)): rewritten as CR10·C15(a), C15(b) (same fixtures, the new wording); CR8·C23(c) ("no row" for an
    untemplated session) keeps its assertion with the label "Set".
  - `phone/__tests__/lv3_drawers.test.tsx`: the expected row `['Template', 'Chair template']` becomes `['Set', 'Original']`.

Guide: `01_product.md` (order per set; "Set in use"); `02_architecture.md` (the editor's drag in a set);
`04_change_impact.md` ("the word 'set' on the Mac and the phone ↔ §6 texts").

### Core mechanisms
None.

### Ordered tasks
1. **Drag in a set** (RE6): `TemplateCard` gets a handle in a set unless left out; `dragEnd` in a set calls
   `templateRuleShotsOrderSet(set, order === 'shooting', moved(shownIds, active, over))` for any card (left-out ids stay
   in the list where they are). The toolbar shows "Own order" and "Use the Original's order" when the shown order is the
   set's own (`own_final` / `own_shooting`); the button calls `templateRuleOrderReset(set, order === 'shooting')`.
2. **Wording** (RU7 amended): the Template window, the phone's row, the New session hint (§6).
3. **Zoom draft** (ZD): `useZoomDraft` keeps the latest `container.presets` in a ref and, when the timer fires, sends
   `{...latest, zoom}`; the card's crop save (`onPosition`) cancels a pending zoom timer (it already carries the draft).
4. Tests; guide.

### Criteria (3 criteria, 9 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR10·C14(a) | dragging in a set, final order (Vitest `cr10_set_orders.test.tsx`) | `[ordered]`; open Sets; Final order; play the cards' drag end `{active: 3, over: 1099511627777}` (shot 4 before shot 2) | `templateRuleShotsOrderSet(41, false, [1, 3, 1099511627777, 2])` once; "Drag Front", "Drag Side", "Drag Detail", "Drag Top view" exist | RE6, 10G §12 rule 4, A20 |
| CR10·C14(b) | Own order | the write returns `ordered` with `own_final: true` | "Own order" and "Use the Original's order" are shown; pressing the button calls `templateRuleOrderReset(41, false)` once; with `own_final: false` (the fixture before) neither is shown | RE6, 10G §12 rule 4 ("marked Own order with Use the Original's order") |
| CR10·C14(c) | shooting order | `[ordered]` with `own_final: true`, `own_shooting: false`; Shooting order; drag end `{active: 1099511627777, over: 1}` (the last shot first) | `templateRuleShotsOrderSet(41, true, [1099511627777, 1, 2, 3])` once; in Shooting order no "Own order" is shown (it is the final order that is own) | RE6 (per order), 10G A20 |
| CR10·C14(d) | a left-out card | `[sets]` (C left out); open Sets; Final order; drag end `{active: 2, over: 1}` | `templateRuleShotsOrderSet(41, false, [2, 1, 1099511627777, 3])` once; C has no "Drag Detail" | RE6 (left-out shots keep their place and do not drag) |
| CR10·C15(a) | the Mac's Template window (Vitest, `features/workspace/__tests__/cr8_rule_in_use.test.tsx`, the CR8·C23(a) fixture) | `rule_name` "Extensions is 2"; then `null` | `template-rule` reads "Set in use: Extensions is 2"; then "Set in use: Original" | RU7 (amended), 10G §12 rule 1 |
| CR10·C15(b) | the phone's Item drawer (Vitest, `phone/__tests__/cr8_rule_in_use.test.tsx`, the CR8·C23(b) fixture) | `rule` "Quantity 7–12"; then `null` | rows labelled "Set": `[["Set", "Quantity 7–12"]]`; then `[["Set", "Original"]]`; no row labelled "Template" | RU7 (amended), 10G §12 rule 1 |
| CR10·C15(c) | the New session step (Vitest, `features/sessions/__tests__/cr9_new_session_properties.test.tsx`, the CR9·C12(a) fixture) | the step is shown for "Table" | the hint reads "These decide which set of the Table template you shoot." | NS, §6 (v7) |
| CR10·C16(a) | a crop drag right after the zoom slider (Vitest `cr10_zoom_then_drag.test.tsx`, fake timers, `getBoundingClientRect` → 300 × 200 as `cr7_frame_position.test.tsx`) | the Original; card A: zoom slider to 30; within 100 ms drag card A's crop 100 px to the left and release; then advance 300 ms | `setPresets` called exactly once, `(1, {split: false, shape: null, zoom: 30, frame_position: {x: 0, y: 50}})` | ZD, CR7 backlog note, FP5 |
| CR10·C16(b) | the zoom save carries the latest presets | card A: zoom slider to 30; within 100 ms choose Shape "1:1" (`setPresets` → `t()` with A's shape "1:1", zoom 0); advance 300 ms | `setPresets` called twice: first `(1, {…, shape: "1:1", zoom: 0, …})`, then `(1, {split: false, shape: "1:1", zoom: 30, frame_position: {x: 50, y: 50}})` | ZD (the timer reads the latest stored presets) |

### Delegated choices
- Where "Own order" and its button sit (beside the order switch in the toolbar is the default).
- Whether a left-out card shows a disabled handle or none (rows assume none).

### Notes
- The reset's button is shown only in a set; on the Original the order switch is CR7's.
- A drop that only moves the added shot among the Original's shots in their own order stays "following the Original"
  (the service decides, RE1 amended); the editor always sends the full list.

### Unit test commands
`cd apps/desktop && npx vitest run src/features/settings src/features/workspace src/features/sessions src/phone` ·
`npm run typecheck`

## Guide files (flow §7A)
- `01_product.md`: the Shooting template row (sets, the Original first, the set bar, the frame and the line, × wording,
  order per set, "Set in use"); §Book pending updates: the row of §8 (v7) "once dragged" = once the Original's shots are
  reordered in the set.
- `02_architecture.md` §Shooting templates: ET6 (own orders in `sequences`), `rule_order_reset` and its command,
  `StoreTx::after_commit`, `SetBar.tsx` (replaces `RulesList.tsx`).
- `04_change_impact.md` §Shooting templates: removing a type container ↔ own lists (rowid reuse); `settle`'s log line via
  `after_commit`; "set" wording ↔ §6 texts.
- `05_working.md`: the `template.rule` row (written after the change is saved).

## Closing gate (once, after the last unit)
Run one command at a time:
1. `cd apps/desktop && npm run build` (first)
2. `cargo test --workspace`
3. `cargo clippy --workspace --all-targets -- -D warnings`
4. `cargo fmt --all -- --check`
5. `tools/sidecar/build.sh --stub --test`
6. `cd apps/desktop && npm run typecheck`
7. `npm test`

## Review mode
The reviewer reads the units in order and runs each command below once:
- `cargo test -p psm-core --lib mechanisms::template::`
- `cargo test -p psm-testkit --test suite -- cr10_set_orders::`
- `cd apps/desktop && npx vitest run src/features/settings src/features/workspace src/features/sessions src/phone` · `npm run typecheck`

Only B1–B4 block. Also check, by reading:
- **One order code.** `effective`, the editor view and every session reader use ET6's `sequences`; no reader sorts by
  anchors on its own.
- **Removal.** `template_rules_forget_container` removes the id from both own lists in the same transaction.
- **Log.** `template.rule` is emitted only through `after_commit`; nothing else moved out of the transaction.
- **Editor.** The Original is CR9's no-rule editor with the new × wording; the set bar never alerts on a failed read.
- **Tests.** The changed earlier tests are exactly those listed (with their clause), plus construction-only ones.

Notes go to `docs/implementation/backlog_corrections/CR10_rule_sets_and_order_per_set.md`.

## Manual try-out (the narrative is built from this; book 10G A17–A20)
The orchestrator builds the app from this branch for the work Mac (camera helper with `--sdk`, as for CR9). Start from
your real **Armchairs** template and its set **"Sets"** (Quantity is any of 1–5).
1. **A17.** Settings → Shooting templates → Armchairs. Above the cards the set bar shows **Original**. Press **Next set**:
   "Sets" opens, the cards get the set's frame and the line says "Editing set Sets: changes apply only to Armchairs where
   Quantity is 1–5 · Original"; the changed, added and left-out shots are marked. Press **Original** in that line: the
   Original's cards, no marks.
2. **A18.** Press **+ Set** four times (name them as you like, give each a condition in the bar). Press **Choose set** and
   jump to the fourth. Drag one set above another in that list: the order is the priority.
3. **A19.** On the Original press × on a shot: it asks "Delete … and its example photo?" (press **Keep**). In "Sets" press
   × on a shot: it says "Leave out in this set" and leaves it out at once; **Bring back** returns it.
4. **A20.** In "Sets", **Final order**: drag shot 4 before shot 2. **Shooting order**: drag the last shot first. "Own
   order" shows. Start a session for an armchair with Quantity 3: the Mac and the phone ask for the shots in the set's
   shooting order, and the Main photos (and so the publish order) follow the set's final order. Another armchair
   (Quantity 8) uses the Original unchanged. In "Sets" press **Use the Original's order**: the set follows the Original
   again.
5. **Set in use.** In the session, the Template window says "Set in use: Sets"; the phone's ⋯ drawer row **Set** says
   "Sets" (or "Original").
6. **Change of set mid-session.** Open an armchair session with Quantity empty, take two shots, then set Quantity to 3:
   the two photos stay in their shots (with their framing); the next shots follow the set's order.
7. **Quick crop.** Move a shot's zoom slider and drag its crop at once: the crop stays where you dropped it.
8. Note the clock time of anything that looks wrong, and bring back that day's log file:
   `~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log` (the `template.rule` lines show each
   change of set).

## Review log

### 2026-11-30 — implement r1 (Claude Opus 5.5, `PSM_IMPLEMENTER=claude`)
**Built.** U1 (`b75cab62`): `Rule.final_order`/`shoot_order` (`#[serde(default)]`), `RuleView.own_final`/`own_shooting`;
`ensure_template_rule_tables` adds `template_rules.final_order`/`shoot_order TEXT` when missing; `template_rules_read` /
`template_rule_save` read and write them (JSON arrays); `sequences` honours an own list (`own_sequence`: listed ids that
are shots of the set, once, then the rest in anchored order); `rule_shots_order_set` checks "every shot of the set
once", keeps anchors while the set has no own list and the type shots keep the Original's relative order, else stores
the own list; `rule_order_reset`; the view's "New set" for a set with no ready condition, `rule_text` and the insert's
auto name "New set"; `template_rules_forget_container` removes the id from both own lists; `StoreTx::after_commit`
(`SqliteTx` queue run by `SqliteStore::transaction` and `research_transaction` after `commit()` succeeds, once the
connection lock is released); `settle` queues its `template.rule` line; command `template_rule_order_reset`,
`RuleDto.own_final`/`own_shooting`, bindings, `templateRuleOrderReset`; suite `cr10_set_orders.rs` (16 rows), inline
`cr10_c1a–e`. U2 (`ce5dae97`): `SetBar.tsx` (open set with name, sentence, count; Previous/Next disabled at the ends;
"Choose set" popover list with the Original first and draggable sets in `DndContext id="template-sets"`; "+ Set"; the
open set's "Name of set", `RuleConditions`, "Delete set"; the Original's hint; "Sets could not be read."),
`RulesList.tsx` removed, `TemplatesSection.tsx` (bar above the toolbar, `data-set-frame`, `set-line` with "Show the
Original", × "Delete shot …" / "Leave out … in this set", no "Back to the template"), CSS; Vitest `cr10_set_bar` (15).
U3 (`791ede8e`): drag in a set for every card but a left-out one, any drop sends every shown id; "Own order" + "Use the
Original's order"; `useZoomDraft` latest-presets ref and `cancel` called by the crop save; "Set in use: …", phone row
"Set", New session hint; Vitest `cr10_set_orders` (4), `cr10_zoom_then_drag` (2), C15 rows in the rewritten
`cr8_rule_in_use` ×2 and `cr9_new_session_properties`. Guide 01, 02, 04, 05.
**Assumptions** (handoff §Assumptions): the phone lists shots in shooting order (PH6), so CR10·C3(c) asserts that list
(T, C, B, A) and, sorted by `final_no`, C, A, T, B with 1–4; own lists stored as JSON arrays and written on every save;
`Box<dyn FnOnce() + Send>`; after-commit closures run after the connection lock is released; the open-set block is
separate from "Choose set", the count sits under the sentence, Previous/Next stop at the ends; the frame and the set
colour use `--color-accent`; "Own order" sits beside the order switch; a left-out card shows no handle; the set bar sits
above the toolbar.
**Deviations:** `research_transaction` also runs the after-commit queue (same file). `cr8_c11b` deleted (C2(b), C2(e)
cover both halves). C3(c) as above. Earlier tests changed as listed by the plan (t1 c6j; cr9_rules_editor C2(a)–(c),
C5(a), C6(a)–(b) deleted, the rest open the set through the bar; cr9_rule_shots wording, `template-sets`, c11b's second
half removed; cr8_rule_in_use ×2 → C15(a), (b); lv3_drawers row; cr8_c7d "New set") plus construction-only edits
(p01 columns, two `Rule {` literals, two TS mocks, two `rule2` fixtures).


### 2026-11-30 — review r1 (Opus 5.5) — APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED; checkpoints `b75cab62`, `ce5dae97`, `791ede8e` (+ close `5aa36cdf`) exist.
**Perimeter.** `git show --stat` of the three unit checkpoints = the handoff's declared files per unit, nothing extra or
missing (U3's one-line `globals.css` edit is declared). HEAD differs from `791ede8e` only by docs (plan, handoffs), so the
implementer's closing-gate stamp (workspace suite 1775, clippy, fmt, sidecar stub, typecheck, npm test 1417) stands.
**Checks (once each, Review mode):** `cargo test -p psm-core --lib mechanisms::template::` 15 passed;
`cargo test -p psm-testkit --test suite -- cr10_set_orders::` 16 passed; `npx vitest run src/features/settings
src/features/workspace src/features/sessions src/phone` 97 files / 699 passed; `npm run typecheck` clean.
**Verified correct (by reading).**
- *One order code.* `own_sequence` wraps ET2's anchored `sequence` per order inside `sequences`; the only callers are
  `effective` and `rule_view` (`template_rules.rs:320`). No other reader orders by anchors (anchor columns appear only in
  store read/write, `forget_container` and the service's anchor writes). Listed ids that are shots of the set, once, then
  the rest in anchored order = ET6 exactly; left-out ids stay in the sequence and ET2 step 3 drops their numbers.
- *Service.* `rule_shots_order_set` compares the sorted `ids` with the sorted set of base + added ids (catches missing,
  repeated and unknown ids with the RE1 v7 message, nothing stored); anchors only when no own list for that order and the
  base ids keep the Original's relative order, else the list becomes own; `rule_order_reset` sets that order `NULL`.
  `display_name` = name, else "New set" with no ready condition, else `auto_name`; insert writes 'New set'.
- *Removal.* `template_rules_forget_container` removes the id from both columns of every rule of the template in the
  caller's connection/transaction, before the re-anchor step (ET4 v7). Added-shot ids never reuse (ET3), so only
  containers need it.
- *Log.* `settle` queues the line with `after_commit`; both `SqliteTx` constructions (`transaction`, the generic
  `research_transaction`) take the queue before `commit()` and run it only after `Ok`, outside the lock; `?` on `op` or
  commit drops it. No other statement moved out of the transaction.
- *Older data.* `ensure_template_rule_tables` adds both columns with `has_column` + `ALTER TABLE … ADD COLUMN`.
- *Command.* `template_rule_order_reset` is a thin `rules_run` over the service (H8); `RuleDto` carries `own_final` /
  `own_shooting`; registered; bindings regenerated.
- *Editor.* `SetBar` follows RE5 (Original first with its sentence, Previous/Next disabled at the ends, list with
  `DndContext id="template-sets"` and optimistic reorder, + Set opening the new set, name/conditions/delete in the panel,
  the Original's hint, quiet failed read with no + Set). `TemplatesSection`: frame and line per RE5 (usable vs not), ×
  "Delete shot" (Original and added, with confirmation) / "Leave out … in this set" (type card in a set, none), every
  non-left-out card draggable in a set with every shown id sent, "Own order" + reset per shown order (RE6); with the
  Original open the editor is CR7's except for the × wording. `useZoomDraft` reads the latest presets from a ref and the
  crop save cancels the pending timer (ZD). Wording per RU7 v7 and NS v7.
- *Tests.* Every row C1–C16 has a test at its boundary that asserts the exact outcome and would fail on a wrong one
  (e.g. C7(a) sees a line from the rolled-back drop if the log stayed in the transaction; C5(a) asserts the rowid reuse
  precondition and D last; C16(a) gets two `setPresets` calls on the pre-fix code, whose timer compared the captured
  zoom). Changed earlier tests = exactly the plan's list (`cr8_c11b` deleted, t1 c6j, cr9_rules_editor deletions and
  bar-opening, cr9_rule_shots wording/`template-sets`/c11b's second half, cr8_rule_in_use ×2, lv3_drawers, cr8_c7d) plus
  construction-only edits (p01 columns, two `Rule {` literals, two TS mocks, the `rule2` fixtures).
**Assumptions.** None contradicts the book. Assumption 1 (C3(c) in the phone's shooting order) is the existing PH6
behaviour, and the test asserts the exact list and the final numbers. The rest are delegated layout and storage choices.
**H1–H8** hold (no external write, no RAW/pixel work, thin command, nothing platform-specific in core).
**Notes** (`backlog_corrections/CR10_rule_sets_and_order_per_set.md`): the set-list drag is unverified in the real
popover (owner try-out step 2); plan lesson on C3(c)'s phone order; plan lesson: clearing a set's name is no longer
covered after CR9·C5(a) was deleted. Narrative written.
