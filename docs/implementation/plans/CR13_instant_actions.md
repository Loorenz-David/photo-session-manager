---
phase: CR13_instant_actions
title: Instant actions on the phone — every action (choose a shot, Next, retake from the drawer or by swipe, move, delete, Main/Condition, reframe Done/Reset) shows its result at once, worked out by the Mac's own rules, and stays shown over whatever the Mac sends until the Mac's state includes it; actions go to the Mac in order, one at a time, each with its own id so a resend after a Wi-Fi hiccup is done once; a refusal undoes only that action and what was stacked on it, with a short reason; one committed case file keeps the phone's rules equal to the Mac's
difficulty: high
projection: no
depends_on: [CR12_fewer_trips_and_fixes]
blocked_on: none
---
# CR13 — Instant actions (book 10J LV-D23 (1)(2), changelog D27)

**Tracker:** APPROVED (2026-12-01, opus) — review r1 APPROVED_WITH_NOTES: perimeter = the declared paths of U1 `8de3cfee`, U2 `75744e51`, U3 `000a1fa4`; reviewer run green (suite cr13_requests + cr13_prediction_cases 9/9, Vitest src/phone 384/384, typecheck); implementer's closing-gate stamp stands; all 37 rows have a boundary test that fails on a wrong outcome; one layer, view recomputed only on view/pending-*, case file suite-written; H1–H8 hold; no assumption contradicts 10J LV-D23; 5 backlog notes.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
Book **10J LV-D23 (1)** (every phone action shows its result at once, worked out with the Mac's rules, sent in order with
its own id, kept shown until the Mac has it) and **(2)** (a refusal undoes it quietly with a short reason; nothing else
jumps), on CR12's revision and answers:
(U1) **request ids on the Mac** (§5 **RQ1–RQ5**): a repeated id is answered with its first outcome and not done again;
`hello` names the server's start.
(U2) **the prediction rules and their parity** (§5 **PL2, PL3**): `predict.ts` with the Mac's rules; one committed case
file recorded from the Mac and checked by the phone.
(U3) **the pending layer and every action on it** (§5 **PL1, PL4–PL6**): one layer read by every reader of the session;
choose, Next, retake (drawer and swipe), move, Main/Condition, delete, reframe Done/Reset.
**Not here:** the capture's own prediction and the quick picture (CR14); instant actions on the Mac (LV-D23 is the phone's);
any change to what the Mac decides.

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 3 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR13·C<n>(<row>)`. Tests are named after their row (`cr13_c1a_<slug>`, Rust and TypeScript alike).
- **Open details:** read book 10J LV-D23 first, then `master_plan_corrections.md` §5 **RQ, PL**, SY (CR12), §4.14, §6
  (v8), §8 (v8); then pick the smallest option. Record each under **Assumptions**.
- §3's Perimeter rule applies.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR13_instant_actions.md`.
- **Implementer: Claude** (the orchestrator launches with `PSM_IMPLEMENTER=claude`). The plan sets no `implementer:` key.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Request ids on the Mac: once per id, the first outcome on a repeat, `boot`, the log (RQ1–RQ5) | 3 | 8 | yes (Rust integrations; testkit; guide) |
| U2 | The prediction rules and the case file both sides are checked against (PL2, PL3) | 3 | 10 | yes (TypeScript phone; testkit; guide) |
| U3 | The pending layer and every action on it (PL1, PL4–PL6) | 8 | 19 | yes (TypeScript phone; guide) |
| **Total** | | **14** | **37** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §3 (v8 delta), **§4.14, §5 RQ, PL, SY**, the v8 notes, §6 (v8), §8 (v8).
- Book `10J` **LV-D23** whole, MC-LV3; `master_plan_live.md` §5 CS1, CS4, CS4a, CS5, CS7, PH4, PH4a, PH4b, PH9 (all of
  it: the gestures stay, PH9.5/9.5a are replaced), PH12.
- `plans/CR12_fewer_trips_and_fixes.md` (U1, U2) and its Review log.
- Guide: `02_architecture.md` §The phone server; `03_rules_and_principles.md`; `04_change_impact.md`.

## What planning found (verified in code)
- **What waits today** (`PhoneApp.tsx`): `choose` (:278–290) awaits `POST /current` and then reads; `retakeShot` (:310–322)
  awaits `POST /retake`, then closes the Preview; `saveFraming` (:350–377) keeps the editor open until the answer. Drops and
  swipes are already shown at once by PH9.5a's chain (:94–106, :394–434), but only in the `Dock`s: `currentShot`, `nextStep`,
  `itemRows`, `previewSubject`, `Stage`/`TemplateLayer` read the Mac's `view`, and `applyDrop` changes neither `current`
  nor `counts` (`arrange.ts:98–135`).
- **Every reader reads `state.view` or `view`** (`Stage.tsx:115–120` reads `state.view`; `PhoneApp.tsx` passes `view` or
  `arranged`): so making the reducer's `view` the shown view (PL1) reaches all of them at once.
