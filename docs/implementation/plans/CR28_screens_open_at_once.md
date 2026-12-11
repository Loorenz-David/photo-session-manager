---
phase: CR28_screens_open_at_once
title: Screens open at once (the Mac side) — the log says, per screen open and per read of the app's data, how long it took, whether it came from what was kept and how long it waited for the shared connection; a session shows at the tap and never waits for the open action, Capture One or the shop, and nothing holds the shared connection across Capture One, the camera or the network; every unpublished session's view is kept ready from start-up and current by the change messages, and the Mac's session open and the phone's Sessions screen and session open answer from it
difficulty: high
projection: no
depends_on: [CR27_page_view]
blocked_on: none
---
# CR28 — Screens open at once: measured, never waiting, kept ready (changelog E14; book 11 "Instant actions, one standard" rule 7)

**Tracker:** APPROVED (2026-12-08, opus: re-review r2 APPROVED_WITH_NOTES — B1-1, B2-1, B2-2 resolved; named modules 27 passed, integrations lib 165, desktop lib 142, clippy, fmt, typecheck clean; two notes to the backlog)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
Book 11 rule 7, the Mac's half (`master_plan_corrections.md` §5 **ML**, **OW**, **KV**): (U1) **measured** — every
acquisition of the store's one connection is timed (wait and work) with a line for the slow ones, every read that feeds a
screen logs one `view.read` line, every screen open one `screen.shown` line (Mac and phone); (U2) **the open never waits**
— a session view is built under one acquisition of the connection, the window never waits for the open action, an
overtaken switch no longer waits for Capture One, and no code holds the connection across Capture One, the camera or the
network (found by a detector and fixed); the window loads the session's pictures ahead; (U3) **kept ready** — the views
of every unpublished session (photos, template, drawings, header, the phone's view) are read at start-up, kept current
by the existing change messages, and answer the Mac's `session_get`, `template_session_view`, `illustrations_list` and
the phone's `/sessions` and session open without touching the store.
**Not here (CR29):** the window's own memory of the Sessions page, Details and its AI review, and the bound of eight of
the window's view and drawings caches. **Not here at all:** new thumbnail files or sizes (the 640 px `thumbnail_path`
stays the tile's picture; E14 amendment), image bytes held in Rust, any change to what is stored or published, the
phone's own picture loading, published sessions in the kept set (read on demand as today).

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 3 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR28·C<n>(<row>)`. Tests are named after their row (`cr28_c1a_<slug>`, Rust and TypeScript).
- **Open details:** read book `11` "Instant actions, one standard" (rules 1–7) and changelog E14 (with its amendment),
  then `master_plan_corrections.md` §5 **ML, OW, KV**, §4.25, §6 (v16), §8 (v16); §5 IA (IA4, IA8) and SA (the phone's
  view cache); then the smallest option. Record each under **Assumptions**.
- §3's Perimeter rule applies. Expected construction-only edits: every `AppHandles { … }` literal gains `kept`
  (`crates/integrations/src/lib.rs` `App::handles`, any test literal: count with `grep -rn "AppHandles {"`); every
  `self.conn.lock()` / `self.conn\n.lock()` site in `crates/infra/src/sqlite/store.rs` becomes `self.locked()` (count the
  sites with `grep -c "\.lock()" crates/infra/src/sqlite/store.rs` before and after: none left on `conn`).
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR28_screens_open_at_once.md`.
- **Implementer:** the runner default (Codex; Claude Opus when Codex is out). The plan sets no `implementer:` key.
- **Never in the suite:** Shopify, Capture One, the camera, the phone's browser, OpenAI, the network (fakes only:
  `FakeCaptureOneScripting`, `FakeDirectProvider`, `FakeCommerce`, `FakeTransport`, `FakePricing`, the research fakes,
  `TestPhone`).
- **Log rows** whose lines are written on another thread (the holder, the kept thread, a Capture One switch) run their
  body in `psm_testkit::isolation::in_own_process(module_path!(), "<test name>", …)` with a process-wide fmt subscriber
  (precedent `p53_camera_upload_and_log.rs:235–273`); rows whose line is written on the test's thread use the
  thread-scoped capture (`lv2_current_shot.rs` `logged`). Rows that read the process-wide held-across count (C6) run in
  their own process too.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Measured: store timing, read lines, screen lines (ML1–ML4) | 3 | 14 | yes (infra, integrations, desktop commands, bindings, three screens; suite, vitest) |
| U2 | The open never waits: one acquisition per view, the window and the switch never wait, nothing held across a slow step, pictures ahead (OW1–OW5) | 4 | 17 | yes (core, infra, integrations, research, testkit fakes, workspace; suite, core lib, vitest) |
| U3 | Kept ready: start-up, current, served without the store, the phone (KV1–KV6) | 4 | 15 | yes (integrations, desktop commands, phone routes; suite, desktop lib) |
| **Total** | | **11** | **46** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §3 (v16 delta), **§4.25, §5 ML, OW, KV**, §6 (v16), §8 (v16); §5 **IA** (IA4 revisions,
  IA8 told once / read once and the view cache), **SA** (the phone's one-entry view cache), **SX** (session actions),
  **DF** (DF2: the open returns once the target is stored).
- Book `11` "Instant actions, one standard" rules 1–7; changelog **E14** and its amendment; `10E` (A16, the camera that
  does not shoot through Capture One); `10J` LV-D26 (the phone's Sessions screen and open).
- Guide: `02_architecture.md` §Persistence, §Capture target switches (A10), §Events: Rust → UI, §Logging, §The phone
  server; `04_change_impact.md` §Backend ↔ frontend contract; `05_working.md` §Where the logs are and what the key lines
  mean, §How to make an action instant.

## What planning found (verified in code on df9b7e0d and this branch, 2026-12-08)
- **One connection, many acquisitions.** `SqliteStore { conn: Mutex<Connection> }` (`crates/infra/src/sqlite/store.rs`
  :49–52); 95 `.lock()` sites in that file plus `locked()` (:5110) and `transaction` (:3583) / `research_transaction`
  (:134). Every read waits behind any holder; the camera runtime, the phone, the research and conversations loops and the
  Capture One switch all use it.
- **`SessionsService::view` acquires the connection about 3 × photos + 6 times** (`crates/core/src/services/sessions.rs`
  :393–471: `session`, `item`, the remote state, `photos_in_session`, `latest_publish`, then per photo `composition` and
  `photo_link` (Main/Condition), per photo `quick_picture_of_photo`, one `transaction` for the exposures,
  `compositions_in_session`). Under contention each acquisition queues again: a 30-photo session pays ~100 waits.
  `session_get` (`commands/sessions.rs` :254) runs it on a blocking thread through `instant::session_view`
  (`crates/integrations/src/instant.rs` :320).
- **The open path before `arrival.target`** (work Mac: median 952 ms): `session_actions::open` (:248) → `switch_to`
  (:262: `session_list_record`, `is_remote`) → `session_switch::switch` (:40) → `CAPTURE_TARGET_ORDER.claim` →
  `SessionsService::claim_target` (`sessions.rs` :136: `is_remote` again, `session`, `item`) → `store_target`
  (`active_session_id`, `set_active_session_id`, `ActiveSessionChanged`, then the `arrival.target` line). Seven store
  calls and no slow step: the time is waiting for the connection. The event's observers are cheap (Tauri bridge
  :3174, phone `AppEventsBridge` `ws.rs` :155, `CurrentShotObserver` `lib.rs` :1628, `ResearchObserver` :2054).
- **An overtaken claim waits for Capture One.** `SwitchOrder::claim` (`sessions.rs` :882) answers `false` both for "not
  claimed" (a tethered camera, A16) and for "a newer request was made"; `session_switch::switch` then runs the Capture One
  part **synchronously** (`if !claimed { return capture_one(h); }`), whose `run` waits on `SwitchOrder.lock` behind the
  switch in progress (seconds), only to skip it.
- **The Capture One switch does not hold the store across its steps** (`SessionsService::activate` :237–304 reads before
  `ensure`; `CaptureOneFollow::collection_switched` only notes a time). What holds the connection across a slow step on
  the work Mac is not visible in the code read here, so U1 measures and U2 detects it (OW4).
- **Existing proofs to build on:** `cr12_fixes.rs` `cr12_c12a` (open returns before Capture One follows, fake
  `call_delay_ms`), `cr12_c12d` (a tethered camera still waits); `TestApp::with_camera()` (camera independent),
  `TestApp::new()` (tethered), `TestApp::with_research()`, `with_camera_and_shop()`, `with_pricing()`, `mark_published`;
  `TestPhone::start(&a)` for phone routes.
- **The phone's view cache is one entry** (`crates/integrations/src/phone/view_cache.rs`, SA2: the active session at one
  revision, 2 s at most); `session_at` (`phone/routes.rs` :232) builds the `PhoneSession` with `phone_view_build`
  (`core/services/phone_view.rs` :331, one transaction) when it misses; `/sessions` (:1182) answers
  `session_actions::open_sessions` (one page query + a `photos_in_session` read per row for its cover).
