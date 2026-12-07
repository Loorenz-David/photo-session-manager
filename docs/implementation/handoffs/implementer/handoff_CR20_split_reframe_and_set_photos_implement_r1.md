---
plan: CR20_split_reframe_and_set_photos
role: implement
round: 1
state: DONE
date: 2026-12-06
actor: claude-opus
---
# CR20 — Split reframe, and a set's own photos — implement r1

Both units built in order, each with its checkpoint commit; the closing gate ran once (see **Stamp**). Tracker:
`IMPLEMENTED` (actor written as `codex`, as the prompt asks; the session ran on Claude Opus with `PSM_IMPLEMENTER=claude`).

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## What was built
- **A split (or any locked-shape) photo can always be reframed (U1, FR1–FR4).** The cause, measured before any fix: when
  Capture One's master replaced the preview's frame, the framing kept the preview's fractions. A split made on a 3:2
  preview is then 3–4 pixels off a 2:1 crop on the 9504×6336 master, past the 1-pixel rule. From then on the Mac's and
  the phone's editors refused every zoom or move ("invalid split framing"). Now each time a photo's frame changes, the
  framing is fitted to the new frame: the first frame, Capture One's preview replacing the camera's, and the master
  replacing the size. A framing made on the quick picture is also fitted to the photo's frame, both when it is carried at
  arrival or a late match and when it is saved after the photo arrived. A framing that already fits is never moved. The
  fit keeps the centre and the shape; only the crop rectangle changes.
- **Older photos are repaired at start (U1, FR4).** Each time the app opens, framings stored by older builds that do not
  fit their own frame are fitted, with the crop rectangle as the only change (no revision, history step or "changed"
  session, nothing renders again). The log says `composition.repaired count=<n>`. Each fit made while working logs
  `composition.refit photo= reason= from= to=`.
- **A set can give a type shot its own example photo, name and description (U2, OP1–OP4).** Three new columns hold them
  (an older database gains them at open). They enter the effective template in one place (`entry_container`), so the
  phone's shot list, guide and example route, the Mac's template view and Template window and the comparison all show
  the set's photo for sessions of that set, and the Original's everywhere else. A preset change, leaving the shot out
  and bringing it back all keep them. The copied photo file is removed on "Use the Original's photo", on a second
  replace, when the set is deleted, and when the shot is removed from the Original.
- **The Settings editor (U2, OP5).** On a type card inside an open set: the picture is "Replace photo"; the name field
  shows the Original's name as its placeholder and saves the set's own name on blur or Enter (Escape restores it); the
  description button saves the set's own description; "Use the Original's photo" shows while the set has its own; the
  card reads "Changed". The add tile in a set reads "Add shot to <set name>" (the Original keeps "Add container").

