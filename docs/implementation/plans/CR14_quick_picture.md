---
phase: CR14_quick_picture
title: The quick picture — at the camera's exposure (whoever fired it: the phone, the Mac or the camera body) the Mac keeps the newest live frame as that photo's quick picture and shows it at once, on the Mac (containers, browser, photo view) and the phone (dock, Preview), under the loading sweep, until Capture One's preview exists; a crop made on it is the real photo's crop; the phone's shutter shows its own last frame and moves to the next shot at once; nothing in between from the RAW's built-in JPEG; kept at most 24 h
difficulty: high
projection: no
depends_on: [CR13_instant_actions]
blocked_on: none
---
# CR14 — The quick picture (book 10J LV-D23 (3), changelog D27)

**Tracker:** APPROVED (2026-12-01, opus) — review r1 APPROVED_WITH_NOTES: perimeter = the declared paths of U1 `cb357e23`, U2 `e2d0d641`, U3 `4da326a7` (+ close `42086a1c`, docs only); reviewer run green (suite cr14_quick_picture 13/13, Vitest src/features/workspace + src/phone 55 files 509/509, typecheck); implementer's closing-gate stamp stands; all 30 rows have a boundary test that fails on a wrong outcome; picture order adjusted → quick → embedded → thumbnail in `preview_file`, `Thumb`, `StageImage`; removal only by QP6's three rules; binding/placement/hub/sidecar untouched; H1–H8 hold; no assumption contradicts 10J LV-D23; 5 backlog notes.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
Book **10J LV-D23 (3)**: the live picture at the moment the camera fires becomes the photo's picture at once, on the phone
and on the Mac, whoever pressed the shutter, marked as on its way with the loading sweep until Capture One's styled preview
replaces it; croppable, the crop carried over; where no live picture exists the shot shows the sweep as today; on the
phone the shutter also moves to the next shot at once.
(U1) **kept, stored, passed on, served** (§5 **QP1–QP4, QP6**): the frame at the exposure, its file and row, the
exposure's quick picture before the photo row, the photo's after it, the frame adopted for framing, the order of pictures
served, retention.
(U2) **the Mac shows it** (§5 **QP3, QP4, QP8**): containers, the grid and the stage, with the sweep over it.
(U3) **the phone shows it** (§5 **QP3–QP5, QP7, QP8**): dock and Preview, Reframe on it, the shutter's own frame and the
advance (a CR13 pending action).
**Not here:** a picture from the RAW's built-in JPEG in between (owner: none; the existing embedded-JPEG job is untouched
and stays behind the quick picture); keeping more than one live frame; framing before the photo's file reaches the Mac
(QP5).

**Carry-over (CR12 review, 2026-12-01):** the phone's own shutter (`capture`) does not yet use its answer's `session`
(SY2 answers `{capture_id, rev, session}`, but the capture call is outside `SessionSync.act`), so each shutter press
still costs one read. When this milestone reworks the capture path, route the capture through `SessionSync.act` so its
answer is applied like the other actions.
**Carry-over (CR13 review, 2026-12-01):** (1) `/capture` is an action POST (RQ1/RQ3) and holds the pairing's turn for the
provider's capture call; when reworking the capture path, check the capture's time inside the turn so an action queued
behind a long shutter cannot reach PL5 (d)'s 8 s (keep the turn short, e.g. answer at acceptance). (2) If this milestone
touches `predict.ts`: a composition save re-applied over a view that already holds it adds 1 to `revision` again —
predict the revision only when the view's values differ from the saved ones, or take it from the Mac's view. (3) Give
PL3's case 23 `compose_reset` a non-default framing before the reset if the parity cases are touched.

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 3 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR14·C<n>(<row>)`. Tests are named after their row (`cr14_c1a_<slug>`, Rust and TypeScript alike).
- **Open details:** read book 10J LV-D23 first, then `master_plan_corrections.md` §5 **QP**, SW (amended by QP8), PL (CR13),
  §4.15, §6 (v8), §8 (v8); then pick the smallest option with the existing components and tokens. Record each under
  **Assumptions**.
- §3's Perimeter rule applies.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR14_quick_picture.md`.
- **Implementer: Claude** (the orchestrator launches with `PSM_IMPLEMENTER=claude`). The plan sets no `implementer:` key.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Kept at the exposure, stored, before and after the photo row, the frame for framing, served, removed (QP1–QP4, QP6) | 6 | 13 | yes (Rust core, infra, integrations, desktop commands; bindings; testkit; guide) |
| U2 | The Mac shows it: containers, grid, stage, the sweep over it (QP3, QP4, QP8) | 3 | 6 | yes (TypeScript Mac; CSS; guide) |
| U3 | The phone shows it, frames on it, and its shutter's own frame and advance (QP3–QP5, QP7, QP8; the capture in the case file) | 5 | 11 | yes (TypeScript phone; CSS; testkit; guide) |
| **Total** | | **14** | **30** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §3 (v8 delta), **§4.15, §5 QP**, SW, PB, PL, the v8 notes, §6 (v8), §8 (v8), §9.
- Book `10J` **LV-D23** whole, LV-D21 (1), MC-LV1–MC-LV3; book `10D` MC-27 (composition as fractions of the frame);
  changelog D23, D27.
- `master_plan_live.md` §5 HB1–HB4, CS4a, CS5, PH6a, PH6b, PH6c, PH12; book 10E P58 (the provisional camera frame).
- `plans/CR13_instant_actions.md` (the pending layer U3 builds on) and its Review log.
- Guide: `02_architecture.md` §Live camera frames, §The phone server, §Arrival, §Compose and render.

