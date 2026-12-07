---
phase: CR25_split_frame_and_rule_units
title: Split reframe after the full photo, units in set conditions — a framing made on the frame the person saw is fitted to the photo as stored (never refused for a frame change), the change of frame is announced so the Mac's editor follows it, the refusal is logged with its photo, reason and both frames; a set condition on a measured field gets a unit picker that starts in the field's usual unit and converts the typed numbers when the unit changes
difficulty: high
projection: no
depends_on: [CR24_phone_start_session]
blocked_on: none
---
# CR25 — Split reframe after the full photo; units in set conditions (changelog D33; book 10G §16)

**Tracker:** APPROVED (2026-12-06, opus) — review r1 APPROVED_WITH_NOTES: perimeter = the 52 declared paths over U1 `b9707849` / U2 `5d46ced0` / U3 `15976b6c` + closing `e0ce3136` (tracker, Review log, handoff); Review-mode Rust 47/47 ✓ and vitest 1,028/1,029 on clean `90eea7f0` (the one red = the known `p33_split_grid` C4(d) flake, green alone and in 2 workspace re-runs; CR25 touches nothing it reads); all 35 rows have a boundary test that fails on a wrong outcome; every framing save path carries `made_on` (FM7), saves without it behave as before (C1(c), C2(b)), no unit factor in TypeScript, the 1 px rule unchanged, the fixed phone tests and prediction JSONs untouched; no assumption contradicts 10G §16 / §5 FM, CU; H1–H8 hold; 3 backlog notes (`backlog_corrections/CR25_split_frame_and_rule_units.md`); handoff `handoff_CR25_split_frame_and_rule_units_review_r1.md`.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
(U1) **the Mac fits, never refuses, a framing made on another frame** (§5 **FM1–FM5**): framing saves carry the frame
they were made on (`made_on`, additive on the Mac's `composition_set` / `composition_apply` and the phone's photo
composition route); the core fits the rect to the stored frame before it validates; a refusal is logged with photo,
reason and both frames; the two places that store a master's frame announce the photos whose frame changed.
(U2) **the Mac and the phone say which frame they framed on** (§5 **FM6–FM7**): every framing save of the editor, the
grid's Split / Normal, Apply framing and the phone's Reframe carries `made_on`; the Mac's editor takes the photo's new
frame when the stored view shows one.
(U3) **units in set conditions** (§5 **CU1–CU5**): a unit picker on a measured condition, a default unit from the
type's own values, the numbers converted in core when the unit changes, and the owner's Sideboards case end to end.
**Not here:** the 1 px tolerance (it stays, FM3); the exposure (quick picture) routes (their frame never changes, QF4);
resets (they use the stored frame); the phone's set-fields step text for measured values (§8 v14); any other visible UI.

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 3 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR25·C<n>(<row>)`. Tests are named after their row (`cr25_c1a_<slug>`, Rust and TypeScript).
- **Open details:** read book 10G §16 and changelog D33, then `master_plan_corrections.md` §5 **FM**, **CU**, **FR**
  (FR1–FR3), **QF** (QF4, QF8), **IA** (IA4, IA8, IA12), **NC** (NC3, NC7), the v14 notes, §4.23, §6 (v14), §8 (v14);
  then the smallest option. Record each under **Assumptions**.
- §3's Perimeter rule applies.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR25_split_frame_and_rule_units.md`.
- **Implementer: Claude** (the orchestrator launches with `PSM_IMPLEMENTER=claude`). The plan sets no `implementer:` key.
- **Never in the suite:** the camera, Capture One, the phone hardware, Shopify, OpenAI, the network.
- **No file under `apps/desktop/src/phone/__tests__/` changes except the new CR25 file and `lv10_save_and_guides.test.tsx`
  (its `lv10_c14a` body gains `made_on`, U2)**; `prediction_cases.json` and `mac_prediction_cases.json` stay as they are.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The core fits a framing made on another frame; the refusal line; masters announce frame changes (FM1–FM5) | 5 | 13 | yes (core, infra, integrations, desktop commands, bindings; suite) |