- **Revisions.** The hub bumps before its observers (`lib.rs` :1716–1746): `SessionChanged`, `PhotoAdded`,
  `PhotoChanged` (their session) and `ActiveSessionChanged { Some(s) }` (s). Activation therefore raises the opened
  session's revision although its session view does not change (the template view's current shot is forgotten on every
  switch, CS7, so it equals the default the kept view was built with).
- **Template edits announce no session change** (the 38 commands of `commands/templates.rs`; only the session actions
  `template_drop`/`back`/`shift_back` and placement emit). The window's CR22 cache already shows a remembered template
  view after an edit until the session's revision moves; the kept set must not widen that (KV5).
- **No production code starts a background reader at start-up for views.** `App::open_with_adapter_bind(…, run_startup,
  …)` starts the background loops only when `run_startup` is true (production `App::open`); `TestApp` passes it off.
- **Pictures:** tiles use the 640 px `thumbnail_path` (`PhotoTile.tsx` :37 `developed`); no preload exists for a
  session's tiles. IC4's DS3 preloads drawings (`illustrationsCache.ts`).

## Unit 1 — Measured

**Unit id:** `CR28·U1` · **Rows:** CR28·C1–C3 · **Changes app files:** yes

### Goal
§5 **ML1–ML4**: the store's connection timed per acquisition (wait, work, where, which scope and thread) with a
`store.slow` line above 50 ms; a tally per measured scope; one `view.read` line per read that feeds a screen (session,
template, drawings, sessions page, form); one `screen.shown` line per screen open — the window's three screens through
the command `screen_shown`, the phone's two at their routes. Nothing else changes in this unit.

### Read first
§5 ML, §4.25 · `crates/infra/src/sqlite/{store.rs (conn, locked, transaction, research_transaction), mod.rs}` ·
`crates/integrations/src/{instant.rs (session_view, template_view), session_actions.rs (session_page, open_sessions),
phone/routes.rs (sessions_open, session_open, api, action_by)}` · `apps/desktop/src-tauri/src/commands/{sessions.rs
(session_get, sessions_page), templates.rs (template_session_view), illustrations.rs (illustrations_list),
attributes.rs (form_get)}`, `lib.rs` (`specta_builder`) · `apps/desktop/src/features/{workspace/useWorkspaceState.ts,
sessions/SessionsPage.tsx, form/FormDialog.tsx}` · tests `crates/testkit/tests/suite/{p53_camera_upload_and_log.rs
(:235–273), lv2_current_shot.rs (logged), cr23_session_actions.rs (TestPhone)}`.

### Files
New: `crates/infra/src/sqlite/timing.rs`, `crates/integrations/src/views.rs`, `apps/desktop/src/services/screens.ts`,
`crates/testkit/tests/suite/cr28_measured.rs` (registered in `suite/main.rs`), `apps/desktop/src/features/workspace/
__tests__/cr28_screen_lines.test.tsx`. Edited: `crates/infra/src/sqlite/{store.rs, mod.rs}`, `crates/integrations/src/
{lib.rs (pub mod views), instant.rs, phone/routes.rs}`, `apps/desktop/src-tauri/src/{commands/sessions.rs,
commands/templates.rs, commands/illustrations.rs, commands/attributes.rs, lib.rs}`, `apps/desktop/src/services/
bindings.ts (generated)`, `apps/desktop/src/features/{workspace/useWorkspaceState.ts, sessions/SessionsPage.tsx,
form/FormDialog.tsx}`.

### Core mechanisms (the only functions with unit tests)
None (ML is measured at its boundaries: the store, the read bodies, the routes, the window).

