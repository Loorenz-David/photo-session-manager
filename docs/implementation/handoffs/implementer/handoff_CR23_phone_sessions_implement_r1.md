---
plan: CR23_phone_sessions
role: implement
round: 1
state: DONE
date: 2026-12-06
actor: claude-opus
---
# CR23 — Phone sessions — implement r1

I built all four units in order, each with its own checkpoint commit, and ran the closing gate once (see **Stamp**). The
Tracker now reads `IMPLEMENTED`. The prompt asked for the actor `codex`, so that is what the line says, although
Claude Opus ran this session. No owner card is open.

## What was built

**In product terms.**
- **The phone chooses the session.** With no session open, the phone shows a Sessions screen instead of "Open a session
  in Session Manager…". A search box sits at the top ("SKU, title or barcode"), with the open sessions under it (newest
  first, "Show more" for older ones). Each row shows the cover, the SKU, the title and the photo count, plus "Published"
  or "Arranged" where that applies. Typing searches by SKU, title or the item's barcode number. A search starts 75 ms
  after the last keystroke, and an old answer never replaces a newer one.
- **Opening is instant.** Tapping a row shows "‹ SKU" at once, with the session's last view if the phone has seen it
  this run, or an empty dock with the loading sweep if not. The shutter stays off until the Mac has opened it. If the
  Mac refuses, the phone goes back to the list with the reason. For example, an archived item gets "Bring this item
  back on the Mac to shoot it".
- **‹ SKU** at the top left of the live screen goes back to the list at once (not in the simplified view). It is sent
  after anything still on its way, and never while a capture of that session is waiting for the camera.
- **Done.** When every shot of a template is taken (the last one only after the camera reported it), the next button
  becomes **Done**, in the same place and size. It marks the session arranged (research queued), leaves it, and opens
  the Sessions screen with the keyboard ready.
- **The Menu** starts with "Arranged — next" (the same as Done) and "Sessions" (the same as ‹).
- **The Mac follows.** When the phone opens or leaves a session, the Mac window moves there ("Opened on the phone")
  without switching Capture One a second time. It closes the New session and assign dialogs. A page that asks before
  it is left still asks. If the window's own switch is still answering, the Mac waits and then follows what is active.
- **One set of rules.** The Mac's Sessions page, open and leave, and the phone's routes all use the same Rust functions
  (`session_actions`). The Mac's own behaviour is unchanged.
- **An older Mac or an older phone** works as before: everything new is behind the `sessions` feature.

**U1 — the shared session actions and the phone's routes (SX1–SX7).**
- New `crates/integrations/src/session_actions.rs`: `search_sessions`, `session_page` (moved unchanged from the desktop
  crate), `open_sessions`, `cover`, `open`, `leave`, `finish`, and the `action.done … subject=sessions … by=mac|phone`
  line.
  - A phone action emits `AppEvent::PhoneOpenedSession` after its switch returned. A Mac action never does.
- `SessionListRecord.barcode`; `SessionsService::list` also matches the barcode.
- `Error::RemoteItem` (`remote_item`, 409).
- New phone routes:
  - `GET /sessions`, `GET /sessions/search`, `GET /sessions/{id}/cover`;
  - `POST /sessions/{id}/open`, `/session/leave`, `/session/finish`, through `action_by`. That is the old `action()`
    with a `kind`, so a remembered id logs `repeat=true`.
  - `FEATURES` gains `"sessions"`.
- The Mac's `sessions_page`, `session_activate` and `session_deactivate` call the module. The Tauri bridge forwards
  `phone_opened_session {session_id}`.

**U2 — the Mac follows (MF1–MF4).**
- `services/events.ts` `onPhoneOpenedSession`.
- `features/shell/usePhoneFollow.ts`, subscribed through a promise with a `catch`.
- `App.tsx` `useCaptureTarget` now returns `{follow, whenIdle, busy}`:
  - a `followed` marker, consumed at the next target change;
  - a count of its own unanswered `activateSession` / `deactivateSession` calls.
