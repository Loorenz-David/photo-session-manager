---
plan: NE6_following_and_pinning
role: projection
round: 0
verdict: AMENDMENTS_REQUIRED
date: 2026-12-20
actor: claude-opus-5-5 (pipeline-projectionist)
---
# Projection of NE6_following_and_pinning (round 0)

The rules in this phase are right, and they match the book: which look a new photo gets, the three pin states, what a
look change reaches, and the counters. But the plan does not yet say how several pieces connect to the code that
exists. Saving a look has no way to reach the photos. Pinning at publish confirmation and undo have no way to write a
photo's develop row inside the transaction they already run in. The default look never reaches a photo that arrives in
a session with no template. One test setup (an adjusted photo in an already-published session) cannot be built the way
it is written. None of this needs you. Every point has a proposed one-paragraph fix that the orchestrator can fold into
the plan before the implementer starts.

## ⚠ OWNER DECISIONS REQUIRED (0)

Nothing needs the owner. Every gap below can be closed from the book's own rules or is a technical wiring choice.

## Gate check
- Intention `docs/intention/intention.md`: **RATIFIED** (2026-10-24); chapter `10M`: RATIFIED 2026-12-19 (N13), amended
  N14 (studio only, not MC-ND9).
- Dependency gate: `plans/NE4_shadow_previews.md` Tracker reads **APPROVED** (2026-12-20). NE5 is also APPROVED. No
  upstream handoff for NE6 is in `OWNER_DECISIONS_PENDING`.
