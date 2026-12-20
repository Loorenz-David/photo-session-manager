---
phase: NE6_following_and_pinning
title: Following and pinning — the look stamped at placement, the pin-state table, what a new revision reaches, per-photo generations and the undo step
difficulty: high
projection: done (r0 2026-12-20 AMENDMENTS_REQUIRED; L1–L24 folded in Amendments v2 by the orchestrator; no new round)
implementer: default
depends_on: [NE4_shadow_previews]
---
# NE6 — Following and pinning (book `10M` MC-ND9 §1–§4, §6; R-N1…R-N4, R-N13; `10K` ND13, ND15)

**Tracker:** APPROVED (2026-12-20, opus; review r1 APPROVED_WITH_NOTES: 33 rows + L7 verified, six notes to backlog, no owner cards)

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of
`plans/NE4_shadow_previews.md` reads APPROVED.)

## Goal
The rules that decide which photo follows which change: the look stamped when a photo is placed (template shot, rule,
Settings' defaults), the three pin states with every event of MC-ND9 §2's table, propagation of new revisions (§3),
the per-photo counters (§4) and the undo step that restores a photo layer exactly.
**Not here:** the commands and the interactive render (NE8: this phase exposes the service methods they call); the
look field's screens (NE11); 07B replacement and outputs for native photos (NE13); the Re-develop command's batch and
its Tauri surface (NE14: the state transition is here); clean-up's part of pinning (SC6).

## Read first
`docs/process/flow.md` §4, §4A, §6 · `master_plan_native.md` §3, §4.3, §4.4, **§5 PC-1, PC-2, PC-4** · book `10M`
**MC-ND9 in full**, MC-ND11 §2 · book `10K` ND13, ND15, MC-ND1 · book `10G` §4, §7, §11 (placement, "later arrivals
only", rules) · book `05A` MC-6 (dirty), MC-30 (undo) · book `07A` MC-10 (confirmation, frozen lists) ·
`crates/core/src/domain/template.rs` (`Presets`, `ShotChange`, `AddedShot`), `crates/core/src/services/template_placement.rs`
(`place_arrival`, `back_to_template`), `crates/core/src/services/history.rs` (`StepKind`), `crates/core/src/services/publish.rs`
(`confirm`), `crates/core/src/services/review.rs` (`copy_photos`), `crates/infra/src/sqlite/ensure.rs`
(`ensure_template_columns`, `ensure_template_rule_tables`).

## Files expected to change
`crates/core/src/domain/develop.rs` (`Pins`), `crates/core/src/domain/template.rs` (`Presets.look`, `ShotChange.look`,
`AddedShot.look`), `crates/core/src/mechanisms/develop.rs` (`next_pin_state`, `reaches`, `counters_for`),
`crates/core/src/services/develop.rs`, `crates/core/src/services/looks.rs` (propagation after a save),
`crates/core/src/services/template_placement.rs`, `crates/core/src/services/templates.rs` (carry the look through
edits), `crates/core/src/services/publish.rs` (pin at confirmation), `crates/core/src/services/review.rs` (copy),
`crates/core/src/services/history.rs` (`StepKind::Develop`, appended), `crates/core/src/ports/develop.rs`,
`crates/infra/src/sqlite/{ensure.rs, develop.rs, store.rs}` (look columns), `crates/infra/src/settings_file.rs`
(`development.main_look`, `condition_look`), `crates/testkit/tests/suite/native/{mod.rs, ne6_pinning.rs}`,
`docs/guide/02_architecture.md`, `docs/guide/04_change_impact.md`.

## Core mechanisms (the only functions that may have unit tests)
`mechanisms::develop::next_pin_state(state, event) -> Transition` (MC-ND9 §2), `reaches(state, change) -> bool` (§3),
`counters_for(origin, hash_changed) -> Bumps` (§4).

## Tasks (in order)
1. `Presets.look: Option<LookId>`; `ShotChange.look: Option<Option<LookId>>` (outer `None` = unchanged, as `shape`);
   `AddedShot.look`; stored as `look_id` columns on `template_containers` and the rule tables (ensure steps).
2. Stamping (§1): `place_arrival` writes `photo_develop.look_id` from the shot's look (a rule's change wins), else
   `development.main_look`; a photo placed as Condition by 10G §4 rule 4 gets `development.condition_look`. Back to
   template re-stamps inside its step. Reclassification never changes `look_id`.
3. `next_pin_state`, `reaches`, `counters_for` as pure tables; `DevelopService` methods that apply them in one
   transaction each: `write_photo_layer`, `back_to_look`, `set_look`, `pin_for_confirmation`, `redevelop_one`,
   `copy_develop`, `apply_step` (undo / redo).
4. Propagation: after a look, baseline or session revision is saved, every photo the change reaches (§3) is re-resolved
   (its `resolved_hash`; `adjusted_gen` when the hash changed); a `pinned` photo is never touched and renders from its
   stored `resolved_json` (§6).
5. Counters (§4, PC-2): `adjusted_gen` on any hash or render-key change; `retouch_gen` and the session's `change_seq`
   only for a person's action on **that photo**, only when the photo's `source` is `native`, only on its own session.
6. `PublishService::confirm`: in the confirmation's transaction, every photo in the run's frozen main or condition list
   is pinned by the table.
7. `StepKind::Develop { photo_id, before, after }` holding overrides, `by_hand`, `look_id`, pin state and pins.
8. Guide: the three states; change-impact row "a new event that changes a recipe must be a row of the table".

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| NE6·C1(a) | `TestApp` arrival into a typed item | the template's Front shot names look A; Settings' main look is B | the photo's `look_id` = A | MC-ND9 §1, 10K ND15 |
| NE6·C1(b) | same | the shot names no look | `look_id` = B | MC-ND9 §1 |
| NE6·C1(c) | same | a property rule's shot change sets look C on that shot and its condition holds | `look_id` = C | MC-ND9 §1, 10G §11 |
| NE6·C1(d) | same | an arrival placed as Condition by 10G §4 rule 4; Settings' condition look is D | `look_id` = D | MC-ND9 §1 |
| NE6·C1(e) | `TemplateService` edit, then two arrivals | the shot's look changed from A to C between two arrivals | the first photo keeps A; the second gets C | MC-ND9 §1, 10G §7 |
| NE6·C1(f) | `ReviewService::classify`; Back to template | a photo with look A reclassified Main → Condition → Main; then Back to template after the shot's look became C | `look_id` stays A through both reclassifications; Back to template sets C, in the same undo step | MC-ND9 §1 |
| NE6·C2 | `next_pin_state` (unit) + `DevelopService` on `TestApp`, one test per cell | each of the 3 states × the events "person writes the photo layer", "Back to look", "confirmation", "Re-develop" (12 cells) | exactly the cell of MC-ND9 §2's table: the new state, `by_hand`, `overrides`, and which of `baseline_rev`, `look_rev`, `session_rev`, `engine` are set to current | MC-ND9 §2, M-ND9 |
| NE6·C3(a) | `LooksService::save` (look), then each photo's `resolved_hash` | three photos on one look: `following`, `look_pinned`, `pinned` | only the `following` photo's hash changes | MC-ND9 §3, M-ND9 |
| NE6·C3(b) | `put_baseline`; `set_session_layer` | the same three photos; a new baseline revision; a new session revision | each re-resolves `following` and `look_pinned`; the `pinned` photo's `resolved_json` is byte-identical before and after | MC-ND9 §3, §6, M-ND9 |
| NE6·C3(c) | `DevelopRuntime::set_engine` with another `os_build`, app restart | the same three photos | no hash, counter, session `change_seq`, job row or file changes for any of them | MC-ND9 §3, MC-ND11 §2, M-ND11 |
| NE6·C4(a) | `write_photo_layer` on a native-sourced photo (the test sets `source = native` on the row) | exposure +10 on a `following` photo in a session with a ready publish link | `adjusted_gen`, `retouch_gen` each + 1; the session's `change_seq` + 1; the session reads dirty | MC-ND9 §4, M-ND9 |
| NE6·C4(b) | same | the same value written again (hash unchanged) | no counter moves; no step is recorded | MC-ND9 §4 |
| NE6·C4(c) | `LooksService::save` reaching a native `following` photo | a look revision | `adjusted_gen` + 1 only; `retouch_gen` and `change_seq` unchanged; the session is not dirty | MC-ND9 §4, R-N4 |
| NE6·C4(d) | `write_photo_layer` on a Capture One-sourced photo | exposure +10 (a shadow recipe) | `adjusted_gen` + 1 only; `retouch_gen`, `change_seq` and `raw_state` unchanged | PC-2, MC-ND9 §5 |
| NE6·C4(e) | two rows on one RAW in two sessions (native) | a photo-layer write on the copy in session 2 | session 2's `change_seq` + 1; session 1's unchanged; the other row's hash and counters unchanged | MC-ND9 §4, M-ND9 |
| NE6·C5(a) | `PublishService::confirm` on `TestApp::with_fake_shop` | a run whose frozen main list holds a `following` photo and whose condition list holds a `look_pinned` one; a third photo of the session is in neither | the first two are `pinned` with pins per the table; the third keeps its state | MC-ND9 §2, R-N2 |
| NE6·C5(b) | `ExportService` | an export of a session of `following` photos | every photo is still `following` | MC-ND9 §7 |
| NE6·C5(c) | `write_photo_layer` on a `pinned` photo, then a look save | a person's exposure change on a pinned photo; then a new revision of its look | the photo re-resolves on its pinned baseline, look and session revisions plus the new layer and the current engine; the later look revision does not change its hash | MC-ND9 §6, M-ND9 |
| NE6·C6(a) | `History` undo and redo | a photo-layer write on a `following` photo, then undo, then redo | after undo: overrides, `by_hand`, `look_id`, pin state and pins equal the values before the write, and the hash equals the earlier hash; after redo: the values after it; each is one step | MC-ND9 §2, 05A MC-30 |
| NE6·C6(b) | same | undo of a look-picker change made on a `pinned` photo | `look_id` and pins restored exactly; the state stays `pinned` | MC-ND9 §2 |
| NE6·C7(a) | `ReviewService::copy_photos` | copying a `following` photo; a `look_pinned` + `by_hand` photo; a `pinned` photo with `by_hand` | copies are `following`; `look_pinned` with the same `look_rev`; `look_pinned` with the same `look_rev` (never `pinned`); overrides, `look_id`, `by_hand` copied in each | MC-ND9 §2, M-ND9 |

## Delegated choices (decide the smallest option; record under Assumptions)
- The Rust shape of `Transition` and of the event enum.
- Whether propagation re-resolves in the saving transaction or by a durable job per session (the rows must hold after
  `tick`; a `pinned` photo must not be read at all).
- For C7(a)'s third case the table gives the copy of a published `by_hand` photo the photo's `look_rev` ("the same
  `look_rev` when `by_hand`"); a published photo without `by_hand` copies as `following`.

## Manual try-out (owner; about 2 minutes; nothing new on screen)
1. `cargo test -p psm-testkit --test suite -- native::ne6_pinning::` — every line ends `ok`.
2. In the app nothing looks different yet; the rules here are what later makes "a look change never touches a published
   photo" true.

## Guide files
`docs/guide/02_architecture.md` (§Native development: following, look-pinned, pinned; what reaches whom),
`docs/guide/04_change_impact.md` (rows: "a new person's action on a recipe", "a new place a photo is created or copied").

## Notes
- C2 is twelve tests, enumerated from the table; the remaining table rows (copy, undo) are C6 and C7. No sampling.
- Projection: every cell of the table against this plan (a cell with no row is a finding); PC-2's claim that a shadow
  recipe never dirties, against 07B.
- Until NE12 no photo is native-sourced in production; rows that need one set the row's `source` in the test.

## Amendments v2 (projection r0, 2026-12-20; orchestrator; these win over the text above where they differ)
Source: `handoffs/reviewer/handoff_NE6_following_and_pinning_projection_r0.md` (L1–L24). Every proposed routing
there is accepted as written; where it offers options, the choice below binds.

- **L1.** Propagation entry points are `DevelopService::{save_look, put_baseline, set_session_layer}`: each calls
  `LooksService` and then propagates. NE1's bare-store `LooksService` callers keep working with no propagation. C3(a),
  C3(b), C4(c) use the `DevelopService` entries. Wiring in `crates/integrations/src/lib.rs` (joins Files).
- **L2.** Propagation runs after the save, synchronously, one photo per transaction; a `pinned` row is never read.
  Propagation never fails the save: a row it cannot resolve now (no engine, hash pending) is left for its next
  resolve. `pin_for_confirmation` never calls the engine and never fails the confirmation: it pins the revisions the
  row's stored resolve recorded; a row with no stored resolve gets the current revisions and resolves on those pins
  when first needed. (Replaces the "saving transaction or durable job" delegation.)
- **L3.** `crates/core/src/ports/store.rs` joins Files. `StoreTx` gains (appended) `photo_develop(id)`,
  `set_photo_look(id, look_id)`, `pin_photo_develop(id, pins)`, `restore_photo_develop(id, &DevelopState)`,
  implemented in `sqlite/store.rs`; Tasks 2, 6, 7 write inside the transactions they already run in.
- **L4.** `DevelopService` gets `Arc<History>`; `History` gets a develop-step hook that `HistoryService::reverse`
  calls for `StepKind::Develop`, set in `integrations/src/lib.rs`. The step stores `engine`, `resolved_json` and
  `resolved_hash` before and after, so undo/redo restore them exactly with **no engine call**.
- **L5.** `DevelopSettings` gains `main_look`, `condition_look: Option<LookId>` (`#[serde(default)]`); `DevelopService`
  holds them, set at build and on each settings save (the `set_shadow_previews` precedent, `lib.rs`); `ArrivalService`
  passes them to placement. Files add `services/arrival.rs`, `integrations/src/lib.rs`.
- **L6.** Every arrival not placed by a template (untemplated session, Unassigned) gets `development.main_look` in its
  arrival transaction. New row **C1(g)**: an arrival in an untemplated session gives `look_id = B`. `bring_back` and
  `photo_insert_or_get` stamp the main look; copies follow C7.
- **L7.** Existing preset edits never change a look (the service keeps the stored look; the rule diff ignores it).
  Methods that set one: `TemplateService::container_look_set(container_id, Option<LookId>)` and the rule equivalent;
  C1(c), C1(e) and NE11 call them. Files add `mechanisms/template.rs`, `services/template_rules.rs`,
  `apps/desktop/src-tauri/src/commands/templates.rs` (compile edit).
- **L8.** `AddedShot`'s look goes through `presets.look`.
- **L9.** `place_arrival` stamps only the arrived photo; re-placements keep their `look_id`.
- **L10.** Back to template re-stamps only the photos it re-applies; a `look_id` change is the table's "person writes
  the photo layer (look picker)" event. `PhotoState` carries `look_id`. C1(f): the photo is placed by hand away from its
  container; outcome "… sets C; one undo of that step restores `look_id` A together with the place".
- **L11.** The look picker (and L10's re-stamp) sets `look_id` and `look_rev` to the new look's current revision in
  every state; baseline and session pins unchanged; state follows the table.
- **L12.** (pinned × person writes): `by_hand = true`.
- **L13 + L14.** C2 becomes an enumerated 12-cell table: per cell the new state, `by_hand`, `overrides`, and for each of
  `baseline_rev`, `look_rev`, `session_rev`, `engine` one of current / unchanged / cleared, plus `adjusted_gen`,
  `retouch_gen` and the session's `change_seq` on a native-sourced photo (confirmation moves none). Fixture: before the
  event the fake engine's `os_build` has changed and every layer a state does not follow has a newer revision than the
  row's pins. Every resolve records the revisions it used in all three fields. C6(a) adds the counters after undo and
  after redo.
- **L15.** C4(a): the `pinned` photo of a published, clean session (`with_fake_shop`, publish done, link ready), then
  `source = native`; outcome `adjusted_gen` and `retouch_gen` + 1, `change_seq` + 1, clean before, dirty after. C4(c)'s
  "not dirty" clause is dropped (`change_seq` unchanged carries it).
- **L16.** C5(a): the third photo is Deleted; the look has a newer revision than the `look_pinned` photo's `look_rev`.
- **L17.** C5(c): baseline, look and session each have a newer revision than the pins; expected `resolved_json` =
  `mechanisms::develop::resolve` over the pinned revisions + the new layer + the current engine.
- **L18.** C7(a) adds a fourth source (pinned, `by_hand = false`) → `following`; for every copy, `baseline_rev` and
  `session_rev` are not the original's pinned values.
- **L19.** C3(b): the new baseline and session revisions change an effective value; outcome hash changes and revs = the
  new ones for `following`/`look_pinned`; the `pinned` row is byte-identical.
- **L20.** C3(c): the lane is drained and every preview file present before `set_os_build` and `restart_with_startup`.
- **L21 (carry-forwards).** Task added: a placement or first resolve of a `following` photo that has no native preview
  queues one (closes backlog NE4 note 1 and NE5 note 3 for new arrivals and copies; photos from before NE4 stay for
  NE12's Develop natively). NE5 note 2: `develop_get` no longer creates a row on read under a write lock; a missing row
  is created by the paths that create photos, and reading returns `None`/defaults otherwise.
- **L22.** Files as above; `Presets {` / `ShotChange {` literal-site edits are compile-required Deviations (a
  `..Default::default()` convention is allowed).
- **L23 (delegated; record).** `write_photo_layer(photo, layer, changes)` takes absolute values in control units; out of
  range → `ControlOutOfRange`, nothing stored. A Settings look id that no longer exists: implementer's choice (stamp it
  and resolve with no look layer, or stamp NULL), recorded.
- **L24.** No plan change (07B header wording noted for a later book touch-up).

## Review log

### 2026-12-20 — implement r1 (Claude Opus 5.5, `pipeline-implementer`)
**Built.** MC-ND9 §2's table as `mechanisms/develop.rs::next_pin_state` (12 cells: state, mark, overrides, the four
pins), `reaches` (look → following; baseline, session → following + look_pinned; engine → nobody) and `counters_for`
(person vs automatic), with their three unit tests. `DevelopSettings.{main_look, condition_look}` (validated in
`services/settings.rs`, applied without a rebuild). The look on templates: `template_containers.look_id`,
`template_rule_changes.look_id` (NULL inherit / 0 none / id), `template_rule_shots.look_id`; `Presets.look`,
`ShotChange.look`; `TemplatesService::container_look_set`, `TemplateRulesService::{rule_shot_look_set,
rule_added_shot_look_set}`; preset edits keep the stored look (L7). Stamping: `place_arrival` stamps only the arrived
photo (shot / rule look, else main; Condition → condition look); every other new row gets the main look
(`DevelopStore::set_new_photo_look`); Back to template re-stamps inside its step (`DevelopHook::pick_look_in`).
Person actions on `DevelopService` (`write_photo_layer`, `back_to_look`, `set_look`, `redevelop_one`,
`copy_develop`): one transaction under the History lock, one `StepKind::Develop` holding the full state before and
after; undo/redo restore it with no engine call (`restore_develop`). Propagation: `DevelopService::{save_look,
put_baseline, set_session_layer}` → `propagate` (one photo per transaction, `reaches` re-checked inside, errors
logged). `pin_for_confirmation` in `PublishService::confirm`'s transaction for the frozen main + condition lists.
Copies keep look/overrides/mark (`look_pinned` with the original's look revision when by hand, else `following`),
never pinned, and queue a native preview (L21). `view` no longer creates a row. Indexes `photo_develop_look`,
`photo_develop_pin` (cr32). Guide `02` §Following and pinning, `04` three rows.
**Assumptions.** (1) L23: a Settings look id that no longer exists is stamped and resolves with no look layer.
(2) A null condition look stamps no look. (3) A person action on a photo the engine cannot resolve now fails and
stores nothing; Back to template's re-stamp instead writes look, look revision, state and mark, clears the stored
recipe so the next resolve computes it, and logs a warning for errors other than no-engine / hash-pending (arrival
photos without a readable RAW must not fail Back to template). (4) The undo check compares only the person fields
(look, overrides, mark, pin state). (5) `get` keeps PC-1's create-on-first-read (NE4·C1(b)); only `view` stopped
creating. (6) A pinned row that was never resolved and has no `raw_info` gets a NULL baseline pin. (7) An
automatic resolve emits no `DevelopChanged` (as NE4); person actions and propagation do.
**Deviations.** `Presets {` literal sites (L22): `phone_view.rs`, `mechanisms/template.rs` tests, src-tauri
`lib.rs` and `commands/templates.rs`, 16 suite files. Outside the Files list: `services/settings.rs` (the
`development` validator must accept the two look ids), `p01_storage_identity.rs` (three `look_id` columns in the
schema list). `StoreTx` gained six methods beyond L3's four (bump, raw-info cache, three layer reads,
`restore_photo_develop`). `services/looks.rs` and `infra/settings_file.rs` unchanged: propagation lives in
`DevelopService` (L2) and the settings struct in `domain/develop.rs`. `StepKind::Develop` boxes its two states
(clippy `large_enum_variant`). C3(c) compares the native lane's job rows only: a restart alone starts Capture One's
`render_master` preparation, with or without the identity change (checked). `copy_develop` has no criterion row
and no test. One supporting test beyond the rows: `ne6_l7_preset_edit_keeps_the_shots_look`.
**Gate.** Run once in order (build, workspace tests, clippy, fmt, typecheck, npm). The fixes after it were p01's
schema list and moving the rule-table `look_id` ALTER after OP1's (column order), dropping the automatic resolve's
`DevelopChanged` (NE4·C2(a) counts one), boxing the step states (clippy), restoring the C1(g) test a local edit had
dropped and tightening C7(a)'s pin check (L18); each re-run alone: NE6 34/34, `native::`, t1–t4, cr8, cr32, p01,
p62, p63 (225 + 20 + 70 green), core lib 343, clippy, fmt.

### 2026-12-20 — review r1 (Claude Opus 5.5, `pipeline-reviewer`) — APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED; checkpoint `eb05b7bd` in `git log`; `git show --stat` = the 44 declared paths; HEAD
differs only by the implement handoff and the review prompt. **Checks (one cargo command at a time):**
`cargo test -p psm-testkit --test suite -- native:: t1_templates:: t2_template_placement:: t3_template_hand::
t4_template_retake_shift:: cr8_ p01_ p62_ cr32_ review` 420/420; `cargo test -p psm-core --lib` 343/343 (incl. the
three `mc_nd9_*`); clippy `-D warnings` clean; fmt exit 0. No TS changed; the implementer's full-suite stamp stands.
**Verified correct.** `next_pin_state` equals MC-ND9 §2 cell for cell (with L11 look picker → look current in every
state, L12 pinned × writes → `by_hand`); `reaches` = §3; `counters_for` = §4 and `commit_in` drops retouch/`change_seq`
for non-native rows (PC-2) and touches only the photo's own session. Resolve on a `pinned` row with a stored recipe
returns it untouched (§6); a person's action on it resolves on its pins + current engine. Stamping: shot/rule look else
main, Condition → condition look, only the arrived photo; reclassification never writes `look_id`; Back to template
re-stamps inside its step; preset edits keep the look (L7). Confirmation pins the frozen main + condition lists in
`confirm`'s transaction, no engine call (L2). Copies: following / look_pinned with the original's `look_rev`, never
pinned. Tests: every row observed at its boundary and able to fail; C2's fixture (newer look, baseline, session revs
and a new `os_build` before each event) separates current from unchanged for every pin and the engine. H1–H8 held
(H7 grep clean; Tauri edits are compile-only `look: None` and settings wiring).
**Notes (backlog).** (1) baseline pin NULL at confirmation for never-resolved photos → NE12/NE18; (2) synchronous
unbounded propagation, `put_baseline` scans all rows → NE8/NE10/NE18; (3) undo restores a stale following recipe →
NE12; (4) rule "no look" = main look → NE11; (5) copy of a pre-NE4 photo gets no look → NE12; (6) `copy_develop`
untested → NE8.