- Following closes the New session and assign dialogs.

**U3 — the Sessions screen and ‹ SKU (PS1–PS6).**
- `phone/sessions.ts`: `targetOf` (PS2), `targetSku`, and `ViewCache` (8 sessions, memory only).
- `phone/components/SessionsScreen.tsx`: the box, the open list (read once per showing, once more per new `rev`, one
  read in flight plus at most one more), "Show more", and the 75 ms search with abort and stale answers dropped.
- `predict.ts`:
  - `SessionAction` (`open` / `leave` / `finish`) inside `PhoneAction`, so session actions share the one pending
    list and request ids;
  - `predict` passes them unchanged.
- `PhoneApp`:
  - Session actions skip `act`'s and the send loop's view checks.
  - They wait for an unanswered capture of the session they leave.
  - A refusal drops the action with every later session action (`pending-drop-session-actions`), then makes one
    `GET /session` read and shows the §6 v13 notice.
  - What the phone shows follows the target: the Sessions screen, the Mac's view, or the cached view / skeleton with
    the shutter, dock and Menu off.
- `Stage`: "‹ SKU" (`aria-label` "Sessions") at the left of `.ph-top-row`, with its own pointer events and the pointer
  stopped.
- `api.ts`: `sessionsPage`, `searchSessions` (`AbortSignal`), `coverUrl`, `openSession`, `leaveSession`,
  `finishSession`.

**U4 — Done and the Menu (PS7–PS8).**
- `state.ts` `nextStep(view, sessions)` answers Done: `{label: 'Done', done: true}`.
- `ControlBar` keeps the same button and draws a check in the arrow's 20 px box.
- Done's tap does three things in the same tap:
  - sends `finish` on the lane;
  - closes the Menu;
  - focuses the search box (`flushSync`).
- `ItemDrawer` gets its two first buttons, before Guides.

## Tests → criterion rows

| Row | Test |
|---|---|
| C1(a)–(d) | `cr23_session_actions::cr23_c1a_search_by_sku_finds_the_session_row`, `cr23_c1b_search_by_title_finds_a_published_session`, `cr23_c1c_search_by_the_items_barcode`, `cr23_c1d_the_macs_sessions_page_finds_by_barcode` |
| C2(a)–(c) | `cr23_c2a_open_sessions_newest_first_in_pages_of_25`, `cr23_c2b_the_cover_is_the_thumbnail_with_the_cache_rule`, `cr23_c2c_no_thumbnail_no_cover_never_the_preview` |
| C3(a)–(c) | `cr23_c3a_open_twice_with_one_id_opens_once`, `cr23_c3b_a_remote_items_session_is_not_opened`, `cr23_c3c_an_unknown_session_is_not_found` |
| C4(a)–(d) | `cr23_c4a_leave_the_active_session`, `cr23_c4b_leave_of_another_session_is_refused`, `cr23_c4c_finish_arranges_then_leaves`, `cr23_c4d_finish_of_another_session_is_refused` |
| C5(a)–(b) | `cr23_c5a_the_macs_open_tells_no_phone_event`, `cr23_c5b_the_macs_leave_tells_no_phone_event` |
| C6(a)–(c) | `cr23_c6a_the_phones_open_is_logged`, `cr23_c6b_a_refused_leave_is_logged`, `cr23_c6c_the_macs_open_is_logged_by_mac` |
| C7(a)–(b) | `cr23_c7a_hello_offers_sessions`, `cr23_c7b_a_change_in_a_session_not_active_sends_nothing` |
| C8(a)–(e) | `features/shell/__tests__/cr23_mac_follows.test.tsx`: "CR23·C8(a) …" to "CR23·C8(e) …" |
| C9(a)–(c) | the same file: "CR23·C9(a) …" to "CR23·C9(c) …" |
| C10(a)–(b) | `phone/__tests__/cr23_sessions_screen.test.tsx`: `cr23_c10a_no_active_session_shows_the_sessions_screen`, `cr23_c10b_without_the_feature_the_phone_is_as_today` |
| C11(a)–(c) | `cr23_c11a_the_open_sessions_in_order_with_their_cover`, `cr23_c11b_read_once_per_showing_and_once_per_new_rev`, `cr23_c11c_show_more_reads_the_next_page_and_appends_it` |
| C12(a)–(c) | `cr23_c12a_the_search_waits_75_ms_without_typing`, `cr23_c12b_a_stale_answer_is_dropped`, `cr23_c12c_a_published_hit_says_so` |
| C13(a)–(c) | `cr23_c13a_open_shows_the_session_at_the_tap`, `cr23_c13b_a_session_seen_before_shows_its_last_view`, `cr23_c13c_a_refused_open_goes_back_with_the_notice` |
| C14(a)–(c) | `cr23_c14a_back_leaves_at_the_tap`, `cr23_c14b_the_leave_goes_after_the_action_before_it`, `cr23_c14c_no_back_in_the_simplified_view` |
| PS2 (`targetOf`, Core mechanism) | `cr23_ps2_target_is_the_last_open`, `cr23_ps2_target_after_a_leave_or_a_finish_is_none`, `cr23_ps2_target_without_a_session_action_is_the_macs` |
| C15(a)–(d) | `phone/__tests__/cr23_done_and_menu.test.tsx`: `cr23_c15a_done_on_the_same_button_after_the_last_exposure`, `cr23_c15b_a_shot_not_taken_is_not_done`, `cr23_c15c_a_session_without_a_template_is_never_done`, `cr23_c15d_an_older_mac_shows_no_done` |
| C16(a)–(d) | `cr23_c16a_done_finishes_and_opens_the_sessions_screen_focused`, `cr23_c16b_the_menu_starts_with_arranged_next_then_sessions` + `cr23_c16b_the_menus_sessions_leaves`, `cr23_c16c_a_refused_finish_shows_what_the_mac_says`, `cr23_c16d_finish_waits_for_the_captures_exposure` |

