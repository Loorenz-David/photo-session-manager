---
phase: CR7_simple_view_and_frame_position
title: A simplified live view, a double-tap back to basic, and a template shot's crop that can be moved — on the phone a Simplified view setting (⋯ drawer, remembered) leaves only the picture, the guides, the split line, the opacity percentage while sliding, a camera problem while it lasts and the focus point until focused; a double-tap on the live screen, locked or not, resets the template opacity to 35 % and goes back to the template with live only while holding; and in Settings → Shooting templates a zoomed crop can be dragged, so the photo that fills the shot gets the moved crop and the phone's template picture, live picture and tap-to-focus show the same crop
difficulty: medium
projection: no
depends_on: [CR6_right_shot_and_smooth_live]
blocked_on: none
---
# CR7 — Simplified live view, double-tap back to basic, moving a template shot's crop (changelog D24, D25 first part)

**Tracker:** APPROVED (2026-11-29, opus) — review r1 APPROVED_WITH_NOTES: perimeter = the handoff's declared files (U1 `48546a27`, U2 `87a87faf`, U3 `e648d8ba`, close `d9f58981`); Review mode green (Vitest phone+settings 470, typecheck, suite `cr7_frame_position:: t2_template_placement::` 29); all 30 rows have a boundary test that fails on a wrong outcome; assumptions within LV-D22/10G §3 and Delegated choices; H1–H8 hold; 2 backlog notes.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
Changelog **D24** (book 10J **LV-D22**) and the first part of **D25** (book 10G §3 "Frame position"):
(U1) **simplified view** (LV-D22 (1)): an on/off setting in the phone's ⋯ (Item) drawer beside Guides, remembered on
the phone, off by default. On: no text on the live picture (no mode pill, exposure readout, split labels, AF LOCKED
chip); what stays is the picture, the guides, the split's centre line, the opacity bar with its percentage only while
sliding, the camera notice only while it lasts, and the focus point only until the camera reports focus (§5 **SV**).
(U2) **double-tap back to basic** (LV-D22 (2)): on the live screen a double-tap, locked or not, resets the template
opacity to `DEFAULT_OVERLAY` (35 %) and returns to the template at full opacity with live only while holding; while
locked it also unlocks, as today (§5 **DT**).
(U3) **frame position** (10G §3, D25): a container's presets gain a crop position (`frame_position`, % of the room the
zoom leaves, centred by default). It is stored additively, set by dragging the crop on the template editor card, and
applied to the photo that fills the container (presets path and pending-frame path, also through undo/redo and Back
to template). The phone's session view carries it, and the template picture, the live picture and tap-to-focus use it
(§5 **FP**).
**Not here:** 10G §11 property rules (planned separately; FP's shape is a field of `Presets`, so a rule can change it
per shot as a difference, §11 rule 2); the Preview's own double-tap (it zooms, LV-D21 (5), unchanged); the dock and the
control bar; toasts; the Mac's session view (its empty containers show the example without a crop, unchanged); the
Template info window's text.

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 3 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR7·C<n>(<row>)`. Tests are named after their row (`cr7_c1a_<slug>`, Rust and TypeScript alike).
- **Open details:** read D24/D25 first, then `master_plan_corrections.md` §5 SV, DT, FP, then pick the smallest
  option. Record each under **Assumptions**.
- §3's Perimeter rule applies. It names the construction-only edits this plan expects.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR7_simple_view_and_frame_position.md`.
- **Implementer: Claude** (the orchestrator launches with `PSM_IMPLEMENTER=claude`). The plan sets no
  `implementer:` key.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Simplified view: the setting, what goes, what stays (SV; LV-D22 (1)) | 3 | 10 | yes (TypeScript phone, guide) |
| U2 | Double-tap back to basic, locked or not (DT; LV-D22 (2)) | 2 | 6 | yes (TypeScript phone, guide) |
| U3 | Frame position: presets, storage, placement, phone, editor card (FP; 10G §3) | 6 | 14 | yes (Rust core, infra, desktop commands; TypeScript Mac and phone; testkit; guide) |
| **Total** | | **11** | **30** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §3, **§4.8, §5 SV, DT, FP**, §8, §9.
- Changelog **D24, D25**.
- Book `10J`: LV-D15, LV-D16, **LV-D22**, LV-D21 (7).
- Book `10G`: §2, **§3 (Frame position)**, §4 rule 3, §6, and §11 rule 2 (only to see why FP is a preset field).
- Book `10D` MC-27 (rect fractions, default rect).
- `master_plan_live.md` §5: **PH6** (the phone session view's `zoom`), PH7, HB6 (tap to the frame point), PH10.
- `master_plan_templates.md` §5: **P8** (presets, `zoomed`, `pending_zoom`).
- Guide: `02_architecture.md` (§Shooting templates, §Phone app), `04_change_impact.md` (§Shooting templates, §The phone),
  `01_product.md` (Shooting template row, §The phone and the current shot).

## What planning found (verified in code)
- **The live screen's text** is all in `apps/desktop/src/phone/components/Stage.tsx` (`Stage`, lines 220–256):
  - the exposure label (`exposureText`, a `.ph-image-label` span while `showing`);
  - the split pills "Left · 1:1" / "Right · 1:1" beside the `split-line`;
  - the reticle, while `focus && live`;
  - the top row with the `mode-pill` (`modeLabel`, `state.ts:230`);
  - the `af-chip` "AF LOCKED" with its × (`aria-label="Clear focus"`). It shows whenever `focus.confirmed`, locked or
    not;
  - `OverlayBar` with `label="TEMPLATE"` while sliding (`OverlayBar.tsx`: text `"<label> <n>%"`);
  - the `camera-notice` (CR5 NH1);
  - `LiveGuides`.

  The dock, control bar and `Toast` are siblings in `PhoneApp.tsx`, not in `Stage`.
- **The Preview's hold shows the template, not live.** `Preview.tsx:310–329`: holding a template shot's photo lowers
  the photo's opacity to `overlay/100`, so the black-and-white example underneath shows through. The view shows the
  `preview-pill` "TEMPLATE", and `OverlayBar` with `label="PHOTO"` while sliding. Nothing in the Preview shows live
  frames. LV-D22's "holding live in the Preview" is read as **this hold**: simplified view removes its pill and the
  bar's word (SV4). The 01_product.md Book-pending row records this reading.
- **The guides choice** is kept with `readGuides`/`writeGuides` (`state.ts:49–63`). `localStorage` key
  `psm.phone.liveGuides`. A missing or unknown value falls back. A storage failure is ignored.
  `PhoneApp.tsx:380–385` holds it in `useState` and passes it to `Stage` and `ItemDrawer`. The simplified-view setting
  is remembered the same way: key `psm.phone.simpleView`.
- **Gestures today** (`Stage.tsx` `down/move/up`, lines 143–211):
  - Every touch while unlocked is a hold: `dispatch hold true`, `HAPTIC.hold`, then a new live demand.
  - `touchMode` decides a slide once per touch.
  - `up` returns early for a slide, and also `if (now.mode || !state.locked)`. So **a double-tap is detected only
    while locked**: it unlocks (`HAPTIC.unlock`) and cancels the pending focus. A single locked tap focuses after
    `TAP_FOCUS_MS` (260 ms).
  - `isDoubleTap` (`gestures.ts:45`): `< 300 ms` between the two releases and `< 50 px`, in image-local
    coordinates.
  - The overlay is `state.overlay`, kept until slid again. `DEFAULT_OVERLAY = 35` (`state.ts:66`). The template layer's
    opacity is `free ? 0 : showing ? overlay/100 : 1` (`Stage.tsx:228`).
- **Clearing focus today:**
  - the AF chip's × (`clearFocus` → `POST /focus/clear`, the camera's point goes back to the centre, card LV9);
  - a change of shot from the phone (`choose` → `clearFocus`, `PhoneApp.tsx:283`);
  - Retake (`:314`).

  A new tap while locked replaces the focus point: a new `/focus` request, and the earlier report is `superseded`
  (`PhoneApp.tsx:150–156`).
