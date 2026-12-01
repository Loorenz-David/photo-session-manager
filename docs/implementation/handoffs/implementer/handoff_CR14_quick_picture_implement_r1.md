---
plan: CR14_quick_picture
role: implement
round: 1
state: DONE
date: 2026-12-01
actor: codex (implementer Claude Opus 5.5, PSM_IMPLEMENTER=claude)
---
# CR14 — The quick picture: implement r1

Gate: the intention reads **RATIFIED**; `CR13_instant_actions` is APPROVED (its Tracker line); CR14 was NOT_STARTED.
Three units, worked in order; each unit's test commands were run, then the unit was checkpointed.

## What was built
- **The picture at the moment of the shutter is kept (U1).**
  - When the camera fires, the Mac keeps the live picture it holds at that moment as the shot's **quick picture**. It
    does not matter who pressed the shutter: the phone, the Mac or the camera body.
  - No live picture at that moment (live off, Capture One's tether), or a picture older than 2 s: nothing is kept, and
    the shot shows the loading sweep alone, as before.
  - The pictures are kept in `<data>/quick/`. Each one goes once Capture One's preview of the photo is there. One whose
    file never came goes 5 minutes after the shutter. Any left over goes after a day.
  - Log lines: `quick.kept exposure= seq= age_ms= bytes=`, `quick.none exposure= reason=no_live|stale`,
    `quick.dropped exposure= reason=preview|never_came|expired`.
- **The photo uses it (U1).**
  - Once the photo arrives, its picture is the quick picture until Capture One's preview arrives. The camera's built-in
    JPEG is no longer shown in between (that job still runs, as the fallback when there was no live picture).
  - The photo also takes the quick picture's size as its provisional frame, so it can be cropped at once.
  - A crop made on the quick picture is kept when Capture One's preview arrives. With the camera held upright it shows
    "Re-frame" instead, because live view is always the camera's sideways picture.
- **The Mac shows it (U2).**
  - A container whose shot is on its way shows the quick picture with the moving sweep over it, or the sweep alone.
  - A session without a template shows a waiting tile at the end of Main. A templated session shows a Free shot's
    waiting tile at the end of Condition.
  - Once the photo exists, its tile, the folded strip and the large view show the quick picture under the sweep. They
    switch to Capture One's picture when it arrives, with no embedded JPEG in between.
  - The "Processing" badge stays until Capture One's picture is there.
- **The phone shows it (U3).**
  - The dock and the Preview's strip show a shot on its way with its quick picture under the sweep.
  - A photo showing its quick picture keeps the sweep over it until Capture One's picture has loaded.
  - Reframe works on such a photo.
- **The phone's own shutter answers at once (U3).**
  - If live was shown and its last frame is at most 1 s old, that frame appears on the current shot at once. Otherwise
    the shot shows the sweep alone.
  - The current shot moves on at once, exactly as the Mac will move it. Shooting in Free adds one more waiting
    Condition tile.
  - The Mac's quick picture replaces the phone's frame once it has loaded.
  - If the camera reports a failure, the shot comes back and the phone says "Not taken. Try again.". If there is no
    report within 8 s, the shot comes back silently.
- **The phone's prediction file** gains two shutter cases (26 `capture_on_current_shot`, 27 `capture_in_free`), recorded
  from the Mac's routes. The phone's prediction matches both.

## Tests → criterion rows
| Row | Test | Shape |
|---|---|---|
| C1(a) | suite `cr14_quick_picture::cr14_c1a_the_newest_live_frame_is_kept_at_a_camera_body_exposure` | file bytes == J; one `quick.kept exposure= seq= age_ms=0 bytes=` line |
| C1(b) | `cr14_c1b_no_live_picture_keeps_nothing_and_binds_as_without_it` | no file; one `quick.none … no_live`; `current_shot.bound` line |
| C1(c) | `cr14_c1c_a_stale_frame_is_not_kept` | clock + 2 001 ms; no file; `reason=stale` |
| C2(a) | `cr14_c2a_the_phone_sees_and_fetches_the_quick_picture_of_a_shot_on_its_way` | `incoming` true, `quick` exactly `{exposure_id, v}`; route 200, bytes J, `private, max-age=31536000, immutable` |
| C2(b) | `cr14_c2b_the_mac_view_lists_the_shutter_on_its_way_with_its_quick_picture` | `incoming` equals the one `IncomingShot` (templated B; untemplated `None`) |
| C3(a) | `cr14_c3a_the_arrived_photo_shows_its_quick_picture_before_the_embedded_jpeg` | `PhoneImage.quick` true; preview route bytes J; `for_photo` = the file; original set and not served |
| C3(b) | `cr14_c3b_the_photo_takes_the_quick_frame_and_can_be_framed` | frame 1024 × 680, source camera; composition given |
| C4(a) | `cr14_c4a_a_crop_made_on_the_quick_picture_is_the_real_photos_crop` | origin user, ok, frame 2400 × 1600, centre ±0.001, pixel ratio ±0.001; adjusted served; quick false; file gone; `quick.dropped … preview` |
| C4(b) | `cr14_c4b_a_crop_on_the_quick_picture_of_an_upright_photo_asks_to_reframe` | `needs_review` |
| C5(a) | `cr14_c5a_a_file_that_never_comes_takes_its_quick_picture_with_it` | file + row gone; `never_came`; no exposure id in `GET /session` |
| C5(b) | `cr14_c5b_a_photo_capture_one_never_rendered_loses_its_quick_picture_after_a_day` | gone at restart; `expired`; embedded JPEG served; quick false |
| C6(a) | `cr14_c6a_an_older_database_gets_the_table_at_the_next_start` | table back; file + row of the new exposure |
| C6(b) | `cr14_c6b_a_retake_while_the_quick_picture_shows_denies_as_today` | Deleted; file gone after the preview |
| C7(a) | Vitest `features/workspace/__tests__/cr14_quick_picture.test.tsx::cr14_c7a_…` | container B `<img>` "asset:/q/51.jpg" + `.photo-wait[data-over]`; A none |
| C7(b) | `cr14_c7b_…` | `.photo-wait` without `data-over`, no `<img>` |
| C7(c) | `cr14_c7c_…` | last Main tile "asset:/q/51.jpg" + `[data-over]` |
| C8(a) | `cr14_c8a_…` | tile and stage src "asset:/q/51.jpg" (not "/o.jpg"); each `[data-over]` |
| C8(b) | `cr14_c8b_…` | tile "asset:/t.jpg", stage adjusted visible after load; no `.photo-wait` |
| C9(a) | `cr14_c9a_…` | CSS: pointer-events none, base token luminance ≤ 0.65, band gradient through a token ≥ 0.85, infinite 1.2–1.6 s, `[data-over]` transparent, reduced-motion stops the band |
| C10(a) | Vitest `phone/__tests__/cr14_quick_picture.test.tsx::cr14_c10a_…` | dock and Preview strip: `<img>` `/api/phone/v1/exposures/51/quick?pair=T&v=q1` + `[data-over]` |
| C10(b) | `cr14_c10b_…` | after `load` both dock tile and Preview picture keep `[data-over]` |
| C10(c) | `cr14_c10c_…` | after the p2 `load`, no `.ph-photo-wait` on either |
| C11(a) | `cr14_c11a_…` | A shows "blob:frame-1" + `[data-over]`; current C; one `POST /capture` `{session_id: 7}` |
| C11(b) | `cr14_c11b_…` | A waiting without `data-over`, no `<img>`; current C; no object URL made |
| C11(c) | `cr14_c11c_…` | A's markup as before; current A; toast "Not taken. Try again." |
| C11(d) | `cr14_c11d_…` | A src = quick URL; nothing revoked before `load`, `["blob:frame-1"]` after; current = the Mac's (Free) |
| C12(a) | `cr14_c12a_…` | Reframe enabled; Done → exactly one `/photos/201/composition` |
| C13(a) | `cr14_c13a_…` | `[data-over]` transparent + pointer-events none; band rule exactly SW3's |
| C14(a) | suite `cr13_prediction_cases::cr13_c4a_the_case_file_is_what_the_mac_answers` | 27 cases, equal to the committed file |
| C14(b) | Vitest `cr13_predict.test.ts::cr14_c14b_capture_{capture_on_current_shot, capture_in_free}` | owned fields + `incoming` equal the Mac's |

No test without a row. Unit tests: none (no core mechanisms listed).

## Assumptions
1. A photo finds its quick picture through its delivery: the delivery whose `final_path` is the photo's file, then that
   delivery's `exposure_id`. No column was added to photos.
2. The sweep runs inside `exposure_observed`, under the ledger's lock, just before `keep`. "At start" means at each
   ledger bind; the app's start is one.
3. The binding's events are held until the quick picture's row is written. So the phone's and the Mac's first read
   after the "session changed" event already shows the quick picture. It is still one event.
4. `keep(exposure_id, frame, created_at)` decides QP1's cases itself: no frame, or a stale frame.
5. The drop runs after every committed Capture One preview of the RAW, for each of its photos, Deleted ones included
   (needed for C6(b)). After the first time it finds nothing to drop.
6. `TemplateView.incoming` lists every shutter on its way, in slot order. The Mac draws an entry only on an empty
   container.
7. The Mac has no white design token. The Mac's sweep therefore uses `--color-accent-600` (#484848) as its base and
   `--color-bg` (#f3f2f2, the Mac's white ground) as its band. In the dark theme the two invert (a light tile with a dark
   band). If the owner wants the phone's exact grey and white, two new tokens are needed.
8. The Mac shows a Free shutter's waiting tile at the end of Condition in a templated session (QP3). The folded strip
   shows only photos.
9. The Mac's large view keeps the quick picture under Capture One's picture until that picture has loaded. So the camera
   JPEG never flashes in between.
10. The phone keeps its last frame until the next one is drawn. The frame is shown in the waiting tile's own `<img>`. Its
    object URL is revoked once the Mac's picture has loaded, or when the tile stops waiting.
11. The capture's HTTP answer only means the Mac accepted it. The camera's `capture` message ends it. An answer without
    `capture_id` (an older Mac) ends like any other action.
12. On the phone, the sweep over a quick picture begins after that picture's first `load`. Before that, SW2's opaque
    download placeholder shows.
13. CR13 carry-overs:
    - (1) Checked: the direct camera's capture sends the command and answers at once, so the phone's turn stays short.
      Nothing was changed.
    - (2) Applied: a reframe save the view already holds no longer adds 1 to the revision again.
    - (3) Applied: case 23 `compose_reset` now resets a non-default framing.

## Deviations
These are construction-only edits under §3's Perimeter rule.
- **Required by the generated types:** 19 TS photo fixtures gain `quick_preview_path: null`, and 4 TemplateView
  fixtures gain `incoming: []`. Production `remotePhotos.ts` gains `quick_preview_path: null`.
- **Exact table list:** `p01_storage_identity.rs` gains `quick_pictures`.
- **Needed by declared changes, outside the Files lists:**
  - `crates/core/src/domain/session.rs` and `services/sessions.rs` (`SessionView.quick_previews`, which feeds
    `PhotoResponse.quick_preview_path`)
  - `crates/integrations/src/lib.rs` (`PreviewService.quick`)
  - `crates/core/src/services/current_shot.rs` (`ShotPlan.holds`)
  - `apps/desktop/src/features/workspace/PhotoPanel.tsx` (passes the incoming entries to `PhotoGrid`)
- **`TemplateView {` literals:** one, in production (`template_placement.rs`). There are no test literals.
- **Changed earlier test:** `lv3_main.test.tsx::lv3_c14f`, renamed `…_never_asks_to_advance`. Under QP7 the shutter now
  shows the advance at once ("Free shot"). It still asserts that no `/current` is posted.
- **C2(b)** calls `template_placement::session_view_at(store, a.clock.now_ms(), s)`. `session_view` reads the system
  clock, while the fixture's clock starts at 0.
- **C3(a)** stores the embedded-JPEG job's outcome with `set_original_preview`, because the fixture's RAW is not a real
  ARW.
- **Listed but not edited:** `Preview.tsx`, `PhotoDrawer.tsx` and `helpers.ts`. `PhotoImage` and the unchanged
  `canReframe` already cover them.

## Files changed
**U1** (`cb357e23`):
- Rust:
  - `crates/core/src/{domain/camera.rs, domain/session.rs, domain/template.rs, ports/store.rs}`
  - `crates/core/src/services/{arrival.rs, camera_ledger.rs, current_shot.rs, mod.rs, phone_view.rs, previews.rs,
    quick_pictures.rs (new), sessions.rs, template_placement.rs}`
  - `crates/infra/src/{paths.rs, sqlite/ensure.rs, sqlite/store.rs}`
  - `crates/integrations/src/{camera/runtime.rs, lib.rs, phone/routes.rs}`
  - `apps/desktop/src-tauri/src/commands/{sessions.rs, templates.rs}`
- Generated bindings: `apps/desktop/src/services/bindings.ts`.
- Suite tests: `crates/testkit/tests/suite/{cr14_quick_picture.rs (new), main.rs, cr13_prediction_cases.rs,
  p01_storage_identity.rs}`.
- Case file: `apps/desktop/src/phone/__tests__/fixtures/prediction_cases.json`.
- TS fixtures:
  - `apps/desktop/src/features/compose/__tests__/harness.tsx`
  - `features/form/__tests__/{cr3_fixture.ts, p11_form_ui.test.tsx}`
  - `features/search/__tests__/{a12_search_window, a13_search_placement, a14_selection_bar, a15_keep_selection,
    a18_search_tabs}.test.tsx`
  - `features/shell/__tests__/p19_navigation.test.tsx`
  - `features/workspace/__tests__/{cr8_rule_in_use, p08_workspace_ui, p19_drop, p20_drop_continuity,
    p22_workspace_tidy, p26_double_drag, p66_approve_on_arrival_ui, t2_template_containers, t3_template_warning,
    t4_template_shift}.test.tsx`
  - `features/workspace/remote/remotePhotos.ts` (production, the one non-test file here)
- Guide: `docs/guide/{02_architecture.md, 04_change_impact.md, 05_working.md}`.

**U2** (`e2d0d641`):
- Mac UI: `apps/desktop/src/features/workspace/{ContainerGrid.tsx, PhotoGrid.tsx, PhotoPanel.tsx, PhotoTile.tsx,
  StageImage.tsx, workspace.css}`.
- Tests: `features/workspace/__tests__/cr14_quick_picture.test.tsx` (new).
- Guide: `docs/guide/{01_product.md, 02_architecture.md}`.

**U3** (`4da326a7`):
- Phone: `apps/desktop/src/phone/{PhoneApp.tsx, api.ts, predict.ts, state.ts, phone.css}` and
  `components/{Dock.tsx, LiveCanvas.tsx, PhotoImage.tsx}`.
- Tests: `__tests__/{cr14_quick_picture.test.tsx (new), cr13_predict.test.ts, lv3_main.test.tsx}`.
- Case file: `__tests__/fixtures/prediction_cases.json`.
- Suite: `crates/testkit/tests/suite/cr13_prediction_cases.rs`.
- Guide: `docs/guide/{01_product.md, 02_architecture.md, 04_change_impact.md, 05_working.md}`.

**Close** (final checkpoint):
- `docs/implementation/plans/CR14_quick_picture.md` (the Tracker line and the Review log)
- this handoff

No mutation probes: the regime is off (flow §4). No architecture graph in this project.

## Checkpoint SHA
U1 `cb357e23` · U2 `e2d0d641` · U3 `4da326a7` · close: the commit that adds this file. The tree was clean after U3.

## Stamp
The closing gate ran once, at the end, on tree `4da326a7`, one command at a time:
1. `cd apps/desktop && npm run build`: built.
2. `cargo test --workspace`: exit 0. The suite program ran 1847 passed, 0 failed; every other test binary was green.
3. `cargo clippy --workspace --all-targets -- -D warnings`: exit 0.
4. `cargo fmt --all -- --check`: exit 0.
5. `tools/sidecar/build.sh --stub --test`: exit 0, 2/2 passed.
6. `cd apps/desktop && npm run typecheck`: exit 0.
7. `npm test`: 203 files, 1510 passed.

There were no pre-existing failures and no failure-ID delta.

## Manual try-out
Build the app from this branch for the work Mac, with the camera helper built with `--sdk`. Use a real session, over
wireless.
1. **From the phone.** Hold for live, frame and press the shutter. The shot shows the picture you just saw at once,
   with the sweep over it, and the next shot is current straight away. About 6–13 s later Capture One's picture replaces
   it and the sweep stops.
2. **From the camera body.** Press the camera's own shutter. Within about a second the shot shows the quick picture on
   the phone and on the Mac: in the container, in the grid, and in the large view when you open it.
3. **Crop on the quick picture.** A few seconds after the shutter the photo can be opened. Open Reframe on the phone (or
   compose on the Mac), crop and press Done. When Capture One's picture arrives, the crop is the same.
4. **Camera upright.** Take one with the camera held upright and crop it on the quick picture. When Capture One's picture
   arrives the photo asks to "Re-frame".
5. **No live picture.** Shoot with live view off, or with the camera on Capture One's tether. The shot shows the sweep,
   then the photo, as before.
6. **A shot that never arrives.** Fire, then cancel the transfer on the camera. The quick picture stays as "on its way".
   The "taken but not received" notice shows after a minute, and the tile goes after five minutes.
7. **Dark quick pictures.** Look at the first quick pictures. If any is dark (the camera blanks its live view at the
   shutter), say so. Bring back that day's log:
   `~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log`. Each `quick.kept … age_ms=` line
   gives the frame's age.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