## What planning found (verified in code)
- **The Mac holds a live frame without any viewer**: the helper starts its live runner as soon as a link is up
  (`native/camera-sidecar/src/main.cpp:576–578`), and `LiveViewHub::publish` stores `newest` before offering to viewers,
  whatever their demand (`crates/core/src/services/live_view.rs:119–150`); `newest()` (:200) returns it; HB1 clears it when
  the source stops. So no rule for pulling is needed (MC-LV2's no-sleep rule already holds) and there is nothing to measure
  beyond one file write per exposure.
- **Where the exposure is**: `capture.exposed` (any association) → the direct adapter → `LedgerService::exposure_observed`
  (`crates/integrations/src/camera/direct/adapter.rs:528–555`) → `CurrentShots::bind_exposure` inserts the exposure row and
  binds it (`camera_ledger.rs:578–597`, `current_shot.rs:361–441`). `LedgerService` is built in two literals in
  `crates/integrations/src/camera/runtime.rs` (:490, :680), where the runtime owns the hub (`live_hub()`, :447).
- **How a photo meets its exposure**: the delivery's `exposure_id` (FIFO or late match) and the photo whose `raw_path` is
  the delivery's `final_path` (CS2, `shot_keys`); arrival inserts the photo with the delivery's session
  (`arrival.rs:300–356`).
- **What a photo shows today**: Mac `Thumb` = thumbnail or adjusted preview, else the camera's embedded JPEG
  (`original_preview_path`, extracted by `OriginalPreviewJob` at arrival, `crates/integrations/src/lib.rs:1658–1712`)
  (`features/workspace/PhotoTile.tsx:22–40`); `StageImage` the same order (`StageImage.tsx:47–60`); the phone's preview
  route serves adjusted → original → thumbnail (`phone_view.rs:311–317`). The quick picture goes between adjusted and
  original (QP4): with a quick picture there is no in-between picture.
- **Framing needs a frame**: compositions are fractions of a frame; P58 already lets a provisional camera frame stand in
  until Capture One's, keeping the fractions and re-fitting only what no longer validates (`crates/infra/src/sqlite/store.rs:
  649–733`, `refit_rect` `mechanisms/composition.rs:165–196`); the phone offers Reframe only while `composition` is given,
  which PH6c ties to the adjusted preview (`phone_view.rs:144–173`).
- **The live frame's shape**: 1024×680 (LV-S1, High), aspect 1.506; the a7R V's RAW is 3:2. Live view is always the
  sensor's way round, so a photo taken with the camera upright is portrait in Capture One and landscape in the quick picture
  (P58 then keeps a default framing or marks a hand framing "Re-frame").
- **The sweep exists only on the phone** (`.ph-photo-wait`, `phone/phone.css:180–220`, SW); the Mac shows a "Processing"
  badge (`PhotoTile.tsx:83`) and no waiting container (`TemplateView` has no exposure on its way, `domain/template.rs:241`).
- **The phone's last frame**: `LiveCanvas` decodes each accepted frame (`components/LiveCanvas.tsx`); nothing keeps its
  bytes after drawing.
- **Fixtures by type**: suite — `lv9_phone_incoming.rs`'s `fixture()` (a templated session, containers, the direct camera),
  `expose(a, n)` and `file(a, n)` / `arrive(a, n)`; `lv5_phone_socket.rs`'s hub driving (`a.live_hub().source_started`,
  `publish(CameraFrame {…})`); `TestApp::complete_render_with(job, bytes)` to finish Capture One's preview with a JPEG of a
  chosen size (`test_app.rs:1046`); `lv10_phone_composition.rs`'s composition route calls. Mac Vitest — the workspace's
  photo fixtures (as `cr8_rule_in_use.test.tsx` builds a `TemplateView`). Phone Vitest — `helpers.ts` (`FakeSocket` frames,
  the stubbed `createImageBitmap`); `URL.createObjectURL` / `revokeObjectURL` are not in jsdom and are stubbed in the test.
  Construction-only: the two `LedgerService` literals; `p01_storage_identity.rs`'s exact table list gains `quick_pictures`;
  `TemplateView { … }` literals gain `incoming: vec![]` (count them with `grep -rn "TemplateView {"` at the start of U1 and
  list them as deviations); TS `TemplateView` fixtures gain `incoming: []` only if the generated type makes it required.

## Shared for all units
- **Suite (U1):** `crates/testkit/tests/suite/cr14_quick_picture.rs` copies `lv9_phone_incoming.rs`'s `fixture`, `expose`,
  `file`, `arrive`, `photo_id`, `view` and adds `live(a, w, h, bytes)` (= `a.live_hub().source_started(Link::Wireless, 1)`
  then `publish(CameraFrame {source: 1, frame_no: n, width: w, height: h, jpeg: bytes, link})`); the frame bytes `J` = a
  1024×680 JPEG made with the `image` crate (`J_LEN` its length); `jpeg(w, h)` for Capture One's previews.
- **Vitest (U2):** the workspace's fixtures; `incoming` entries `{exposure_id: 51, container_id: B | null,
  quick_preview_path: '/q/51.jpg' | null}`.
- **Vitest (U3):** `helpers.ts`; `waitingSession` (a shot on its way) with `quick: {exposure_id: 51, v: 'q1'}`;
  `composedSession` with `quick: true` on its image; `vi.stubGlobal` for `URL.createObjectURL` (returns `blob:frame-<n>`)
  and `revokeObjectURL` (records).
- **Core mechanisms (unit tests allowed):** none (every rule is observable at a boundary).

## Unit 1 — Kept, stored, passed on, served (10J LV-D23 (3); QP1–QP4, QP6)

**Unit id:** `CR14·U1` · **Rows:** CR14·C1–C6 · **Changes app files:** yes

### Goal
At each exposure the Mac keeps the hub's newest frame (unless none or stale) as a file and a row; an exposure on its way
shows it (phone view, Mac template view, its route); the photo that arrives takes it as its picture and its frame;
Capture One's preview replaces it, keeping the crop; it is removed by QP6's rules; an older database gets the table.

### Read first
- `crates/core/src/services/{camera_ledger.rs (:560–610), current_shot.rs (bind_exposure), live_view.rs, phone_view.rs,
  previews.rs (:430–500), arrival.rs (:290–380)}`; `crates/core/src/domain/{camera.rs, template.rs (TemplateView)}`.
- `crates/integrations/src/camera/runtime.rs` (the `LedgerService` literals), `crates/integrations/src/phone/routes.rs`.
- `crates/infra/src/sqlite/{ensure.rs, store.rs (adopt_frame_tx :649–733)}`, `crates/infra/src/paths.rs`.
- `apps/desktop/src-tauri/src/commands/{sessions.rs (PhotoResponse), templates.rs (TemplateViewDto)}`.
- Tests `lv9_phone_incoming.rs`, `lv5_phone_socket.rs`, `lv10_phone_composition.rs`, `p28_composition_foundation.rs`.

### Files
- **New:** `crates/core/src/services/quick_pictures.rs` (+ `mod`); `crates/testkit/tests/suite/cr14_quick_picture.rs` (C1–C6)
  and its `mod` line.
- **Edited:** `camera_ledger.rs` (the hub and the folder; `keep` after the binding), `domain/camera.rs` (the constants),
  `phone_view.rs` (`quick`, `incoming_quick`, `PhoneImage.quick`, the served order, PH6c with a quick picture),
  `domain/template.rs` + `template_placement.rs` (`TemplateView.incoming`), `previews.rs` (drop at the first preview),
  `arrival.rs` (the frame of the quick picture at arrival; the late match's case where it binds), ports and
  `crates/infra/src/sqlite/{ensure.rs, store.rs}`, `crates/infra/src/paths.rs` (the `quick` folder),
  `crates/integrations/src/camera/runtime.rs`, `crates/integrations/src/phone/routes.rs` (the quick route, SY4's cache
  rule), `apps/desktop/src-tauri/src/commands/{sessions.rs, templates.rs}` (`quick_preview_path`, `incoming`);
  `apps/desktop/src/services/bindings.ts` (regenerated).
- **Also edited:** `crates/testkit/tests/suite/cr13_prediction_cases.rs` (its normalisation also writes a non-null
  `quick.v` as `"<token>"`) and `apps/desktop/src/phone/__tests__/fixtures/prediction_cases.json` (rewritten with
  `PSM_WRITE_CASES=1`: the views gain `quick`, `incoming_quick` and `PhoneImage.quick`; no case's prediction changes).
- **Earlier tests expected to change in behaviour:** none (no earlier test publishes a live frame before an exposure; with no
  frame nothing is kept, QP1). CR13·C4 stays green once the case file is rewritten (above).

Guide: `02_architecture.md` §Live camera frames (the newest frame kept at the exposure), §Arrival (the quick picture passed
to the photo), §Compose and render (the provisional frame), §Persistence (`quick_pictures`, `<data>/quick/`);
`04_change_impact.md` (the preview pipeline ↔ the quick picture's removal; what a photo shows ↔ Mac `Thumb`/`StageImage`
and the phone's `preview_file`; the hub's `newest` ↔ QP1); `05_working.md` (`quick.kept`, `quick.none`, `quick.dropped`).

### Core mechanisms
None.

### Ordered tasks
1. **QP2** the table (`ensure_quick_pictures`), the folder, `QuickPictures`.
2. **QP1** `LedgerService` takes `hub.newest()` after `bind_exposure`; keeps it unless none or stale; the log lines.
3. **QP3** the phone view's `quick` / `incoming_quick`, the quick route; the Mac's `TemplateView.incoming`.
4. **QP4** at arrival (and at a late match): `adopt_frame` with the quick picture's size (`source: Camera`); the served
   order; `PhoneImage.quick`; PH6c's composition; `PhotoResponse.quick_preview_path`.
5. **QP6** the drop after the first Capture One preview; the sweep at each exposure and at start.
6. Bindings; tests; guide.

### Criteria (6 criteria, 13 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR14·C1(a) | the ledger (suite `cr14_quick_picture.rs`) | `live(a, 1024, 680, J)`; `expose(a, 1)` (camera-initiated) | the file `<data root>/quick/<exposure id>.jpg` holds exactly `J`; one line `quick.kept exposure=<id> seq=<the frame's seq> age_ms=0 bytes=<J_LEN>` | QP1, QP2, LV-D23 (3) ("whoever pressed the shutter … the camera itself") |
| CR14·C1(b) | no live picture | no source started; `expose(a, 2)` | no file in `quick/`; one line `quick.none exposure=<id> reason=no_live`; the exposure bound as without it (`current_shot.bound` line unchanged) | QP1 ("no live picture at that moment → the sweep only") |
| CR14·C1(c) | a stale frame | `live(…)`; the App's clock + 2 001 ms; `expose(a, 3)` | no file; `quick.none exposure=<id> reason=stale` | QP1 |
| CR14·C2(a) | before the photo row: the phone | C1(a); `GET /session`; `GET /exposures/<id>/quick?pair=…&v=<v>` | the bound shot's `incoming` true and `quick` = `{exposure_id: <id>, v}`; the route answers 200 with `J` and `Cache-Control: private, max-age=31536000, immutable` | QP3, SY4 |
| CR14·C2(b) | before the photo row: the Mac | C1(a); `template_placement::session_view(store, s)`; then the same in an untemplated session | `incoming` = `[{exposure_id: <id>, container_id: Some(<bound container>), quick_preview_path: Some(<the file>)}]`; untemplated: one entry with `container_id: None` | QP3 |
| CR14·C3(a) | at arrival | C1(a); the shutter's file filed and taken in (`file`, `arrive`); the embedded-JPEG job run (the app's tick) | the photo's `PhoneImage.quick` true; its preview route answers `J`; `QuickPictures::for_photo(photo)` = the file; the photo's `original_preview_path` set but not served | QP4 (the order: adjusted → quick → embedded JPEG; "no in-between picture") |
| CR14·C3(b) | the frame | C3(a) | the photo's composition `frame` = 1024 × 680 (`frame_source` camera); its `PhoneImage.composition` is given | QP4 (P58 frame), PH6c amended |
| CR14·C4(a) | a crop made on the quick picture carries over | C3(a); `POST …/composition` with a 1:1 framing `rect {x: 0.3, y: 0.1, w: 0.4 × 680/1024, h: 0.4}` at its revision; Capture One's preview completed with a 2400 × 1600 JPEG (`complete_render_with`) | the composition: `origin` user, state `ok`, `frame` 2400 × 1600, the rect's centre within 0.001 of before, its pixel ratio (w·2400)/(h·1600) within 0.001 of 1; the preview route serves the adjusted preview; `PhoneImage.quick` false; the quick file gone; `quick.dropped exposure=<id> reason=preview` | QP4, QP5, QP6, LV-D23 (3) ("the crop carries over to the real photo") |
| CR14·C4(b) | an upright photo | the same with a 1600 × 2400 preview | the composition's state `needs_review` (visible "Re-frame") | QP4 (P58), §8 v8 |
| CR14·C5(a) | a file that never comes | C1(a) with no file; the App's clock + `FIFO_WINDOW_MS` + 1; `expose(a, 4)` | the first quick file and row are gone (`quick.dropped … reason=never_came`); `GET /session` has no `incoming` for it | QP6 (the not-received case) |
| CR14·C5(b) | a photo Capture One never rendered | C3(a) without a Capture One preview; the App's clock + 24 h + 1 ms; `kill_and_restart` | the quick file and row are gone (`reason=expired`); the preview route serves the embedded JPEG; `PhoneImage.quick` false | QP6 (24 h) |
| CR14·C6(a) | an older database | `DROP TABLE quick_pictures`; `kill_and_restart`; `live(…)`; `expose(a, 5)` | the table exists again; that exposure has its quick file and row | QP2 (additive storage, no numbered migration) |
| CR14·C6(b) | a retake while the quick picture shows | C3(a); `POST /retake` on its shot | the photo is Deleted (as today); after Capture One's preview of it completes the quick file is gone | QP6 ("a retake while a quick picture shows") |

