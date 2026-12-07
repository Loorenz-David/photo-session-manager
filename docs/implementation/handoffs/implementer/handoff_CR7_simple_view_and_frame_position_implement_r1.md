---
plan: CR7_simple_view_and_frame_position
role: implement
round: 1
state: DONE
date: 2026-11-29
actor: claude-opus-5.5 (PSM_IMPLEMENTER=claude)
---
# CR7 — implement r1 handoff

**Gate:** intention RATIFIED; `CR6_right_shot_and_smooth_live` Tracker APPROVED; CR7 was NOT_STARTED. Passed.

## What was built
- **Simplified view (U1).** On the phone, ⋯ (Item) drawer → **Simplified view** Off / On, below Guides. It is off the
  first time and remembered on the phone (`localStorage['psm.phone.simpleView']` = `"on"` / `"off"`; anything else reads
  off). When it is on, the live screen draws no text on the picture: no mode pill, exposure readout, Left/Right split
  labels, AF LOCKED chip (so no ×), and no "TEMPLATE · <name>" label on the template picture. What stays: the picture, the
  guides, the split's centre line, the lock control and flash, the opacity bar with only its percentage (`42%`) while a
  finger slides, the camera notice while the problem lasts, and the focus circle until the camera reports focus (a new tap
  shows it again at the new point). The Preview's hold shows no TEMPLATE pill, and its bar shows only the percentage. With
  the setting off, everything looks as before.
- **Double-tap back to basic (U2).** On the live screen a double-tap (two taps < 300 ms and < 50 px apart, unchanged
  rule) resets the template opacity to 35 % and buzzes once, locked or not. While locked it also unlocks, with the same
  animation as before. Unlocked, the two taps are short holds, so the template shows at full opacity afterwards. A single
  tap does nothing new, a slide's release never counts as a tap, and a single locked tap still focuses after 260 ms.
- **Frame position (U3).** A template shot's zoomed crop now has a position (`frame_position {x, y}`, % of the room the
  zoom leaves, centred = 50/50 by default):
  - **Editor card.** In Settings → Shooting templates, a zoomed crop can be dragged. The crop and the result pictures
    follow at once, and one save goes out at release. A drag never opens Replace photo; a plain click still does. At zoom
    0 nothing moves.
  - **Storage.** It is kept in two new columns on every open (`ensure_template_columns`; no numbered migration). An older
    database opens with every crop centred.
  - **The filling photo.** It gets the moved crop on arrival when its frame is known, when the frame arrives later
    (pending path), after Back to template, and on redo after a frame arrived.
  - **The phone.** The session view carries `frame_position`. The template picture and the live picture use it as
    their `transform-origin`, and tap-to-focus undoes the zoom about the same point.

## Tests → criterion rows
| Row | Test |
|---|---|
| CR7·C1(a) | `apps/desktop/src/phone/__tests__/cr7_simple_view.test.tsx` `cr7_c1a_the_item_drawer_switches_the_simplified_view_and_keeps_it` |
| CR7·C1(b) | same file `cr7_c1b_a_stored_on_is_the_simplified_view_at_start` |
| CR7·C1(c) | `cr7_c1c_any_other_stored_value_is_off` |
| CR7·C2(a) | `cr7_c2a_no_mode_pill_exposure_or_af_chip_while_locked_and_focused` |
| CR7·C2(b) | `cr7_c2b_a_split_shot_keeps_its_line_and_the_guides_but_not_its_labels` |
| CR7·C2(c) | `cr7_c2c_free_shot_shows_live_without_its_label` |
| CR7·C3(a) | `cr7_c3a_the_overlay_bar_shows_only_its_percentage_while_sliding` |
| CR7·C3(b) | `cr7_c3b_the_camera_notice_shows_only_while_it_lasts` |
| CR7·C3(c) | `cr7_c3c_the_focus_point_shows_until_the_camera_reports_focus` |
| CR7·C3(d) | `cr7_c3d_the_previews_hold_shows_no_pill_and_only_the_percentage` |
| CR7·C4(a) | `apps/desktop/src/phone/__tests__/cr7_basic_double_tap.test.tsx` `cr7_c4a_a_double_tap_while_locked_unlocks_and_resets_the_opacity` |
| CR7·C4(b) | `cr7_c4b_a_double_tap_while_not_locked_shows_the_template_and_resets_the_opacity` |
| CR7·C5(a) | `cr7_c5a_a_single_unlocked_tap_does_nothing_new` |
| CR7·C5(b) | `cr7_c5b_300_ms_between_the_releases_is_not_a_double_tap` |
| CR7·C5(c) | `cr7_c5c_50_px_apart_is_not_a_double_tap` |
| CR7·C5(d) | `cr7_c5d_a_slides_release_is_not_a_tap` |
| CR7·C6(a) | `crates/testkit/tests/suite/cr7_frame_position.rs` `cr7_c6a_the_frame_position_is_stored_and_read_back_after_a_reopen` |
| CR7·C6(b) | `cr7_c6b_an_x_above_100_is_refused` |
| CR7·C6(c) | `cr7_c6c_a_y_above_100_is_refused` |
| CR7·C7(a) | `cr7_c7a_the_pending_frame_path_applies_the_moved_crop` |
| CR7·C7(b) | `cr7_c7b_back_to_template_reapplies_the_moved_crop` |
| CR7·C7(c) | `cr7_c7c_redo_after_a_frame_arrival_reapplies_the_recorded_position` |
| CR7·C8(a) | `cr7_c8a_an_older_database_reads_centred` |
| CR7·C9(a) | `cr7_c9a_the_phone_session_view_carries_each_shots_frame_position` |
| CR7·C10(a) | `apps/desktop/src/phone/__tests__/cr7_frame_position.test.tsx` `cr7_c10a_the_template_and_live_pictures_are_cut_to_the_moved_crop` |
| CR7·C10(b) | same file `cr7_c10b_a_tap_to_focus_lands_where_it_was_tapped_in_the_moved_crop` |
| CR7·C11(a) | `apps/desktop/src/features/settings/__tests__/cr7_frame_position.test.tsx` `cr7_c11a_a_drag_moves_the_crop_saves_once_and_never_opens_replace` |
| CR7·C11(b) | `cr7_c11b_the_drag_maps_pixels_to_percent_of_the_room` |
| CR7·C11(c) | `cr7_c11c_a_zoom_of_0_has_nothing_to_move` |
| CR7·C11(d) | `cr7_c11d_the_card_and_preset_rect_draw_the_moved_crop` |