- **The Mac's rules the phone must follow** (cited in PL2): `CurrentShots::set` refuses `NotInTemplate` and `ShotFilled`
  (`current_shot.rs:303–334`) where `taken` includes the containers held by shutters on the way (:162–180);
  `resolve` moves a held current that became taken (:243–256) by `next_untaken` (wrapping,
  `mechanisms/current_shot.rs:7–16`); Retake empties the shot and makes it current (`template_placement.rs:650–711`);
  `move_photo`'s swap/insert/end arms (:1100–1135) are what `applyDrop` already mirrors; `classify_to` makes an emptied
  container current (:975–987).
- **A mismatch found:** the phone's `nextStep` (`state.ts:262–267`) picks the next shot without a photo, ignoring
  `incoming`; the Mac refuses such a shot (`ShotFilled`). PL2's `taken` fixes it (§8 v8).
- **Errors the phone can get from the action routes** (`wire.rs:8–28`): `session_changed`, `shot_filled`, `not_in_template`,
  `no_template`, `invalid_value`, `not_found`, `composition_changed`, `composition_invalid`, `frame_unknown`,
  `camera_not_connected`, else `internal` (500). §6 v8 gives each its notice.
- **Request bodies stay as they are**: the id travels in the `X-PSM-Request` header (RQ1), so the existing tests that assert
  POST bodies (`FakeMac.posts`) are unchanged.
- **Fixtures by type:** the suite's U1 fixture of `lv8_phone_sort.rs` (`build_u1`: containers A, B, C in shooting order B,
  A, C; `p` in A, `q` in C, Condition `k[0..3]`, extras `e[0..3]`), its `untemplated()`; `lv9_phone_incoming.rs`'s
  `expose(a, n)` (a reported shutter on its way); `lv10_phone_composition.rs`'s fixture (a photo with Capture One's
  full-frame preview). The phone's `FakeMac` (`helpers.ts:18–72`) records method, path, authorization and body; U3 extends it
  to record the `X-PSM-Request` header and to reject a request (a network failure).

## Shared for all units
- **Suite (U1):** `crates/testkit/tests/suite/cr13_requests.rs` copies `lv8_phone_sort.rs`'s `Resp`, `send` (+ a header
  argument), `Fx`, `u1()`.
- **Suite (U2):** `cr13_prediction_cases.rs` copies `build_u1`, `build_untemplated`, `lv9_phone_incoming.rs`'s `expose`,
  `lv10_phone_composition.rs`'s fixture; each case builds its own `TestApp` (`TestApp::with_camera()`).
- **Vitest (U2):** `__tests__/fixtures/prediction_cases.json` (read with `import … from` or `readFileSync`).
- **Vitest (U3):** `helpers.ts` (`phoneEnv`, `FakeMac` + `request` header and `reject(key)`, `FakeSocket`, `chairSession`,
  `sortSession`, `composedSession`, `press`/`slide`/`lift`); fake timers for the 8 s rows.
- **Core mechanisms (unit tests allowed):** `phone/predict.ts` (`predict`, `taken`, `nextUntaken`, `settleCurrent`,
  `shownOf`): CR13·C5, C6.

## Unit 1 — Request ids on the Mac (10J LV-D23 (1); RQ1–RQ5)

**Unit id:** `CR13·U1` · **Rows:** CR13·C1–C3 · **Changes app files:** yes

### Goal
An action POST with an `X-PSM-Request` id is done once per pairing while the id is remembered; a repeat gets the first
outcome with the session as it is now; a pairing's actions are handled one at a time in order; `hello` says which start of
the server answered; the log names the id and the repeat.

### Read first
- `crates/integrations/src/phone/{routes.rs (api, the action routes), wire.rs, server.rs, auth.rs}`.
- `master_plan_corrections.md` §5 **RQ**.
- Tests `crates/testkit/tests/suite/{lv8_phone_sort.rs, lv2_phone_http.rs}`.

### Files
- **New:** `crates/integrations/src/phone/requests.rs` (`RecentRequests`) and its `mod` line;
  `crates/testkit/tests/suite/cr13_requests.rs` (C1–C3) and its `mod` line.
- **Edited:** `routes.rs` (the header, the per-pairing turn, the stored outcomes, `hello.boot`, the log), `wire.rs`
  (`REQUEST_HEADER`, `request_id`, `Hello.boot`), `server.rs` (`boot` drawn at creation; `RecentRequests` held).
- **Earlier tests expected to change in behaviour:** none (no header → as today; `hello` gains a field).

Guide: `02_architecture.md` §The phone server (request ids, one at a time per pairing, `boot`); `05_working.md`
(`phone.request … request= repeat=`).

### Core mechanisms
None.

### Ordered tasks
1. **RQ1** parse the header (`request_id`); a bad value → `invalid_value`.
2. **RQ2–RQ3** `RecentRequests`: per pairing a lock and the last 64 outcomes for 10 minutes; the action routes run inside
   the turn; a remembered id returns its outcome with `rev` and `session` read now (SY2).
3. **RQ4** `boot`; **RQ5** the log fields.
4. Tests; guide.

