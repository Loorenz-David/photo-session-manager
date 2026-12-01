---
plan: CR16_framing_on_the_quick_picture
role: implement
round: 1
state: DONE
date: 2026-12-01
actor: claude-opus
---
# CR16 — Framing on the quick picture — implement r1

All three units built in order, each with its checkpoint commit; the closing gate ran once and is green. Tracker:
`IMPLEMENTED` (actor written as `codex`, as the prompt asks; the session ran on Claude Opus with `PSM_IMPLEMENTER=claude`).

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## What was built
- **Framing is held on the shot until its photo arrives (U1).** A shot on its way that has a quick picture now offers a
  framing on that picture straight away: the one its photo would get on arrival (the shot's shape, zoom and position), or
  the one saved on it. The phone sees it as `quick.composition` / `quick.revision` on the waiting shot and on each waiting
  group tile; the Mac as `framing` on each shutter on its way. Saving it (phone `POST /exposures/<id>/composition[/reset]`,
  Mac `exposure_composition_set` / `_reset`) stores it on the exposure (new table `held_framings`, added on open like the
  quick pictures' table). When the photo arrives — or is matched late — a saved framing becomes the photo's framing,
  marked as framed by hand so the shot's own framing is not applied over it; Capture One's picture later keeps it
  (fractions, as a crop on the quick picture already did). A save that lands just after the arrival goes to the photo,
  unless someone changed the photo's framing after the arrival (then "Framing changed on the Mac…"). A retake's new
  shutter starts from the shot's framing again. Held framings leave with their quick picture when the file never comes
  or after a day, never when Capture One's picture arrives (an editor still open can save). Photos now also say which
  exposure they came from (`PhotoImage.exposure_id`, `PhotoResponse.exposure_id`).
- **The phone frames on it (U2).** A tap on a waiting tile that shows the Mac's quick picture (dock or Preview strip, a
  shot or a group's waiting tile) opens Reframe on that picture. Done shows the crop at once (a pending action
  `compose_quick`; Reset then Done `compose_quick_reset`) and sends it to the exposure; if the photo has arrived in the
  meantime the crop is shown on the photo instead, and the request still goes to the exposure, which passes it on.
  Refusals put the Mac's framing back with the usual notice. Parity cases 29 `compose_quick` and 30
  `compose_quick_reset` are in the shared case file.
- **The Mac frames on it (U3).** A click on a waiting container (or a waiting tile) with a framing opens Compose on the
  quick picture; every gesture saves to the exposure. As soon as the workspace has the photo of that exposure, the editor
  is on that photo and saves go to it. Compose on a photo that still shows its quick picture now shows that quick
  picture (unturned), with the camera-preview line; Capture One's preview still comes first.

## Tests → criterion rows
| Row | Test | Assertion shape |
|---|---|---|
| C1(a) | suite `cr16_quick_framing::cr16_c1a_the_shot_on_its_way_offers_the_start_on_the_quick_frame` | shot B's `quick.composition.frame` = 1024 × 680, `shape` "1:1", values = `zoomed(default_rect(normal, 1:1, named, 1024×680), 20, {30,70})` computed in the test; `quick.revision` 0 |
| C1(b) | `cr16_c1b_the_start_is_what_the_photo_gets_at_arrival` | photo's `composition.values()` == the view's `quick.composition` values (exact) |
| C1(c) | `cr16_c1c_the_macs_view_gives_the_framing_of_the_shot_on_its_way` | `incoming[0].framing == HeldFraming {1024×680, start, 0}` |
| C2(a) | `cr16_c2a_a_save_before_arrival_is_held_on_the_exposure` (own process) | 200; `revision` 1; `rev` present; answer's shot `quick.composition` values = FRAMING, `quick.revision` 1; exactly one line `quick.framing_saved exposure=<e> revision=1` |
| C2(b) | `cr16_c2b_a_stale_revision_is_refused` | 409 `composition_changed`; held row = (FRAMING, 1) |
| C2(c) | `cr16_c2c_invalid_values_are_refused_and_nothing_is_stored` | 400 `composition_invalid`; no held row |
| C2(d) | `psm-desktop` `cr16_exposure_composition_tests::cr16_c2d_exposure_composition_set_saves_on_the_exposure` | answer `revision` 1; `session_view_at`'s `incoming[0].framing.values` = FRAMING |
| C3(a) | `cr16_c3a_the_held_framing_becomes_the_photos_at_arrival` (own process) | composition values = FRAMING, origin `user`, place row `frame_by_hand`; `PhoneImage.composition` object, `exposure_id` = e; exactly one line `quick.framing_carried exposure=<e> photo=<p>` |
| C3(b) | `cr16_c3b_capture_ones_frame_keeps_the_carried_framing` | frame 2400 × 1600, origin user, state ok, centre within 0.001, pixel ratio within 0.001 of 1 |
| C4(a) | `cr16_c4a_a_late_match_holds_nothing_the_photo_is_framed_by_its_own_routes` | photo `quick` true, `composition` object; no shot's `quick.exposure_id` = e |
| C5(a) | `cr16_c5a_a_save_that_lands_after_arrival_goes_to_the_photo` | 200; photo values = FRAMING; revision = arrival + 1; answer `revision` = it |
| C5(b) | `cr16_c5b_a_photo_framed_after_arrival_keeps_its_framing` | 409 `composition_changed`; photo keeps the other values |
| C6(a) | `cr16_c6a_a_retakes_new_shot_starts_from_the_shots_framing` | new exposure's `quick` values = start, revision 0 |
| C6(b) | `cr16_c6b_a_file_that_never_comes_takes_its_held_framing_with_it` | a line ending `quick.dropped exposure=<e> reason=never_came`; no held row; exposure route 404 `not_found` |
| C7(a) | `cr16_c7a_an_older_database_gets_the_table_at_the_next_start` | `held_framings` exists after restart; C2(a)'s 200 / revision 1 / shot values / revision |
| C8(a) | phone Vitest `cr16_quick_framing.test.tsx` `cr16_c8a_…` | editor open; picture `src` = `/api/phone/v1/exposures/51/quick?pair=T&v=q1`; no POST, no Preview |
| C8(b) | `cr16_c8b_without_a_quick_picture_a_tap_opens_nothing` | no editor, no Preview, no POST |
| C9(a) | `cr16_c9a_done_shows_the_framing_at_once_and_saves_it_on_the_exposure` | "Framing saved"; with the Mac held, a reopened editor's Done posts revision 1 building on the first pan; bodies `[{session 7, revision 0, x0 − w/10}, {revision 1, x0 − 2w/10}]` to `/exposures/51/composition` |
| C9(b) | `cr16_c9b_…` | photo 9's composed frame left = `composedLayout(moved)` at once; Reset on photo 9 posts `revision` 5; the quick save posts `/exposures/51/composition` `revision` 0 with the moved values |
| C9(c) | `cr16_c9c_a_refused_framing_comes_back_with_the_macs_framing_and_says_so` | notice text; a reopened editor saves revision 0 from the start |
| C10(a) | `cr16_c10a_reset_then_done_asks_the_mac_for_its_reset_and_shows_the_default_framing` | exactly `[['/exposures/51/composition/reset', {session 7, revision 1}]]`; a reopened editor saves revision 2 from the default framing |
| C11(a) | suite `cr13_prediction_cases::cr13_c4a_the_case_file_is_what_the_mac_answers` (cases 29, 30 appended; 30 cases) | recorded list equals the committed file |
| C11(b) | Vitest `cr13_predict.test.ts` `cr16_c11b_reframe_compose_quick`, `…_compose_quick_reset` | owned fields + compositions + each shot's quick (exposure, revision, values) equal the Mac's `after` |
| C12(a) | Mac Vitest `features/compose/__tests__/cr16_quick_framing.test.tsx` `cr16_c12a_…` | Compose open; picture `src` = `asset:///q/51.jpg`; frame square, its width fraction = V's `w` |
| C12(b) | `cr16_c12b_without_a_framing_a_click_opens_nothing` | no editor; the container keeps its quick picture under the sweep |
| C13(a) | `cr16_c13a_a_nudge_saves_to_the_exposure` | one `exposureCompositionSet(51, 0, V + 1 px)` (y, w, h = V's); `setComposition` not called |
| C13(b) | `cr16_c13b_once_the_photo_is_in_the_workspace_the_editor_is_on_it` | picture still `asset:///q/51.jpg`; the next nudge is `setComposition(9, V + 2 px)`; no second exposure save |
| C14(a) | `cr16_c14a_a_photo_on_its_quick_picture_composes_on_it` | editor `src` `asset:///q/51.jpg`; the camera line shown |
| C14(b) | `cr16_c14b_capture_ones_preview_comes_first` | editor `src` `asset:///a.jpg`; no camera line |

Every test in the three new files maps to a row above; no other tests were added.

## Assumptions
1. **QF4's reset** stores the photo reset's framing (`composition::reset_values`: the default shape, its default rect on
   the quick frame), not QF2's start: QF7 and C10(a) define the shown reset as `resetValues(frame, default_shape)`, and
   the parity file needs the Mac to equal the phone. "(a reset uses the start)" in QF4 (b) is read as "a reset's values
   need no validation".
2. **The carry-over records no undo step** (arrival has no history service; the framing was made before the photo
   existed). A save after arrival (QF4 (d)) records one, as any photo save.
3. A held row written at arrival without a save holds the photo's composition values after the step.
4. The start uses the binding's container presets even when that container already holds a hand-placed photo (the
   arrival would then file the photo in Condition, unframed).
5. The Mac's `IncomingShot.framing` is given whenever the quick file exists, also in a non-active session's view (a save
   there answers 404).
6. QF4 (d) after the quick picture was removed (Capture One's preview arrived): the photo's own validation applies (400
   alike); QF4 (c) with neither a quick picture nor a photo: 404.
7. `quick.framing_saved` is logged for saves before the photo only (QF4 (c), where the contract places it).
8. Phone: the editor keeps the picture and framing it opened with while open, also when the photo arrives meanwhile
   (Done then shows the crop on the photo).
9. Phone: a `compose_quick` whose photo shows no `composition` on the wire (or a `QuickRef` without one) leaves the view
   unchanged until the Mac answers.
10. Mac: every waiting tile with a framing opens Compose, also a templated session's Condition waiting tile (QF8 names
    the containers and the untemplated tile; the phone's QF7 allows group tiles too).
11. Mac: while Compose is on a stand-in, the stage bar reads "Main 0 of N" (the stand-in is not counted; `Stage.tsx` was
    not changed).

## Deviations
- **Files beyond the units' lists** (compiler-required or shared helpers, §3 Perimeter rule):
  `crates/core/src/domain/camera.rs` (`HeldFramingRow`), `domain/session.rs` + `services/sessions.rs`
  (`SessionView.exposures`, the source of `PhotoResponse.exposure_id`), `services/mod.rs` (mod line),
  `services/composition.rs` (`reset_values`, now also used by `CompositionService::reset`),
  `mechanisms/template.rs` (`first_rect`), `domain/template.rs` (`TemplateView` loses `Eq`: floats in `HeldFraming`),
  `apps/desktop/src-tauri/src/lib.rs` (command registration; the C2(d) inline test), `apps/desktop/src/phone/state.ts`
  (`framedQuick`), `apps/desktop/src/phone/__tests__/cr13_predict.test.ts` (C11(b)'s named boundary).
- **Earlier tests changed without changing what they assert:** `cr14_quick_picture.rs` `cr14_c2a` (its "exactly the two
  fields" now ignores QF3's `revision` and `composition`) and `cr14_c2b` (compares `IncomingShot` without `framing`);
  `p01_storage_identity.rs` (the `held_framings` table); TS fixtures gaining `exposure_id: null` in
  `cr15_quick_readers`, `compose/harness`, `form/cr3_fixture`, `p11_form_ui`, `a12`, `a13`, `a14`, `a15`, `a18`,
  `p19_navigation`, `cr14_quick_picture` (workspace; also `framing: null`), `p08`, `p19_drop`, `p20`, `p22`, `p26`,
  `p66`, `t2`, `t3`, `t4`; production `workspace/remote/remotePhotos.ts` gains `exposure_id: null` (a remote item's
  photos; construction only).
- **Test shapes:** C9(b)'s action in flight is a shot choice (Free) instead of a move, and the Mac's view with photo 9
  arrives with that action's answer (the phone starts no read while an action is out, SY3); C9(a), C9(c), C10(a) observe
  the shown framing and revision through a second Done from a reopened editor; C12(a)'s `src` is `asset:///q/51.jpg`
  (the compose harness maps `previewUrl` to `asset://<path>`); C12(a) checks the drawn frame (square, width fraction
  = V's `w`) and C13(a) the full values; C11(a) is `cr13_c4a` with 30 cases (as CR15 did for case 28).

## Files changed
- U1 `b2ca9d21`: `crates/core/src/{domain/camera.rs, domain/session.rs, domain/template.rs, mechanisms/template.rs,
  ports/store.rs, services/arrival.rs, services/camera_ledger.rs, services/composition.rs, services/mod.rs,
  services/phone_view.rs, services/quick_framing.rs (new), services/quick_pictures.rs, services/sessions.rs,
  services/template_placement.rs}`; `crates/infra/src/sqlite/{ensure.rs, store.rs}`;
  `crates/integrations/src/phone/routes.rs`; `apps/desktop/src-tauri/src/{lib.rs, commands/compositions.rs,
  commands/sessions.rs, commands/templates.rs}`; `apps/desktop/src/services/bindings.ts` (regenerated);
  `apps/desktop/src/phone/__tests__/fixtures/prediction_cases.json` (rewritten); `crates/testkit/tests/suite/
  {cr16_quick_framing.rs (new), main.rs, cr14_quick_picture.rs, p01_storage_identity.rs}`; the TS fixtures and
  `remotePhotos.ts` listed above; `docs/guide/{02_architecture.md, 04_change_impact.md, 05_working.md}`.
- U2 `34a39c00`: `apps/desktop/src/phone/{api.ts, predict.ts, state.ts, PhoneApp.tsx, components/Dock.tsx,
  components/ReframeEditor.tsx, __tests__/cr16_quick_framing.test.tsx (new), __tests__/cr13_predict.test.ts,
  __tests__/fixtures/prediction_cases.json}`; `crates/testkit/tests/suite/cr13_prediction_cases.rs`;
  `docs/guide/{01_product.md, 02_architecture.md, 04_change_impact.md}`.
- U3 `1cfe3621`: `apps/desktop/src/services/compositions.ts`; `apps/desktop/src/features/compose/{ComposeMode.tsx,
  editorPicture.ts, useCompositionSaves.ts, __tests__/cr16_quick_framing.test.tsx (new)}`;
  `apps/desktop/src/features/workspace/{WorkspacePage.tsx, ContainerGrid.tsx, PhotoGrid.tsx}`;
  `docs/guide/02_architecture.md`.
- Close: `docs/implementation/plans/CR16_framing_on_the_quick_picture.md` (Tracker line, Review log) and this handoff.
- No architecture graph in this project; no mutation probes (flow.md §4).

## Checkpoint SHA
U1 `b2ca9d21` · U2 `34a39c00` · U3 `1cfe3621` · close: the `CHECKPOINT (not approved): CR16 close …` commit after them.

## Stamp (closing gate, once, one command after the other, tree = U3 `1cfe3621`)
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | built |
| `cargo test --workspace` | exit 0 in 6 min 8 s; suite 1883 passed, every crate green; 0 failed |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `tools/sidecar/build.sh --stub --test` | exit 0 (2/2) |
| `cd apps/desktop && npm run typecheck` | exit 0 |
| `npm test` | 207 files, 1534 tests passed |
Per-unit commands ran green before each checkpoint (U1: the five suite stems 57 passed, desktop `exposure_composition`
1/1, `export_bindings`, clippy for the five crates; U2: `cr13_prediction_cases` written then checked, `vitest src/phone`
38 files / 411, typecheck; U3: `vitest src/features/compose src/features/workspace` 45 files / 322, typecheck). No
pre-existing failures.

## Manual try-out
Build the app from this branch for the work Mac (camera helper with `--sdk`); a real session, wireless.
1. **Phone.** Shoot from the phone; at once tap the shot's tile in the dock (it shows the quick picture under the sweep):
   Reframe opens on it. Crop, Done. When Capture One's picture arrives (about 10 s), the crop is the same.
2. **Mac.** Shoot; at once click the shot's container on the Mac: Compose opens on the quick picture. Crop. Keep the
   editor open while the real picture lands: the editor goes on with the photo, the crop kept.
3. **Crop while it lands.** Open Reframe on the phone just after the shutter and press Done about 5–10 s later, as the
   photo arrives: the crop is kept.
4. **Retake.** Crop a quick picture, then Retake that shot: the new shot starts from the shot's usual framing, not the
   old crop.
5. **Camera upright.** Crop the quick picture of an upright photo: when Capture One's picture arrives it asks to
   "Re-frame" (live view is the camera's sideways picture), as before.
The log shows `quick.framing_saved exposure= revision=` for each save before the photo and `quick.framing_carried
exposure= photo=` when the crop became the photo's.
