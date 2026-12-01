---
phase: CR16_framing_on_the_quick_picture
title: Framing on the quick picture — from the shutter on, the quick picture can be framed on the phone (a tap on its waiting tile opens Reframe) and on the Mac (a click on its container opens Compose); the framing is held on the exposure and becomes the photo's framing when the photo arrives (also for a late match), a save made after the arrival goes to the photo, nothing is held for a retake's new shot or a file that never came; the Mac's editor shows the quick picture of a photo that has one
difficulty: high
projection: no
depends_on: [CR15_shutter_first]
blocked_on: none
---
# CR16 — Framing on the quick picture (book 10J LV-D24 (4); changelog D28)

**Tracker:** APPROVED (2026-12-01, opus) — review r1 APPROVED_WITH_NOTES: perimeter = the declared paths of U1 `b2ca9d21`, U2 `34a39c00`, U3 `1cfe3621` (+ close `56fa906e`, docs only); reviewer run green on clean `bc0d9449` (suite cr16_quick_framing + cr13_prediction_cases 15/15, Vitest src/phone + src/features/compose + src/features/workspace 83 files 733/733, typecheck); implementer's closing-gate stamp stands; all 29 rows have a boundary test that fails on a wrong outcome; one start function (`arrival_framing` + `first_rect`) for QF2 and arrival, carry-over after the quick frame marks `frame_by_hand`, QF4 (d) checked against the row's `photo_revision`, held rows removed only by QF6; H1–H8 hold; no assumption contradicts 10J LV-D24 (4); 4 backlog notes (first: the Mac's stand-in editor sends the photo's revision as the next exposure revision, so a second save in the instant after arrival is refused).

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
Book **10J LV-D24 (4)**: framing opens on the quick picture at once, on the phone and on the Mac, and the framing set
there is the photo's framing when the real picture arrives (amends CR14's QP5, which opened framing only once the photo
row existed).
(U1) **held on the exposure** (§5 **QF1–QF6**): storage, the starting framing, the routes and commands, the carry-over at
arrival and at a late match, a save after arrival, retention, an older database.
(U2) **the phone frames on it** (§5 **QF7**, PL v9): a tap on a waiting tile with a quick picture opens Reframe; the save
is a pending action, predicted, re-aimed at the photo when it has arrived; parity cases 29–30.
(U3) **the Mac frames on it** (§5 **QF8**): Compose on a waiting container; the editor continues on the photo when it
arrives; Compose on a photo whose picture is the quick picture shows that picture.
**Not here:** framing a shot with no quick picture (no frame to frame on: the sweep alone, as today); more than one held
framing per exposure; Capture One's frame logic (P58, unchanged: a different orientation still asks "Re-frame").

