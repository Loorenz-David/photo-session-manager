---
plan: CR25_split_frame_and_rule_units
role: implement
round: 1
state: DONE
date: 2026-12-06
actor: claude-opus
---
# CR25 — Split reframe after the full photo; units in set conditions — implement r1

I built the three units in order and committed a checkpoint after each. The closing gate ran once and was green (see
**Stamp**). The Tracker now reads `IMPLEMENTED`. The prompt asks for the actor `codex`, so the Tracker line says that,
but Claude Opus 5.5 ran this session. No owner card is open.

## What was built

**In product terms.**
- **A split (or a fixed shape) is no longer refused after the full photo arrives.** A framing made on the picture the
  person saw (the preview) is fitted to the photo as stored (the full photo) and saved. This covers the Mac's editor
  (drag, zoom, keys, S, paste, any control), the grid's Split / Normal, Apply framing, and the phone's Reframe. Nobody
  has to make the photo Normal and Split again.
- **Both apps learn the new frame.** When Capture One's full photo replaces the preview, either prepared in advance or
  delivered to an export, the photo is announced as changed. The Mac's views read again, the phone gets its `session`
  message, and the Mac's open editor switches to the new frame.
- **A refusal is now explained in the log**:
  `composition.refused photo=<id> reason=<reason> frame=<w>x<h> made_on=<w>x<h>|-`. It sits next to the command's own
  line.
- **Set conditions have a unit picker.** A condition on a measured field (dimension, weight) shows its unit as a small
  picker ("mm", "cm", "in", …). Picking another unit converts the numbers already typed, for example 1800 mm becomes
  180 cm. The conversion happens in the Mac's core: exact where it can be, otherwise rounded to 4 decimals. A unit
  without a known factor (feet, yards) keeps the number as typed. A new condition starts in the unit the type's values
  use: the preset default's unit, else the unit most of the type's items use, else the field's first unit.

**In code terms.**
- **U1** (`b9707849`, FM1–FM5):
  - `CompositionService::{set_made_on, set_at_revision_made_on, apply_made_on}`. `set_unrecorded` fits, then validates,
    then logs the refusal.
  - `instant::composition_set(…, made_on)` and the `composition_apply` items `(id, values, made_on)`.
  - Tauri `composition_set(…, made_on)` and `CompositionApplyItemDto.made_on`. The phone's `CompositionBody.made_on`
    has a serde default.
  - `FrameCommit.changed` is filled by `adopt_frame_tx`. `ExportService::commit_prepared` and `master_ready` emit
    `PhotoChanged` for `needs_review ∪ changed`.
  - `services/compositions.ts`: `setComposition(…, madeOn?)` and `CompositionApplyItem.made_on?`.
- **U2** (`5d46ced0`, FM6–FM7):
  - `useComposeGesture` `onSave(photoId, values, frame)` → `useCompositionSaves` → `FramingLane.frame(…, madeOn)`. The
    lane's `composition` and `composition_apply` actions carry `made_on`.
  - `ComposeMode` tracks each photo's revision **and** frame. The machine's `Saved` rule re-adopts the photo when its
    frame changed (rule 16 extended).
  - `WorkspacePage`: Split / Normal and Apply framing send the photo's view frame.
  - The phone: `ReframeResult.save.frame` → `saveComposition(…, madeOn)` sends `made_on` in the body. `predict.ts`
    ignores it.
- **U3** (`15976b6c`, CU1–CU5):
  - `mechanisms::property_rules::convert_measure`.
  - `TemplateRulesService::{rule_condition_unit_set, default_units}` and `services::property_rules::default_unit`.
  - `StoreTx::measured_units` (SQLite join of `attribute_values` and `items`).
  - Command `template_rule_condition_unit_set` and `RuleFieldDto.default_unit`.
  - `templateRuleConditionUnitSet`. `RuleConditions` gets the picker and `onUnit`; `SetBar` sends it through `change`.
- **Guide**:
  - `04_change_impact.md`: the FR row (`made_on`, fit, `composition.refused`, FM5), the phone composition routes row, a
    new row for framing saves and the editor's `Saved` rule, and a new row for a condition's unit.
  - `05_working.md`: `composition.refit` `from=`, and the new `composition.refused` line.
  - `02_architecture.md`: units in set conditions.

## Tests → criterion rows

