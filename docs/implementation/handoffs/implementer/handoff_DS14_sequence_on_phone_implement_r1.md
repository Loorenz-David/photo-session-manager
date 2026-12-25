---
plan: DS14_sequence_on_phone
role: implement
round: 1
state: DONE
date: 2026-12-25
actor: Claude Opus 5.5 (pipeline-implementer, plan `implementer: opus`)
---

# DS14_sequence_on_phone implement r1 handoff

Gate: intention RATIFIED; `plans/DS13_sequence_on_mac.md` Tracker APPROVED (2026-12-25); DS14 was NOT_STARTED. Passed.

## What was built

- **New session on the phone goes on into measuring.** Picking an item in the phone's New session search, or creating one
  on the New item sheet, opens the session and at once the measuring page on the page the Mac chose: **Properties** or
  **Dimensions**, with the run the Mac armed (the phone does not ask to join it again). When nothing is missing, the
  camera view of the session opens directly. The old **Start shooting** step (set fields on the Sessions screen) is gone.
- **The same words and rules as the Mac.** On Dimensions the last button reads **Open session** on a New session run and
  **Done** otherwise. On a New session run it is grey while a required value is missing, with the note
  "Still needed: Depth"; it wakes up when the last needed value arrives. Required steps say **Required** on their row and
  on the card. On Properties, a New session run with nothing left to measure ends in **Open session**; otherwise
  **Continue to measure**. If the Mac refuses Open session (`values_missing`), the page stays and names what is missing.
- **‹ on either page opens the session** (camera view). The run is left; every value already written stays.
- **"Dimensions to take" in the item drawer.** While the session still lacks required dimensions, the drawer's measuring
  row reads **Dimensions to take** (with an orange dot; its tooltip names them). A tap starts the sequence on Dimensions
  (`POST /sessions/{id}/sequence`, `dimensions_to_take`). Once the values are there, the row reads **Fill item
  properties** again, as before.
- **Removed, in Rust too.** `sessions/start` no longer accepts `open_when_no_fields`. Its older answer is gone
  (`start_for_the_older_page`; `opened`, `fields`, `set_in_use`). The answer is `{session_id, page, measuring}` plus `rev`
  and `session`. On the phone, `StartStep.tsx`, the `field` session action, `sessionFields` / `setField`, `pk.fields` and
  the step's CSS are gone. The phone routes `GET /sessions/{id}/fields` and `POST …/fields/{key}` stay, because DS12·C1(b)
  and MC-MT16 name them.