**Carry-over (CR14 backlog):** none folded (the crash-orphan quick file, the phone's own frame leaving early, the dark
theme sweep and `previews.rs`'s `?` stay in the backlog; none is touched here).

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 3 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR16·C<n>(<row>)`. Tests are named after their row (`cr16_c1a_<slug>`, Rust and TypeScript alike).
- **Open details:** read book 10J LV-D24 (4) first, then `master_plan_corrections.md` §5 **QF**, QP (v9 amendments), PL
  (v9), §4.17, §6 (v9), §8 (v9); then pick the smallest option with the existing components. Record each under
  **Assumptions**.
- §3's Perimeter rule applies.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR16_framing_on_the_quick_picture.md`.
- **Implementer: Claude** (the orchestrator launches with `PSM_IMPLEMENTER=claude`). The plan sets no `implementer:` key.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Held on the exposure: storage, start, saves, carry-over, after arrival, retention, older data (QF1–QF6) | 7 | 15 | yes (Rust core, infra, integrations, desktop commands; bindings; testkit; guide) |
| U2 | The phone frames on it: open, save pending, re-aimed at the photo, cases 29–30 (QF7) | 4 | 8 | yes (TypeScript phone; testkit; case file; guide) |
| U3 | The Mac frames on it: Compose on a waiting container, continued on the photo, the quick picture in the editor (QF8) | 3 | 6 | yes (TypeScript Mac; guide) |
| **Total** | | **14** | **29** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §3 (v9 delta), **§4.17, §5 QF**, QP (and its v9 amendments), PL (and v9), SY, RQ; §6 (v9),
  §8 (v9), §9.
- Book `10J` **LV-D24** (4), LV-D23 (3); book `10D` MC-27 (compositions as fractions of the frame), MC-29; book `10E` P58.
- `master_plan_live.md` §5 CS3, CS4a, CS5, CS7, PH4b, PH6, PH6b, PH6c, PH12.
- `plans/CR14_quick_picture.md` and `plans/CR15_shutter_first.md` with their Review logs.
- Guide: `02_architecture.md` §Arrival, §Compose and render, §The phone server, §Frontend structure.

## What planning found (verified in code)
- **Why framing waited for the file.** Every framing path is keyed by a photo: the phone's Reframe opens from the
  Preview's drawer on a `PhoneImage` with `composition` (`phone/components/ReframeEditor.tsx:19–61`, `image: PhoneImage
  & {composition}`), and saves to `POST /photos/<id>/composition` (`routes.rs:75–81`, `:785–830`,
  `CompositionService::set_at_revision`, `services/composition.rs:85–96`); the phone's waiting tile takes no tap (PH6b).
  The Mac's Compose needs a `Photo` with a frame and a picture (`services/compositions.ts:49–59` `canCompose`,
  `composePreview`; `compose/ComposeMode.tsx:36`, `useCompositionSaves.ts` saves by photo id), and its picture is the
  adjusted preview or the camera's embedded JPEG, never the quick picture.
- **What a photo's framing is at arrival** (the order the carry-over must follow): `ArrivalService` inserts the photo,
  `place_arrival` runs CS3's `apply_frame` (`template_placement.rs:234–309`): with no frame yet it stores the shot's
  kind, shape and pending zoom and position (`template_frame_unknown`); then CR14 adopts the quick frame
  (`quick_pictures.rs::adopt_quick_frame`, `:172–185`) through `adopt_frame_tx` (`crates/infra/src/sqlite/store.rs:
  652–720`), which makes the rect (`default_rect`, then `zoomed` with the pending zoom and position). A save by hand marks
  `frame_by_hand` (`CompositionService::save` → `photo_place_mark(…, true, …)`, `composition.rs:180–205`), so CS3
  never re-applies the shot's framing over it (`apply_frame`'s first line).
- **A late match** (LR1) adopts the quick frame for photos already filed (`quick_pictures.rs::adopt_for_exposure`,
  `:189–206`, called from `camera_ledger.rs:620–635`).
- **Retention** of quick pictures is QP6 (`QuickPictures::sweep`, `drop_for_photo`, `quick_pictures.rs:120–167`); a held
  framing must not go when the photo's preview drops the quick picture (the person may still be in the editor).
- **The phone's waiting tiles** come from `PhoneShot.quick` / `PhoneSession.incoming_quick` (`phone_view.rs:54–58`,
  `:205–215`, CR14 QP3); `PhoneImage` has `photo_id`, `revision`, `composition`, `quick` (`:118–130`), not its exposure.
  The Mac's `IncomingShot {exposure_id, container_id, quick_preview_path}` (CR14) and `PhotoResponse` carry no framing
  and no exposure.
- **Prediction parity** (PL3) covers compositions of photos (cases 22–23); the case file is rewritten by the suite.
- **Fixtures by type.** Suite: `cr14_quick_picture.rs`'s `fixture`, `expose`, `file`, `arrive`, `live`, `J`, `jpeg`;
  `TestApp::complete_render_with`; `TestPhone` routes; `lv10_phone_composition.rs` for composition values. Desktop
  inline command tests (`mock_builder`, as `lib.rs`'s command tests). Phone Vitest: `helpers.ts`, CR14's `waitingSession`
  (a shot `incoming` with `quick`). Mac Vitest: `cr14_quick_picture.test.tsx`'s fixtures, the compose tests'
  `features/compose/__tests__/` drivers.

## Shared for all units
- **Suite:** `crates/testkit/tests/suite/cr16_quick_framing.rs` (one `mod` line); copies CR14's fixture helpers.
  `FRAMING` = a 1:1 framing on the 1024 × 680 frame: `{kind: normal, shape: "1:1", orientation: named, quarter_turns: 0,
  flip: none, straighten: 0, rect: {x: 0.3, y: 0.1, w: 0.4 × 680 / 1024, h: 0.4}}`.
- **Core mechanisms (unit tests allowed):** none.

## Unit 1 — Held on the exposure (10J LV-D24 (4); QF1–QF6)

**Unit id:** `CR16·U1` · **Rows:** CR16·C1–C7 · **Changes app files:** yes

### Goal
An exposure with a quick picture and no photo yet offers a starting framing on the quick frame (the one its photo would
get); a save stores it on the exposure; at arrival (or a late match) a saved framing becomes the photo's, by hand; a save
that lands after the arrival goes to the photo unless the photo's framing changed meanwhile; held framings go with their
exposure's quick picture by QP6's sweep rules; an older database gains the table.

### Read first
- `crates/core/src/services/{quick_pictures.rs, composition.rs, phone_view.rs, arrival.rs (:290–380), camera_ledger.rs
  (:595–640), template_placement.rs (apply_frame, session_view_at)}`; `crates/core/src/mechanisms/{composition.rs,
  template.rs}`.
- `crates/infra/src/sqlite/{ensure.rs (ensure_quick_pictures), store.rs (adopt_frame_tx, save_composition_in)}`.
- `crates/integrations/src/phone/routes.rs` (`save_composition`, `reset_composition`), `apps/desktop/src-tauri/src/
  commands/{compositions.rs, templates.rs (TemplateViewDto), sessions.rs (PhotoResponse)}`.

### Files
- **New:** `crates/core/src/services/quick_framing.rs` (`QuickFraming`, QF2–QF5); `crates/testkit/tests/suite/
  cr16_quick_framing.rs` (C1–C7) and its `mod` line.
- **Edited:** `ensure.rs` (`ensure_held_framings`), ports and `store.rs` (reads/writes), `quick_pictures.rs` (QF6's
  removal beside the sweep), `arrival.rs` and `camera_ledger.rs` (the carry-over after the quick frame), `phone_view.rs`
  (`QuickRef.composition`, `QuickRef.revision`, `PhoneImage.exposure_id`), `domain/template.rs` (`IncomingShot.framing`),
  `routes.rs` (the two exposure routes), `commands/compositions.rs` (`exposure_composition_set`,
  `exposure_composition_reset`), `commands/sessions.rs` (`PhotoResponse.exposure_id`), `commands/templates.rs`;
  `apps/desktop/src/services/bindings.ts` (regenerated); `crates/testkit/tests/suite/p01_storage_identity.rs` (the new
  table, construction-only).
- **Also edited:** `cr13_prediction_cases.rs` normalisation unchanged; `prediction_cases.json` rewritten with
  `PSM_WRITE_CASES=1` (the views gain `quick.composition`, `quick.revision`, `PhoneImage.exposure_id`; no case's prediction
  changes; CR13·C4 stays green once rewritten).
- **Earlier tests expected to change in behaviour:** none.

Guide: `02_architecture.md` §Arrival (the held framing carried), §Compose and render (framing before the photo row),
§Persistence (`held_framings`); `04_change_impact.md` (`apply_frame` / `adopt_frame` ↔ QF2's starting framing; QP6 ↔
QF6); `05_working.md` (`quick.framing_saved`, `quick.framing_carried`).

### Ordered tasks
1. **QF1** the table, the store calls.
2. **QF2** the starting framing (one function shared with arrival's result; see QF2's parity rule).
3. **QF3** the views (phone `QuickRef`, Mac `IncomingShot.framing`; `PhoneImage.exposure_id`, `PhotoResponse.exposure_id`).
4. **QF4** saving and resetting (route, commands; the after-arrival rule).
5. **QF5** the carry-over at arrival and at a late match; **QF6** removal.
6. Bindings; tests; guide.

### Criteria (7 criteria, 15 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR16·C1(a) | the starting framing (suite `cr16_quick_framing.rs`) | `live(a, 1024, 680, J)`; `expose(a, 1)` bound to a shot whose presets are 1:1 with zoom 20 % at position {x: 30, y: 70}; `GET /session` | the bound shot's `quick.composition` has `frame` 1024 × 680, `shape` "1:1", the rect of `zoomed(default_rect(normal, 1:1, named, 1024×680), 20, {30, 70})`; `quick.revision` 0 | QF2, QF3, LV-D24 (4) ("framing opens on the quick picture at once") |
| CR16·C1(b) | the parity of the start | C1(a), then the file filed and taken in (`file`, `arrive`) with no save | the photo's composition values equal C1(a)'s `quick.composition` values exactly | QF2 (the start is what the photo gets) |
| CR16·C1(c) | the Mac's view | C1(a); `session_view_at(store, clock, s)` | `incoming[0].framing` = `{frame: 1024 × 680, values: <C1(a)'s>, revision: 0}` | QF3 |
| CR16·C2(a) | a save before arrival | C1(a); `POST /exposures/<id>/composition {session_id, revision: 0, values: FRAMING}` with an `X-PSM-Request` | 200 `{revision: 1, rev, session}`; the answer's shot has `quick.composition` = FRAMING, `quick.revision` 1; one line `quick.framing_saved exposure=<id> revision=1` | QF4 (a)–(c), SY2 |
| CR16·C2(b) | a stale revision | C2(a); the same with `revision: 0` | `409 composition_changed`; the held framing unchanged | QF4 (c) |
| CR16·C2(c) | invalid values | C1(a); values with `rect.w` 1.2 | `400 composition_invalid`; nothing stored | QF4 (b) |
| CR16·C2(d) | the Mac's command | C1(a); `exposure_composition_set(exposure_id, 0, FRAMING)` (`psm-desktop` inline command test) | the answer's `revision` 1; `session_view_at`'s `incoming[0].framing.values` = FRAMING | QF4, QF8 |
| CR16·C3(a) | carried at arrival | C2(a); `file`, `arrive` | the photo's composition = FRAMING (origin `user`), its place row `frame_by_hand` true; `PhoneImage.composition` given (QP4), `PhoneImage.exposure_id` = the exposure; one line `quick.framing_carried exposure=<id> photo=<photo id>` | QF5, LV-D24 (4) ("the framing set there is the photo's framing when the real picture arrives") |
| CR16·C3(b) | Capture One's frame after it | C3(a); Capture One's preview completed with a 2400 × 1600 JPEG | the composition `frame` 2400 × 1600, `origin` user, state `ok`, the rect's centre within 0.001 of FRAMING's, its pixel ratio within 0.001 of 1 | QF5 + QP4 (P58 keeps fractions) |
| CR16·C4(a) | a late match | `live`; the file filed and taken in first (no exposure yet); then `expose(a, 2)` late-matching it (LR1); `GET /session` | the photo exists with `PhoneImage.quick` true and its composition given; no shot carries `quick.composition` for that exposure (nothing to hold: the photo is framed by the photo routes) | QF3 (only while no photo), QP4 |
| CR16·C5(a) | a save after arrival | C1(a); `file`, `arrive` (no save before); then `POST /exposures/<id>/composition {revision: 0, values: FRAMING}` | 200; the photo's composition = FRAMING, its revision one above its revision at arrival; the answer's `revision` = that photo revision | QF4 (d), LV-D24 (4) (a crop made while the file landed is kept) |
| CR16·C5(b) | the photo changed meanwhile | C1(a); `file`, `arrive`; `POST /photos/<photo>/composition` with other values; then the exposure save of C5(a) | `409 composition_changed`; the photo keeps the other values | QF4 (d) |
| CR16·C6(a) | a retake | C3(a); `POST /retake` on that shot; `live`; `expose(a, 3)` bound to the same shot; `GET /session` | the new exposure's `quick.composition` is the shot's start (C1(a)'s values), `quick.revision` 0, not FRAMING | QF2, QF6 (a held framing belongs to its exposure) |
| CR16·C6(b) | a file that never comes | C2(a); the App's clock + `FIFO_WINDOW_MS` + 1; `expose(a, 4)` | the held framing row is gone with the quick picture (`quick.dropped … reason=never_came`); the exposure route answers `404 not_found` | QF6, QP6 |
| CR16·C7(a) | an older database | `DROP TABLE held_framings`; `kill_and_restart`; then C2(a) | the table exists again and C2(a)'s outcome holds | QF1 (additive, no numbered migration) |

### Delegated choices
- QF2's shared function's home (`mechanisms::composition` or `template_placement`), as long as arrival's result and the
  start come from it (C1(b) checks).
- Whether the carry-over runs inside `adopt_quick_frame`'s caller or right after it (both after the quick frame).

### Notes
- C1(a)'s expected rect is written in the test by calling `default_rect` and `zoomed` (core's public functions), never
  copied numbers.
- C5(a)'s answer `revision` is the photo's, so a phone whose editor opened on the exposure gets a revision it can send
  again to the photo route only after the next view (U2's re-aim handles the pending case).

### Unit test commands
- `cargo test -p psm-testkit --test suite -- cr16_quick_framing:: cr14_quick_picture:: lv10_phone_composition:: cr13_prediction_cases:: p01_storage_identity::`
  (`cr13_prediction_cases` once with `PSM_WRITE_CASES=1`, then without)
- `cd apps/desktop && npm run build` (once), then `cargo test -p psm-desktop --lib exposure_composition` and
  `cargo test -p psm-desktop export_bindings`
- `cargo clippy -p psm-core -p psm-infra -p psm-integrations -p psm-testkit -p psm-desktop --all-targets -- -D warnings`

## Unit 2 — The phone frames on the quick picture (10J LV-D24 (4); QF7, PL v9)

**Unit id:** `CR16·U2` · **Rows:** CR16·C8–C11 · **Changes app files:** yes

### Goal
A tap on a waiting tile that has a quick picture with a framing opens Reframe on that picture; Done shows the framing at
once (a pending action `compose_quick`) and sends it; if the photo has arrived by the time it is sent, it is predicted and
shown on that photo; parity cases 29–30.

### Read first
- `apps/desktop/src/phone/{PhoneApp.tsx, predict.ts, state.ts, api.ts}`, `components/{Dock.tsx (WaitingImage),
  ReframeEditor.tsx, Preview.tsx, PhotoDrawer.tsx}`.
- Tests `phone/__tests__/{cr14_quick_picture.test.tsx, lv10_*.test.tsx (Reframe), cr13_predict.test.ts}`.

### Files
- **New:** `apps/desktop/src/phone/__tests__/cr16_quick_framing.test.tsx` (C8–C10).
- **Edited:** `Dock.tsx` (the tap), `ReframeEditor.tsx` (its picture from a given URL), `PhoneApp.tsx` (the editor's
  subject: a photo or an exposure), `predict.ts` (`compose_quick`, `compose_quick_reset`), `api.ts` (the two routes, the
  new fields), `phone.css` if needed; `cr13_prediction_cases.rs` (cases 29–30) and `prediction_cases.json` (rewritten).
- **Earlier tests expected to change in behaviour:** CR14 `cr14_c10a` only if it asserts that the waiting tile takes no
  tap (planning found it asserts the image and the sweep only); `lv9` waiting-tile tests that assert no tap action on a
  tile **with** `quick.composition` are declared deviations with QF7 as their clause.

Guide: `01_product.md` (framing on the quick picture at once); `02_architecture.md` §The phone server (`compose_quick`);
`04_change_impact.md` (the phone's quick framing ↔ cases 29–30).

### Ordered tasks
1. **QF7** the tap on a waiting tile with `quick.composition` opens `ReframeEditor` on the quick URL.
2. The pending actions `compose_quick` / `compose_quick_reset`: prediction, the re-aim, sending, ends (PL5).
3. Cases 29–30; tests; guide.

### Criteria (4 criteria, 8 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR16·C8(a) | the dock (Vitest `cr16_quick_framing.test.tsx`) | `waitingSession` whose shot A has `quick: {exposure_id: 51, v: 'q1', revision: 0, composition: <1:1 on 1024×680>}`; tap A's tile | Reframe opens; its picture's `src` is `/api/phone/v1/exposures/51/quick?pair=<token>&v=q1` | QF7, LV-D24 (4) ("on the phone … at once") |
| CR16·C8(b) | no framing to offer | the same with `quick: null` (sweep only) | a tap opens nothing (PH6b) | QF3 (a framing needs the quick frame) |
| CR16·C9(a) | Done before the photo | C8(a); move the frame; Done | at once the shot's `quick.composition` shows the new values (the tile's frame), `quick.revision` 1; one `POST /exposures/51/composition` with `{revision: 0, values}` | QF7, PL2 v9 |
| CR16·C9(b) | the photo arrived before sending | C8(a); a move in flight (its answer held); Done (queued); then a view where shot A holds photo 9 with `exposure_id: 51`, `revision` 4; then the move's answer | the shown photo 9's composition has the new values and revision 5 at once; the POST still goes to `/exposures/51/composition` with `revision: 0` | QF7 (re-aimed prediction), QF4 (d) |
| CR16·C9(c) | refused | C9(a); the answer `409 composition_changed` | the shot shows the Mac's framing again; the notice "Framing changed on the Mac. Open Reframe again." | PL5 (b), §6 v8 |
| CR16·C10(a) | Reset | C8(a) after a save (revision 1); Reset, Done | one `POST /exposures/51/composition/reset {revision: 1}`; shown at once with the start values (`resetValues(frame, default_shape)`) | QF4, PH12 |
| CR16·C11(a) | the case file (suite `cr13_prediction_cases.rs`) | cases 29 `compose_quick` (U1 fixture, a live frame, an exposure bound to B, the route with FRAMING) and 30 `compose_quick_reset` (after 29's save) appended | the recorded list equals `prediction_cases.json` (30 cases) | PL3, QF4 |
| CR16·C11(b) | `predict` (Vitest `cr13_predict.test.ts`) | cases 29–30 | `predict(before, action)` equals `after` on the owned fields (B's `quick.composition` values, `quick.revision`) | PL2 v9 |

### Delegated choices
- Whether the editor's subject is a union type or a stand-in `PhoneImage` built from the `QuickRef` (the URL must be the
  quick route's).

### Notes
- Case 30's `before` starts from case 29's saved framing, so the reset changes something (CR13 backlog lesson).

### Unit test commands
- `cargo test -p psm-testkit --test suite -- cr13_prediction_cases::` (once with `PSM_WRITE_CASES=1`, then without)
- `cd apps/desktop && npx vitest run src/phone` · `npm run typecheck`

## Unit 3 — The Mac frames on the quick picture (10J LV-D24 (4); QF8)

**Unit id:** `CR16·U3` · **Rows:** CR16·C12–C14 · **Changes app files:** yes

### Goal
A click on a waiting container (or the waiting tile of an untemplated session) that has a framing opens Compose on its
quick picture; each gesture's save goes to the exposure; once the photo of that exposure is in the workspace the editor is
on that photo and saves go to it; Compose on a photo whose picture is the quick picture shows the quick picture.

### Read first
- `apps/desktop/src/features/compose/{ComposeMode.tsx, useCompositionSaves.ts, editorPicture.ts, ComposeStage.tsx}`,
  `services/compositions.ts`, `features/workspace/{WorkspacePage.tsx (:270–300, :460–470), ContainerGrid.tsx,
  PhotoGrid.tsx}`.
- Tests `features/compose/__tests__/`, `features/workspace/__tests__/cr14_quick_picture.test.tsx`.

### Files
- **New:** `apps/desktop/src/features/compose/__tests__/cr16_quick_framing.test.tsx` (C12–C14).
- **Edited:** `services/compositions.ts` (`canCompose`, `composePreview`: adjusted → quick → embedded;
  `setExposureComposition`), `compose/editorPicture.ts`, `compose/useCompositionSaves.ts` (a save's target),
  `compose/ComposeMode.tsx`, `workspace/WorkspacePage.tsx`, `workspace/ContainerGrid.tsx`, `workspace/PhotoGrid.tsx`.
- **Earlier tests expected to change in behaviour:** compose tests asserting the camera preview note on a photo that has a
  `quick_preview_path` (planning found none; fixtures give `quick_preview_path: null`).

Guide: `01_product.md` (Compose on the quick picture on the Mac); `02_architecture.md` §Frontend structure (the editor's
subject: an exposure, then its photo).

### Ordered tasks
1. **QF8** `composePreview` order; `canCompose` with a quick picture.
2. Opening Compose on a waiting container with `framing`; the save target; continuing on the photo.
3. Tests; guide.

### Criteria (3 criteria, 6 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR16·C12(a) | the workspace (Vitest `cr16_quick_framing.test.tsx`) | a `TemplateView` with `incoming: [{exposure_id: 51, container_id: B, quick_preview_path: '/q/51.jpg', framing: {frame: {w: 1024, h: 680}, values: V, revision: 0}}]`; click container B | Compose opens; the editor's picture `src` is "asset:/q/51.jpg"; its frame values are V | QF8, LV-D24 (4) ("on the Mac … at once") |
| CR16·C12(b) | no framing | the same with `framing: null` | a click opens nothing; the container shows the sweep as CR14 | QF3 |
| CR16·C13(a) | saved to the exposure | C12(a); a nudge (→ key) | one `exposureCompositionSet(51, 0, <V moved>)` call; no `setComposition` call | QF4, QF8 |
| CR16·C13(b) | continued on the photo | C13(a); then the workspace's photos gain photo 9 with `exposure_id: 51`, its composition = the moved values at revision 6; another nudge | the editor is on photo 9 (its picture now photo 9's: the quick picture while it has one); the save is `setComposition(9, <values>)` | QF8 |
| CR16·C14(a) | a photo on its quick picture | a photo with `adjusted_preview_path: null`, `quick_preview_path: '/q/51.jpg'`, `original_preview_path: '/o.jpg'`, a camera frame | `canCompose` true; the editor's picture `src` is "asset:/q/51.jpg"; the camera note is shown | QP4 v9, QF8 |
| CR16·C14(b) | Capture One's preview | the same with `adjusted_preview_path: '/a.jpg'` | the editor's picture is "asset:/a.jpg"; no camera note | QP4 |

### Delegated choices
- How the editor holds an exposure as its subject (a stand-in `Photo` kept out of every photo list and count, or a subject
  type the editor accepts); the rule is QF8's.

### Notes
- The quick picture is the sensor's way round (QP4 notes): the editor shows it unturned; `orientationTransform` applies to
  the embedded JPEG only.

### Unit test commands
`cd apps/desktop && npx vitest run src/features/compose src/features/workspace` · `npm run typecheck`

## Guide files (flow §7A)
- `01_product.md`: framing on the quick picture on both apps at once; Book pending row (10J LV-D24 (4): a framing saved
  after the photo arrived goes to the photo unless it changed meanwhile).
- `02_architecture.md` §Arrival, §Compose and render, §The phone server, §Frontend structure, §Persistence.
- `04_change_impact.md`: CS3 `apply_frame` / P58 `adopt_frame` ↔ QF2's start; QP6 ↔ QF6; the phone's framing ↔ cases
  29–30.
- `05_working.md`: `quick.framing_saved`, `quick.framing_carried`.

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
- `cargo test -p psm-testkit --test suite -- cr16_quick_framing:: cr13_prediction_cases::`
- `cd apps/desktop && npx vitest run src/phone src/features/compose src/features/workspace` · `npm run typecheck`

Only B1–B4 block. Also check, by reading:
- **The start is the arrival's result** (QF2's one function); the carry-over runs after the quick frame and marks the
  framing by hand; nothing else of the binding, placement or files moves (invariant QP, QF).
- **A save never overwrites a photo framing the person changed after the arrival** (QF4 (d)).
- **Removal** of held framings only by QF6.
- **Tests.** The changed earlier tests are exactly those listed (with their clause), plus construction-only ones.

Notes go to `docs/implementation/backlog_corrections/CR16_framing_on_the_quick_picture.md`.

## Manual try-out (the narrative is built from this; LV-D24 (4))
The orchestrator builds the app from this branch for the work Mac (camera helper with `--sdk`). A real session, wireless.
1. **Phone.** Shoot from the phone; at once tap the shot's tile in the dock (it shows the quick picture under the sweep):
   Reframe opens on it. Crop, Done. When Capture One's picture arrives (about 10 s), the crop is the same.
2. **Mac.** Shoot; at once click the shot's container on the Mac: Compose opens on the quick picture. Crop. Keep the editor
   open while the real picture lands: the editor goes on with the photo, the crop kept.
3. **Crop while it lands.** Open Reframe on the phone just after the shutter and press Done about 5–10 s later, as the
   photo arrives: the crop is kept.
4. **Retake.** Crop a quick picture, then Retake that shot: the new shot starts from the shot's usual framing, not the old
   crop.
5. **Camera upright.** Crop the quick picture of an upright photo: when Capture One's picture arrives it asks to
   "Re-frame" (live view is the camera's sideways picture), as before.

## Review log

### 2026-12-01 — implement r1 (claude-opus; launched with `PSM_IMPLEMENTER=claude`)
**Built.** U1 (`b2ca9d21`): table `held_framings` (`ensure.rs::ensure_held_framings`, QF1) with `StoreTx::held_framing`,
`put_held_framing`, `exposure_in_session`, `session_photo_exposures` and `Store::delete_held_framing(s_before)`; QF2's one
function `template_placement::arrival_framing` = CS3's `frame_plan` (now also what `apply_frame` uses) completed by
`mechanisms::template::first_rect` (now also what `adopt_frame_tx` completes a frameless composition with); the views
(`QuickRef.revision/composition`, `PhoneImage.exposure_id`, `IncomingShot.framing: HeldFraming`, `PhotoResponse.exposure_id`
through `SessionView.exposures`); `services/quick_framing.rs` (`held_in`, `carry`, `QuickFraming::save/reset`, QF4 (a)–(d));
the phone routes `POST /exposures/{id}/composition[/reset]` (action POSTs) and the commands
`exposure_composition_set/_reset` → `{revision}`; the carry-over after the quick frame at arrival (`arrival.rs`) and at a
late match (`camera_ledger.rs`); QF6 in `QuickPictures::remove` (never_came, expired; not preview) and `sweep` (24 h after
`updated_at`). U2 (`34a39c00`): a tap on a waiting tile whose `QuickRef` has a composition opens `ReframeEditor` on a
stand-in (`photo_id` −exposure, `src` = the quick route); Done → `compose_quick` / `compose_quick_reset` (predict: the image
of that exposure as a photo save, else the `QuickRef`, else `not_found`; posted to the exposure routes); cases 29–30.
U3 (`1cfe3621`): `canCompose` / `composePreview` adjusted → quick → embedded (`quick` shown unturned); a click on a
waiting container or waiting tile with `framing` opens Compose on a stand-in `Photo` kept in `WorkspacePage` state;
`useCompositionSaves` gained a `save` option, `ComposeMode` sends a stand-in's saves to `setExposureComposition` (revision
from each answer) and its reset to `resetExposureComposition`; when `state.photos` holds the photo of that exposure the
editor switches to it.
**Assumptions** (smallest option consistent with 10J LV-D24 (4) and §5 QF): (1) QF4's reset stores
`composition::reset_values(default_shape, quick frame)` — the photo reset's framing — because QF7 and C10(a) define the
shown reset as `resetValues(frame, default_shape)` and parity (PL3) needs the Mac equal to the phone; "(a reset uses the
start)" is read as "a reset's values need no validation". (2) The carry-over records no undo step (arrival has no history
service; the framing predates the photo); an after-arrival save (QF4 (d)) records one as a photo save does. (3) A row
written at arrival with no save holds the photo's composition values after the step. (4) The start uses the binding's
container presets even if that container already holds a hand-placed photo (arrival would then file it in Condition).
(5) The Mac's `IncomingShot.framing` is given whenever the quick file exists (also in a non-active session's view; a save
there answers 404). (6) Under QF4 (d) with the quick picture already removed, validation is the photo's own (400 alike);
under (c) with neither a quick picture nor a photo, 404. (7) `quick.framing_saved` is logged under (c) only. (8) Phone: the
editor keeps the picture and framing it opened with while open, also when the photo arrives meanwhile (Done then predicts
on the photo). (9) Phone predict: an image of that exposure without `composition` on the wire, or a `QuickRef` without one,
leaves the view as it is. (10) Mac: every waiting tile with a framing opens Compose (also a templated session's Condition
waiting tile, as on the phone). (11) Mac: the stage bar for a stand-in reads "Main 0 of N" (the stand-in is not counted;
`Stage.tsx` untouched).
**Deviations** (§3 Perimeter rule). Construction / compiler-required: `domain/camera.rs` (`HeldFramingRow`),
`domain/session.rs` + `services/sessions.rs` (`SessionView.exposures`), `services/mod.rs`, `services/composition.rs`
(`reset_values`, shared by the photo reset), `mechanisms/template.rs` (`first_rect`), `domain/template.rs` (`TemplateView`
loses `Eq`: `HeldFraming` holds floats), `src-tauri/src/lib.rs` (command registration, the C2(d) inline test), phone
`state.ts` (`framedQuick`), `cr13_predict.test.ts` (C11(b)'s named boundary). Earlier tests changed without changing what
they assert: `cr14_quick_picture.rs` c2a (its "exactly the two fields" now excludes QF3's two new fields) and c2b (compares
`IncomingShot` without `framing`), `p01_storage_identity.rs` (the table), 19 TS fixtures gain `exposure_id: null`, the CR14
workspace test gains `framing: null`, and `remotePhotos.ts` (a remote item's photos) gains `exposure_id: null`. Test shapes:
C9(b)'s action in flight is a shot choice (Free), not a move, and the Mac's view arrives with that action's answer (the
phone starts no read while an action is out, SY3); C9(a)/C9(c)/C10(a) observe the shown framing and revision through a
second Done from a reopened editor; C12(a)'s `src` is `asset:///q/51.jpg` (the compose harness's `previewUrl`); C11(a) is
`cr13_c4a` with 30 cases (as CR15's case 28).

### 2026-12-01 — review r1 (Opus 5.5 as `pipeline-reviewer`): APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED; checkpoints U1 `b2ca9d21`, U2 `34a39c00`, U3 `1cfe3621` (+ close `56fa906e`) in `git log`.
Each commit's paths equal the handoff's declared list for its unit; the out-of-list paths are the disclosed ones
(`domain/{camera,session}.rs`, `services/{sessions,mod,composition}.rs`, `mechanisms/template.rs`, `ports/store.rs`,
`lib.rs`, phone `state.ts`, `cr13_predict.test.ts`, `remotePhotos.ts`, the CR14/p01 tests and 19 TS fixtures). Tree clean.
**Checks (Review mode, once each, one at a time).** `cargo test -p psm-testkit --test suite -- cr16_quick_framing::
cr13_prediction_cases::` 15/15; `npx vitest run src/phone src/features/compose src/features/workspace` 83 files 733/733;
`npm run typecheck` clean. The implementer's closing-gate stamp on tree `1cfe3621` stands (only docs changed since).
**Verified correct (by reading the code each row makes true, then its test).**
- QF2: `template_placement::arrival_framing` = `frame_plan` (now also `apply_frame`'s, same kind/shape/origin/zoom/position
  as before the refactor) completed by `template::first_rect` (now also `adopt_frame_tx`'s frameless branch, same
  `turned_frame(frame, quarter_turns)`). A new photo's stored shape is `default_shape`, so `frame_plan(presets,
  default_shape, default_shape)` is what arrival computes; `split` implies `has_presets`, so the inactive branch never
  diverges. C1(a) computes the rect with core's `default_rect`/`zoomed`; C1(b) compares the arrived photo exactly.
- QF3: `held_in` only for holds, only with the quick row; the phone's `QuickRef` drops with its file; the Mac's
  `IncomingShot.framing` only while `quick_path` is a file. `PhoneImage.exposure_id` / `PhotoResponse.exposure_id` from
  `session_photo_exposures` (latest filed non-duplicate delivery; `final_path` indexed).
- QF4 (`QuickFraming::write`): (a) active session + `exposure_in_session` + quick row or held row → else 404; (b)
  `validate` on the quick frame; (c) `revision == held` → row revision + 1, `SessionChanged`, `quick.framing_saved`;
  (d) row with `photo_id` → `set_at_revision`/`reset_at_revision` at the row's `photo_revision` (a photo save by anyone
  after arrival bumps the photo's revision → 409), then the row's revision + 1 and `photo_revision` = the answer's. Frame
  adoption (`adopt_frame_tx`) does not bump the composition revision, so Capture One's preview alone never refuses a save.
  Routes are `action` POSTs; commands thin (H8).
- QF5 (`carry`): runs only after `adopt_quick_frame` succeeded (arrival) and per late-matched photo (ledger); saves the
  held values with origin user and `photo_place_mark(…, false, true, None)` (frame only, place untouched), one
  `quick.framing_carried`; always records `photo_id`/`photo_revision`. C3(a) fails without the carry (values, by-hand).
- QF6: `remove` deletes the held row for `never_came` and `expired`, not `preview`; `sweep` also deletes rows older than
  24 h by `updated_at`. No other delete path exists.
- U2: `framedQuick` covers shot and `incoming` tiles; Done → `compose_quick[_reset]` posted to the exposure route with
  the opened revision; `predict` aims at the image with that `exposure_id`, else the `QuickRef`, else `not_found`.
  C9(b) proves the re-aim (photo 9 revision 5) and the unchanged target route; C11(a)/(b) parity on 30 cases.
- U3: `composePreview` adjusted → quick (unturned) → embedded; `canCompose` accepts the quick picture only on a camera
  frame; the stand-in lives in `WorkspacePage` state (no list); saves go to `exposureCompositionSet` until
  `state.photos` holds the photo of that exposure, then `setComposition` (C13(a)/(b)).
- Earlier tests changed: CR14 c2a/c2b strip only the new fields; p01 adds the table; fixtures gain `exposure_id: null` /
  `framing: null`. No assertion weakened. H1–H8 hold (no pixel work, no RAW touched, exposure is an existing core concept).
**Assumptions.** None contradicts 10J LV-D24 (4); (1) follows plan row C10(a), which itself calls `resetValues` the start.
**Notes** (`backlog_corrections/CR16_framing_on_the_quick_picture.md`): (1) the Mac's stand-in takes the (d) answer
(the photo's revision) as its next exposure revision, so a second save in the instant between arrival and the
workspace's switch is refused 409 in a session whose container has presets; (2) arrival and the carry-over are separate
transactions (H4-adjacent, as CR14's quick frame); (3) earlier tests changed beyond the plan's "none" (construction only,
declared); (4) QF4 (b)'s "(a reset uses the start)" vs QF7's `resetValues` (plan lesson).
**Lessons for the plans.** QF4 (d) should state which revision the next exposure save carries (the answer's is the
photo's, the check is the held one); a contract that bumps two revisions answers the one the caller sends back.