| Row | Test | Shape |
|---|---|---|
| CR25·C1(a) | `cr25_frame_change::cr25_c1a_a_split_made_on_the_preview_is_fitted_to_the_master` | as the row: `Ok`, kind split, rect = `refit_rect(SPLIT_P, M)`, valid on M, revision r+1, origin user |
| CR25·C1(b) | `cr25_c1b_a_fixed_shape_made_on_the_preview_is_fitted_to_the_master` | as the row |
| CR25·C1(c) | `cr25_c1c_a_save_without_made_on_is_refused_as_today` | code `composition_invalid`, `data.reason` `split_ratio`, revision and rect unchanged |
| CR25·C1(d) | `cr25_c1d_a_save_made_on_the_stored_frame_is_not_fitted` | as C1(c) |
| CR25·C2(a) | `cr25_c2a_the_phones_reframe_made_on_the_preview_is_saved_fitted` | 200, `revision` r+1, stored rect valid on M |
| CR25·C2(b) | `cr25_c2b_an_older_phone_page_without_made_on_is_refused_as_today` | 400 `composition_invalid`, X unchanged |
| CR25·C3(a) | `cr25_c3a_apply_framing_made_on_the_preview_fits_every_photo` | `applied` [X, Y], `refused` [], both valid on M, one history step |
| CR25·C4(a) | `cr25_c4a_a_fitted_save_logs_one_refit_line_with_both_frames` | exactly the one `composition.refit` line (and no `composition.refused`) |
| CR25·C4(b) | `cr25_c4b_a_refusal_without_made_on_logs_the_photo_reason_and_frame` | the exact `composition.refused … made_on=-` line, then `action.done kind=composition_set subject=session:<S> request=<id> ms=<integer> outcome=refused:composition_invalid` |
| CR25·C4(c) | `cr25_c4c_a_refusal_made_on_the_stored_frame_names_it` | the exact line with `made_on=9504x6336` |
| CR25·C5(a) | `cr25_c5a_a_master_prepared_in_advance_announces_the_frame_change` | one more `PhotoChanged {Z, S}`, revision greater, `session_view` frame = 600×400 and rect valid |
| CR25·C5(b) | `cr25_c5b_a_master_delivered_to_a_running_export_announces_the_frame_change` | the same three outcomes |
| CR25·C5(c) | `cr25_c5c_a_master_of_the_same_size_announces_nothing` | no new `PhotoChanged` for Z; frame still P |
| CR25·C6(a) | `compose/__tests__/cr25_frame_follow.test.tsx` `cr25_c6a_…` | one `setComposition(1, values, <id>, {9504, 6336})`, `validate(values, M) === null` |
| CR25·C6(b) | `cr25_c6b_…` | one `setComposition(1, values, <id>, {2560, 1707})`, kind split, valid on P, no "Not saved" toast |
| CR25·C7(a) | `workspace/__tests__/cr25_made_on.test.tsx` `cr25_c7a_…` | one `setComposition(2, values, <id>, {2560, 1707})` |
| CR25·C7(b) | `cr25_c7b_…` | `applyComposition` items exactly `[{2, values, made_on P}, {3, values, made_on 1616×1080}]` |
| CR25·C8(a) | `phone/__tests__/cr25_reframe_made_on.test.tsx` `cr25_c8a_…` | one POST `/photos/201/composition`, body keys exactly `session_id, revision, values, made_on`, `[7, 1, {2560, 1707}]` |
| CR25·C9(a)–(e) | `cr25_rule_units::cr25_c9a_…` … `cr25_c9e_…` | stored values and unit exactly as each row; (e) `InvalidValue("not one of the property's units")` and the condition unchanged |
| CR25·C10(a) | `cr25_c10a_the_sets_name_and_sentence_say_centimetres` | both texts exactly |
| CR25·C11(a)–(c) | `cr25_c11a_…`, `cr25_c11b_…`, `cr25_c11c_…` | `default_units("Sideboards")[Width]` = CENTIMETERS / INCHES / MILLIMETERS |
| CR25·C12(a)–(d) | `cr25_c12a_…` … `cr25_c12d_…` | `set_in_use` exactly as each row (`None` for (b)) |
| CR25·C13(a)–(d) | `settings/__tests__/cr25_unit_picker.test.tsx` `cr25_c13a_…` … `cr25_c13d_…` | picker shows "mm" with options mm/cm/in; one `templateRuleConditionUnitSet(41, 0, {…, unit CENTIMETERS}, 'MILLIMETERS')` and no conditions write; the new condition exactly `{width, is, [], CENTIMETERS}`; unit MILLIMETERS |

