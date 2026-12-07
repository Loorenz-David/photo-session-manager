---
phase: CR23_phone_sessions
title: Sessions from the phone, first part — one set of session actions for the Mac and the phone (search, open sessions, open, leave, finish); the Mac window following a session the phone opens or leaves ("Opened on the phone"); the phone's Sessions screen (search, open sessions with small covers, open at the tap, ‹ SKU); Done in place of Next after the last shot and the Menu's Arranged — next / Sessions
difficulty: high
projection: no
depends_on: [CR22_instant_everywhere]
blocked_on: none
---
# CR23 — Sessions from the phone, first part (changelog D32; book 10J LV-D26 (1)–(3), (6)–(8))

**Tracker:** APPROVED (2026-12-06, opus) — review r1 APPROVED_WITH_NOTES: perimeter = the 36 declared paths (`e85fcefd^..39e32e7c`); Review-mode Rust 49/49 and vitest 56 files / 520 ✓ on clean `c3ca20a2`; all 51 rows have a boundary test that fails on a wrong outcome; SX1 holds (the Mac's three commands and the six phone routes call `session_actions`); no file under `src/phone/__tests__/` changed but the two new ones; no timer reads; the phone's session actions ride its one lane; no assumption contradicts LV-D26 / §5 SX, MF, PS; H1–H8 hold; 5 new backlog notes (`backlog_corrections/CR23_phone_sessions.md`); handoff `handoff_CR23_phone_sessions_review_r1.md`.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
(U1) **one set of session actions** (§5 **SX1–SX7**): a Tauri-free module the Mac's commands and the phone's routes both
call — search sessions (title, SKU or barcode), the open sessions page, a session's small cover, open, leave, finish
(arrange and leave) — with request ids, the session guard, one `action.done` line and the event that tells the Mac
window.
(U2) **the Mac follows** (§5 **MF1–MF4**): a session the phone opens or leaves moves the Mac window (and nothing is
switched twice); "Opened on the phone".
(U3) **the phone's Sessions screen** (§5 **PS1–PS6**): shown when no session is open and from ‹ SKU; search, open
sessions newest first with small covers, open at the tap.
(U4) **Done and the Menu** (§5 **PS7–PS8**): Next becomes Done after the last shot (same element, same size); Done and
Menu → Arranged — next finish the session and show the Sessions screen with the search ready; Menu → Sessions.
**Not here** (CR24): items to start a session for, New item, the set-fields step, the barcode scan; the Mac's item
search and New session dialog stay on their current commands until CR24 moves their Rust bodies.

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 4 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR23·C<n>(<row>)`. Tests are named after their row (`cr23_c1a_<slug>`, Rust and TypeScript).
- **Open details:** read book 10J LV-D26 and changelog D32 first, then `master_plan_corrections.md` §5 **SX, MF, PS**
  and the v13 notes on **IA, PH4, SY**, then §4.22, §6 (v13), §8 (v13); then the smallest option. Record each under
  **Assumptions**.
- §3's Perimeter rule applies.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR23_phone_sessions.md`.
- **Implementer: Claude** (the orchestrator launches with `PSM_IMPLEMENTER=claude`). The plan sets no `implementer:` key.
- **Never in the suite:** the camera, Capture One, the phone hardware, Shopify, OpenAI, the network.
- **No file under `apps/desktop/src/phone/__tests__/` changes** (the phone's earlier tests run against a Mac whose
  `hello` lacks `sessions`, so they see today's phone, PS1). `prediction_cases.json` and `mac_prediction_cases.json` stay
  as they are.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The shared session actions and the phone's session routes (SX1–SX7) | 7 | 21 | yes (core, infra, integrations, desktop commands; suite) |
| U2 | The Mac follows (MF1–MF4) | 2 | 8 | yes (App, shell; vitest) |
| U3 | The phone's Sessions screen and ‹ SKU (PS1–PS6) | 5 | 14 | yes (phone; vitest) |
| U4 | Done and the Menu (PS7–PS8) | 2 | 8 | yes (phone; vitest) |
| **Total** | | **16** | **51** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §3 (v13 delta), **§4.22, §5 SX, MF, PS**, the v13 notes on IA, PH4, SY, §6 (v13), §8 (v13);
  §5 **IA** (IA1, IA3, IA5, IA9 as amended), **PL** (v12 note), **SY1–SY4**, **AX**, **SV**.
- `plans/CR22_instant_everywhere.md` and its Review log (the lanes, the phone's send loop now on `lib/instant/`).
- Book `10J` LV-D18, LV-D26 (the contract); `11` "Instant actions, one standard"; `04` S-B / S-E (where captures go);
  `10H` §6 (a remote item is never the capture folder).
- Guide: `02_architecture.md` §Capture target switches, §Events, §The phone server; `04_change_impact.md` §The phone,
  §Instant actions.

## What planning found (verified in code, 2026-12-06)
- **The phone with no active session** shows only `TEXT.noSession` (`phone/PhoneApp.tsx:681–685`). It always follows the
  Mac's active session (`GET /session`, `phone/routes.rs` `session` ~:578–592, built by `session_at` ~:210–251; the
  socket's `session` message on `ActiveSessionChanged`, `phone/ws.rs` ~:162–165). Every action POST is guarded
  `session_id == active` (`routes.rs` `guard` :127–133) and runs inside `action` (:316–430: the pairing's turn, the
  phone's request memory, the answer with `rev` and `session`, SY2). `FEATURES` is `[&str; 5]` (`phone/wire.rs:212`);
  `lv2_phone_http.rs:260` asserts that exact list.
- **The phone's send loop** (`PhoneApp.tsx` ~:264–285): before sending, an action is predicted on
  `shownOf(mac, pending before it)` and refused locally as `session_changed` when that is `null`; `act` (:291–300) refuses
  with no view. Session actions must not go through these two checks (PS3). A capture goes beside the lane, at once
  (SF6), and stays pending until its camera report (QP7, AX).
- **Next** is drawn only in `phone/components/ControlBar.tsx` (`.ph-next`, `data-testid="next"`, label from
  `state.ts` `nextStep` :373–379: "Next shot" / "Free shot"). No other component shows it. The Menu is
  `components/ItemDrawer.tsx` (Guides, Simplified view, "Fill item properties").
- **The top-left of the live screen** is `Stage.tsx`'s `.ph-top-row` (:251–262: the mode pill; hidden in simplified view,
  SV2; `pointer-events: none`, so a button there needs its own `pointer-events: auto` and must stop the pointer from
  reaching the stage's tap-to-focus, as the AF chip's × does at :256–259).
- **Switching** (`crates/integrations/src/session_switch.rs`): `open` / `leave` take `AppHandles` only (Tauri-free). With
  a camera that does not shoot through Capture One the call returns once the filing target is stored (A16) and Capture
  One follows on its own thread; with a tethered one it waits. `SessionsService::store_target` emits
  `ActiveSessionChanged` only when the active session changes (`sessions.rs` ~:163–181); `activate` on a remote item
  changes nothing and returns `Ok` (~:236–245); `activate` of the session already active still runs Capture One's switch.
- **The Mac's activation is route-driven only**: `App.tsx` `useCaptureTarget` (:97–125) calls `activateSession` when the
  capture target (`captureTarget(nav)`, `features/conversations/visit.ts`) becomes a session and `deactivateSession` when
  it becomes none (also on Settings / Health); `useResumeActiveSession` (:133–147) reads `activeSession()` once at
  launch. **Nothing listens to `active_session_changed`** (emitted at `src-tauri/src/lib.rs:3163–3165`). A follower that
  only navigated would make `useCaptureTarget` activate the session again (a second Capture One switch) or deactivate it
  on a leave.
- **The Mac's Sessions page** reads `sessions_page` → `commands/sessions.rs` `session_page` (:496–517, private to the
  desktop crate) → `SessionsService::page` / `list` (`core/services/sessions.rs` ~:583–720): the query matches title or
  SKU only; newest created first; `PAGE_SIZE` 25 (`mechanisms/remote.rs:57`). `SessionListRecord` has no barcode (one
  construction, `infra/sqlite/store.rs:2679`).
- **Covers**: a row's `cover_preview_path` is the full adjusted (or original) preview of Main photo 1. A 640 px
  `thumb-<generation>.jpg` is written beside each adjusted preview (`core/services/previews.rs:458–459`,
  `infra/previews_store.rs:10–18`) and stored as the photo's `thumbnail_path`. `phone_view::preview_token` gives SY4
  versions. No phone route serves covers.
- **Arranged — next**: `instant::arrange` (`instant.rs:301–317`) → `arranged::arrange` (mark arranged, queue research).
  The Mac's Header (`Header.tsx` `arrangeAtTap` :52–77) navigates to `#/` and opens New session, then sends the arrange on
  the session's lane; the route change makes `useCaptureTarget` leave.
- **App-level tests mock `@/services/events` with a factory** (12 files render `App`, e.g.
  `shell/__tests__/h4_capture_target.test.tsx:45–56`). A new listener imported from that module must be subscribed
  through a promise with a `catch`, as `shell/CaptureToasts.tsx:14–24` does (CR19 precedent), so those files keep
  rendering unchanged.
- **Fixtures by type.** Rust: `TestApp` + `TestPhone` (`crates/testkit/src/phone.rs`) with the collecting event sink;
  remote items as `h4_remote_workspace.rs:38–39` builds them (`Remote(ShopOnly)`); items with a barcode through
  `ItemsService::create_local(…, Some(barcode))`; a thumbnail is a file the test writes and stores as the cover photo's
  `thumbnail_path`. Mac vitest: `h4_capture_target.test.tsx`'s App harness (mocked `services/sessions`, a controllable
  `activateSession`). Phone vitest: `helpers.ts` (`FakeMac` with `hello.features` set by the test, `answers`, `hold` /
  `releaseOne`, `FakeSocket`), `chairSession` and friends.

## Shared for all units
- **Suites:** `crates/testkit/tests/suite/cr23_session_actions.rs` (U1, + `mod` in `suite/main.rs`); vitest
  `features/shell/__tests__/cr23_mac_follows.test.tsx` (U2), `phone/__tests__/cr23_sessions_screen.test.tsx` (U3),
  `phone/__tests__/cr23_done_and_menu.test.tsx` (U4).
- **Core mechanisms (unit tests allowed):** `phone/sessions.ts` `targetOf` (PS2's fold) — input → output on the real
  function, at most one test per PS2 case.

## Unit 1 — The shared session actions and the phone's session routes (SX1–SX7)

**Unit id:** `CR23·U1` · **Rows:** CR23·C1–C7 · **Changes app files:** yes

### Goal
`psm_integrations::session_actions` holds search, the open sessions page, the cover, open, leave and finish (SX1–SX7);
the phone gains six routes over it (§4.22) and the feature `sessions`; the Mac's `sessions_page`, `session_activate` and
`session_deactivate` call it; a phone open, leave or finish emits `AppEvent::PhoneOpenedSession`, which the Tauri bridge
forwards as `phone_opened_session`.

### Files
- **New:** `crates/integrations/src/session_actions.rs`; `crates/testkit/tests/suite/cr23_session_actions.rs` (+ `mod`).
- **Edited:** `crates/integrations/src/lib.rs` (`pub mod session_actions;`), `crates/integrations/src/phone/{routes.rs,
  wire.rs}`; `crates/core/src/events.rs` (`PhoneOpenedSession`), `crates/core/src/error.rs` (`RemoteItem`, code
  `remote_item`), `crates/core/src/domain/session.rs` (`SessionListRecord.barcode`), `crates/core/src/services/sessions.rs`
  (`list` matches the barcode), `crates/infra/src/sqlite/store.rs` (the record's barcode);
  `apps/desktop/src-tauri/src/lib.rs` (the bridge arm), `apps/desktop/src-tauri/src/commands/sessions.rs`
  (`session_page` moved; the three commands call the module).
- **Earlier tests expected to change in behaviour:** `lv2_phone_http.rs:260` (the `hello` features list gains
  `"sessions"` at its end; the first five unchanged).

Guide: `02_architecture.md` §Capture target switches (a switch from the phone), §Events (`phone_opened_session`), §The
phone server (the session routes); `05_working.md` (the routes, the `action.done … by=` line).

### Ordered tasks
1. `SessionListRecord.barcode` (the item's barcode, `NULL` → `None`) and `list`'s query match on it (SX2).
2. `session_actions.rs`: `search_sessions`, `session_page` (moved from the desktop crate, unchanged), `open_sessions`,
   `cover`, `open`, `leave`, `finish` (SX2–SX6), the log line (SX7). `finish` calls `arranged::arrange` then
   `session_switch::leave` (not `instant::arrange`, whose memory is the Mac's).
3. `Error::RemoteItem` → `code_and_data` `remote_item`; `wire::error_code` → `(409, "remote_item")`.
4. `AppEvent::PhoneOpenedSession {session_id: Option<i64>}`; the Tauri bridge arm emits `phone_opened_session`
   `{session_id}`.
5. The routes (§4.22): the two GETs through `api`, the cover through `file` (SY4), the three POSTs through `action`
   (RQ1–RQ3, SY2: their answers carry `rev` and `session`); `FEATURES` gains `"sessions"`.
6. The Mac's commands: `sessions_page` → `session_actions::session_page`; `session_activate` →
   `session_actions::open(h, RequestOrigin::Mac, None, id)`; `session_deactivate` → `leave(h, Mac, None, None)`. Their
   Tauri signatures and answers do not change (no `bindings.ts` change).

### Criteria (7 criteria, 21 rows)
Fixture: a `TestApp` with a camera that does not shoot through Capture One (the fake capture runtime the `lv2_phone_*`
suites use) and the collecting sink; sessions A (SKU `PSM-4412`, title "Armchair", open, active), B (SKU `PSM-4413`,
title "Oak table", published), C (SKU `PSM-4414`, title "Stool", item barcode `7350012345678`, open); a paired phone.

| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR23·C1(a) | `GET /sessions/search?q=4412` | the fixture | `rows` = [A] (A's id, `sku`, `title`, `item_type`, `photos`, `published: false`, `arranged`, `cover`) | SX2, LV-D26 (1) |
| CR23·C1(b) | the same, `q=oak` | the fixture | `rows` = [B] with `published: true` (any status) | SX2, LV-D26 (1) ("a published one can be opened") |
| CR23·C1(c) | the same, `q=7350012345678` | the fixture | `rows` = [C] (found by the item's barcode) | SX2, LV-D26 (1) |
| CR23·C1(d) | `session_actions::session_page` (the Mac's Sessions page body) | filter Open, query `7350012345678` | one group, its rows = [C] | SX2, SX3 (one search for both) |
| CR23·C2(a) | `GET /sessions?page=1` | 27 open sessions created one after another and B published | 25 rows, newest created first, B absent; `page: 1`, `pages: 2` | SX3, LV-D26 (1) ("open sessions, newest first") |
| CR23·C2(b) | `GET /sessions/{C}/cover?v=<C's row cover>` | C's Main photo 1 with a written `thumbnail_path` file | 200, the thumbnail file's bytes, `Cache-Control: private, max-age=31536000, immutable`; without `v` the same bytes with `no-store` | SX4, SY4 |
| CR23·C2(c) | the cover route | A's Main photo 1 with an adjusted preview file and no thumbnail | A's row `cover: null`; the route answers 404 (never the preview's bytes) | SX4 ("never full previews") |
| CR23·C3(a) | `POST /sessions/{C}/open` with `X-PSM-Request: p-1`, sent twice | A active | C active; both answers `session.id == C` with `rev`; the second logged `repeat=true`; exactly one `PhoneOpenedSession {Some(C)}` in the sink | SX5, SX7, RQ2 |
| CR23·C3(b) | the same for a session whose item is `Remote(ShopOnly)` | A active | 409 `remote_item`; A still active; no `PhoneOpenedSession` | SX5, 10H §6 |
| CR23·C3(c) | `POST /sessions/999999/open` | A active | 404 `not_found`; A still active | SX5 |
| CR23·C4(a) | `POST /session/leave {session_id: A}` with an id | A active | no active session; the answer's `session` is `null`; one `PhoneOpenedSession {None}` | SX6, LV-D26 (8) |
| CR23·C4(b) | `POST /session/leave {session_id: C}` | A active | 409 `session_changed`; A still active; no event | SX6, PH4 |
| CR23·C4(c) | `POST /session/finish {session_id: A}` with an id | A active, not arranged | A's `arranged_at` set; answer `research_queued` (false without research); no active session; one `PhoneOpenedSession {None}` | SX6, LV-D26 (2) |
| CR23·C4(d) | `POST /session/finish {session_id: C}` | A active | 409 `session_changed`; C not arranged; A still active | SX6, PH4 |
| CR23·C5(a) | `session_actions::open(h, Mac, None, C)` (the Mac's `session_activate` body) | A active | C active; no `PhoneOpenedSession` in the sink | SX5, SX7, MF3 |
| CR23·C5(b) | `session_actions::leave(h, Mac, None, None)` (the Mac's `session_deactivate` body) | C active | no active session; no `PhoneOpenedSession` | SX6, MF3 |
| CR23·C6(a) | the log | C3(a)'s first call | `action.done kind=session_open subject=sessions request=p-1 ms=<integer> outcome=ok by=phone` | SX7, IA9 |
| CR23·C6(b) | the log | C4(b) | `action.done kind=session_leave subject=sessions request=<its id> ms=<integer> outcome=refused:session_changed by=phone` | SX7 |
| CR23·C6(c) | the log | C5(a) | `action.done kind=session_open subject=sessions request=- ms=<integer> outcome=ok by=mac` | SX7 |
| CR23·C7(a) | `GET /hello` | — | `features` = `["live", "capture", "focus", "current_shot", "move", "sessions"]` | PS1, LV-D18 (append only) |
| CR23·C7(b) | the phone socket | the phone's socket open, A active; a photo of C classified on the Mac | no message reaches the socket (no new broadcast for sessions that are not active) | D32 ("nothing may slow either side"), SX7 |

### Delegated choices
- The DTO and handler names inside `wire.rs` / `routes.rs` beyond §4.22's list.
- Where `search_sessions` cuts (the list's order, at most `PAGE_SIZE`).

### Unit test commands
- `cargo test -p psm-testkit --test suite -- cr23_session_actions:: lv2_phone_http::`
- `cargo check -p psm-desktop`

## Unit 2 — The Mac follows (MF1–MF4)

**Unit id:** `CR23·U2` · **Rows:** CR23·C8–C9 · **Changes app files:** yes

### Goal
`usePhoneFollow` in `App` listens to `phone_opened_session` and moves the window as MF2 says; `useCaptureTarget` gains
`follow(target)` (the followed target counts as already switched) and a count of its own unanswered switches.

### Files
- **New:** `apps/desktop/src/features/shell/usePhoneFollow.ts`; `features/shell/__tests__/cr23_mac_follows.test.tsx`.
- **Edited:** `apps/desktop/src/App.tsx` (`useCaptureTarget` `follow` and in-flight count; the hook's call; the two dialogs'
  setters), `apps/desktop/src/services/events.ts` (`onPhoneOpenedSession`).
- **Earlier tests expected to change in behaviour:** none. The listener is subscribed through a promise with a `catch`
  (the `CaptureToasts.tsx` precedent), so the 12 App-rendering test files whose `@/services/events` mock lacks it are
  unchanged.

Guide: `02_architecture.md` §Capture target switches ("the Mac follows the phone"); `04_change_impact.md` (the active
session switch ↔ the Mac's route ↔ `useCaptureTarget`).

### Criteria (2 criteria, 8 rows)
Fixture: `h4_capture_target.test.tsx`'s App harness, plus the mocked `onPhoneOpenedSession` the test fires and a
`toast` spy; `activateSession` / `deactivateSession` / `activeSession` mocks the test controls.

| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR23·C8(a) | the window | on the Sessions page; `phone_opened_session {session_id: 7}` | `location.hash` is `#/session/7`; `activateSession` never called; `toast` "Opened on the phone" once | MF2, MF3, LV-D26 (6) |
| CR23·C8(b) | the window | on `#/session/7` (activated); `{session_id: null}` | `location.hash` is `#/`; `deactivateSession` never called; no toast | MF2, MF3 |
| CR23·C8(c) | the window | on `#/session/7` (activated); `{session_id: 7}` | nothing: the hash, no toast, no switch call | MF2 |
| CR23·C8(d) | an own switch in flight | navigate to session 5 (`activateSession(5)` deferred), then `{session_id: 7}` | the hash stays `#/session/5` until `activateSession(5)` resolves; then one `activeSession()` read; it answers 7 → `#/session/7`, `activateSession(7)` never called | MF2 (in flight) |
| CR23·C8(e) | the Mac's own switch (unchanged) | from the Sessions page open session 9 by the window's navigation | `activateSession(9)` called once; no toast | MF3 |
| CR23·C9(a) | an open dialog | the New session dialog open; `{session_id: 7}` | the dialog is closed; hash `#/session/7` | MF4 |
| CR23·C9(b) | a page that asks before it is left | a leave guard installed (`setLeaveGuard`) that keeps the user and holds `proceed`; `{session_id: 7}` | the hash stays; after the held `proceed` runs: `#/session/7`, `activateSession(7)` never called | MF4 (existing leave rules, P63) |
| CR23·C9(c) | a visit (C4) | visiting session 6 from session 5's capture; `{session_id: 7}` | `#/session/7`; the visit is over (its "Back to" control gone); `activateSession(7)` never called | MF2 (an ordinary navigation ends a visit) |

### Delegated choices
- Whether `follow` lives in `useCaptureTarget` or beside it, as long as one ref holds "already switched" for both.
- The toast's kind (`toast` or `toast.success`) and its id (one id, so two events in a row show one toast).

### Unit test commands
- `cd apps/desktop && npx vitest run src/features/shell src/features/sessions src/features/conversations`

## Unit 3 — The phone's Sessions screen and ‹ SKU (PS1–PS6)

**Unit id:** `CR23·U3` · **Rows:** CR23·C10–C14 · **Changes app files:** yes

### Goal
With `sessions` in `hello.features`: the Sessions screen when the phone's target is no session (PS2, PS5); session
actions `open` and `leave` on the phone's one lane (PS3, PS4); the target's last view or a skeleton at the tap; ‹ SKU on
the live screen (PS6). Without the feature: the phone as today.

### Files
- **New:** `apps/desktop/src/phone/sessions.ts` (`targetOf`, the view cache), `phone/components/SessionsScreen.tsx`;
  `phone/__tests__/cr23_sessions_screen.test.tsx`.
- **Edited:** `phone/{PhoneApp.tsx, state.ts, predict.ts (the action kinds), api.ts, phone.css}`,
  `phone/components/Stage.tsx` (‹ SKU).
- **Earlier tests expected to change in behaviour:** none (no file under `phone/__tests__/` changes).

Guide: `02_architecture.md` §The phone server (the Sessions screen, the phone's session actions on its lane).

### Ordered tasks
1. `api.ts`: `sessionsPage`, `searchSessions` (both with an `AbortSignal`), `coverUrl(token, id, v)`, `openSession`,
   `leaveSession` (with the request id header, as the other actions).
2. `sessions.ts`: `targetOf(macId, pending)` (PS2) and the view cache (the last `mac` per session, 8, memory only).
3. `PhoneApp`: session actions bypass `act`'s and the send loop's view checks and are predicted on the target (PS3);
   the Sessions screen replaces the stage, dock and control bar when the target is none; the shutter is disabled while
   the target is not the Mac's session; refusal notices (§6 v13).
4. `SessionsScreen`: the box, the open sessions (read once per showing and once per higher `rev`, "Show more"), the search (75 ms, stale answers
   dropped), the rows (PS5); `phone.css` tokens only (`--ph-ink`, `--ph-white`, `--ph-secondary`, `--ph-mono`,
   `--ph-ui`), Helvetica, the mono SKU.
5. `Stage`: ‹ SKU in `.ph-top-row`'s left (not in simplified view), its own `pointer-events`, the pointer stopped.

### Criteria (5 criteria, 14 rows)
Fixture: `phoneEnv()` with `mac.hello.features` = the five of today + `"sessions"` unless the row says otherwise;
`GET /session` answers `{session: null, rev}` or `chairSession()` (SKU `PSM-4412`) as the row says; `GET /sessions?page=1`
answers two rows (`PSM-4413` "Oak table" with `cover: "c1"`, `PSM-4414` "Stool" with `cover: null`), `pages: 1`.

| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR23·C10(a) | the phone | no active session | the Sessions screen: the box (placeholder "SKU, title or barcode"), "Open sessions"; no element with `aria-label="Capture"` | PS2, PS5, LV-D26 (1), (8) |
| CR23·C10(b) | the phone | no active session; `features` without `"sessions"` | `TEXT.noSession` as today; no `GET /sessions` | PS1 |
| CR23·C11(a) | the open sessions | the fixture | two rows in order with SKU, title, "<n> photos"; the first's image `src` is `/api/phone/v1/sessions/<id>/cover?v=c1&pair=<token>`; the second shows no image | PS5, SX4 |
| CR23·C11(b) | reads | the screen shown, then 60 s of fake time; then one `session` socket message with a higher `rev` and no session; then one with the same `rev` | after the 60 s still one `GET /sessions?page=1`; after the higher `rev` exactly one more (two in all); none for the same `rev` | PS5 (told once, read once), D32 ("no polling") |
| CR23·C11(c) | Show more | `pages: 2`; tap "Show more" | one `GET /sessions?page=2`; its rows after the first page's | PS5, SX3 |
| CR23·C12(a) | the search | type `44`, then `4412` 40 ms later; advance 75 ms | one `GET /sessions/search?q=4412` (none for `44`); its rows under "Sessions" | PS5 (75 ms) |
| CR23·C12(b) | a stale answer | `44` searched and held, then `4412` searched; `4412`'s answer arrives, then `44`'s | the rows are `4412`'s | PS5 |
| CR23·C12(c) | a published hit | `4413` answers a row with `published: true` | the row says "Published" | PS5, LV-D26 (1) |
| CR23·C13(a) | open at the tap | tap `PSM-4413` with the Mac holding every request | at once: "‹ PSM-4413" shown, the dock empty with the loading sweep, the shutter disabled; one `POST /sessions/<id>/open` with an `X-PSM-Request` id | PS2, PS3, LV-D26 (1), (7) |
| CR23·C13(b) | a session seen before | shoot `PSM-4412` (its view seen), ‹, then tap its row with the Mac holding | at once the dock shows `PSM-4412`'s tiles from that view | PS2 (view cache) |
| CR23·C13(c) | refused | the open answers 409 `remote_item` | the Sessions screen again; the notice "Bring this item back on the Mac to shoot it" | PS4, SX5, §6 v13 |
| CR23·C14(a) | ‹ SKU | shooting `PSM-4412`; tap "‹ PSM-4412" with the Mac holding | at once the Sessions screen (no shutter); one `POST /session/leave` with body `{session_id: <4412's id>}` and an id | PS6, LV-D26 (3), (8) |
| CR23·C14(b) | the order | a classify swiped and unanswered, then ‹ | the POSTs in order: the classify, then the leave (the leave sent after the classify's answer) | PS3, IA1 |
| CR23·C14(c) | simplified view | simplified view on | no "‹ PSM-4412" button | PS6, SV2 |

### Delegated choices
- The Sessions screen's layout within the phone's look (spacing, the cover's size up to 56 px, the "Show more" place).
- How the skeleton's sweep is drawn (the existing loading sweep, SW).

### Unit test commands
- `cd apps/desktop && npx vitest run src/phone`

## Unit 4 — Done and the Menu (PS7–PS8)

**Unit id:** `CR23·U4` · **Rows:** CR23·C15–C16 · **Changes app files:** yes

### Goal
`nextStep` answers Done when every shot is taken (PS7); the control bar's next button stays the same element; Done and
Menu → Arranged — next are the `finish` action (after the last capture's report); Menu → Sessions is ‹'s `leave`.

### Files
- **Edited:** `phone/{state.ts (nextStep), PhoneApp.tsx}`, `phone/components/{ControlBar.tsx, ItemDrawer.tsx}`, `api.ts`
  (`finishSession`). **New:** `phone/__tests__/cr23_done_and_menu.test.tsx`.
- **Earlier tests expected to change in behaviour:** none.

Guide: `02_architecture.md` §The phone server (Done, the Menu's rows).

### Criteria (2 criteria, 8 rows)
Fixture: as U3, shooting `chairSession()` (templated); "every shot taken" = each shot with a photo, the last one by a
capture whose `exposed` report arrived.

| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR23·C15(a) | the control bar | one shot left; the last capture exposed | the `next` button is the same DOM node as before, with the same `className` and `style`; its label and `aria-label` read "Done"; `.ph-controls` has the same three children with the same classes | PS7, LV-D26 (2) ("same place, same size") |
| CR23·C15(b) | the same | one shot not taken | "Next shot" (as today) | PS7 |
| CR23·C15(c) | the same | a session without a template (no shots) | never "Done" | PS7 |
| CR23·C15(d) | an older Mac | every shot taken; `features` without `"sessions"` | "Free shot" (as today) | PS1 |
| CR23·C16(a) | Done | tap Done with the Mac holding | at once the Sessions screen with the search box focused (`document.activeElement`); one `POST /session/finish {session_id: <id>}` with an id | PS7, LV-D26 (2) |
| CR23·C16(b) | the Menu | open the Menu | its first two buttons, before Guides: "Arranged — next", then "Sessions"; "Arranged — next" posts `/session/finish`, "Sessions" posts `/session/leave` | PS8, LV-D26 (2) |
| CR23·C16(c) | refused | the finish answers 409 `session_changed` and `GET /session` then answers another session | the notice "Session changed on the Mac"; the phone shows that session | PS4 |
| CR23·C16(d) | a capture on its way | the last shutter pressed, its capture accepted and its report not yet in; tap Done | the Sessions screen at once; no `POST /session/finish` until the capture's `exposed` report, then one | PS3 (captures first), AX, NR |

### Delegated choices
- Done's icon (a check in the same 20 px box as the arrow).

### Unit test commands
- `cd apps/desktop && npx vitest run src/phone`

## Guide files (flow §7A)
- `02_architecture.md`: §Capture target switches (a switch from the phone; the Mac follows, MF), §Events
  (`phone_opened_session`), §The phone server (the session routes, the Sessions screen, Done, the Menu, the phone's
  session actions on its lane).
- `04_change_impact.md`: `session_actions` ↔ the Mac's commands ↔ the phone's routes; the active session switch ↔
  `phone_opened_session` ↔ the Mac's route and `useCaptureTarget`; `SessionListRecord.barcode` ↔ the Mac's Sessions page
  search.
- `05_working.md`: the new routes, the `action.done … subject=sessions … by=` lines.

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
- `cargo test -p psm-testkit --test suite -- cr23_session_actions:: lv2_phone_http:: cr13_prediction_cases::`
- `cd apps/desktop && npx vitest run src/phone src/features/shell src/lib/instant`

Only B1–B4 block. Also check, by reading: the Mac's three commands and the phone's routes call `session_actions`
(SX1); no file under `src/phone/__tests__/` changed; nothing on the Mac or the phone reads on a timer; the phone's
session actions are on its one lane.

Notes go to `docs/implementation/backlog_corrections/CR23_phone_sessions.md`.

## Manual try-out (the narrative is built from this; D32)
On the work Mac and the phone, with a few sessions made on the Mac.
1. **Finish with Done.** Shoot every shot of a template on the phone: the arrow becomes **Done**, in the same place and
   size. Tap it: the Sessions screen opens at once with the keyboard ready; type the next SKU while walking.
2. **Open another session from the phone.** Tap a session in the list (or found by its SKU, title or the barcode
   number): it opens at once on the phone, and the Mac window moves to it with "Opened on the phone". Capture One
   switches once.
3. **‹ SKU and back.** Tap "‹ 4412" at the top left: the Sessions screen; the Mac goes to its Sessions page. Tap 4412
   in the list to go back.
4. **The Menu.** Menu → Sessions and Menu → Arranged — next do the same as ‹ and Done.
5. **The Mac still works as before**: opening, Arranged — next and New session on the Mac.

## Review log

### 2026-12-06 — implement r1 (Claude Opus 5.5; tracker actor `codex` as the prompt asks)
**Built.** U1 (SX1–SX7): `psm_integrations::session_actions` (search by SKU, title or barcode; the open sessions page;
the cover thumbnail; open, leave, finish; the `action.done … subject=sessions … by=` line; `PhoneOpenedSession` only for
a phone action), six phone routes through `action_by`, `FEATURES` + `"sessions"`, `Error::RemoteItem`,
`SessionListRecord.barcode`; the Mac's `sessions_page`, `session_activate` and `session_deactivate` call the module; the
bridge forwards `phone_opened_session`. U2 (MF1–MF4): `usePhoneFollow` and `useCaptureTarget`'s `follow` / `whenIdle` /
`busy`; following closes the New session and assign dialogs. U3 (PS1–PS6): `phone/sessions.ts` (`targetOf`, the 8-view
cache), `SessionsScreen`, session actions on the one lane (not predicted on `shownOf`; held for an unanswered capture
of the session they leave; a refusal drops later session actions, one read, the §6 v13 notice), the skeleton, ‹ SKU.
U4 (PS7–PS8): Done on the same next button, the Menu's two first rows, the box focused in the tap.

**Assumptions** (full list in the handoff): SX7's `ms` from the session action's start; `photos` = Main + Condition +
unreviewed; a phone leave without `session_id` is `invalid_value`; session actions are a `PhoneAction` kind passed
unchanged by `predict`; a new `rev` re-reads page 1; the skeleton is three sweeping tiles; while away the Menu, the
item drawer and the Preview are off; Done counts `incoming` as taken.

**Deviations.** `phone_view::preview_token` made `pub`; `action()` delegates to `action_by(…, kind)`; `session_page`
private; `ControlBar.tsx` and `finishSession` landed in U3; gate fix: `session_activate` maps `remote_item` back to `Ok`
(MF3, `h4_c2c`); C15(b) / C15(d) assert today's labels ("Free shot" for the last shot not taken; "Next shot", dimmed,
with every shot taken), which are the other way round from the rows' literal text; C16(b) is two tests.

**Stamp.** Closing gate once: build ✓ · `cargo test --workspace` ✗ (`psm-desktop` `h4_c2c`) → fixed, re-run ✓ (3,298) ·
clippy ✓ · fmt ✗ (the fix's formatting) → `cargo fmt --all`, check ✓ · sidecar stub 5/5 ✓ · typecheck ✓ · `npm test`
1 failed / 1,646 (P33 C4(d), the known flake) → the file alone 7/7 ✓.

### 2026-12-06 — review r1 (Opus 5.5) — APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED; checkpoints `e85fcefd`, `0fceea70`, `c28f7e9c`, `bedfbfcd` + closing `39e32e7c` in
`git log`; tree clean at `c3ca20a2` (only the runner's review prompt after the closing commit). **Perimeter.**
`git diff --stat e85fcefd^ 39e32e7c` = 36 paths = the handoff's declared list (plan Files + the disclosed
`phone_view.rs` `pub`, `ControlBar.tsx` / `finishSession` in U3, tracker, Review log, handoff). No file under
`src/phone/__tests__/` but the two new CR23 files; `prediction_cases.json` / `mac_prediction_cases.json` and
`bindings.ts` unchanged. **Checks (once each, Review mode).** `cargo test -p psm-testkit --test suite --
cr23_session_actions:: lv2_phone_http:: cr13_prediction_cases::` 49/49 ✓; `npx vitest run src/phone src/features/shell
src/lib/instant` 56 files / 520 ✓. The implementer's full-suite, clippy, fmt, sidecar and typecheck stamps stand (taken
on the closing tree). **Verified correct (by reading).** U1: `session_actions` is Tauri-free (H8); `search_sessions`
trims, empty → `[]`, `list(All, q)` flattened in its order and cut at `PAGE_SIZE`; the barcode match is in core's
`list` from `SessionListRecord.barcode` (both store queries select `i.barcode`), so the Mac's Sessions page finds by it
too; `open_sessions` = `session_page(Open, None)`, `pages ≥ 1`; `cover` = Main position 1's `thumbnail_path` file, token
`preview_token`, `None` for a remote item, the route serves only that file through `file` (SY4 rules, 404 otherwise);
`open`: unknown → `not_found`, `Remote(_)` → `RemoteItem` before any switch, else `session_switch::open`; `leave` /
`finish`: guard on the phone's id, phone without id → `invalid_value`, Mac `None` unguarded; `finish` =
`arranged::arrange` (idempotent `arrange_session_once`) then `session_switch::leave`, nothing left on an arrange error;
`PhoneOpenedSession` only for `Phone(_)` and only after the switch returned `Ok`; one `action.done … subject=sessions …
by=` line per executed action, a remembered id logs `repeat=true` from `action_by` without running `f` (no event);
`wire::error_code` `RemoteItem` → 409; `FEATURES` appended; the bridge arm emits `phone_opened_session`. The Mac's
`sessions_page`, `session_activate` (`RemoteItem` → `Ok`, its answer as before, MF3/h4_c2c) and `session_deactivate`
call the module (SX1). U2: `follow(T)` marks T; the next target change to T sets `activated`/`active` and returns
before any `activateSession`/`deactivateSession`; own switches counted through `track`; MF2 (a)–(d) and MF4 as written
(`leaveThen`, dialogs closed, one toast id, toast for a session only); subscription through a promise with a `catch`.
U3: `targetOf` folds the last session action; session actions skip `act`'s and the send loop's `shownOf` checks, wait
for an unreported capture (`answered_rev === null` until `exposed`, QP7) of the session they leave, and on refusal drop
with later session actions only, one `GET /session`, the §6 v13 notice; `away` disables shutter, dock actions, Menu,
Preview; Sessions screen reads page 1 once per showing and once per new `rev` (one in flight, one more), search 75 ms
with abort and stale drop, no timer reads; ‹ SKU stops the pointer and is absent in simplified view. U4: `nextStep`
Done iff feature + templated + ≥ 1 shot + every shot in `taken(shown)` (a `taking` capture is not taken); same button
element/class/style, check path in the 20 px svg; Done/Arranged — next = `finish` + Menu closed + box focused inside
`flushSync`; Menu rows first with the feature. Guide 02/04/05 match the code. **Tests.** Every row's test observes its
outcome at the row's boundary and fails on a wrong one (e.g. C3(b) would get 200 without the remote check, since
`activate` of a remote item answers `Ok`; C8(a)/(b) would see the second `activateSession`/`deactivateSession` without
`follow`; C16(d) counts finish POSTs before and after `exposed`). C15(b)/(d): the rows' literal labels are inverted
against today's code; the tests assert today's real labels and the absence of Done, which is the rows' "(as today)"
intent (plan lesson, not a defect). **Assumptions.** None contradicts LV-D26 or §5 SX, MF, PS; all go to the narrative.
**Notes** (`backlog_corrections/CR23_phone_sessions.md`): N1 a row's cover costs a remote-state read and a whole
`photos_in_session` read per row (50 store reads per page / search); N2 the phone's leave/finish guard is read before
the switch takes its order ticket (a Mac open in between would be left); N3 the Mac's open of an archived item logs
`refused:remote_item by=mac` while answering `Ok`; N4 the Menu button does nothing while the phone waits for an open;
N5 plan lesson: C15(b)/(d) labels.
