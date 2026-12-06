---
phase: CR21_instant_standard
title: One instant standard for the photographer's flow, and its first users on the Mac — Main / Condition / Delete show at the key or tap with the next photo opening at once, several in a row never wait for each other, a refusal puts that photo back with a reason, undo and redo work while actions are on their way, the delete toast shows at once; "Arranged — next" opens the Sessions page with the New session search at the tap; each change is announced once and each view reads it at most once; the background time of every action is logged
difficulty: high
projection: no
depends_on: [CR20_split_reframe_and_set_photos]
blocked_on: none
---
# CR21 — The instant standard (changelog D31; book 11 "Instant actions, one standard", 06 amendment 2026-12-06)

**Tracker:** APPROVED (2026-12-06, opus) — re-review r2 APPROVED_WITH_NOTES: F1 resolved (IA8 rule 3 restored exactly; the phone's reader is again the pre-CR21 `SessionSync`), perimeter exact (7 files of `8ce7c331`), vitest `src/lib/instant src/features src/phone` 215 / 1569 ✓, typecheck, fmt, clippy ✓; notes N1, N2 open for CR22.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
(U1) **the Mac's commands on the standard** (book 11 decisions 1, 2, 5; §5 **IA3, IA4, IA7, IA9**, IA8's signal): one
revision counter in core (the phone's, moved; its wire unchanged) that every announced change of a session takes; one
memory of request outcomes in core (the phone's, moved) that the Mac's instant commands use too; Main / Condition / Delete,
undo, redo and "Arranged" on the Mac take a request id and answer the session's revision; `session_get` and the template
view answer theirs; the phone and the Mac classify by one rule; arranging no longer looks for a next session; every
instant action logs `action.done`.
(U2) **the shared rules and the Mac's session lane** (decisions 1–3; §5 **IA1, IA2, IA5, IA6, IA11**): the phone's
arrangement rules and pending fold move to `apps/desktop/src/lib/instant/` (the phone imports them, unchanged); the Mac's
open session has a lane: A / C / ⌫ (keys, Stage buttons, swipe, menu, drag) show at once, the next photo opens at once,
actions go in order one at a time, a refusal puts that photo back with its reason, the delete toast shows at once, undo
and redo predict and queue; a parity file recorded from Rust keeps the Mac's prediction equal to the Mac's services.
(U3) **told once, read once; Arranged — next** (decisions 3, 4; §5 **IA8**): one revisioned change signal; the
workspace, its template view, the header, the sessions list, the side panel, the review queue and the other session
lists each read at most once per change; "Arranged — next" navigates at the tap and arranges in the background.
**Not here** (CR22): reorder, move, copy, template drop, framing, opening/switching and starting sessions, the template
editor, the AI review page on the standard, the phone moved onto the shared lane. **Never instant** (IA10, decision 6):
publish, export, research runs, the camera's capture, Capture One's own work, shop reads and writes.

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 3 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR21·C<n>(<row>)`. Tests are named after their row (`cr21_c1a_<slug>`, Rust and TypeScript).
- **Open details:** read book 11 "Instant actions, one standard", 06's amendment of 2026-12-06 and changelog D31 first,
  then `master_plan_corrections.md` §5 **IA** (all of it: the rules the rows rely on are written there before the rows),
  the v12 notes on **PL**, **RQ**, **SY**, **IR**, §4.21, §6 (v12), §8 (v12); then the smallest option. Record each under
  **Assumptions**.
- §3's Perimeter rule applies.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR21_instant_standard.md`.
- **Implementer: Claude** (the orchestrator launches with `PSM_IMPLEMENTER=claude`). The plan sets no `implementer:` key.
- **Never in the suite:** the camera, Capture One, the phone hardware, Shopify, OpenAI, the network.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Revisions and request outcomes in core; the Mac's instant commands; one classify rule; arranging without the scan; `action.done`; the Mac's parity file (IA3, IA4, IA7, IA9) | 7 | 19 | yes (Rust core, integrations, desktop commands; suite) |
| U2 | The shared rules and pending fold; the Mac's session lane for Main / Condition / Delete, undo, redo (IA1, IA2, IA5, IA6, IA11) | 6 | 12 | yes (TS shared module, workspace, history, phone imports; vitest) |
| U3 | Told once, read once; Arranged — next at the tap (IA8) | 3 | 10 | yes (Tauri bridge, events, every listening view; vitest) |
| **Total** | | **16** | **41** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §3 (v12 delta), **§4.21, §5 IA** and the v12 notes, §6 (v12), §8 (v12); for context §5
  **SY** (revision, reading rules), **RQ** (request ids), **PL** (the phone's pending layer), **SA**, **IR**.
- Book `11_architecture_and_packaging.md` "Instant actions, one standard"; `06_photo_review_and_ordering.md`
  Classification (with the 2026-12-06 amendment), undo/redo; `10J` LV-D23 (1)(2); changelog D27, D31.
- Guide: `02_architecture.md` §The phone server, §Events, §Workspace; `03_rules_and_principles.md`; `04_change_impact.md`
  §The phone, §Events; `05_working.md` §Where the logs are.

## What planning found (verified in code)
- **The phone's layer (the model to reuse).** Prediction `apps/desktop/src/phone/predict.ts` (`predict` `:331–336`,
  `apply` `:160–298`, `taken`, `nextUntaken`, `settleCurrent` `:55–92`, `shownOf` `:338–349`), the arrangement rule
  `phone/arrange.ts` (`applyDrop` `:102–141`), the pending fold `phone/state.ts` (`withPending` `:228`,
  `dropWithDependants` `:233–245`, settle by `answered_rev`), the reading rules `phone/sync.ts` (`SessionSync`, SY3), the
  send queue in `phone/PhoneApp.tsx` (one at a time, resend 1 s, 8 s bound, the capture lane), request ids on the wire
  (`X-PSM-Request`), the server's memory `crates/integrations/src/phone/requests.rs` (`RecentRequests`: turns, memory,
  capture locks), the revision `phone/ws.rs:103–175` (`Feed.rev`, seeded `max(1, now) × 1000`, bumped once per `session`
  message of the active session, `session_message` `:165–168`).
- **The Mac's actions today.** A / C / ⌫, the Stage buttons and swipe → `review()` (`features/workspace/WorkspacePage.tsx:
  260–271`; A on a Main photo and C on a Condition photo only open the next one; drag → `classify(…, advance=false)`
  `:137–143`; the menu `:376–377`) → `useWorkspaceState.run(command, next, optimistic)` (`useWorkspaceState.ts:151–171`):
  awaits the command, then sets the next photo, then a full `getSessionView` (`session_get` → `SessionsService::view`,
  `crates/core/src/services/sessions.rs:393–473`). Only the drag's classify and reorder are optimistic, with no undo on a
  refusal. The delete toast waits for the answer (`remove`, `:205–218`). Undo/redo: `features/history/useHistory.ts`
  (`act` `:27–40`, menu and ⌘Z) call `history_undo`/`history_redo` directly.
- **Re-reads per action today.** One classify emits `PhotoChanged`, `SessionChanged` (history `announce`) and
  `HistoryChanged`; `useTemplateView` re-reads on each of `photo_added`, `photo_changed`, `session_changed` **and**
  `history_changed` (`useTemplateView.ts:24–36`); `useWorkspaceState` on the workspace events and history (`:119–139`,
  `:190–198`); `onSessionsChanged` (`services/events.ts:6–9`: `session_changed`, `photo_added`, `publish_progress`,
  `research_changed`) makes **seven** views re-read for any session: `Header` (`shell/Header.tsx:68`), `SessionsPanel`
  (`workspace/SessionsPanel.tsx:69`), `SessionsPage` (`sessions/SessionsPage.tsx:88`), `reviewQueue`
  (`sessions/reviewQueue.ts:76`, `listSessions('all')`), `usePublish` (`publish/usePublish.ts:28`), `ResearchPill`
  (`sessions/ResearchPill.tsx:151`), `VisitBar` (`conversations/VisitBar.tsx:41`); `onWorkspaceEvents` three:
  `useWorkspaceState`, `useTemplateView`, `useRemoteItem` (`workspace/remote/useRemoteItem.ts:61`). Every listener
  re-reads in full, with no revision and no dedup (Tauri bridge `src-tauri/src/lib.rs:3111–3155`).
- **Two classify paths, and where they differ** (D31 decision 2). Phone: `template_placement::classify_to`
  (`crates/core/src/services/template_placement.rs:1065–1077`, through `move_photo` `:1082–`); Mac: `ReviewService::
  classify` (`services/review.rs:49–112`). For the same photo:
  1. **A shot's photo → Condition:** both put it at Condition's end and empty its shot; the phone's path also makes that
     shot the current shot when the session is active (`set_after_take_out`), the Mac's does not.
  2. **An unreviewed photo:** the phone's path refuses (`invalid_value`, "only a Main or Condition photo can be moved");
     the Mac's classifies it to the group's end.
  3. **A shot's photo → Main:** the phone's path moves it to the extras' end; the Mac's does nothing (already Main). The
     Mac never sends this (its A on a Main photo only opens the next; the toggle and the drag send Main only for a photo
     not in Main, `WorkspacePage.tsx:137–143, 263–268, 376`).
  4. **The undo label:** `label_classify` (Mac) vs "Move image" (phone).
  Condition → Main (extras' end) and delete (`ReviewService::delete` on both) already agree. IA7 makes one rule.
- **"Arranged — next"** (`shell/Header.tsx:234–243`) awaits `arrangeNext` → `session_arrange_next`
  (`src-tauri/src/commands/sessions.rs:582–597`) → `arranged::arrange_and_next` (`crates/integrations/src/arranged.rs:
  37–43`: `arrange`, `research.arranged`, then `SessionsService::next_unarranged` (`sessions.rs:94`, a look over every
  session) whose result the Header has not used since A19), and only then sets `#/` and opens the New session dialog.
  `next_session_id` is read only by `services/sessions.ts:81` (its type) and `shell/__tests__/r11_arranged_button.test.tsx`.
- **Events reach observers synchronously** (`EventHub::emit`, `crates/integrations/src/lib.rs:1619–1635`), so a
  revision read when a service returns counts the changes it announced (SY1's reading rule holds for the Mac too).
- **Fixtures by type.** Rust: `TestApp` (handles, `events`, `Log::capture()`), `TestPhone` (phone routes with
  `X-PSM-Request`), the template fixtures of `cr13_prediction_cases.rs` (it records `prediction_cases.json` with
  `PSM_WRITE_CASES=1`); the history through `app.history`. Vitest Mac: `features/workspace/__tests__/` mocks of
  `@/services/photos`, `@/services/templates`, `@/services/history` and `@/services/events` (as
  `p08_workspace*.test.tsx` and `r11_arranged_button.test.tsx` do); a never-resolving command = a mock returning
  `new Promise(() => {})`; a resolvable one = a deferred. Phone: `phone/__tests__/helpers.ts`.

## Shared for all units
- **Suites:** `crates/testkit/tests/suite/cr21_instant_commands.rs` (U1) and `cr21_mac_prediction_cases.rs` (U1, the
  recorder), each with its `mod` line; vitest `apps/desktop/src/features/workspace/__tests__/cr21_instant_review.test.tsx`
  (U2), `apps/desktop/src/lib/instant/__tests__/cr21_mac_prediction.test.ts` (U2), `apps/desktop/src/features/shell/
  __tests__/cr21_read_once.test.tsx` (U3).
- **Core mechanisms (unit tests allowed):** the shared rules (`lib/instant/arrangement.ts`) and the Mac's prediction
  (`features/workspace/instantWorkspace.ts`), proven by the parity file (C8); `RevisionedRead` (`lib/instant/
  revisioned.ts`, the moved `SessionSync`).
- **The Mac's parity file** `apps/desktop/src/features/workspace/__tests__/fixtures/mac_prediction_cases.json`: an array
  of `{name, before: {view, template}, action, after: {view, template} | {refused: code}}` (`view` = `session_get`'s
  answer, `template` = `template_session_view`'s; tokens holding file times written `"<token>"` as PL3). 12 cases, by
  type: **classify 6** — `classify_condition_from_shot`, `classify_condition_from_extra`, `classify_main_from_condition`,
  `classify_main_from_unreviewed`, `classify_condition_from_unreviewed`, `classify_condition_untemplated`; **delete 4** —
  `delete_from_shot`, `delete_from_extra`, `delete_from_condition`, `delete_untemplated`; **undo 1** —
  `undo_classify_condition_from_shot` (starts from case 1's after); **redo 1** — `redo_after_undo` (from the undo's
  after). Templated fixture: shots Front, Back, Side (Front and Back filled, Side empty), one extra, one Condition photo,
  one unreviewed photo; the session active.

## Unit 1 — The Mac's commands on the standard (IA3, IA4, IA7, IA9)

**Unit id:** `CR21·U1` · **Rows:** CR21·C1–C7 · **Changes app files:** yes

### Goal
`Revisions` and `RequestMemory` live in core; the phone server uses them with its wire unchanged; a new seam
`psm_integrations::instant` runs the Mac's instant commands (request id, the action, the revision, the log line) and the
Tauri commands call it; one classify rule for both apps; arranging answers without a next session; the Mac's parity file.

### Read first
- `crates/integrations/src/phone/{requests.rs, ws.rs (Feed, AppEventsBridge, session_message), routes.rs (classify_photo
  ~:942–970, the request-id handling ~:326–410)}`, `crates/integrations/src/{lib.rs (EventHub ~:1600–1640, App build),
  arranged.rs}`.
- `crates/core/src/services/{review.rs, template_placement.rs (classify_to, move_photo, set_after_take_out), history.rs,
  sessions.rs (view, next_unarranged)}`, `crates/core/src/events.rs`.
- `apps/desktop/src-tauri/src/commands/{photos.rs, history.rs, sessions.rs (session_get, session_arrange_next),
  templates.rs (template_session_view)}`, `apps/desktop/src-tauri/src/lib.rs` (`TauriEvents::emit`).
- Tests `cr13_requests.rs`, `cr13_prediction_cases.rs`, `cr12_*` (revision), `p02_review_order.rs`.

### Files
- **New:** `crates/core/src/services/revisions.rs`, `crates/core/src/services/requests.rs`, `crates/integrations/src/
  instant.rs`; `crates/testkit/tests/suite/cr21_instant_commands.rs`, `cr21_mac_prediction_cases.rs` (+ `mod`s); the
  recorded `apps/desktop/src/features/workspace/__tests__/fixtures/mac_prediction_cases.json`.
- **Edited:** `crates/core/src/services/mod.rs`; `review.rs` and `template_placement.rs` (IA7: one entry);
  `integrations/src/lib.rs` (the hub owns `Revisions`; handles expose it and the memory); `phone/ws.rs` (`Feed` reads the
  shared counter), `phone/requests.rs` (memory delegated; turns and capture locks stay), `phone/routes.rs` (classify
  through IA7's entry); `arranged.rs` (no `next_unarranged`); `src-tauri/src/commands/{photos.rs, history.rs,
  sessions.rs, templates.rs}` (request id, `rev`; thin over `instant`), `src-tauri/src/lib.rs` (`session_rev` emit),
  `bindings.ts` (generated), `apps/desktop/src/services/{photos.ts, history.ts, sessions.ts, templates.ts}` (the new
  optional `request_id` arguments and `rev` fields; callers unchanged until U2/U3).
- **Earlier tests expected to change in behaviour:** a phone-route test that asserted `invalid_value` for an unreviewed
  photo's classify (IA7 row 2), if any; `r11_arranged_button.test.tsx` (its answer loses `next_session_id`).
  **Construction:** command call sites and mocks gain `request_id`/`rev` where the generated types require them;
  `cr13_requests.rs` keeps its asserted outcomes (the memory moved, its rules did not).

Guide: `02_architecture.md` §Events (the revision counter in core, the `session_rev` signal), §The phone server (memory
and revision now in core, wire unchanged), §Workspace (the `instant` seam); `03_rules_and_principles.md` (the instant
rule, IA's principle line); `04_change_impact.md` (shared prediction ↔ the Mac's services ↔ the phone's parity; a new
instant command ↔ `instant::act` ↔ `action.done`); `05_working.md` (`action.done`).

### Ordered tasks
1. **IA4** `Revisions` in core (seed as SY1; one counter; `bump(session)`, `of(session)`); the hub bumps before it calls
   observers, for `SessionChanged`, `PhotoAdded`, `PhotoChanged` (their session) and `ActiveSessionChanged` (the new
   active session); `Feed` uses it (a `session` message carries `of(active)`). Run `cr12_*` and `cr13_*` phone stems:
   they stay green untouched.
2. **IA3** `RequestMemory` in core (RQ2's limits and outcomes, keyed by `RequestOrigin::{Phone(pairing), Mac}`); the
   phone's `RecentRequests` keeps its turns and capture locks and uses it.
3. **IA7** one classify entry used by the phone's route and `photos_classify` (the table in §5 IA7).
4. **`instant` seam** + the Tauri commands (§4.21): `photos_classify`, `photos_delete`, `history_undo`, `history_redo`,
   `session_arrange_next` take `request_id: Option<String>` and answer `rev`; `session_get` and `template_session_view`
   answer `rev` (read before building). **IA9** `action.done`. `arrange` without `next_unarranged`.
5. **IA8's backend half:** the Tauri bridge emits `session_rev {session_id, rev}` for every bump (thin; no testkit row).
6. The recorder `cr21_mac_prediction_cases.rs` and its file. Tests; guide.

### Criteria (7 criteria, 19 rows)
Fixture for C1–C7: `TestApp` with the templated session of "Shared for all units" (active), its history, the fake
research where named; the seam functions of §4.21 (`psm_integrations::instant::*`), which the Tauri commands call with
no logic of their own.

| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR21·C1(a) | `instant::classify` | the Condition photo → Main with `request_id` `m1-1`, then the same call again | the photo is classified once (one history step); the second answer equals the first's result with `repeat: true` and a `rev` ≥ the first's | IA3, book 11 decision 1 ("each action once") |
| CR21·C1(b) | `instant::delete` | delete an extra with `m1-2` twice | one denial, one history step; the second answers the first outcome | IA3 |
| CR21·C1(c) | `instant::classify` on a refusal | a photo whose denied files were deleted (P66), `m1-3`, twice | both answers the same refusal (`invalid_value`, "the denied photo's file was deleted"); nothing changed | IA3 (a remembered refusal) |
| CR21·C1(d) | the id's form | `request_id` `"bad id!"` | `invalid_value`; nothing changed | IA3 (RQ1's form) |
| CR21·C1(e) | two origins | the phone (`TestPhone`, `X-PSM-Request: x-1`) classifies photo A; the Mac (`instant::classify`, `x-1`) classifies photo B | both acted (two steps); neither answered the other's outcome | IA3 (`RequestOrigin`) |
| CR21·C2(a) | `instant::classify`'s answer, then `instant::session_view` | a classify | the answer's `rev` = `r`; the view read after it answers `rev ≥ r` and shows the photo in Condition | IA4 |
| CR21·C2(b) | revisions across sessions | a change in session A (answer `rA`), then in session B (`rB`), then make B active | `rB > rA`; the phone's next `session` message carries a `rev > rB` | IA4 (one counter; SY3 holds) |
| CR21·C2(c) | the phone and the Mac read one counter | after C2(a): `GET /session` (`TestPhone`) | its `rev` = `instant::session_view`'s `rev` | IA4 |
| CR21·C3(a) | IA7 row "a shot's photo → Condition", Mac seam | Back's photo → Condition | Condition's end; Back empty; the current shot = Back (session active); undo label = `label_classify`'s for that move | IA7, book 11 decision 2 |
| CR21·C3(b) | the same through the phone route | the same fixture, `POST /photos/<Back's>/classify {to: condition}` | the same arrangement and current shot as C3(a); the history step's label equal to C3(a)'s | IA7 |
| CR21·C3(c) | IA7 row "unreviewed", phone route | `POST /photos/<unreviewed>/classify {to: main}` | 200; the photo in Main at its end (no longer `invalid_value`) | IA7 |
| CR21·C3(d) | the mirror tag | C3(a) and C3(b) each on a fresh fixture | exactly one mirror-tag job (blue) queued per classify | IA7, 06 (mirror) |
| CR21·C4(a) | the Mac's parity file | `cr21_mac_prediction_cases.rs` runs the 12 cases through the seam functions and compares with the committed file | equal, else the test fails; with `PSM_WRITE_CASES=1` it writes the file | IA6 (the cases), PL3 |
| CR21·C5(a) | `instant::arrange` | session not arranged; fake research present | the session's `arranged_at` set; answer `{research_queued: true, rev}` (no next session field) | IA10's note, book 11 decision 3 ("Arranged — next") |
| CR21·C5(b) | the same | no research configured | arranged; `{research_queued: false, rev}` | the same |
| CR21·C5(c) | the same | an unknown session id | `not_found`; nothing changed; `action.done … outcome=refused:not_found` | IA5 (b), IA9 |
| CR21·C6(a) | the revision at each announced change (the hub's observers) | a photo arriving in the active session (as `lv2_current_shot.rs` arrives one) | `revisions.of(session)` after the arrival > before it; the phone's `session` message carries that value | IA4, IA8 |
| CR21·C7(a) | the log | C1(a) | lines `action.done kind=photos_classify subject=session:<id> request=m1-1 ms=<integer> outcome=ok`, then the repeat's with ` repeat=true` | IA9, book 11 decision 5 |
| CR21·C7(b) | the log | C1(c)'s first call | `action.done kind=photos_classify subject=session:<id> request=m1-3 ms=<integer> outcome=refused:invalid_value` | IA9 |

### Delegated choices
- `RequestMemory`'s outcome type (a JSON value plus the phone's HTTP status), as long as the phone's answers are
  byte-for-byte as before (C1(e), `cr13_requests.rs` green).
- How the hub holds `Revisions` and how `Feed` reads it; whether `instant::act` is generic or each function writes the
  same steps, as long as every Mac instant command goes through one place that logs `action.done`.
- The unified classify's home (`ReviewService::classify` calling the placement rule, or the other way), as long as both
  the phone route and `photos_classify` reach the same function.

### Notes
- The phone's wire (routes, headers, answers, `session` messages, `rev` semantics: monotonic, ≥ every earlier) is
  unchanged; the counter now also moves on changes of sessions that are not active (no message is sent for them).
- `history_undo`'s answer keeps `HistoryOutcomeDto`'s fields (label, direction, `active_photo_id`) and gains `rev`.
- The memory is per process: a relaunch forgets the Mac's ids too; the Mac's page reloads with the app, so no id
  survives either side.

### Unit test commands
- `cargo test -p psm-testkit --test suite -- cr21_instant_commands:: cr21_mac_prediction_cases:: cr13_requests:: cr13_prediction_cases::`
- `cargo test -p psm-testkit --test suite -- cr12_` (the phone's revision stems, green untouched)
- `cd apps/desktop && npm run build && cargo test -p psm-desktop export_bindings`

## Unit 2 — The shared rules and the Mac's session lane (IA1, IA2, IA5, IA6, IA11)

**Unit id:** `CR21·U2` · **Rows:** CR21·C8–C13 · **Changes app files:** yes

### Goal
`apps/desktop/src/lib/instant/` holds the arrangement rules (moved from the phone), the pending fold and the lane; the
phone imports the moved rules (no behaviour change); the workspace's Main / Condition / Delete, undo and redo go through
the session lane with the Mac's prediction.

### Read first
- `apps/desktop/src/phone/{predict.ts, arrange.ts, state.ts (withPending, dropWithDependants), sync.ts, PhoneApp.tsx
  (send, the queue)}`.
- `apps/desktop/src/features/workspace/{useWorkspaceState.ts, WorkspacePage.tsx (review, drag, menu), useTemplateView.ts,
  order.ts (displayOrder, displaySequence)}`, `features/history/useHistory.ts`, `services/{photos.ts, history.ts}`.
- Tests `phone/__tests__/cr13_predict.test.ts`, `cr13_instant.test.tsx`; workspace `p08_*` tests.

### Files
- **New:** `apps/desktop/src/lib/instant/{arrangement.ts, pending.ts, lane.ts, revisioned.ts, index.ts}`,
  `apps/desktop/src/features/workspace/instantWorkspace.ts`; tests `features/workspace/__tests__/cr21_instant_review.
  test.tsx`, `lib/instant/__tests__/cr21_mac_prediction.test.ts`.
- **Edited:** `phone/predict.ts`, `phone/arrange.ts`, `phone/state.ts`, `phone/sync.ts` (import or re-export the moved
  functions; no rule changes), `features/workspace/useWorkspaceState.ts` (the lane; `classify`, `remove`, `undo`, `redo`),
  `features/workspace/WorkspacePage.tsx` (nothing awaits a review action), `features/history/useHistory.ts` (undo/redo go
  through the open workspace's lane when one is registered: `registerUndo`).
- **Earlier tests expected to change in behaviour:** workspace tests that awaited the command before asserting the next
  photo or the toast (the order of the outcome changes, not the outcome); list them as deviations. **No phone test file
  changes** (the move is proven by the phone suite and `prediction_cases.json` unchanged; Review mode checks it).

Guide: `02_architecture.md` §Workspace (the session lane, the shown view); `04_change_impact.md` (`lib/instant` ↔ the
phone and the Mac; `mac_prediction_cases.json` ↔ the Mac's services; `prediction_cases.json` ↔ the phone).

### Ordered tasks
1. **IA6** move the arrangement rules (`taken`, `nextUntaken`, `settleCurrent`, `applyDrop` and the classify / delete /
   move / retake / choose branches of `apply`) to `lib/instant/arrangement.ts`, typed over the arrangement subset both
   apps can build (§4.21 `Arrangement`); `phone/predict.ts` keeps `predict`, `taking`, `shownOf` and the capture and
   composition branches, calling the moved rules. `cr13_predict.test.ts` and every phone test run unchanged.
2. **IA2/IA5** the pending fold and the drop with dependants (`lib/instant/pending.ts`, moved from `state.ts`, generic
   over the view and action); **IA1** the lane (`lane.ts`: one at a time per subject, request id `<page>-<n>`, the ends).
   `revisioned.ts` = the phone's `SessionSync` moved (the phone's `sync.ts` re-exports it).
3. **IA6 Mac** `predictWorkspace({view, template}, action)` in `instantWorkspace.ts`: builds the arrangement from the
   session view (classification, position) and the template view (slots), applies the shared rule, writes back photos'
   classification and positions (P7: slotted Main photos by final number, then the extras; Condition 1…n) and the
   template view's slots; the vitest parity test over `mac_prediction_cases.json`.
4. The workspace on the lane; **IA11** undo/redo; the delete toast at the tap. Tests; guide.

### Criteria (6 criteria, 12 rows)
Fixture for C9–C13: `WorkspacePage` on the templated session of "Shared for all units" (Front, Back filled; the active
photo Back's), the services mocked; `photosClassify`, `photosDelete`, `historyUndo` mocks as stated per row (never
resolving, deferred, or rejecting); `getSessionView` and `getTemplateView` answer the stored views with `rev: 10`.

| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR21·C8(a) | `predictWorkspace` (core mechanism) | every case of `mac_prediction_cases.json` | for each, the predicted `{view, template}` equals `after` in the fields the prediction owns (each photo's `classification` and `position`, each template photo's slot, `next_shot`), or the refusal code | IA6, book 11 decision 2 |
| CR21·C9(a) | the shown workspace (never-resolving `photosClassify`) | key C on Back's photo | at once: the strip shows that photo last in Condition; Back's container is empty; the stage shows the next photo in display order (`nextAfterAction`); `photosClassify(id, 'condition', <page>-1)` called once | IA2, 06 amendment ("shows at the key or tap … the next unreviewed photo opens") |
| CR21·C9(b) | the same | key A on the Condition photo | at once in Main at the extras' end; the next photo shown | IA2, IA7 |
| CR21·C9(c) | the same (never-resolving `photosDelete`) | key ⌫ on Front's photo | at once: the photo leaves the strip, Front is empty, the next photo shown, the toast "Photo denied · Undo ⌘Z" shown | IA2, 06 amendment ("the delete toast shows at once") |
| CR21·C10(a) | the lane's order (deferred mocks) | C on Back's photo, C on the next shown photo, ⌫ on the next, within one tick | the shown view has all three applied at once; the mocks receive exactly one call at a time, in that order (the second only after the first resolves), ids `<page>-1`, `-2`, `-3` | IA1, 06 amendment ("never wait for each other") |
| CR21·C11(a) | a refusal | C10's first resolves; the second rejects `{code: 'invalid_value', message: 'the denied photo's file was deleted'}`; the third resolves | the second photo is back where it was (classification and position as stored); `toast.error` "the denied photo's file was deleted"; the third stays applied and was sent | IA5 (b), 06 amendment ("a refused one puts that photo back … with a short reason") |
| CR21·C11(b) | a dependant | C on photo P (deferred), then ⌫ on P (unsent behind it); the C rejects | P back where it was; the ⌫ is never sent (`photosDelete` not called) and leaves the shown view | IA5 (b) ("what was stacked on it") |
| CR21·C12(a) | settle by revision | C on Back's photo answers `rev: 12`; then a stored read answers `rev: 11`, then one with `rev: 12` showing the change | after the `rev: 11` read the photo is still shown in Condition; after `rev: 12` the pending list is empty and the photo stays in Condition (it never flickers back) | IA5 (a) |
| CR21·C13(a) | undo while pending (never-resolving `photosClassify`) | C on Back's photo, then ⌘Z | at once Back holds the photo again and it is the active photo; `historyUndo` not called while the C is unanswered; after the C resolves, `historyUndo(session, <page>-2)` called once | IA11, 06 (undo restores the position and makes the photo active) |
| CR21·C13(b) | several, then two undos (deferred mocks resolving in order) | five classifies on five photos, then ⌘Z twice | shown at once: the last two photos back where they were, the first three still moved; the mocks receive the five classifies, then two `historyUndo`, in that order | IA11 (the owner's try-out) |
| CR21·C13(c) | undo with nothing pending | a stored classify (answered and settled), then ⌘Z with a never-resolving `historyUndo` | the photo is back at once and active; `historyUndo` called once | IA11 |
| CR21·C13(d) | redo | C13(c) answered, then ⌘⇧Z with a never-resolving `historyRedo` | the photo moves again at once; `historyRedo` called once | IA11 |

### Delegated choices
- `Arrangement`'s exact TypeScript shape and how the phone's `PhoneSession` satisfies it (structural typing or a thin
  view), as long as no phone test file changes.
- Where the lane lives in the workspace (a hook `useInstant(subject, …)`), as long as every review action and undo/redo
  of the open session go through the same lane.
- The undo record (IA11): kept by the lane from the shown view at the tap.

### Notes
- The next photo is chosen as today (`nextAfterAction` over the shown photos: photos arrive approved, changelog 46 (2)).
- The Mac has no resend and no 8 s bound (IA5 (c)): a local command always answers or rejects.
- The phone's own lane, resend and bounds are not moved here (CR22·U5).

### Unit test commands
- `cd apps/desktop && npx vitest run src/lib/instant src/features/workspace src/features/history src/phone`

## Unit 3 — Told once, read once; Arranged — next (IA8)

**Unit id:** `CR21·U3` · **Rows:** CR21·C14–C16 · **Changes app files:** yes

### Goal
One `session_rev` signal; a small store (`lib/instant/changes.ts`) keeps each session's highest revision and fans it out;
every view that re-read on `session_changed` / `photo_added` / `photo_changed` / `history_changed` reads through
`RevisionedRead` instead (at most one read in flight, at most one more after it); "Arranged — next" navigates at the tap.

### Read first
- `apps/desktop/src/services/events.ts`, `src-tauri/src/lib.rs` (`TauriEvents::emit`), `lib/instant/revisioned.ts` (U2).
- The ten listeners named in "What planning found": `useWorkspaceState.ts`, `useTemplateView.ts`,
  `remote/useRemoteItem.ts`, `shell/Header.tsx`, `workspace/SessionsPanel.tsx`, `sessions/SessionsPage.tsx`,
  `sessions/reviewQueue.ts`, `publish/usePublish.ts`, `sessions/ResearchPill.tsx`, `conversations/VisitBar.tsx`.
- Tests `shell/__tests__/r11_arranged_button.test.tsx`, the sessions page tests.

### Files
- **New:** `apps/desktop/src/lib/instant/changes.ts`; `features/shell/__tests__/cr21_read_once.test.tsx`.
- **Edited:** `services/events.ts` (`onSessionRev`; `onSessionsChanged` keeps `publish_progress` and `research_changed`
  and replaces `session_changed` / `photo_added` by `session_rev`), the ten listeners, `shell/Header.tsx` (Arranged —
  next), `services/sessions.ts` (`arrangeNext`'s type).
- **Earlier tests expected to change in behaviour:** `r11_arranged_button.test.tsx` (navigation before the answer; the
  failure no longer leaves the page unchanged: it is `#/` with the toast). Tests that fired `session_changed` to make a
  view re-read now fire `session_rev` (construction; list them).

Guide: `02_architecture.md` §Events (`session_rev`, `changes.ts`, the reading rule on the Mac); `04_change_impact.md`
(the change signal ↔ every view that listens: the ten above; a new view reads through `RevisionedRead`).

### Ordered tasks
1. `changes.ts` (one listener; per session the highest `rev`; subscribe by session or for any session).
2. Each listener reads through `RevisionedRead` (per session: workspace, template view, remote item, header; any
   session: the lists); the workspace's and template view's `history_changed` re-reads go (undo/redo announce a session
   change, which takes a revision).
3. Arranged — next (§6 v12 texts). Tests; guide.

### Criteria (3 criteria, 10 rows)
Fixture: the views mounted with their services mocked; `session_rev` delivered through the mocked `listen` (as
`p51_camera_section.test.tsx` mocks events); reads counted on the mocked service functions (the views' calls to the
Mac's commands, the boundary they cross).

| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR21·C14(a) | the workspace's reads | the open session shown at `rev 10`; signals 11, 12, 13 for it while one `getSessionView` is in flight | `getSessionView` called exactly twice in all (the one in flight, then one more); `getTemplateView` likewise twice | IA8, book 11 decision 4 |
| CR21·C14(b) | the same | a signal `rev 9` (≤ shown) | no read | IA8 (SY3 (2)) |
| CR21·C14(c) | the same | a signal for another session | no `getSessionView`, `getTemplateView` or header session read | IA8 |
| CR21·C15(a) | one Mac classify, end to end in the window | the workspace open; a classify answers `rev 20`; one signal `20` | `getSessionView` 1, `getTemplateView` 1 (no read for `history_changed`) | IA8 ("each part … at most once per change") |
| CR21·C15(b) | the same | the same | the header's session read 1, `SessionsPanel`'s read 1 | IA8 |
| CR21·C15(c) | the same | the same, with the review queue and publish state mounted | `listSessions('all')` 1 (review queue), the publish refresh 1 | IA8 |
| CR21·C15(d) | the Sessions page | five signals for five sessions within one read | `sessionsPage` called twice (one, then one more) | IA8 |
| CR21·C16(a) | "Arranged — next" (never-resolving `arrangeNext`) | click | at once the hash is `#/` and the New session dialog is open with its search box focused; `arrangeNext(session, <page>-1)` called once | book 11 decision 3 ("opens at the tap") |
| CR21·C16(b) | the same | the command resolves `{research_queued: true, rev}` | toast "Arranged · AI research queued" | book 11 decision 3 |
| CR21·C16(c) | the same | the command rejects with message "database is locked" | `toast.error` "Could not mark the session arranged: database is locked"; the hash stays `#/` and the dialog stays open | book 11 decision 3 ("a failure says so without taking the person back") |

### Delegated choices
- Whether `changes.ts` is a module-level store with `useSyncExternalStore` or a context, as long as one listener serves
  the window.
- Lists that show several sessions use a list revision (the highest seen); a `research_changed` or `publish_progress`
  event counts as wanted for them (their own progress, decision 6).

### Notes
- The old events stay emitted (`ArrivalToasts` and the workspace's "a new capture becomes active" still use
  `photo_added`); only the re-reads move to the signal.
- The Sessions page's loads behind the dialog (sessions, research overview, labels, covers) are not awaited by the
  dialog; they read once each as above.

### Unit test commands
- `cd apps/desktop && npx vitest run src/features src/lib/instant`

## Guide files (flow §7A)
- `02_architecture.md`: §Events (the revision counter in core, every announced change takes one; `session_rev`;
  `changes.ts`; the reading rule), §The phone server (memory and revision in core, wire unchanged), §Workspace (the
  `instant` seam; the session lane; the shown view; `predictWorkspace`).
- `03_rules_and_principles.md`: the principle "every photographer-flow action is instant by the standard" (IA's one line
  and its exceptions, IA10).
- `04_change_impact.md`: shared prediction (`lib/instant/arrangement.ts`) ↔ the Mac's services ↔ both parity files;
  the change signal ↔ every view that listens (the ten); a new instant command ↔ `instant::act` ↔ `action.done`.
- `05_working.md`: `action.done kind= subject= request= ms= outcome= [repeat=true]`; the recipe "an action felt slow"
  (read its `action.done ms`).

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
- `cargo test -p psm-testkit --test suite -- cr21_instant_commands:: cr21_mac_prediction_cases:: cr13_prediction_cases:: cr13_requests::`
- `cd apps/desktop && npx vitest run src/lib/instant src/features/workspace src/features/shell src/phone`

Only B1–B4 block. Also check, by reading:
- **The phone's wire:** no route, header, answer field or `session` message changed (`git diff` of `phone/routes.rs`
  answers, `ws.rs` messages); no file under `apps/desktop/src/phone/__tests__/` edited; `prediction_cases.json`
  unchanged.
- **IA3:** every Mac instant command goes through `instant::act` (one log line each).
- **IA7:** the phone route and `photos_classify` reach the same function.
- **IA8:** no listener of the ten re-reads on `session_changed`, `photo_changed`, `photo_added` or `history_changed`.

Notes go to `docs/implementation/backlog_corrections/CR21_instant_standard.md`.

## Manual try-out (the narrative is built from this; D31)
On the work Mac (and the phone for step 4).
1. **Classify twenty photos fast.** Open a session with twenty or more photos. Press A, C and ⌫ quickly, one photo after
   another, without waiting: every press shows at once, the next photo opens at once, the delete toast shows at once.
   Then press ⌘Z twice: the last two come back where they were.
2. **A refusal.** (Rare in practice.) If a photo cannot be moved, it goes back with a short message; the others stay.
3. **Arranged — next.** At the end of the session press "Arranged — next": the Sessions page and the New session search
   open at once; type the next SKU straight away. A moment later "Arranged" (or "Arranged · AI research queued") shows.
4. **The phone still works the same.** On the phone classify and move a few photos: they show at once as before, and
   the Mac shows them too.
5. **Log check.** In the day's log: one `action.done` line per action with its time in ms.

## Review log

### 2026-12-06 — implement r1 (Claude Opus 5.5; tracker actor `codex` as the prompt asks)
**Built.** U1 (IA3, IA4, IA7, IA9): `services::revisions` (one counter, every announced change takes one; carried by the
event hub, the phone reads it, wire unchanged) and `services::requests` (one memory of outcomes keyed by origin: phone
pairing or the Mac) in core; `psm_integrations::instant::act` (request id `<page>-<n>`, repeat → remembered outcome, the
revision answered, one `action.done` line) behind `photos_classify`, `photos_delete`, `history_undo`, `history_redo`,
`session_arrange_next`; `session_get` / `template_session_view` answer `rev`; the `session_rev` event;
`template_placement::classify` is the one classify rule for the phone route and the Mac; Arranged without the
next-session scan; the Mac's parity file `mac_prediction_cases.json` (12 cases). U2 (IA1, IA2, IA5, IA6, IA11):
`lib/instant/` (`arrangement.ts` the shared rules the phone now imports, `pending.ts` fold / drop with dependants,
`lane.ts` one-at-a-time lane with request ids, `revisioned.ts` = the phone's `SessionSync` moved and generic);
`features/workspace/instantWorkspace.ts` (the Mac's prediction); `useWorkspaceState` keeps the stored session and template
views and shows them with the lane folded; undo/redo in the lane with place records. U3 (IA8): `lib/instant/changes.ts`
(one `session_rev` listener, per-session and any-session followers, `revisionedLoad`); the workspace, header, remote item,
sessions panel/page, review queue, research pill, visit bar and publish state read through `RevisionedRead` on the signal;
"Arranged — next" opens the Sessions page and the New session dialog at the tap and sends `arrange` on the session's lane.

**Assumptions** (full list in the handoff): the C11(b) "stacked" rule (a ⌫ on the photo of a refused classify is dropped
with it, Mac only, from the 06 amendment); C13(b) read with the five classifies answered before the two undos; a
no-progress guard in `RevisionedRead.read` (a read that brings no newer `rev` ends the chase: an announced revision the
owner never reaches costs one read, not a loop); lists follow their own highest offered revision; the lane outlives its
view (registered per subject) so "Arranged" goes on the session's lane.

**Deviations.** `useTemplateView.ts` deleted (its read moved into `useWorkspaceState`); construction edits to existing
tests for the request id, `rev` on mocks and `session_rev` in place of the old events (listed in the handoff);
**behaviour changes in earlier tests:** `r11_arranged_button` (the tap navigates first; a failure leaves the person on
the Sessions page with "Could not mark the session arranged: …"), `lv8_c1a` (the phone's classify step is labelled by
`label_classify`, "Approve 06", per IA7 / C3(b)). No file under `src/phone/__tests__/` changed; `prediction_cases.json`
unchanged.

**Stamp.** Closing gate once: build ✓ · `cargo test --workspace` 1 failure (`lv8_c1a`, the label above) → fixed, file
re-run 14/14 ✓ · clippy ✓ · fmt ✓ · sidecar 5/5 ✓ · typecheck ✓ · `npm test` 217 files / 1583 tests ✓.

### 2026-12-06 — review r1 (Opus 5.5) — CHANGES_REQUESTED
**Gate.** Tracker IMPLEMENTED; checkpoints `3e6c5452` (U1), `f63521e8` (U2), `6e8fe905` (U3), closing `3281c48a` in
`git log`; tree clean. **Perimeter.** `git diff --stat 3e6c5452^ 3281c48a` = 86 paths, equal to the handoff's Files
changed (plan Files lists + the declared construction edits; `useTemplateView.ts` deleted, Deviation 1). No file under
`src/phone/__tests__/` changed; `prediction_cases.json` unchanged. **Checks (Review mode, once each).**
`cargo test -p psm-testkit --test suite -- cr21_instant_commands:: cr21_mac_prediction_cases:: cr13_prediction_cases::
cr13_requests::` 28 passed; `npx vitest run src/lib/instant src/features/workspace src/features/shell src/phone` 72 files /
610 passed. The implementer's closing stamp stands.

**Verified correct (by reading).**
- IA3: every Mac instant command (`photos_classify`, `photos_delete`, `history_undo`, `history_redo`,
  `session_arrange_next`) goes through `instant::act`: id form checked first (`invalid_value`, nothing done, logged),
  recall → act → store under the Mac's turn, a repeat answers the stored outcome (refusals too) with the revision read
  now, one `action.done` line each. `RequestMemory` keyed `Phone(pairing)` / `Mac`; the phone's routes and capture keep
  their turns and locks and use the shared memory; RQ2 limits unchanged (`cr13_requests` green).
- IA4: `EventHub::emit` bumps `Revisions` before observers for `SessionChanged`, `PhotoAdded`, `PhotoChanged`,
  `ActiveSessionChanged(Some)`; `advance()` for `None`; carried across rebuilds with the memory. `Feed.rev()` =
  `of(active)` (or `latest()`), so `session` messages stay monotonic and wire-identical. `session_get` /
  `template_session_view` read `rev` before building; actions read it after. `session_rev` emitted by the bridge (thin).
- IA7: the phone route and `instant::classify` both reach `template_placement::classify`; unreviewed/denied → the group's
  end through `ReviewService::classify` (P66 refusal kept); ordered photos through `move_photo` with `label_classify` and
  the classified photo named first; current shot set for the active session; one mirror-tag job (C3(d)).
- Arranged: `arrange` no longer scans for a next session; the Header navigates and opens the dialog first, then sends
  `arrange` on the session's lane (or a fresh lane), toasting the answer or "Could not mark the session arranged: …".
- IA1/IA2/IA5/IA11 on the Mac: one `Lane` per subject, ids `<page>-<n>`, one in flight; `shown = fold(stored, pending)`;
  settle at `min(view.rev, template.rev) ≥ answered_rev`; refusal drops dependants + same-photo actions (Assumption 9,
  required by row C11(b)); undo withdraws an unsent action or queues `history_undo` after a sent one; `useHistory` routes
  ⌘Z/⇧⌘Z/toasts to the registered lane.
- IA6: `predictWorkspace` reuses the moved shared rules; parity file recorded through the seam; vitest compares owned
  fields for all 12 cases.
- IA8 listener check: none of the ten views re-reads on `session_changed`, `photo_changed`, `photo_added` or
  `history_changed`; the workspace keeps `photo_added` only to make the new capture active.
- Rows: each of the 41 rows has one test at its boundary asserting the exact outcome, and each would fail on a wrong
  outcome (e.g. C12(a) proves the pending entry left by a later rev-13 view that shows the photo back in Main).
- H1–H8: delete still hides (H2); repeats are acted on once (H4); commands and the bridge are thin over
  `psm_integrations::instant` (H8); nothing platform-specific in core (H7).

**Findings.**
- **CR21·R1·F1 (blocking, B1, route: production).** `RevisionedRead.read` (`apps/desktop/src/lib/instant/revisioned.ts`
  ~:101–106, Assumption 17, Deviation 4) lowers `wanted` to the shown revision whenever a read brings no newer `rev` —
  including when a signal with a newer `rev` arrived *during* that read. That signal is then never read. Contradicts IA8
  ("when a read returns, one more iff `wanted > shown`") and SY3 (3) (the phone's rule, "no change in what the phone
  does", v12 PL note). Reproduced by a scratch probe (deleted): `revisionedLoad` — `offer(10)` read; `offer(undefined)`
  (a `research_changed` / `publish_progress`) read in flight; `offer(11)` during it → 2 loads, not 3, the list stays at
  10. `RevisionedRead` — shown 10; `message(undefined)` read in flight answering rev 10; `message(11)` during it →
  `shownRev` stays 10, no further read. In production a signal can never exceed what the next read of that view answers
  (both sides read `of(session)`, lists read `seen`), so the loop the guard prevents only exists with fakes that answer a
  fixed `rev` below their signals. **Correction:** restore rule 3 exactly (or end the chase only for what was wanted when
  the read started, so a signal that arrived during it is still read); any test whose fake answers a `rev` below its own
  signals is fixed as construction. **Files:** `apps/desktop/src/lib/instant/revisioned.ts`; test files under
  `apps/desktop/src/**/__tests__/` (not `src/phone/__tests__/`) whose fakes relied on the guard; one case may be added to
  a `lib/instant/__tests__/` test (core mechanism `RevisionedRead`); `docs/guide/02_architecture.md` (~:1374, the line
  that documents the guard).

**Notes** (to `backlog_corrections/CR21_instant_standard.md`): N1 the lane's undo record does not notice a history step
made elsewhere (IA11); N2 `rev: 0` on non-instant answers.

### 2026-12-06 — fix 1 (Claude Opus 5.5) — IMPLEMENTED
**Gate.** Tracker CHANGES_REQUESTED. **F1 → production.** `RevisionedRead.read` (`apps/desktop/src/lib/instant/revisioned.ts`)
lost the no-progress guard (Assumption 17 of implement r1 withdrawn): when a read returns, (1) applies, then one more read
iff `wanted > shown` — the correction's first option, "restore rule 3 exactly", so the phone's `SessionSync` is again the
pre-CR21 reader. The header comment states rule 3 as IA8 / SY3 (3) do. **Construction (fakes that relied on the guard,
answering a fixed `rev` below their own signals; with rule 3 they looped until the worker ran out of memory):**
`features/workspace/__tests__/t2_template_containers.test.tsx` (the fake session view answers the session's current
revision, 11 after the rev-11 signal), `features/workspace/__tests__/p08_workspace_ui.test.tsx` and
`features/compose/__tests__/harness.tsx` (`view()`'s `rev` is the harness's current signalled revision),
`features/compose/__tests__/cr16_quick_framing.test.tsx` (the template view likewise). No assertion changed; no file
under `src/phone/__tests__/` changed. **Core mechanism case:** `lib/instant/__tests__/cr21_revisioned_read.test.ts`
`cr21_ia8_a_signal_during_a_read_that_brings_nothing_newer_is_still_read` (shown 10; a read without a revision in flight;
signal 11 during it → exactly one more read, which shows 11; 2 reads under the old guard). **Guide:**
`docs/guide/02_architecture.md` ~:1374 now states rule 3 and the fixture rule (a fake answers at a `rev` ≥ its signals).
**Checkpoint** `8ce7c331`. **Stamp:** `npm test` 218 files / 1584 tests ✓ (whole UI suite, since `revisioned.ts` is read
by every list and the phone; it includes the review's `src/lib/instant src/features src/phone`); `npm run typecheck` ✓.
No Rust file changed, so no cargo, clippy or fmt run.

### 2026-12-06 — re-review r2 (Opus 5.5) — APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED with the fix note; checkpoint `8ce7c331` in `git log`; tree clean. **Perimeter.**
`git show --stat 8ce7c331` = 7 files, all inside F1's allowed list (`lib/instant/revisioned.ts`; the new core-mechanism
case `lib/instant/__tests__/cr21_revisioned_read.test.ts`, a declared and sound divergence: new file instead of a case
in the parity test; the construction fakes `t2_template_containers`, `p08_workspace_ui`, compose `harness`,
`cr16_quick_framing`; `docs/guide/02_architecture.md`). No Rust, nothing under `src/phone/__tests__/`,
`prediction_cases.json` unchanged. **Checks (once each).** `npx vitest run src/lib/instant src/features src/phone` 215
files / 1569 ✓; `npm run typecheck` ✓; `cargo fmt --all -- --check` ✓; `cargo clippy --workspace --all-targets -- -D
warnings` ✓. **F1 resolved.** The no-progress guard is gone; `offer`/`follow`/`read`/`refresh`/`message`/`opened`/`act`
are line-for-line the pre-CR21 `phone/sync.ts` (only the Mac-only `actRevision` added), so SY3 (3) / IA8 rule 3 hold
and the phone is unchanged. No production loop: the workspace's readers answer `of(session)` read before building (≥
every `session_rev` for that session), `revisionedLoad` answers `seen` at read start, `actRevision` wants `of(session)`
after the act, a view without `rev` ends via `covered`. The new test fails under the old guard (2 reads, shown 10) and
passes on rule 3 (3 reads, shows 11). Construction fakes now answer at the current signalled revision; no assertion
changed. Guide ~:1371–1376 states rule 3 and the fixture rule. **Triage:** no blocking item remains. **Notes:** N1, N2
(r1) stay open for CR22; nothing new.