Every test in the new files maps to a row. There are no orphan tests.

Probes I ran by hand and then reverted (no production change stayed):
- **`services/export.rs`**: `.chain(&commit.changed)` removed. C5(a) and C5(b) went red; C5(c) stayed green.
- **`ComposeMode.tsx`**: `seenOf` reduced to the revision only. C6(a) went red.

Both files are byte-identical to their checkpoints (`git diff --stat` checked after each restore).

## Assumptions
1. **The frame a `Save` carries** is the frame of the machine state the event was applied to. A `Save` never changes the
   frame. A `SwitchPhoto`'s commit save belongs to the old photo, on that photo's frame.
2. **After a frame change** (FM6), the editor re-adopts the photo as stored: frame, values, entry and view. Esc then
   returns to the stored framing on the new frame, not to the framing the editor opened with on the preview. This is the
   smallest rule that never sends a framing made on one frame as if it were made on another.
3. **`FrameCommit.changed`** compares each photo's stored frame and rect before and after the observation, in every
   branch of `adopt_frame_tx`. Only the two master sites read it; the other callers keep their own announcements (FM5).
4. **`default_unit` step (1)** looks for the field's default in the type's presets of every group (Details, Condition,
   Product) and takes the first one whose unit is one of the field's units.
5. **`measured_units`** matches `items.item_type` exactly, as `saved_attribute_values` does.
6. **The `from_unit` check** (CU3) applies to measured kinds, and only when the field lists its units. This mirrors
   `condition_of`'s unit check. A missing condition at `index` is `InvalidValue("no condition at that place")`.
7. **The picker sends only the values that parse** (CU3 "those that parse"). A value that does not parse is dropped from
   that write.