| U2 | The Mac's editor follows the frame; every Mac and phone framing save carries `made_on` (FM6–FM7) | 3 | 5 | yes (compose, workspace, phone; vitest) |
| U3 | The unit picker, the default unit, the conversion in core, the Sideboards case (CU1–CU5) | 5 | 17 | yes (core, infra, desktop commands, bindings, settings; suite, vitest) |
| **Total** | | **13** | **35** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `plans/CR20_split_reframe_and_set_photos.md` and its Review log (FR: `fitted`, `refit_rect`, the frames P/M of
  `cr20_split_reframe.rs`); `plans/CR22_instant_everywhere.md` U2 (framings on the session's lane); `plans/CR19_…` U4
  (number conditions); `plans/CR24_phone_start_session.md` (`session_actions::start`, `fields`, `set_in_use`).
- `master_plan_corrections.md` §3 (v14 delta), **§4.23, §5 FM, CU**, FR, QF (QF4, QF8), IA (IA4, IA8, IA12), NC, the v14
  notes, §6 (v14), §8 (v14).
- Book `10G` §16 (decisions 1–2), §11 rule 1, §14; `10D` MC-27 (geometry and validation, unchanged); `08B` MC-A1 (the
  unit factors, unchanged); changelog D33.
- Guide: `04_change_impact.md` §Shooting templates (the FR row), §The phone (the composition routes row), §Instant
  actions; `05_working.md` §Where the logs are (`composition.refit`, `action.done`).

## What planning found (verified in code, 2026-12-06)
- **Why the owner's split reframe was refused (the cause, two parts).**
  1. *The full photo's frame is stored without a word.* When a master is prepared in advance
     (`services/export.rs::commit_prepared`, :1088) or arrives for an export (`master_ready`, :1179–1196),
     `Store::adopt_frame` runs `adopt_frame_tx`'s compatible-master branch (`infra/sqlite/store.rs` :792–807): it writes
     the master's size as the frame and (CR20 FR2) fits the rect, **without a revision bump and without an event** — both
     callers emit `PhotoChanged` only for `commit.needs_review` (:1120, :1189). No event → no `session_rev` (the hub bumps
     the revision only on events, `integrations/src/lib.rs` :1681–1693) → the Mac's views never read again (IA8) and the
     phone gets no `session` message. Both apps keep showing the preview's frame (2560×1707) for minutes.
  2. *The Mac's editor never changes its frame once open.* The machine takes `frame` only at entry / `SwitchPhoto`
     (`features/compose/machine.ts` `entryValues` :155, `adopt` :215); its `Saved` (:378–383) replaces the values but
     keeps `state.frame`; `ComposeMode.tsx` (:172–186) hands it a `Saved` only when the composition's **revision**
     changes, and a frame adoption keeps the revision.
  So every save after the master arrived — a drag, a zoom, S (`ComposeMode.tsx` `setKind` → `refit(…, state.frame)`) or
  the grid's Split (`WorkspacePage.tsx` :335) — sends a rect made on 2560×1707, and `CompositionService::set_unrecorded`
  (`services/composition.rs` :115) validates it on 9504×6336: `split_ratio` / `off_shape` by about 2·r.w px, refused as
  `composition_invalid`. The phone's Reframe (`phone/components/ReframeEditor.tsx` :64, the view's frame) passes the
  revision check of `set_at_revision` (the revision did not move) and fails the same validation. The work Mac's log shows
  exactly this order: `composition.refit … from=2560x1707 to=9504x6336` at each "master prepared in advance", then
  `refused:composition_invalid`; after the owner's Normal/Split toggle the editor had re-entered the photo and saved on
  the right frame. The reproduction is C1(c) (today's behaviour, kept for a save without `made_on`).
- **Every place a photo framing is saved** (FM7 lists the frame each one uses):
  Mac — `useWorkspaceState.ts` :298 (`composition` → `setComposition`, from the editor's `useCompositionSaves` and the
  grid's single Split / Normal), :312 (`composition_apply` → `applyComposition`, from Apply framing and a multi-photo
  Split / Normal, `WorkspacePage.tsx` :326–340, :354–361), `ComposeMode.tsx` :274 (paste goes through the machine);
  `composition_reset` (stored frame, unchanged); QF8's stand-in saves (`ComposeMode.tsx` :146–160 → the exposure route,
  validated on the quick frame, which never changes: QF4 (b)). Phone — `PhoneApp.tsx` :683 (`composition` →
  `saveComposition`, `api.ts` :225); `composition_reset` and `compose_quick*` unchanged. Core — the Mac's
  `instant::composition_set` (:434) and `composition_apply` (:480) and the phone's `routes.rs::save_composition`
  (:1040) all reach `CompositionService::set_unrecorded`: **the one place to fit** (FM2).
- **The refusal line today** is IA9's `action.done … outcome=refused:composition_invalid` (`instant.rs` :64–80): no
  photo, reason or frame; the phone's route logs its `phone.request` line. A separate `composition.refused` line from
  `set_unrecorded` covers the Mac's set, apply and the phone at once (FM4; §8 v14).
- **Why conditions start in mm.** Shopify's dimension units are `MILLIMETERS, CENTIMETERS, METERS, INCHES, FEET, YARDS`
  in that order (`commerce/shopify/type_map.rs` :13; the adapter stores them as `validations.units` with `unit_names`,
  `adapter.rs` :641–646, `p12_shopify_adapter.rs` `c4i`). The rule editor starts every measured condition on
  `field.units[0]` (`RuleConditions.tsx` :65, :153, :193). The item form preselects a value's **own** unit, else
  `units[0]` (`features/form/inputs/DimensionInput.tsx` :11), so for an empty field it too says mm; for the owner's
  Sideboards, whose values come from the shop in `CENTIMETERS`, it shows cm. CU2 follows that: the type's values decide.
- **The stored unit and its text already exist.** `condition_of` (`services/template_rules.rs` :106, unit check :152–164)
  stores the shop's code; `condition_text` (`mechanisms/property_rules.rs` :303) writes the neutral name ("mm") from
  `unit_names`; `rule_conditions_set` (:531) rewrites the auto name from it (:548). Every reader of a condition's words —
  the set bar's name and sentence, the template info, Choose set, the Compare picker's set names, the phone's Item drawer
  `rule`, CR24's `set_in_use` (phone step and `session_actions::fields`) — reads those Rust texts. The only place
  TypeScript shows a condition's unit is `RuleConditions.tsx` (the `rule-condition-unit` span).
- **Holding already converts** (`property_rules.rs::number`, :164–190: both sides scaled by MC-A1's `factor` through
  `unit_names`). The owner's set "Height Dimension is less than 700 mm and Width Dimension is greater than 1800 mm" does
  not apply to a 76 cm high sideboard: correct (D33); C12 proves it with the shop's own shapes.