## Tests → criterion rows
| Row | Test | Assertion shape |
|---|---|---|
| CR20·C1(a) | `cr20_split_reframe::cr20_c1a_a_split_stays_valid_through_quick_preview_and_master_frames` | after Q, P, M: frame = adopted, kind split, `validate` Ok; on M `|w·9504 − 2h·6336| ≤ 1`; centre within 1e-6 of P's (exact) |
| CR20·C1(b) | `cr20_c1b_a_square_set_by_hand_on_the_preview_fits_the_master` | valid on M; (normal, 1:1, user, revision unchanged) (exact) |
| CR20·C1(c) | `cr20_c1c_a_valid_free_rect_is_never_moved` | rect == (0.1, 0.2, 0.5, 0.4) bit-exact (exact) |
| CR20·C2(a) | `cr20_c2a_a_late_carry_fits_the_held_framing_to_the_embedded_frame` | valid on E, split, user; log lines == one `quick.framing_carried exposure= photo=` (exact; see Assumption 2) |
| CR20·C2(b) | `cr20_c2b_a_carry_on_the_same_frame_keeps_the_values_exactly` | stored values == held values `v` (exact) |
| CR20·C3(a) | `cr20_c3a_a_save_on_the_quick_frame_lands_fitted_on_the_master` | `Ok(revision)` == photo's revision; valid on M; split; centre within 1e-6 of v's (exact) |
| CR20·C3(b) | `cr20_c3b_the_phones_exposure_save_after_the_master_is_not_refused` | 200, `revision` == photo's, `rev` u64, `session` object (exact) |
| CR20·C4(a) | `cr20_c4a_the_mac_zooms_a_split_after_the_master` | Ok, revision + 1, stored == zoomed values (exact) |
| CR20·C4(b) | `cr20_c4b_the_phone_moves_a_split_after_the_master` | 200, `revision: r + 1`, `rev`, `session` (exact) |
| CR20·C5(a) | `cr20_c5a_the_start_fits_a_stored_unfitted_split` | before `Err("split_ratio")`; after valid; kind/shape/origin/revision 3/state ok unchanged; `change_seq` unchanged (exact) |
| CR20·C5(b) | `cr20_c5b_the_start_leaves_a_valid_composition_untouched` | whole row (`SELECT *` values) equal before/after (exact) |
| CR20·C5(c) | `cr20_c5c_the_start_logs_how_many_it_repaired` | lines == [`composition.repaired count=1`]; next start: none (exact) |
| CR20·C6(a) | `cr20_set_photos::cr20_c6a_the_phone_shows_and_serves_the_sets_photo_only_for_the_set` | phone shot `example`, version ≠ Original's; route bytes == the set's copy; other session's bytes == Original's file (exact) |
| CR20·C6(b) | `cr20_c6b_the_macs_template_view_shows_the_sets_photo_only_for_the_set` | `example_file` == copy (file in the template's folder); other session's == Original's (exact; Assumption 4) |
| CR20·C6(c) | `cr20_c6c_the_sets_name_and_description_show_only_for_the_set` | phone name, Mac name + description for the set; Original's in the other session (exact; Assumption 5) |
| CR20·C6(d) | `cr20_c6d_a_blank_name_and_description_follow_the_original` | views read the Original's; stored `(NULL, NULL)` (exact) |
| CR20·C7(a) | `cr20_c7a_a_photo_alone_marks_the_shot_changed` | mark Changed, `own_example`, `own_name` None (exact) |
| CR20·C7(b) | `cr20_c7b_a_preset_write_keeps_the_sets_photo_name_and_description` | copy, "Back, low", "Kneel", zoom 30 (exact) |
| CR20·C7(c) | `cr20_c7c_bringing_a_shot_back_restores_the_sets_photo` | `example_file` == copy after bring back (exact) |
| CR20·C8(a) | `cr20_c8a_use_the_originals_photo_removes_the_copy_and_the_row` | Original's file; copy gone; mark Template; 0 change rows (exact) |
| CR20·C8(b) | `cr20_c8b_a_second_replace_removes_the_first_copy` | first copy gone; route serves the second copy's bytes (exact) |
| CR20·C8(c) | `cr20_c8c_deleting_the_set_removes_its_copy_only` | copy gone; Front's and Back's files exist (exact) |
| CR20·C8(d) | `cr20_c8d_removing_the_type_shot_removes_the_sets_copy` | copy gone (exact) |
| CR20·C9(a) | `cr20_c9a_an_older_database_gains_the_columns_and_reads_none` | three columns exist; left-out row reads `(None, None, None)` (exact) |
| CR20·C10(a) | vitest `cr20_set_photos.test.tsx` `cr20_c10a_…` | `templateRuleTypeExampleSet(41, 2, '/tmp/own.jpg')` once; "Changed"; "Use the Original's photo" (exact) |
| CR20·C10(b) | `cr20_c10b_…` | `templateRuleTypeExampleReset(41, 2)` once; button gone with `own_example: false`, absent on Front (exact) |
| CR20·C10(c) | `cr20_c10c_…` | placeholder "Back", value ""; Escape restores "" and calls nothing; blur → `templateRuleTypeLabelSet(41, 2, 'Back, low', '')` once (exact) |
| CR20·C10(d) | `cr20_c10d_…` | "Add shot to Sets" in the set; "Add container" and no "Add shot to" on the Original (exact) |

Every test in the two new Rust files and the new vitest file is in this table; none discharges no row.
**Red baseline (U1, before any production edit):** 10 of 12 failed. C1(a), C2(a), C5(a): `split_ratio`. C1(b): `off_shape`.
C3(a), C4(a): `CompositionInvalid { split_ratio }`. C3(b), C4(b): `400 composition_invalid: split_ratio`. C5(c): no line.
C2(b): a 1-ULP mismatch of my own comparison, corrected to compare with the held row. C1(c) and C5(b) passed (they check
that valid framings are left alone). **U2: no red baseline was recorded**: its tests were written after its production code.

## Assumptions
1. `adopt_frame_tx`'s `needs_review` branch keeps its rect. FR2 lists the three `ok` branches, FR4 repairs `ok` only, and
   P28 `c5e` asserts that the rect is kept so the person can re-frame it.
2. C2(a): no public path holds a framing at revision ≥ 1 before a late match. The exposure is created inside the same
   `exposure_observed` call that carries, so its held row cannot be saved first. The test therefore performs the late
   match, writes the held row (revision 1, T's start on Q) through the store, and calls `quick_framing::carry` the way
   the late match does.
3. `composition.refit … from=-` when the rect was made before the photo had a frame. Log target `psm::composition`.
4. `entry_container` leaves `example_path` `None` for a set's own example. Every reader already fills it from
   `example_file` in the template's folder (the Mac command, the rules view, the comparison). C6(b) therefore asserts the
   core view's `example_file` and that the file exists in the template's folder.
5. The phone's shot has no description field, so C6(c) asserts the phone's name and the Mac's name and description.
6. A left-out type card keeps the fixed name (no input). A type card's picture reads "Replace photo" or "Add photo", the
   same as the Original's card.
7. A blank name and description on a row that keeps other fields stays as a row with `NULL`s; a row with nothing left is
   deleted (ET1).

## Deviations
- The `Store::template_container_remove` port now returns `Vec<String>` (every file the removal orphans: the container's
  own file and the sets' copies) instead of `Option<String>`. `TemplatesService::container_remove` removes each of them
  and tolerates a file that is already gone.
- Construction-only (§3 Perimeter rule): `p01_storage_identity.rs` (three columns). The TS `RuleShot` fixtures gain
  `own_example: false, own_name: null, own_description: null` in `cr9_rule_shots`, `cr9_rules_editor`, `cr10_set_bar`,
  `cr10_set_orders`, `cr11_compare`, `cr11_picker` and `cr19_number_conditions`. `grep -c "ShotChange {"` over `crates/`
  finds 9; none needed an edit (all use `..ShotChange::default()` or are builders that gained the fields).
- **One earlier test changed in behaviour:** `cr9_c9c_a_type_card_in_a_rule_cannot_rename_replace_or_remove_the_types_shot`
  became `cr9_c9c_a_type_card_in_a_rule_cannot_remove_the_types_shot`. It asserted that a type card in a set has no name
  input and no Replace button; OP5 (RE4 v12) replaces exactly that. The "cannot delete the type's shot" assertions stay.
  The plan's "Earlier tests expected to change: none" missed this one.
- The plan's U1 command names `cr16_framing_on_the_quick_picture::`, but the stem is `cr16_quick_framing::`; I ran that.

## Files changed
- U1 (`2b7439ef`): `crates/core/src/ports/store.rs`, `crates/core/src/services/composition.rs`,
  `crates/core/src/services/quick_framing.rs`, `crates/infra/src/sqlite/store.rs`, `crates/integrations/src/lib.rs`,
  `crates/testkit/tests/suite/{main.rs, cr20_split_reframe.rs}`, `docs/guide/{02_architecture.md, 04_change_impact.md,
  05_working.md}`.
- U2 (`dab30954`): `crates/core/src/{domain/template.rs, mechanisms/template.rs, ports/store.rs,
  services/template_rules.rs, services/templates.rs}`, `crates/infra/src/sqlite/{ensure.rs, store.rs}`,
  `apps/desktop/src-tauri/src/{commands/templates.rs, lib.rs}`, `apps/desktop/src/services/{bindings.ts,
  templateRules.ts}`, `apps/desktop/src/features/settings/TemplatesSection.tsx`, `crates/testkit/tests/suite/{main.rs,
  cr20_set_photos.rs, p01_storage_identity.rs}`, `apps/desktop/src/features/settings/__tests__/{cr20_set_photos.test.tsx,
  cr9_rule_shots, cr9_rules_editor, cr10_set_bar, cr10_set_orders, cr11_compare, cr11_picker,
  cr19_number_conditions}.test.tsx`, `docs/guide/{02_architecture.md, 04_change_impact.md}`.
- Closing: `docs/implementation/plans/CR20_split_reframe_and_set_photos.md` (Tracker line, Review log), this handoff.
- Not touched: no mutation probes (the regime is off); no architecture graph in this repo's flow.

## Checkpoint SHA
- U1: `2b7439ef` · U2: `dab30954` · closing (plan tracker, Review log, handoff): the commit after `dab30954` with subject
  `CHECKPOINT (not approved): CR20 closing — tracker IMPLEMENTED, review log, handoff`.

## Stamp
Tree `dab30954` (clean before the closing docs commit). Run once, in order:
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | exit 0 |
| `cargo test --workspace` | exit 0; suite 1959 passed (436 s), all crate tests passed, 0 failed |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `tools/sidecar/build.sh --stub --test` | exit 0, 5/5 |
| `cd apps/desktop && npm run typecheck` | exit 0 |
| `npm test` | exit 0, 214 files / 1561 tests |
No pre-existing failures.

## Manual try-out
On the work Mac with the camera and the phone (a build made with `tools/release/release.sh --sdk <root>`):
1. **Shoot with a split template.** In a session whose template has a split shot with a zoom, shoot that shot from the
   phone. On the Mac, open the photo in Compose (R), zoom in and move the crop: it moves and saves, with no warning about
   the split framing. Do the same on the phone (Reframe): pinch and drag, then Done saves.
2. **Framing on the quick picture first.** Shoot the split shot again. Before the photo arrives, reframe the quick picture
   on the phone. When the photo arrives, open it in Compose and zoom again: it works.
3. **An older photo.** Open a split photo that showed the warning in the CR19 build: it now reframes without making it
   Normal and Split again. The log holds `composition.repaired count=<n>` from the first start.
4. **A set with its own photo.** Settings → Shooting templates → Armchairs → the set "Sets": on shot 2's card click the
   picture ("Replace photo") and choose another photo; type a new name. The card says "Changed". Add a shot with "Add shot
   to Sets". Open a session that uses the set: the phone's shot list and guide, and the Mac's Template window, show the
   new photo and name. A session of the Original still shows the Original's photo.
5. **Back to the Original's photo.** On that card click "Use the Original's photo": the Original's photo is back, and
   "Changed" goes when nothing else was changed.
