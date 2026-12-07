---
phase: CR20_split_reframe_and_set_photos
title: A photo framed by a split template (or on the quick picture) can always be reframed — every framing is fitted to the photo's real frame when that frame changes or a framing made on another frame is carried to it, and photos already stored unfitted are repaired at start — and a shooting-template set can give a type shot its own example photo, name and description ("Replace photo", "Use the Original's photo", Changed), shown wherever that shot's example shows for a session using the set
difficulty: high
projection: no
depends_on: [CR19_shutter_always_fires_and_number_conditions]
blocked_on: none
---
# CR20 — Split reframe, and a set's own photos (changelog D31; book 10G §15)

**Tracker:** APPROVED (2026-12-06, opus) — review r1 APPROVED_WITH_NOTES: perimeter `2b7439ef^..dab30954` = the 30 declared paths; reviewer ran `cr20_split_reframe:: cr20_set_photos::` 24/24 and vitest `src/features/settings` 39 files / 218 on clean `2a673a64`; all 28 rows have a boundary test that fails on the wrong outcome; implementer's closing stamp stands; H1–H8 hold; 6 notes to `backlog_corrections/CR20_split_reframe_and_set_photos.md`.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
(U1) **framings always fit the photo's frame** (10G §15 last paragraph; §5 **FR1–FR4**): when a photo's frame is replaced
(Capture One's master after its preview, any later adoption) or a framing made on another frame is written to it (QF5's
carry, QF4 (d)'s save after the arrival), the rect is fitted to the photo's stored frame with `refit_rect`, never left
failing `validate`; at every start, compositions already stored failing `validate` on their own frame are fitted once
(rect only). So a split template photo can be zoomed and moved on the Mac and the phone like any other.
(U2) **a set's own photo for a type shot** (10G §15 (1), (2); §5 **OP1–OP5**, ET1/ET2/RE4 v12): on a type card in an open
set, **Replace photo**, the name and the description are the set's own; the card is marked Changed; **Use the Original's
photo** brings the Original's back and removes the set's copy; every reader of the effective template (the phone's shot
list, guide and example route, the Mac's template view and Template window, the comparison) shows the set's photo; the add
tile reads "Add shot to <set>".
**Not here:** a new framing UI; reframing rules other than the fit (the editors' gestures are unchanged); a set's own
photo for an added shot (already its own since CR8); anything of the instant standard (CR21–CR22).

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 2 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR20·C<n>(<row>)`. Tests are named after their row (`cr20_c1a_<slug>`, Rust and TypeScript).
- **Open details:** read book `10G` §15 and changelog D31 first, then `master_plan_corrections.md` §5 **FR**, **OP**, the
  v12 amendments of **QF4 (d)**, **QF5**, **ET1**, **ET2**, **RE1**, **RE4**, §4.21, §6 (v12), §8 (v12); then the smallest
  option. Record each under **Assumptions**.
- §3's Perimeter rule applies.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR20_split_reframe_and_set_photos.md`.
- **Implementer: Claude** (the orchestrator launches with `PSM_IMPLEMENTER=claude`). The plan sets no `implementer:` key.
- **Never in the suite:** the camera, Capture One, the phone, Shopify, the network.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Framings fit the photo's frame (FR1–FR4) | 5 | 12 | yes (Rust core, infra, integrations; suite) |
| U2 | A set's own photo, name and description for a type shot (OP1–OP5) | 5 | 16 | yes (Rust core, infra, desktop commands; Settings editor; suite; vitest) |
| **Total** | | **10** | **28** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §3 (v12 delta), **§4.21, §5 FR, OP** and the v12 amendments, §6 (v12), §8 (v12); for
  context §5 **QF** (CR16), **ET**, **RE** (CR8–CR10), **FP** (CR7).
- Book `10G` §3 "Frame position", §11 rule 2, §12 rules 2–3, §15; `10D` (MC-27 geometry); changelog D28, D31.
- Guide: `02_architecture.md` §Composition, §Shooting templates; `04_change_impact.md` §Composition, §Shooting templates.

## What planning found (verified in code)
- **The rule that refuses.** `validate` (`crates/core/src/mechanisms/composition.rs:122–160`) refuses a split whose rect is
  not 2:1 in pixels of the stored frame within 1 px (`split_ratio`), and a normal locked shape off by more than 1 px
  (`off_shape`); `CompositionService::set_unrecorded` (`services/composition.rs:110–125`) validates every save on the
  **stored** frame (`current.frame()`), and the phone's `ReframeEditor` stops every move or zoom that `validate` would
  refuse (`apps/desktop/src/phone/reframe.ts:4–17`, the Mac's `features/compose/geometry.ts:101–116` is the same rule).
  So a stored framing that fails `validate` on its own frame can be neither zoomed nor moved on either app; choosing
  Normal and Split again recomputes `default_rect` on the stored frame and clears it — the owner's report.
- **How a framing ends up failing on its own frame (three paths, each in code):**
  1. **The master replaces the frame without a fit.** `adopt_frame_tx` (`crates/infra/src/sqlite/store.rs:683–780`): the
     first frame fits the rect (`first_rect`, `:704–726`); a camera frame replaced by Capture One's (`provisional`) is
     fitted with `refit_rect` (`:734–753`); but **a compatible master replacing a preview** only writes the new size
     (`:765–768`: "its size becomes the frame"), the rect's fractions unchanged. Fractions made on Capture One's preview
     (e.g. 2560×1707, aspect 1.49971; P29's fixture `p29_master_and_output_render.rs:1083`) are off on the master (e.g.
     9504×6336, 1.5): a split's `default_rect` on the preview is `w = 1, h = 0.749854`; on the master `2h·6336 = 9502.2`
     against `w·9504 = 9504` → 1.85 px → `split_ratio`. A square on the same pair is 1.6 px off → `off_shape`. The master is
     made when Compose opens or an export runs (`services/export.rs:1095–1125`, `:1170–1190`), so the framing breaks just
     when the person opens it to reframe.
  2. **The carry writes quick-frame values onto another frame.** `quick_framing::carry` (`services/quick_framing.rs:54–91`)
     saves the held values (validated on the quick frame) with `save_composition` and no fit. The quick frame is adopted
     just before at arrival (`services/arrival.rs:395–415`), but at a **late match** (`camera_ledger.rs:610–640`,
     `quick_pictures.rs:197–214`) the photo may already have the embedded JPEG's frame (Camera source, e.g. 1616×1080) or
     Capture One's preview — `adopt_frame_tx` then skips the quick frame (`:728–731`, Camera → Camera `continue`) and the
     carried values (e.g. a split on 1024×683: `h = 0.749634`) are 3.2 px off on 1616×1080.
  3. **QF4 (d) validates twice on two frames.** `QuickFraming::write` validates on the quick frame (`:148–153`), then a save
     after the arrival goes through `set_at_revision`, which validates on the photo's frame (`:200–210`) — refused with
     `composition_invalid` whenever the two frames differ in aspect.
- **Not a cause by itself:** `zoomed(rect, zoom, at)` (`mechanisms/template.rs:29–40`) scales both sides by one factor and
  stays inside `rect`, so on the frame it was made for it keeps a valid ratio; the pending-zoom completion (`store.rs:
  719–722`) and `arrival_framing` (`services/template_placement.rs:275–302`, `first_rect` on the quick frame) are valid on
  their frame and break only through path 1 or 2. The fix therefore lives where the frame changes or values cross frames.
- **`refit_rect`** (`composition.rs:165–197`) already returns the rect unchanged when it validates, else re-applies the
  locked ratio on the new frame about the centre and shrinks until valid (default rect as the last resort). FR uses it
  as is.
- **Startup hook.** `App` build runs `backfill_compositions` and `mark_previews_stale_once` at every open
  (`crates/integrations/src/lib.rs:643–651`); FR4's repair runs beside them.
- **A type shot in a set** (`apps/desktop/src/features/settings/TemplatesSection.tsx:114–158`, `ruleCard` `:360–372`):
  `typeInRule` keeps split/shape/zoom/crop, shows the type's name as fixed text, no description button, the picture
  without Replace (`TemplateCardBody` `:178–186`), and `ruleCard` passes `onLabel={() => {}}`, `onReplace={() => {}}`.
  The add tile reads "Add shot" (`:416–420`).
- **Storage.** `template_rule_changes` holds `left_out` and the framing fields only (`crates/infra/src/sqlite/ensure.rs:
  138–148`; read `store.rs:328–352`, written whole per rule `:1380–1395`); `ShotChange` (`crates/core/src/domain/
  template.rs:87–94`). Added shots keep their own example, name, description (`template_rule_shots`, `AddedShot`).
- **One place makes every reader follow.** `entry_container` (`mechanisms/template.rs:227–249`) builds each effective
  container; `effective` (`:261–296`) uses it, and so do the rules view (`services/template_rules.rs:328–340`) and the
  comparison (`services/template_comparisons.rs:121–125`). Every session reader goes through `template_of` → `effective`:
  the phone's view (`services/phone_view.rs:544–548`, `example`, `example_version`), its example route
  (`phone_view::example_file`, `:643–668`, served by `phone/routes.rs:1101–1115`), the Mac's `template_session_view`
  (containers with `example_path`, read by `features/workspace/ContainerGrid.tsx` and `TemplateInfoDialog.tsx`), and the
  phone's `TemplateLayer`, `Dock`, `Preview` (through `exampleUrl` with `example_version`). So OP2 changes
  `entry_container` and nothing per reader.
- **Example files.** `copy_example` writes a new file name per copy in the template's folder (`services/templates.rs:
  73–90`), so a new file gives a new `example_version` (SY4) and the phone reloads it. Added shots remove their file on
  remove/replace/set delete (`template_rules.rs:443–465`, `:589–630`); a type shot's set file needs the same.
- **Fixtures by type.** Rust: `TestApp` with a template (`t2_template_placement.rs` builds one and adopts frames with
  `store.adopt_frame(raw, Fingerprint{frame, source, geometry})`, `:108`); the quick picture and held framing as
  `cr16_framing_on_the_quick_picture.rs` does (`quick.keep`, `QuickFraming`); the phone through `TestPhone`
  (`lv10_phone_composition.rs:265`); rules through `TemplateRulesService` as `cr10_set_orders.rs` does; log lines with
  `Log::capture()`. Vitest: `features/settings/__tests__/cr10_set_bar.test.tsx`'s mocks of `@/services/templates`,
  `@/services/templateRules` and the file picker (`pickExampleFiles`), its `FIELDS` and rule fixtures.

## Shared for all units
- **Suites:** `crates/testkit/tests/suite/cr20_split_reframe.rs` (U1) and `cr20_set_photos.rs` (U2), each with its `mod`
  line in `main.rs`; vitest `apps/desktop/src/features/settings/__tests__/cr20_set_photos.test.tsx` (U2).
- **Core mechanisms (unit tests allowed):** none new (`refit_rect` is unchanged; `entry_container` is proven through its
  readers).
- **Frames used by U1's rows** (one set, named in each row): quick `Q` = 1024×683 (Camera), embedded `E` = 1616×1080
  (Camera), Capture One preview `P` = 2560×1707 (Preview), master `M` = 9504×6336 (Master). Template shot `T`: split,
  zoom 20, frame position (30, 70).

## Unit 1 — Framings fit the photo's frame (FR1–FR4)

**Unit id:** `CR20·U1` · **Rows:** CR20·C1–C5 · **Changes app files:** yes

### Goal
Every write that changes a photo's composition frame, or puts values made on another frame onto a photo, fits the rect
to the photo's stored frame (`refit_rect`); a repair at start fits compositions stored failing `validate`.

### Read first
- `crates/core/src/mechanisms/composition.rs` (`validate`, `refit_rect`), `crates/infra/src/sqlite/store.rs`
  (`adopt_frame_tx`, `save_composition_in`, `complete_preview`), `crates/core/src/services/{quick_framing.rs,
  composition.rs, arrival.rs (QP4/QF5 block), camera_ledger.rs (late match), quick_pictures.rs (adopt_quick_frame,
  adopt_for_exposure)}`, `crates/integrations/src/lib.rs:630–660`, `crates/core/src/ports/store.rs` (`Store`, `StoreTx`).
- Tests `p58_fast_compose_on_camera_preview.rs`, `p29_master_and_output_render.rs` (frames), `cr16_framing_on_the_quick_
  picture.rs`, `lv10_phone_composition.rs`.

### Files
- **New:** `crates/testkit/tests/suite/cr20_split_reframe.rs` (+ `mod`).
- **Edited:** `crates/infra/src/sqlite/store.rs` (FR2 in `adopt_frame_tx`; FR4 `repair_compositions`),
  `crates/core/src/ports/store.rs` (`Store::repair_compositions`, `StoreTx::composition_frame` if the carry needs it),
  `crates/core/src/services/quick_framing.rs` (FR3: the carry and QF4 (d) fit), `crates/integrations/src/lib.rs` (FR4 at
  open), the testkit's in-memory or fake store if it implements `Store` (construction).
- **Earlier tests expected to change in behaviour:** none (a test that asserted a compatible master's frame size still
  holds; its rect changes only when it failed `validate`). Any earlier test whose asserted rect changes is a declared
  deviation with the arithmetic.

Guide: `02_architecture.md` §Composition (FR: a framing always fits its frame; where the fit happens; the start repair);
`04_change_impact.md` §Composition (composition frames ↔ `refit_rect` at every frame change and every carried framing;
`validate` on the Mac/phone ↔ the stored frame); `05_working.md` (log lines `composition.refit`, `composition.repaired`).

### Ordered tasks
1. **Reproduce first.** Write C1(a), C2(a), C3 and C5(a) against today's code; record in the Review log which fail and
   with which reason (`split_ratio`, `off_shape`, `composition_invalid`): that is the measured cause the narrative
   states. Then fix.
2. **FR2** in `adopt_frame_tx`: every branch that writes `frame_w`/`frame_h` writes a rect that validates on the new
   frame (`refit_rect` on the values as they would stand there); the compatible-master branch included.
3. **FR3** in `carry` (fit the held values to the photo's stored frame before `save_composition`; when the photo has no
   frame yet, carry as today and FR2 fits at its first frame) and in QF4 (d) (fit the values to the photo's frame before
   `set_at_revision`/`reset_at_revision`; a reset uses the photo's own frame as today).
4. **FR4** `repair_compositions` at open; log line.
5. Tests; guide.

### Criteria (5 criteria, 12 rows)
Fixture for C1–C4: a templated session (active) whose next shot is `T`; a photo arrives in `T` (the arrival path, as
`cr16_framing_on_the_quick_picture.rs` arrives one); frames are adopted through `Store::adopt_frame` with the sources named.
"Valid" = `validate(values, stored frame)` is `Ok`.

| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR20·C1(a) | the photo's stored composition (`store.composition`) | photo in `T`; adopt `Q`, then `P`, then `M` | after each adoption: valid on that frame, `kind` split, frame = the adopted one; after `M`: `w·9504 − 2·h·6336` within ±1 px and the rect's centre within 1e-6 of its centre on `P` | FR2, 10G §15 ("fitted to it, never refused") |
| CR20·C1(b) | the same | an untemplated photo with a square normal framing set by hand on `P` (`CompositionService::set`), then adopt `M` | valid on `M`; `kind` normal, shape `1:1`, origin `user`, revision unchanged by the adoption | FR2 |
| CR20·C1(c) | the same | a free-shape framing (`Shape::Free`, rect 0.1, 0.2, 0.5, 0.4) on `P`, then `M` | the rect is exactly (0.1, 0.2, 0.5, 0.4) (a valid rect is never moved) | FR2 (fit only what fails) |
| CR20·C2(a) | the stored composition after a late match | photo filed first with frame `E` (embedded JPEG job, Camera); then the exposure is matched late with a quick picture on `Q` whose held framing (revision 1) = `T`'s start on `Q` | valid on `E`; `kind` split; origin `user`; one line `quick.framing_carried exposure=<id> photo=<id>` | FR3, QF5 v12 |
| CR20·C2(b) | the same | arrival in order (quick frame `Q` adopted first), held framing revision 1 with values `v` (valid on `Q`) | the stored values equal `v` exactly (same frame: nothing fitted) | FR3 (no change on the same frame) |
| CR20·C3(a) | `QuickFraming::save` (the phone's exposure route and the Mac's `exposure_composition_set` call it) | the C1(a) photo after `M`; its exposure's held row records the photo (QF5); save at the held revision values `v` that validate on `Q` but not on `M` | `Ok(revision)` = the photo's new composition revision; the photo's values valid on `M`, `kind` split, centre within 1e-6 of `v`'s | FR3, QF4 (d) v12 |
| CR20·C3(b) | the phone route `POST /exposures/<id>/composition` (`TestPhone`) | as C3(a) through the phone | status 200 with `{revision, rev, session}`; never `400 composition_invalid` | FR3, QF4 (d) v12 |
| CR20·C4(a) | `CompositionService::set_at_revision` (the Mac's `composition_set`) | the C1(a) photo after `M`; its stored values with the rect zoomed 10 % about its centre (`zoomed(rect, 10, CENTRE)`) at its revision | `Ok`; revision + 1; stored = those values | FR1, 10G §15 ("can always be reframed like any other photo") |
| CR20·C4(b) | the phone route `POST /photos/<id>/composition` | the same values moved right by 0.01 (still inside) at its revision | status 200, `{revision: r + 1, rev, session}` | FR1 |
| CR20·C5(a) | the store after the App opens (`TestApp` reopened on the same data) | a composition written failing `validate` (SQL `UPDATE`: split, rect 0, 0.125073, 1, 0.749854 on frame 9504×6336, origin user, revision 3, state ok) | valid on 9504×6336; `kind`, `shape`, `origin`, `revision` (3) unchanged; the session's `change_seq` unchanged | FR4 |
| CR20·C5(b) | the same | a second, valid composition in the same database | its row byte-identical before and after | FR4 (only what fails) |
| CR20·C5(c) | the log at open | C5(a)'s data | exactly one line `composition.repaired count=1` (none when nothing fails) | FR4 |

### Delegated choices
- Whether FR2 calls `refit_rect` in each branch or once after the branch decides the frame, as long as every frame write
  is covered and a valid rect stays bit-identical (C1(c)).
- How `carry` learns the photo's stored frame (the composition it already reads in the same transaction).
- The per-photo log line `composition.refit photo=<id> reason=<split_ratio|off_shape|…> from=<w>x<h> to=<w>x<h>` (§4.21)
  at FR2/FR3 fits: written only when a rect changed.

### Notes
- FR4 writes the rect only (no revision, origin, history step or session change): a repaired framing is the same framing
  fitted to its frame, so a published session does not become "changed" and nothing renders again because of it.
- Older builds: the repaired rect is plain fractions, readable by every build. An older build can still store an unfitted
  framing (its own master path); this build repairs it at its next start.

### Unit test commands
- `cargo test -p psm-testkit --test suite -- cr20_split_reframe:: cr16_framing_on_the_quick_picture:: p58_fast_compose_on_camera_preview::`
- `cargo test -p psm-core --lib mechanisms::composition::`

## Unit 2 — A set's own photo, name and description for a type shot (OP1–OP5)

**Unit id:** `CR20·U2` · **Rows:** CR20·C6–C10 · **Changes app files:** yes

### Goal
A set stores, per type shot, its own example file, name and description (three additive columns); the effective template
takes them; three commands write them; the Settings editor offers Replace photo, the name and description, Use the
Original's photo and the Changed mark on a type card in a set; the add tile names the set.

### Read first
- `crates/core/src/{domain/template.rs (ShotChange, RuleShotView), mechanisms/template.rs (entry_container, effective),
  services/template_rules.rs (rule_shot_set, change_of, rule_delete, rule_shot_example_set, remove_file, view),
  services/templates.rs (copy_example, container removal), services/phone_view.rs (example, example_file)}`;
  `crates/infra/src/sqlite/{ensure.rs (ensure_template_rule_tables), store.rs (rule_changes_read, the rule write
  ~:1380–1395, container removal ~:400–410)}`.
- `apps/desktop/src-tauri/src/commands/templates.rs` (`template_rule_shot_set`, `template_rule_shot_example_set`, the rule
  DTOs), `apps/desktop/src/services/templateRules.ts`, `features/settings/TemplatesSection.tsx` (`TemplateCard`,
  `TemplateCardBody`, `DescriptionButton`, `ruleCard`, the add tile), `features/settings/SetBar.tsx`.
- Tests `cr8_template_rules.rs`, `cr10_set_orders.rs`, `lv2_current_shot.rs` (phone view), vitest `cr10_set_bar.test.tsx`.

### Files
- **New:** `crates/testkit/tests/suite/cr20_set_photos.rs` (+ `mod`); `apps/desktop/src/features/settings/__tests__/
  cr20_set_photos.test.tsx`.
- **Edited:** `ensure.rs` (three columns), `store.rs` (read and write them; container removal returns or removes the
  files' names as rule-shot removal does), `domain/template.rs` (`ShotChange` + 3 fields, `RuleShotView` + `own_example`,
  `own_name`, `own_description`), `mechanisms/template.rs` (`entry_container`), `services/template_rules.rs` (OP3 writes,
  OP4 cleanup, `rule_shot_set` keeps them, `view`), `services/templates.rs` (container removal removes the sets' files of
  that shot), `commands/templates.rs` (three commands + DTO fields), `src-tauri/src/lib.rs` (register), `bindings.ts`
  (generated), `services/templateRules.ts`, `TemplatesSection.tsx`.
- **Earlier tests expected to change in behaviour:** none. **Construction:** `ShotChange { … }` literals gain the three
  fields (`None`; count them with `grep -c "ShotChange {"` over `crates/` and list them under Deviations);
  `p01_storage_identity.rs`'s column list of `template_rule_changes` gains `example_file`, `name`, `description`; the TS
  `RuleShot` fixtures of `cr9_rules_editor`, `cr10_set_bar`, `cr11_picker`, `cr17_*` that build `RuleShotView` gain
  `own_example: false, own_name: null, own_description: null` where the type requires them.

Guide: `02_architecture.md` §Shooting templates (a set's own example, name, description on a type shot; `entry_container`
as the one place; files); `04_change_impact.md` §Shooting templates (a set's type-shot example ↔ every effective-template
reader ↔ the example route's version ↔ file cleanup on reset, set delete and container removal).

### Ordered tasks
1. **OP1** the columns (`ensure_template_rule_tables`, `has_column` + `ALTER`), read and write; `ShotChange`'s fields.
2. **OP2** `entry_container`: a type container takes the change's `example_file` (and the presented `example_path`),
   `name`, `description` when set.
3. **OP3** the service writes and commands; `rule_shot_set` keeps the three stored values (it rewrites the row from the
   presets today, `:568–586`); the "only differences" rule counts them (a row with any of them stays).
4. **OP4** cleanup: reset, a second replace, set delete, type-container removal, template delete (the folder goes as
   today).
5. **OP5** the editor; bindings (`npm run build`, then `cargo test -p psm-desktop export_bindings`). Tests; guide.

### Criteria (5 criteria, 16 rows)
Fixture for C6–C9: an Armchairs template with type shots Front (id `f`, example `front.jpg`), Back (`b`), a set "Sets"
(rule `s`, one condition that a session's item matches) and a second session whose item matches no set; image files under
the test's templates folder; the phone through `TestPhone` on the matching session (active).

| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR20·C6(a) | `TemplateRulesService::rule_type_example_set` → the phone's view and example route | set `s` gives Back a photo `own.jpg` | the matching session's `PhoneShot` of `b`: `example: true`, `example_version` ≠ the Original's; `GET /containers/b/example` serves the bytes of `own.jpg`'s copy; the non-matching session's Back still serves the Original's file | OP2, OP3, 10G §15 (1) ("wherever the shot's example photo shows … the set's photo shows") |
| CR20·C6(b) | the Mac's template view (the function `template_session_view` calls) | as C6(a) | the matching session's container `b`: `example_path` = the set's copy (in the template's folder); the other session's: the Original's | OP2 |
| CR20·C6(c) | `rule_type_label_set` → both views | set `s` names Back "Back, low" with description "Kneel" | the matching session's phone shot and Mac container `b` read name "Back, low", description "Kneel"; the Original's in the other session unchanged | OP2, OP3 |
| CR20·C6(d) | `rule_type_label_set` | name "  " (blank), description "" | both fall back to the Original's (stored `NULL`) | OP3 |
| CR20·C7(a) | the rules view (`rules(template)`) | only the example set (no framing change) | Back's `mark` = `changed`; `own_example: true`; `own_name: null` | OP3, RE4 v12 |
| CR20·C7(b) | `rule_shot_set` after OP3 | C6(a) + C6(c), then `rule_shot_set(s, b, {left_out: false, zoom: 30, …})` | the effective Back keeps `own.jpg`'s copy, "Back, low", "Kneel", and zoom 30 | OP3 (a preset write keeps the set's photo) |
| CR20·C7(c) | `rule_shot_set` leave out, then bring back | C6(a), leave out Back, bring back | after bring back Back still shows the set's photo | OP3, ET1 ("bringing it back restores them") |
| CR20·C8(a) | `rule_type_example_reset` ("Use the Original's photo") | C6(a), then reset | effective Back = the Original's example; the set's copied file no longer exists on disk; with no other stored field Back's `mark` = `template` and its change row is gone | OP4, 10G §15 (1) ("Use the Original's photo brings the Original's back") |
| CR20·C8(b) | a second replace | C6(a), then `rule_type_example_set(s, b, other.jpg)` | the first copy no longer exists; the effective Back serves `other.jpg`'s copy | OP4 |
| CR20·C8(c) | `rule_delete(s)` | C6(a) | the set's copy no longer exists; the Original's `front.jpg` and Back's file still exist | OP4 |
| CR20·C8(d) | removing the type container Back from the Original (`TemplatesService` container removal) | C6(a) | the set's copy of Back no longer exists | OP4, ET4 |
| CR20·C9(a) | an older database (`ensure` on open) | a database whose `template_rule_changes` lacks the three columns (built as `c8a` builds older databases: `ALTER TABLE … DROP COLUMN`), with a left-out row | opens; the columns exist; the left-out row reads with `example_file`, `name`, `description` all `None` | OP1, §3 Data |
| CR20·C10(a) | `TemplatesSection` with set "Sets" open (vitest; the picker mocked to `['/tmp/own.jpg']`) | click "Replace photo, Back" on Back's card | `templateRuleTypeExampleSet(s, b, '/tmp/own.jpg')` called once; the returned rules (Back `own_example: true`, `mark: 'changed'`) show the card's mark "Changed" and the button "Use the Original's photo" | OP5, RE4 v12 |
| CR20·C10(b) | the same | Back with `own_example: true`; click "Use the Original's photo" | `templateRuleTypeExampleReset(s, b)` called once; on a card with `own_example: false` the button is absent | OP5 |
| CR20·C10(c) | the same | Back's name field in the set: placeholder = the Original's name "Back", value "" ; type "Back, low", blur | `templateRuleTypeLabelSet(s, b, 'Back, low', '')` called once; Escape instead restores "" and calls nothing | OP5 |
| CR20·C10(d) | the add tile | set "Sets" open; then the Original open | with the set: the main button reads "Add shot to Sets"; with the Original: "Add container" (unchanged) | OP5, 10G §15 (2) |

### Delegated choices
- The commands' argument names (`rule_id`, `container_id`, `path`, `name`, `description`) and whether the three writes are
  one service method with options, as long as §4.21's command names stand.
- The description control on a type card in a set reuses `DescriptionButton` (its placeholder = the Original's
  description).

### Notes
- **Older builds** (§8 v12): they read `template_rule_changes` by an explicit column list (`store.rs:330`), so they ignore
  the new columns and show the Original's photo, name and description for that set. Editing that set's shots in an older
  build rewrites the set's change rows without the new columns: the set's own photo, name and description are then gone
  there and in this build, and the copied file stays in the template's folder unused (removed when the template is
  deleted).
- The add tile's set name is the set's `display_name` (RE1 v7).
- A comparison with a set's type shot shows the set's photo (the comparison builds its shot with `entry_container`); no
  row (it follows OP2 by construction).

### Unit test commands
- `cargo test -p psm-testkit --test suite -- cr20_set_photos:: cr8_template_rules:: cr10_set_orders:: p01_storage_identity::`
- `cd apps/desktop && npm run build && cargo test -p psm-desktop export_bindings` (bindings), then
  `npx vitest run src/features/settings`

## Guide files (flow §7A)
- `02_architecture.md`: §Composition (FR: a framing always fits its stored frame; where it is fitted; the repair at start),
  §Shooting templates (a set's own example, name, description of a type shot; `entry_container`).
- `04_change_impact.md`: composition frames ↔ `refit_rect` at every frame change and carried framing (FR2, FR3) ↔ the
  Mac's and the phone's `validate`; a set's type-shot example ↔ every effective-template reader ↔ file cleanup.
- `05_working.md` §Where the logs are: `composition.refit photo= reason= from= to=`, `composition.repaired count=`.
- No book row is led by the code (`01_product.md` unchanged).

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
- `cargo test -p psm-testkit --test suite -- cr20_split_reframe:: cr20_set_photos::`
- `cd apps/desktop && npx vitest run src/features/settings`

Only B1–B4 block. Also check, by reading:
- **FR2:** every `UPDATE compositions SET … frame_w …` in `adopt_frame_tx` writes a rect that validates on the frame it
  writes; a rect that validates is never changed.
- **FR3:** `carry` and QF4 (d) never write values validated only on the quick frame onto a photo whose stored frame differs.
- **FR4:** the repair changes `x, y, w, h` only, of compositions with a known frame that fail `validate`.
- **OP2:** `entry_container` is the only place a set's example/name/description enters the effective template.
- **OP4:** no path that drops a set's own example leaves its copied file on disk (reset, replace, set delete, container
  removal).

Notes go to `docs/implementation/backlog_corrections/CR20_split_reframe_and_set_photos.md`.

## Manual try-out (the narrative is built from this; D31)
On the work Mac with the camera and the phone (a build made with `tools/release/release.sh --sdk <root>`).
1. **Shoot with a split template.** In a session whose template has a split shot (with a zoom), shoot that shot from
   the phone. On the Mac open the photo in Compose (R): zoom in and move the crop. It moves and saves; no warning about the
   split framing. Do the same on the phone (Reframe): pinch and drag; Done saves.
2. **Framing on the quick picture first.** Shoot the split shot again; before the photo arrives, reframe the quick picture
   on the phone (or the Mac's waiting container). When the photo arrives, open it in Compose and zoom again: it works.
3. **An older photo.** Open a split photo that showed the warning in the CR19 build: it now reframes without making it
   Normal and Split again.
4. **A set with its own photo.** Settings → Shooting templates → Armchairs → the set "Sets": on shot 2's card click
   "Replace photo" and choose another photo; type a new name. The card says "Changed". Add a shot with "Add shot to
   Sets". Open a session that uses the set: the phone's shot list and guide show the new photo and name for shot 2 and
   the added shot; the Mac's Template window too. A session of the Original still shows the Original's photo.
5. **Back to the Original's photo.** On that card click "Use the Original's photo": the Original's photo is back, and
   "Changed" goes when nothing else was changed.

## Review log

### 2026-12-06 — implement r1 (Claude Opus 5.5, `PSM_IMPLEMENTER=claude`; tracker actor `codex` as the prompt asks)
**Built.** U1 (FR1–FR4): `services::composition::fitted` (validate → `refit_rect`, logs `composition.refit` only when the
rect changed); `adopt_frame_tx` fits at the first frame (a carried rect), at Capture One's frame replacing a camera one
(as before, now logged) and **at a compatible master** (new); QF5's `carry` fits held values to the photo's stored frame;
QF4 (d) fits to the photo's frame before `set_at_revision`; `Store::repair_compositions` (state `ok`, known frame, failing
`validate` → rect only) runs at every App build after `backfill_compositions`, `composition.repaired count=<n>` when n ≥ 1.
U2 (OP1–OP5): three `template_rule_changes` columns (`ensure`), `ShotChange` and `RuleShotView` fields, `entry_container`
applies them, `rule_type_example_set` / `_reset` / `rule_type_label_set` + Tauri commands + bindings + TS services,
cleanup on reset / replace / `rule_delete` / container removal, the Settings type card in a set (Replace photo, name and
description over the Original's placeholders, "Use the Original's photo", Changed) and "Add shot to <set>".

**Task 1 — the measured cause (red baseline before any production edit, `cr20_split_reframe::`, 10 of 12 failing):**
C1(a) `split_ratio` on M (the compatible-master branch kept the fractions: rect 0.8 × 0.5997 from Q is valid on P, 0.6 px,
but 3.7 px off a split on 9504×6336); C1(b) `off_shape` on M (full-height square on P: 1.2 px); C2(a) `split_ratio` on E
(the carry wrote Q's values onto E); C3(a) `CompositionInvalid { split_ratio }`; C3(b) `400 composition_invalid:
split_ratio`; C4(a) `CompositionInvalid { split_ratio }` (a zoom of the stored master framing — the owner's report);
C4(b) `400 composition_invalid: split_ratio`; C5(a) `split_ratio` (no repair); C5(c) no line. C2(b) failed only on my test's
comparison (it compared with the in-memory values; the held row's JSON round trip differs by 1 ULP) and was corrected to
compare with the held row as the row says; C1(c) and C5(b) (valid rects untouched) passed before and after. No other path
was found. U2's tests were written after its production code (no red baseline recorded for U2).

**Assumptions.** (1) The `needs_review` branch of `adopt_frame_tx` keeps its rect (P28 C5e asserts the rect is kept for
the person to re-frame; FR2 lists the three `ok` branches and FR4 repairs `ok` only). (2) C2(a): no public path holds a
revision ≥ 1 framing before a late match (the exposure is created inside the same `exposure_observed` call that carries),
so the test performs the late match, writes the held row (revision 1, T's start on Q) through the store and calls
`quick_framing::carry` as the late match does. (3) `composition.refit … from=-` when the rect was made before the photo had
a frame. (4) `entry_container` leaves `example_path` `None` for a set's own example; every reader presents it from
`example_file` in the template's folder (C6(b) asserts `example_file` of the core view the command presents). (5) The
phone's shot carries no description, so C6(c) asserts the phone's name and the Mac's name and description. (6) A
left-out type card keeps the fixed name (no input); a type card's picture reads "Replace photo" / "Add photo" as the
Original's does. (7) Blank name and description after other fields: the row stays with `NULL`s (C6(d) sets a zoom first so
the stored `NULL`s are observable).

**Deviations.** `template_container_remove` (port) returns `Vec<String>` (every file it orphans) instead of
`Option<String>`; `TemplatesService::container_remove` removes each and tolerates a file already gone. Construction-only
edits (§3 Perimeter rule): `p01_storage_identity.rs` (three columns); TS `RuleShot` fixtures gain `own_example: false,
own_name: null, own_description: null` in `cr9_rule_shots`, `cr9_rules_editor`, `cr10_set_bar`, `cr10_set_orders`,
`cr11_compare`, `cr11_picker`, `cr19_number_conditions`; `ShotChange {` occurrences: 9 over `crates/` (the definition; `rule_changes_read` and
`change_of`, which gained the fields; the new `edit_type_shot` and five unit-test literals use `..ShotChange::default()`),
so no test literal needed an edit.
**One earlier test changed in behaviour:** `cr9_c9c_a_type_card_in_a_rule_cannot_rename_replace_or_remove_the_types_shot`
→ `cr9_c9c_a_type_card_in_a_rule_cannot_remove_the_types_shot` (it asserted no name input and no Replace on a type card in
a set, which OP5 / RE4 v12 replaces; the "cannot delete the type's shot" part is kept). The plan's U1 command names the
stem `cr16_framing_on_the_quick_picture::`; the stem is `cr16_quick_framing::` (run that).

**Observations.** The suite's build lives in `apps/desktop/src-tauri/target` (CARGO_TARGET_DIR), so the first U1 run was
warm (15 s), not cold.

### 2026-12-06 — review r1 (Opus 5.5) — APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED; checkpoints `2b7439ef` (U1), `dab30954` (U2), closing `d49bbf95` in `git log`; tree clean at
`2a673a64`. **Perimeter.** `git diff --stat 2b7439ef^ dab30954` = 30 paths, equal to the handoff's Files changed (U1 + U2,
incl. the seven construction-only TS fixtures and `p01_storage_identity.rs`). **Checks (Review mode, once each).**
`cargo test -p psm-testkit --test suite -- cr20_split_reframe:: cr20_set_photos::` 24 passed; `npx vitest run
src/features/settings` 39 files / 218 passed. The implementer's closing stamp (workspace, clippy, fmt, sidecar, typecheck,
npm test on `dab30954`) stands: no production file changed after it.

**Verified correct (by reading).**
- FR2: every `adopt_frame_tx` write of `frame_w/frame_h` in an `ok` branch writes a fitted rect — first frame
  (`fitted` after `first_rect`/pending zoom), P58 provisional (`fitted` replaces bare `refit_rect`), P58 turned default
  (`default_rect` on the new frame, valid by construction) and the compatible master (new `UPDATE x,y,w,h`). `fitted`
  returns `values.clone()` when `validate` is Ok, so a valid rect is bit-identical (C1(c)). The `needs_review` branch keeps
  its rect (Assumption 1): consistent with 10D MC-27 ("the editor shows the old rect mapped proportionally for
  confirmation … nothing is cropped silently"); the Mac editor enters a `needs_review` photo re-fitted (`machine.test.ts`).
- FR3: `carry` fits held values to `tx.composition(photo).frame()` inside the same transaction, carries unfitted only when
  there is no frame yet (FR2 then fits); QF4 (d) fits to the photo's stored frame before `set_at_revision`; reset unchanged.
- FR4: `repair_compositions` selects `state='ok'` with known frame and rect, skips valid ones, writes `x,y,w,h` only in one
  transaction; App build calls it after `backfill_compositions` and logs `composition.repaired count=<n>` only when n ≥ 1.
- OP2: `entry_container` is the only place `ShotChange.example_file/name/description` enter a container; the rules view
  reads `own_*` from the change row for flags only. Every reader re-presents `example_path` from `example_file`
  (commands/templates.rs:231, template_rules.rs:279, template_comparisons.rs:73, templates.rs:38), so Assumption 4 holds.
- OP3/OP4: `rule_shot_set` passes the stored row to `change_of`, which keeps the three; `kept` counts them; `edit_type_shot`
  drops an empty row. Copies removed on reset, second replace (old removed after commit; new copy removed on failure),
  `rule_delete` (chained with added shots' files) and container removal (`template_rules_forget_container` returns the
  sets' files; the port now returns `Vec<String>`). No other code path rewrites `rule.changes`.
- OP5: the type card in a set writes the set's name/description through `templateRuleTypeLabelSet` with the other field's
  own value (never the Original's); placeholders are the Original's; "Use the Original's photo" only while `own_example`
  and not left out; add tile "Add shot to {display_name}".
- Rows: each of the 28 rows has one test at its boundary asserting the exact outcome; each would fail on the wrong
  outcome (U1: recorded red baseline 10/12, the two green ones are the "valid stays untouched" rows; U2 by reading: e.g.
  C6(a) compares served bytes of differently coloured sources, C8 asserts file absence, C9(a) drops the columns first).
  C2(a) calls `carry` directly (Assumption 2, verified: `exposure_observed` creates the exposure in the same call, so no
  held row can precede a late match). C6(b) asserts `example_file` (the command presents the path from it).
- Assumptions 1–7: none contradicts the intention. H1–H8: no external write, no RAW touched, no pixel work beyond the
  existing `copy_example`, repair idempotent (C5(c) second start logs nothing), no platform names in core, commands thin.
- Guide: `02_architecture.md`, `04_change_impact.md`, `05_working.md` updated for both units.

**Notes** (backlog_corrections/CR20_split_reframe_and_set_photos.md; none blocks): N1 C2(a)'s late-match scenario is not
producible through a public path (plan); N2 §6 v12 vs C10(d) on the Original's add-tile wording (plan); N3 the description
button reads "filled" whenever the Original has a description; N4 typing the Original's exact name stores it as the set's
own; N5 U2 has no red baseline; N6 plan's U1 stem `cr16_framing_on_the_quick_picture::` does not exist, and its "earlier
tests changed: none" missed `cr9_c9c` (plan lessons).

**Probe declaration.** No production or test file edited; no database or file outside the test temp dirs touched.