### Criteria (3 criteria, 8 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR13·C1(a) | `/retake` (suite `cr13_requests.rs`, fixture U1) | `POST /retake {A}` with `X-PSM-Request: r1`; the same request again | both 200 with `ok` true; after both, `p` is Deleted once and the session's history has exactly one "Retake shot <A's final_no>" step; the second answer's `session` shows A empty | RQ3 ("a resend after a Wi-Fi hiccup happens once") |
| CR13·C1(b) | a repeated refusal | `POST /current {A}` with `r2` (A filled → 409 `shot_filled`); then `POST /retake {A}` without an id (A empty); then `POST /current {A}` with `r2` again | the third answer is 409 `shot_filled` (the first outcome) and the current shot is not A | RQ2 (the outcome is remembered, not recomputed) |
| CR13·C1(c) | another pairing | a second pairing sends `POST /current {B}` with `r1` | done (200, `session.current` = B) | RQ3 (ids per pairing) |
| CR13·C1(d) | forgotten | `r1` as (a); the App's clock + 600 001 ms; `POST /retake {A}` with `r1` | 409 `not_in_template` (acted on again: A is empty) | RQ2 (10 minutes) |
| CR13·C1(e) | the 64 kept | `r1` as (a); 64 more `POST /current {Free}` with ids `n1…n64`; `POST /retake {A}` with `r1` | 409 `not_in_template` | RQ2 (64) |
| CR13·C1(f) | a bad id | `POST /current {B}` with `X-PSM-Request: bad id!` | 400 `invalid_value`; the current shot unchanged | RQ1 |
| CR13·C2(a) | `GET /hello` | two requests to one server; one to a second `TestPhone` | `boot` is 16 lowercase hex characters, the same twice; the other server's differs | RQ4 |
| CR13·C3(a) | the log (`in_own_process`) | `POST /current {B}` with `r3` twice; one without a header | `phone.request route=/api/phone/v1/current … request=r3 repeat=false`, then `… request=r3 repeat=true`, then `… request=- repeat=false` | RQ5 |

### Delegated choices
- Whether the per-pairing turn is a `tokio::sync::Mutex` held across the blocking call or a `std::sync::Mutex` taken inside
  it (the order must be the order requests reached the handler).

### Notes
- A repeat's `session` is read now (RQ3), so a repeat never brings back an older view (SY3 still applies on the phone).

### Unit test commands
- `cargo test -p psm-testkit --test suite -- cr13_requests:: lv8_phone_sort:: lv2_phone_http::`
- `cargo clippy -p psm-integrations -p psm-testkit --all-targets -- -D warnings`

## Unit 2 — The prediction rules and their parity (10J LV-D23 (1); PL2, PL3)

**Unit id:** `CR13·U2` · **Rows:** CR13·C4–C6 · **Changes app files:** yes

### Goal
`predict.ts` works out every phone action with the Mac's rules (PL2's table, `taken` with shots on the way, the current
shot's move-on, the counts); one committed case file is recorded from the Mac by the suite and checked against
`predict` by Vitest; Next skips shots whose photo is on its way.

### Read first
- `apps/desktop/src/phone/{arrange.ts, state.ts (currentShot, nextStep), api.ts}`; `components/ReframeEditor.tsx` /
  `reframe.ts` (`resetValues`).
- `crates/core/src/services/current_shot.rs`, `crates/core/src/mechanisms/current_shot.rs`,
  `crates/core/src/services/template_placement.rs` (`retake`, `move_photo`, `classify_to`).
- `master_plan_corrections.md` §5 **PL2, PL3**.
- Tests `crates/testkit/tests/suite/{lv8_phone_sort.rs, lv9_phone_incoming.rs, lv10_phone_composition.rs}`.

### Files
- **New:** `apps/desktop/src/phone/predict.ts`; `apps/desktop/src/phone/__tests__/fixtures/prediction_cases.json` (written
  by the suite); `apps/desktop/src/phone/__tests__/cr13_predict.test.ts` (C5, C6);
  `crates/testkit/tests/suite/cr13_prediction_cases.rs` (C4) and its `mod` line.