- **External shapes the rows use (rule 17).** A Shopify dimension value as our code receives it:
  `type_map::from_platform_string(CoreType::Dimension, "dimension", r#"{"value":190.0,"unit":"CENTIMETERS"}"#)`
  (`type_map.rs` :195–203; the stored string's form is evidence SV-1, `docs/intention/evidence/shopify_admin.md` :100);
  a dimension definition as the adapter builds it: `validations = {"units": type_map::DIMENSION_UNITS, "unit_names":
  type_map::unit_names()}` (`adapter.rs` :641–646). Both are `pub` (`p12_shopify_adapter.rs` :20 imports them).
- **Fixtures by type.** Rust: `cr20_split_reframe.rs` (frames `P` = 2560×1707 Preview, `M` = 9504×6336 Master; its
  `adopt` helper over `Store::adopt_frame`; its log capture of `composition.refit`); `p69_faster_export_and_publish.rs`
  (`shop_app`, `photo` with a 2560×1707 adjusted preview, `prepare_all`, `complete_render_with` for a master of chosen
  size, the export run waiting for a master); `cr17_shop_values.rs` / `cr24_phone_start.rs` (`TestApp::with_fake_shop`,
  products with `shop.values`, `tables_with_set`, `session_actions::start`); `TestPhone`. Vitest: the compose `harness.tsx`
  (`setComposition` mocked at `@/services/compositions`, `savedValues`), the workspace suites of CR22
  (`cr22_session_actions.test.tsx`), the phone's `phoneEnv()` / `FakeMac` and `lv10_save_and_guides.test.tsx`'s editor
  helpers, the settings suites' `FIELDS` / `cond` helpers (`cr11_picker.test.tsx`).

## Shared for all units
- **Suites:** `crates/testkit/tests/suite/cr25_frame_change.rs` (U1, + `mod`), `crates/testkit/tests/suite/cr25_rule_units.rs`
  (U3, + `mod`); vitest `features/compose/__tests__/cr25_frame_follow.test.tsx`, `features/workspace/__tests__/
  cr25_made_on.test.tsx`, `phone/__tests__/cr25_reframe_made_on.test.tsx` (U2), `features/settings/__tests__/
  cr25_unit_picker.test.tsx` (U3).
- **Core mechanisms (unit tests allowed):** none (the conversion is proven at `rule_condition_unit_set`).
- **Frames and values of U1–U2** (inputs we choose): `P` = 2560×1707, `M` = 9504×6336. `SPLIT_P` = kind `split`, the
  photo's shape, `named`, 0 turns, no flip, straighten 0, rect `{x: 0.05, w: 0.9, h: 0.9·2560/(2·1707), y: (1 − h)/2}`
  (valid on P; on M `split_ratio`, ≈ 1.67 px). `SQUARE_P` = kind `normal`, shape `1:1`, `named`, rect `{x: 0.1, y: 0,
  w: 1707/2560, h: 1}` (valid on P; on M `off_shape`, ≈ 1.24 px).

## Unit 1 — The core fits a framing made on another frame (FM1–FM5)

**Unit id:** `CR25·U1` · **Rows:** CR25·C1–C5 · **Changes app files:** yes

### Goal
`CompositionService` fits a framing whose `made_on` differs from the stored frame before it validates (FM2); the Mac's
commands and the phone's route take `made_on` (FM1, additive); a refusal logs `composition.refused` (FM4); the two master
sites announce the photos whose frame changed (FM5).

### Files
- **New:** `crates/testkit/tests/suite/cr25_frame_change.rs` (+ `mod`).
- **Edited:** `crates/core/src/services/composition.rs` (`set_made_on`, `set_at_revision_made_on`, `apply_made_on`; the
  fit and the refusal line in `set_unrecorded`), `crates/core/src/ports/store.rs` (`FrameCommit.changed`),
  `crates/infra/src/sqlite/store.rs` (`adopt_frame_tx` fills `changed`), `crates/core/src/services/export.rs` (the two
  master sites emit), `crates/integrations/src/instant.rs` (`composition_set` / `composition_apply` take `made_on`),
  `crates/integrations/src/phone/{routes.rs, wire.rs}` (`CompositionBody.made_on`), `apps/desktop/src-tauri/src/commands/
  compositions.rs` (`composition_set` + `made_on: Option<FrameDto>`, `CompositionApplyItemDto.made_on`),
  `apps/desktop/src/services/bindings.ts` (generated), `apps/desktop/src/services/compositions.ts` (`setComposition(…,
  madeOn?)`, `CompositionApplyItem.made_on?`, passed as `null` when absent).
- **Construction-only edits (§3 Perimeter rule):** the three `instant::composition_set(` call sites in the suite
  (`cr21_mac_prediction_cases.rs` :336, `cr22_instant_commands.rs` :292–293) gain `None`.
- **Earlier tests expected to change in behaviour:** none.

Guide: `04_change_impact.md` (the FR row: framing saves ↔ the frame they were made on ↔ the fit in `set_unrecorded`; the
master sites ↔ `PhotoChanged` ↔ `session_rev`), `05_working.md` (`composition.refused`; `composition.refit`'s `from=` is
now also the frame a save was made on).

### Ordered tasks
1. `set_unrecorded(photo_id, values, made_on: Option<Frame>)`: with `made_on` ≠ the stored frame, `values :=
   fitted(photo_id, &values, Some(made_on), stored)` (FR1, which logs `composition.refit`); then `validate` as today; on
   its `Err(reason)` log `composition.refused …` (FM4) and refuse. `set`, `set_at_revision`, `apply` keep their
   signatures (`made_on` = None); add `set_made_on`, `set_at_revision_made_on`, `apply_made_on` (FM1, §4.23).
   `set_at_revision`'s "same values save nothing" compares the fitted values.
2. `instant::composition_set(h, request_id, photo_id, values, made_on)`, `composition_apply` items `(id, values,
   made_on)`; the Tauri commands and DTOs (FM1); `cargo test -p psm-desktop export_bindings`; `compositions.ts` passes
   `madeOn ?? null` / `made_on ?? null`.
3. The phone: `CompositionBody.made_on: Option<Frame>` (`#[serde(default)]`); `save_composition` calls
   `set_at_revision_made_on`.
4. FM5: `FrameCommit.changed` filled by `adopt_frame_tx` (photos whose stored frame size or rect changed and that did not
   become `needs_review`); `commit_prepared` and `master_ready` emit `PhotoChanged` once per photo of `needs_review ∪
   changed`.

### Criteria (5 criteria, 13 rows)
Fixture: as `cr20_split_reframe.rs`: an active session S with photos X and Y, each adopted on `P` (Preview) then on `M`
(Master) through `Store::adopt_frame` (FR2 fits their stored rects to M); X's composition at revision r. The log read as
CR20's tests read it.

| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR25·C1(a) | `instant::composition_set(h, Some(id), X, SPLIT_P, Some(P))` | the fixture | `Ok`; X's stored composition: kind `split`, rect = `refit_rect(SPLIT_P, M)`, `validate(stored, M)` is `Ok`, revision r + 1, origin `user` | FM2, 10G §16 (2), D33 |
| CR25·C1(b) | the same with `SQUARE_P` | the fixture | `Ok`; kind `normal`, shape `1:1`, rect = `refit_rect(SQUARE_P, M)`, valid on M, revision r + 1 | FM2, 10G §16 (2) ("a fixed shape") |
| CR25·C1(c) | the same with `SPLIT_P`, `made_on` `None` | the fixture | `Err` with code `composition_invalid` and `data.reason` = `split_ratio`; X's stored composition unchanged (revision r, same rect) | FM1 (absent = today), FM2 |
| CR25·C1(d) | the same with `SPLIT_P`, `made_on` `Some(M)` | the fixture | as C1(c) (nothing is fitted when the frame did not change) | FM2 |
| CR25·C2(a) | `POST /photos/{X}/composition {session_id: S, revision: r, values: SPLIT_P, made_on: {w: 2560, h: 1707}}` (`TestPhone`) | the fixture | 200; the answer's `revision` = r + 1; X's stored rect valid on M | FM1, FM2, 10G §16 (2) ("and on the phone") |
| CR25·C2(b) | the same body without `made_on` | the fixture | 400 `composition_invalid`; X unchanged | FM1 (an older phone page keeps today's behaviour) |
| CR25·C3(a) | `instant::composition_apply(h, None, [(X, SPLIT_P, Some(P)), (Y, SQUARE_P, Some(P))], [])` | the fixture | `applied` = [X, Y], `refused` = []; both stored rects valid on M; one history step | FM1, FM2 |
| CR25·C4(a) | the log | C1(a) | exactly one line `composition.refit photo=<X> reason=split_ratio from=2560x1707 to=9504x6336` | FM2, FR3 |
| CR25·C4(b) | the log | C1(c) | one line `composition.refused photo=<X> reason=split_ratio frame=9504x6336 made_on=-`, and the line `action.done kind=composition_set subject=session:<S> request=<id> ms=<integer> outcome=refused:composition_invalid` | FM4, 10G §16 (2) ("the refusal reason, the photo and both frames are logged") |
| CR25·C4(c) | the log | C1(d) | one line `composition.refused photo=<X> reason=split_ratio frame=9504x6336 made_on=9504x6336` | FM4 |
| CR25·C5(a) | a master prepared in advance (`p69`'s `prepare_all`; the fake Capture One's master rendered at a size ≠ 2560×1707, the fixture's choice) | a Ready session as `p69`'s `photo` builds it (adjusted preview 2560×1707), its photo Z framed `SPLIT_P` | one `AppEvent::PhotoChanged {photo_id: Z, session_id}` from the commit; the session's revision (`AppHandles::revisions().of(session)`, IA4) greater than before it; in `instant::session_view(h, session)` (what `session_get` answers) Z's composition frame = the master's size and its rect valid there | FM5, IA4, IA8 |
| CR25·C5(b) | a master delivered to a running export (`master_ready`, as `p69`'s export rows run it) | the same, the master's size ≠ 2560×1707 | the same three outcomes | FM5 |
| CR25·C5(c) | a master prepared in advance of exactly 2560×1707 | the same | no `PhotoChanged` for Z from the commit | FM5 (a frame that only confirms the size changes nothing, FR2) |

### Delegated choices
- Where `made_on` is compared (`Frame` equality on `w`, `h`).
- How the master's size is chosen in C5 (any size that changes the frame; a small 3:2 TIFF keeps the suite fast).

### Unit test commands
- `cargo test -p psm-testkit --test suite -- cr25_frame_change:: cr20_split_reframe:: lv10_phone_composition:: p28_composition_foundation:: p34_composition_apply:: p69_faster_export_and_publish:: cr22_instant_commands:: cr21_mac_prediction_cases::`
- `cargo test -p psm-desktop export_bindings`
- `cd apps/desktop && npm run typecheck`

## Unit 2 — The Mac and the phone say which frame they framed on (FM6–FM7)

**Unit id:** `CR25·U2` · **Rows:** CR25·C6–C8 · **Changes app files:** yes

### Goal
Every Mac and phone photo framing save carries `made_on` (FM7); the Mac's editor takes the photo's new frame when the
stored view shows it (FM6).

### Files
- **New:** `features/compose/__tests__/cr25_frame_follow.test.tsx`, `features/workspace/__tests__/cr25_made_on.test.tsx`,
  `phone/__tests__/cr25_reframe_made_on.test.tsx`.
- **Edited:** `features/compose/{machine.ts, ComposeMode.tsx, useComposeGesture.ts, useCompositionSaves.ts}`,
  `features/workspace/{useWorkspaceState.ts, instantWorkspace.ts, WorkspacePage.tsx}`, `phone/{PhoneApp.tsx, api.ts,
  predict.ts}`, `phone/components/ReframeEditor.tsx`.
- **Construction-only edits:** vitest calls that assert every argument of `setComposition` / `applyComposition` gain the
  frame argument (counted by the implementer with `grep -rn "toHaveBeenCalledWith" … setComposition|applyComposition`).
- **Earlier tests expected to change in behaviour:** `phone/__tests__/lv10_save_and_guides.test.tsx` `lv10_c14a` (the
  save's body gains `made_on: {w, h}` of the image's frame).

Guide: `04_change_impact.md` (the phone's composition routes row: `made_on`; the compose modules: the editor follows the
frame).

### Ordered tasks
1. `useComposeGesture`: `onSave(photoId, values, frame)` with the frame of the machine state the `Save` effect came from
   (a `Save` never changes the frame; the `Effect` type is unchanged). `useCompositionSaves` → `lane.frame(photoId,
   values, ends, madeOn)`; the lane's `composition` action carries `made_on`; `setComposition(…, id, made_on)`.
2. FM6: `ComposeMode` hands the machine a `Saved` when the active photo's revision **or** frame (`w`, `h`) changes (no
   framing of it on the lane, as today); the machine's `Saved`, idle and with a composition whose frame differs from
   `state.frame`, takes that frame and the stored values (view recomputed).
3. `WorkspacePage`: Split / Normal from the grid and the menu pass the photo's view frame (the one `refit` used); Apply
   framing passes each photo's view frame (the one `refitClipboard` used) as the item's `made_on`.
4. The phone: `ReframeResult` `save` gains `frame` (the editor's frame at Done); the `composition` action and
   `saveComposition` carry `made_on`; `predict.ts` ignores it.

### Criteria (3 criteria, 5 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR25·C6(a) | the editor (`ComposeMode`, compose `harness.tsx`) | open on photo 1 (frame P, `SPLIT_P`); the workspace's stored view then gives photo 1 frame M at the same revision with the rect fitted to M; press → once | one `setComposition(1, values, <id>, {w: 9504, h: 6336})` with `validate(values, M) === null` | FM6, 10G §16 (2) |
| CR25·C6(b) | the editor | open on photo 1 (frame P, kind `normal`, the view not read again); `setComposition` mocked as the Mac answers for a stored frame M (fitted when the fourth argument is given, else refused `composition_invalid`); press S | one `setComposition(1, values, <id>, {w: 2560, h: 1707})` with `values.kind === 'split'` and `validate(values, P) === null`; no toast starting "Not saved" | FM7, 10G §16 (2) ("never has to make the photo Normal and Split again") |
| CR25·C7(a) | the grid's ⋯ menu | Split on photo 2 (not on the stage; view frame P, kind `normal`) | one `setComposition(2, values, <id>, {w: 2560, h: 1707})` | FM7 |
| CR25·C7(b) | Apply framing | a copied framing; photos 2 (frame P) and 3 (frame 1616×1080) selected; ⋯ → Apply framing | one `applyComposition` whose items are `[{photo_id: 2, values, made_on: {w: 2560, h: 1707}}, {photo_id: 3, values, made_on: {w: 1616, h: 1080}}]` | FM7 |
| CR25·C8(a) | the phone's Reframe | `phoneEnv()`, image 201 with `composition.frame` 2560×1707 at revision 1; open Reframe, pan, Done | one `POST /photos/201/composition` with body `{session_id: 7, revision: 1, values, made_on: {w: 2560, h: 1707}}` | FM7, 10G §16 (2) ("and on the phone") |

### Delegated choices
- How the lane's `composition` action names the field (`made_on`), as long as `setComposition` receives it.
- Whether the machine's frame change is a new event or `Saved`'s branch (one rule: idle → take the frame).

### Unit test commands
- `cd apps/desktop && npx vitest run src/features/compose src/features/workspace src/phone`

## Unit 3 — Units in set conditions (CU1–CU5)

**Unit id:** `CR25·U3` · **Rows:** CR25·C9–C13 · **Changes app files:** yes

### Goal
A measured condition shows a unit picker (CU1); a new condition starts in the field's default unit (CU2); changing the
unit converts the numbers in core (CU3); the set's texts show the chosen unit (CU4); the owner's Sideboards case holds
end to end with the shop's own shapes.

### Files
- **New:** `crates/testkit/tests/suite/cr25_rule_units.rs` (+ `mod`), `features/settings/__tests__/cr25_unit_picker.test.tsx`.
- **Edited:** `crates/core/src/mechanisms/property_rules.rs` (`convert_measure`), `crates/core/src/services/
  {template_rules.rs, property_rules.rs}` (`rule_condition_unit_set`, `default_units`), `crates/core/src/ports/store.rs`,
  `crates/infra/src/sqlite/store.rs` (`StoreTx::measured_units`), `apps/desktop/src-tauri/src/{commands/templates.rs,
  lib.rs}` (`template_rule_condition_unit_set`, `RuleFieldDto.default_unit`, the command registered),
  `apps/desktop/src/services/{bindings.ts, templateRules.ts}`, `features/settings/{RuleConditions.tsx, SetBar.tsx}`.
- **Construction-only edits:** the `FIELDS` fixtures of `cr9_rules_editor`, `cr10_set_bar`, `cr11_picker`,
  `cr19_number_conditions` gain `default_unit: null`; any Rust `RuleFieldDto { … }` literal.
- **Earlier tests expected to change in behaviour:** `cr9_rules_editor.test.tsx` :186 reads the unit "cm" of row 2; the
  picker's shown value is still "cm" (if the query needs the picker's label, that line changes).

Guide: `04_change_impact.md` (§Shooting templates: a condition's unit ↔ `convert_measure` ↔ MC-A1's `factor` and the
definition's `unit_names`), `02_architecture.md` (the set editor's unit picker, the default unit).

### Ordered tasks
1. `property_rules::convert_measure(kind, definition, text, from, to) -> Option<String>` (CU3; `None` when a unit has no
   factor); `TemplateRulesService::rule_condition_unit_set(rule_id, index, input, from_unit)` (CU3, one transaction:
   convert, `condition_of`, replace the condition at `index`, the auto name, the views).
2. `StoreTx::measured_units(item_type, key)`, `property_rules::default_unit`, `TemplateRulesService::default_units`
   (CU2); `RuleFieldDto.default_unit`; the command `template_rule_condition_unit_set`; `export_bindings`.
3. `RuleConditions`: the unit picker (CU1, §6 v14) with `onUnit`; new conditions start with `default_unit ??
   units[0]`; `SetBar` sends `templateRuleConditionUnitSet` through its `change`.

### Criteria (5 criteria, 17 rows)
Fixture (Rust): `TestApp::with_fake_shop()`; three definitions imported as the Shopify adapter builds them:
`custom.height_dimension` "Height Dimension", `custom.width_dimension` "Width Dimension", `custom.depth_dimension`
"Depth Dimension", core type `Dimension`, `validations = {"units": type_map::DIMENSION_UNITS, "unit_names":
type_map::unit_names()}`; a "Sideboards" template with one shot and a set R; product SB (SKU `SB-190`, type "Sideboards")
in the fake shop with `shop.values` = Height, Width, Depth each `type_map::from_platform_string(CoreType::Dimension,
"dimension", r#"{"value":<76.0|190.0|42.0>,"unit":"CENTIMETERS"}"#)`.

| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR25·C9(a) | `rule_condition_unit_set(R, 0, {Width, greater_than, ["1800"], unit CENTIMETERS}, "MILLIMETERS")` | R's condition 0 = Width greater_than 1800 MILLIMETERS | R's condition 0 stored: values `["180"]`, unit `CENTIMETERS` | CU3, 10G §16 (1) ("converts the numbers already typed") |
| CR25·C9(b) | the same, `{Width, between, ["120.5", "140"], unit MILLIMETERS}`, from `"CENTIMETERS"` | R's condition 0 = Width between 120.5–140 CENTIMETERS | values `["1205", "1400"]`, unit `MILLIMETERS` | CU3 |
| CR25·C9(c) | the same, `{Width, greater_than, ["1800"], unit INCHES}`, from `"MILLIMETERS"` | as C9(a)'s input | values `["70.8661"]` (1800 ÷ 25.4, half away from zero at 4 decimals), unit `INCHES` | CU3, MC-A1 |
| CR25·C9(d) | the same, unit `FEET`, from `"MILLIMETERS"` | as C9(a)'s input | values `["1800"]`, unit `FEET` (no factor: kept as typed) | CU3 |
| CR25·C9(e) | the same, unit `CENTIMETERS`, from `"OUNCES"` | as C9(a)'s input | `InvalidValue("not one of the property's units")`; R's condition 0 unchanged | CU3 |
| CR25·C10(a) | R's `RuleView` | after C9(a) | `display_name` = "Width Dimension is greater than 180 cm"; `sentence` = "Sideboards where Width Dimension is greater than 180 cm" | CU4, 10G §16 (1) (the set's title) |
| CR25·C11(a) | `TemplateRulesService::default_units("Sideboards")` | three Sideboards items with Width stored in CENTIMETERS, CENTIMETERS, MILLIMETERS; no preset default | Width → `CENTIMETERS` | CU2, 10G §16 (1) ("the unit the field's values use") |
| CR25·C11(b) | the same | C11(a) plus the type's Details preset default for Width `{"value": "100", "unit": "INCHES"}` | Width → `INCHES` | CU2 ("the item form's preselected unit") |
| CR25·C11(c) | the same | no item values, no preset default | Width → `MILLIMETERS` (the field's first unit) | CU2 ("else the field's first unit") |
| CR25·C12(a) | `session_actions::start(h, Mac, None, Shop {SB}, false)` → `Started.set_in_use` | R = [Width greater_than 1800 MILLIMETERS] | `Some("Width Dimension is greater than 1800 mm")` | CU4, 10G §11 rule 1, D33 (the owner's case) |
| CR25·C12(b) | `session_actions::fields(h, SB's session).set_in_use` | R = [Width greater_than 1800 MILLIMETERS, Height less_than 700 MILLIMETERS] (`rule_conditions_set`) | `None` (the Original: 76 cm is not under 700 mm) | D33 |
| CR25·C12(c) | the same | R = [Width greater_than 180 CENTIMETERS] | `Some("Width Dimension is greater than 180 cm")` | CU4, 10G §16 (1) |
| CR25·C12(d) | the same | R = [Width greater_than 1800 MILLIMETERS, Height less_than 800 MILLIMETERS] | `Some("Width Dimension is greater than 1800 mm and Height Dimension is less than 800 mm")` | MC-A1 (the shop's `CENTIMETERS` read through `unit_names`) |
| CR25·C13(a) | the set editor (`SetBar` → `RuleConditions`, as `cr11_picker.test.tsx` renders it) | condition 1 = Width greater_than ["1800"] unit `MILLIMETERS`; field Width `units` [MILLIMETERS "mm", CENTIMETERS "cm", INCHES "in"], `default_unit` `CENTIMETERS` | a picker labelled "Unit of condition 1" showing "mm", its options "mm", "cm", "in" in that order | CU1 |
| CR25·C13(b) | the same | choose "cm" | one `templateRuleConditionUnitSet(<R>, 0, {key: 'custom.width_dimension', test: 'greater_than', values: ['1800'], unit: 'CENTIMETERS'}, 'MILLIMETERS')`; no `templateRuleConditionsSet` | CU1, CU3 |
| CR25·C13(c) | "+ condition" | choose Width (`default_unit` `CENTIMETERS`) | the saved list's new condition is `{key: 'custom.width_dimension', test: 'is', values: [], unit: 'CENTIMETERS'}` | CU2 |
| CR25·C13(d) | "+ condition" | choose a measured field whose `default_unit` is `null`, `units` [MILLIMETERS, CENTIMETERS] | its unit is `MILLIMETERS` | CU2 |

### Delegated choices
- `measured_units`' SQL (a join of `attribute_values` and `items`, or a read filtered in Rust), as long as CU2's rule
  holds.
- The picker's width; it uses `ChoiceSelect` and the existing tokens.

### Unit test commands
- `cargo test -p psm-testkit --test suite -- cr25_rule_units:: cr8_template_rules:: cr9_rule_fields:: cr11_all_fields:: cr19_number_conditions:: cr24_phone_start::`
- `cargo test -p psm-desktop export_bindings`
- `cd apps/desktop && npx vitest run src/features/settings && npm run typecheck`

## Guide files (flow §7A)
- `04_change_impact.md`: §Shooting templates — the FR row gains "a framing save carries the frame it was made on
  (`made_on`); `set_unrecorded` fits it before validating (FM2)" and "a master's frame adoption announces the photos it
  changed (`FrameCommit.changed` → `PhotoChanged`, FM5)"; a row "a condition's unit ↔ `convert_measure` ↔ MC-A1's
  `factor` and `unit_names` (CU3)"; §The phone — the composition routes row gains `made_on`.
- `05_working.md` §Where the logs are: `composition.refused photo=<id> reason=<reason> frame=<w>x<h> made_on=<w>x<h>|-`
  (`psm::composition`, CR25 FM4) — **a framing was refused: find this line; `made_on` ≠ `frame` means the save was made
  on another frame and could not be fitted**; `composition.refit`'s `from=` also names the frame a save was made on.
- `02_architecture.md`: the set editor's unit picker and default unit (CU1–CU2).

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
- `cargo test -p psm-testkit --test suite -- cr25_frame_change:: cr25_rule_units:: cr20_split_reframe:: lv10_phone_composition::`
- `cd apps/desktop && npx vitest run src/features/compose src/features/workspace src/features/settings src/phone`

Only B1–B4 block. Also check, by reading: every photo framing save path named in "What planning found" carries
`made_on` (FM7); a save without it behaves as before (C1(c), C2(b)); the conversion lives only in core (no unit factor in
TypeScript); the 1 px tolerance is unchanged.

Notes go to `docs/implementation/backlog_corrections/CR25_split_frame_and_rule_units.md`.

## Manual try-out (the narrative is built from this; D33)
On the work Mac and the phone.
1. **Split right after the full photo.** Shoot a shot of a split template. As soon as the full photo has arrived (the
   picture sharpens), open it on the Mac and drag or zoom the split, then press S twice: it saves every time, no
   "invalid split framing". Do the same on the phone's Reframe.
2. **A set condition in cm.** In Settings → Shooting templates → Sideboards, add a set condition on Width Dimension: it
   starts in cm (your sideboards' widths are in cm). Type 180, choose "greater than": the set's title reads "Width
   Dimension is greater than 180 cm".
3. **Switch a unit.** On a condition in mm with 1800, pick cm: the number becomes 180 and the title says cm.
4. **The Sideboards set applies.** With only the width condition (greater than 180 cm, or 1800 mm), start a session for a
   190 cm sideboard: "Set in use" names the set. Add "Height less than 70 cm": a 76 cm sideboard gets the Original.

## Review log

### 2026-12-06 — implement r1 (Claude Opus 5.5; tracker actor `codex` as the prompt asks)
**Built.** U1 (FM1–FM5): `CompositionService::{set_made_on, set_at_revision_made_on, apply_made_on}` (the old three
delegate with `None`); `set_unrecorded` fits a framing whose `made_on` differs from the stored frame (`fitted`, FR1,
`composition.refit … from=<made_on>`), then validates, and logs `composition.refused photo reason frame made_on` before
a refusal; `set_at_revision`'s "same values" compares the fitted values. `instant::composition_set(…, made_on)`,
`composition_apply` items `(id, values, made_on)`; Tauri `composition_set(…, made_on)`, `CompositionApplyItemDto.made_on`;
the phone's `CompositionBody.made_on` (absent = today). `adopt_frame_tx` returns `FrameCommit {needs_review, changed}`
(a photo whose stored frame size or rect the observation changed, not `needs_review`); `commit_prepared` and
`master_ready` emit `PhotoChanged` for `needs_review ∪ changed`. U2 (FM6–FM7): `useComposeGesture`'s `onSave(photoId,
values, frame)` (the frame of the state the event was applied to); `useCompositionSaves` → `lane.frame(…, madeOn)`; the
lane's `composition` action and `composition_apply` items carry `made_on`; `ComposeMode` hands the machine a `Saved` when
the active photo's revision **or** frame changes; the machine's `Saved`, idle, with a frame ≠ its own, re-adopts the
photo (frame, values, entry, view); the grid's Split / Normal and Apply framing send each photo's view frame; the
phone's `ReframeResult.save.frame` → `made_on` in the body (`predict.ts` ignores it). U3 (CU1–CU5):
`property_rules::convert_measure` (exact rational, 4 places half away from zero, `None` without a factor),
`TemplateRulesService::{rule_condition_unit_set, default_units}`, `services::property_rules::default_unit`,
`StoreTx::measured_units`; command `template_rule_condition_unit_set`, `RuleFieldDto.default_unit`; the editor's
"Unit of condition <k>" picker and the default unit of a new condition.

**Assumptions** (full list in the handoff): a `Save` effect carries the frame of the machine state before the event (a
`SwitchPhoto`'s commit save is made on the old photo's frame); after a frame change the editor's entry (Esc) becomes the
stored framing on the new frame; `FrameCommit.changed` is computed for every branch of `adopt_frame_tx` by comparing the
row before and after (only the two master sites read it); `default_unit` (1) looks at the type's presets of every group
for the field's default; `measured_units` matches `items.item_type` exactly; a `from_unit` check applies only to
measured kinds and only when the field lists units (as `condition_of`); the picker sends only the values that parse;
C7(a) opens the right-click menu of tile 2 (the same `PhotoMenu` as ⋯) while photo 1 is on the stage; C12 sets R's
conditions before the start.

**Deviations.** None from the plan's names. `RuleField` is now `RuleFieldDto_Serialize` (specta split `RuleFieldDto`
into Serialize/Deserialize variants once it had an `Option` field; the plan's predicted `default_unit: null` fixture
edits follow from it). `applyComposition` maps each item to `{photo_id, values, made_on ?? null}` for the binding.
`cr9_rules_editor.test.tsx` :186 needed no change (the picker shows "cm").

**Stamp.** Closing gate once, on `15976b6c`: build ✓ · `cargo test --workspace` 3,341 ✓ (0 failed) · clippy ✓ · fmt ✓ ·
sidecar stub 5/5 ✓ · typecheck ✓ · `npm test` 231 files / 1,664 ✓.

### 2026-12-06 — review r1 (Opus 5.5): APPROVED_WITH_NOTES
**Perimeter.** `git show --stat` of U1 `b9707849` (16 paths), U2 `5d46ced0` (16), U3 `15976b6c` (20) equals the
handoff's Files changed; closing `e0ce3136` = plan + handoff. Tree clean at `90eea7f0`.
**Checks (Review mode, once each).** `cargo test -p psm-testkit --test suite -- cr25_frame_change:: cr25_rule_units::
cr20_split_reframe:: lv10_phone_composition::` → 47/47 ✓. `npx vitest run src/features/compose src/features/workspace
src/features/settings src/phone` → 1,028/1,029: the one red is `p33_split_grid.test.tsx` C4(d) (known flake, backlog
since P35); the file alone 7/7, `src/features/workspace` 138/138 twice; no CR25 file is read by it → not B4. The
implementer's full closing stamp on `15976b6c` stands (no production file changed since).
**Verified correct.**
- FM2: `fit_made_on` (made_on given and ≠ stored, `w`/`h`) runs before `validate` in `set_unrecorded`, the one place
  `set_made_on`, `apply_made_on` and `set_at_revision_made_on` reach; only the rect changes (`fitted`); the old
  `set`/`set_at_revision`/`apply` delegate with `None` (FM1 "absent = today"). The "same values" compare uses the
  fitted values. C1(a)–(d), C2(a)–(b), C3(a) assert stored kind/shape/rect (`refit_rect(…, M)`), revision, origin,
  history step and the exact refusal code/reason.
- FM4: `composition.refused photo reason frame made_on|-` on target `psm::composition`, once per validate `Err`, before
  the command's `action.done`; C4(b)/(c) match the full lines and their order.
- FM5: `adopt_frame_tx` (now `adopt_frame_one` per photo) compares frame and rect before/after for every photo and
  excludes `needs_review`; `commit_prepared` and `master_ready` emit `needs_review ∪ changed` (the old `needs_review`
  emission in `master_ready` moved ahead of `fail_runs`, same set). The preview caller keeps only `needs_review` (it
  announces already). C5(a)/(b) count exactly one new `PhotoChanged` for Z and read the frame from `session_view`;
  C5(c) the negative.
- FM6: `ComposeMode` keys `seenOf` on revision **and** frame; the machine's `Saved`, idle, frame ≠ `state.frame` →
  `adopt` (frame, values, entry, view). C6(a) fails without either half (the save would say P and not validate on M).
- FM7, by reading every save site (`grep setComposition|applyComposition|saveComposition|.frame(|applyFrames`): editor
  saves go through the `Save` effect with the pre-event state's frame (also the Blur flush); grid/menu Split/Normal
  (single → `state.frame(…, made_on)`, multi → `applyFrames` items), Apply framing (`refitClipboard`'s frame), the lane
  → `setComposition(…, made_on)` / `applyComposition` items; QF8 stand-in saves still go to the exposure route
  (`frameQuick`, no `made_on`, QF4); the phone's Reframe save → `made_on` = editor frame; resets and `compose_quick*`
  carry none. C6(b), C7(a)/(b), C8(a) assert the exact `made_on`.
- CU1–CU3: picker = `ChoiceSelect` "Unit of condition k", field units in order labelled by `short`, only for measured
  kinds with units (else the text); it sends parsing values + chosen unit + previous unit as `from_unit`
  (C13(a)/(b)). `rule_condition_unit_set` = `rule_conditions_set`'s write (condition_of, auto name, save, views) for one
  index; `from_unit` check for measured kinds; `convert_measure` = v·f(from)/f(to) as exact i-rational, ×10⁴ with half
  away from zero, `canonical_decimal`; `None` (kept as typed) without a factor. C9(a)–(e), C10(a) assert stored
  values/units and texts exactly. `default_unit`: preset default (all groups) → most-used valid not-cleared stored unit
  among the field's units, tie to the earlier unit → first unit; C11(a)–(c) each discriminate one step; C13(c)/(d) the
  editor's start unit. C12(a)–(d) the owner's case through `session_actions::start` / `fields` with the shop's shapes.
- Rules: no file under `src/phone/__tests__/` changed except the new file and `lv10_c14a`; prediction JSONs unchanged;
  no unit factor in TypeScript; `validate`'s 1 px rule (`mechanisms/composition.rs`, `geometry.ts`) untouched. Guide
  rows (`02`, `04`, `05`) present and accurate.
- H1–H8: core holds the fit and the conversion, Tauri commands only map DTOs (H8); no platform code in core (`unit_names`
  is read from the definition, H7); no external write (H1); no pixel or RAW change (H2, H3).
**Assumptions.** None contradicts 10G §16 or §5 FM/CU (1: save frame = pre-event state; 2: entry re-adopted on frame
change; 3: `changed` in every branch, read at the two master sites; 4–7: CU2/CU3 readings; 8–10: fixture choices; 11:
quick saves carry none, FM1).
**Notes** (`backlog_corrections/CR25_split_frame_and_rule_units.md`): N1 `p33` C4(d) flake recurrence; N2 the phone's
save fits twice (harmless while `refit_rect` returns a valid rect); N3 tracker actor `codex` for a Claude session.