- Guide updated: `01_product.md` (creating a session; the item drawer), `02_architecture.md` (the phone's `start`, the
  routes, the start on the phone, "The phone's screens (DS14)"), `04_change_impact.md` (new core type row, "The Mac's item
  and session-creation commands", "The phone's measuring page").

## Tests → criterion rows

| Row | Test (file) | Boundary |
|---|---|---|
| DS14·C1 | `ds14_c1a_an_item_answered_properties_opens_properties_with_its_run`, `ds14_c1b_an_item_answered_dimensions_opens_dimensions_with_its_run` (`phone/__tests__/ds14_sequence.test.tsx`) | Sessions screen (DOM), fake Mac: one `sessions/start` `{from}`, no `measuring/open`, the page and the run answered, no start step / "Start shooting" |
| DS14·C2 | `ds14_c2a_an_item_answered_session_opens_the_camera_view_of_that_session`, `ds14_c2b_a_new_item_opens_the_page_the_answer_names` | same: viewport and "‹ BEY-123", no page; the new-item start's body and the Dimensions page |
| DS14·C3 | `ds14_c3a_the_answers_fields_only_and_continue_goes_to_dimensions`, `ds14_c3b_nothing_left_to_measure_reads_open_session_which_ends_the_run`, `ds14_c3c_a_tool_run_keeps_continue_to_measure` | Properties page (DOM): only Shape and Extensions are shown (no Width); Continue posts `continue` and the next snapshot shows Dimensions; Open session posts `done` |
| DS14·C4 | `ds14_c4a_open_session_is_held_while_depth_is_missing_then_wakes_up`, `ds14_c4b_a_run_opened_from_the_drawer_ends_in_done` | Dimensions page (DOM): disabled + "Still needed: Depth" + Required mark → enabled after the snapshot; tool run → "Done" |
| DS14·C5 | `ds14_c5a_back_on_properties_opens_the_session_and_leaves_the_run`, `ds14_c5b_back_on_dimensions_opens_the_session_and_leaves_the_run`, `ds14_c5c_a_refused_open_session_keeps_the_page_with_the_names` | pages (DOM): `measuring/leave` `{run_id}`, page gone, drawer closed, no `measuring/back`; 409 `values_missing` → page stays, note "Still needed: Depth" |
| DS14·C6 | `ds14_c6_the_row_reads_dimensions_to_take_while_depth_is_missing_then_as_today_and_starts_dimensions`, `ds14_c6_without_missing_values_the_row_opens_the_page_as_today` (`phone/__tests__/ds14_dimensions_to_take.test.tsx`) | item drawer (DOM) following the feed: text and mark, then "Fill item properties", then one `POST /sessions/12/sequence {from: dimensions_to_take}` with a request id, the Dimensions page with Open session |
| DS14·C7 | `ds14_c7a_a_start_for_an_item_answers_its_page_and_run`, `ds14_c7b_a_start_for_an_existing_sessions_item_opens_that_session`, `ds14_c7c_a_start_for_a_remote_item_is_refused_as_today` (`crates/testkit/tests/suite/cr24_phone_start.rs`) | phone HTTP route (testkit, real phone server + measuring runtime): `page` `dimensions`, a `new_session` run on the session viewed by the phone, the session active; L's own session with no second one; 409 `remote_item`, nothing switched, no run |

The plan lists no core mechanisms, so no unit tests were added.

**Declared re-derivations** (master_plan_sheet §3). The book sentence behind all of them is 10I MC-MT15: "The phone's
'Start shooting' step … [is] replaced by this sequence … Leaving with ‹ or × at any page opens the session." For the
start's answer it is DS12's own note: "DS14 must stop sending the flag".

| Test | Old outcome | New outcome |
|---|---|---|
| `cr24_phone_start::cr24_c2a_…` (renamed `…_with_its_set_field_filled_opens`) | `opened: false`, fields and set in use answered, nothing switched | no `opened` / `fields`; `page` `session`, `measuring` null; P's session active; one `PhoneOpenedSession` |
| `cr24_phone_start::cr24_c2b_…`, `cr24_c2c_…` | `opened: true` | `page: "session"` (same session, same switch) |
| `cr24_phone_start::cr24_c2d_…` | body with the flag, 409 | body `{from}`, same 409 |
| `cr24_phone_start::cr24_c3a_…` (renamed `…_read_after_the_start`) | fields read equal the start's answer | fields read equal `[Extensions 2]`, "Extensions is 2" (the start no longer answers them) |
| `cr24_start_session::cr24_c9a_…`, `cr24_c10a_…` (UI) | body `{from, open_when_no_fields: true}` | body `{from}` |
| `cr24_start_session::cr24_c9b_…` | answer `{opened: true, fields: [], set_in_use}` | answer `{page: 'session', measuring: null}`; same session shown |
| `cr24_start_session::cr24_c9c_…` | set-fields step, field write, Start shooting → `open` | renamed `cr24_c9c_no_set_fields_step_shows_after_a_start`: no step, no "Start shooting", only `/sessions/start` posted |
| `mt4_properties::mt4_c1b_…` | ‹ on Properties leaves and closes to the item drawer | ‹ ("Back to the session") leaves and closes to the session (drawer closed) |
| `mt4_properties::mt4_c4b_…` | ‹ on Dimensions sends `back` (to Properties) | ‹ sends `leave`, no `back`; page closed to the session |
| `mg6_phone::mg6_c17a_…`, `mg6_c19c_…` (outside the list) | `opened: true`, `fields: []` | `page: "session"`, the session active |
| `mg8_phone_manager` (3), `mgcd_phone_sku` (5) bodies (outside the list) | `…, open_when_no_fields: true` | `{from}` only |
| `cr25_rule_units::start_sb` (outside the list) | `set_in_use` taken from the start's answer | read with `fields()` just after the start (same value; C12's assertions unchanged) |
| `cr28_kept_views::cr28_c10e_…` (outside the list) | `start(…, true)` | `start(…)` (the parameter went) |
| `cr30_read_guard` C7(c) (outside the list) | `PHONE_CLASSES.READ` with `sessionFields` | without it |
| `cr34_list_step.test.tsx` (deleted) | `StartStep`'s list boxes | the component is gone; the same list editing lives in `PhoneProperties`' `ListBoxes` (MT4) |