8. **C7(a)** opens tile 2's right-click menu (the same `PhotoMenu` as the ⋯ button) while photo 1 is on the stage.
   **C7(b)** copies the framing through `copyComposition` (the clipboard the editor's ⌘⌥C writes).
9. **C12** sets R's conditions before the session starts, then reads `start` and `fields`. The rule in use is chosen
   at the start.
10. **C5** uses the fake Capture One's default master size, 600×400, a size that changes the frame. C5(c) renders a
    2560×1707 master.
11. **The phone's `made_on`** is sent only for a photo's save. The quick-picture save (`compose_quick`) carries none
    (FM1, QF4).

## Deviations
- **`RuleField` is now `RuleFieldDto_Serialize`.** Once `RuleFieldDto` had an `Option` field, specta split it into
  Serialize and Deserialize variants. The four settings fixture files gained `default_unit: null` (15 literals, all
  construction only), as the plan predicted.
- **`applyComposition`** maps each item to `{photo_id, values, made_on ?? null}` for the generated binding.
- **`cr9_rules_editor.test.tsx` :186** needed no change: `getByText('cm')` finds the picker's shown value.
- **No `toHaveBeenCalledWith` on `setComposition` / `applyComposition`** existed in the vitest suites (`grep` found
  none, only a `resetComposition` one), so U2 had no construction-only edits beyond `lv10_c14a`.

## Files changed
- **U1** (`b9707849`):
  - `crates/core/src/services/composition.rs`, `crates/core/src/ports/store.rs`, `crates/core/src/services/export.rs`
  - `crates/infra/src/sqlite/store.rs`
  - `crates/integrations/src/instant.rs`, `crates/integrations/src/phone/{routes.rs, wire.rs}`
  - `apps/desktop/src-tauri/src/commands/compositions.rs`
  - `apps/desktop/src/services/{bindings.ts, compositions.ts}`
  - `crates/testkit/tests/suite/{cr25_frame_change.rs (new), main.rs, cr21_mac_prediction_cases.rs,
    cr22_instant_commands.rs}` (the last two are construction only: `None`)
  - `docs/guide/{04_change_impact.md, 05_working.md}`
- **U2** (`5d46ced0`):
  - `apps/desktop/src/features/compose/{machine.ts, ComposeMode.tsx, useComposeGesture.ts, useCompositionSaves.ts}`
  - `apps/desktop/src/features/workspace/{useWorkspaceState.ts, instantWorkspace.ts, WorkspacePage.tsx}`
  - `apps/desktop/src/phone/{PhoneApp.tsx, api.ts, predict.ts}`, `apps/desktop/src/phone/components/ReframeEditor.tsx`
  - `apps/desktop/src/phone/__tests__/lv10_save_and_guides.test.tsx` (`lv10_c14a` gains `made_on`)
  - New tests: `features/compose/__tests__/cr25_frame_follow.test.tsx`, `features/workspace/__tests__/cr25_made_on.test.tsx`,
    `phone/__tests__/cr25_reframe_made_on.test.tsx`
  - `docs/guide/04_change_impact.md`
- **U3** (`15976b6c`):
  - `crates/core/src/mechanisms/property_rules.rs`, `crates/core/src/services/{template_rules.rs, property_rules.rs}`,
    `crates/core/src/ports/store.rs`
  - `crates/infra/src/sqlite/store.rs`
  - `apps/desktop/src-tauri/src/{commands/templates.rs, lib.rs}`
  - `apps/desktop/src/services/{bindings.ts, templateRules.ts}`
  - `apps/desktop/src/features/settings/{RuleConditions.tsx, SetBar.tsx}`
  - Construction only: `features/settings/__tests__/{cr9_rules_editor, cr10_set_bar, cr11_picker,
    cr19_number_conditions}.test.tsx`
  - New tests: `features/settings/__tests__/cr25_unit_picker.test.tsx`, `crates/testkit/tests/suite/cr25_rule_units.rs`
    (+ `main.rs`)
  - `docs/guide/{02_architecture.md, 04_change_impact.md}`
- **Closing**: `docs/implementation/plans/CR25_split_frame_and_rule_units.md` (the Tracker line and the Review log), and
  this handoff.

These rules from the plan hold:
- No file under `apps/desktop/src/phone/__tests__/` changed except the new CR25 file and `lv10_save_and_guides.test.tsx`.
- `prediction_cases.json` and `mac_prediction_cases.json` are unchanged.
- No unit factor exists in TypeScript.
- The 1 px tolerance is unchanged.

## Checkpoint SHA
U1 `b9707849` · U2 `5d46ced0` · U3 `15976b6c` · closing: the `CHECKPOINT (not approved): CR25 close` commit that
contains this handoff (tracker, Review log, handoff).

## Stamp
Closing gate run once, in order, on `15976b6c` (clean tree):

| # | Command | Result |
|---|---|---|
| 1 | `cd apps/desktop && npm run build` | ✓ |
| 2 | `cargo test --workspace` | ✓ 3,341 passed, 0 failed (suite 2,050; 4 min 33 s) |
| 3 | `cargo clippy --workspace --all-targets -- -D warnings` | ✓ |
| 4 | `cargo fmt --all -- --check` | ✓ |
| 5 | `tools/sidecar/build.sh --stub --test` | ✓ 5/5 |
| 6 | `cd apps/desktop && npm run typecheck` | ✓ |
| 7 | `npm test` | ✓ 231 files, 1,664 tests |

No failures before or after, so no failures to name.

## Manual try-out
On the work Mac and the phone (from the plan's try-out, D33):
1. **Split right after the full photo.** Shoot a shot of a split template. As soon as the full photo has arrived (the
   picture sharpens), open it on the Mac and drag or zoom the split, then press S twice. It saves every time, with no
   "invalid split framing". Do the same on the phone's Reframe. If something is still refused, the log has a
   `composition.refused` line naming the photo, the reason and both frames.
2. **A set condition in cm.** Go to Settings → Shooting templates → Sideboards and add a set condition on Width
   Dimension. It starts in cm, because your sideboards' widths are in cm. Type 180 and choose "greater than". The set's
   title reads "Width Dimension is greater than 180 cm".
3. **Switch a unit.** On a condition in mm with 1800, pick cm in the unit picker. The number becomes 180 and the title
   says cm.
4. **The Sideboards set applies.** With only the width condition (greater than 180 cm, or 1800 mm), start a session for
   a 190 cm sideboard. "Set in use" names the set. Add "Height less than 70 cm": a 76 cm sideboard gets the Original.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
