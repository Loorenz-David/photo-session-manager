---
phase: CR15_shutter_first
title: The shutter first — the Mac shows the quick picture (its window may read the quick folder; the hover and pinned photo follow the same order); a phone shutter is sent at once, names its shot, carries the tap time, and on the Mac never waits for the pairing's turn nor for a session view; the camera does not focus again after a tap-to-focus that succeeded in the last 10 s; the Mac reuses a session view while nothing changed and logs what each view costs
difficulty: high
projection: no
depends_on: [CR14_quick_picture]
blocked_on: none
---
# CR15 — The shutter first (book 10J LV-D24 (1), (2), (3), (5), (6); changelog D28)

**Tracker:** APPROVED (2026-12-01, opus) — review r1 APPROVED_WITH_NOTES: perimeter = the declared paths of U1 `27de1881`, U2 `d51a152a`, U3 `48717682`, U4 `8ffb269c` (+ close `01c2fe00`, docs only); reviewer run green (suite cr15_shutter_first + cr13_prediction_cases 23/23, desktop asset_scope 2/2, Vitest src/phone + src/components/photo + src/features/search 46 files 459/459, typecheck); implementer's closing-gate stamp stands; all 35 rows have a boundary test that fails on a wrong outcome (C13(a)'s `wait_ms` only at 0, note); capture lane takes no turn and builds nothing before the command, SA1 turn drop before the view, cache keyed (session, rev, valid_until) with every phone action announcing; H1–H8 hold; no assumption contradicts 10J LV-D24; 5 backlog notes.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
Book **10J LV-D24**: (1) the shutter goes first: sent at once, never waiting behind another action on the phone or on the
Mac, the camera fires before anything else is answered; (2) no second focusing after a tap-to-focus that succeeded in the
last 10 s; (3) the Mac shows the quick picture like the phone; (5) the Mac answers faster; (6) the log tells when the
person tapped the shutter on the phone.
(U1) **the Mac shows the quick picture** (§5 **QP3, QP4** as amended v9): its window may read `<data>/quick`; the hover
peek and the search window's pinned photo show adjusted → quick → embedded JPEG like the tile and the stage.
(U2) **the shutter lane on the Mac** (§5 **SF1–SF5**): `/capture` without the pairing's turn, its own repeat memory, its
answer without a session, the exposure bound to the shot the phone named, no capture autofocus after a recent focus,
the tap-time line.
(U3) **faster answers** (§5 **SA1–SA4**): the turn released before the view is built, one view per revision reused,
the view's cost logged and its largest cost removed.
(U4) **the shutter lane on the phone** (§5 **SF6**, PL v9): the capture sent at once with its shot and tap time,
earlier unsent shot choices folded into it, no read after its answer, parity case 28.
**Not here:** framing before the photo row (CR16, §5 QF); a faster Capture One preview (≈ 10 s, Capture One's own);
anything in the live picture's delivery (LM0); the camera body's own shutter focusing (the camera decides).

**Carry-over (CR14 backlog, "the shutter waits behind an action already on its way"):** folded: SF6 sends the capture
outside PL4's queue (U4), SF1 takes it out of the Mac's turn (U2).

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 4 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR15·C<n>(<row>)`. Tests are named after their row (`cr15_c1a_<slug>`, Rust and TypeScript alike).
- **Open details:** read book 10J LV-D24 first, then `master_plan_corrections.md` §5 **SF, SA**, the v9 amendments of
  **SY2, SY3, RQ3, PL2, PL4, PL5, QP4**, §4.16, §6 (v9), §8 (v9); then pick the smallest option with the existing
  components. Record each under **Assumptions**.
- §3's Perimeter rule applies.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR15_shutter_first.md`.
- **Implementer: Claude** (the orchestrator launches with `PSM_IMPLEMENTER=claude`). The plan sets no `implementer:` key.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The Mac shows the quick picture: the asset scope, the hover peek, the pinned photo (QP3, QP4 v9) | 2 | 4 | yes (desktop Rust; TypeScript Mac; guide) |
| U2 | The shutter lane on the Mac: no turn, own repeats, no session, the named shot, no second focus, the tap time (SF1–SF5) | 5 | 15 | yes (Rust core, integrations; testkit; guide) |
| U3 | Faster answers: the turn before the view, one view per revision, the view's cost (SA1–SA4) | 3 | 7 | yes (Rust core, integrations; testkit; guide) |
| U4 | The shutter lane on the phone: sent at once with its shot and tap time, no read after it, case 28 (SF6, PL v9) | 4 | 9 | yes (TypeScript phone; testkit; case file; guide) |
| **Total** | | **14** | **35** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §3 (v9 delta), **§4.16, §5 SF, SA**, the v9 amendments of SY, RQ, PL, QP; CK (the
  phone's clock offset); §6 (v9), §8 (v9), §9.
- Book `10J` **LV-D24** whole, LV-D23 (1), (3); changelog D27, D28.
- `master_plan_live.md` §5 CS1, CS4a, CS5, CS7, PH4, PH5, HB (focus).
- `plans/CR14_quick_picture.md`, `plans/CR13_instant_actions.md` and their Review logs; `backlog_corrections/CR14_quick_picture.md`.
- Guide: `02_architecture.md` §The phone server, §Live camera frames, §Frontend structure.

## What planning found (verified in code)
- **The Mac's window could not read the quick folder.** The setup allows only `<data>/previews` and `<data>/templates`
  (`apps/desktop/src-tauri/src/lib.rs:3591–3595`, the paths built at :3566); quick files live at `AppPaths::quick()` =
  `<root>/quick` (`crates/infra/src/paths.rs:65–67`, created at :42). Every Mac reader of a quick picture goes through
  `previewUrl` → `convertFileSrc` (`services/sessions.ts:112–113`), so each was blocked silently: `ContainerGrid.tsx:40`,
  `PhotoGrid.tsx:15` (`WaitingTile`), `PhotoTile.tsx:24–40` (`Thumb`), `StageImage.tsx:61`. Two more readers of "what a
  photo shows" skip the quick picture: `components/photo/PhotoPeek.tsx:13–20` and `features/search/SearchWindow.tsx:
  162–170` (adjusted → embedded JPEG). The compose editor's picture (`services/compositions.ts:49–59`,
  `compose/editorPicture.ts`) is CR16's. Comparison previews read template example files (`settings/PresetPreview.tsx`),
  not photos.
- **The Mac's template view re-reads after `quick.kept`.** The binding's events are held and emitted after the quick row
  is stored (`camera_ledger.rs:600–638`), and `useTemplateView.ts:24–25` reloads on `session_changed` of its session.
  Nothing to change there.
- **Why the shutter waited (10J LV-D24's log):**
  - phone: `PhoneApp.tsx:227–241` sends the next pending action only when none is in flight, so a capture waits behind
    any action awaiting its answer (PL4, CR14 QP7);
  - Mac: `routes.rs::action` (:263–360) takes the pairing's turn (`shared.requests.turn`, `requests.rs:46–54`) before
    anything, and inside it runs the action **and** `with_session` (:177–196: `build_view` → `phone_view`); the turn
    is dropped only after the response is built (:358);
  - the capture asks the camera to focus every time: `DirectCameraAdapter::capture` sends `af: true`
    (`crates/integrations/src/camera/direct/adapter.rs:1006–1022`; serialized `capture id=<id> af=1`,
    `camera/sidecar/protocol.rs:625–627`); the helper half-presses and waits for the camera's focus report
    (`native/camera-sidecar/src/camera_capture.cpp:114–161`);
  - the adapter already sees every focus outcome (`SidecarEvent::FocusResult` → `FocusOutcome::{Focused, NotFocused,
    …}`, `adapter.rs:752–786`) and has the runtime (and its clock) through `self.runtime` (`runtime.rs:199`).
- **The order hazard of sending the shutter at once.** The exposure is bound to the shot **current on the Mac when the
  camera reports it** (`CurrentShots::bind_exposure`, `current_shot.rs:369–420`, `resolve` then `advance_after_binding`).
  A shutter that overtakes the phone's own pending "choose shot C" would bind to the old shot: a silent misplacement. So
  the capture names its shot (SF3): `NewExposure` already has a `shot` field (`domain/camera.rs:302–309`), set today from
  the current shot.
- **What a view costs.** The store is one `Mutex<Connection>` (`crates/infra/src/sqlite/store.rs:49–51`): every read in
  the app waits for it. `phone_view` (`services/phone_view.rs:241–…`) reads the session and item, then
  `CurrentShots::current` (its own transaction, `settle` included), then one transaction that runs `template_of` →
  `template_rules::settle` again (`template_rules.rs:824–…`: the rules' `property_rules::properties`, which reads the
  item's values and the type's form fields per integration), one place row per Main photo, the quick references, one
  composition per photo; SY6's `metadata` per photo. Planning could not run the owner's data (the log is outside this
  session's folders); the measurement is U3 task 1.
- **The phone's clock offset exists** (CK2, `phone/clock.ts:17–41`, `offset()`), so the tap time can be sent in the Mac's
  clock (SF5).
- **Fixtures by type.** Suite: `cr13_prediction_cases.rs`'s `capture_case` (the direct camera connected with
  `TestApp::with_camera_script(READY)`, `build_u1`, `TestPhone`, `inject("capture.exposed", …)`); the helper's recorded
  commands in `a.fake_sidecar_recording().stdin` (as `lv1_frame_channel.rs:47`, `lv2_phone_http.rs:99–112`); a focus
  outcome by `inject("focus.result", …)` (as `lv1_frame_channel.rs:116–140`); the fake clock `a.clock.advance`; log
  lines through `cr12_sync.rs`'s `Log::capture` inside `psm_testkit::isolation::in_own_process`. Desktop inline tests:
  `cargo test -p psm-desktop --lib`. Mac Vitest: `features/workspace/__tests__/cr14_quick_picture.test.tsx`'s photo
  fixtures. Phone Vitest: `helpers.ts` (`FakeMac` with held answers `env.mac.answer`, `env.mac.posts`, `FakeSocket`
  `clock` replies).

## Shared for all units
- **Suite:** `crates/testkit/tests/suite/cr15_shutter_first.rs` (one `mod` line). It copies `capture_case`'s connect
  loop as `connected()` and `build_u1` (or calls them if made `pub(crate)` in a shared helper; delegated) and adds
  `focus(a, outcome)` (= `a.inject("focus.result", {cmd_id, af: "focused"|"not_focused", point_set: true, total_ms: 5})`
  for a focus requested through `POST /focus`) and `captures(a)` (the `capture id=… af=…` lines of the helper's stdin).
- **Core mechanisms (unit tests allowed):** none (every rule is observable at a boundary).

## Unit 1 — The Mac shows the quick picture (10J LV-D24 (3); QP3, QP4 v9)

**Unit id:** `CR15·U1` · **Rows:** CR15·C1–C2 · **Changes app files:** yes

### Goal
The Mac's window may read `<data>/quick`, so the containers, the waiting tiles, the tiles and the stage show the quick
picture they already ask for; the hover peek and the search window's pinned photo show adjusted → quick → embedded JPEG.

### Read first
- `apps/desktop/src-tauri/src/lib.rs` (:3540–3600, the setup), `crates/infra/src/paths.rs`.
- `components/photo/PhotoPeek.tsx`, `features/search/SearchWindow.tsx` (:150–175), `features/workspace/PhotoTile.tsx`.

### Files
- **Edited:** `apps/desktop/src-tauri/src/lib.rs` (a function `asset_scope_dirs(paths: &AppPaths) -> Vec<PathBuf>`
  that the setup calls for each `allow_directory`; its inline test), `components/photo/PhotoPeek.tsx`,
  `features/search/SearchWindow.tsx`.
- **New:** `apps/desktop/src/components/photo/__tests__/cr15_quick_readers.test.tsx` (C2) (or beside the existing tests
  of these components; delegated).
- **Earlier tests expected to change in behaviour:** none.

Guide: `04_change_impact.md` (a new data folder a page shows ↔ the asset scope list in `lib.rs`; what a photo shows ↔
also `PhotoPeek`, `SearchWindow`).

### Ordered tasks
1. `asset_scope_dirs` = `[previews, templates, quick]` of the App's paths; the setup allows each.
2. `PhotoPeek` and the pinned photo: adjusted → quick → embedded JPEG (the quick picture under no sweep: a peek is a
   glance; the tile keeps the sweep).
3. Tests; guide.

### Criteria (2 criteria, 4 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR15·C1(a) | the scope (`psm-desktop` inline test) | `asset_scope_dirs(&AppPaths::for_dir("/d"))` | exactly `["/d/previews", "/d/templates", "/d/quick"]`, and `"/d/quick"` = `AppPaths::quick()` of the same paths | QP3/QP4 v9, LV-D24 (3) ("the Mac shows the quick picture") |
| CR15·C1(b) | the setup | `lib.rs`'s setup read as text (inline test, `include_str!`) | every `allow_directory(` call takes an element of `asset_scope_dirs(…)`, and there are as many calls as elements (no folder allowed outside the list) | QP4 v9 (one list, so a new picture folder cannot be forgotten) |
| CR15·C2(a) | the hover peek (Vitest) | a photo with `adjusted_preview_path: null`, `quick_preview_path: '/q/51.jpg'`, `original_preview_path: '/o.jpg'` | `PhotoPeek`'s `<img>` `src` is "asset:/q/51.jpg" | QP4 v9 (adjusted → quick → embedded) |
| CR15·C2(b) | the pinned photo (Vitest) | the same photo pinned in the search window | its `<img>` `src` is "asset:/q/51.jpg"; with `adjusted_preview_path: '/a.jpg'` it is "asset:/a.jpg" | QP4 v9 |

### Delegated choices
- C1(b)'s instrument (a text check of the setup, or the setup taking the list through a loop so one call site remains;
  then C1(b) asserts the loop's single call site).

### Notes
- `previewUrl` is mocked in the workspace Vitest as `asset:<path>` (as `cr14_quick_picture.test.tsx`).

### Unit test commands
- `cd apps/desktop && npm run build` (once, the crate needs `dist/`), then `cargo test -p psm-desktop --lib asset_scope`
- `cd apps/desktop && npx vitest run src/components/photo src/features/search` · `npm run typecheck`

## Unit 2 — The shutter lane on the Mac (10J LV-D24 (1), (2), (6); SF1–SF5)

**Unit id:** `CR15·U2` · **Rows:** CR15·C3–C7 · **Changes app files:** yes

### Goal
`POST /capture` is handled outside the pairing's turn with its own repeat memory; the camera command is written before
anything else is built and the answer carries no session; the exposure binds to the shot the phone named; the camera does
not focus again within 10 s of a successful tap-to-focus (also for the Mac's own shutter); the tap time is logged.

### Read first
- `crates/integrations/src/phone/{routes.rs (action, capture, focus, focus_clear), requests.rs, server.rs, wire.rs}`.
- `crates/core/src/services/{current_shot.rs (bind_exposure, resolve, advance_after_binding), camera_ledger.rs
  (exposure_observed), camera.rs (CameraService::capture)}`; `crates/core/src/domain/camera.rs`.
- `crates/integrations/src/camera/direct/adapter.rs` (capture, focus, the FocusResult arm), `camera/runtime.rs`.
- Tests `cr12_sync.rs` (`cr12_c3c`), `cr13_prediction_cases.rs` (`capture_case`), `lv1_frame_channel.rs` (focus results).

### Files
- **New:** `crates/testkit/tests/suite/cr15_shutter_first.rs` (C3–C10) and its `mod` line.
- **Edited:** `routes.rs` (the capture lane; the capture body; `capture.tap`), `requests.rs` (the capture's own lock and
  memory use; `hold_turn`), `server.rs` (`PhoneServer::hold_turn`), `current_shot.rs` (named shots), `camera_ledger.rs`
  (passes the capture id to the binding if not already), `domain/camera.rs` (`FOCUS_FRESH_MS`), `direct/adapter.rs`
  (the last successful focus; `af`; `capture.request`).
- **Earlier tests expected to change in behaviour:** `cr12_sync.rs` `cr12_c3c` (the capture answer has no `session`
  now: SF2; it keeps `rev` and the `capture` message's binding count). Any test asserting `capture id=<id> af=1` after a
  recent `focus.result` Focused is a declared deviation with SF4 as its clause (planning found none).

Guide: `02_architecture.md` §The phone server (the shutter lane; the named shot), §Live camera frames (no capture
autofocus after a recent focus); `04_change_impact.md` (capture AF ↔ the focus outcome memory; the binding ↔ the named
shot); `05_working.md` (`capture.request`, `capture.tap`).

### Ordered tasks
1. **SF1** the capture lane (no turn; its own per-pairing lock around recall → command → store; `hold_turn` for tests).
2. **SF2** the answer `{capture_id, rev}` (no view built).
3. **SF3** the capture body's `shot`; the named shot recorded before the exposure can be bound; `bind_exposure` uses it.
4. **SF4** the adapter remembers the last focus outcome; `af` per SF4; `capture.request`.
5. **SF5** `capture.tap`.
6. Tests; guide.

### Criteria (5 criteria, 15 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR15·C3(a) | the phone server (suite `cr15_shutter_first.rs`) | the direct camera connected; the pairing's turn held (`PhoneServer::hold_turn(token)`); `POST /capture` with `X-PSM-Request: c-1`; at the same time `POST /current` with `X-PSM-Request: c-2` | `/capture` answers 200 while the turn is held, and the helper's stdin has its `capture id=<capture_id> af=` line; `/current` has no answer until the turn is released, then 200 | SF1, LV-D24 (1) ("never waits behind another action … on the Mac") |
| CR15·C3(b) | a repeat | C3(a)'s `/capture` sent again with `X-PSM-Request: c-1` | the same `capture_id`; the helper's stdin still has exactly one `capture` line | SF1 (RQ2 for captures), RQ invariant |
| CR15·C3(c) | the answer | `POST /capture` (no turn held) | the body's keys are exactly `capture_id` and `rev`; `rev` is the Feed's revision at the answer | SF2, LV-D24 (1) ("the answer does not wait for a session") |
| CR15·C4(a) | the named shot | U1 fixture, the Mac's current shot B; `POST /capture {session_id, shot: {container_id: C}}`; the helper's `capture.exposed` for it | the exposure's binding is C (`current_shot.bound … container=C`); the Mac's current shot is the next not taken after C (CS5's `advance_after_binding`) | SF3, LV-D24 (1), CS5 |
| CR15·C4(b) | Free named | current B; `shot: {container_id: null}` | the binding is none (Condition); the current shot is B | SF3 |
| CR15·C4(c) | no shot (an older phone, the Mac) | current B; body `{session_id}` | the binding is B, as today | SF3 (unchanged path) |
| CR15·C4(d) | a named shot not in the template | `shot: {container_id: <a container id of another template>}` | the binding is none (CS3's "a binding to a container no longer in the template counts as `None`") | SF3 |
| CR15·C5(a) | no second focus (the helper's stdin) | `POST /focus`; `focus.result` `af: "focused"`, `point_set: true` for it; the App's clock + 9 999 ms; `POST /capture` | its line is `capture id=<id> af=0`; one line `capture.request capture=<id> af=0 focus_age_ms=9999` | SF4, LV-D24 (2) ("when the person tapped to focus and it succeeded in the last few seconds (10 s), the shutter fires without focusing again") |
| CR15·C5(b) | too old | the same with + 10 001 ms | `af=1`; `capture.request … af=1 focus_age_ms=10001` | SF4 ("otherwise it focuses as today") |
| CR15·C5(c) | focus not found | `focus.result` `af: "not_focused"`; + 1 000 ms; capture | `af=1`; `focus_age_ms=-` | SF4 |
| CR15·C5(d) | a newer focus on its way | C5(a)'s success; then `POST /focus` again (no result yet); capture | `af=1` | SF4 (a newer request replaces the remembered success) |
| CR15·C5(e) | focus cleared | C5(a)'s success; `POST /focus/clear`; capture | `af=1` | SF4 |
| CR15·C6(a) | the Mac's own shutter | C5(a)'s success; `CameraService::new(camera, health).capture()` (the Mac command's path) | `af=0` | SF4 ("also the Mac's own shutter") |
| CR15·C7(a) | the tap time (log, `in_own_process`) | the App's clock at 50 000 when the handler starts; `POST /capture {session_id, tapped_at: 49 700, wait_ms: 12}` with `X-PSM-Request: c-9` | one line `capture.tap capture=<id> request=c-9 tap_to_mac_ms=300 phone_wait_ms=12` | SF5, LV-D24 (6) |
| CR15·C7(b) | no offset on the phone | `tapped_at: null`, `wait_ms: 12`, no request id | `capture.tap capture=<id> request=- tap_to_mac_ms=- phone_wait_ms=12` | SF5 (the clock rule) |

### Delegated choices
- How the named shot is recorded before its exposure can be bound (the capture command written while holding
  `CurrentShots`' lock and the `(capture_id → shot)` entry stored before release, or the capture id chosen before the
  command is sent); the bound of the memory (SF3 says the rule).
- `hold_turn`'s exact shape (a `PhoneServer` method returning a guard, documented "tests and diagnostics").

### Notes
- C3(a) observes the order without wall time: the capture's answer arrives while the turn is held.
- C5's clock is the fake App clock the runtime passes to the adapter (the `focus.result` arrival and the capture both read
  it).

### Unit test commands
- `cargo test -p psm-testkit --test suite -- cr15_shutter_first:: cr12_sync:: cr13_prediction_cases:: lv1_frame_channel::`
- `cargo clippy -p psm-core -p psm-integrations -p psm-testkit --all-targets -- -D warnings`

## Unit 3 — Faster answers (10J LV-D24 (5); SA1–SA4)

**Unit id:** `CR15·U3` · **Rows:** CR15·C8–C10 · **Changes app files:** yes

### Goal
An action's turn ends when its outcome is stored; the session view is built once per revision and reused by every
answer and read at that revision while nothing time-dependent changed; each build logs what it cost; the largest cost
found by measuring is removed.

### Read first
- `crates/integrations/src/phone/routes.rs` (`action`, `with_session`, `build_view`, `session`), `ws.rs` (`Feed::rev`).
- `crates/core/src/services/phone_view.rs`, `current_shot.rs` (`current`, `shot_plan`), `template_rules.rs` (`settle`),
  `property_rules.rs` (`properties`).
- `master_plan_corrections.md` §5 SY1, SY6, SA.

### Files
- **New:** `crates/integrations/src/phone/view_cache.rs` (`ViewCache`, SA2).
- **Edited:** `routes.rs` (the turn released before the view; `with_session` and `session` through the cache;
  `phone.request … view=`), `phone_view.rs` (`phone.view` timings; the cost fix of task 1), and whichever store/service
  file the cost fix touches (declared in the handoff); `cr15_shutter_first.rs` (C8–C10).
- **Earlier tests expected to change in behaviour:** none (answers keep their fields; `phone.request` gains a key at the
  end of the line).

Guide: `02_architecture.md` §The phone server (one view per revision, its invalidation); `04_change_impact.md` (a new
time-dependent part of the phone view ↔ `ViewCache`'s `valid_until`; a state change that announces no `session`
message ↔ the cache's age bound); `05_working.md` (`phone.view`, `view=`).

### Ordered tasks
1. **Measure first (SA4).** Add the `phone.view` line. Build a scaled fixture in a scratch test that is **not committed**:
   400 sessions × 25 photos with deliveries and exposures, the active session templated with two sets whose conditions
   read shop fields, 25 photos with compositions; time `phone_view` and its parts (store lock wait, `current`, the view's
   transaction, file calls). Record the numbers in the Review log, remove the largest cost (candidates: the second
   `settle`, per-photo reads that one query can replace, file calls made while the store lock is held), measure again,
   record. The scratch test is deleted.
2. **SA1** the turn released before the view.
3. **SA2, SA3** the cache and its rules; `view=` on `phone.request`.
4. Tests; guide.

### Criteria (3 criteria, 7 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR15·C8(a) | the phone server (log, `in_own_process`) | U1 fixture; `GET /session` twice, nothing changed between | the bodies are equal; their `phone.request route=/api/phone/v1/session …` lines end `view=built` then `view=cached`; one `phone.view` line | SA2, LV-D24 (5) ("an action's answer no longer costs a full rebuild of the session each time") |
| CR15·C8(b) | an action's answer reused | `POST /current` (its answer at rev r); then `GET /session` at rev r | the action's line ends `view=built`, the read's `view=cached`; the read's `session` equals the answer's | SA2 |
| CR15·C8(c) | a change | `GET /session`; `POST /current` to another shot; `GET /session` | the second read's line ends `view=built` and its `current` is the new shot | SA3 (a) (the revision changed) |
| CR15·C8(d) | time passes for a shot on its way | an exposure bound to B with no file (B `incoming`); `GET /session`; the App's clock + `FIFO_WINDOW_MS` + 1 with no event; `GET /session` | the second read is `view=built` and B is no longer `incoming` | SA3 (b) (`valid_until`), CS4a |
| CR15·C8(e) | the age bound | `GET /session`; the App's clock + `VIEW_CACHE_MS` + 1; `GET /session` | `view=built` | SA3 (c) |
| CR15·C9(a) | the cost line (log, `in_own_process`) | U1 fixture; `GET /session` | one line `phone.view session=<s> rev=<r> ms=<n> current_ms=<n> build_ms=<n> files_ms=<n> photos=<count of the session's Main and Condition photos>` | SA4, LV-D24 (5) ("the Mac answers faster": measured where it goes) |
| CR15·C10(a) | the capture builds no view (log, `in_own_process`) | `POST /capture` | its `phone.request` line ends `view=-`; no `phone.view` line | SF2, SA1 |

### Delegated choices
- The cost fix of task 1 (whatever the measurement shows; the contract SA4 says what must hold after it).
- Where `ViewCache` lives (`Shared`), and its lock (one entry; a build in flight need not be shared).

### Notes
- C8 asserts the cache by its log key and equal bodies, never by wall time (prompt; flow §4: the key is a log line the
  owner reads, so it is an outcome).
- A build that fails is not cached (SY2's "answer without `session`" stays).

### Unit test commands
- `cargo test -p psm-testkit --test suite -- cr15_shutter_first:: cr12_sync:: lv2_phone_http:: lv9_phone_incoming::`
- `cargo clippy -p psm-core -p psm-integrations -p psm-testkit --all-targets -- -D warnings`

## Unit 4 — The shutter lane on the phone (10J LV-D24 (1), (6); SF6, PL v9)

**Unit id:** `CR15·U4` · **Rows:** CR15·C11–C14 · **Changes app files:** yes

### Goal
The phone sends a capture the moment it is made, beside whatever action is in flight, naming the shot the person saw as
current (the earlier pending actions applied) and the tap time in the Mac's clock; earlier unsent shot choices are carried
by it and not sent; its answer starts no read; a refused shot choice the capture already carried says nothing.

### Read first
- `apps/desktop/src/phone/{PhoneApp.tsx (send, the queue effect :227–241, onCapture), predict.ts (capture), state.ts,
  sync.ts (SY3 (4)), api.ts (capture), clock.ts, socket.ts}`.
- Tests `phone/__tests__/{cr14_quick_picture.test.tsx (C11), lv3_main.test.tsx (:353–450), cr13_predict.test.ts}`.

### Files
- **New:** `apps/desktop/src/phone/__tests__/cr15_shutter_first.test.tsx` (C11–C13).
- **Edited:** `PhoneApp.tsx`, `predict.ts`, `state.ts`, `sync.ts`, `api.ts`; `crates/testkit/tests/suite/
  cr13_prediction_cases.rs` (case 28) and `apps/desktop/src/phone/__tests__/fixtures/prediction_cases.json` (rewritten
  with `PSM_WRITE_CASES=1`).
- **Earlier tests expected to change in behaviour:** `lv3_main.test.tsx` `lv3_c14a` (the capture body is now
  `{session_id: 7, shot: {container_id: <current>}, tapped_at: <n|null>, wait_ms: <n>}`: SF6; it keeps the press, flash and
  one POST). Any CR14 test asserting the capture waits behind an earlier action is a declared deviation with SF6 as its
  clause (planning found none: CR14·C11 presses with nothing in flight).

Guide: `02_architecture.md` §The phone server (the capture lane on the phone); `04_change_impact.md` (the phone's capture
↔ case 28 of `prediction_cases.json`).

### Ordered tasks
1. **SF6** the capture outside PL4's one-at-a-time queue; its body; earlier unsent shot choices dropped unsent.
2. **SY3 (4) v9** no read after a capture answer; **PL5 v9** the quiet `shot_filled`.
3. **PL2 v9** `predict` for `capture` uses `action.shot` when given; case 28.
4. Tests; guide.

### Criteria (4 criteria, 9 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR15·C11(a) | the phone (Vitest `cr15_shutter_first.test.tsx`) | current A; a move in flight (`FakeMac` holds the `/photos/<id>/move` answer); press the shutter | one `POST /capture` is sent before the move's answer is released; its body's `shot` = `{container_id: A}` | SF6, LV-D24 (1) ("sent at once, never waits behind another action on the phone") |
| CR15·C11(b) | a choice carried by the capture | a move in flight; tap shot C (queued, unsent); press the shutter; then release the move's answer | the capture's `shot` = `{container_id: C}`; no `POST /current` is ever sent; the shown view: C `incoming`, the current shot the next not taken after C | SF6 (earlier unsent shot choices are carried), PL2 v9 |
| CR15·C11(c) | Free | current Free; press the shutter | the capture's `shot` = `{container_id: null}` | SF6 |
| CR15·C12(a) | no read after the answer | press the shutter; the capture's answer `{capture_id: 'c1', rev: 12}` (no `session`) | no `GET /session` is made after it (`env.mac` request log); the capture stays shown until the `capture` message `exposed` with `rev` 12 and a view at rev 12 (PL5 (a)) | SY3 (4) v9, SA1 |
| CR15·C12(b) | a carried choice refused | a `POST /current` for C in flight; press the shutter (shot C); the current's answer is `409 shot_filled` | no notice is shown; the capture stays shown | PL5 (b) v9 |
| CR15·C13(a) | the tap time | the socket's `clock` reply gives an offset of +250 ms (`t` = 1 000, `mac_ms` = 1 300, the round trip 100 ms); `Date.now()` 5 000 at the press, the request made at 5 012 | the body's `tapped_at` = 5 250 and `wait_ms` = 12 | SF5, SF6, CK2 |
| CR15·C13(b) | no offset yet | no `clock` reply; press | `tapped_at` = `null`; `wait_ms` a number ≥ 0 | SF5 (the clock rule) |
| CR15·C14(a) | the case file (suite `cr13_prediction_cases.rs`, extended) | case 28 `capture_named_shot` appended (as case 26, current B; `POST /capture` with `shot: {container_id: C}`; `after` once the exposure is bound) | the recorded list equals `prediction_cases.json` (28 cases) | PL3, SF3 |
| CR15·C14(b) | `predict` (Vitest `cr13_predict.test.ts`) | case 28 | `predict(before, action)` equals `after` on the owned fields (C `incoming`; the current shot the next not taken after C) | PL2 v9 |

### Delegated choices
- Whether the capture keeps its place in `pending` (yes, PL1: it is shown) while being sent outside the queue (a flag on
  the entry or a separate lane; the rule is SF6's).

### Notes
- C13(a)'s offset is CK2's (`mac_ms − (t + rtt/2)` = 1 300 − 1 050 = 250).

### Unit test commands
- `cargo test -p psm-testkit --test suite -- cr13_prediction_cases::` (once with `PSM_WRITE_CASES=1` after adding the
  case, then without)
- `cd apps/desktop && npx vitest run src/phone` · `npm run typecheck`

## Guide files (flow §7A)
- `02_architecture.md` §The phone server (the shutter lane on both sides; the named shot; one view per revision), §Live
  camera frames (no capture autofocus after a recent focus).
- `04_change_impact.md`: the asset scope ↔ a new picture folder; capture AF ↔ the focus outcome memory; the binding ↔ the
  named shot; the phone view's time-dependent parts ↔ `ViewCache`.
- `05_working.md`: `capture.request`, `capture.tap`, `phone.view`, `phone.request … view=`; recipe "the shutter was late":
  `capture.tap`'s `tap_to_mac_ms` (phone → Mac), `phone.request route=/api/phone/v1/capture ms=` (the Mac), then the
  helper's `capture.exposed`.
- `01_product.md`: the quick picture on the Mac now visible; the shutter fires at once; Book pending row (10J LV-D24 (2):
  "the Mac's own shutter also skips the second focus").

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
- `cargo test -p psm-testkit --test suite -- cr15_shutter_first:: cr13_prediction_cases::`
- `cd apps/desktop && npm run build` then `cargo test -p psm-desktop --lib asset_scope`
- `cd apps/desktop && npx vitest run src/phone src/components/photo src/features/search` · `npm run typecheck`

Only B1–B4 block. Also check, by reading:
- **Nothing is built before the camera command** on the capture path (only the pairing check, the session guard, the
  repeat lookup and the named shot's record) and the capture never takes the actions' turn (SF1, SF2).
- **SA1:** every action's turn ends when its outcome is stored, before its view is built.
- **The cache can only serve a view of the same session and revision, built after the last change it knows of** (SA3).
- **The measurement** (U3 task 1) is in the Review log, with the before/after numbers and the cause removed.
- **Tests.** The changed earlier tests are exactly those listed (with their clause), plus construction-only ones.

Notes go to `docs/implementation/backlog_corrections/CR15_shutter_first.md`.

## Manual try-out (the narrative is built from this; LV-D24)
The orchestrator builds the app from this branch for the work Mac (camera helper with `--sdk`). A real session, wireless.
1. **The Mac shows the quick picture.** Shoot from the phone: the Mac's container (and the large view when you open the
   photo) shows the picture at once, under the sweep, until Capture One's picture replaces it.
2. **Shutter right after a shot change.** On the phone tap a shot (or Next) and press the shutter at once: the camera fires
   at once, and the photo lands in the shot you chose.
3. **Tap to focus, then shoot.** Tap to focus on the phone; when the focus point turns green, press the shutter: the camera
   fires without focusing again (no second focus sound or delay). Wait more than 10 s and shoot: it focuses as before.
4. **Several actions in a row.** Move a photo, choose a shot and press the shutter quickly one after the other: the photo
   is taken at once; everything settles in the background.
5. Bring back that day's log (`~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log`): the
   `capture.tap … tap_to_mac_ms=` lines tell how long each tap took to reach the Mac, `capture.request … af=` whether the
   camera focused, and `phone.view … ms=` what each session read cost.

## Review log

### 2026-12-01 — implement r1 (claude-opus; launched with `PSM_IMPLEMENTER=claude`)
**Built.** U1 (`27de1881`): `lib.rs::asset_scope_dirs` = previews, templates, quick; the setup allows each through one
loop; `PhotoPeek` and the search window's pinned photo show adjusted → quick → embedded JPEG. U2 (`d51a152a`):
`routes.rs::capture` + `fire` is the shutter lane (no turn; per-pairing `RecentRequests::capture_lock` with an id; answer
`{capture_id, rev}`; `ensure_fed` after the command); `PhoneServer::hold_turn` → `TurnGuard`; `wire::CaptureBody` /
`NamedShot`; `CurrentShots::capture_named` / `take_named` (`NAMED_SHOT_MS` 60 000, `NAMED_SHOT_COUNT` 32, cleared by
`clear`); `bind_exposure` binds to the named shot (`in_template`) and advances from it; `direct/adapter.rs::FocusMemory`
(SF4, `FOCUS_FRESH_MS` in `domain/camera.rs`), `capture.request`; `capture.tap`. U3 (`48717682`): SA1 (`drop(turn)` after
the stored outcome, before `with_session`); `phone/view_cache.rs::ViewCache` (`VIEW_CACHE_MS` 2 000) used by
`routes.rs::session_at` for every answer and `GET /session`; `view=` on `phone.request`; `phone_view_build` →
`ViewBuild {view, cost, holds_until}` and `phone.view`. U4 (`8ffb269c`): `onCapture` names its shot, `tapped_at`,
`pressed_at`; reducer `capture-add` drops the unsent shot choices; `sendCapture` sends at once beside the queue (the queue
skips captures; `captureWaiting` for the no-answer resend); `SessionSync.act(…, {sessionless})`; quiet `shot_filled` of a
carried choice; `predict` uses `action.shot`; case 28 `capture_named_shot`.

**U3 task 1 — the measurement (SA4).** Scratch test (deleted, not committed): 400 sessions × 25 photos (399 bulk-inserted
with an exposure and a filed delivery each; the active one through arrival, 25 photos with compositions, adjusted
preview files, an exposure + delivery each within the FIFO window), template "Table" with 8 shots and two sets whose
conditions read shop fields (`custom.extensions is 2` in use, `custom.quantity is 7`). Median of 30 `phone_view` builds:

| | ms | current_ms | build_ms | files_ms |
|---|---|---|---|---|
| before (release) | 0.95 | 0.09 | 0.84 | 0.04 |
| before (debug) | 1.25 | 0.15 | 1.08 | 0.04 |
| one transaction, one settle, batched rows, files after the lock (release) | 0.58 | (in the tx) | 0.53 | 0.03 |
| the same (debug) | 0.79 | (in the tx) | 0.71 | 0.05 |
| + indexes `camera_exposures(session_id, exposed_at)`, `camera_deliveries(exposure_id)` (release) | **0.36** | (in the tx) | 0.30 | 0.03 |

Parts measured alone (release): per-photo place/composition/quick reads 0.39 ms (25 photos × 3 queries: the largest),
`hold_times` 0.24 ms (a scan of every exposure ever recorded: grows with the archive; 0.015 ms with the index),
`CurrentShots::current` 0.09 ms, `shot_keys` 0.03 ms. Removed: the per-photo reads (one query each:
`StoreTx::session_compositions`, `session_place_rows`, `session_quick_pictures`), the second `settle`
(`CurrentShots::current_in` inside the view's transaction), the file calls under the store lock (`assemble` after the
transaction), and the scan (`ensure_view_indexes`). **Finding:** at this scale a view costs ≈ 1 ms, so the owner's 0.6 s
answers were not the view's own work: the remaining candidates are waiting for the store's one connection (other work
holding it) and the turn queue (`phone.request ms` counted the wait for the turn). SA1 and the cache remove the second;
the new `phone.view` line (`ms` vs `build_ms` + `files_ms`; `build_ms` includes waiting for the store) will show the
first in the owner's next log.

**Assumptions** (smallest option, recorded): see the handoff `handoff_CR15_shutter_first_implement_r1.md` §Assumptions
(19 items; the ones a reviewer should look at first: SF3's record under the named-shot lock; SF4's memory keyed to the
newest focus request; `build_ms` includes the store-lock wait; the quick picture's 24 h is not computed in SA3 (b)).

**Deviations.** C8(c) makes its change through the Mac's service (a phone `POST /current` caches its own answer's view
at the new revision, so the next read is `cached` by C8(b)'s rule); C8(d) builds 0.5 s before the window ends and moves
501 ms (so it fails without SA3 (b)); C7(a) uses the App clock's `now` (≥ 50 000) with `tapped_at = now − 300`; C13(a)
asserts `wait_ms = 0` (the phone sends in the same instant as the press); case 28 empties C first (U1's C has a photo).
Earlier tests changed beyond the plan's list: `cr12_c4d` (SA3 (c): the re-read after a template edit advances
`VIEW_CACHE_MS + 1`), `cr13_c3a` (the tail check stops before the new ` view=`), `cr14_c11a` and `lv7_c3a` (the capture
body, SF6). Files outside the lists: `camera/runtime.rs` (`now_ms`), `phone/mod.rs`, `ports/store.rs`,
`sqlite/{store,ensure}.rs`, `phone/socket.ts` (`clockOffset`).

### 2026-12-01 — review r1 (Opus 5.5 as `pipeline-reviewer`): APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED; checkpoints U1 `27de1881`, U2 `d51a152a`, U3 `48717682`, U4 `8ffb269c` (+ close
`01c2fe00`) in `git log`. Each commit's paths equal the handoff's declared list for its unit; the out-of-list paths are
the disclosed ones (`camera/runtime.rs`, `phone/mod.rs`, `ports/store.rs`, `sqlite/{store,ensure}.rs`, `phone/socket.ts`,
`lib.rs` fmt in U2, the four earlier tests). No scratch file is tracked; tree clean.
**Checks (Review mode, once each, one at a time).** `cargo test -p psm-testkit --test suite -- cr15_shutter_first::
cr13_prediction_cases::` 23/23; `npm run build` then `cargo test -p psm-desktop --lib asset_scope` 2/2; `npx vitest run
src/phone src/components/photo src/features/search` 46 files 459/459; `npm run typecheck` clean. The implementer's
closing-gate stamp on tree `8ffb269c` (suite 1869, clippy, fmt, sidecar 2/2, typecheck, npm test 1520) stands: the tree
has changed only in docs since.
**Verified correct (by reading the code each row makes true, then its test).**
- U1: `asset_scope_dirs` = previews, templates, `paths.quick()`; the setup's only `allow_directory` call sits in the
  loop over it. `PhotoPreviewImage` and `PinnedPhoto` choose adjusted → quick → embedded. C2's tests put a quick path
  beside an embedded one, so they fail on the old order.
- SF1/SF2 (`routes.rs::capture`, `fire`): no `requests.turn`. Before the command: handles, `verify`, the request id, the
  per-pairing capture lock (only with an id), `recall`, the body, `guard`, the `CameraService` health checks, and
  `capture_named`'s record. `ensure_fed` and `rev` come after the command. A repeat answers the stored `capture_id` with
  the current `rev`, and no `capture.tap`. The answer is `{capture_id, rev}`. C3(a) fails on the old lane (the capture
  would block on the held turn and time out).
- SF3 (`CurrentShots::capture_named` / `take_named` / `bind_exposure`): the record is written under the `named` mutex
  around the camera command, and `bind_exposure` takes that mutex before its transaction, so the record exists by
  construction. `in_template` turns a foreign container into none. `advance_after_binding` runs from
  `binding.container_id`. A late match keeps the earlier binding. Forgotten at use, at `clear`, after 60 000 ms, beyond
  32. Lock order checked: the HTTP thread holds `named` → adapter `state`/`focus`/`supervisor` (each brief). The tick
  thread releases `supervisor` before `step`, and `step` calls `exposure_observed` without `state` held. No cycle.
- SF4 (`adapter.rs::FocusMemory`): `requested` on every `focus` (the tap, and the clear, which is `focus` with
  `af=false`). The helper answers a clear with `af:"skipped"` → `NoReport` → the success is forgotten. `result` keeps a
  success only for the newest request. `capture_af` gives `af=0` iff age ≤ 10 000. The memory is in the adapter's
  `capture`, so the Mac's `CameraService` path is covered (C6(a)). C5's ±1 ms edges, not-found, newer request and clear
  each assert the exact `af` and the `capture.request` line.
- SF5: `tap_to_mac_ms = started_ms − tapped_at`, where `started_ms` is the App's clock right after the handles; `-` for
  null. C7(a)/(b) assert the exact line.
- SA1 (`routes.rs::action`): `drop(turn)` after the outcome is stored (and after `recall` on a repeat), before
  `with_session`. Every action route goes through `action`.
- SA2/SA3 (`view_cache.rs`, `session_at`): `get` matches session, rev and `now < valid_until`. `put` stores the rev that
  was read before the build. A build that fails stores nothing, and an older rev never replaces a newer one.
  `valid_until` = min(oldest hold `exposed_at + FIFO_WINDOW_MS + 1`, `built_at + 2 000`). Every phone action announces
  synchronously (`current_shots().set`, HandAction moves/retake/classify, `delete_announced`, the composition service
  emits `PhotoChanged`). `AppEventsBridge` raises `rev` inside `emit`, so an action's answer never meets a view older
  than the action. C8(d) builds 0.5 s before the window end and moves 501 ms, so it fails without (b).
- SA4 (`phone_view_build`): one `template_of` (one settle), `current_in` inside the same transaction, batched
  `session_place_rows` / `session_compositions` / `session_quick_pictures` (the same rows and NotFound semantics as the
  per-photo reads), and every `metadata` call in `assemble` after the transaction. Indexes are added by
  `ensure_view_indexes` (additive). The measurement is recorded above with before/after numbers and the causes removed.
- SF6 / PL v9 (phone): `onCapture` names `latest.view`'s current (the shown view), adds via `capture-add` (drops unsent
  same-session `current` entries only), and sends at once through `sendCapture`. The queue effect skips captures.
  `sync.act(…, {sessionless})` reads only if `wanted > shown`. A carried `shot_filled` shows no notice. `predict` binds to
  `action.shot` (`in shots` check, no waiting tile on a filled shot) and moves on with the named shot counted as taken.
  C11(a) fails on the old queue (capture held behind the move).
- Assumptions 1–19: none contradicts 10J LV-D24 or §5 SF/SA. 3, 4, 14 and 17 are the ones that shape behaviour; they go
  to the narrative in plain words.
- H1–H8: no external write (H1); no RAW touched (H2); no pixels (H3); a capture with an id fires once while remembered
  (H4); no UI automation (H5); no commerce (H6); `FOCUS_FRESH_MS` and named shots are generic (H7); the named shot,
  focus memory and view build live in core and the adapter, and the routes stay thin (H8).
**Findings.** None blocking (B1–B4).
**Notes** (`backlog_corrections/CR15_shutter_first.md`): C13(a) tests `wait_ms` only where it is 0; C4(a)'s fixture
cannot tell "move on from C" from "do not move on"; C1(b) is a source-text check; four earlier tests changed beyond the
plan's list (all declared); a view still takes the store lock about five times.
**Lessons for the plans.** (1) A timing row ("request made at 5 012") needs an input the boundary can produce without
counting clock calls; for the phone's capture, the resend path is that input. (2) A named-shot row needs a fixture where
the next untaken after the named shot differs from the current shot. (3) When a request body or log line gains a field,
grep every test that asserts it exactly and list them under "Earlier tests expected to change".