- **Zoom is centred everywhere**, and nothing can move it:
  - `Presets { split, shape, zoom: u8 }` (`domain/template.rs:5`; derives `Eq`).
  - `mechanisms/template.rs:25` `zoomed(rect, zoom)` (same centre).
  - `preset_values` (`:55`).
  - Validation (`services/templates.rs:152`): `zoom > 80` or shape `Free` is refused with `InvalidValue("preset is out
    of range")`.
  - Columns are read at `store.rs:168–191` (`split, shape, zoom`) and written at `store.rs:2077–2096`.
  - **The pending path is three sites:** placement writes `pending_zoom` when the frame is unknown
    (`template_placement.rs:294` → `StoreTx::template_frame_unknown`, `store.rs:1038–1054`); `adopt_frame_tx`
    applies and clears it (`store.rs:359–381`); and undo/redo's `restore_composition` re-applies a recorded
    `pending_zoom` when the frame has become known since (`services/history.rs:1244–1276`).
  - A frame marked by hand clears `pending_zoom` (`store.rs:1026–1029`).
- **Data.** Additive columns come from `crates/infra/src/sqlite/ensure.rs`, called on every open
  (`store.rs:60–61`). `p01_storage_identity.rs:487–515` lists the exact columns of `template_containers` and
  `photo_places`. A test builds an older database by `ALTER TABLE … DROP COLUMN` and reopens it
  (`p27_retire_shape_on_arrival.rs:345–360`, the bundled SQLite of `rusqlite 0.40`; reopen as `p05_capture_arrival.rs:435`
  `App::open_with`).
- **The phone shows the zoomed crop by CSS:**
  - `zoomScale(zoom)` (`geometry.ts:39`) is `transform: scale(s)` about the centre. `TemplateLayer.tsx:20` uses it on
    the example `<img>` and `LiveCanvas.tsx:69` on the `live-layer` canvas. Both pictures cover the viewport, which has
    the shot's ratio, so the cover crop is the default rect.
  - `tapToFrame(local, viewport, frame, zoom)` (`geometry.ts:47`) undoes the zoom about the centre (HB6).
  - The phone gets `zoom` from `PhoneShot` (`phone_view.rs:72–86`, filled at `:258`; TS `api.ts:85–97`).
  - With a position `p` (fractions), the crop is shown by the same `scale(s)` with `transform-origin: p.x·100% p.y·100%`.
    This is because scaling about the point O = p·V maps the crop's corner `p·(V − V/s)` to 0, and
    `o + s·(L − o) = 0 ⇔ o = s·L/(s − 1) = p·V`.
  - The tap is undone about the same O.
- **The editor card** is `features/settings/PresetPreview.tsx`:
  - `zoomedRect` and `presetRect` are the TS copy of `zoomed`/`preset_values`.
  - The `.preset-crop` box is drawn on the example and the result pictures are drawn from the same rect.
  - It is rendered **inside** the card's `template-replace` button (`TemplatesSection.tsx:111–114`). So a drag on the
    crop must not open Replace photo.
  - The zoom slider previews at once and saves once it rests (`useZoomDraft`, `ZOOM_SAVE_MS`).
  - The `Presets` TS type is in `services/templates.ts:7`. The DTOs `PresetsDto` and `PresetsInput` are in
    `src-tauri/src/commands/templates.rs:21–33`.
- **Older zips.** An older build opening a database with the new columns ignores them: every read names its columns.
  A container it inserts gets NULL, which reads as centred. A `photo_places` row it writes leaves the pending position
  stale, so FP3 reads the pending position only while `pending_zoom` is set (the older build clears that).

## Shared for all units
- **Phone (Vitest, U1–U3).**
  - `phoneEnv()` and `startPhone()` (`__tests__/helpers.ts`). `phoneEnv` clears `localStorage`; a test sets a stored
    value after `phoneEnv()` and before `startPhone()`.
  - Fixtures: `chairSession` (shot B current, ratio 1, viewport 390 × 390 at (0, 110)).
  - Pointer helpers `press`, `slide`, `lift`, `advance`.
  - Spies: `env.vibrate` (`buzzed` as `lv3_main.test.tsx:13`), `env.mac.posts('/focus')`, `env.socket().demands()`.
  - Frames: `frameBytes({seq, gen})` (a 1024 × 680 frame).
  - Socket texts: `{type: 'camera', status, live, reason, exposure}` and `{type: 'focus', focus_id, outcome, reason}`.
  - The drawer opens with the control bar's `Item` button (`aria-label="Item"`).
  - `lock()` and `tap()` as in `lv3_main.test.tsx:19–28`.
- **Rust (U3).**
  - `TestApp::with_camera()` and the T2/T3 helpers, copied into `cr7_frame_position.rs` as T3 copies them: `templates(a)`,
    `session`, `arrive`, `frame` (6000 × 4000, `adopt_frame`), `place`, `back`, `rect_eq`, `a.review().classify`,
    `a.history().undo/redo`.
  - The CR7 template, `chair7(a)`: three containers, shooting order B, A, C (as T2 `chair`), and container C (id[2],
    shoot 3) with presets `{split: true, shape: None, zoom: 20, frame_position: {x: 0, y: 100}}`.
  - Expected rect of a 6000 × 4000 photo filling C: the default split rect is `{0, 0.125, 1, 0.75}`; zoom 20 gives
    0.8 × 0.6; the free room is 0.2 × 0.15. So `{x: 0, y: 0.275, w: 0.8, h: 0.6}`. Centred, the same presets give T2's
    `{0.1, 0.2, 0.8, 0.6}`.
- **Mac card (Vitest, U3).** Mocks as `t1_templates_editor.test.tsx:15–31` (`@/services/templates`, items, sessions,
  `@dnd-kit/core`).
  - jsdom gives an `<img>` no natural size, so the card's frame stays `{3, 2}`.
  - The test stubs `getBoundingClientRect` of the example's box (`.preset-source`) to 300 × 200 at (0, 0).
- **Core mechanisms** (the only unit tests, flow §4): `zoomed` with the position (FP2; inline rows of
  `mechanisms/template.rs` stay, plus the CENTRE argument), and `presetRect` (C11(d)).

## Unit 1 — Simplified view (LV-D22 (1); SV)

**Unit id:** `CR7·U1` · **Rows:** CR7·C1–C3 · **Changes app files:** yes

### Goal
A phone setting `simpleView` (default off), chosen in the Item drawer and kept in `localStorage`. On, `Stage` and the
Preview's hold render no text on the picture. They keep the picture, the guides, the split line, the percentage while
sliding, the camera notice while it lasts, and the reticle until the camera reports focus. Off, nothing changes.

### Read first
- `apps/desktop/src/phone/`:
  - `components/Stage.tsx` (all);
  - `components/OverlayBar.tsx`, `components/ItemDrawer.tsx`;
  - `components/Preview.tsx` (`:296–335`);
  - `PhoneApp.tsx` (`:370–390` guides, `:500–558` the tree);
  - `state.ts` (`readGuides`, `writeGuides`, `LIVE_GUIDES_KEY`, `modeLabel`, `cameraNotice`, `exposureText`);
  - `phone.css` (`.ph-guides-row`).
- Tests `__tests__/{lv3_main.test.tsx (C8, C10, C11, C13), lv3_drawers.test.tsx, lv10_save_and_guides.test.tsx (the
  guides row), cr5_no_help_texts.test.tsx, helpers.ts}`.

