---
plan: corrections
role: plan
round: 5
date: 2026-11-29
---
# Plan one more milestone of the corrections track: CR7 — simplified live view, double-tap back to basic, moving a template shot's frame (book changelog D24, D25 first part)

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-corrections` (git worktree, branch
`feature/corrections`; never touch the `main` checkout, `STATUS.md` or other tracks' files).

## Context
CR1–CR6 are APPROVED (`docs/implementation/STATUS_corrections.md`). The owner tried the phone again and decided three
things, recorded in the book:
- **10J LV-D22** (`docs/intention/book/10J_live_preview.md`, decision table) and changelog **D24**
  (`docs/intention/book/16_changelog.md`): (1) a **simplified view** setting on the phone; (2) a **double-tap returns
  to basic** and resets the template opacity to 35 %.
- **10G §3 "Frame position"** (`docs/intention/book/10G_shooting_templates.md`, the paragraph before §4) and changelog
  **D25**: a container's zoom-in crop can be **moved**, not only centred.
10G **§11 Property rules** (same D25) is **not** in CR7: it is planned separately later (do not plan it, but do not
choose a frame-position shape that a rule could not override per shot: a rule will change "split, shape, zoom, frame
position" of a shot as differences, §11 rule 2).

Authorities: 10J (LV-D15 gestures, LV-D21 (7) guides on live, MC-LV2 demand), `docs/implementation/master_plan_live.md`
(PH6 shot ratio/zoom on the phone, the phone session view), 10G §2–§4 and 10D MC-27 (the composition, rect rules),
this track's `master_plan_corrections.md` (§3 Perimeter rule; CR6 contracts PB/RV for the playout and the reticle).
Process: `docs/process/flow.md` §10, §4, §7A.

## What is there today (verify each before writing rows)
- **Live screen text** (`apps/desktop/src/phone/components/Stage.tsx` ~:225–260): mode pill (`modeLabel`, `state.ts`
  ~:230), exposure label (`exposureText`), split pills "Left · 1:1"/"Right · 1:1", AF LOCKED chip with ×, the reticle
  (`state.focus`, shown while `live`), `OverlayBar` with label "TEMPLATE" while sliding, the camera notice
  (`cameraNotice`), `LiveGuides`. The Preview shows a top row while holding live (`Preview.tsx` ~:326). The guides
  choice lives in the Item drawer (`ItemDrawer.tsx` `guides`/`onGuides`, `PhoneApp.tsx` `liveGuides`/`chooseGuides`):
  find out how it is remembered and remember the simplified-view setting the same way (on the phone).
- **Gestures** (`Stage.tsx` `down/move/up`, `gestures.ts` `touchMode`, `isDoubleTap`, `overlayValue`; `state.ts`
  `DEFAULT_OVERLAY = 35`, actions `hold`, `lock`, `overlay`): a touch while unlocked is a hold (live shows), a sideways
  slide sets `state.overlay` (kept for every later hold and lock); a double-tap is detected only while locked
  (unlocks; a single tap focuses after `TAP_FOCUS_MS`). The template layer's opacity is `overlay/100` while live shows,
  else 1.
- **Zoom** today: `crates/core/src/domain/template.rs` `Presets { split, shape, zoom }`; `mechanisms/template.rs`
  `zoomed` (centred), `preset_values`; `services/templates.rs` validation (`zoom > 80`); `services/template_placement.rs`
  (`pending_zoom`, `template_frame_unknown`, frame applied when the frame size becomes known,
  `crates/infra/src/sqlite/store.rs` ~:360–380); container columns read at `store.rs` ~:170 (`split, shape, zoom`);
  additive columns are added by `crates/infra/src/sqlite/ensure.rs` (no version bump). Phone: the shot's `zoom` in the
  session view → `zoomScale` → `LiveCanvas`/`TemplateLayer` `scale` (centred), `tapToFrame(at, size, frame, zoom)` for
  focus. Mac: the template editor card shows "the crop the presets give it" (find the component under
  `apps/desktop/src/` for Settings → Shooting templates) and the session view's empty containers.

## What CR7 builds
**U1 — Simplified view (LV-D22 (1)).** On/off in the ⋯ (Item) drawer beside the guides; remembered on the phone; off
by default (the screen as today). On: wherever live is shown (live screen, split shot, holding live in the Preview) no
text on the picture (no mode pill, exposure, split labels, AF LOCKED chip); stays: picture, active guides, split centre
line, the opacity bar with its percentage only while sliding (state whether "TEMPLATE" text goes; smallest reading:
the percentage stays, the word goes), the camera notice only while it lasts, the focus reticle only until the camera
reports focus (then it disappears). Without the AF LOCKED chip its × is gone, and double-tap now means "basic"
(U2): choose the smallest sound way to clear focus in simplified view (e.g. a new tap replaces the focus; a "Clear
focus" action elsewhere) and state it. Nothing else on the screen changes (dock, control bar).
**U2 — Double-tap back to basic (LV-D22 (2)).** On the live screen a double-tap, locked or unlocked, sets the overlay
to `DEFAULT_OVERLAY` and returns to template-full-opacity with live only while holding; while locked it also unlocks
(as today, same haptic). Unlocked, the two taps are two short holds today: the double-tap must not leave live showing
or start a lock/overlay slide, and a single tap unlocked still does nothing new. Decide whether the Preview's live
hold gets the same double-tap (smallest reading: the live screen only; say so).
**U3 — Frame position (10G §3).** A container's preset gains a crop position (the zoomed crop's place inside the
default rect; centred when absent; clamped inside the picture; meaningless at zoom 0). Stored additively (ensure.rs,
no numbered migration: the owner keeps older zips as fallbacks that must still open the data). Set by dragging the crop
on the template editor card; saved on every change (10G §3). The photo that fills the container gets the moved crop
(both `preset_values` and the pending-frame path); the phone's session view carries it, and the template picture, the
live picture and tap-to-focus use it (the phone shows the same crop the photo will get). A template from before is
unchanged (centred). Back to template re-applies the moved crop.

## Constraints
- **One milestone**, id `CR7_simple_view_and_frame_position`, `depends_on: [CR6_right_shot_and_smooth_live]`,
  `difficulty: medium`, projection off, three units in the order above, ≤ 8 criteria each. Implementer: Claude
  (`PSM_IMPLEMENTER=claude`).
- Behaviour tests at boundaries (vitest for the phone with the existing fakes; testkit suite for placement and the
  template service; a migration row that an old database opens and gets centred crops). No camera, phone or network.
- Format as `plans/CR6_right_shot_and_smooth_live.md`. Manual try-out in owner words: on the phone, simplified view
  on/off in normal and split shots, focus point disappearing once focused, opacity slide then double-tap (locked and
  unlocked); on the Mac, drag a shot's crop in Settings → Shooting templates, shoot it, check the photo's crop and the
  phone's live crop.
- Guide updates (flow §7A): `02_architecture.md` (template presets, phone live screen), `01_product.md` if it lists the
  phone's live screen or templates, `04_change_impact.md` if a coupling changes (presets ↔ phone session view ↔
  placement). Amend master plan contracts (a short one for simplified view + basic double-tap, one for the frame
  position in presets/placement/phone).

## Write
- `docs/implementation/plans/CR7_simple_view_and_frame_position.md`; append it to
  `docs/implementation/phases_corrections.txt`; amend `docs/implementation/master_plan_corrections.md` (names,
  contracts, tracker, sequencing).
- Handoff `docs/implementation/handoffs/reviewer/handoff_corrections_plan_r5.md` (as r4), the milestone in plain
  words, `⚠ OWNER DECISIONS REQUIRED (n)` only for a real gap.
Commit nothing. Change no code. Do not edit the book.