- Projection is mandatory (`projection: yes`; MC-ND9 is in master plan §3's silent-failure list).

## Decision ledger

Severity: H = the implementer cannot build or test the row as written; M = a silent free choice that changes an
observable outcome; L = fixture or wording precision.

| # | Decision point (artifact, line) | Class | Sev | Proposed routing |
|---|---|---|---|---|
| L1 | **Propagation has no entry point.** C3(a), C3(b) and C4(c) name `LooksService::save` / `put_baseline` / `set_session_layer` as the boundary. `LooksService<'a>` is `{ store: &dyn DevelopStore }` (`services/looks.rs:8-15`). Tests build it over a bare store: `LooksService::new(a.app.store.as_ref())` (`ne4_shadow.rs:389, :429`) and `LooksService::new(&store)` (12 sites in `ne1_recipes.rs`). A re-resolve needs the engine's identity and `raw_info`, and the RAW hash (`services/develop.rs:137-179`). `LooksService` can reach none of these. Task 4 does not say who runs propagation. | plan gap | H | Amend Task 4 and the three boundary cells. Name the propagating entry: either `DevelopService::{save_look, put_baseline, set_session_layer}`, which call `LooksService` and then propagate, or a `LooksService` constructor that takes a propagation sink. Say what happens to NE1's bare-store callers: they keep working with no propagation, or they are updated and listed under Deviations. Wiring goes in `crates/integrations/src/lib.rs` (add to Files). |
| L2 | **Delegated choice "saving transaction or durable job" conflicts with pinning, and resolve can fail.** (a) With a job, a `following` row's `resolved_json` can lag its revisions. Task 6 / table row "Confirmation" then sets "all pins = current revisions" on a row whose stored recipe was made from older ones. For a pinned photo the stored `resolved_json` is the authority (MC-ND9 §6, MC-ND8 §9), so the published recipe and its pins silently disagree. (b) `resolve` fails with `EngineUnavailable` under `NoEngine` (`TestApp::without_engine`, a Mac with no engine) and with `NotFound(hash_pending)` before the hash job (`develop.rs:143-147`). If confirmation or a look save resolves inline, publishing or saving fails on such a Mac. | plan gap | H | Amend the delegation. Propagation runs after the save, one photo per transaction, synchronously; a `pinned` row is never read. Propagation never fails the save: a row it cannot resolve now (no engine, hash pending) is left for its next resolve. `pin_for_confirmation` never calls the engine and never fails the confirmation. It pins the revisions the row's stored resolve recorded; a row with no stored resolve gets the current revisions and resolves on those pins when first needed. |
| L3 | **No way to write `photo_develop` inside the shared transaction.** `place_arrival` (`template_placement.rs:48`), `back_to_template` (`:1475`), `PublishService::confirm` (`publish.rs:1025`) and `HistoryService::reverse`→`apply` (`history.rs:511`, `:655`) all run in `Store::transaction(&mut dyn StoreTx)`. `StoreTx` (`ports/store.rs:62`) has no develop-row method. Only `copy_photo`'s SQL in `store.rs:2251` touches the table inside a transaction. Task 2 ("inside its step"), Task 6 ("in the confirmation's transaction") and Task 7 need it. `ports/store.rs` is not in Files. | plan gap | H | Add `crates/core/src/ports/store.rs` to Files. Name the `StoreTx` methods appended for NE6, e.g. `photo_develop(id)`, `set_photo_look(id, look_id)`, `pin_photo_develop(id, pins)`, `restore_photo_develop(id, &DevelopState)`, implemented in `sqlite/store.rs`. Alternatively, state that these writes are separate `DevelopStore` transactions and reword Tasks 2, 6 and 7. |
| L4 | **Undo cannot reach `DevelopService`.** `HistoryService` holds only `store`, `clock` and `history` (`history.rs:470-482`). `apply` has no engine, but restoring "the hash equals the earlier hash" (C6(a)) needs either the stored recipe or a re-resolve. `DevelopService::new` (`develop.rs:65-83`) takes no `History`, so `write_photo_layer` cannot record a step (C4(b) "no step is recorded"). Task 3's `apply_step` has no caller. | plan gap + free choice | H | Name the wiring: `DevelopService` gets `Arc<History>`; `History` gets a develop-step hook that `HistoryService::reverse` calls for `StepKind::Develop`, set in `integrations/src/lib.rs`. Delegate explicitly: the step either also stores `engine`, `resolved_json` and `resolved_hash` before and after, so undo restores them exactly with no engine call, or undo re-resolves on the restored pins with the current engine. Counters on undo/redo: see L14. |
| L5 | **Settings' main and condition looks cannot reach placement.** `place_arrival(store, clock, events, shots, photo_id)` (`template_placement.rs:37`) is called from `arrival.rs:408`. Settings updates without a rebuild are wired in `integrations/src/lib.rs:713` (`set_shadow_previews`). `DevelopSettings` lives in `domain/develop.rs:419-433` (and is `Copy`), not in `settings_file.rs`. Neither `arrival.rs` nor `lib.rs` is in Files. | plan gap | H | Amend Task 2 and Files. `DevelopSettings` gains `main_look`, `condition_look: Option<LookId>` with `#[serde(default)]`. `DevelopService` holds them and they are set at build and on each settings save, at the `lib.rs:713` precedent. `ArrivalService` passes them to placement. Files: add `services/arrival.rs` and `integrations/src/lib.rs`; `settings_file.rs` probably needs no edit. |
| L6 | **Untemplated and Unassigned arrivals get no look.** `place_arrival` returns before any write when the session has no template (`template_placement.rs:53-55`). MC-ND9 §1 says "…else Settings' main look". 10G §4 says other sessions "behave exactly as today". The other row-creating paths (`photo_insert_or_get`, `bring_back`, quick pictures: NE4 projection L10) are also unstated. | plan gap | H | Amend Task 2. Every arrival not placed by a template (untemplated session, Unassigned) gets `development.main_look` in its arrival transaction (or right after it). Add row **C1(g)**: an arrival in an untemplated session gives `look_id = B`. Delegate the other creation paths explicitly (recommended: `bring_back` and `photo_insert_or_get` stamp the main look; copies follow C7). |
| L7 | **Template edits erase a shot's look.** `template_rules.rs:186-200` builds a `ShotChange` by diffing a full wanted `Presets` against the base. The command layer builds `Presets` from a DTO that has no look (`commands/templates.rs:607-620`) and passes it to `container_presets_set(container_id, presets)` (`templates.rs:198`). Once `look` is a field, every existing editor save would write `look: None` on a container, or `ShotChange.look = Some(None)` on a rule. That silently drops a look the person set (from NE11 on). "A rule's change wins" lives in `mechanisms/template.rs:214` `changed_presets`, which is not in Files. C1(c) and C1(e) need a method that sets a look; none is named. | plan gap | M | Amend Task 1. Existing preset edits never change a look: the service keeps the stored look and the rule diff ignores it. Name the methods that set one, e.g. `TemplateService::container_look_set(container_id, Option<LookId>)` and the rule equivalent; C1(c), C1(e) and NE11 call them. Files: add `mechanisms/template.rs`, `services/template_rules.rs` and `apps/desktop/src-tauri/src/commands/templates.rs` (compile edit only). |
| L8 | **`AddedShot.look` vs `AddedShot.presets.look`.** `AddedShot` already has `presets: Presets` (`domain/template.rs:111`), so a separate field would duplicate it. Master plan §4.3 says "the same on … `AddedShot`". | free choice | L | Delegate: the look goes through `presets.look`. |
| L9 | **Which photos `place_arrival` stamps.** `place_template_photos` re-places every template-placed photo on each arrival (10G §4 rule 5 "late earlier shot", Condition overflow; `template_placement.rs:140-190`). "`place_arrival` writes `look_id`" does not say whether only the arrived photo is stamped or every photo it moves. | plan gap | M | Amend Task 2: only the arrived photo is stamped. Moves of other photos are re-placements and keep their `look_id`, in the spirit of MC-ND9 §1 ("reclassification never changes `look_id`"). |
| L10 | **What Back to template's re-stamp does.** `back_to_template` touches only photos that `differs()` selects (`template_placement.rs:394-414`, 10G §6 rule 2). A photo whose place matches but whose shot's look changed is never re-stamped. The plan does not say whether a re-stamp re-resolves, changes pin state or `look_rev`, or moves counters. C1(f)'s "in the same undo step" has no exact outcome. `PhotoState` (`history.rs:176-182`) has no `look_id`, so undoing the step cannot restore it. | plan gap | M | Amend Task 2 and C1(f). Back to template re-stamps only the photos it re-applies. When `look_id` changes, the event is the table's "person writes the photo layer (look picker)" row. `PhotoState` carries `look_id`. C1(f) outcome: "…sets C; one undo of that step restores `look_id` A together with the place". The C1(f) fixture must leave the photo differing (placed by hand away from its container). |
| L11 | **The look picker's `look_rev` on `look_pinned` and `pinned` photos.** The table says "unchanged state", but the pinned `look_rev` is a revision of the *old* look. C6(b) expects the pins to change and then be restored. | plan gap | M | Amend Task 3. The look picker (and L10's re-stamp) sets `look_id` and `look_rev` to the new look's current revision in every state. Baseline and session pins are unchanged; the state follows the table. |
| L12 | **`by_hand` for (pinned × person writes) is not stated.** C2 asserts `by_hand` per cell. | plan gap | M | Amend C2: `by_hand = true`. Back to look clears it, and C7(a)'s "pinned with `by_hand`" can then arise both ways. |
| L13 | **"Set to current" in C2 cannot be decided as written.** NE4's resolve already records `baseline_rev` and `session_rev` on every row (`develop.rs:189-193`). `look_rev` on a `following` row is undefined. Unless each field is stale before the event, "current" cannot be told apart from "unchanged". Re-develop on a `following` photo changes nothing unless the engine identity changed. The identity, `os_build` included, is inside the recipe and its hash (`mechanisms/develop.rs:454-466`, `resolve` `engine`). | plan gap | M | Amend C2 with an enumerated 12-cell expectation table. Per cell: new state, `by_hand`, `overrides`, and for each of `baseline_rev`, `look_rev`, `session_rev`, `engine` one of current / unchanged / cleared. State the fixture: before the event, the fake engine's `os_build` has changed, and every layer a state does not follow has a newer revision than the row's pins. State that every resolve records the revisions it used in all three fields. |
| L14 | **M-ND9's counters for Back to look, Re-develop, undo/redo, confirmation and copy have no row.** Only person writes (C4(a), C4(b), C4(d), C4(e)) and a look revision (C4(c)) assert counters. R-N4 says "re-developing a published photo makes its session dirty", and undo/redo are retouches. | plan gap | M | Amend C2: the outcome per cell also gives `adjusted_gen`, `retouch_gen` and the session's `change_seq` on a native-sourced photo; confirmation moves none of them. C6(a): add the counters after the undo and after the redo. |
| L15 | **C4(a)'s fixture cannot be built, and M-ND9's "a person's action on a pinned photo makes its session dirty" has no row.** After NE6, confirmation pins every photo in the frozen lists, and the main list includes unreviewed photos (`publish.rs:785-806`). So a `following` photo in a published session is either Deleted or arrived after the publish. An arrival bumps `change_seq` (`touch_session_on_arrival`), so "reads dirty" would have two causes (charter rule 2 companion). C5(c) asserts only the re-resolve. | plan gap | M | Amend C4(a). The photo is the `pinned` photo of a published, clean session (`with_fake_shop`, publish done, link ready); then the test sets `source = native`. Outcome: `adjusted_gen` and `retouch_gen` + 1, `change_seq` + 1, clean before, dirty after. C4(c)'s "not dirty" can never fail on an unpublished session; `change_seq` unchanged already carries it, so drop it or keep it as a note. |
| L16 | **C5(a) fixture.** Unreviewed photos are in the frozen main list (changelog 44, `publish.rs:785`), so "a third photo in neither list" must be Deleted. "Look keeps its pinned revision" equals "current" unless the look moved on. | plan gap | L | Amend C5(a): the third photo is Deleted, and the look has a newer revision than the `look_pinned` photo's `look_rev` at confirmation. |
| L17 | **C5(c) expected value.** "Re-resolves on its pinned … revisions" is indistinguishable from "current" unless the layers moved after pinning. | plan gap | L | Amend C5(c). Before the write, baseline, look and session each have a newer revision than the pins. Expected `resolved_json` = `mechanisms::develop::resolve` over the pinned revisions + the new layer + the current engine. |
| L18 | **A table cell with no row: copying a `pinned` photo without `by_hand`.** The delegation text says it copies as `following`, but C7(a) covers only three sources. "Published pins are never copied" is also unasserted. | plan gap | L | Amend C7(a): add a fourth source (pinned, `by_hand = false`) → `following`. For every copy, `baseline_rev` and `session_rev` are not the original's pinned values. |
| L19 | **C3(b) fixture.** A new revision with equal effective values gives an equal hash (M-ND8), so "re-resolves" would be invisible. | plan gap | L | Amend C3(b): the new baseline and session revisions change an effective value. Outcome: the hash changes and `baseline_rev` / `session_rev` = the new revision for `following` and `look_pinned`; the `pinned` row is byte-identical. |
| L20 | **C3(c) fixture.** Because `os_build` is in the hash, any resolve after the change moves a following photo's hash. A queued `develop_native` row, or a missing preview at start (`check_missing_previews`, `develop.rs:301-327`), would do this. | plan gap | L | Amend C3(c): the lane is drained and every preview file is present before `set_os_build` and `restart_with_startup`. |
| L21 | **Carry-forwards routed to NE6 that the plan does not mention.** Backlog NE4 note (1) and NE5 note (3): photos never given a native preview, "NE6, which resolves at placement". NE5 note (2): `develop_get` creates a row on read and takes a write lock, "tidy when NE6 touches state". | plan gap (routing) | M | Coordinator: fold both into NE6 (a Task line; L1/L6's resolve on placement may close note 1) or re-route them in the backlog with a reason. |
| L22 | **The Files list is inaccurate.** Missing: `ports/store.rs` (L3), `services/arrival.rs` and `integrations/src/lib.rs` (L1, L4, L5), `mechanisms/template.rs`, `services/template_rules.rs`, `commands/templates.rs` (L7). The `Presets {` literal appears 65 times in 29 files (about 20 of them in `testkit/tests/suite/`, plus `phone_view.rs:194`, `src-tauri/src/lib.rs:5241`), and `ShotChange {` in `mechanisms/template.rs` (5). Adding a field forces edits at each. `settings_file.rs` likely needs none. | plan gap | L | Amend Files. State that the literal-site edits are compile-required Deviations, or give `Presets` and `ShotChange` a `..Default::default()` convention. |
| L23 | **Smaller choices to delegate in writing.** The `write_photo_layer` signature: layer, changes as absolute values in control units, refusal through `validate_layers` with `ControlOutOfRange` storing nothing. A Settings look id that no longer exists: stamp it and resolve with no look layer, or stamp NULL. | free choice | L | Add both to "Delegated choices". |
| L24 | **PC-2 against 07B** (asked by the plan's Notes). The 07B header (amended N10) says a retouch is a change "made in Capture One or in Session Manager's adjustments". PC-2 says a shadow-recipe change never dirties. The substance agrees: a Capture One photo's published rendering is Capture One's, and 07B MC-21's retouch for it is Capture One's adjusted event. C4(d) asserts exactly this. The header's wording is not limited to native photos. | intention wording (no gap) | L | No plan change. Orchestrator: optional book-pending note to scope the 07B header's "Session Manager's adjustments" to native-sourced photos. |

## Reality checks
- Every cited symbol exists: `Presets`, `ShotChange` (`shape: Option<Option<Shape>>` precedent), `AddedShot`;
  `place_arrival` (`template_placement.rs:37`), `back_to_template` (`:1471`); `StepKind` (`history.rs:50`), with
  `Develop` appended at the end of the enum; `PublishService::confirm` (`publish.rs:975`); `ReviewService::copy_photos`
  (`review.rs:305`) and `classify` (`:49`); `ExportService` (`export.rs:200`); `ensure_template_columns` and
  `ensure_template_rule_tables` (in `ensure.rs`); `PinState` and `PhotoDevelop` (`domain/develop.rs:331, :358`);
  `photo_develop` already has every MC-ND9 column (`sqlite/develop.rs:357`).
- `Pins`, `next_pin_state`, `reaches` and `counters_for` are new, as the plan marks them.
- `DevelopRuntime::set_engine` and a settable `os_build` exist (`fake_develop.rs:262`); `TestApp::restart_with_startup`
  re-binds the same fake (`test_app.rs:904-925`). C3(c) can be built (see L20).
- The copy path (`store.rs:2239-2253`, `insert_photo_develop(copy_of)`) is in Files (`store.rs`). Its SQL already runs
  inside `StoreTx`, so C7 needs no port change.
- `resolve` currently uses `RecipeLayers::default()` for the look and returns early for `pinned` (`develop.rs:139,
  174`). NE6 must give it the look layer (current revision for `following`, `look_rev` for `look_pinned`) and a
  re-resolve on pins for a person's action on a `pinned` photo (§6, C5(c)). Task 4 implies this; it is listed here so
  the implementer reads it.
- Every MC-ND9 §2 cell has a row except copy of pinned without `by_hand` (L18). Every M-ND9 clause is served except
  the counters of L14 and "pinned action → dirty" (L15). The MC-ND9 §1 "else main look" for untemplated arrivals has
  no row (L6).

## Criteria decidability (can the test be written now / can the system produce the fixture)

| Row | Writable now? | Fixture producible? | Blocking ledger rows |
|---|---|---|---|
| C1(a) | no: no path for Settings' look into placement | yes once L5 | L5 |
| C1(b) | no | yes | L5 |
| C1(c) | no: no method sets a look on a rule | yes once L7 | L5, L7 |
| C1(d) | no | yes (N+1 arrivals with one current shot, 10J MC-LV3) | L5 |
| C1(e) | no: no method sets a shot's look | yes once L7 | L7 |
| C1(f) | no: "same undo step" has no exact outcome | yes if the photo is left differing | L3, L10 |
| C2 (12 cells) | no: pin fields and counters per cell not enumerated | yes with L13's fixture | L4, L11, L12, L13, L14 |
| C3(a) | no: no propagation entry | yes | L1, L2 |
| C3(b) | no | yes, with values that differ | L1, L19 |
| C3(c) | yes | yes with a drained lane | L20 |
| C4(a) | yes | **no** as written (following photo in a published session) | L15 |
| C4(b) | no: no step recording | yes | L4 |
| C4(c) | no | yes; "not dirty" cannot fail | L1, L15 |
| C4(d) | yes | yes (test sets nothing; source is `capture_one`) | — |
| C4(e) | yes | yes (copy, then the test sets `source = native` on both rows) | — |
| C5(a) | no: third photo's class; stale look revision | yes once amended | L2, L3, L16 |
| C5(b) | yes | yes | — |
| C5(c) | no: expected recipe not distinguishable | yes once amended | L17 |
| C6(a) | no: undo routing | yes | L4, L14 |
| C6(b) | no: look picker's `look_rev` on pinned | yes | L4, L11 |
| C7(a) | yes, but one cell missing | yes | L18 |

No row's outcome is owned by an external dependency. The engine is the repository's own fake, with an identity shape
that NE2 and NE4 already grounded. Charter rule 17 has nothing to ground here.

## Write perimeter of this session
- Created: `docs/implementation/handoffs/reviewer/handoff_NE6_following_and_pinning_projection_r0.md` (this file).
- Nothing else: no plan, intention, code or test edits, no archgraph delta, no commit.

## Appendix (non-authoritative; discard): skeleton notes
Not guidance for the implementer. These are recorded only to show the ledger came from a derivation. `Transition { state,
by_hand: Keep|Set(bool), overrides: Keep|Clear|Write, pins: per-field Keep|Current|Clear, engine: Keep|Current }`;
`Event { PersonWrites, BackToLook, Confirmation, Redevelop }`; `reaches(state, Change::{Look, Baseline, Session,
Engine})`; `counters_for(Origin::{Person, Automatic}, hash_or_key_changed) -> Bumps { adjusted, retouch_and_seq }`,
with "native, own session only" applied by the service.