No file under `apps/desktop/src/phone/__tests__/` changed except the two new CR23 files. `prediction_cases.json` and
`mac_prediction_cases.json` are unchanged.

## Assumptions
1. **SX7 `ms`** is measured from the start of the `session_actions` function (inside `action_by`, after the pairing's
   turn), not from the HTTP handler's first line.
2. **A row's `photos`** = Main + Condition + unreviewed (every photo not denied).
3. **`finish`** is always guarded by the active session (only the phone calls it).
4. **A phone `leave` without `session_id`** is `invalid_value` (400).
5. **`open`** reads the item's remote state (`remote.state()`) without a first-open read. An `Unknown` item opens, as on
   the Mac.
6. **The cover** is looked up per row through `photos_in_session` (Main position 1's `thumbnail_path`, when the file is
   on disk).
7. **`search_sessions`** is `list(All, q)` flattened in the list's order and cut at `PAGE_SIZE`.
8. **MF2**:
   - The toast shows when the follow starts, also while a leave guard holds the navigation.
   - The `followed` marker is consumed at the next target change. If the person stays (the guard), it stays marked, as
     MF4 says.
9. **Session actions are a `PhoneAction` kind.** The kind is `SessionAction`, so they share the one pending list, the
   request ids and PL5 (c)–(e). `predict` passes them unchanged; the target comes from `targetOf` only.
10. **"The session it leaves"** is `targetOf(mac, the actions before it)`. Any capture of that session with no
    `exposed` report yet (sent or accepted) holds the session action back.
11. **A new `rev` while the list shows** reads page 1 again (pages added with "Show more" are replaced). A `session`
    message without `rev` (an older Mac) counts as new.
12. **The skeleton dock** is three empty tiles with the existing loading sweep (`.ph-photo-wait`), test id
    `dock-skeleton`.
13. **While the target is not the Mac's session:**
    - The Menu button does nothing.
    - The item drawer and the Preview are not shown.
    - `Stage` shows the cached view (or none) with its gestures off.