## Assumptions

1. **‹ leaves to the session for every run**, including one opened from the drawer's Fill item properties. The plan says
   "‹ on any page opens the session", and the phone has no × of its own. So on the phone there is no longer a way back
   from Dimensions to Properties. ‹'s accessible name is "Back to the session".
2. **The names of a refused Open session** come from the wire's error `message`. The Mac sends "Still needed: Depth" for
   `values_missing`. The phone takes the names after "Still needed: " and shows them with `stillNeeded` from `words.ts`.
   `ApiError` gained an optional `text` (the message). The names show until the next snapshot, as on the Mac.
3. **The New item sheet keeps its "Start shooting" button.** Only the set-fields step was named as going. Renaming the
   button would have changed four more test files for no rule in the plan.
4. **Delegated choice: the drawer row shows both** the orange dot and the words "Dimensions to take". Its tooltip is
   "Still needed: <names>".
5. **"Mocked api.ts"** is the phone tests' fake Mac (`helpers.ts` replaces `fetch`; `api.ts` runs for real), as every
   existing phone test does.
6. **The sequence's page joins no run again.** The page opened from a start or from "Dimensions to take" gets the answered
   run and does not call `measuring/open`. The sequence already attached this phone's view (DS12).
7. **"Required"** shows on any run, as on the Mac (DS13 assumption 6). On a list step only its first row carries it.
8. The two Rust tests C7(a)/(b) add a guide (Width) to "Tables" and bind a measuring runtime to the phone server in the
   CR24 fixture (`measured()`).

## Deviations

- **Files outside the plan's list:** `apps/desktop/src/phone/predict.ts` (the `field` action and `started.opened` went),
  `crates/integrations/src/phone/wire.rs` (`StartBody` without the flag; a body that still carries it is read without
  it). Also the tests that called `start` or asserted the flag: `cr25_rule_units.rs`, `cr28_kept_views.rs`,
  `manager/mg6_phone.rs`, `mg8_phone_manager.test.tsx`, `mgcd_phone_sku.test.tsx`, `lib/query/__tests__/cr30_read_guard.test.ts`,
  and the deleted `cr34_list_step.test.tsx`. Without these the suite does not compile or tests stay red.
- `NewItemSheet.tsx`, `query.ts`' kept-read helpers and `mt4_drawer.test.tsx` are in the plan's list. `NewItemSheet.tsx`
  and `mt4_drawer.test.tsx` needed no change; `query.ts` only lost the dead `fields` read.
- The tracker's actor is `opus` (the plan's `implementer: opus`), not `codex` as the prompt template says.
- The full Rust suite outlasts the tool's 10-minute foreground limit. It ran in the tool's background mode, with no other
  command beside it. One cargo command at a time throughout. One early module run was piped into `grep | head`; it
  completed normally.

## Files changed