- **Edited:** `state.ts` (`nextStep` uses `taken`).
- **Earlier tests expected to change in behaviour:** none (no earlier test has a shot on its way after the current one when
  Next is pressed; if one does, its clause is PL2's `taken`).

Guide: `03_rules_and_principles.md` (new rule: the phone's prediction follows the Mac's rules, checked by the case file;
the Mac decides, the phone predicts); `04_change_impact.md` (CS1/CS4/CS7, Retake, `move_photo`, `classify_to`, delete,
composition saves ↔ `predict.ts` and `prediction_cases.json`: rewrite the file with `PSM_WRITE_CASES=1`, then make the phone
pass).

### Core mechanisms
`predict`, `taken`, `nextUntaken`, `settleCurrent`: CR13·C5, C6.

### Ordered tasks
1. **PL2** `predict.ts` (the table; `applyDrop` reused for moves; `settleCurrent`; counts); `nextStep` with `taken`.
2. **PL3** the suite records the cases below in this order, each `before` and `after` as answered except that every
   non-null `preview` and `example_version` is written as `"<token>"` (they hold file times, so they differ per run); it
   compares the list with the committed file and writes it instead under `PSM_WRITE_CASES=1`; the file is committed.
3. Vitest over the file.
4. Tests; guide.

**The cases** (fixture U1 unless named; `session_id` the fixture's session unless named; order matters):
1 `choose_empty_shot` (current Free; choose B) · 2 `choose_filled_shot` (choose A) · 3 `choose_shot_on_its_way`
(current B, `expose` → B on its way; set current Free; choose B) · 4 `choose_free` (current B; choose Free) ·
5 `choose_untemplated` (`build_untemplated`; choose its session's any id 1) · 6 `choose_not_in_template` (choose 999999) ·
7 `retake_filled_shot` (retake A) · 8 `retake_empty_shot` (retake B) · 9 `swap_two_filled_shots` (`p` onto C) ·
10 `shot_photo_onto_empty_current_shot` (current B; `p` onto B) · 11 `extra_onto_filled_shot` (`e[0]` onto A) ·
12 `condition_onto_empty_current_shot` (current B; `k[0]` onto B) · 13 `extra_insert` (`e[2]` to 1) · 14 `condition_insert`
(`k[2]` to 1) · 15 `insert_out_of_range` (`e[0]` to 9) · 16 `shot_photo_to_condition` (classify `p` condition) ·
17 `condition_to_main` (classify `k[0]` main) · 18 `extra_to_main_nothing` (classify `e[0]` main) · 19 `extra_to_condition`
(classify `e[0]` condition) · 20 `delete_extra` (`e[1]`) · 21 `delete_condition` (`k[1]`) · 22 `compose` (lv10 fixture; a
valid 1:1 framing at its revision) · 23 `compose_reset` (lv10 fixture; reset at its revision) · 24 `compose_without_frame`
(U1's `p`, no full-frame preview; any framing at revision 0) · 25 `other_session` (choose B with another session's id).

### Criteria (3 criteria, 10 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR13·C4(a) | the case file (suite `cr13_prediction_cases.rs`, `TestPhone` routes) | the 25 cases built and run through the routes | the recorded list equals `prediction_cases.json` (names in the order above; each `before` from `GET /session`, each `after` the answer's `session` or `{refused: <code>}`) | PL3 ("say … how a test keeps them the same") |
| CR13·C5(a) | `predict` (Vitest `cr13_predict.test.ts`, every case of the file) | cases 1–6 (choose) | for each, `predict(before, action)` equals `after` on the owned fields (each shot's photo id and `incoming`, `current`, extras' and Condition's ids in order, `counts`), or the same refusal code | PL2 (CS7 `set`, CS1 `resolve`) |
| CR13·C5(b) | | cases 7–8 (retake) | equal as (a) | PL2 (Retake) |
| CR13·C5(c) | | cases 9–15 (moves) | equal as (a) | PL2 (`move_photo`) |
| CR13·C5(d) | | cases 16–19 (classify) | equal as (a) | PL2 (`classify_to`, `set_after_take_out`) |
| CR13·C5(e) | | cases 20–21 (delete) | equal as (a) | PL2 (`ReviewService::delete`) |
| CR13·C5(f) | | cases 22–24 (reframe) | equal as (a), and the image's composition values equal `after`'s | PL2 (`set_at_revision`, `reset_at_revision`) |
| CR13·C5(g) | | case 25 | refused `session_changed` | PL2 |
| CR13·C6(a) | `nextStep` (Vitest) | shots in order S1 (current, empty), S2 (`incoming`), S3 (empty), S4 (photo) | `{enabled: true, label: "Next shot", container_id: S3}` | PL2 (`taken`), §8 v8 (Next skips a shot on its way) |
| CR13·C6(b) | | S1 current; S2 `incoming`; S3 and S4 with photos | `{enabled: true, label: "Free shot", container_id: null}` | PL2, LV3's Next (Free after the last) |

### Delegated choices
- The `PhoneAction` shape in the file (it mirrors the route and its body: `{kind, session_id, …}`) and how the suite turns it
  into a request.
- How the file is read by Vitest (JSON import or `readFileSync`).

### Notes
- The phone never offers Reframe without a `composition` (PH10), so case 24 is the Mac's and the phone's agreement on a
  refusal, not a path the person can take.
- The suite is the only writer of the file; a hand edit fails C4.

### Unit test commands
- `cargo test -p psm-testkit --test suite -- cr13_prediction_cases::` (once with `PSM_WRITE_CASES=1` to create the file,
  then without)
- `cd apps/desktop && npx vitest run src/phone` · `npm run typecheck`

## Unit 3 — The pending layer and every action on it (10J LV-D23 (1)(2); PL1, PL4–PL6)

**Unit id:** `CR13·U3` · **Rows:** CR13·C7–C14 · **Changes app files:** yes

### Goal
The reducer holds the Mac's last view and the pending actions; every reader shows the view with them applied. Choose,
Next, retake (drawer and swipe), drops, Main/Condition, delete and reframe Done/Reset are pending actions: shown at once,
sent in order one at a time with their ids, kept until the Mac's view includes them, undone with their dependants and a
short notice when refused, resent once after a network failure, dropped after 8 s without an answer.

### Read first
- `apps/desktop/src/phone/{PhoneApp.tsx, state.ts, api.ts, sync.ts, predict.ts, gestures.ts}`,
  `components/{Stage.tsx, TemplateLayer.tsx, ControlBar.tsx, Dock.tsx, Preview.tsx, PhotoDrawer.tsx, ItemDrawer.tsx,
  ReframeEditor.tsx}`.
- `master_plan_corrections.md` §5 **PL1, PL4–PL6**, §6 (v8 notices).
- Tests `phone/__tests__/{lv9_one_step.test.tsx, lv8_swipe.test.tsx, lv8_drag.test.tsx, lv10_save_and_guides.test.tsx,
  lv3_drawers.test.tsx}`.

### Files
- **New:** `apps/desktop/src/phone/__tests__/cr13_instant.test.tsx` (C7–C14).
- **Edited:** `state.ts` (`mac`, `pending`, the derived `view`, the `pending-*` actions, `TEXT`'s notices); `PhoneApp.tsx`
  (the send queue; PH9.5a's chain removed; `choose`, `retakeShot`, `swipe`, `drop`, `saveFraming` as pending actions; the
  notices; reconnect resend; `boot`); `api.ts` (the header on every action wrapper, `Hello.boot`); `__tests__/helpers.ts`
  (`FakeMac` records the `X-PSM-Request` header as `request`, and `reject(key)` makes a request fail as a network error).
- **Earlier tests expected to change in behaviour** (each for the clause named):
  - `lv10_save_and_guides.test.tsx` `lv10_c14d_one_request_per_done`: the editor is closed after the first Done (PL6:
    Done is an instant action); still exactly one request.
  - `lv10_save_and_guides.test.tsx` `lv10_c15b_a_refused_framing_stays_in_the_editor`: the editor is closed at Done; on the
    refusal the Preview shows the framing it had before and the toast stays "That framing could not be saved." (PL5 (b)).
  - `lv8_drag_reliability.test.tsx` `lv8_c15c_a_drop_the_mac_refuses_otherwise_goes_back`: its toast becomes "That move is
    not possible" (`invalid_value`, §6 v8).
  - Tests that count `GET /session` after an action are unchanged (`FakeMac` answers without `session`: one read, SY3 (4));
    an answer without `rev` ends its action at the next view applied (PL5 (a)), so `lv8_c15f` and `lv9_c9b` keep their
    outcomes.

Guide: `02_architecture.md` §The phone server (the pending layer, the send queue, the ends); `04_change_impact.md` (a new
phone action ↔ `predict.ts`, the case file and PL5's ends; a new error code ↔ §6's notices).

### Core mechanisms
`shownOf` (PL1) is exercised through the readers (C7); no separate unit row.

### Ordered tasks
1. **PL1** the reducer: `mac`, `pending`, `view = shownOf(mac, pending)` recomputed on `view` and `pending-*` only; every
   `view` reader reads it (they already read `state.view` / `view`: check each listed in PL1).
2. **PL4** the send queue (ids, one at a time, re-predict before sending).
3. **PL5** the ends (answered and included; refused with the notice and its dependants; network → resend; 8 s; `boot`).
4. Every action through it: `choose` (tap, Next), `retakeShot`, `swipe`, `drop`, `saveFraming` (the editor closes at Done).
5. Tests; guide.

### Criteria (8 criteria, 19 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR13·C7(a) | the readers (Vitest `cr13_instant.test.tsx`, `chairSession`; the Mac's answer held) | current A; tap empty shot B (the last empty shot in shooting order) | before the answer: the dock's current tile is B; the control bar's Next label is "Free shot" (`nextStep` with B current); the Item drawer's "Current shot" row names B | PL1 ("read by every consumer"), LV-D23 (1) |
| CR13·C7(b) | | the same | before the answer: the template layer shows B's example (`<img>` of B's example URL) and the viewport's ratio is B's | PL1 (Stage / TemplateLayer) |
| CR13·C7(c) | | the Preview of a shot's photo open; swipe up (to Condition); held | before the answer: the strip shows it among the Condition images, its shot empty and current; the Item drawer's "Images" row says one main less and one condition more | PL1 (previewSubject, itemRows, counts) |
| CR13·C8(a) | choose | tap empty B | B current at once; one `POST /current` with body `{session_id, container_id: B}` and an `X-PSM-Request` header; after the answer `{ok, rev, session}` no `GET /session` | PL4, SY3 (4) |
| CR13·C8(b) | Next | current A, Next aims at C; press Next | C current at once; one `POST /current {C}` | PL1, PL2 |
| CR13·C9(a) | retake from the drawer | the photo drawer of shot A's photo; Retake (held) | before the answer: the Preview closed, shot A empty and current, the toast "Shot 01 reopened" | PL1, LV-D23 (1) |
| CR13·C9(b) | retake by swipe | the Preview of shot A's photo; swipe left (held) | before the answer: the Preview shows the next photo; shot A empty and current in the strip | PL1 |
| CR13·C10(a) | a drop that moves the current shot | `sortSession`, current B empty; drop the extra onto B (held) | before the answer: B shows that photo; the current tile is the next shot not taken after B; the Images row's main count unchanged | PL2 (`settleCurrent`), PL1 |
| CR13·C10(b) | delete | swipe left on an extra (held) | before the answer: the extra is gone; the Images row's main count is one less | PL2 (delete), PL1 |
| CR13·C11(a) | reframe Done | `composedSession`; the editor; a pan; Done (held) | at Done the editor is closed and the Preview draws the new values (its composed picture's style for those values); one `POST …/composition` | PL2 (compose), PL6, LV-D23 (1) ("reframe Done") |
| CR13·C11(b) | reframe Reset | Reset, then Done (held) | at Done the Preview draws `resetValues(frame, default_shape)`; one `POST …/composition/reset` | PL2 (reset) |
| CR13·C12(a) | a refusal undoes only its action | current A; tap empty B; then swipe a Condition photo to Main (both held, in that order); the first answer 409 `shot_filled` | the current tile is A again; the Condition photo stays at the extras' end; then the classify is sent and shown as before; the toast "That shot already has a photo" | PL5 (b), LV-D23 (2) ("nothing else jumps") |
| CR13·C12(b) | what was stacked on it | swipe shot A's photo up to Condition; then drag it among the Condition photos to place 1 (both made before the first answer); the first answer 409 `invalid_value` | the photo is back in shot A; no request was sent for the move; the toast "That move is not possible" | PL5 (b) ("and what was stacked on it") |
| CR13·C12(c) | the notices | a tap on an empty shot refused with each `code` of §6 v8's table in turn, and one with status 500 and no body | each shows its notice exactly as the table | §6 v8, PL5 (b) |
| CR13·C13(a) | an older view after the answer | tap B; the answer `rev` 10 (current B); then a read answered `rev` 9 (current A) | the current tile stays B | SY3 (1), PL1 |
| CR13·C13(b) | the Mac's view before it includes the action | tap B (held); a `session` message `rev` 9; its read answers `rev` 9 with current A; then the answer `rev` 10 with current B | B is current throughout; after the answer the pending list is empty (the next view with `rev` ≥ 10 shows the Mac's current alone) | PL5 (a) ("keeps showing it over whatever the Mac sends until the Mac has it") |
| CR13·C14(a) | a network failure | `FakeMac.reject` for `POST /current`; tap B; then the socket closes and opens | B stays current; after the open the same `POST /current` is sent again with the same `X-PSM-Request` value | PL5 (c), RQ3 |
| CR13·C14(b) | no answer in 8 s | tap B (held); fake timers + 8 000 ms | B is no longer current (the Mac's view shows); one `GET /session`; no toast | PL5 (d) |
| CR13·C14(c) | a relaunched Mac | `FakeMac.reject` for `POST /current`; tap B; the socket closes; `hello` answers another `boot`; the socket opens | no second `POST /current`; the current tile is the Mac's | PL5 (e), RQ4 |

### Delegated choices
- How the send queue lives in `PhoneApp.tsx` (a ref and an effect, or a small class in `predict.ts`'s module).
- The reducer action names beyond §4.14's.

### Notes
- The layer is recomputed only on a new view or a change to `pending` (PL1); no row counts calls (flow §4); the reviewer
  checks it by reading (Review mode).
- PH9.1–PH9.4 are unchanged: gestures still decide which action is made; only what happens after changed.

### Unit test commands
`cd apps/desktop && npx vitest run src/phone` · `npm run typecheck`

## Guide files (flow §7A)
- `01_product.md`: phone actions show at once; a refused one goes back with a reason.
- `02_architecture.md` §The phone server: request ids, `boot`, the pending layer, the send queue, the ends.
- `03_rules_and_principles.md`: the phone predicts with the Mac's rules; the Mac decides; the case file keeps them equal.
- `04_change_impact.md`: CS rules, Retake, moves, classify, delete, composition saves ↔ `predict.ts` and
  `prediction_cases.json`; a new phone action ↔ PL5; a new error code ↔ the notices.
- `05_working.md`: `phone.request … request= repeat=`; how to rewrite the case file.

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
- `cargo test -p psm-testkit --test suite -- cr13_requests:: cr13_prediction_cases::`
- `cd apps/desktop && npx vitest run src/phone` · `npm run typecheck`

Only B1–B4 block. Also check, by reading:
- **One layer.** PH9.5a's chain is gone; every reader reads the reducer's `view` (PL1's list); nothing else holds a second
  copy of the session.
- **Not per frame.** `view` is recomputed only on a new view or a change to `pending`.
- **The case file** was written by the suite (C4 is green without `PSM_WRITE_CASES`), and `predict.ts` cites the Mac rule of
  each branch.
- **Tests.** The changed earlier tests are exactly those listed (with their clause).

Notes go to `docs/implementation/backlog_corrections/CR13_instant_actions.md`.

## Manual try-out (the narrative is built from this; LV-D23 (1), (2))
The orchestrator builds the app from this branch for the work Mac (camera helper with `--sdk`). A real session, wireless.
1. **Change shots fast.** Tap empty shots one after the other and press Next several times quickly: each change shows at
   the tap, with no pause and no jump back.
2. **Sort.** Drag photos between shots, swipe up to Condition, swipe left to retake or delete, open the photo drawer and
   Retake: each result shows at once, and the current shot moves on where the Mac would move it.
3. **Reframe.** Open Reframe on a photo, change the crop, press Done: the new crop shows at once.
4. **A refusal.** On the Mac fill a shot, then quickly tap that same shot on the phone before it updates: the phone goes
   back to the shot that was current and says "That shot already has a photo"; nothing else moves.
5. **Wi-Fi hiccup.** Walk the phone out of Wi-Fi range for a few seconds right after an action, then back: the action is
   done once on the Mac (check the Mac: one move, one retake).
6. Note the clock time of anything that looks wrong, and bring back that day's log file:
   `~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log`.

## Review log

### 2026-12-01 — implement r1 (Claude Opus 5.5 as `pipeline-implementer`)
**Built.** U1: `phone/requests.rs` (`RecentRequests`: a fair `tokio::sync::Mutex` turn per phone and, per pairing,
the last 64 outcomes for 10 min on the App's clock), `routes.rs::action` (every action POST: the turn, `X-PSM-Request`
parsed by `wire::request_id`, a remembered id answers its stored result fields with `rev`/`session` read now or its
stored refusal; `phone.request … request= repeat=`), `Hello.boot` (8 `getrandom` bytes as hex, drawn at
`PhoneServer::start`). U2: `phone/predict.ts` (`predict`, `taken`, `nextUntaken`, `settleCurrent`, `shownOf`,
`PhoneAction`, `PendingAction`; every branch cites its Mac rule), `nextStep` uses `taken`, the case file recorded by
`cr13_prediction_cases.rs` (25 cases, `PSM_WRITE_CASES=1`; stable across runs). U3: the reducer's `mac`/`macRev`/`pending`
and derived `view`, `refusalNotice` (§6 v8), the send queue in `PhoneApp.tsx` (PL4, PL5 (a)–(e)), PH9.5a's chain removed,
`api.ts` action wrappers take the request id, `PhoneSocket.open`.

**Assumptions (smallest options).**
- RQ3's turn is keyed by the token the request carries (one token per pairing), so it is taken before the store is
  touched and in arrival order; the memory is keyed by the verified pairing id. Every action POST takes the turn, with or
  without an id. An outcome is stored for any answer after the pairing verified (refusals and 500s too); a bad header
  (400) is not stored and logs `request=-`.
- RQ5's `request= repeat=` is on every `phone.request` line (`request=- repeat=false` for non-action routes).
- C1(b): Retake makes A current, so the test moves to Free before the repeat; C1(f): the fixture's current is B, so the
  test moves to Free first; otherwise "unchanged" could not be told from "acted on".
- C4: the lv10 cases use `TestApp::with_fake_document()` as that fixture does; case 3 advances the clock 310 s before the
  shutter (inside the FIFO window a shutter is ordered among the fixture's files and owns one of their slots; within
  15 s it would be a late report, CR6 LR).
- PL2: classify of a photo not in the view → `not_found`, retake in an untemplated session → `no_template`, a move with a
  target the phone never sends predicts no change (all as the routes do); compose's revision +1 is predicted (not an
  owned field; the Mac's reset of an already-default framing keeps its revision).
- PL1: the capture `reconcile` reads `state.view` (an effect); its known photos only grow within a session so a refusal
  putting a photo back is not a new capture.
- PL4: an action the prediction refuses at the tap is not added (its notice shows at once) rather than added and dropped
  at its turn; PL4's re-prediction before sending stays. A refusal at send shows no extra read (PL4 names only the notice).
- PL5 (c): any rejected request (not `ApiError`, not `Unpaired`) is "no HTTP answer"; resent 1 s later only if the socket
  is open then, else at the next open after `hello` names the same `boot`. PL5 (e): the open's read is the one read.
- C7(a)–C14 use the chair fixture, where the plan's "B" (the last empty shot) is C; C9 uses the chair session with a
  photo in A (Shot 01); C10(a) uses A (empty, current) of `sortSession`; C7(b) gives C a 0.8 ratio so the viewport's
  change shows.
- C13(b): under SY3 (2) a `session` message during an action in flight starts no read, so the test starts the read
  (message rev 9) before the tap; the outcome (B shown throughout, nothing pending after the answer) is the row's.
- C12(b): while anything is pending nothing lifts (PL1), so the action stacked on the swipe cannot be a drag; the test
  stacks taps (Free, then the emptied shot) and the tap that the refusal makes impossible leaves unsent. **Plan note for
  the coordinator:** C12(b)'s input as written cannot be made through the UI.

**Deviations (Perimeter rule).**
- `crates/testkit/tests/suite/lv2_phone_http.rs` `lv2_c17b`: `hello` gained `boot` (exact-object assertion; value is C2's).
- `apps/desktop/src/phone/socket.ts`: `get open()` (PL5 (c) "while the socket is open"; no other change).
- `apps/desktop/src/phone/__tests__/cr12_sync.test.tsx`: a `SentRequest` literal gains `request: null` (type only).
- Earlier tests changed beyond the plan's list, each for the clause named: `lv8_swipe` `lv8_c6a` and
  `lv8_drag_reliability` `lv8_c15e` (PL1: the Preview reads the view shown, so its name numbers by it: "CONDITION 01",
  "IMAGE 04 · EXTRA"); `lv9_one_step` `lv9_c8e`, `lv9_c9c` (PL4: the second request goes after the first answer). The
  listed ones changed as listed (`lv10_c14d`, `lv10_c15b` — its unused `showsPanned`/`PANNED` removed — and `lv8_c15c`).
- `helpers.ts` `FakeMac` also gained `releaseOne(key)` (C12(a), C13(b) need one held request answered before another).

**Observations.** The full suite ran once (1834 behaviour tests, 308 s); no pre-existing failures. `predict` matched all
25 recorded cases on the first run, including the reset rect to the last float digit.

### 2026-12-01 — review r1 (Opus 5.5 as `pipeline-reviewer`): APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED; checkpoints `8de3cfee`, `75744e51`, `000a1fa4` in `git log`; each commit's paths equal the
handoff's declared list for its unit (deviations disclosed: `lv2_phone_http.rs`, `socket.ts`, `cr12_sync.test.tsx`,
four earlier phone tests).
**Checks (Review mode, once each).** `cargo test -p psm-testkit --test suite -- cr13_requests:: cr13_prediction_cases::`
9/9 (C4 green without `PSM_WRITE_CASES`); `npx vitest run src/phone` 35 files, 384/384; `npm run typecheck` clean. The
implementer's closing-gate stamp (suite 1834, clippy, fmt, sidecar, npm test 1493) stands: the tree since differs only in
docs.
**Verified correct.**
- RQ1–RQ5 (`routes.rs::action`, `requests.rs`): the turn is taken in the async handler before the blocking call (fair
  `tokio::sync::Mutex`, per token), the id is recalled and stored inside it, the guard drops after the response is built;
  a remembered id returns its stored fields with `rev`/`session` read now (`with_session`) or its stored refusal; a bad
  header → 400 `invalid_value` before `f` runs; memory per verified pairing, `now − stored_at < 600 000`, 64 kept;
  every action route (incl. `/capture`, both composition routes) goes through `action`; `boot` = 8 `getrandom` bytes in
  hex; log tail `request=<id>|- repeat=`.
- PL2 (`predict.ts`): each branch matches §5 PL2's table and cites its Mac rule; `taken` counts `incoming`;
  `nextUntaken` wraps; `settleCurrent` moves a taken or vanished current and recounts; re-applying an action the Mac's
  view already holds is a no-op or a skipped refusal for every kind (swap onto its own shot, classify into its own group,
  retake/delete refused), so a read that overtakes an answer makes nothing jump.
- PL1 (`state.ts`): `view = shownOf(mac, pending)` is computed only in `withPending` (the `view` and `pending-*` cases);
  PH9.5a's chain, `arranged` and `shownNow` are gone; every reader takes `state.view` (`PhoneApp`'s `view`, `Stage`,
  `itemRows`, `previewSubject`, both `Dock`s, `reconcile`); "nothing lifts" reads `pending.length > 0`.
- PL4–PL5 (`PhoneApp.tsx`): ids `<8 base-36>-<n>`; one in flight; re-prediction on the view without it before sending;
  (a) answered → leaves when `macRev ≥ answered_rev` (or at the next view without `rev`); (b) refused → `dropWithDependants`
  + notice + one read, `session_changed` drops the session's actions; (c) non-`ApiError` rejection → unsent, resent with
  the same id 1 s later while the socket is open or at the next open whose `hello.boot` matches; (d) 8 s from the first
  send → dropped with dependants, one read, no notice; (e) another `boot` → unanswered dropped.
- Tests: every C1–C14 row's test observes its outcome at its boundary and fails on a wrong one (C1(b)/(f) move to Free
  first so "not done" is distinguishable; C1(c) runs after a retake made A current, so a shared id would answer A;
  C12(b)'s toast tells dependant-dropping from the send-time re-prediction; C11(b) starts from a non-default framing).
- H1–H8 hold (no external write, no file touched, H4 strengthened by RQ, no pixel work, no other-app automation, core
  unchanged, rules remain the Mac's: the phone only predicts and the case file pins it to the Mac).
- Assumptions 1–11: none contradicts 10J LV-D23 or §5 RQ/PL; they go to the owner in the narrative.
**Findings.** None blocking.
**Notes** (`docs/implementation/backlog_corrections/CR13_instant_actions.md`): case 23 `compose_reset` starts from the
default framing; four earlier tests changed beyond the plan's list; C12(b) and C13(b) inputs not reachable as written;
a composition re-applied over a view that already holds it shows a revision one too high; capture takes the pairing's
turn.