Core mechanisms: `zoomed(rect, zoom, at)`. The inline `t2_c2b` / `t2_c2c` stay green with `FramePosition::CENTRE`, and
`presetRect` is covered in C11(d).

## Assumptions
1. **The template picture's name label goes too in simplified view.** `TemplateLayer` draws "TEMPLATE · <name>" on the
   picture. The plan's survey missed it ("the live screen's text is all in `Stage.tsx`"), but LV-D22 says "no text on
   the picture" and Invariant SV says no text except a camera problem and the sliding percentage. So `TemplateLayer`
   gains `labelled` (Stage passes `!simple`), and C2(a) also asserts the label is absent. With the setting off it shows
   as before.
2. **"Shot B" in the phone fixtures means the current shot.** The `chairSession` fixture's current shot is A
   (`shots[1]`), not B. The rows that change "shot B" (C2(b) split/ratio 2, C10 zoom/frame position) change the current
   shot, which is the one the live screen shows.
3. **Reopen = `TestApp::kill_and_restart`.** C6(a) and C8(a) reopen through `TestApp::kill_and_restart`
   (`App::open_with_adapter` on the same paths), not a second bare `App::open_with`. It is the same open path
   (`ensure_*` on open), and C8 can then call `frame` through the reopened app.
4. **Clippy's argument limit.** `template_frame_unknown` keeps the registry's signature
   (`zoom: Option<u8>, position: Option<FramePosition>`) with `#[allow(clippy::too_many_arguments)]` on the trait
   method, as 20 other places in the repo do. The delegated alternative was a small struct.
5. **Drag details (delegated).**
   - The drag starts on the crop only, and only while `zoom > 0`.
   - The threshold is 3 px.
   - The saved % is `Math.round`, clamped 0–100.
   - `cropOrigin` does not round.
   - The draft position stays shown until the stored template is replaced (saved, or read again after a failure).
   - The click a browser sends after a drag is stopped on the crop. C11(a) fires that click explicitly, so "never
     opens Replace" is tested.
6. **Simplified view.** `Stage` drops the whole `.ph-top-row` when simplified. The choice buzzes `HAPTIC.select`, the
   same as Guides.
7. **Basic, unlocked.** It clears the pending focus timer either way (harmless; there is none when unlocked).

## Deviations
- `apps/desktop/src/features/workspace/__tests__/t2_template_containers.test.tsx`: construction-only. Its container
  fixture gains `frame_position: {x: 50, y: 50}` (rule (b): it failed the typecheck only because of the new `Presets`
  field). It is not in the plan's list.
- `apps/desktop/src/styles/globals.css`: two rules, `.preset-crop[data-movable]` (cursor `move`, `touch-action: none`)
  and `.preset-crop[data-dragging]` (no transition while dragging, so the crop follows the pointer at once, FP5).
- `apps/desktop/src/phone/components/TemplateLayer.tsx` is edited in U1 too (`labelled`, Assumption 1), not only in U3.
- No earlier test changed in behaviour. No existing test tapped twice unlocked within 300 ms / 50 px expecting the
  overlay kept.

## Files changed
**U1** (`48546a27`):
- `apps/desktop/src/phone/{state.ts, PhoneApp.tsx}`
- `apps/desktop/src/phone/components/{ItemDrawer.tsx, Stage.tsx, OverlayBar.tsx, Preview.tsx, TemplateLayer.tsx}`
- `apps/desktop/src/phone/__tests__/cr7_simple_view.test.tsx` (new)
- `docs/guide/{01_product.md, 02_architecture.md}`