### Ordered tasks
1. `timing.rs` (ML1, ML2): `StoreGuard` (wraps the `MutexGuard`; `Deref`/`DerefMut` to `Connection`; on drop adds to the
   thread's tally and writes `store.slow` when wait or work ≥ `STORE_SLOW_MS`), `scope(label, f)`, `measured(f) ->
   (T, Tally)`, the thread-local depth `held_here()` (used by U2; set here because the guard owns it).
   `SqliteStore::locked()` becomes `#[track_caller]` and returns the guard; every acquisition of `conn` goes through it
   (inherent methods, the `Store`/`StoreTx` impls, `transaction`, `research_transaction`). The cost when nothing is
   slow: two `Instant::now()` and a thread-local add per acquisition; no allocation, no line.
2. `views.rs` (ML3, ML4): `drawings(h, session_id)`, `sessions_page(h, …)`, `form(h, item_id)` (the bodies the commands
   ran, moved unchanged), each inside `measured` with its `view.read` line; `instant::session_view` / `template_view`
   write theirs; `screen_shown(screen, id, ms, from)` (validates, writes the line). The commands call them (thin).
3. Command `screen_shown` (§4.25); bindings; TS `services/screens.ts` `screenShown(screen, id, ms, from)` (never
   throws, never awaited by a screen).
4. The phone's lines (ML4): `/sessions` and `/sessions/{id}/open` write `screen.shown` with `from=read` (U3 adds kept).
5. The window's lines (ML4): the workspace (from the session id's arrival to the first render holding that session's
   view), the Sessions page (from mount to the first render holding rows or the empty state), Details (from `FormBody`'s
   mount to the first render holding the form's fields); `from` = `kept` when the first data shown was a remembered
   view (the workspace today: `rememberedView`), else `read`. Once per open.
6. Tests. Guide 05 log table rows for `store.slow`, `view.read`, `screen.shown` (U2 adds `store.held_across`, U3
   `kept.ready`).

### Criteria (3 criteria, 14 rows)
Boundary: `SqliteStore` of a `TestApp` and the read bodies through `a.app.handles()` (testkit); `TestPhone` against the
`TestApp`'s phone server; `WorkspacePage` / `SessionsPage` / `FormDialog` in Vitest with services mocked as their suites
mock them (`p08_workspace_ui`, `p07_shell_sessions_ui`, `p11_form_ui`) plus `@/services/screens`. S = a session with
three photos (Main framed, Main, Condition); I = S's item.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR28·C1(a) | a waiting call | thread `cr28-holder` runs `store.research_transaction(|_| { sleep 300 ms; Ok(()) })`; once it holds the connection, thread `cr28-waiter` calls `store.active_session_id()` | one `store.slow` line with `thread=cr28-waiter`, `wait_ms` ≥ 200, `work_ms` < 50 and an `at=<file>:<line>` | ML1, book 11 rule 7 ("how long it waited for the shared connection") |
| CR28·C1(b) | the holder | the same, the holder inside `timing::scope("cr28-holder", …)` | one `store.slow` line with `thread=cr28-holder scope=cr28-holder` and `work_ms` ≥ 280 | ML1 ("how long it worked") |
| CR28·C1(c) | quiet when quick | `store.active_session_id()` with no holder | no `store.slow` line | ML1 (cheap guard) |
| CR28·C1(d) | the tally | `timing::measured(|| three calls of store.active_session_id())` | its `Tally.locks` = 3 | ML2 |
| CR28·C2(a) | `instant::session_view(h, S)` | S | exactly one line `view.read kind=session id=<S> from=store ms=<int> wait_ms=<int> work_ms=<int> locks=<int ≥ 1>`; the answer is the view and revision as before | ML3 |
| CR28·C2(b) | `instant::template_view(h, S)` | S under a template | one line `view.read kind=template id=<S> from=store …` (same fields) | ML3 |
| CR28·C2(c) | `views::drawings(h, S)` | `TestApp::with_research()`, S's item type with a guide (the IC2 fixture) | one line `view.read kind=drawings id=<S> from=store …`; the answer equals `h.illustrator`'s `list(S)` | ML3 |
| CR28·C2(d) | `views::sessions_page(h, Open, None, None, None, 1)` and `views::form(h, I)` | two open sessions; I | one line `view.read kind=sessions_page id=- from=store …`, answer equal to `session_actions::session_page` with the same arguments; one line `view.read kind=form id=<I> from=store …` | ML3 |
| CR28·C3(a) | `views::screen_shown` | `("session", Some(S), 412, "kept")`; then `("nope", None, 1, "read")`; then `("details", Some(I), 5, "cached")` | one line `screen.shown screen=session id=<S> ms=412 from=kept`; then `invalid_value` twice and no further line | ML4 |
| CR28·C3(b) | the phone's Sessions screen | `GET /api/phone/v1/sessions` (TestPhone), two open sessions, the kept set not started | one line `screen.shown screen=phone_sessions id=- ms=<int> from=read` | ML4 (the phone's Sessions screen) |
| CR28·C3(c) | the phone's session open | `POST /api/phone/v1/sessions/{S}/open`, the kept set not started | one line `screen.shown screen=phone_session id=<S> ms=<int> from=read` | ML4 ("a session on the phone") |
| CR28·C3(d) | the workspace | open S (no remembered view; `getSessionView` answers); then leave and open S again (remembered) | `screenShown('session', S, <number>, 'read')` once after S's tiles render; on the second open `screenShown('session', S, <number>, 'kept')` once | ML4 ("a session on the Mac"), IA8 |
| CR28·C3(e) | the Sessions page | mount; `sessionsPage` answers two rows | `screenShown('sessions', null, <number>, 'read')` once, after the rows render | ML4 ("Sessions page") |
| CR28·C3(f) | Details | open Details for I; `getForm` answers | `screenShown('details', I, <number>, 'read')` once, after the fields render | ML4 ("Details") |