Code: `apps/desktop/src/phone/{PhoneApp.tsx, api.ts, query.ts, sessions.ts, state.ts, predict.ts, phone.css}`,
`apps/desktop/src/phone/components/{ItemDrawer.tsx, PropertiesPage.tsx}`, `apps/desktop/src/phone/components/StartStep.tsx`
(deleted), `apps/desktop/src/phone/components/measuring/{PhoneProperties.tsx, PhoneDimensions.tsx, PhoneCard.tsx, measuring.css}`,
`apps/desktop/src/lib/query/readGuard.ts`, `crates/integrations/src/{session_actions.rs, phone/routes.rs, phone/wire.rs}`.
Tests: `apps/desktop/src/phone/__tests__/{ds14_sequence.test.tsx, ds14_dimensions_to_take.test.tsx}` (new),
`apps/desktop/src/phone/__tests__/{cr24_start_session, mt4_properties, mg8_phone_manager, mgcd_phone_sku}.test.tsx`,
`apps/desktop/src/phone/__tests__/cr34_list_step.test.tsx` (deleted), `apps/desktop/src/lib/query/__tests__/cr30_read_guard.test.ts`,
`crates/testkit/tests/suite/{cr24_phone_start.rs, cr25_rule_units.rs, cr28_kept_views.rs, manager/mg6_phone.rs}`.
Docs: `docs/guide/{01_product.md, 02_architecture.md, 04_change_impact.md}`, `docs/implementation/plans/DS14_sequence_on_phone.md`
(Tracker line, Review log). This handoff (committed by the runner). No bindings change (no Tauri command or DTO changed).
No archgraph state. No mutation probes (project process).

## Checkpoint SHA

`db54656c`: `CHECKPOINT (not approved): DS14 New session on the phone goes on into measuring; Open session; Dimensions to take`
(34 paths; the handoff is not in it).

## Stamp

Closing gate, once, one command after the other:

| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | exit 0 (the usual chunk-size warning) |
| `cargo test --workspace --no-fail-fast` | every target ok except the suite: 3 103 passed, **105 failed, all in the known modules** `p45_sidecar_and_protocol` (5), `p46_direct_camera_adapter` (25), `p48_camera_ownership` (30), `p49_capture_one_alongside` (1), `p50_camera_settings_and_support` (15), `p51b_fingerprint_exact_confirm` (4), `p53_camera_upload_and_log` (1), `p54_camera_cable_and_take_back` (6), `p55_camera_setup_polish` (2), `p57_camera_auto_take_back_and_run2_fixes` (6), `p60_take_back_and_self_healing` (5), `p63_final_check_fixes` (2), `ucn_settings_log` (3) |
| the 13 modules above alone, directly after | **158 passed, 0 failed**, so this is the known failure (master_plan_sheet §7) |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `cd apps/desktop && npm run typecheck` | exit 0 |
| `cd apps/desktop && npm test` | 397 files, 2 725 passed, 1 failed: `p33_split_grid` C4(d) at 1 069 ms (a timing flake under load, the same one DS13 recorded; file not touched). Re-run alone: 7/7 passed |

While working: `cr24_phone_start::` 20/20; `mg6_phone:: cr25_rule_units:: cr28_kept_views:: ds12_sequence:: lv2_phone_http::
cr23_session_actions::` 111/111; `src/phone src/lib/query src/lib/measuring src/features/measuring` 85 files / 688 tests.

## Manual try-out

The phone is paired as usual. The dev app runs on scratch data
(`cd apps/desktop && PSM_DATA_DIR=$HOME/psm-sheet-dev npm run tauri -- dev`). You need an item type with a Dimension guide
whose views have their sizes confirmed (Settings › Views, "Drawn at"), for example a sideboard.
1. On the phone: **New session**, then search and pick (or create) a sideboard without measurements. Properties or
   Dimensions opens on the phone, and the Mac shows the same run. Required rows say **Required**.
2. Leave Depth empty. The last button reads **Open session**, is grey, and says "Still needed: Depth". Measure or type
   Depth: the button wakes up. Press it: the camera view opens.
3. Start another one and press ‹ halfway. The camera view opens. Open the item drawer (Item): its measuring row reads
   **Dimensions to take** with an orange dot. Tap it: the page opens on Dimensions to go on. Once the values are there, the
   row reads **Fill item properties** again.
4. An item with nothing to ask (no guide, no set fields) opens straight into the camera view.

## ⚠ OWNER DECISIONS REQUIRED (0)

None.