**U2** (`87a87faf`):
- `apps/desktop/src/phone/components/Stage.tsx`
- `apps/desktop/src/phone/__tests__/cr7_basic_double_tap.test.tsx` (new)
- `docs/guide/{01_product.md, 02_architecture.md}`

**U3** (`e648d8ba`):
- Core: `crates/core/src/{domain/template.rs, mechanisms/template.rs, ports/store.rs, services/history.rs,
  services/phone_view.rs, services/template_placement.rs, services/templates.rs}`
- Infra: `crates/infra/src/sqlite/{ensure.rs, store.rs}`
- Desktop: `apps/desktop/src-tauri/src/commands/templates.rs`, `apps/desktop/src/services/bindings.ts` (regenerated)
- Mac TS: `apps/desktop/src/services/templates.ts`, `apps/desktop/src/features/settings/{PresetPreview.tsx,
  TemplatesSection.tsx}`, `apps/desktop/src/styles/globals.css`
- Phone TS: `apps/desktop/src/phone/{api.ts, geometry.ts}`, `apps/desktop/src/phone/components/{TemplateLayer.tsx,
  LiveCanvas.tsx, Stage.tsx}`
- New tests: `crates/testkit/tests/suite/cr7_frame_position.rs` (+ `mod` in `suite/main.rs`),
  `apps/desktop/src/phone/__tests__/cr7_frame_position.test.tsx`,
  `apps/desktop/src/features/settings/__tests__/cr7_frame_position.test.tsx`
- Construction-only test edits:
  - `crates/testkit/tests/suite/{lv2_phone_http, lv2_current_shot, lv2_phone_ops, t1_templates, t2_template_placement,
    t3_template_hand, t4_template_retake_shift}.rs`: 15 `Presets` literals and their imports.
  - `p01_storage_identity.rs`: four columns, with a comment naming `ensure_template_columns`.
  - `apps/desktop/src/features/settings/__tests__/t1_templates_editor.test.tsx`.
  - `apps/desktop/src/features/workspace/__tests__/{t2_template_containers, t3_template_warning,
    t4_template_shift}.test.tsx`.
  - `apps/desktop/src/phone/__tests__/{helpers.ts, lv3_main.test.tsx}`.
- Guide: `docs/guide/{01_product.md, 02_architecture.md, 04_change_impact.md}`

**Close** (the final checkpoint commit): the plan's Tracker line and Review log, and this handoff.

No archgraph or other tool-recorded state.

## Checkpoint SHA
In order:
1. U1 `48546a27`
2. U2 `87a87faf`
3. U3 `e648d8ba`
4. Close: the `CHECKPOINT (not approved): CR7 close` commit that contains this file.

## Stamp
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | built |
| `cargo test --workspace` | exit 0; suite 1723 passed (others: core 192, desktop 133, research 379, …), 0 failed |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | clean |
| `tools/sidecar/build.sh --stub --test` | 2/2 passed |
| `cd apps/desktop && npm run typecheck` | clean |
| `npm test` | 186 files, 1366 tests passed |

No pre-existing failures.

Unit commands run while working:
- `npx vitest run src/phone`: 317 tests after U1, 323 after U2.
- `npx vitest run src/phone src/features/settings src/features/workspace`: 577.
- The U3 suite stems: 175, green after the p01 list fix.
- `cargo test -p psm-core --lib template::`: 5.
- `export_bindings`.
- Per-crate clippy.

## Manual try-out
1. **Simplified view.** Phone → ⋯ → **Simplified view** → On.
   - Hold for live, lock it, and look at a split shot: only the picture, your guides and the centre line remain.
   - Slide sideways: only "NN%" shows while the finger moves.
   - Turn the camera off: "Camera not connected" shows only while it lasts.
   - Switch it Off: the screen is as before.
   - Reload the phone page: your choice is kept.
2. **Focus point.** In Simplified view, lock live and tap: the circle shows until the camera has focused, then goes.
   Tap elsewhere: it shows there again until focused.
3. **Double-tap.** Slide the opacity to about 70 %.
   - Double-tap, unlocked: the template shows fully, and the next hold shows it at 35 %.
   - Lock, slide, then double-tap: live unlocks and the opacity is 35 %.
   - A single tap changes nothing.
4. **Crop.** Mac → Settings → Shooting templates. Zoom a shot to about 30 % and drag its crop on the card.
   - The result follows.
   - Quit and reopen: the crop stays.
   - A plain click on the picture still offers Replace photo.
5. **Photo and phone.** Shoot that shot from an item of that type.
   - The phone's template and live picture show the moved crop.
   - A tap to focus lands where you tapped.
   - The arriving photo is cropped where you dragged, also after Back to template.
   - Untouched templates stay centred.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