14. **A failed search** shows "Nothing found". A failed list read shows nothing new. Unpaired goes to the removed
    screen.
15. **PS4's `not_found`** for a session action is "That session is no longer on the Mac", not the photo text. Other codes
    use the PL5 notice.
16. **Done counts `incoming` as taken** (another shutter's photo on its way), as `taken` does everywhere.
17. **Done's tap closes the Menu.** The box is focused in the same tap through `flushSync`.
18. **The Menu's rows** are "Arranged — next" (solid) and "Sessions" (outline). They are shown only on the Mac's session
    (the drawer is hidden while away).

## Deviations
1. **`crates/core/src/services/phone_view.rs`**: `preview_token` made `pub`. The cover's version uses it; the file is
   outside U1's list.
2. **`routes.rs`**: `action()` now delegates to `action_by(…, kind)`, so a remembered id can log its `repeat=true` line
   (SX7). `action()`'s behaviour is unchanged.
3. **`commands/sessions.rs`**: `session_page` is now private (it was `pub(crate)`). It only wraps the module.
4. **Files moved between units:** `ControlBar.tsx` was edited in U3 (the shutter's disabled state, PS2, for C13(a)); the
   plan lists it under U4 only. `api.ts` `finishSession` went in with U3 so `post()` covers every kind.
5. **Closing-gate fix (MF3):** `session_activate` turns `Err(RemoteItem)` back into `Ok(())`.
   - Why: `psm-desktop` `h4_tests::h4_c2c_session_activate_of_an_archived_item_keeps_the_filing_target` failed in
     gate step 2. The Mac's answer for an archived item's session was `Ok` with nothing changed, and U1 task 6 says
     the commands' answers do not change.
   - The phone still gets 409 `remote_item` (SX5). The Mac's log line still says `outcome=refused:remote_item by=mac`.
6. **C15(b) and C15(d)** say "(as today)", but their literal labels are the other way round from today's code.
   - Today the last shot not taken is current and the step after it reads **"Free shot"**.
   - With every shot taken the current shot is Free and the step reads **"Next shot"**, dimmed (`nextStep` returns
     disabled).
   - The tests assert today's real output and that Done is absent.
7. **C16(b)** is two tests (the Menu's order + "Arranged — next" → finish; "Sessions" → leave). The Mac is held in both,
   so the fake Mac's unchanged `GET /session` does not bring the session back before the assertion.

## Files changed
Declared write perimeter (`1ca3472b..HEAD`):
- **Rust:**
  - `crates/integrations/src/session_actions.rs` (new), `crates/integrations/src/lib.rs`,
    `crates/integrations/src/phone/{routes.rs, wire.rs}`;
  - `crates/core/src/{error.rs, events.rs, domain/session.rs, services/sessions.rs, services/phone_view.rs}`;
  - `crates/infra/src/sqlite/store.rs`;
  - `apps/desktop/src-tauri/src/{lib.rs, commands/sessions.rs}`;
  - tests: `crates/testkit/tests/suite/{cr23_session_actions.rs (new), main.rs, lv2_phone_http.rs}`.
- **Mac UI:**
  - `apps/desktop/src/App.tsx`, `apps/desktop/src/services/events.ts`, `apps/desktop/src/features/shell/usePhoneFollow.ts`
    (new);
  - tests: `apps/desktop/src/features/shell/__tests__/cr23_mac_follows.test.tsx` (new).
- **Phone:**
  - `apps/desktop/src/phone/{PhoneApp.tsx, api.ts, predict.ts, state.ts, phone.css, sessions.ts (new)}`;
  - `apps/desktop/src/phone/components/{SessionsScreen.tsx (new), Stage.tsx, ControlBar.tsx, ItemDrawer.tsx}`;
  - tests: `apps/desktop/src/phone/__tests__/{cr23_sessions_screen.test.tsx, cr23_done_and_menu.test.tsx}` (new).
- **Guide:** `docs/guide/{02_architecture.md, 04_change_impact.md, 05_working.md}`.
- **Closing:**
  - `docs/implementation/plans/CR23_phone_sessions.md` (Tracker line, Review log);
  - this handoff.

No mutation-probe files (no mutation regime, flow.md). No `bindings.ts` change. No archgraph delta (not used in this
project).

## Checkpoint SHA
1. U1 — `e85fcefd` CHECKPOINT (not approved): CR23·U1 the shared session actions and the phone's session routes (SX1–SX7)
2. U2 — `0fceea70` CHECKPOINT (not approved): CR23·U2 the Mac follows the phone (MF1–MF4)
3. U3 — `c28f7e9c` CHECKPOINT (not approved): CR23·U3 the phone's Sessions screen and ‹ SKU (PS1–PS6)
4. U4 — `bedfbfcd` CHECKPOINT (not approved): CR23·U4 Done and the Menu (PS7–PS8)
5. Closing — the commit that holds the gate fix, the Tracker, the Review log and this handoff (its SHA is in the
   orchestrator's git log; a commit cannot name itself).

## Stamp
Closing gate, once, one command at a time:

| # | Command | Result |
|---|---|---|
| 1 | `cd apps/desktop && npm run build` | ✓ |
| 2 | `cargo test --workspace` | ✗ first run: `psm-desktop` lib `h4_tests::h4_c2c_session_activate_of_an_archived_item_keeps_the_filing_target` (`session_activate` answered `remote_item`; cargo stopped after that binary). Fixed (Deviation 5); `h4_tests::` 4/4 ✓; full re-run ✓ **3,298 passed, 0 failed** (the testkit suite 2,007 in 530 s; `p00_spike::c6a_watcher_emits_absolute_path` waited several minutes for macOS's file-event service, as its P70 comment says, then passed) |
| 3 | `cargo clippy --workspace --all-targets -- -D warnings` | ✓ |
| 4 | `cargo fmt --all -- --check` | ✗ the gate fix's formatting (`commands/sessions.rs`) → `cargo fmt --all` → check ✓ |
| 5 | `tools/sidecar/build.sh --stub --test` | ✓ 5/5 |
| 6 | `cd apps/desktop && npm run typecheck` | ✓ |
| 7 | `npm test` | 1,645 / 1,646: `features/workspace/__tests__/p33_split_grid.test.tsx` C4(d) failed (the known flake CR22's review recorded); that file alone ✓ 7/7 |

Per unit while working: U1 `cr23_session_actions::` 21/21, `lv2_phone_http::` 27/27, `cargo check -p psm-desktop` ✓ ·
U2 `npx vitest run src/features/shell src/features/sessions src/features/conversations` 269 ✓ · U3 `npx vitest run
src/phone` 434 ✓ · U4 `npx vitest run src/phone` 443 ✓.

## Manual try-out
On the work Mac and the phone, with a few sessions made on the Mac (the phone paired, the Mac running this build):
1. **Finish with Done.** Open a templated session on the Mac and shoot every shot from the phone. After the last photo
   reaches the Mac, the arrow at the bottom right becomes **Done** (same place, same size). Tap it: the Sessions screen
   opens at once with the keyboard up. On the Mac the session is marked arranged and the window goes to its Sessions
   page.
2. **Open another session from the phone.** Tap a row (or type part of its SKU, its title or the barcode number). The
   phone shows "‹ SKU" at once, and the Mac window moves to it with "Opened on the phone". Capture One switches once.
3. **‹ SKU and back.** Tap "‹ 4412" at the top left: the Sessions screen; the Mac goes to its Sessions page. Tap 4412 in
   the list: its photos show at once (seen before).
4. **The Menu.** Menu → Sessions and Menu → Arranged — next do the same as ‹ and Done.
5. **An archived item.** Tap a session whose item is archived on the Mac: the phone goes back to the list with "Bring
   this item back on the Mac to shoot it".
6. **The Mac still works as before:** opening, Arranged — next and New session on the Mac.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