### Delegated choices
The `at=` form (the `#[track_caller]` location of `locked()`'s caller: a `Store` method's line in `store.rs`; through a
`dyn` call it is the impl's line, which names the method) · the scope labels the loops set (at least: the camera
runtime's step, the arrival tick, the research runner's turn, the conversations sync, the labels refresh, the phone
route's name, the kept thread in U3) · where in each screen `performance.now()` starts.

### Unit test commands
`cargo test -p psm-testkit --test suite cr28_measured::` · `cargo test -p psm-infra --lib sqlite::` ·
`cargo test -p psm-desktop export_bindings` · `cd apps/desktop && npx vitest run src/features/workspace
src/features/sessions src/features/form` · `npm run typecheck` · `cargo clippy --workspace --all-targets -- -D warnings`

## Unit 2 — The open never waits

**Unit id:** `CR28·U2` · **Rows:** CR28·C4–C7 · **Changes app files:** yes

### Goal
§5 **OW1–OW5**: the session view and the template view built under **one** acquisition of the connection; the window
shows a session from its views and never from the open action; an overtaken switch returns at once; the store is never
held across a slow step (Capture One, the camera, the shop, Pricing, research's web calls) — a detector reports it in
the log and to the suite, and every site the suite's flows report is fixed; the window loads the session's tile
pictures and the stage's pictures ahead.

### Read first
§5 OW, §4.25 · `crates/core/src/services/{sessions.rs (view, claim_target, activate, SwitchOrder, CAPTURE_TARGET_ORDER),
template_placement.rs (session_view_with_current, session_view_at)}`, `crates/core/src/ports/store.rs` (`StoreTx`) ·
`crates/integrations/src/{session_switch.rs, editing/capture_one/gate.rs (GatedScripting::call :100),
commerce/shopify/transport.rs (ReqwestTransport), conversations/beyo_pricing/transport.rs (ReqwestPricing),
camera/direct/adapter.rs (DirectCameraAdapter), camera/via_capture_one.rs}` · `crates/research/src/{adapters/http.rs
(ReqwestResearchHttp), fakes.rs (FakeResearchHttp)}` · `crates/testkit/src/{fake_transport.rs, fake_pricing.rs,
fake_commerce.rs, fake_direct_camera.rs}` · `apps/desktop/src/features/workspace/{useWorkspaceState.ts, PhotoTile.tsx
(Thumb, developed), Stage.tsx}`, `App.tsx` (`useCaptureTarget`) · tests in `crates/testkit/tests/suite/`:
`cr12_fixes.rs` (C12 rows), `p13_publish_runs.rs` (a publish through `FakeCommerce`), `research/` (a run with
`TestApp::with_research()`), `c1_conversations_sync.rs` and `l1_labels_markers.rs` (`TestApp::with_pricing()`).

### Files
New: `crates/testkit/tests/suite/cr28_open_never_waits.rs`, `apps/desktop/src/features/workspace/preload.ts`,
`features/workspace/__tests__/cr28_open_and_preload.test.tsx`. Edited: `crates/core/src/services/{sessions.rs,
template_placement.rs}`, `crates/core/src/ports/store.rs`, `crates/infra/src/sqlite/{store.rs, timing.rs}`,
`crates/integrations/src/{session_switch.rs, editing/capture_one/gate.rs, commerce/shopify/transport.rs,
conversations/beyo_pricing/transport.rs, camera/direct/adapter.rs, camera/via_capture_one.rs}`,
`crates/research/src/{adapters/http.rs, fakes.rs}`, `crates/testkit/src/{fake_transport.rs, fake_pricing.rs,
fake_commerce.rs, fake_direct_camera.rs}`, `apps/desktop/src/features/workspace/useWorkspaceState.ts`; plus each file a
held-across site found by C6 lives in (declared in the handoff with the line it was and the fix).

### Core mechanisms (the only functions with unit tests)
- `SwitchOrder::claim` (OW3): its three answers (`crates/core/src/services/sessions.rs` inline tests).

### Ordered tasks
1. OW1: the `StoreTx` reads `SessionsService::view` and `session_view_with_current` need (add the missing ones to the
   trait and the SQLite impl); both builds inside one `store.transaction`; file checks (`is_file`) after it. The answers
   are unchanged (every existing session-view and template-view test passes unchanged).
2. OW3: `SwitchOrder::claim -> Result<Claim>`; `session_switch::switch` returns `Ok(())` on `Overtaken` without
   calling `run`; `NotClaimed` keeps today's synchronous path (A16, tethered).
3. OW4: `timing::slow_step(kind)` and `held_across_count()`; called at the entry of every funnel §5 OW4 lists (prod and
   fakes). Then run the C6 flows; **each reported site is fixed** by reading what the step needs before it and writing
   its result after it, each in its own transaction (never by moving the step inside a wider transaction). Record each
   site and its fix under Deviations. If a site cannot be split without changing behaviour, stop and report `BLOCKED`
   with the site (flow §6).
4. OW2, OW5 (window): verify the workspace's reads never wait for `activateSession` (C5(e)); `preload.ts`
   `preloadSession(view)` called when a session's view is first applied (remembered or read): each photo's tile picture
   (the URL `PhotoTile`'s `Thumb` uses) in display order, then the stage's picture of the active photo and of the next
   in display order; each URL once per run.
5. Tests; guide 05 row `store.held_across`; guide 02 §Capture target switches (overtaken), §Persistence (one acquisition
   per view; never across a slow step); guide 04 row "store holders ↔ slow steps".

### Criteria (4 criteria, 17 rows)
Boundary: the App through `a.app.handles()` (testkit) with the fakes named; `SwitchOrder` (core inline); the workspace in
Vitest with `@/services/*` mocked as `p08_workspace_ui.test.tsx` mocks them and `globalThis.Image` replaced by a
recording stub. S = a session with 30 photos (24 Main, one framed, one split, one with a photo link `uploaded`; 3
Condition; 3 unreviewed; one with a quick picture file; one with an exposure).
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR28·C4(a) | `instant::session_view(h, S)` | S | `view.read kind=session … locks=1`; the view's photos (30, display fields), compositions, `upload_states`, `quick_previews` and `exposures` equal to S's stored facts | OW1, rule 7 ("a fresh read follows without queueing") |
| CR28·C4(b) | `instant::template_view(h, S)` | S under a template, S active, a current shot chosen (`current` route precedent) | `view.read kind=template … locks=1`; `next_shot` = that shot's `shoot_no` | OW1 |
| CR28·C5(a) | the open, camera independent | `TestApp::with_camera()`; S, T; S active; fake Capture One `call_delay_ms = 1_500`; `session_actions::open(h, Mac, None, T)` | returns in < 1 000 ms; `instant::session_view(h, T)` called right after returns in < 500 ms while the fake's last capture folder is not yet T's | OW2, rule 7 ("never held by … the Capture One switch") |
| CR28·C5(b) | `SwitchOrder::claim` (core) | `t1 = ticket()`, `t2 = ticket()`; `claim(t1, f)` | `Claim::Overtaken`; `f` not called | OW3 |
| CR28·C5(c) | `SwitchOrder::claim` (core) | `t = ticket()`; `claim(t, || Ok(true))`; `t' = ticket()`; `claim(t', || Ok(false))` | `Claim::Claimed`; then `Claim::NotClaimed` | OW3 |
| CR28·C5(d) | a tethered camera | `TestApp::new()`; `call_delay_ms = 1_500`; `session_switch::open(h, T)` on thread A; 100 ms later `instant::session_view(h, T)` on thread B | B returns in < 500 ms while A is still waiting (A16: the open itself still waits) | OW2 |
| CR28·C5(e) | the window | open S with `activateSession` a promise that never settles, `getSessionView(S)` answering | S's tiles render (one `data-photo-id` per visible photo) | OW2 |
| CR28·C6(a) | the detector | inside `store.transaction(…)` the test calls `timing::slow_step("capture_one")`; then outside a transaction | one `store.held_across step=capture_one …` line and `held_across_count()` + 1; then no line and no change | OW4 |
| CR28·C6(b) | the funnel | inside `store.transaction(…)` the test runs a script through the App's user lane (`GatedScripting::call`, `TestApp::user_lane`) | `held_across_count()` + 1 with `step=capture_one` | OW4 (the Capture One funnel reaches the detector) |
| CR28·C6(c) | open and leave | `TestApp::with_camera()`: open S, open T, leave (each waits for its switch to finish) | `held_across_count()` unchanged | OW4, rule 7 ("whatever holds the shared data across a slow step … stops") |
| CR28·C6(d) | arrival | `TestApp::with_camera()`: a wireless capture delivered and taken in (the `cr12_c12b` steps) | unchanged | OW4 |
| CR28·C6(e) | publish | `TestApp::with_camera_and_shop()`: publish one session with two Main photos (`FakeCommerce`) | unchanged | OW4 ("the shop") |
| CR28·C6(f) | research | `TestApp::with_research()`: one research run to its end (fakes) | unchanged | OW4 ("the network") |
| CR28·C6(g) | Pricing | `TestApp::with_pricing()`: one conversations check and one labels status with refresh (`FakePricing`) | unchanged | OW4 |
| CR28·C6(h) | the camera | `TestApp::with_camera()`: a status read and a take-photo request through the camera runtime (`FakeDirectProvider`) | unchanged | OW4 ("the camera") |
| CR28·C7(a) | pictures ahead | open S (5 photos; the third has no `thumbnail_path` and a quick picture) | `Image.src` set once for each tile's picture URL in display order, then the stage picture of the active photo and of the next one | OW5, E14 ("the session's photos … loaded ahead") |
| CR28·C7(b) | once per run | leave S, open S again | no `Image.src` set again for those URLs | OW5 |

### Delegated choices
The `Claim` enum's location (`sessions.rs` beside `SwitchOrder`) · the `StoreTx` method names added (the existing
`Store` names where they exist) · whether C6's flows share one helper.

### Notes
- C6 is the instrument the owner asked for ("find what holds the connection"). A flow that reports a site turns red
  until the site is fixed; the fix keeps the flow's existing tests green. A site seen only on the work Mac (the log's
  `store.held_across` and `store.slow` lines) is a follow-up: the narrative says to send the log.
- C5(a) and C5(d) bound times generously (fake delays of 1.5 s against answers under 0.5–1 s), as `cr12_c12a` does.

### Unit test commands
`cargo test -p psm-testkit --test suite -- cr28_open_never_waits:: cr12_fixes::` · `cargo test -p psm-core --lib
services::sessions::` · `cargo test -p psm-research --lib adapters::` · `cd apps/desktop && npx vitest run
src/features/workspace` · `npm run typecheck` · `cargo clippy --workspace --all-targets -- -D warnings`

## Unit 3 — Kept ready

**Unit id:** `CR28·U3` · **Rows:** CR28·C8–C11 · **Changes app files:** yes

### Goal
§5 **KV1–KV6**: `KeptViews` on `AppHandles` holds, for every session that is not published (the Unassigned included),
its session view, template view, drawings list and phone view, each with the revision it was read at, plus the phone's
open-sessions pages; filled once at start-up on its own thread; kept current from the event hub (stale parts rebuilt in
the background, one at a time); served by `session_get`, `template_session_view`, `illustrations_list`, the phone's
`/sessions` and session open without touching the store; template writes announced to it; never read by a write.

### Read first
§5 KV, §4.25 · `crates/integrations/src/{lib.rs (AppHandles, App::handles, open_with_adapter_bind, run_startup, EventHub
emit/observe/observe_carried), instant.rs, views.rs (U1), session_actions.rs (open_sessions, row_of, cover),
phone/{routes.rs (session_at, with_session, sessions_open, session_open, phone.request view=), view_cache.rs}}` ·
`crates/core/src/services/{phone_view.rs (phone_view_build, ViewBuild.holds_until), revisions.rs}` ·
`apps/desktop/src-tauri/src/commands/templates.rs` (the 38 commands) · tests `cr23_session_actions.rs` (TestPhone
routes), `cr15_shutter_first.rs` (a shutter on its way: `holds_until`), the desktop crate's inline command tests
(`apps/desktop/src-tauri/src/lib.rs` `mod tests`).

### Files
New: `crates/integrations/src/kept.rs`, `crates/testkit/tests/suite/cr28_kept_views.rs`. Edited:
`crates/integrations/src/{lib.rs, instant.rs, views.rs, session_actions.rs, phone/routes.rs}`,
`apps/desktop/src-tauri/src/{commands/templates.rs, lib.rs (inline test, start-up)}`.

### Core mechanisms (the only functions with unit tests)
None (KV is proved at its serve points).

### Ordered tasks
1. `kept.rs` (KV1): entries, parts, `fresh`, the revision per part, the open-sessions pages; `start(h)` (the thread
   `kept-views`, KV2), `wait_idle(h, timeout)` for tests, the observer (KV3), `templates_changed()` (KV5).
2. `AppHandles.kept`; `App::open_with_adapter_bind` starts it when `run_startup` is true (production start-up and the
   rebuild after a settings save), after the background loops.
3. KV4 serve points: `instant::session_view`, `instant::template_view`, `views::drawings`, the phone's `session_at` and
   `sessions_open`; their `view.read` / `screen.shown` lines say `from=kept` with `locks=0`; `phone.request … view=kept`.
4. KV5: every write command of `commands/templates.rs` (all but `templates_list`, `template_get`,
   `template_session_view`, `template_rules_list`, `template_rule_fields`, `template_rule_keys`,
   `template_comparisons_list` and the session actions `template_drop`, `template_back`, `template_shift_back`: 28
   commands) calls `h.kept.templates_changed()` after it succeeded.
5. Tests; guide 02 §Persistence / §Events / §The phone server (the kept set), 04 row "change messages ↔ kept views",
   05 row `kept.ready`.

### Criteria (4 criteria, 15 rows)
Boundary: the App through `a.app.handles()` with `kept::start(&h)` then `kept::wait_idle(&h, 5 s)` (testkit); the App
reopened with start-up for C8(c); `TestPhone` routes; the desktop crate's inline command test for C10(c).
Fixture: U1, U2 open sessions (U2 templated, with a guide and one drawing — `TestApp::with_research()` and the IC2
fixture), P published (`mark_published`), the Unassigned. "Held store" = a thread inside
`store.research_transaction(|_| sleep 1 500 ms)`.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR28·C8(a) | start-up | `kept::start`, then idle | one line `kept.ready sessions=3 ms=<int>`; `instant::session_view(h, U1)` writes `view.read kind=session id=<U1> from=kept … locks=0`; `instant::session_view(h, P)` writes `from=store` | KV1, KV2, rule 7 ("every unpublished session's view … read once when the app starts") |
| CR28·C8(b) | equal to the store | idle; for U2 | the kept session view, template view, drawings list and phone view equal `SessionsService::view(U2)`, `session_view_with_current(…, U2)`, `list(U2)` and `phone_view_build(…, Some(U2), now)` read from the store now | KV1, Invariant KV |
| CR28·C8(c) | the shipped start | the fixture, then `a.restart_with_startup()` (`test_app.rs` :820: the App reopened with `run_startup = true`) | `kept.ready sessions=3` is logged without any test call to `kept::start` | KV2, standing rule 10 (the default path reaches it) |
| CR28·C9(a) | served without the store | idle; held store; `instant::session_view(h, U1)` | answers in < 300 ms with `rev` = `revisions().of(U1)` | KV4, rule 7 ("shows at the tap … never queueing behind") |
| CR28·C9(b) | template and drawings | idle; held store; `instant::template_view(h, U2)`, `views::drawings(h, U2)` | each answers in < 300 ms, `from=kept` | KV4 |
| CR28·C9(c) | a shutter on its way | U2 active with a reported exposure on its way (the `cr15` steps) so the template view's `incoming` is not empty; `instant::template_view(h, U2)` | `view.read kind=template … from=store`; `incoming` lists the exposure | KV4 (time-bound parts are never served) |
| CR28·C10(a) | a change elsewhere | idle; a photo of U1 classified Condition (`instant::classify`); idle | `instant::session_view(h, U1)` from kept shows it Condition, `rev` = `of(U1)` | KV3, rule 7 ("updated by the existing change messages") |
| CR28·C10(b) | opening keeps it | idle; `session_actions::open(h, Mac, None, U1)` | `instant::session_view(h, U1)` and `instant::template_view(h, U1)` write `from=kept … locks=0` with `rev` = `of(U1)` (raised by the open) | KV3 (activation advances, never rebuilds) |
| CR28·C10(c) | a template write | desktop inline test: kept started and idle; `template_container_presets_set` on a card of U2's template (zoom changed); idle | `template_session_view(U2)` answers from kept with the new zoom on that card | KV5 |
| CR28·C10(d) | drawings | idle; an illustration of U2 approved (`IllustrationsChanged`); idle | `views::drawings(h, U2)` from kept shows it approved | KV3 |
| CR28·C10(e) | in and out | idle; U2 published (`mark_published`, then its `SessionChanged`); a new session N started (`session_actions::start`); U1 deleted (`session_delete`); idle | `instant::session_view(h, U2)` writes `from=store`; `instant::session_view(h, U1)` answers `not_found`; `instant::session_view(h, N)` writes `from=kept` | KV3 ("leaves … when it is published"), KV1 |
| CR28·C11(a) | the phone's Sessions screen | idle; held store; `GET /api/phone/v1/sessions` | equal to `session_actions::open_sessions(h, 1)` read after the hold; `screen.shown screen=phone_sessions id=- … from=kept` (amended by the orchestrator 2026-12-08: the < 300 ms bound under a held store is dropped — the pairing check reads the store before any route body; see the Review log) | KV4, rule 7 ("the phone's Sessions screen … answer[s] from the same kept views") |
| CR28·C11(b) | the phone's open | idle; S active; fake Capture One `call_delay_ms = 1_500`; `POST /api/phone/v1/sessions/{U2}/open` | the answer's `session` equals U2's kept phone view; `phone.request … view=kept`; `screen.shown screen=phone_session id=<U2> … from=kept`; answered in < 1 000 ms | KV4, rule 7 ("the phone opens a session as fast as the Mac") |
| CR28·C11(c) | a time-bound phone view | U2 active with a shutter on its way (its build has `holds_until`); `GET /api/phone/v1/session` | `phone.request … view=built` | KV4, SA3 (b) |
| CR28·C11(d) | the active session after a change | U2 active, idle; a photo of U2 classified Condition; idle; `GET /api/phone/v1/session` | `phone.request … view=kept`; the answer's `rev` = `of(U2)` and its session shows the photo in Condition | KV3, KV4, SA2 |

### Delegated choices
The kept thread's queue order (newest created first at start; changes in arrival order) · whether `KeptViews` keeps the
phone view serialized (`serde_json::Value`, as SA2 does) or typed · the idle signal for tests (`wait_idle`).

### Notes
- The window keeps its own memory beside this (CR22's view cache now, CR29's kept answers next): the window shows at
  first render; the kept set answers in milliseconds for a session the window has not seen this run and for the phone.
- A settings save rebuilds the App (`AppState::settings_set` → `apply_settings`): the new App's kept set fills again
  (one more `kept.ready` line).
- Memory: views only (paths, numbers, text); no image bytes. ~60 sessions × four parts.

### Unit test commands
`cargo test -p psm-testkit --test suite -- cr28_kept_views:: cr23_session_actions:: cr15_shutter_first::` ·
`cd apps/desktop && npm run build` (once, for the desktop crate) then `cargo test -p psm-desktop --lib cr28` ·
`cargo clippy --workspace --all-targets -- -D warnings`

## Closing gate (once, after the last unit; master_plan_corrections.md §9)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` ·
`cd apps/desktop && npm run typecheck` · `npm test`. A git `index.lock` refusal inside the sandbox is environmental.

## Guide files (flow §7A)
- `docs/guide/02_architecture.md`: §Persistence (one connection; every acquisition timed; one acquisition per view;
  never held across a slow step; the kept set), §Capture target switches (an overtaken switch returns at once), §Events:
  Rust → UI (the kept set observes the hub), §The phone server (`/sessions` and open answer from the kept set),
  §Logging (targets `psm::store`, `psm::views`, `psm::screens`).
- `docs/guide/04_change_impact.md`: rows "change messages (`AppEvent`, revisions) ↔ the kept views (`kept.rs`): a new
  change that a view shows must mark it stale, or a screen shows old data"; "a template write ↔ `kept.templates_changed()`";
  "store holders ↔ slow steps: never call Capture One, the camera or the network inside a store transaction
  (`store.held_across`)".
- `docs/guide/05_working.md` §Where the logs are: `store.slow`, `store.held_across`, `view.read`, `screen.shown`,
  `kept.ready` (what each field means; "from=kept" vs "from=store/read"); a short recipe "a screen is slow: read its
  `screen.shown`, then the `view.read` lines and `store.slow` lines around it".

## Review mode
The reviewer runs, once: `cargo test -p psm-testkit --test suite -- cr28_measured:: cr28_open_never_waits::
cr28_kept_views::` · `cargo test -p psm-core --lib services::sessions::` · `cd apps/desktop && npx vitest run
src/features/workspace src/features/sessions src/features/form` · clippy, fmt, typecheck. The implementer's full-suite
stamp stands. Only B1–B4 block. Also check, by reading: no `conn.lock()` outside `locked()`; no write path reads
`KeptViews` (KV6: only the serve points of KV4); a stale part is never served (the observer marks before the hub's next
event can be served); the kept set holds no image bytes; each C6 fix moved a slow step out of a transaction and did not
widen one. Notes go to `docs/implementation/backlog_corrections/CR28_screens_open_at_once.md`.

## Manual try-out (the narrative is built from this)
On the work Mac, with the camera and the phone as usual.
1. Start the app and wait a few seconds. Open a session from the Sessions page: the photos show at once, before Capture
   One switches (Capture One follows a moment later).
2. Open several sessions one after the other, quickly: each shows at once; Capture One ends on the last one.
3. On the phone, open the Sessions screen and open a session: as fast as on the Mac.
4. After a working hour, send the day's log (Settings → Health → logs folder). Look for `screen.shown` (how long each
   screen took, `from=kept` or `read`), `view.read` and `store.slow` / `store.held_across` (who held the app's data and
   for how long). A `store.held_across` line is something to fix next.

