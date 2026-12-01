---
phase: CR12_fewer_trips_and_fixes
title: Fewer trips and the day's fixes — every phone answer carries the session's revision and the phone's own actions are answered with the new session (no re-read), several "changed" messages become one read, the phone keeps hashed app files and versioned pictures, a picture request no longer writes the database, the session read stats each picture once; a camera that dropped is checked before the cached reconnect (no 75 s hang), opening a session returns without waiting for Capture One, a storage warning that cannot change is told once, files the ledger filed are taken without the 1 s look, one measurement locates the live freezes; the comparison's two crop previews sit together
difficulty: high
projection: no
depends_on: [CR11_all_fields_and_comparison]
blocked_on: none
---
# CR12 — Fewer trips and the day's fixes (book 10J LV-D23 (4) and its three fixes, 10G §12 rule 6 amended, changelog D27)

**Tracker:** APPROVED (2026-12-01, opus) — review r1 APPROVED_WITH_NOTES: perimeter = the declared files of U1–U5 + close (`698d96df^..0e653f6a`); review-mode checks green (suite cr12 32/32, sidecar ctest 2/2 with C11 and C15, Vitest phone + settings 69 files / 544, typecheck); all 51 rows have a boundary test that fails on a wrong outcome; SY1 reading rule, SY6 one `metadata`, DF2 "no other wait" hold by reading; H1–H8 hold; 5 notes in `backlog_corrections/CR12_fewer_trips_and_fixes.md`.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
Book **10J LV-D23 (4)** (fewer trips), the three fixes D27 records, the measurement of the remaining live freezes, and
**10G §12 rule 6's amendment** (the crop previews together):
(U1) **sync on the Mac** (§5 **SY1, SY2, SY4, SY5, SY6**): the session revision on `GET /session`, every action answer and
the `capture` message; action answers carry the new session; cache headers; no database write per picture; one file call
per picture per read; the request's time in its log line.
(U2) **sync on the phone** (§5 **SY3**, SY4's example version): a view never replaced by an older one; one read for several
messages; the phone's own actions answered without a read.
(U3) **the day's fixes** (§5 **DF1, DF2, DF3, DF5**): the reach check before a cached Wi-Fi reconnect; opening a session
without waiting for Capture One; a "not cleared" that cannot change told once; filed files taken at once.
(U4) **the freeze measurement** (§5 **DF4**): `gap_ms_max` and `gaps_400` at every hop of the live picture.
(U5) **the crop previews together** (§5 **CP5a**).
**Not here:** instant actions and request ids (CR13); the quick picture (CR14); any change to the live picture's pacing,
frames, hub or playout (LM0, PB); the camera-side items D23 leaves to the owner.

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 5 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR12·C<n>(<row>)`. Tests are named after their row (`cr12_c1a_<slug>`; Rust, C++ and TypeScript alike).
- **Open details:** read book 10J LV-D23 first, then `master_plan_corrections.md` §5 **SY, DF, CP5a**, §4.13, §6 (v8), §8
  (v8); then pick the smallest option with the existing components and tokens. Record each under **Assumptions**.
- §3's Perimeter rule applies. It names the construction-only edits this plan expects.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR12_fewer_trips_and_fixes.md`.
- **Implementer: Claude** (the orchestrator launches with `PSM_IMPLEMENTER=claude`). The plan sets no `implementer:` key.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Sync on the Mac: revision, answers with the session, cache headers, pairing writes, one file call per picture, request time (SY1, SY2, SY4–SY6) | 6 | 20 | yes (Rust integrations, core, infra; testkit; guide) |
| U2 | Sync on the phone: apply only newer, one read for several messages, answers used, example version (SY3, SY4) | 4 | 10 | yes (TypeScript phone; guide) |
| U3 | The day's fixes: reach check, open without waiting, told once, filed files at once (DF1, DF2, DF3, DF5) | 4 | 13 | yes (C++ sidecar; Rust core, infra, integrations, desktop commands; testkit; guide) |
| U4 | The freeze measurement at every hop (DF4) | 3 | 5 | yes (C++ sidecar; Rust core, integrations; TypeScript phone; guide) |
| U5 | The crop previews together (CP5a) | 1 | 3 | yes (TypeScript Mac; CSS; guide) |
| **Total** | | **18** | **51** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §3 (v8 delta), **§4.13, §5 SY, DF, CP5a, the v8 notes**, §5 LM, LM6a, PB, SW (unchanged
  context), §6 (v8), §8 (v8), §9.
- Book `10J` **LV-D23** whole, LV-D21 (1), LV-D22, MC-LV1–MC-LV3; `10G` §12 rule 6 with its amendment; changelog D23–D27.
- `master_plan_live.md` §5 PH4–PH7, PH9.5a, HB1–HB4 (what U1–U2 amend in effect), CS4a.
- Guide: `02_architecture.md` §The phone server, §Live camera frames, §Capture target switches, §Arrival, §Storage and
  retention; `05_working.md` §Where the logs are.

## What planning found (verified in code)
- **The phone today** (`apps/desktop/src/phone/PhoneApp.tsx`): one reducer (`state.ts:160–200`); `readSession()`
  (:110–125) replaces `view` wholesale, guarded only by an `asked` counter (no revision); reads start on every `session`
  message (:161), every socket open (:198), after every successful POST (`choose` :286, `retakeShot` :318, `saveFraming`
  :360, `drop` :455, `swipe` :492) and after most refusals (`refused` :128–139). No polling.
- **The Mac today** (`crates/integrations/src/phone/`): POSTs answer `{ok: true}` (reframe `{revision}`), `routes.rs:412`,
  :570, :594; each request runs `verify` (`routes.rs:103–107`) whose `phone_pairing_seen` writes `last_seen_at` every time
  (`pairing.rs:71–77`), pictures included; every file answer is `Cache-Control: no-store` with no ETag
  (`routes.rs:212–222`), the hashed `/assets/*` and the versioned previews included; the example URL has no version
  (`api.ts:198`). One move emits a `PhotoChanged` per changed photo plus `SessionChanged` (`template_placement.rs:716–733`),
  each a `session` message (`ws.rs:129–159`) with a process-wide `rev` the phone ignores and `GET /session` does not carry.
- **Events reach the sockets synchronously** (`EventHub::emit` calls observers on the emitting thread,
  `crates/integrations/src/lib.rs:1619–1635`), so a route that reads `rev` after its service returns already counts the
  action's messages (SY1).
- **The cost of one read** (`services/phone_view.rs`): two transactions (`CurrentShots::current`, :206, then the view's),
  each with `template_of` → CR8's `settle`; a place row per Main photo (twice); a composition per shown photo; and per shown
  photo `full_frame_preview`'s `is_file` (:168–173) plus the token's `metadata` (:130–139). SY6 makes it one `metadata`.
- **The 75 s hang** (DF1): after a lost Wi-Fi session P63 reconnects to the cached `direct-ip:` endpoint
  (`sdk_adapter.cpp:18–21, 50–52`); `CameraSession::connect` fetches the SSH fingerprint first (`camera_connection.cpp:
  452–476`), a blocking SDK call that opens a TCP connection to the camera; with the camera off nothing answers and the call
  waits for macOS's unanswered-connect time (75 s), which the log's `duration_ms=75001` on `connect.result`
  (`transport_manager.cpp:398–408`) shows. `connect_timeout_s` (20) bounds only the wait for `OnConnected`, later.
- **Opening a session already files at once** (A16): `session_activate` claims the filing target first, then waits for
  `CAPTURE_TARGET_ORDER.run(… activate)` (`apps/desktop/src-tauri/src/commands/sessions.rs:604–627`), the Capture One part
  (`SessionsService::activate`, `crates/core/src/services/sessions.rs:257–282` in the camera-independent branch), ≈ 1.6 s.
  DF2 stops the command from waiting for that part.
- **"Not cleared" every 15 minutes** (DF3): `clear_item` → `retention::verify` (`storage.rs:866–884`); a `Missing(n)` or an
  `Err` sets `verify_after = now + VERIFY_RETRY` (900 s, `storage.rs:100, 820`) and logs again each time. `media_readback`
  answers `Error::NotFound("product <id>")` for a null product (`shopify/adapter.rs:1784–1787`): the log's `read failed
  error=not_found: product …`. The expected images are the latest Done publish's links (`retention.rs:66–102`), so a missing
  one is: a link not `ready`, a ready link without a media id, or a media id the shop does not list.
- **`filed_to_row_ms` ≈ 1.1 s** (DF5): a watcher event puts the file in `pending` with `next = now + 1 s`
  (`arrival.rs:203–233`); `tick` accepts it at the first look that finds it unchanged (:235–284). The capture ledger renames a
  complete, size-checked file into place (10E R-I27), so for its files the second look only waits.
- **Where the freezes could be** (DF4): `liveview.stats` has frame-number gaps (`frame_gaps`) but no time gaps; `live.source`
  has counts only; `live.viewer` has send times; `client_stats` has draw gaps (`gap_ms_*`) but not receive gaps. No hop
  says how long the picture stood still.
- **The comparison's results** (CP5a): `PresetPreview` renders the picture with its crop (`.preset-stage`) and the result
  (`.preset-result`, `aria-label` "Result" / "Result: Left and Right") together (`PresetPreview.tsx:102–129`);
  `TemplateCardBody` puts own and compared `PresetPreview`s in `.template-compare` (`TemplatesSection.tsx:184–190`);
  `.template-compare-other` has `padding-left: 10px; border-left: 2px …` (`globals.css:614`).
- **Fixtures by type** (counted with `grep`): suite answers asserted exactly and gaining fields: `json!({"session": null})`
  in 2 files (`lv2_phone_http.rs`, `lv3_server_carry.rs`), `json!({"ok": true})` 3× in `lv8_phone_sort.rs`,
  `json!({"revision": n})` 3× in `lv10_phone_composition.rs`; the p62 text "Shopify is missing 1 images" once
  (`p62_retention_after_publish.rs:580`); `p01_storage_identity.rs`'s `item_retention` column list (1 entry). The phone's
  `FakeMac` answers `GET /session` without `rev` and POSTs `{ok: true}` (`helpers.ts:62–70`): SY3 (1) and (4) keep those
  tests' behaviour (a view without `rev` is applied; an answer without `session` costs one read).

## Shared for all units
- **Suite (U1):** `crates/testkit/tests/suite/cr12_sync.rs` copies `lv2_phone_http.rs`'s fixture (`Resp`, `send`, `Fx`,
  `fixture(None)`: a templated session with containers A, B, C, a paired `TestPhone`; `arrive(a, s, n)`) and
  `lv2_phone_ws.rs`'s socket reading (the first text message of a type). Add a `head(path, headers)` variant of `send` that
  returns the response headers.
- **Suite (U3):** `cr12_fixes.rs` uses `TestApp::with_camera()` (the direct camera, as `a16_switch_cost_and_filing_target.rs`),
  the fake Capture One's `call_delay_ms`, p61's `deliver(a, name, bytes, via)`, p62's `shop_app()`, `published(a, sku, main,
  condition)`, `product_of`, `clear_all`, `health_detail` (they are `pub(crate)` or copied).
- **Suite (U4):** `cr12_freezes.rs` copies `cr5_live_measurements.rs`'s `Log`, `kv`, `dec1`, `rt`, `timings`, `pair`,
  `publish`, `viewer_windows`.
- **Vitest (U2, U4):** `__tests__/helpers.ts` (`phoneEnv`, `FakeMac`, `FakeSocket`, `chairSession`). `FakeMac` stays as it is;
  a test that needs `rev` or an answer with `session` sets it with `answer(...)` / `view`.
- **C++ (U3, U4):** `tests/mini_test.hpp`.
- **Core mechanisms (unit tests allowed):** `phone/sync.ts` `SessionSync` (CR12·C7–C8); the sidecar's `reach_outcome`
  (CR12·C11(a)); `LiveStats` (CR12·C15).

## Unit 1 — Sync on the Mac (10J LV-D23 (4); SY1, SY2, SY4, SY5, SY6)

**Unit id:** `CR12·U1` · **Rows:** CR12·C1–C6 · **Changes app files:** yes

### Goal
`GET /session` and every action answer carry the revision; action answers carry the new session; the `capture` message
carries the revision; files carry SY4's cache headers; a picture request writes nothing (once a minute at most); a read
stats each picture once; every `phone.request` line has its time.

### Read first
- `crates/integrations/src/phone/{routes.rs, ws.rs (Feed, AppEventsBridge, the capture message), pairing.rs, wire.rs,
  server.rs}`, `crates/core/src/services/phone_view.rs`, `crates/infra/src/sqlite/store.rs` (`phone_pairing_seen`).
- Tests `crates/testkit/tests/suite/{lv2_phone_http.rs, lv2_phone_ws.rs, lv8_phone_sort.rs, lv10_phone_composition.rs}`.

### Files
- **New:** `crates/testkit/tests/suite/cr12_sync.rs` (C1–C6) and its `mod` line.
- **Edited:** `crates/integrations/src/phone/{ws.rs, routes.rs, wire.rs, server.rs}`; `crates/core/src/services/phone_view.rs`
  (`example_version`, one `metadata`); `crates/infra/src/sqlite/store.rs` (`phone_pairing_seen`).
- **Earlier tests expected to change in behaviour** (each answer gains fields; the asserted fields are unchanged):
  `lv2_phone_http.rs` and `lv3_server_carry.rs` (`json!({"session": null})` → `["session"]` is null), `lv8_phone_sort.rs`
  (3× `json!({"ok": true})` → `["ok"] == true`), `lv10_phone_composition.rs` (3× `json!({"revision": n})` → `["revision"] ==
  n`).

Guide: `02_architecture.md` §The phone server (the revision, answers with the session, cache headers, `last_seen_at` once
a minute); `04_change_impact.md` (a route's answer ↔ `phone_view` and SY1's reading rule; a file served under `v` ↔ its
token; the hashed assets ↔ `immutable`); `05_working.md` (`phone.request … ms=`).

### Core mechanisms
None.

### Ordered tasks
1. **SY1** `Feed::new(seed)` with `seed = max(1, now_ms) × 1000` at the `PhoneServer`'s creation; `Feed::rev()`; the
   `session` messages unchanged otherwise.
2. **SY2** `GET /session` → `{session, rev}` (read `rev`, then the view). The action routes answer `{…, rev, session}`;
   a failed view build after a committed action → the answer without `session`. `capture` message + `rev`.
3. **SY4** the cache rules (`wire::CacheRule`, `cache_control`, `etag`) on every static and file answer, `304` on a
   matching `If-None-Match` for the page; `PhoneShot.example_version`.
4. **SY5** `phone_pairing_seen`'s conditional write.
5. **SY6** one `metadata` per image; `phone.request … ms=`.
6. Tests; guide.

### Criteria (6 criteria, 20 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR12·C1(a) | `GET /session` and the socket (suite `cr12_sync.rs`, `TestPhone`) | `GET /session` (r0); a socket open; `POST /current {B}`; the next `session` message (m); `GET /session` again (r1) | r0's body has `session` and an integer `rev`; `m.rev > r0.rev`; `r1.rev ≥ m.rev` | SY1, SY2, LV-D23 (4) |
| CR12·C1(b) | the seed | the App's clock at T ms when the `TestPhone` starts; `GET /session` | `rev ≥ T × 1000` | SY1 (a relaunch counts higher) |
| CR12·C1(c) | no session | `deactivate`; `GET /session` | body `session` null and an integer `rev` | SY2 |
| CR12·C2(a) | `/current` answer | B empty; `POST /current {session_id, container_id: B}` | 200; `ok` true; `session.current` = `{kind: "shot", container_id: B}`; `rev` ≥ the `rev` of the `session` message the change sent (read from the socket) | SY2, SY1's reading rule |
| CR12·C2(b) | `/retake` answer | A filled; `POST /retake {A}` | `session`: A's `photo` null, `current` A; `ok` true; integer `rev` | SY2 |
| CR12·C2(c) | `/photos/<id>/move` answer | A's photo onto empty B (`{kind: "container", container_id: B}`) | `session`: B's photo = that id, A's photo null | SY2 |
| CR12·C2(d) | `/classify` answer | A's photo `to: "condition"` | `session.condition` ends with that id; A's photo null | SY2 |
| CR12·C2(e) | `/delete` answer | a Condition photo; `POST /photos/<id>/delete` | `session.condition` no longer has it | SY2 |
| CR12·C3(a) | `/composition` answer (as `lv10_phone_composition.rs`) | a photo with a full-frame preview; a valid save at its revision | `revision` 1; `rev` integer; that photo's `composition` in `session` has the saved rect | SY2 |
| CR12·C3(b) | `/composition/reset` answer | then reset at revision 1 | `revision` 2; `session` present | SY2 |
| CR12·C3(c) | `/capture` answer and the `capture` message | the direct camera, a socket; `POST /capture`; the fake helper reports `capture.exposed` for it | the answer has `capture_id`, `rev`, `session`; the socket's `capture` message `exposed` has `rev` ≥ the `rev` of the `session` message the binding sent | SY2 (the `capture` message counts the binding) |
| CR12·C3(d) | a refusal | `POST /current {A}` with A filled | 409; body exactly `{error: {code: "shot_filled", message}}` (no `rev`, no `session`) | SY2 |
| CR12·C4(a) | `/assets/<file>` | a file under the web root's `assets/` | `Cache-Control: public, max-age=31536000, immutable` | SY4 |
| CR12·C4(b) | `/phone/` | `GET /phone/`; again with `If-None-Match` = its `ETag`; again with another tag | the first: 200, `Cache-Control: no-cache`, `ETag: "<len>-<modified ms>"`; the second: 304, empty body; the third: 200 | SY4 |
| CR12·C4(c) | `/photos/<id>/preview` | the photo's current `preview` token as `v`; no `v`; `v=stale` | `private, max-age=31536000, immutable`; `no-store`; `no-store` (each 200) | SY4 |
| CR12·C4(d) | `/containers/<id>/example` | A with an example, B without; `GET /session`; A's example with `v=<A.example_version>`; then A's example replaced (`TemplatesService::container_example_set`, another image) and `GET /session` | A's `example_version` a string, B's null; the example answer `immutable`; after the replacement A's `example_version` differs | SY4 (PhoneShot + `example_version`) |
| CR12·C4(e) | icon, manifest, an error | `/phone/icon.png`; the manifest; a preview of a photo of another session (404) | `public, max-age=86400`; `no-store`; `no-store` | SY4 |
| CR12·C5(a) | `last_seen_at` (`PhonePairings::list`) | three preview requests at T, T+10 s, T+50 s (the App's clock) | `last_seen_at` = T after each | SY5 ("a picture request no longer writes to the database") |
| CR12·C5(b) | a minute later | a request at T+61 s | `last_seen_at` = T+61 000 | SY5 |
| CR12·C6(a) | the log (lines written on the server's threads: `in_own_process`, as CR5's log rows) | `GET /session`; a preview `GET`; a refused POST | each `phone.request` line has `ms=` followed by digits only | SY6 |

### Delegated choices
- The helper that reads `rev` then the view for every answer (one function, all routes).
- Whether `Feed`'s seed comes from `AppHandles.clock` at `PhoneServer::start` or from `SystemClock` (the test's clock must
  be the App's, as C1(b) needs).

### Notes
- C4 asserts our headers, never a browser's cache (RFC 9111/8246/9110 are the contract).
- SY6's one `metadata` per picture is checked by reading (Review mode); no row counts file calls (flow §4).

### Unit test commands
- `cargo test -p psm-testkit --test suite -- cr12_sync:: lv2_phone_http:: lv2_phone_ws:: lv8_phone_sort:: lv10_phone_composition:: lv3_server_carry::`
- `cargo clippy -p psm-integrations -p psm-core -p psm-infra -p psm-testkit --all-targets -- -D warnings`

## Unit 2 — Sync on the phone (10J LV-D23 (4); SY3, SY4)

**Unit id:** `CR12·U2` · **Rows:** CR12·C7–C10 · **Changes app files:** yes

### Goal
The phone applies a view only when it is not older than the one shown; `session` messages it already has start nothing;
several during a read cost one more read; its own actions' answers are applied with no read; the example picture's URL
carries its version.

### Read first
- `apps/desktop/src/phone/{PhoneApp.tsx, api.ts, socket.ts, state.ts}`, `components/TemplateLayer.tsx` (the example URL).
- `master_plan_corrections.md` §5 **SY3**.
- Tests `phone/__tests__/{helpers.ts, lv3_main.test.tsx, lv9_one_step.test.tsx}`.

### Files
- **New:** `apps/desktop/src/phone/sync.ts` (`SessionSync`); `apps/desktop/src/phone/__tests__/cr12_sync.test.tsx` (C7–C10).
- **Edited:** `PhoneApp.tsx` (reads and answers through `SessionSync`; PH9.5a's end (a) = "every outstanding request is
  answered and a view with `rev` ≥ the last answer's `rev` is applied (that answer's own `session` counts)"; ends (b)–(d)
  unchanged until CR13); `api.ts` (`rev`, `ActionAnswer`, `example_version`, `exampleUrl(…, version)`); `socket.ts` (the
  `session` message's `rev` typed); `components/TemplateLayer.tsx` (and any other `exampleUrl` caller).
- **Earlier tests expected to change in behaviour:** none (`FakeMac` answers without `rev`/`session`: SY3 (1), (4)).

Guide: `02_architecture.md` §The phone server (the phone's reading rules); `04_change_impact.md` (the phone's reads ↔
SY3; the example URL ↔ `example_version`).

### Core mechanisms
`SessionSync` (SY3): CR12·C7, C8.

### Ordered tasks
1. **SY3** `SessionSync` with `shown`, `wanted`, `reading`, `acting`; `readSession` and the action calls go through it;
   `onOpen` resets `shown`.
2. The action wrappers return `ActionAnswer`; `choose`, `retakeShot`, `saveFraming`, `drop`, `swipe` offer the answer's
   `session` and read only by SY3 (4).
3. PH9.5a's end (a) on revisions (above).
4. **SY4** `exampleUrl(token, id, version)`.
5. Tests; guide.

### Criteria (4 criteria, 10 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR12·C7(a) | the dock (Vitest `cr12_sync.test.tsx`, `phoneEnv`) | two reads in flight (held): the later answered first with `rev` 9 and current C, then the earlier with `rev` 7 and current B | the dock's current tile is C after both | SY3 (1), LV-D23 (4) |
| CR12·C7(b) | a reconnect | shown `rev` 9; the socket closes and opens; the read answers `rev` 3, current B | the dock's current tile is B | SY3 (5) (a relaunched Mac is never ignored) |
| CR12·C7(c) | a view without `rev` | `FakeMac.view` without `rev`, current B, after a view with `rev` 9 | the dock's current tile is B | SY3 (1) |
| CR12·C8(a) | messages already shown | shown `rev` 9; `session` messages `rev` 8 and 9 | no `GET /session` after them | SY3 (2) |
| CR12·C8(b) | a burst during a read | shown `rev` 9; message `rev` 10 (a read starts, held); messages 11, 12, 13; the read answers `rev` 11 | exactly two `GET /session` in all (the first, and one more after it) | SY3 (2), (3) ("several in a row become one read") |
| CR12·C8(c) | messages during an action | tap empty B (POST held); messages `rev` 10, 11; the answer `{ok, rev: 11, session}` | no `GET /session` from the tap to after the answer | SY3 (2), (4) |
| CR12·C8(d) | an answer older than a message | as (c), the answer `rev` 10 | exactly one `GET /session` after the answer | SY3 (4) |
| CR12·C8(e) | an answer without `session` | tap empty B; the answer `{ok: true}` | exactly one `GET /session` after it | SY3 (4) (an older Mac; compat) |
| CR12·C9(a) | the action answer applied | tap empty B; the answer `{ok, rev: 10, session}` with current B | the dock's current tile is B; no `GET /session` after the tap | SY2, SY3 (4) |
| CR12·C10(a) | the example URL | the current shot with `example: true`, `example_version: "ex1"`; another with `example_version` absent | the template layer's `<img>` `src` ends `&v=ex1`; the other's has no `&v=` | SY4 |

### Delegated choices
- Whether `SessionSync` is a class or a small reducer; where `wanted` lives.

### Notes
- CR13 replaces PH9.5a's chain with the pending layer; U2 only moves its end (a) onto revisions so CR12 closes green.

### Unit test commands
`cd apps/desktop && npx vitest run src/phone` · `npm run typecheck`

## Unit 3 — The day's fixes (changelog D27; DF1, DF2, DF3, DF5)

**Unit id:** `CR12·U3` · **Rows:** CR12·C11–C14 · **Changes app files:** yes

### Goal
A cached Wi-Fi reconnect first checks the camera answers (3 s at most) instead of hanging 75 s; opening and leaving a
session return once the filing target is stored; a "not cleared" that cannot change is told once and not read again until
the item is published again; a file the ledger filed becomes a photo without the 1 s look.

### Read first
- `native/camera-sidecar/src/{sdk_adapter.cpp, camera_connection.cpp (:400–576), transport_manager.cpp (:341–440),
  sdk_stub.cpp}`, `include/crlab/camera.hpp`, `CMakeLists.txt`, `tests/test_transport_manager.cpp`.
- `apps/desktop/src-tauri/src/commands/sessions.rs` (:580–660), `crates/core/src/services/sessions.rs` (`claim_target`,
  `activate`, `deactivate`, `SwitchOrder`).
- `crates/core/src/services/{storage.rs (:760–945), retention.rs (:60–150)}`, `crates/infra/src/sqlite/ensure.rs`.
- `crates/core/src/services/arrival.rs` (:118–284), the store's `delivery_for_path`.
- Tests `a16_switch_cost_and_filing_target.rs`, `p61_storage_cleanup_and_budget.rs`, `p62_retention_after_publish.rs`.

### Files
- **New:** `native/camera-sidecar/include/crlab/reach.hpp`, `src/reach.cpp`, `tests/test_reach.cpp` (C11);
  `crates/integrations/src/session_switch.rs` (+ `mod`); `crates/testkit/tests/suite/cr12_fixes.rs` (C12–C14) and its `mod`
  line.
- **Edited:** `native/camera-sidecar/{src/sdk_adapter.cpp, include/crlab/camera.hpp, CMakeLists.txt}`;
  `apps/desktop/src-tauri/src/commands/sessions.rs` (the two commands call `session_switch`);
  `crates/core/src/services/{storage.rs, retention.rs, arrival.rs}`, `crates/core/src/ports/store.rs`,
  `crates/infra/src/sqlite/{ensure.rs, store.rs}`; `crates/testkit/src/test_app.rs` (`handles()` if missing).
- **Construction-only edits expected:** `p01_storage_identity.rs`'s `item_retention` columns gain `blocked_reason`,
  `blocked_seq`; any `ItemRetention { … }` literal gains `blocked: None`.
- **Earlier tests expected to change in behaviour:** `p62_retention_after_publish.rs` `c2a…`: its first expected text
  becomes "Not cleared: SKU-7 — Shopify is missing 1 image; publish it again to replace them" (DF3); its second ("could
  not be read") stands.

Guide: `02_architecture.md` §Capture target switches (the command returns at the claim), §Arrival (filed files at once),
§Storage and retention (blocked items), §Camera runtime (the reach check); `04_change_impact.md` (the retention block ↔ a
new publish; the reach port ↔ SSH on the camera); `05_working.md` (`connect.unreachable`, the two `storage.not_cleared`
forms).

### Core mechanisms
`reach_outcome` (DF1): CR12·C11(a).

### Ordered tasks
1. **DF1** `reach`, `reach_outcome`, `SdkCameraAdapter::set_reach`; the probe in `connect` for `direct-ip:` endpoints;
   `connect.unreachable`; CMake.
2. **DF2** `session_switch::{open, leave}` (claim, then the Capture One part on its own thread through
   `CAPTURE_TARGET_ORDER.run`; a tethered camera waits as today); the commands call them.
3. **DF3** `Verification::{ProductGone, Missing(MissingImages)}`; the block columns (`ensure_retention_columns`), its
   write and read; the scan skips a blocked item while `published_seq` is unchanged; the two lines; the health texts (§6 v8).
4. **DF5** `observe` accepts a done delivery's file of the same size at once.
5. Tests; guide.

### Criteria (4 criteria, 13 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR12·C11(a) | `reach`, `reach_outcome` (ctest `test_reach.cpp`, stub build) | a loopback listener's port; a loopback port with no listener; `reach_outcome` of `ETIMEDOUT`, `EHOSTUNREACH`, `ENETUNREACH`, `EHOSTDOWN`, `ECONNREFUSED`, `EACCES` | `Reachable`; `Reachable`; `Unreachable` ×4, `Reachable`, `Reachable` | DF1 |
| CR12·C11(b) | `SdkCameraAdapter::connect` (ctest) | `ConnectOptions` with `ip` set and `ssh_user` "u" (then empty); `set_reach` answering `Unreachable` and recording `(ip, port)`; `discover(Wifi)`; `connect(endpoint)` | the endpoint is `direct-ip:<ip>`; the result `ok` false, `fatal` false, `sdk_error` 0, message "camera not reachable"; the probe saw port 22 (then 15740); one `connect.unreachable` event with `transport` "wifi" and that `port`; no stub SDK message ("built without the Sony Camera Remote SDK") in the result | DF1 ("gives up much sooner than 75 s", no SDK call) |
| CR12·C11(c) | a camera that answers | the same with the probe answering `Reachable` | the result is the stub session's own connect failure (its message), i.e. the connect went on as today | DF1 ("a slow-but-good connect still succeeds": nothing else changes) |
| CR12·C12(a) | `session_switch::open` (suite `cr12_fixes.rs`, `TestApp::with_camera()`) | sessions S and T; the fake Capture One's `call_delay_ms` 1 500; `open(&h, T)` | it returns within 1 000 ms (`Instant`); `active_session_id` = T on return | DF2 (does not wait) |
| CR12·C12(b) | a photo during the switch | right after (a) returns, a delivery through the ledger (`deliver`, Wi-Fi) | its photo is in T, its file in T's capture folder | DF2 (ordering guarantee), A16 |
| CR12·C12(c) | Capture One catches up, in order | `open(&h, S)` then at once `open(&h, T)`; wait until the fake's ops hold a `set_capture_folder` (≤ 10 s) | the last capture folder the fake was set to is T's, and `active_session_id` is T | DF2, A10 (the last request holds) |
| CR12·C12(d) | a tethered camera | `TestApp::new()` (the camera through Capture One); `call_delay_ms` 1 500; `open(&h, T)` | it returns after ≥ 1 500 ms with the fake's capture folder already T's | DF2 (unchanged with a tether) |
| CR12·C13(a) | the product gone (p62 fixtures) | `published(a, "SKU-9", 1, 0)`; its product removed from the fake shop; clock + 5 days; `clear_all` | nothing cleared; files kept; health text "Not cleared: SKU-9 — the product is no longer on Shopify; its files are kept"; one line `storage.not_cleared item=SKU-9 reason=product_gone` | DF3 |
| CR12·C13(b) | never asked again | then clock + `VERIFY_RETRY` + 60 s, `clear_all`; `kill_and_restart`; `clear_all` | the fake shop's `media_readback` reads for that product unchanged after each; no new `storage.not_cleared` line; the health text unchanged | DF3 ("told once, not retried all day") |
| CR12·C13(c) | a new publish unblocks | a block as (a) with images missing instead (one gallery image removed); the item published again (its session's `published_seq` changes, the p62 publish flow); `clear_all` | the shop is read again for it (one more `media_readback`) | DF3 |
| CR12·C13(d) | images missing | p62's case (one of two gallery images removed) | health "Not cleared: SKU-7 — Shopify is missing 1 image; publish it again to replace them"; one line `storage.not_cleared item=SKU-7 reason=images_missing missing=1 not_uploaded=0 no_media_id=0 not_on_shop=1`; blocked as (b) | DF3 ("find out why they stay") |
| CR12·C14(a) | arrival (the app's `ArrivalService`) | a Wi-Fi delivery the ledger filed (`deliver`); the watcher event for its final path; `tick` at the same monotonic time | the photo row exists after that `tick` | DF5 |
| CR12·C14(b) | a file not filed by the ledger | a RAW written into the session's capture folder by hand; the watcher event; `tick` at the same time; `tick` after the clock's `mono` + 1 s | no photo after the first `tick`; the photo after the second | DF5 (others keep the look) |

### Delegated choices
- How `session_switch` keeps the commands' service construction (a closure over cloned `Arc`s, as today).
- Where the block lives in the store (`item_retention` columns, as §4.13) and the port method's shape.
- The C++ loopback setup (an ephemeral listener; a port taken then closed).

### Notes
- C11 never leaves the Mac (loopback only); the "no answer" branch is covered through the injected probe and
  `reach_outcome` (rule 9).
- C12(a) and (d) are timing rows with wide margins (1 000 ms vs a 1 500 ms delay).

### Unit test commands
- `tools/sidecar/build.sh --stub --test`
- `cargo test -p psm-testkit --test suite -- cr12_fixes:: a16_switch_cost_and_filing_target:: p62_retention_after_publish::`
- `cd apps/desktop && npm run build` (once), then `cargo check -p psm-desktop`
- `cargo clippy -p psm-core -p psm-infra -p psm-integrations -p psm-testkit -p psm-desktop --all-targets -- -D warnings`

## Unit 4 — The freeze measurement (changelog D27; DF4)

**Unit id:** `CR12·U4` · **Rows:** CR12·C15–C17 · **Changes app files:** yes

### Goal
Every hop of the live picture reports, per 10-s window, its longest gap between frames and how many gaps were ≥ 400 ms,
so a freeze in the log is located at the first hop that shows it.

### Read first
- `native/camera-sidecar/include/crlab/liveview.hpp` (`LiveStats`), `src/live_runner.cpp`; `crates/integrations/src/camera/`
  (the `live.source` line), `crates/integrations/src/phone/{ws.rs (ViewerWindow), client_stats.rs}`,
  `apps/desktop/src/phone/stats.ts`.
- `master_plan_corrections.md` §5 **LM1, LM4, LM6, LM6a, LM8**, DF4.
- Tests `tests/test_liveview.cpp` (`cr5_…`), `cr5_live_measurements.rs`, `phone/__tests__/cr5_client_stats.test.tsx`.

### Files
- **New:** `crates/testkit/tests/suite/cr12_freezes.rs` (C16) and its `mod` line; `apps/desktop/src/phone/__tests__/
  cr12_freezes.test.tsx` (C17(a)).
- **Edited:** `liveview.hpp`, `live_runner.cpp`, `tests/test_liveview.cpp` (C15); the `live.source` emitter; `ws.rs`;
  `client_stats.rs` (inline C17(b)); `stats.ts`.

Guide: `05_working.md` §Where the logs are (the new fields) and LM8's recipe + **"How to read a freeze"**: take the 10-s
window of the freeze; the first hop of camera → helper (`liveview.stats new_gaps_400`), helper → Mac (`live.source
gaps_400`), Mac → phone (`live.viewer gaps_400`), the phone receiving (`phone.client_stats rx_gaps_400`), the phone drawing
(`gaps_400`) that is > 0 is where the picture stopped.

### Core mechanisms
`LiveStats` (window fields): CR12·C15.

### Ordered tasks
1. `LiveStats::on_pull(…, at_ms)`; `new_gap_ms_max`, `new_gaps_400` in the window.
2. `live.source` + `gap_ms_max`, `gaps_400` (hub publishes); `live.viewer` + the same (completed binary writes).
3. `client_stats` optional keys on the phone and the Mac's parser and line.
4. Tests; guide.

### Criteria (3 criteria, 5 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR12·C15(a) | `LiveStats` window (ctest) | new frames at 0, 100, 200, 700, 800, 1 300 ms; the window | `new_gap_ms_max` 500.0, `new_gaps_400` 2; a window with one new frame: `new_gap_ms_max` "-", `new_gaps_400` 0 | DF4 (camera → helper) |
| CR12·C16(a) | `live.source` (suite, CR5's log capture) | frames published by the hub, a 450 ms pause between the 3rd and 4th; the next window line | `gaps_400=1`; `gap_ms_max` ≥ 450.0 | DF4 (helper → Mac) |
| CR12·C16(b) | `live.viewer` | a phone socket showing Live; the same frames | that viewer's line `gaps_400=1`, `gap_ms_max` ≥ 450.0 | DF4 (Mac → phone) |
| CR12·C17(a) | the phone's report (Vitest) | frames received at 0, 100, 600 ms and drawn at 0, 100, 650 ms; the report | `rx_gap_ms_max` 500, `rx_gaps_400` 1, `gaps_400` 1 | DF4 (the phone) |
| CR12·C17(b) | the Mac's parser (inline `client_stats.rs`) | a report with the three keys; one without them; one with `rx_gaps_400: -1` | the first's line ends `… rx_gap_ms_max=500.0 rx_gaps_400=1 gaps_400=1`; the second accepted with `rx_gap_ms_max=- rx_gaps_400=- gaps_400=-`; the third rejected | DF4, LM6a (optional keys) |

### Delegated choices
- Where the hub's publish gap is measured (the publish call or the reader thread), as long as it is between consecutive
  `Forwarded` frames.

### Notes
- C16's pause is real time (the hub stamps `Instant::now()`); 450 ms against a 400 ms threshold leaves margin.

### Unit test commands
- `tools/sidecar/build.sh --stub --test`
- `cargo test -p psm-testkit --test suite -- cr12_freezes:: cr5_live_measurements::` · `cargo test -p psm-integrations --lib phone::client_stats::`
- `cd apps/desktop && npx vitest run src/phone`

## Unit 5 — The crop previews together (10G §12 rule 6 amended; CP5a)

**Unit id:** `CR12·U5` · **Rows:** CR12·C18 · **Changes app files:** yes

### Goal
With a comparison, the two shots' crop previews sit together in one row under the two pictures, side by side, touching,
the same height; the two columns are the same width.

### Read first
- `apps/desktop/src/features/settings/{PresetPreview.tsx, TemplatesSection.tsx (TemplateCardBody, ComparedShot)}`,
  `styles/globals.css` (:610–620).
- `docs/implementation/backlog_corrections/CR11_all_fields_and_comparison.md` (the 12 px note).
- Test `features/settings/__tests__/cr11_compare.test.tsx`.

### Files
- **New:** `apps/desktop/src/features/settings/__tests__/cr12_compare_results.test.tsx` (C18).
- **Edited:** `PresetPreview.tsx` (`result` prop, `PresetResult`); `TemplatesSection.tsx`; `styles/globals.css`.
- **Earlier tests expected to change in behaviour:** none (`cr11_compare.test.tsx` reads `.preset-crop` inside
  `compare-other`, which stays).

Guide: `01_product.md` (Compare: the crop previews together); `02_architecture.md` §Shooting templates (`PresetResult`).

### Core mechanisms
None.

### Ordered tasks
1. `PresetPreview` + `result` (default true) and the `PresetResult` block; the frame each result needs comes from its own
   picture (a shared state or callback, delegated).
2. `TemplateCardBody` with a comparison: the two stages, then `compare-results` with the own result and the compared one.
3. CSS: `.template-compare-results` (two columns, no gap, the same height), `.template-compare-other` without its padding
   and border.
4. Tests; guide.

### Criteria (1 criterion, 3 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR12·C18(a) | the card (Vitest, `cr11_compare.test.tsx`'s mocks; Armchairs, B compared with D3) | render | one element `compare-results` in card B, after `compare-own` and `compare-other`; it holds exactly two `.preset-result`, the first with the own image's `src`, the second with "asset:/tmp/203.jpg"; neither `compare-own` nor `compare-other` holds a `.preset-result` | CP5a, 10G §12 rule 6 amended ("in one place under the two shots") |
| CR12·C18(b) | without a comparison | card A | its `.preset-result` is inside the card's own picture block, as before; no `compare-results` | CP5a |
| CR12·C18(c) | the CSS (`styles/globals.css` read as text) | the rules `.template-compare-results` and `.template-compare-other` | `.template-compare-results` has `gap: 0`, `grid-template-columns: 1fr 1fr` and `align-items: stretch`; `.template-compare-other` has no `padding-left` and no `border-left` | CP5a ("touching, at the same size"; the 12 px) |

### Delegated choices
- How each result fills its stretched cell (its picture's `object-fit`), as long as both show the same height.

### Notes
- jsdom has no layout: C18(c) reads the stylesheet's text, as CR6's SW3 rows did.

### Unit test commands
`cd apps/desktop && npx vitest run src/features/settings` · `npm run typecheck`

## Guide files (flow §7A)
- `01_product.md`: the phone keeps up without re-reading; opening a session is immediate; a storage warning that cannot
  change is shown once; Compare's crop previews together.
- `02_architecture.md` §The phone server (revision, answers, cache, `last_seen_at`, the phone's reading rules), §Capture
  target switches, §Arrival, §Storage and retention, §Camera runtime, §Shooting templates.
- `04_change_impact.md`: a route's answer ↔ `phone_view` and SY1; versioned URLs ↔ tokens; the retention block ↔ a new
  publish; the reach port ↔ SSH on the camera.
- `05_working.md`: `phone.request … ms=`, `connect.unreachable`, the `storage.not_cleared` forms, the freeze fields and
  "How to read a freeze".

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
- `cargo test -p psm-testkit --test suite -- cr12_sync:: cr12_fixes:: cr12_freezes::`
- `tools/sidecar/build.sh --stub --test`
- `cd apps/desktop && npx vitest run src/phone src/features/settings` · `npm run typecheck`

Only B1–B4 block. Also check, by reading:
- **Reading rule.** Every answer that carries a session reads `rev` before it builds the view (SY1).
- **One file call per picture** in `phone_view` (SY6).
- **No other wait.** DF2 changes only when the command returns; the Capture One steps and their order are A10's.
- **Tests.** The changed earlier tests are exactly those listed (with their clause), plus construction-only ones.

Notes go to `docs/implementation/backlog_corrections/CR12_fewer_trips_and_fixes.md`.

## Manual try-out (the narrative is built from this; LV-D23 (4) and D27's fixes)
The orchestrator builds the app from this branch for the work Mac (camera helper with `--sdk`). A real session, wireless.
1. **Fewer trips.** On the phone tap empty shots, press Next, drag and swipe as on 30 Nov. A change of shot should show
   as soon as the Mac answers (well under half a second), with no visible second step. The day's log should show about one
   `GET /session` per change made on the Mac, not 3–5.
2. **Pictures kept.** Close and reopen the phone app: the app and the pictures already seen come back without loading
   again.
3. **Camera off and on.** Switch the camera off for a minute, then on. It should be back within a few seconds (no minute-
   long wait); the log shows `connect.unreachable` lines while it was off.
4. **Open a session.** Open another session: the Mac shows it at once; Capture One follows a moment later. Shoot right away:
   the photo lands in the new session.
5. **Storage.** The warning about the five items shows once, says why for each, and the log no longer repeats it every
   15 minutes.
6. **Compare.** In Settings → Shooting templates, a card with a comparison shows the two crop previews side by side,
   touching, under the two pictures, the same width.
7. **Freezes.** When the live picture freezes, note the clock time and bring back that day's log file:
   `~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log`.

## Review log
- **2026-12-01 implement r1 (Claude Opus 5.5, `PSM_IMPLEMENTER=claude`; U1–U4 on 2026-11-30, the run stopped at the usage
  limit during U5, resumed for U5 and the close).** Built U1 sync on the Mac (revision seeded at the App's clock × 1000,
  `{…, rev, session}` answers, `wire::CacheRule` with ETag/304, `last_seen_at` once a minute, one `metadata` per picture,
  `phone.request … ms=`); U2 `phone/sync.ts` `SessionSync` (class) behind every read and action, example URL versioned
  (Dock, Preview and TemplateLayer); U3 `reach`/`reach_outcome` + `set_reach` (3 s probe of port 22, or 15740 without SSH),
  `session_switch::{open, leave}`, retention blocks (`blocked_reason`, `blocked_seq`, plus `blocked_missing` so the health
  text survives a relaunch), filed deliveries taken at once; U4 gap fields at the four hops; U5 `PresetResult` and the
  `compare-results` row. Assumptions and deviations: the handoff
  (`handoffs/implementer/handoff_CR12_fewer_trips_and_fixes_implement_r1.md`). Deviations in short: `camera/direct/adapter.rs`
  (U1: the exposure reaches the ledger before the hub's `Exposed`, so C3(c)'s `capture` message counts the binding),
  `lv2_phone_ws.rs` (the `capture` message gains `rev`), `cr5_live_measurements.rs` (the `client_stats` line gains the three
  optional keys), `test_transport_manager.cpp` (P57's cached-endpoint case answers the reach probe), the third retention
  column. The closing gate found three earlier tests that timed what DF2/DF5 changed; their assertions were kept and
  re-anchored: `apps/desktop/src-tauri/src/lib.rs` `h4_c2c` (waits for Capture One to follow B before counting, DF2),
  `p49 c3c` and `p65 c1a` (a ledger-filed photo is taken at the watcher event, 1 s before the helper's tick, DF5);
  `bindings.ts` regenerated (doc comments). Gate: build, `cargo test --workspace` (3081 + fixes green), clippy, fmt,
  sidecar 2/2, typecheck, `npm test` 199/1447 — all green.
- **2026-12-01 review r1 (Opus 5.5, pipeline-reviewer): APPROVED_WITH_NOTES.**
  - **Perimeter.** `git show --stat` of `698d96df`, `3f641853`, `01c6ee90`, `7d9763c0`, `c999d6e6`, `0e653f6a` = the
    handoff's "Files changed" exactly (`74e44934` between U4 and U5 is the orchestrator's STATUS line only).
    `crates/testkit/src/test_app.rs` was not needed (`handles()` exists).
  - **Checks (Review mode, once each).** `cargo test -p psm-testkit --test suite -- cr12_sync:: cr12_fixes::
    cr12_freezes::` 32 passed; `tools/sidecar/build.sh --stub --test` 2/2 (`cr12_c11a/b/c`, `cr12_c15a` ok);
    `npx vitest run src/phone src/features/settings` 69 files / 544 passed; `npm run typecheck` clean. The
    implementer's full-gate stamp (workspace, clippy, fmt, `npm test`) stands; nothing contradicts it.
  - **Verified correct by reading.** SY1: `Feed::new(max(1, now_ms) × 1000)` from the App's clock; `rev` read
    `SeqCst` before every view (`routes.rs` `with_session` for all seven action routes, `session` for `GET`); a
    failed view leaves `session` out with 200; refusals keep `{error}` and `no-store`. The `capture` message's `rev`
    counts the binding because `adapter.rs` now records the exposure before `apply_live` (every exposure still reaches
    the hub). SY4: the five `CacheRule`s match §5's table row for row; `Versioned` only when `v` equals the served
    file's current token; ETag `"<len>-<ms>"`, 304 on a match. SY5: the conditional `UPDATE` (strict `<`, so T+60 s
    does not write, T+61 s does). SY6: one `metadata` per shown photo in `phone_view::image` (PH6c's `is_file` folded
    into it); `ms=` on both `phone.request` emitters. SY3: `SessionSync` implements rules 1–5; `covered` (an older
    Mac's view without `rev`) stops a read loop and is the only addition. DF1: `reach` is a non-blocking connect
    bounded by `poll`; errno table as DF1; only `direct-ip:` endpoints probed, no SDK call when unreachable. DF2:
    `session_switch` keeps A10's ticket, claims first, and moves only the Capture One part to a thread when claimed;
    in that branch `activate`/`deactivate` already turn Capture One failures into `editor_not_following` and return
    `Ok`, so nothing the person saw before is lost; tethered and remote paths stay inline. DF3: `NotFound` from
    `media_readback` only → `ProductGone`; the three missing reasons counted per slot; block stored with the
    session's `published_seq`, skipped while equal, lifted (and `verify_after` cleared) when it changes; other read
    errors keep `VERIFY_RETRY`. DF5: `filed_delivery_size == len` → accepted at once, pending entry removed. DF4:
    gaps at every hop count in the window of the frame that ends them (consistent in C++, hub, viewer and phone; the
    guide says so). CP5a: one `compare-results` row, own then compared, `result={false}` inside both columns; the
    own result follows a drag through `onShown`.
  - **Tests.** Every row's test observes its outcome at the row's boundary and would fail on a wrong one (C3(c)
    fails if the hub reports `Exposed` before the binding; C5(a) if each picture writes; C8(b) counts exactly two
    reads; C12(a)/(d) time against a 1 500 ms Capture One delay; C14(a) ticks at the same monotonic time). Earlier
    tests changed: those the plan lists, plus six declared ones (`lv2_phone_ws`, `cr5_live_measurements`,
    `test_transport_manager`, `h4_c2c`, `p49 c3c`, `p65 c1a`), each re-anchored with its asserted outcome unchanged.
  - **Assumptions.** None contradicts the book. `example_version` hashes the template id and file name, not the
    file's time; safe because every example is written once under a new uuid name (`copy_example`, both writers).
  - **H1–H8.** Hold: DF3 only reads the shop, less often; no RAW touched (DF5 only accepts earlier); Capture One only
    through the existing provider; DF2 moves logic out of the Tauri command into `psm_integrations` (H8 improved);
    C11 never leaves loopback.
  - **Notes** (none blocks): `backlog_corrections/CR12_fewer_trips_and_fixes.md`.