### Files
- **New:** `apps/desktop/src/phone/__tests__/cr7_simple_view.test.tsx`.
- **Edited** (all in `apps/desktop/src/phone/`):
  - `state.ts`: `SIMPLE_VIEW_KEY`, `readSimpleView`, `writeSimpleView`.
  - `PhoneApp.tsx`: state and wiring.
  - `components/ItemDrawer.tsx`: the row.
  - `components/Stage.tsx`.
  - `components/OverlayBar.tsx`: `label` may be `null`.
  - `components/Preview.tsx`: the `simple` prop.
  - `phone.css` only if the row needs a rule (reuse `.ph-guides-row`).
- **Earlier tests expected to change:** none (default off).

Guide:
- `01_product.md` §The phone and the current shot (Main screen): Simplified view in the ⋯ drawer. Also a Book-pending
  row: "10J LV-D22 'holding live in the Preview' = the Preview's hold over the template (it shows no live): simplified
  view removes its TEMPLATE pill and the overlay bar's word (CR7·U1, SV4)".
- `02_architecture.md` §Phone app: `simpleView`, its key, and what `Stage` and `Preview` leave out.

### Core mechanisms
None.

### Ordered tasks
1. `state.ts`: `export const SIMPLE_VIEW_KEY = 'psm.phone.simpleView'`. `readSimpleView(): boolean` is true only for a
   stored `"on"`; a storage failure reads false. `writeSimpleView(on)` writes `"on"`/`"off"` and ignores a failure.
2. `PhoneApp.tsx`: `const [simpleView, setSimpleView] = useState(readSimpleView)`. The choice buzzes `HAPTIC.select`,
   sets the state and writes it. The value goes to `Stage` (`simple`), `Preview` (`simple`) and `ItemDrawer`
   (`simpleView`, `onSimpleView`).
3. `ItemDrawer.tsx`: below the Guides row, in the same `.ph-item-actions` style:
   - a caption "Simplified view" (`id="ph-simple-view"`);
   - a group (`role="group"`, `aria-labelledby="ph-simple-view"`, `data-testid="simple-view-row"`, class
     `ph-guides-row`) with the buttons "Off" and "On" (`aria-pressed`).
4. `Stage.tsx` with `simple` true:
   - It does not render the exposure label, the two split pills, the `mode-pill` or the `af-chip`.
   - It renders the reticle only while `focus && live && !focus.confirmed`.
   - It passes `label={null}` to `OverlayBar`.
   - Everything else is unchanged: `split-line`, `LiveGuides`, `LockControl`, `Flash`, `camera-notice`, the template
     and live layers, and the gestures. With `simple` false the output is byte-for-byte today's.
5. `OverlayBar.tsx`: `label: 'TEMPLATE' | 'PHOTO' | null`. With `null` the pill's text is `"<n>%"`.
6. `Preview.tsx` with `simple` true: no `preview-pill` during the hold, and `OverlayBar` gets `label={null}`. The swipe
   hint is unchanged.
7. Tests; guide.