## Review log

### 2026-12-08 — implement r1 (Codex gpt-6-sol U1–U2, then Claude Opus U3 and the close; the runner switched when Codex ran out of usage)
**Built.** U1 (`38daa661`): every acquisition of the store's connection timed (`timing.rs`, `StoreGuard`, `store.slow`),
`view.read` per read that feeds a screen (`views.rs`, `instant`), `screen.shown` from the window's three screens
(`screen_shown` command, `services/screens.ts`) and the phone's two routes. U2 (`14f14f0b`): the session and template
views built under one acquisition, `Claim { Claimed, NotClaimed, Overtaken }` (an overtaken switch returns at once),
`timing::slow_step` at every funnel of OW4 with `store.held_across` and `held_across_count()`, `preload.ts` wired where
the workspace first applies a view. U3 (this checkpoint): `crates/integrations/src/kept.rs` — `KeptViews` on
`AppHandles.kept` (session, template, drawings and phone parts per unpublished session with revision, fresh flag and a
generation per part; the phone's open-sessions pages), the thread `kept-views` (`start`, `wait_idle`, `kept.ready`), the
hub observer (KV3), the serve points (`instant::session_view` / `template_view`, `views::drawings`, the phone's
`session_at` and `/sessions`, `from=kept … locks=0`, `view=kept`), KV5 in the 28 write commands of
`commands/templates.rs`; started by `App::build` when `run_startup` is on.
**Assumptions.** (1) A part is served only when its revision equals the session's revision now (besides KV4's
conditions); a fresh part that is behind (an event bumped before its observer ran, or a rebuild carried an older
counter) is marked stale and rebuilt. (2) Page 1 of the phone's open sessions is built at start with the sessions
(KV1 says "per page asked"; without it the first ask after start reads the store). (3) The open-sessions pages are
also marked stale on `ActiveSessionChanged { Some }` (a started session announces only that). (4) A re-announced active
session (`previous == s`) has its template and phone parts marked stale (both KV3 bullets apply; the stale one wins).
(5) Kept thread order: newest created first, the Unassigned last; changes in arrival order, each session once; pages after
the queue. (6) The phone part is kept serialized (`serde_json::Value`, as SA2). (7) The drawings fixture of C8–C10 is the
ID2 illustrator fixture (`TestApp::with_research_fakes_only`, a delivered Front drawing) — the IC2 fixture has a guide
but no drawing; C11's fixture is `TestApp::with_camera()` with a templated U2 (C11(b) needs the open not to wait for
Capture One, OW2), without drawings.
**Deviations.** (a) `crates/integrations/src/session_delete.rs`: `kept.session_deleted(id)` after a delete — A17
announces no change message for the deleted session, so C10(e)'s `not_found` needs it (KV3 "a rebuild that finds the
session gone removes its entry" has nothing to trigger it). (b) `crates/core/src/services/sessions.rs` +
`crates/core/src/services/remote.rs` (`RemoteItems::connected`): U2's one-transaction `SessionsService::view` dropped the
`with_remote` path of `remote_state` (an archived item's photos showed again; the closing gate's
`h4_c3a_the_session_view_of_an_archived_item_has_no_photos` was red); restored inside the one transaction. (c) U2's C7
tests called `preloadSession` directly; rewritten to open the session through the App (the rows' boundary) —
`cr28_open_and_preload.test.tsx`. (d) Guide 04: U2's "store holders ↔ slow steps" row sat above its table's header;
moved into the table with the two KV rows. (e) `session_actions.rs` (listed for U3) needed no edit.
**Plan defect (reported, not worked around).** C11(a) "answers in < 300 ms while the store is held": every phone route
checks its pairing in the store before its body (`routes::verify` → `PhonePairings::verify` →
`phone_pairing_seen`, an UPDATE + SELECT) and `ws::ensure_fed` reads `active_session_id()`; with the store held 1.5 s
the answer takes 1.5 s whatever serves the page (measured 1.506 s; without the bound the row's other outcomes pass:
the page equals `open_sessions(h, 1)` read after the hold and `screen.shown … from=kept`). A store-free pairing check
is a security change (PH1 revocation, SY5's seen write) outside KV. The shipped test asserts everything but the bound.
**C6 sites.** The suite's flows (C6(c)–(h)) reported no held-across site; no production site was changed for OW4.

**Orchestrator decision (2026-12-08, on implement r1 BLOCKED).** C11(a) is amended to the outcome the shipped test
asserts (kept page, equal to the store, `from=kept`); the < 300 ms bound while the store is held is dropped. Grounds:
book 11 rule 7 asks that the phone answer from the kept views and that nothing hold the shared data across a slow step;
the second is CR28's C4–C6 (OW4 found no such site in the suite's flows), so on the work Mac the store is not held for
1.5 s and the pairing check is a short wait. A store-free pairing check is a change to the pairing's security
(PH1 revocation, SY5's seen write) that no contract covers; it is not improvised. Backlog note
`backlog_corrections/CR28_screens_open_at_once.md` "pairing check from memory": take it up only if the work Mac's log
shows `screen.shown screen=phone_*` slow behind `store.slow`. The implement r1 handoff is set to DONE by this decision.


### 2026-12-08 — review r1 (Claude Opus 5.5, pipeline-reviewer) — CHANGES_REQUESTED
**Gate.** Tracker IMPLEMENTED; checkpoints `38daa661`, `14f14f0b`, `5a07422c` in `git log`. **Perimeter.** The three
stats equal the declared files plus the declared deviations (U1 `WorkspacePage.tsx` for `useWorkspaceState.ts`; U2
`session_delete.rs`, `a16_switch_cost_and_filing_target.rs`, guides; U3 `session_delete.rs`, `remote.rs`; U1 needed no
`commands/templates.rs` edit). **Checks (once, tree `ebe4f131` clean, code = `5a07422c`).** `cargo test -p psm-testkit
--test suite -- cr28_measured:: cr28_open_never_waits:: cr28_kept_views::` 37 passed · `cargo test -p psm-core --lib
services::sessions::` 2 passed · `npx vitest run src/features/workspace src/features/sessions src/features/form` 474
passed · typecheck, `cargo fmt --all -- --check`, clippy `-D warnings` clean. Implementer's full-suite stamp stands.
**Verified correct.** No `conn.lock()` outside `locked()` (`#[track_caller]`; `transaction`/`research_transaction` go
through it); `StoreGuard` wait/work/at/scope/thread, `store.slow` ≥ 50 ms, per-thread tally stack (ML1, ML2);
`view.read` from the actual serve branch (`read_kept`), `screen_shown` validation, phone `from=` from the serve branch
(`kept` flag / `ViewOf`); `SessionsService::view` under one transaction with the same facts as before (same helpers,
same photo order, file checks after), `Claim` + overtaken return (OW3), `slow_step` at the funnels; `preload.ts` URLs
= `PhotoTile` `Thumb`'s order, stage = `defaultActive` rule; KV: a part is served only fresh **and** at the revision now
(stale between the hub's bump and the observer is impossible), generation tickets reject a build overtaken by an event,
activation advances fresh parts, the 28 template writes announce through `write`/`editor_run`/`rules_*`/`comparisons_write`,
KV6 holds (only `instant`, `views::drawings`, the phone's `session_at`/`/sessions` read the set), no image bytes kept.
H1–H8 hold. Assumptions 1–8 consistent with the book (reported to the owner in plain words).
**Findings.**
- **B1-1 (route: production).** A kept part stays "fresh" after a write that changes what it shows but emits no change
  message: `item_type_set`, `item_update_identity`, title edits, `attribute_values_set` / AI accept / conflict resolve /
  clear, `session_actions::set_field` (Mac and phone; RU6 chooses the set anew), the search dialog's value writes. The
  effective template is settled on read (`template_rules::settle`), which the kept read skips. Probe (scratch test,
  reverted): kept started; `set_type(item, "Table")` + `update_identity(…, "PROBE-NEW")`; `instant::session_view` answers
  `item_type=Chair sku=PROBE-1` at the unchanged revision and `instant::template_view` `template_id=None` while the store
  answers `Some(1)`. Before CR28 the window's `reload()` after a Details edit (`FormDialog` `onItemChanged` →
  `RevisionedRead.read`, equal `rev` applied) read the store; now it gets the kept, stale view, and the phone keeps it
  past SA2's 2 s. Authority: Invariant KV ("a part served … equals what a build from the store would answer"); book 11
  rule 7 ("kept current", "brought up to date"); C8(b). Correction: every write path that changes an item's type,
  identity, title or attribute values marks that item's session's `Session`, `Template` and `Phone` parts and the pages
  stale (e.g. `KeptViews::item_changed(item_id)` beside `templates_changed`, or the write emitting `SessionChanged`),
  plus one row: after `item_type_set` and after a property write that changes the set in use, `session_get` and
  `template_session_view` answer what the store answers. Files: `crates/integrations/src/{kept.rs, session_actions.rs,
  item_pick.rs, phone/routes.rs}`, `apps/desktop/src-tauri/src/commands/{items.rs, attributes.rs, search.rs}`,
  `crates/testkit/tests/suite/cr28_kept_views.rs`, `docs/guide/04_change_impact.md`.
- **B2-1 (route: production).** `cr28_c4a_session_view_one_acquisition` lacks the row's fixture (one framed, one split, one
  photo link `uploaded`, one quick picture file, one exposure) and checks `upload_states`, `quick_previews`, `exposures`
  by length only: all-`None` vectors pass, and these are exactly the reads OW1 moved into the transaction. Authority:
  C4(a), flow §5 B2. Correction: build the row's fixture and assert those vectors (and compositions) equal the stored
  facts. Files: `crates/testkit/tests/suite/cr28_open_never_waits.rs`.
- **B2-2 (route: production).** `cr28_c6c_open_and_leave_never_hold_across_capture_one` uses `TestApp::with_camera()`
  (the Capture One part runs on the `capture-one-switch` thread) and reads `held_across_count()` right after `leave`
  returns; open S and open T are overtaken by the next request and skip `activate`. The row's "(each waits for its switch
  to finish)" is not done, so a held-across site in `activate`/`deactivate` would leave it green. Authority: C6(c), flow
  §5 B2. Correction: after each open/leave wait for the fake's captures to show that switch (as `cr12_c12c`) before the
  next step and before counting. Files: `crates/testkit/tests/suite/cr28_open_never_waits.rs`.
**Lessons for the plans.** KV3 listed the change messages but not the writes that send none; planning found the
template writes (KV5) and stopped there. A kept-view contract needs the inverse table: every write that changes a
kept part → the message or announcement that marks it.
**Notes** → `backlog_corrections/CR28_screens_open_at_once.md`.
**Probe declaration.** `crates/testkit/tests/suite/zz_cr28_review_probe.rs` (created, deleted) and
`crates/testkit/tests/suite/main.rs` (one `mod` line appended, restored from a copy; sha1 `c0429523…` before and after);
`git status --porcelain` clean after.

### 2026-12-08 — fix 1 (Claude Opus 5.5, pipeline-implementer; review r1's three findings)
**B1-1.** `KeptViews::item_changed(item_id)` (`kept.rs`): every part of the kept sessions whose kept session view
shows that item (and any entry whose session view is not kept yet) goes stale and is queued; the pages go stale. Called
after the write succeeded in: `session_actions::set_type` (new: `item_type_set`'s body, moved from the command so the
suite reaches it), `item_update_identity`, `item_pick::read_values` (`item_adopt`, `item_refresh`, `start`'s shop read),
`form_read_integration`, `attribute_values_set`, `attribute_fill_defaults`, the decision helper of `commands/attributes.rs`
(accept, accept all, clear, conflict resolve), `session_actions::set_field` (Mac and phone), `search_put_text` /
`search_put_value` (`put`), `search_put_back`, `search_keep_link`. New row **C10(f)**
(`cr28_kept_views::cr28_c10f_item_type_and_set_field_writes_keep_the_views_current`): kept started and idle; S
untemplated in the kept set; `session_actions::set_type(I, "Tables")`, idle → `instant::session_view` and
`instant::template_view` equal the store's builds (template `Some(Tables)`); `session_actions::set_field(S, Extensions,
2)`, idle → equal again, `rule_id` = the set. Checked to fail without the `set_type` announcement (kept view still
`Chair`). **Found while fixing:** attribute writes through `AttributesService::act` with the history already announce
`SessionChanged` (CR8 RU6, `attributes.rs` :670–675), so the set-field half also passes without the new call; the
writes that announced nothing are `ItemsService::set_type` / `update_identity` and `read_integration_values` (type,
title and values from the shop). The calls on the attribute paths are kept as the finding asks (cheap: one more stale
mark of parts the event already marked). Drawings are marked too (the guide follows the item type).
**B2-1.** C4(a) now builds the row's S under `TestApp::with_camera_and_shop()` (24 Main of which one framed, one split,
one with an `uploaded` gallery link, two shot through the camera with their exposures, one of them with a quick picture
file; 3 Condition; 3 unreviewed) and asserts `upload_states`, `quick_previews`, `exposures` element by element and the
compositions equal to `compositions_in_session` in photo order (framed rect and split kind as saved).
**B2-2.** C6(c) waits after open S, open T and leave until the fake's `set_current_collection:` op shows that switch's
folder (the last Capture One step of each switch) before the next step and before counting.
**Assumption.** The new row is numbered C10(f) (kept current; the plan's tables are not edited by sessions).
**Probes (applied and reverted, not committed).** `crates/integrations/src/session_actions.rs` (the announcement removed
from `set_type`, then from `set_field`; restored from a copy each time), `crates/testkit/tests/suite/cr28_kept_views.rs`
(two `eprintln!` lines to find why the second probe stayed green; restored from a copy).

### 2026-12-08 — re-review r2 (Claude Opus 5.5, pipeline-reviewer) — APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED (fix 1); checkpoint `1a2d4ad4` in `git log` (parent `b31376cc`). **Perimeter.** `git show
--stat 1a2d4ad4` = `crates/integrations/src/{kept.rs, session_actions.rs, item_pick.rs}`,
`apps/desktop/src-tauri/src/commands/{items.rs, attributes.rs, search.rs}`, `cr28_kept_views.rs`,
`cr28_open_never_waits.rs`, guide 04, this plan file: all inside r1's allowed files; later commits touch only
`docs/implementation/{handoffs,prompts}`. **Checks (once each, tree `f3231cea` clean, code = `1a2d4ad4`).** `cargo test
-p psm-testkit --test suite -- cr28_open_never_waits:: cr28_kept_views::` 27 passed · `cargo test -p psm-integrations
--lib` 165 passed · `cargo test -p psm-desktop --lib` 142 passed · clippy `-D warnings`, `cargo fmt --all -- --check`,
`npm run typecheck` clean. The fix's full-suite stamp (2208 passed) stands.
**B1-1 resolved.** `KeptViews::item_changed` marks all four parts of every entry whose kept session view shows the item
(and every entry not yet built), enqueues them and the pages; each `stale()` raises the part's generation, so a build in
flight across the write is refused (`Part::offer`). Called after the write succeeded at every write site of r1's list
(`grep` of `set_type` / `update_identity` / `read_integration_values` / `set_value` / `clear` / `fill_defaults` /
`keep_link` in integrations and the desktop commands: all covered except research, note below), never inside a store
transaction (`with_service` opens none), so no lock-order hazard with the kept thread. Moving `item_type_set`'s body to
`session_actions::set_type` is a declared, sound divergence (same service call, the App's clock). C10(f) observes both
halves at the row's boundary (kept answers = store builds; `Some(Tables)`, then the set's `rule_id`); its type half
fails without the announcement (kept view stays `Chair` at the same revision).
**B2-1 resolved.** C4(a) builds the row's S (24 Main incl. framed, split, `uploaded` link, two exposures, one quick
picture file; 3 Condition; 3 unreviewed) and asserts `upload_states`, `quick_previews`, `exposures` element by element
against per-photo expectations, compositions equal to `compositions_in_session` in view order, `locks=1`. All-`None`
vectors or a misplaced fact now fail.
**B2-2 resolved.** C6(c) waits after open S, open T and leave until the fake records `set_current_collection:…/<folder>`
(the last Capture One call of `activate`/`deactivate` in camera-independent mode; `slow_step` counts at the funnel's
entry, before the op is recorded); no fake op names `_Unassigned` before the leave, so the last wait is the leave's own.
No open is overtaken.
**Triage.** No blocking item remains; nothing to classify.
**Notes** → `backlog_corrections/CR28_screens_open_at_once.md` "Re-review r2 notes": research's shop read and results
do not tell the kept set; `item_changed` also on a failed shop read (harmless).
**Probe declaration.** None: no file touched outside this session's documents.
