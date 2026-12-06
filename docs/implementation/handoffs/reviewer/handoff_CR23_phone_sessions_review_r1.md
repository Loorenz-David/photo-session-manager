---
plan: CR23_phone_sessions
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-06
actor: opus
---
# CR23 — Phone sessions — review r1: APPROVED_WITH_NOTES

First review of the milestone (four units, 16 criteria, 51 rows). No blocking finding (B1–B4). Five notes went to the
backlog. The tracker line reads `APPROVED`; the Review log entry and the owner narrative are written.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Gate
- Tracker `IMPLEMENTED` (2026-12-06). Checkpoints `e85fcefd` (U1), `0fceea70` (U2), `c28f7e9c` (U3), `bedfbfcd` (U4) and
  the closing `39e32e7c` are in `git log`. Intention header `RATIFIED`.
- Tree at review: `c3ca20a2` (the runner's review prompt on top of `39e32e7c`), `git status --porcelain` empty.

## Verified correct
**Perimeter.** `git diff --stat e85fcefd^ 39e32e7c` gives 36 paths, exactly the handoff's declared list: the plan's
Files, the disclosed `crates/core/src/services/phone_view.rs` (`preview_token` made `pub`), `ControlBar.tsx` and
`finishSession` landing in U3, the guide files, the tracker / Review log and the implementer handoff. No file under
`apps/desktop/src/phone/__tests__/` changed except the two new CR23 files. `prediction_cases.json`,
`mac_prediction_cases.json` and `services/bindings.ts` are unchanged.

**Checks (Review mode, one run each, one cargo command at a time).**

| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite -- cr23_session_actions:: lv2_phone_http:: cr13_prediction_cases::` | 49 passed, 0 failed (30 s) |
| `cd apps/desktop && npx vitest run src/phone src/features/shell src/lib/instant` | 56 files, 520 passed |

The implementer's closing stamps were taken on the closing tree and no production file changed since, so they stand:
full workspace suite 3,298, clippy, fmt, sidecar stub 5/5, typecheck, `npm test` with the known P33 C4(d) flake.

**By reading, per unit.**
- **U1 (SX1–SX7).**
  - `session_actions` is Tauri-free (H8). The Mac's `sessions_page`, `session_activate` and `session_deactivate`, and
    the six phone routes, all call it (SX1).
  - **Search.** The query is trimmed, and an empty one gives `[]`. It runs `list(All, q)`, flattened in list order and
    cut at `PAGE_SIZE`. The barcode match lives in core's `list`, through `SessionListRecord.barcode`; both store
    queries select `i.barcode`, so the Mac's page finds by barcode too (SX2).
  - **Open sessions.** `open_sessions` is `session_page(Open, None)` with `pages ≥ 1` (SX3).
  - **Cover.** Main position 1's `thumbnail_path` file, token `preview_token`, `None` for a remote item. The route
    serves only that file through `file` (SY4 cache rules); anything else is 404 (SX4).
  - **Open.** Unknown → `not_found`; `Remote(_)` → `RemoteItem` before any switch; otherwise `session_switch::open`
    (SX5).
  - **Leave and finish.** Guarded by the active session for the phone; a phone call without an id → `invalid_value`;
    the Mac's `None` is unguarded. `finish` runs `arranged::arrange`, which is idempotent (`arrange_session_once`), then
    `leave`; if the arrange fails, nothing is left (SX6).
  - **Event.** `PhoneOpenedSession` is emitted only for `Phone(_)`, and only after the switch returned `Ok`.
  - **Log.** One `action.done … subject=sessions … by=` line per executed action. A remembered id logs `repeat=true`
    from `action_by` without running the action again, so no second event (SX7).
  - **Wire.** `RemoteItem` → 409 `remote_item`; `FEATURES` appended; the Tauri bridge arm emits `phone_opened_session`.
  - **Mac answers unchanged (MF3).** `session_activate` maps `RemoteItem` back to `Ok`, as `activate` answered before.
    An unknown id was already an error before this change.
- **U2 (MF1–MF4).**
  - `follow(T)` marks T. The next target change to T sets `activated` / `active` and returns before any
    `activateSession` / `deactivateSession` (one action, one switch).
  - The window's own switches are counted through `track`. While one is unanswered, `whenIdle`, then one
    `activeSession()` read (MF2 (b)).
  - MF2 (a), (c) and (d) as written: no-op when already there; `null` only from a session; navigation through
    `leaveThen`; one toast id, for a session only.
  - MF4: the New session and assign dialogs close. The listener is subscribed through a promise with a `catch` (MF1).
- **U3 (PS1–PS6).**
  - **Target.** `targetOf` folds the last session action (PS2).
  - **The lane.** Session actions skip `act`'s and the send loop's `shownOf` checks. They wait for any capture of the
    session they leave whose `exposed` report has not arrived: `answered_rev` stays `null` until then (QP7, predict.ts).
    A refusal drops that action and the later session actions only, makes one `GET /session`, and shows the §6 v13
    notice (PS3, PS4).
  - **While going to a session.** The shutter, the dock's actions, the Menu and the Preview are off (`away`).
  - **The Sessions screen.** Page 1 is read once per showing and once per new `rev` (one read in flight, at most one
    more). The search waits 75 ms, aborts the previous request and drops stale answers. Nothing reads on a timer
    (PS5).
  - **‹ SKU.** It stops the pointer before the stage and is absent in the simplified view (PS6). Without `sessions` in
    `hello.features`, the phone is as today (PS1).
- **U4 (PS7–PS8).**
  - **When Done shows.** `nextStep` answers Done only when all of these hold: the feature is present, the session is
    templated, it has at least one shot, and every shot is in `taken(shown)`. A capture still `taking` does not count.
  - **Same button.** Same element, class and style; only the svg path changes, inside the same 20 px box.
  - **The tap.** Done and the Menu's Arranged — next both send `finish`, close the Menu and focus the box inside
    `flushSync`. The Menu's two rows come first, with the feature.
  - **Book check.** `arrange` on an already-arranged or published session is a no-op mark, so Done works on a
    reopened published session (LV-D26 (1)).
- **The guide.** 02 (switch from the phone, the Mac follows, events, phone server), 04 (three coupling rows) and 05
  (the log line) match the code.

**Tests.** Every row's test observes the row's outcome at the boundary it names, and would fail on a wrong outcome.
- **Rust.** The tests hit the real routes through `TestPhone`, the real store and the collecting sink. C3(b) would
  answer 200 without the remote check, because `activate` of a remote item answers `Ok`. C3(a) and C6 compare the
  exact log text with an integer `ms`.
- **Mac vitest.** The tests use the real `App` with mocked services. C8(a) and (b) would see a second
  `activateSession` / `deactivateSession` without `follow`. C8(d) holds the hash until the deferred activate resolves.
- **Phone vitest.** The tests use `FakeMac` with hold and release. C14(b) checks the POST order. C16(d) counts finish
  POSTs before and after `exposed`. C13(a) and (b) assert the skeleton, the cached tiles and the disabled shutter.
- **C15(b) and (d).** The rows' literal labels are inverted against today's code. The tests assert today's real labels
  plus the absence of Done, which is the rows' "(as today)" intent. Recorded as a plan lesson (N5), not a defect.
- **Over-engineering test.** No test reaches into internals beyond the plan's `targetOf` core mechanism.

**Assumptions (handoff 1–18, deviations 1–7).** None contradicts LV-D26 or §5 SX, MF, PS. Deviation 5
(`session_activate` keeps `Ok` for a remote item) is required by U1 task 6 and MF3. Each assumption is in the
narrative in plain words.

**Hard constraints.**

| Constraint | Holds because |
|---|---|
| H1 | No platform write. |
| H2 | No RAW touched. |
| H3 | The cover is an existing thumbnail; no pixel processing. |
| H4 | Request ids and the request memory; `arrange` happens once. |
| H5 | No UI automation. |
| H6 | Opening works with no integration configured. |
| H7 | `RemoteItem` and `barcode` are core vocabulary already. |
| H8 | The module is Tauri-free; the commands and routes are thin. |

No secrets; no live services in the suite.

## Findings
None blocking.

## Notes written to backlog
In `docs/implementation/backlog_corrections/CR23_phone_sessions.md` (the plan's and §3's location for this track's
reviewer notes; the prompt's generic `backlog.md` is the main track's file):

| Note | Route | What it says |
|---|---|---|
| N1 | production | A row's cover costs a remote-state read plus a whole `photos_in_session` read, per row: about 50 store reads per page or search. |
| N2 | production | The phone's leave / finish guard is read before `session_switch::leave` takes its order ticket. A Mac open landing in between is undone. |
| N3 | production | The Mac's open of an archived item logs `refused:remote_item by=mac` while answering `Ok`. |
| N4 | production | The Menu button does nothing while the phone waits for an open; ‹ SKU still works. |
| N5 | plan lesson | C15(b) and (d) state today's labels the wrong way round. |

**Carry-forward dispositions.**

| Note | Destination |
|---|---|
| N1 | CR24 or the next phase touching `session_actions` |
| N2 | The next phase on the session switch |
| N3 | Any phase touching the log lines |
| N4 | CR24 (the phone's Sessions and start screens) |
| N5 | The coordinator, when writing CR24 and later phone plans |

## Lessons for the plans
- A row that says "(as today)" should quote today's output from the code, or state only the negative ("not Done"). C15's
  literal labels were inverted (N5).
- The plan listed `ControlBar.tsx` only under U4. Any row that disables the shutter (C13(a)) needs it in the unit that
  owns that row.

## Write perimeter (this session)
- `docs/implementation/plans/CR23_phone_sessions.md`: the Tracker line and the Review log entry.
- `docs/implementation/backlog_corrections/CR23_phone_sessions.md` (new).
- `docs/implementation/narratives/CR23_phone_sessions.md` (new).
- This handoff.

No production or test file touched, no probes (flow.md §4: no mutation regime), no commits, no archgraph (not used in
this project).