### Criteria (3 criteria, 10 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR7·C1(a) | the Item drawer and `localStorage` (Vitest, `startPhone`, `chairSession`, nothing stored) | open the drawer; press "On"; then press "Off" | at first `simple-view-row`'s "Off" has `aria-pressed="true"` and the `mode-pill` reads "TEMPLATE"; after "On": `localStorage['psm.phone.simpleView']` = `"on"`, "On" pressed, no `mode-pill`; after "Off": `"off"`, the `mode-pill` reads "TEMPLATE" again | SV1, LV-D22 (1) ("an on/off setting … remembered on the phone") |
| CR7·C1(b) | the phone at start | `psm.phone.simpleView` = `"on"` stored before `startPhone` | no `mode-pill`; the drawer's "On" has `aria-pressed="true"` | SV1 (remembered across starts) |
| CR7·C1(c) | same | stored `"true"` (not a value the phone writes) | the `mode-pill` reads "TEMPLATE"; "Off" pressed | SV1 (anything but `"on"` is off) |
| CR7·C2(a) | the live screen (simplified on; `chairSession`) | the camera text with `exposure {shutter: "1/125", aperture: "f/8", iso: "ISO 100"}`; `lock()`; a frame of the current gen; `tap(195, 305)`; 260 ms; the `/focus` answer `f1`; the `focus` text `focused` for `f1` | no `mode-pill`; no text "1/125 · f/8 · ISO 100"; no `af-chip` and no button "Clear focus"; the `live-layer` opacity `1` (live shows) | SV2 (mode pill, exposure, AF chip) |
| CR7·C2(b) | same (simplified on; `chairSession` with shot B `split: true`, ratio 2; `psm.phone.liveGuides` = `"thirds"`) | a press at the viewport's centre (a hold; a ratio-2 viewport is turned 90°, any point inside it holds) and a frame of the current gen | `split-line` present; `live-guides` present with `data-guides="thirds"`; no text "Left · 1:1" and no text "Right · 1:1"; no `mode-pill` | SV2 (split labels), SV3 (guides and split line stay), LV-D16 |
| CR7·C2(c) | same (simplified on; Free shot: `current = {kind: 'free'}`) | a frame of the current gen (live is demanded in Free shot) | no `mode-pill` (no "FREE SHOT · LIVE"); the `live-layer` opacity `1` | SV2 (every state) |
| CR7·C3(a) | the overlay bar (simplified on) | `press(100, 300)`, `slide(120, 303)`; then `lift(120, 303)` | while sliding `overlay-bar`'s text is exactly `42%` (today `TEMPLATE 42%`, `lv3_c8d`); after the lift no `overlay-bar` | SV3 ("the opacity bar with its percentage only while sliding") |
| CR7·C3(b) | the camera notice (simplified on) | a hold with the camera text `status: "busy"`; then the camera text `status: "connected", live: "live"` | `camera-notice` reads "Camera busy"; after the second text there is no `camera-notice` | SV3 ("a camera problem only while it lasts"), CR5 NH1 |
| CR7·C3(c) | the focus point (simplified on) | `lock()`; `tap(195, 305)`; 260 ms (answer `f1`); `focused` for `f1`; then `tap(100, 300)`; 260 ms (answer `f2`); `focused` for `f2` | after the first tap's 260 ms the `reticle` is at `50%`/`50%`; after `f1`'s report no `reticle`; after the second tap's 260 ms the `reticle` is back at the new point, and `posts('/focus')` has 2 bodies; after `f2`'s report no `reticle` | SV3 ("the focus point only until the camera reports focus"), SV5 (a new tap replaces the focus) |
| CR7·C3(d) | the Preview's hold (simplified on) | tap tile "02 · Back" (Preview of photo 201); hold `preview-photo` still for `SWIPE.holdMs`; then slide sideways 20 px | during the hold no `preview-pill`; while sliding `overlay-bar`'s text matches `^\d{1,3}%$` | SV4 (LV-D22 "holding … in the Preview", read as the Preview's hold) |

### Delegated choices
- Whether `Stage` keeps an empty `.ph-top-row` in simplified view.
- The row's exact CSS. Reuse `.ph-guides-row`: existing tokens only (design handoff).
- Whether the haptic of the choice is `HAPTIC.select` or `HAPTIC.menu` (one of the two).

### Notes
- **Clearing focus in simplified view (SV5).** No new control.
  - A new tap while locked replaces the focus point, as today. The point shows again until its report.
  - A change of shot from the phone and Retake clear it, as today.
  - The camera keeps its focus point between those moments, which is what the owner asked for ("disappear once
    focused").
  - Tapping the middle focuses there, which is as good as a cleared (centred) point for a movable spot.
  - The narrative tells the owner they can ask for a "Clear focus" button in the ⋯ drawer.
- Toasts ("Shot 02 captured", "Could not focus there") are unchanged. They are the app's messages under the top edge
  and leave by themselves after 1.4 s. They are not text on the live picture.
- The swipe hint in the Preview is feedback on a captured photo, not on live, and stays.
- With the setting off, every existing phone test stays green unchanged.

### Unit test commands
`cd apps/desktop && npx vitest run src/phone` · `npm run typecheck`

## Unit 2 — Double-tap back to basic (LV-D22 (2); DT)

**Unit id:** `CR7·U2` · **Rows:** CR7·C4–C5 · **Changes app files:** yes

### Goal
On the live screen, two taps with `isDoubleTap` are "basic", locked or not:
- the overlay goes to `DEFAULT_OVERLAY`;
- `HAPTIC.unlock` sounds once;
- while locked the phone unlocks, with today's unlock animation.

A tap is a touch released with no slide. An unlocked tap stays today's short hold: a double-tap leaves live not shown
and starts no slide. A single unlocked tap does nothing new.

### Read first
- `apps/desktop/src/phone/{components/Stage.tsx (down/move/up), gestures.ts (touchMode, isDoubleTap, TAP_FOCUS_MS, HAPTIC),
  state.ts (DEFAULT_OVERLAY, reduce: overlay, lock, hold)}`.
- Tests `__tests__/lv3_main.test.tsx` (C8, C9, C10, C11).

### Files
- **New:** `apps/desktop/src/phone/__tests__/cr7_basic_double_tap.test.tsx`.
- **Edited:** `apps/desktop/src/phone/components/Stage.tsx` (`up`), and `apps/desktop/src/phone/gestures.ts` only if
  a comment or a name changes. `isDoubleTap` and its constants are unchanged.
- **Earlier tests expected to change:** none. Any test that taps twice, unlocked, within 300 ms and 50 px and expects
  the overlay kept is listed in the handoff with the DT1 clause.

Guide:
- `01_product.md` §Main screen: "double-tap unlocks" becomes "double-tap goes back to basic: template, opacity 35 %,
  unlocked".
- `02_architecture.md` §Phone app: the gesture line.

### Core mechanisms
None (`isDoubleTap` unchanged).

### Ordered tasks
1. `Stage.tsx` `up`. A touch with a mode clears `lastTap` and returns as today (the lock fade). Otherwise the release
   is a tap, locked or not:
   - It is the second tap of a double-tap (`lastTap` and `isDoubleTap(lastTap, tap)`): clear `lastTap`, clear the
     pending focus timer, `buzz(HAPTIC.unlock)`, dispatch `overlay` = `DEFAULT_OVERLAY`. When locked, also dispatch
     `lock false` and play the unlock animation, as today.
   - Otherwise `lastTap = tap`. Only when locked, schedule the focus after `TAP_FOCUS_MS`, as today.
2. Tests; guide.

### Criteria (2 criteria, 6 rows)
Fixture: `startPhone(env)`, `chairSession`. "Slide to 42" = `press(100, 300)`, `slide(120, 303)`, `lift(120, 303)`
(overlay 42, `lv3_c8d`). "Then held" = `press(195, 305)` and a frame of the last demand's gen. The opacity read is
`template-layer`'s `style.opacity`. Taps are `tap(x, y)` (press and lift at once), so the time between releases is
the `advance` between taps.

| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR7·C4(a) | the live screen (gestures → state, demand, haptics) | slide to 42; `lock()`; `tap(195, 305)`; `advance(200)`; `tap(215, 305)`; `advance(1000)`; then held | after the second tap: `mode-pill` "TEMPLATE"; the last demand `live: false`; `buzzed([20, 30, 20])` = 1; `posts('/focus')` empty; then held: opacity `0.35` | DT1, LV-D22 (2) (locked: unlocks and resets to 35 %) |
| CR7·C4(b) | same | slide to 42; `advance(500)`; `tap(195, 305)`; `advance(299)`; `tap(244, 305)`; `advance(1000)` (no hold); then held | before "held": opacity `1` (template at full), the last demand `live: false`, no `lock-control`; `buzzed([20, 30, 20])` = 1; then held: opacity `0.35` | DT1 (unlocked; the edge 299 ms / 49 px counts) |
| CR7·C5(a) | same | slide to 42; `advance(500)`; `tap(195, 305)`; `advance(1000)`; then held | opacity `0.42`; `buzzed([20, 30, 20])` = 0; `posts('/focus')` empty | DT1 (a single unlocked tap does nothing new) |
| CR7·C5(b) | same | slide to 42; `advance(500)`; `tap(195, 305)`; `advance(300)`; `tap(215, 305)`; `advance(1000)`; then held | opacity `0.42`; `buzzed([20, 30, 20])` = 0 | DT1 (`isDoubleTap`: 300 ms between releases is not a double-tap) |
| CR7·C5(c) | same | slide to 42; `advance(500)`; `tap(195, 305)`; `advance(100)`; `tap(245, 305)`; `advance(1000)`; then held | opacity `0.42`; `buzzed([20, 30, 20])` = 0 | DT1 (50 px apart is not a double-tap) |
| CR7·C5(d) | same | slide to 42 (its release at (120, 303)); `advance(100)`; `tap(120, 303)`; `advance(1000)`; then held | opacity `0.42`; `buzzed([20, 30, 20])` = 0 | DT1 (a slide's release is not a tap) |

### Delegated choices
- Whether the unlocked basic also clears a pending locked-focus timer (there is none when unlocked; harmless either
  way).
- The name of the small helper that resets, if one is added.

### Notes
- The Preview's double-tap is unchanged: it zooms to 3× or back to 1× (LV-D21 (5), PH11). Basic is the live screen's
  gesture only.
- **A known edge, accepted.** The first of the two taps can be the release of a long hold (`isDoubleTap` compares
  releases). So a hold, released, then tapped again within 300 ms is basic. It is harmless: it resets the opacity to
  35 %.
- Basic keeps the focus point, the guides and the simplified-view setting (LV-D22 lists what basic changes).
- In Free shot the overlay reset has no visible effect (there is no template). A locked Free shot unlocks, as today.

### Unit test commands
`cd apps/desktop && npx vitest run src/phone` · `npm run typecheck`

## Unit 3 — Frame position (10G §3; FP)

**Unit id:** `CR7·U3` · **Rows:** CR7·C6–C11 · **Changes app files:** yes

### Goal
- **The value.** `Presets` gains `frame_position: FramePosition {x, y}`, each 0–100 % of the room the zoom leaves in
  the default rect (left/top). `CENTRE` = 50/50 is the default.
- **Storage.** It is stored in two additive columns, and validated (`> 100` refused).
- **The crop.** `zoomed(rect, zoom, at)` places the crop. `preset_values` passes the container's position.
- **The pending path** carries the position beside `pending_zoom`: placement, `adopt_frame_tx`, undo/redo.
- **The phone.** `PhoneShot` carries `frame_position`. The template picture and the live picture use it as their
  `transform-origin`, and tap-to-focus undoes the zoom about the same point.
- **The editor card.** The crop is dragged on the card. The preview follows at once, and the drag is saved at release
  (one `setPresets`).
- **Older data.** An older database opens with every crop centred.

### Read first
- Core: `crates/core/src/{domain/template.rs (Presets, PlaceRow), mechanisms/template.rs (zoomed, preset_values,
  tests), services/templates.rs (container_presets_set), services/template_placement.rs (apply_frame, has_presets),
  services/history.rs (restore_composition, :1225–1280), services/phone_view.rs (PhoneShot, :72–86, :135, :245–262),
  ports/store.rs (template_frame_unknown)}`.
- Infra: `crates/infra/src/sqlite/{store.rs (:168–191, :204–208, :355–381, :990–1054, :2077–2096), ensure.rs}`.
- Desktop: `apps/desktop/src-tauri/src/commands/templates.rs` (`PresetsDto`, `PresetsInput`, `ContainerDto` mapping,
  `template_container_presets_set`).
- Mac TS: `apps/desktop/src/{services/templates.ts, features/settings/PresetPreview.tsx, features/settings/TemplatesSection.tsx}`.
- Phone TS: `apps/desktop/src/phone/{api.ts (PhoneShot), geometry.ts (zoomScale, tapToFrame), components/TemplateLayer.tsx,
  components/LiveCanvas.tsx, components/Stage.tsx (:119, :205–210)}`.
- Tests: `crates/testkit/tests/suite/{t2_template_placement.rs, t3_template_hand.rs, lv2_phone_http.rs (C19),
  p27_retire_shape_on_arrival.rs (c4a), p05_capture_arrival.rs (reopen), p01_storage_identity.rs}`;
  `apps/desktop/src/features/settings/__tests__/t1_templates_editor.test.tsx`;
  `apps/desktop/src/phone/__tests__/{lv3_main.test.tsx (C10), lv3_geometry.test.ts}`.

### Files
**New:**
- `crates/testkit/tests/suite/cr7_frame_position.rs` (rows C6–C9), plus `mod cr7_frame_position;` in `suite/main.rs`.
- `apps/desktop/src/phone/__tests__/cr7_frame_position.test.tsx` (C10).
- `apps/desktop/src/features/settings/__tests__/cr7_frame_position.test.tsx` (C11).

**Edited:**
- Core:
  - `crates/core/src/domain/template.rs`: `FramePosition`, `Presets.frame_position`, `PlaceRow.pending_frame_position`.
  - `crates/core/src/mechanisms/template.rs`: `zoomed(rect, zoom, at)`, `preset_values`; the inline tests pass
    `FramePosition::CENTRE`.
  - `crates/core/src/services/templates.rs`: validation.
  - `crates/core/src/services/template_placement.rs`: `apply_frame` passes the position.
  - `crates/core/src/services/history.rs`: `restore_composition`.
  - `crates/core/src/services/phone_view.rs`: `PhoneShot.frame_position`.
  - `crates/core/src/ports/store.rs`: `template_frame_unknown` gains the position.
- Infra:
  - `crates/infra/src/sqlite/ensure.rs`: `ensure_template_columns`.
  - `crates/infra/src/sqlite/store.rs`: the call on open, the container read and write, the place row read and write,
    `template_frame_unknown`, `adopt_frame_tx`, and the frame-by-hand clear.
- Desktop:
  - `apps/desktop/src-tauri/src/commands/templates.rs`: `FramePositionDto`, the DTOs, the command.
  - `apps/desktop/src/services/bindings.ts` (regenerated).
- Mac TS:
  - `apps/desktop/src/services/templates.ts`: `Presets.frame_position`.
  - `apps/desktop/src/features/settings/PresetPreview.tsx`: `zoomedRect` with the position, `presetRect`, the drag.
  - `apps/desktop/src/features/settings/TemplatesSection.tsx`: wiring the drag's save.
- Phone TS:
  - `apps/desktop/src/phone/api.ts`: `PhoneShot.frame_position`.
  - `apps/desktop/src/phone/geometry.ts`: `CENTRE`, `cropOrigin`, `tapToFrame(…, position = CENTRE)`.
  - `apps/desktop/src/phone/components/TemplateLayer.tsx` and `apps/desktop/src/phone/components/LiveCanvas.tsx`: the
    `origin` prop.
  - `apps/desktop/src/phone/components/Stage.tsx`.

**Construction-only edits expected** (§3 Perimeter rule; assertions unchanged; listed in the handoff):
- Rust:
  - Every other `Presets { … }` literal gains `frame_position: FramePosition::CENTRE`. In the suite that is 15 lines
    matching `Presets {` in 7 files, counted with `grep -c "Presets {"`: `lv2_phone_http.rs`, `lv2_current_shot.rs`,
    `lv2_phone_ops.rs`, `t1_templates.rs`, `t2_template_placement.rs`, `t3_template_hand.rs`,
    `t4_template_retake_shift.rs`.
  - The same literals in `phone_view.rs::image`, `store.rs`'s container read and the command's mapping.
  - The `zoomed(…)` calls of the inline `t2_c2b` gain `FramePosition::CENTRE`.
  - `p01_storage_identity.rs`'s column lists gain `frame_x`, `frame_y` (`template_containers`) and `pending_frame_x`,
    `pending_frame_y` (`photo_places`), with a comment naming `ensure_template_columns` (rule (b)).
- TypeScript:
  - The template fixtures gain `frame_position: {x: 50, y: 50}`: `features/settings/__tests__/t1_templates_editor.test.tsx`
    (`c()`, and the expected `setPresets` arguments of `t1_c6d` and the `presetRect` calls of `t1_c6d2`), and
    `features/workspace/__tests__/{t3_template_warning, t4_template_shift}.test.tsx`.
  - The phone's shot fixtures gain the same: `phone/__tests__/helpers.ts` (the `chairSession` shot) and
    `lv3_main.test.tsx:348`.
- **Earlier tests expected to change in behaviour:** none (centred = today's numbers exactly).

Guide:
- `02_architecture.md`:
  - §Shooting templates: `frame_position` in presets, the four `ensure_template_columns` columns, and the drag on the
    card.
  - The `mechanisms/` row: `zoomed` with the position.
  - §Phone app: `frame_position`, `cropOrigin`, and `tapToFrame` with the position.
- `01_product.md`: the Shooting template row ("a zoomed crop can be dragged on the card to where the shot is framed;
  the photo and the phone get the same crop").
- `04_change_impact.md`:
  - The `adopt_frame_tx` row: apply and clear `pending_zoom` **and** the pending frame position together, also in
    `history.rs` `restore_composition`.
  - A new row: "a `Presets` field (e.g. `frame_position`) → `domain/template.rs`, `store.rs` read/write and
    `ensure.rs`, `commands/templates.rs` DTOs + `bindings.ts`, `PresetPreview.tsx` (`presetRect`), `phone_view.rs`
    `PhoneShot` + phone `api.ts`/`geometry.ts`, together; the card, the photo and the phone must show one crop (FP)",
    tests `cr7_frame_position::`, `t2_template_placement::`, `npx vitest run src/phone src/features/settings`.

### Core mechanisms
`zoomed(rect, zoom, at)` (FP2): the existing inline rows `t2_c2b` / `t2_c2c` stay green with `CENTRE`. FP2's moved
case is held at the boundary (C7(a)), not as a new unit row. `presetRect` (C11(d)).

### Ordered tasks
1. **Domain.**
   - `domain/template.rs`: `pub struct FramePosition { pub x: u8, pub y: u8 }`, deriving `Debug, Clone, Copy,
     PartialEq, Eq, Serialize, Deserialize`. Add `impl FramePosition { pub const CENTRE: Self = Self { x: 50, y: 50 };
     }` and `Default` = `CENTRE`.
   - `Presets` gains `#[serde(default)] pub frame_position: FramePosition` (`Default` still derives).
   - `PlaceRow` gains `pub pending_frame_position: Option<FramePosition>`.
2. **Mechanism.** `mechanisms/template.rs`:
   - `pub fn zoomed(rect: Rect, zoom: u8, at: FramePosition) -> Rect` per FP2.
   - `preset_values` passes `presets.frame_position`.
   - The inline tests pass `CENTRE`.
3. **Validation.** `services/templates.rs`: also refuse `frame_position.x > 100 || frame_position.y > 100` with the
   same error.
4. **Storage** (`ensure.rs` + `store.rs`):
   - `pub fn ensure_template_columns(conn)` adds `template_containers.frame_x INTEGER`, `template_containers.frame_y
     INTEGER`, `photo_places.pending_frame_x INTEGER` and `photo_places.pending_frame_y INTEGER` when absent. It is
     called on open after `ensure_live_columns`.
   - The container read maps NULL to 50 per axis. The presets write stores both.
   - The place row read gives `pending_frame_position = Some` only when `pending_zoom` is set and both columns are
     non-NULL. The place row write stores it.
5. **Pending path** (FP3):
   - `StoreTx::template_frame_unknown(…, zoom: Option<u8>, position: Option<FramePosition>, at)` stores both.
     `apply_frame` passes `active.then_some(presets.frame_position)`.
   - `adopt_frame_tx` uses `zoomed(rect, pending_zoom, pending_frame_position.unwrap_or(CENTRE))` and clears all three
     columns.
   - The frame-by-hand clear (`store.rs:1026–1029`) clears all three.
   - `history.rs::restore_composition` uses the recorded row's position the same way, and passes it to
     `template_frame_unknown`.
6. **Commands.** `commands/templates.rs`:
   - `FramePositionDto {x: u8, y: u8}` (Serialize, Deserialize, Type).
   - `PresetsDto` and `PresetsInput` gain `frame_position: FramePositionDto`.
   - Map both ways. Regenerate `bindings.ts` (`cargo test -p psm-desktop export_bindings`, after `npm run build`
     once).
7. **Phone view.**
   - `phone_view.rs`: `PhoneShot.frame_position: FramePosition` (serialized `{"x":…, "y":…}`), from the container's
     presets.
   - `api.ts`: `frame_position: {x: number; y: number}`.
8. **Phone picture** (FP4):
   - `geometry.ts`:
     - `export const CENTRE = {x: 50, y: 50}`;
     - `export function cropOrigin(p): string` returns `"<x>% <y>%"`;
     - `tapToFrame(local, viewport, frame, zoom, position = CENTRE)` un-zooms about `O = (x/100·W, y/100·H)`.
   - `TemplateLayer` and `LiveCanvas` take `origin: string` and set `transformOrigin` beside `transform: scale(s)`.
   - `Stage` passes `cropOrigin(shot?.frame_position ?? CENTRE)`, and passes the position to `tapToFrame`.
9. **Editor card** (FP5):
   - `services/templates.ts`: `Presets` gains `frame_position: {x: number; y: number}`.
   - `PresetPreview.tsx`:
     - `zoomedRect(rect, zoom, at)` per FP2; `presetRect` uses `presets.frame_position`.
     - The `.preset-crop` takes the drag while `zoom > 0`.
     - On pointer down it captures the pointer and stops the event from reaching the Replace button. A drag that moved
       `≥ 3 px` never opens Replace photo; a press and release without movement still does, as today.
     - The preview follows the pointer at once. On release it calls `onPosition(next)` once, when `next` differs from
       the stored position.
   - `TemplatesSection.tsx`: `onPosition` → `onPresets({...container.presets, zoom, frame_position})`, using the
     card's current zoom draft.
10. Tests; construction-only edits; guide.

### Criteria (6 criteria, 14 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR7·C6(a) | `TemplatesService` and the store (suite `cr7_frame_position.rs`) | `chair7(a)` (sets C's presets with `frame_position {x: 0, y: 100}`); `get("Chair")`; then `App::open_with` on the same paths and `get("Chair")` through it | the set's returned template, the first `get` and the reopened `get` each give C `frame_position {0, 100}`, `zoom 20`, `split true`; A and B `frame_position {50, 50}` | FP1, 10G §3 ("the position is part of the container's presets") |
| CR7·C6(b) | `container_presets_set` | on C: `{split: true, shape: None, zoom: 20, frame_position: {x: 101, y: 50}}` | `Err(InvalidValue("preset is out of range"))`; `get("Chair")` still gives C `{0, 100}` | FP1 (x ≤ 100) |
| CR7·C6(c) | same | `{…, frame_position: {x: 50, y: 101}}` | the same error; C unchanged | FP1 (y ≤ 100) |
| CR7·C7(a) | placement, pending-frame path (`arrival_photo`, then `adopt_frame`) | `chair7`; session `s` "Chair"; `DSC00001`–`DSC00003` arrive (no frames); `frame(f3)` | f3 Main in slot 3; its composition kind `Split`, origin `User`, rect `{0, 0.275, 0.8, 0.6}` (±1e-9); `photo_place_row(f3)`'s `pending_zoom` and `pending_frame_position` both `None` | FP3 (`template_frame_unknown` → `adopt_frame_tx`), 10G A10 ("the filling photo gets that crop") |
| CR7·C7(b) | Back to template, frame known (`preset_values`) | `chair7`; `s`; f1–f3 arrive and each `frame`d; `classify(f3, Condition)`; `back(a, s)` | f3 Main in slot 3; rect `{0, 0.275, 0.8, 0.6}`, kind `Split` | FP2/FP3 (`apply_frame` → `preset_values`), 10G §3 ("Back to template re-applies the moved crop") |
| CR7·C7(c) | undo/redo of Back to template across a frame arrival (`history.rs` `restore_composition`) | `chair7`; `s`; f1–f3 arrive (no frames); `classify(f3, Condition)`; `back(a, s)`; `history().undo(s)`; `frame(f3)`; `history().redo(s)` | f3 Main in slot 3; rect `{0, 0.275, 0.8, 0.6}` | FP3 (the recorded pending position re-applied on redo) |
| CR7·C8(a) | an older database (suite; `Connection` on `a.app.paths.db()`, then `App::open_with`) | a template "Chair" as T2's `chair` (C `split`, zoom 20, written by this build); session `s`; f1–f3 arrive (no frames); then `ALTER TABLE template_containers DROP COLUMN frame_x`, `… frame_y`, `ALTER TABLE photo_places DROP COLUMN pending_frame_x`, `… pending_frame_y`; reopen; `frame(f3)` through the reopened app | `PRAGMA table_info` lists the four columns again; `get("Chair")` gives C `frame_position {50, 50}`, zoom 20; f3's rect `{0.1, 0.2, 0.8, 0.6}` (T2's centred numbers) | FP6 ("a template saved before has every crop centred"; no numbered migration, §3 Data) |
| CR7·C9(a) | the phone wire (`GET /api/phone/v1/session`, the server fixture of `lv2_phone_http.rs`) | the active session is a `chair7` session (current shot B) | each `shots[]` entry has `frame_position`: C's `{"x":0,"y":100}`, A's and B's `{"x":50,"y":50}`; C's `zoom` 20 | FP4 (PH6 carries the crop) |
| CR7·C10(a) | the live screen's layers (Vitest; `chairSession` with shot B `zoom: 20`, `frame_position {x: 0, y: 100}`) | start; a hold and a frame of the current gen | `template-layer`'s `<img>`: `style.transform` `scale(1.25)`, `style.transformOrigin` `0% 100%`; `live-layer`: `scale(1.25)` and `0% 100%`; with `frame_position {50, 50}` (fresh phone): both `50% 50%` | FP4 (the template and live pictures cut to the moved crop), 10G A10 ("the phone's live view shows the same crop") |
| CR7·C10(b) | tap to focus (same fixture) | `lock()`; a frame (1024 × 680) of the current gen; `tap(195, 305)` (the viewport's centre); 260 ms | `posts('/focus')` = one body with `x` 0.43359 (4 dp; exact 0.43359375) and `y` 0.6 (4 dp); `reticle` at `50%`/`50%` | FP4 ("a tap to focus lands where the person tapped in that crop"), HB6 |
| CR7·C11(a) | the editor card (Vitest, `TemplatesSection`, card 3 presets `{split: true, shape: null, zoom: 20, frame_position: {x: 50, y: 50}}`, `.preset-source` 300 × 200) | `pointerDown` on `.preset-crop` at (150, 100); `pointerMove` to (−850, 100); `pointerUp` | `setPresets` called exactly once, with `(3, {split: true, shape: null, zoom: 20, frame_position: {x: 0, y: 50}})`; `pickExampleFiles` not called | FP5 (drag; saved at release; never opens Replace), 10G §3 ("drags the crop … the crop stays inside the picture") |
| CR7·C11(b) | same | from centred: down at (150, 100), move to (165, 94), up | while moving, before the release, the crop's `left` is 15 % (±1e-6); `setPresets` once with `frame_position {x: 75, y: 30}` (the room is 60 px across and 30 px down; 50 + 15/60·100, 50 − 6/30·100) | FP5 (the drag maps pixels to % of the room) |
| CR7·C11(c) | same | card 3 with `zoom: 0`; down, move by (−100, 0), up on `.preset-crop` | `setPresets` not called | FP5 ("a zoom of 0 has nothing to move") |
| CR7·C11(d) | the card's crop and `presetRect` (core mechanism) | card 3 with `{split: true, shape: null, zoom: 20, frame_position: {x: 0, y: 100}}`; and `presetRect` of the same presets with frame 6000 × 4000 | `.preset-crop`'s `left` 0 %, `top` 27.5 %, `width` 80 %, `height` 60 % (parsed, ±1e-6); `presetRect` → `{x: 0, y: 0.275, w: 0.8, h: 0.6}` (±1e-9, C7(a)'s rect) | FP2 (one crop on the card, the photo and the phone), Invariant FP |

### Delegated choices
- Whether `template_frame_unknown` takes the zoom and position as one small struct.
- The name of the card's drag hook.
- The movement threshold below which a press is still a click (≤ 3 px).
- Whether the drag starts on the crop only or on the whole example (the crop at least).
- The rounding of the saved % (`Math.round`).
- Whether `cropOrigin` rounds.

### Notes
- **Why % of the room** (FP1), not a centre point in the picture. The value means the same for every split, shape and
  zoom, and it can never put the crop outside the picture, so no clamp is needed. A §11 rule that changes a shot's
  shape or zoom as a difference keeps the type's position meaningful, and a rule that changes the position needs no
  other field.
- `has_presets` is unchanged: a position alone (zoom 0) prescribes nothing.
- Undo of a preset change does not exist (template settings are not undoable; 10G §3 "saved immediately").
- The Mac's session view (empty containers) and the Template window show no crop today; unchanged.
- An older build (a zip fallback) opening this database ignores the new columns. A container it adds reads centred
  here. A pending position it leaves behind is ignored, because `pending_zoom` is NULL (FP3).

### Unit test commands
- `cargo test -p psm-testkit --test suite -- cr7_frame_position:: t1_templates:: t2_template_placement:: t3_template_hand::
  t4_template_retake_shift:: lv2_phone_http:: lv2_current_shot:: lv2_phone_ops:: p01_storage_identity::`
- `cargo test -p psm-core --lib template::`
- `cd apps/desktop && npm run build` (once), then `cargo test -p psm-desktop export_bindings`
- `cd apps/desktop && npx vitest run src/phone src/features/settings src/features/workspace`
- `npm run typecheck`
- `cargo clippy -p psm-core -p psm-infra -p psm-testkit -p psm-desktop --all-targets -- -D warnings`

## Guide files (flow §7A)
Each unit above names its files.
- `01_product.md`:
  - §The phone (Main screen): Simplified view, and double-tap = basic.
  - The Shooting template row: the crop can be moved.
  - One Book pending row (the Preview's hold, SV4).
- `02_architecture.md`:
  - §Phone app: `simpleView`, the basic double-tap, `cropOrigin`, and `tapToFrame` with the position.
  - §Shooting templates: `frame_position`, the ensure columns, the card drag.
  - The `mechanisms/` row.
- `04_change_impact.md`: the `adopt_frame_tx` row amended, and one new row (a `Presets` field).

## Closing gate (once, after the last unit)
Run one command at a time:
1. `cd apps/desktop && npm run build` (first)
2. `cargo test --workspace`
3. `cargo clippy --workspace --all-targets -- -D warnings`
4. `cargo fmt --all -- --check`
5. `tools/sidecar/build.sh --stub --test` (nothing changes there; part of the standing gate)
6. `cd apps/desktop && npm run typecheck`
7. `npm test`

## Review mode
The reviewer reads the units in order and runs each command below once:
- `cd apps/desktop && npx vitest run src/phone src/features/settings`
- `npm run typecheck`
- `cargo test -p psm-testkit --test suite -- cr7_frame_position:: t2_template_placement::`

Only B1–B4 block. Also check, by reading:
- **Simplified view.**
  - With the setting off, `Stage`'s and `Preview`'s output is today's.
  - On, nothing but the listed elements is removed: dock, control bar and toasts are untouched.
- **Basic.**
  - `isDoubleTap` and its constants are unchanged.
  - A single locked tap still focuses after 260 ms.
  - The Preview's double-tap is unchanged.
- **Frame position.**
  - `zoomed` with `CENTRE` gives today's numbers.
  - All three pending sites (`template_frame_unknown`, `adopt_frame_tx`, `restore_composition`) and the frame-by-hand
    clear handle the position with `pending_zoom`.
  - No numbered migration.
  - `has_presets` is unchanged.
  - The phone's `tapToFrame` and both layers use the same origin.
- **Tests.** The changed tests are exactly the construction-only ones listed, plus any the handoff lists with its
  clause.

Notes go to `docs/implementation/backlog_corrections/CR7_simple_view_and_frame_position.md`.

## Manual try-out (the narrative is built from this)
The orchestrator builds the app from this branch for the work Mac. The camera helper is built with `--sdk`, as for
CR6.
1. **Simplified view.** On the phone, open ⋯ and switch **Simplified view** on.
   - Hold for live, lock it, and check a split shot: only the picture, your guides and the split line remain. There is
     no mode label, no exposure, no Left/Right labels and no AF LOCKED.
   - Slide sideways: only the percentage shows while your finger moves.
   - Turn the camera off for a moment: "Camera not connected" shows only while it lasts.
   - Switch Simplified view off: the screen is as before.
   - Close and reopen the phone app: your choice is kept.
2. **The focus point.** In Simplified view, lock live and tap to focus. The circle shows until the camera has focused,
   then disappears. Tap elsewhere: it shows there until focused again.
3. **Double-tap back to basic.** Slide the template opacity to about 70 %.
   - Double-tap while not locked: the template shows fully again, and the next hold shows it at 35 %.
   - Lock live, slide again, then double-tap: live unlocks, and the opacity is back to 35 %.
   - A single tap changes nothing.
4. **Moving a shot's crop.** On the Mac, Settings → Shooting templates. Pick a type, zoom a shot to about 30 %, and
   drag its crop on the card, say to the left.
   - The result picture follows.
   - Quit and reopen: the crop is where you left it.
   - Clicking the picture without dragging still lets you replace the photo.
5. **The photo and the phone.** Open an item of that type and shoot that shot.
   - Before shooting, the phone's template picture and its live picture show the same moved crop.
   - A tap to focus lands where you tapped.
   - The photo that arrives is cropped where you dragged it, also after "Back to template".
   - A template you did not touch still shows centred crops.
6. Note the clock time of anything that looks wrong, and bring back that day's log file:
   `~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log`.

## Review log

### 2026-11-29 — implement r1 (Claude Opus 5.5, `PSM_IMPLEMENTER=claude`)
**Built.** U1 (`48546a27`): `SIMPLE_VIEW_KEY` / `readSimpleView` / `writeSimpleView` (`state.ts`), `PhoneApp` state
`simpleView` (choice buzzes `HAPTIC.select`), the Item drawer's "Simplified view" row (`simple-view-row`, Off / On);
`Stage` `simple` leaves out the exposure label, the split pills, the whole top row (mode pill, AF chip) and the template
layer's name label, shows the reticle only until `focus.confirmed`, and gives `OverlayBar` `label={null}` (`"<n>%"`);
`Preview` `simple` drops the hold's pill and the bar's word. U2 (`87a87faf`): `Stage`'s `up` treats every release without
a slide mode as a tap, locked or not; a slide forgets the last tap; two taps with `isDoubleTap` set the overlay to
`DEFAULT_OVERLAY`, buzz `HAPTIC.unlock`, and while locked unlock as before; only a single locked tap focuses. U3
(`e648d8ba`): `FramePosition` (`CENTRE` = default), `Presets.frame_position`, `PlaceRow.pending_frame_position`;
`zoomed(rect, zoom, at)`; validation `> 100`; `ensure_template_columns` (four columns, after `ensure_live_columns`);
store read/write, `template_frame_unknown(…, zoom, position, at)`, `adopt_frame_tx` and the frame-by-hand clear handle
the position with `pending_zoom`; `restore_composition` uses and passes the recorded position; `FramePositionDto` and the
DTOs, `bindings.ts` regenerated; `PhoneShot.frame_position`; phone `CENTRE`, `cropOrigin`, `tapToFrame(…, position)`,
`origin` on `TemplateLayer` and `LiveCanvas`; the editor card's crop drag (`useCropDrag` in `PresetPreview.tsx`, ≥ 3 px is
a drag, one `setPresets` at release with the zoom draft, the click after a drag stopped on the crop).
**Assumptions** (handoff §Assumptions): the template layer's "TEMPLATE · <name>" label also goes in simplified view
(Invariant SV); "shot B" in the plan's phone fixtures is read as the current shot (`shots[1]`, A); the reopen rows use
`TestApp::kill_and_restart` (it reopens the App on the same paths); `#[allow(clippy::too_many_arguments)]` on
`template_frame_unknown` keeps the registry's signature.
**Deviations:** construction-only edits in `features/workspace/__tests__/t2_template_containers.test.tsx` (fixture
`frame_position`, not in the plan's list) and `styles/globals.css` (`.preset-crop[data-movable]` cursor/touch-action and
`[data-dragging]` no transition); `TemplateLayer.tsx` edited in U1 (`labelled`). No earlier test changed in behaviour.


### 2026-11-29 — review r1 (Claude Opus 5.5): APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED; checkpoints `48546a27`, `87a87faf`, `e648d8ba`, close `d9f58981` in `git log`.
**Perimeter.** `git show --stat` of the four checkpoints = exactly the handoff's declared files: U1 10 paths, U2 4, U3 41
(incl. the disclosed `t2_template_containers.test.tsx`, `globals.css`, and `TemplateLayer.tsx` in U1), close 2 (plan,
handoff). Tree `8ead36d5` clean at review start.
**Checks (Review mode, once).** `npx vitest run src/phone src/features/settings` 58 files / 470 passed; `npm run
typecheck` clean; `cargo test -p psm-testkit --test suite -- cr7_frame_position:: t2_template_placement::` 29 passed.
The implementer's full closing-gate stamp stands (no file changed since).
**Verified correct (by reading the code, then its test).**
- *SV (U1).* `readSimpleView` is true only for `"on"`, failures read false; `writeSimpleView` writes `"on"`/`"off"`.
  `Stage` with `simple` drops the exposure label, both split pills, the whole top row (mode pill + AF chip with its ×),
  the template layer's name label, and shows the reticle only while `!focus.confirmed`; `OverlayBar` `label={null}` →
  `"<n>%"`. With `simple` false every changed expression reduces to the pre-CR7 one (reticle `focus && live &&
  !(false && …)`). Split line, `LiveGuides`, `LockControl`, `Flash`, camera notice, layers and gestures untouched;
  dock, control bar, toasts outside `Stage`. `Preview` drops only the hold's pill and the bar's word. C1(a)–(c) observe
  storage and the pressed button; C2(a)–(c) assert absences while live is shown (`live-layer` opacity 1), each present
  with the setting off; C3(a) exact `42%`; C3(c) reticle gone after each report and back at the new point (2 `/focus`);
  C3(d) the hold is proven by the photo's 0.35 opacity before the pill's absence.
- *DT (U2).* `up`: a slide mode clears `lastTap` and returns (lock fade kept); otherwise a tap; `isDoubleTap` → clear
  `lastTap` and the focus timer, `HAPTIC.unlock`, overlay `DEFAULT_OVERLAY`, and only when locked the unlock + animation;
  else remember, and only when locked schedule focus after `TAP_FOCUS_MS`. `gestures.ts` and `Preview.tsx` untouched in
  U2 (`isDoubleTap`, constants, Preview double-tap unchanged). C4(a)/(b) end at 0.35 from 0.42 (pre-CR7: 0.42 / no
  reset unlocked); C5(b)/(c) pin the 300 ms / 50 px edges against C4(b)'s 299 ms / 49 px; C5(d) fails if a slide's
  release counted as a tap.
- *FP (U3).* `zoomed(rect, zoom, at)` = FP2 (CENTRE → `/2`, today's numbers; inline `t2_c2b`/`t2_c2c` green).
  `preset_values` passes `presets.frame_position`. Validation adds `x > 100 || y > 100`. `ensure_template_columns`
  (4 nullable INTEGER columns, idempotent, after `ensure_live_columns`; no migration file). Container read NULL → 50;
  write stores both. Place row read: `Some` only with `pending_zoom` and both columns; write stores it. All three
  pending sites (`template_frame_unknown` with `active.then_some(position)`, `adopt_frame_tx` zooms at the pending
  position and clears all three, `restore_composition` uses and passes it) and the frame-by-hand clear handle the
  position with `pending_zoom`; every other `PlaceRow` write is read-modify-write (`..row`), so the position is never
  dropped beside a kept `pending_zoom`. `has_presets` unchanged. `PhoneShot.frame_position` from the container. Phone:
  `.ph-live`/`.ph-cover` are `inset:0; 100%×100%`, so `transform-origin: x% y%` refers to the viewport, and `tapToFrame`
  un-zooms about the same `O`; both layers get the one `origin`. Card: room = box × (base − crop), `Math.round` +
  clamp, one `onPosition` at release when changed, click after a drag stopped on the crop; every other preset save
  spreads `container.presets`, so the position survives split/shape/zoom edits; a failed save re-reads the template
  (`failure` → `getTemplate`), ending the draft. Re-derived: C6–C9 rect `{0, 0.275, 0.8, 0.6}` vs centred
  `{0.1, 0.2, 0.8, 0.6}`; C10(b) (156, 234) → (0.43359, 0.6) vs centred (0.5, 0.5); C11(b) 75/30 and `left` 15 %.
  C7(a)/(b)/(c), C8(a), C10, C11(a)/(b)/(d) each fail if the position is dropped or centred; C11(a) fires the
  post-drag click and fails if it reaches Replace.
- *Changed earlier tests.* Construction-only exactly as listed (15 Rust `Presets` literals in 7 files, `p01` column
  lists with the comment, TS fixtures and the `t1_c6d`/`t1_c6d2` expectations gaining `{50, 50}`), plus the disclosed
  `t2_template_containers.test.tsx` fixture. No assertion changed in behaviour.
- *Assumptions* 1–7: none contradicts the intention or the plan (1 follows Invariant SV / LV-D22 "no text on the
  picture"; 2 and 3 are fixture readings; 4–7 are delegated choices).
- *H1–H8:* hold (no external write; no RAW touched; CSS display transforms only; `ensure` idempotent; core
  `FramePosition` is a plain value; commands thin).
- *Guide:* `01_product.md`, `02_architecture.md`, `04_change_impact.md` rows updated as the plan names.
**Findings.** None blocking.
**Notes** (`docs/implementation/backlog_corrections/CR7_simple_view_and_frame_position.md`): a zoom change followed
within 300 ms by a crop drag can have its delayed zoom save put the old position back; planner lesson (fixture "shot
B" is the current shot A; the survey missed `TemplateLayer`'s label and `t2_template_containers.test.tsx`).