### Delegated choices
- Where the store reads the quick picture of a photo (a join through the delivery's `exposure_id`, or a column written at
  arrival).
- Whether `QuickPictures::sweep` runs inside `exposure_observed` or right after it (both under the ledger's lock).

### Notes
- C4(a)'s rect is a 1:1 crop on the 1024 × 680 frame; on the 2400 × 1600 frame it is 0.4 % off square, so the test proves
  `refit_rect`'s shape rule rather than assuming the two frames share an aspect.
- C1's `age_ms` is 0 because the fake clock does not move between `publish` and `expose`.

### Unit test commands
- `cargo test -p psm-testkit --test suite -- cr14_quick_picture:: lv9_phone_incoming:: lv10_phone_composition:: cr13_prediction_cases::`
  (the last once with `PSM_WRITE_CASES=1`, then without)
- `cd apps/desktop && npm run build` (once), then `cargo test -p psm-desktop export_bindings`
- `cd apps/desktop && npx vitest run src/phone/__tests__/cr13_predict.test.ts`
- `cargo clippy -p psm-core -p psm-infra -p psm-integrations -p psm-testkit -p psm-desktop --all-targets -- -D warnings`

## Unit 2 — The Mac shows it (10J LV-D23 (3) "on the Mac"; QP3, QP4, QP8)

**Unit id:** `CR14·U2` · **Rows:** CR14·C7–C9 · **Changes app files:** yes

### Goal
A container whose exposure is on its way shows its quick picture under the sweep (or the sweep alone when there is
none); an untemplated session shows a waiting tile at the end of Main; a photo whose picture is the quick picture shows it
(not the embedded JPEG) in the grid, the folded strip and the stage, under the sweep; Capture One's preview replaces it
and the sweep goes.

### Read first
- `apps/desktop/src/features/workspace/{ContainerGrid.tsx, PhotoGrid.tsx, FoldedStrip.tsx, PhotoTile.tsx (Thumb,
  PhotoTileFace), StageImage.tsx, Stage.tsx, useTemplateView.ts, workspace.css}`.
- `master_plan_corrections.md` §5 **QP3, QP4, QP8**, SW3.
- Tests `features/workspace/__tests__/` (the fixtures `cr8_rule_in_use.test.tsx` uses).

### Files
- **New:** `apps/desktop/src/features/workspace/__tests__/cr14_quick_picture.test.tsx` (C7–C9).
- **Edited:** `ContainerGrid.tsx`, `PhotoGrid.tsx` (the untemplated waiting tile), `PhotoTile.tsx`, `StageImage.tsx`,
  `workspace.css`.
- **Earlier tests expected to change in behaviour:** none.

Guide: `01_product.md` (the quick picture on the Mac); `02_architecture.md` §Frontend structure (what a photo shows, the
Mac's sweep).

### Core mechanisms
None.

### Ordered tasks
1. `ContainerGrid`: a container with an `incoming` entry shows the quick picture (`asset:` URL as `previewUrl`) with
   `.photo-wait[data-over]`, or `.photo-wait` alone.
2. `PhotoGrid` (untemplated): one waiting tile per `incoming` entry at the end of Main.
3. `Thumb`, `StageImage`: adjusted → quick → original; the sweep over a quick picture.
4. CSS (QP8, SW3's rules in Mac tokens); tests; guide.

### Criteria (3 criteria, 6 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR14·C7(a) | the containers (Vitest `cr14_quick_picture.test.tsx`) | a `TemplateView` with `incoming: [{exposure_id: 51, container_id: B, quick_preview_path: '/q/51.jpg'}]`, B empty | container B shows an `<img>` with `src` "asset:/q/51.jpg" and an element `.photo-wait[data-over]` | QP3, QP8, LV-D23 (3) ("in the shot … Mac workspace containers") |
| CR14·C7(b) | no quick picture | the same with `quick_preview_path: null` | container B shows `.photo-wait` without `data-over` and no `<img>` | QP1, QP8 ("the sweep only") |
| CR14·C7(c) | untemplated | an untemplated session, `incoming: [{51, null, '/q/51.jpg'}]` | the last tile of Main shows "asset:/q/51.jpg" with `.photo-wait[data-over]` | QP3 |
| CR14·C8(a) | a photo with a quick picture | a Main photo with `quick_preview_path: '/q/51.jpg'`, `original_preview_path: '/o.jpg'`, no adjusted; the grid and the stage (it active) | its tile's and the stage's image `src` are "asset:/q/51.jpg" (not "/o.jpg"); each has `.photo-wait[data-over]` | QP4 (the order), QP8, LV-D23 (3) ("browser and photo view") |
| CR14·C8(b) | Capture One's preview | the same photo with `adjusted_preview_path: '/a.jpg'` (and a thumbnail) | tile and stage show the adjusted picture; no `.photo-wait` | QP4, QP8 ("until the real photo arrives") |
| CR14·C9(a) | the CSS (`workspace.css` read as text) | the rules `.photo-wait`, `.photo-wait::before`, `.photo-wait[data-over]` | `.photo-wait` has `pointer-events: none` and a `background` of a token whose `:root` value has relative luminance ≤ 0.65; `::before` is a `linear-gradient` through a white token, `infinite`, 1.2–1.6 s; `[data-over]` has `background: transparent`; a `prefers-reduced-motion` rule stops the band | QP8, SW3 |

### Delegated choices
- Where the sweep element sits in the tile (over the image, inside the tile's frame).

### Notes
- The "Processing" badge stays while the picture is not Capture One's (§6 v8).

### Unit test commands
`cd apps/desktop && npx vitest run src/features/workspace` · `npm run typecheck`

## Unit 3 — The phone shows it, frames on it, and the shutter's own frame (10J LV-D23 (3); QP3–QP5, QP7, QP8)

**Unit id:** `CR14·U3` · **Rows:** CR14·C10–C14 · **Changes app files:** yes

### Goal
A shot on its way shows its quick picture in the dock and the Preview's strip under the sweep; a photo whose picture is the
quick picture shows it under the sweep (dock, Preview) and can be reframed; the phone's shutter shows the phone's own last
frame on the current shot and moves to the next shot at once (a pending capture, CR13), reconciled with the camera's report.

### Read first
- `apps/desktop/src/phone/{PhoneApp.tsx (onCapture, captureReport), predict.ts, state.ts, api.ts}`,
  `components/{LiveCanvas.tsx, Dock.tsx, PhotoImage.tsx, Preview.tsx, PhotoDrawer.tsx}`, `phone.css` (:180–220).
- `master_plan_corrections.md` §5 **QP7, QP8**, PL (CR13), SW.
- Tests `phone/__tests__/{cr6_loading_sweep.test.tsx, lv9_incoming.test.tsx, lv3_main.test.tsx (the shutter)}`.

### Files
- **New:** `apps/desktop/src/phone/__tests__/cr14_quick_picture.test.tsx` (C10–C13).
- **Edited (C14):** `crates/testkit/tests/suite/cr13_prediction_cases.rs` (cases 26–27; the file rewritten with
  `PSM_WRITE_CASES=1`), `apps/desktop/src/phone/__tests__/fixtures/prediction_cases.json`.
- **Edited:** `LiveCanvas.tsx` (`lastFrame`), `predict.ts` (the `capture` action, QP7), `PhoneApp.tsx` (the shutter as a
  pending action; its ends on the `capture` message), `api.ts` (`quickUrl`, the new optional fields), `components/{Dock.tsx,
  PhotoImage.tsx, Preview.tsx}`, `phone.css`; `__tests__/helpers.ts` (fixtures gain the optional fields where a test
  sets them).
- **Earlier tests expected to change in behaviour:** none. The shutter tests of `lv3_main.test.tsx` (:353–450) assert the
  flash, the haptics, the request and the toasts, which QP7 keeps ("Not taken. Try again." on `failed`); a `capture`
  message without `rev` ends the pending capture at the next view applied (PL5 (a)). `cr6_c5e` and `lv9_c4d` give no
  `quick`, so their sweep still ends at `load`. Any other test that reads the current shot right after a press is a
  declared deviation with QP7 as its clause.

Guide: `01_product.md` (the quick picture on the phone; the shutter moves on at once); `02_architecture.md` §The phone server
(the capture as a pending action, `lastFrame`); `04_change_impact.md` (the phone's capture ↔ CS5's advance in
`prediction_cases`).

### Core mechanisms
None (QP7's prediction is in `predict.ts`; its branch is proven at the boundary, C11).

### Ordered tasks
1. **QP3, QP4** the dock's waiting tile and `PhotoImage` with `quick`; the sweep over it (`data-over`).
2. **QP5** Reframe enabled when the image has a `composition` (unchanged rule; the Mac now gives it on a quick picture).
3. **QP7** `lastFrame`; the `capture` pending action (prediction, the local picture, its ends); the object URL kept until the
   Mac's picture loads, then revoked.
4. **QP8** `.ph-photo-wait[data-over]`.
5. Tests; guide.

### Criteria (5 criteria, 11 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR14·C10(a) | the dock (Vitest `cr14_quick_picture.test.tsx`) | a shot `incoming` with `quick: {exposure_id: 51, v: 'q1'}` | its tile shows an `<img>` whose `src` is `/api/phone/v1/exposures/51/quick?pair=<token>&v=q1`, with `.ph-photo-wait[data-over]` | QP3, QP8, LV-D23 (3) ("phone dock") |
| CR14·C10(b) | a photo on its quick picture | an image with `quick: true`, `preview: 'p1'`; the dock and the Preview open on it; its `<img>` fires `load` | dock tile and Preview picture both still show `.ph-photo-wait[data-over]` after `load` | QP8 ("under the loading sweep, until the real photo's preview") |
| CR14·C10(c) | Capture One's preview arrives | then a view where that image has `quick: false`, `preview: 'p2'`; the new `<img>` fires `load` | no `.ph-photo-wait` on either | QP8, SW2 |
| CR14·C11(a) | the shutter with live shown (`FakeSocket` frames, the stubbed `createImageBitmap`, `createObjectURL` → "blob:frame-1") | current A; hold for live; a frame drawn; within 1 000 ms press the shutter (the capture answer held) | at once: shot A's tile shows "blob:frame-1" with `.ph-photo-wait[data-over]`; the current tile is the next shot not taken after A; one `POST /capture` | QP7, LV-D23 (3) ("shows its own last drawn frame and moves to the next shot immediately") |
| CR14·C11(b) | without a live frame | current A; not holding (no frame drawn); press the shutter | at once: shot A waiting (`.ph-photo-wait` without `data-over`, no `<img>`); the current tile is the next shot not taken | QP7 ("no live picture → the sweep only") |
| CR14·C11(c) | the camera refuses | (a); the socket's `capture` message `failed` for that capture id | shot A shows what it showed before; the current tile is A; the toast "Not taken. Try again." | QP7 (b), PL5 |
| CR14·C11(d) | reconciled with the exposure | (a); `capture` `exposed` with `rev` 12; a view `rev` 12 whose shot A is `incoming` with `quick: {51, 'q1'}`; the quick `<img>` fires `load` | shot A shows `/api/phone/v1/exposures/51/quick?…&v=q1`; "blob:frame-1" was revoked; the current tile is the Mac's | QP7 (a), PL5 (a) |
| CR14·C12(a) | Reframe on the quick picture | `composedSession` with `quick: true` on its image; the Preview's ⋯ | "Reframe" enabled; opening it and Done sends one `POST …/composition` | QP5, LV-D23 (3) ("crop and frame on the quick picture") |
| CR14·C13(a) | the CSS (`phone.css` read as text) | `.ph-photo-wait[data-over]` | `background: transparent`; the `::before` band rule of SW3 unchanged; `pointer-events: none` | QP8 |
| CR14·C14(a) | the case file (suite `cr13_prediction_cases.rs`, extended) | two cases appended after case 25: 26 `capture_on_current_shot` (U1 fixture, the direct camera, current B; `POST /capture`, the fake helper's `capture.exposed` for it; `after` = `GET /session` once the exposure is bound) and 27 `capture_in_free` (current Free; the same) | the recorded list equals `prediction_cases.json` (27 cases) | PL3, QP7 (CS5's advance) |
| CR14·C14(b) | `predict` (Vitest `cr13_predict.test.ts`) | cases 26–27 | `predict(before, capture)` equals `after` on the owned fields (B `incoming` and the current shot the next not taken; for Free one more Condition on its way and the current shot the first not taken) | PL2, QP7 |

### Delegated choices
- How long `lastFrame` keeps the bytes (until the next frame, or the next capture).
- Whether the local picture is an `<img>` inside the tile or the tile's own image slot.

### Notes
- The phone's own frame is the one the person saw (after the playout, PB); the Mac's quick picture is the hub's newest at
  the exposure (QP1). Both show the same moment within ≈ 0.2 s; the Mac's replaces the phone's once loaded.

### Unit test commands
- `cargo test -p psm-testkit --test suite -- cr13_prediction_cases::` (once with `PSM_WRITE_CASES=1` after adding the
  cases, then without)
- `cd apps/desktop && npx vitest run src/phone` · `npm run typecheck`

## Guide files (flow §7A)
- `01_product.md`: the quick picture on both apps; the shutter moves on at once; framing on the quick picture; Book pending
  row (10J LV-D23 (3): framing opens once the photo's file reached the Mac).
- `02_architecture.md` §Live camera frames, §Arrival, §Compose and render, §The phone server, §Frontend structure,
  §Persistence.
- `04_change_impact.md`: the preview pipeline ↔ the quick picture; what a photo shows ↔ `Thumb`, `StageImage`,
  `preview_file`; the hub's `newest` ↔ QP1; the phone's capture ↔ the case file.
- `05_working.md`: `quick.kept`, `quick.none`, `quick.dropped`.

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
- `cargo test -p psm-testkit --test suite -- cr14_quick_picture::`
- `cd apps/desktop && npx vitest run src/features/workspace src/phone` · `npm run typecheck`

Only B1–B4 block. Also check, by reading:
- **Nothing else moves.** The exposure's binding, placement, the file's filing and the photo's place are as without a quick
  picture (QP's invariant); the hub, its demand and the sidecar are untouched (only `newest()` is read).
- **The order of pictures** is adjusted → quick → embedded JPEG → thumbnail in `preview_file`, `Thumb` and `StageImage`.
- **Removal** happens only by QP6's three rules, after the adjusted preview is committed.
- **Tests.** The changed earlier tests are exactly those listed (with their clause), plus construction-only ones.

Notes go to `docs/implementation/backlog_corrections/CR14_quick_picture.md`.

## Manual try-out (the narrative is built from this; LV-D23 (3))
The orchestrator builds the app from this branch for the work Mac (camera helper with `--sdk`). A real session, wireless.
1. **From the phone.** Hold for live, frame, press the shutter: the shot shows the picture you just saw at once, with the
   sweep over it, and the next shot is current straight away. About 6–13 s later Capture One's picture replaces it and the
   sweep stops.
2. **From the camera body.** Press the camera's own shutter: within about a second the shot shows the quick picture on the
   phone and on the Mac (container, grid and the large view when you open it).
3. **Crop on the quick picture.** As soon as a quick picture's photo can be opened (a few seconds after the shutter), open
   Reframe on the phone (or compose on the Mac), crop, Done. When Capture One's picture arrives the crop is the same.
4. **Camera upright.** Take one with the camera held upright and crop it on the quick picture: when Capture One's picture
   arrives it asks to "Re-frame" (live view is always the camera's sideways picture).
5. **No live picture.** With live view off (or the camera on Capture One's tether), shoot: the shot shows the sweep and then
   the photo, as today.
6. **A shot that never arrives.** Fire and cancel the transfer on the camera: the quick picture stays as "on its way", the
   "taken but not received" notice shows after a minute, and the tile goes after five minutes.
7. Look at the first quick pictures: if any is dark (the camera blanks its live view at the shutter), say so; the log line
   `quick.kept … age_ms=` tells how old each frame was. Bring back that day's log file:
   `~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log`.

## Review log

### 2026-12-01 — implement r1 (Claude Opus 5.5 as `pipeline-implementer`)
**Built.** U1: `services/quick_pictures.rs` (`QuickPictures {store, folder}`: `keep` decides QP1 — none → `quick.none
reason=no_live`, older than `QUICK_MAX_AGE_MS` at the exposure's `created_at` → `reason=stale` — writes
`<data>/quick/<id>.jpg` then the row, `quick.kept …`; `for_photo`, `for_exposure` (while the file exists), `sweep(now)`
(`expired` > `QUICK_KEEP_MS`, `never_came` past `FIFO_WINDOW_MS` with no photo), `drop_for_photo` (`preview`); row first,
then file); `adopt_quick_frame` / `adopt_for_exposure` (P58's camera frame from the quick picture's size).
`LedgerService` + `live`, `quick_folder`: after `bind_exposure` (whose events are held until the quick row is stored),
`sweep` then `keep`; a late match adopts the frame for the photo already filed and announces `PhotoChanged`. The runtime
sweeps at each ledger bind (start). Table `quick_pictures` (`ensure_quick_pictures`), `AppPaths::quick()`. Arrival adopts
the quick frame after `place_arrival`. `PreviewService.quick` drops the quick pictures of the RAW's photos once a preview
is committed. `phone_view`: `QuickRef`, `PhoneShot.quick` (only while `incoming`), `PhoneSession.incoming_quick`,
`PhoneImage.quick`, `preview_file(photo, quick)` = adjusted → quick → original → thumbnail, PH6c's composition also on the
quick picture; route `GET /exposures/{id}/quick` (`quick_file`, active session only, SY4's rule). `ShotPlan.holds` (each
hold's exposure and container, slot order) feeds `TemplateView.incoming` (`IncomingShot`) and the phone's quick refs.
`PhotoResponse.quick_preview_path` (from `SessionView.quick_previews`), `TemplateViewDto.incoming`; bindings regenerated.
U2: `PhotoTile.tsx` (`showsQuick`, `PhotoWait`, `Thumb` adjusted → quick → original), `StageImage` (quick as the base
layer, kept under the adjusted layer until that one loads, sweep over it), `ContainerGrid` (an empty container with an
incoming entry shows its quick picture or the sweep alone instead of the example), `PhotoGrid` (`WaitingTile`s at the end;
`PhotoPanel` passes Main's (untemplated) or Condition's (templated, Free) entries), `.photo-wait` CSS in Mac tokens.
U3: `api.ts` (`QuickRef`, `LocalPicture`, `quickUrl`, `waitingUrl`, the optional fields), `LiveCanvas.lastFrame()`,
`predict.ts` `capture` (CS5 binding + `advance_after_binding`, Free → Condition/extras waiting tile + first not taken),
`state.ts` (`QUICK_LOCAL_MS`, `pending-accepted`/`awaiting`, waiting tiles' pictures), `PhoneApp.tsx` (the shutter as a
pending action through the queue and `SessionSync.act`: the HTTP answer is acceptance, the `capture` message ends it —
`exposed` at its `rev`, `failed` → dropped + "Not taken. Try again."), `Dock` + `WaitingImage` (the phone's frame kept
on the same `<img>` until the Mac's has loaded, then revoked), `PhotoImage` (the sweep over a quick picture until the
next picture has loaded), `.ph-photo-wait[data-over]`. Cases 26–27 in `prediction_cases.json`.
**Judgment calls.** (1) A photo meets its quick picture through the join (delivery `final_path` = photo `raw_path`, the
delivery's `exposure_id`), no new column. (2) `sweep` runs inside `exposure_observed` under the worker lock, before
`keep`; "at start" = each ledger bind. (3) The binding's events are held until the quick row is written, so the first
read after `SessionChanged` already has it (still one event). (4) `keep(exposure_id, frame, created_at)`: the QP1 decision
lives in `keep`. (5) The drop runs at every committed preview of the RAW, for every photo of it (Deleted included: C6(b));
after the first it finds nothing. (6) `PreviewService.quick` is an optional field set in `App::build` (as `health`).
(7) `TemplateView.incoming` is every CS4a hold in slot order (a container that already holds a photo included; the Mac
draws it only on an empty container); the exposure is the hold's own, the container its slot's binding. (8) The Mac has no
white token: the sweep's base is `--color-accent-600` (#484848, luminance ≈ 0.07) and its band `--color-bg` (#f3f2f2,
≈ 0.89); C9(a) checks the band's token is ≥ 0.85 for "white". In the dark theme the two invert. (9) The Mac also shows
waiting tiles in Condition for a templated session's Free shutters (QP3); the folded strip shows none. (10) The phone's
own frame is kept until the next frame (`Date.now()` stamp) and shown in the tile's own `<img>` (`WaitingImage`); its
object URL is also revoked when the tile stops waiting. (11) A capture answer without `capture_id` (older Mac) ends like
any action. (12) The sweep over a quick picture starts after its first `load` (before, SW2's opaque download placeholder).
**CR13 carry-overs.** (1) Checked: the direct adapter's `capture` only writes the command and answers at acceptance
(`direct/adapter.rs::capture`), so the turn stays short; no change. (2) Applied: `predict` changes nothing for a save the
view already holds (values equal, state ok). (3) Applied: case 23 `compose_reset` saves `values_json()` first.
**Deviations (construction-only, §3 Perimeter rule).** 19 TS fixtures gain `quick_preview_path: null`, 4 `incoming: []`
(the generated types require them); `remotePhotos.ts` gains `quick_preview_path: null`; `p01_storage_identity.rs` gains
`quick_pictures`. Outside the Files lists, needed for the declared changes: `domain/session.rs` + `services/sessions.rs`
(`SessionView.quick_previews`), `integrations/src/lib.rs` (`PreviewService.quick`), `current_shot.rs` (`ShotPlan.holds`),
`PhotoPanel.tsx` (passes the incoming entries). One `TemplateView {` literal (production); no test literal. Changed earlier
test: `lv3_c14f` (renamed `…_never_asks_to_advance`; QP7: the shutter now shows the advance at once; it keeps "no
`/current` is posted"). C2(b) calls `session_view_at(store, clock, s)` (`session_view` reads the system clock; the
fixture's clock starts at 0). C3(a) stores the embedded-JPEG job's outcome with `set_original_preview` (the fixture's RAW
is not a real ARW). Not edited though listed: `Preview.tsx`, `PhotoDrawer.tsx`, `helpers.ts` (`PhotoImage` and
`canReframe` already cover them).


### 2026-12-01 — review r1 (Opus 5.5 as `pipeline-reviewer`): APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED; checkpoints `cb357e23`, `e2d0d641`, `4da326a7` (+ close `42086a1c`) in `git log`; each
commit's paths equal the handoff's declared list for its unit (71 paths over the range; the out-of-list paths are the
disclosed deviations: `domain/session.rs`, `services/sessions.rs`, `integrations/src/lib.rs`, `current_shot.rs`,
`PhotoPanel.tsx`, the construction-only TS fixtures, `remotePhotos.ts`, `p01_storage_identity.rs`, `lv3_main.test.tsx`).
**Checks (Review mode, once each).** `cargo test -p psm-testkit --test suite -- cr14_quick_picture::` 13/13;
`npx vitest run src/features/workspace src/phone` 55 files, 509/509; `npm run typecheck` clean. The implementer's
closing-gate stamp (tree `4da326a7`: suite 1847, clippy, fmt, sidecar 2/2, typecheck, npm test 1510) stands: the tree
since differs only in docs.
**Verified correct.**
- QP1/QP2 (`camera_ledger.rs::exposure_observed`, `quick_pictures.rs::keep`): under the worker lock, after
  `bind_exposure`; `hub.newest()` only (no change to `live_view.rs` or the sidecar); none → `no_live`; `created_at −
  captured_at_ms > 2 000` → `stale`; file before row, a failed row insert removes the file; `quick.kept` line shape. The
  binding's events are held and emitted unchanged after the row (same `SessionChanged`, plus `PhotoChanged` on a late
  match).
- QP3: `TemplateView.incoming` from `ShotPlan.holds` (templated) / `hold_times` (untemplated); `PhoneShot.quick` only
  while `incoming`; `incoming_quick` lengths equal PH6b's counts by construction; route `/exposures/{id}/quick` joins
  `camera_exposures.session_id` = the active session (else 404) through the shared `file` helper (SY4's cache rule).
- QP4: order adjusted → quick → original → thumbnail in `preview_file`; `Thumb` = thumbnail ?? adjusted ?? quick ??
  original (thumbnail is only written beside the adjusted preview, `store.rs:2819`); `StageImage` keeps the quick base
  under the adjusted layer until it loads; `PhoneImage.quick` / PH6c composition on the quick file; arrival adopts the
  quick frame synchronously before the embedded-JPEG job (`adopt_frame_tx` only sets a frame when none exists).
- QP6: drop after `complete_preview` commits (adjusted already stored); sweep at each exposure and at runtime start
  (`expired` > 24 h, `never_came` past `FIFO_WINDOW_MS` with no photo); nothing else deletes.
- QP7: capture through the pending queue and `SessionSync.act` (CR12 carry-over done); HTTP answer = acceptance
  (`awaiting`), `exposed` → answered at `rev`, `failed` → drop + "Not taken. Try again." + one read; `predict` mirrors
  CS5 (bound shot `incoming`, `nextUntaken` from it; Free → one more Condition/extras tile); C14 parity cases 26–27
  suite-recorded. CR13 carry-overs (2) and (3) applied as described.
- Tests: every row's test observes the row's outcome at its boundary and would fail on a wrong one (C3(a) bytes = J
  and ≠ the embedded JPEG; C4(b) cannot pass without the quick frame — the composition POST would be refused; C5(a/b)
  assert the exact reason line; C11(d) asserts nothing revoked before `load`). `lv3_c14f`'s change carries QP7 as its
  clause, as the plan allowed.
- H1–H8: no external write, RAW untouched, the frame stored as received (no pixel work), idempotent insert/delete,
  core vocabulary only (`quick_pictures` keyed by exposure), logic in core with thin routes/commands.
- Assumptions 1–13: within the Delegated choices or the QP text; none contradicts 10J LV-D23.
**Notes (→ `backlog_corrections/CR14_quick_picture.md`).** (1) A crash between the quick file write and its row
leaves a file no rule removes. (2) If the Mac kept no quick picture but the phone showed its own frame, the phone's frame
leaves when the Mac's view lands (sweep alone) rather than staying until a Mac picture loads. (3) The shutter now waits
its turn behind an action still in flight (PL4 order). (4) Mac sweep in the dark theme is a light tile with a dark band
(assumption 7). (5) `previews.rs`'s drop loop uses `?` on `photos_for_raw`, so a store read error there would skip the
preview's `PhotoChanged` events.
