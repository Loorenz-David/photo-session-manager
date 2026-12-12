---
phase: MT3_phone_api
title: The phone's measuring API — the snapshot and tape state over GET and the socket, phone views with the 60-second rule, every measuring action from the phone with request ids and run_changed refusals, the phone's Properties, the drawing and its lines for the phone, the hello feature
difficulty: normal
projection: no
depends_on: [MT2_mac_measuring]
blocked_on: none
---
# MT3 — The phone's measuring API (book `10I` §The phone, MC-MT6, MC-MT11, MC-MT12; `10J` RQ, SY)

**Tracker:** APPROVED 2026-12-12 (opus) — re-review r2: APPROVED_WITH_NOTES. B1-1 resolved (a failed session drawing falls back to the kept reference, else 404); 25/25 rows hold; 9 backlog notes.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of `plans/MT2_mac_measuring.md`.)

## Goal
`master_plan_tape.md` §4.4 (`phone/measuring.rs`, `set_measuring`, socket counting), §4.6 (routes, answers, messages,
feature). Nothing new on screen; MT4 builds the phone page on these routes.
**Not here:** the phone screens (MT4); any change to the run's semantics (MT1 owns them: a phone action calls the same
`MeasuringRuntime` method the Mac command calls).
**MT1A hook** (09D MC-MG9 §1 (d), D41): `POST /measuring/open` is a phone action on the run's session: it goes through the
phone's `action` wrapper (which sends the activity signal, `ActivitySource::PhoneAction`) and reports the session as the
phone's target the way the phone's `open` does (`WorkService::target(Some(session), Cause::Phone)`).

## How to work this plan (flow.md §10, master_plan_tape.md §3)
One runner phase of 2 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `MT3·C<n>(<row>)`. Tests named after their row (`mt3_c5a_phone_gone_60s`).
- **Open details:** book `10I` §The phone, MC-MT6, MC-MT11, MC-MT12; `master_plan_live.md` §5 PH, SY;
  `master_plan_corrections.md` §5 RQ; `master_plan_tape.md` §4.4, §4.6; then the smallest option. Record each under
  **Assumptions**.
- **Test home:** `crates/testkit/tests/suite/tape/mt3_phone.rs` (new; its `mod` line in `tape/mod.rs`). Harness:
  `TestTape::start(&a)` (MT1) and `TestPhone::start(&a)` with `phone.server.set_measuring(t.runtime.clone())`, paired by
  `phone.pair(&a)`; HTTP and WebSocket as the existing phone suites do (`lv3_*.rs`, `cr24_phone_start.rs`). The 60 s
  rule runs on `a.clock` with `t.wake()`; a socket "closes" by dropping the test's socket and waiting for the server to
  see it (as `lv3_server_carry.rs` waits), never by sleeping 60 real seconds.
- §3's Perimeter rule applies. **Declared additions:** a test asserting the exact `FEATURES` array or the
  `hello.features` list gains `"measuring"` (last); a test asserting the exact phone route list gains §4.6's routes.
- **Reviewer notes** go to `docs/implementation/backlog_tape/MT3_phone_api.md`.
- **Implementer:** the runner default (Codex; Claude Opus when Codex is out). The plan sets no `implementer:` key.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Reads, socket messages, the feature, phone views, the 60 s rule | 5 | 14 | yes (integrations phone, measuring runtime, desktop wiring, testkit) |
| U2 | Phone actions, Properties, drawing and lines; guide | 3 | 11 | yes (integrations phone, guide) |
| **Total** | | **8** | **25** | |

---

## U1 — Reads, messages, phone views

**Files:** `crates/integrations/src/phone/measuring.rs` (new), `crates/integrations/src/phone/{mod.rs, server.rs
(`set_measuring`, the `OnceLock` in `Shared`), routes.rs (route registration), ws.rs (two messages appended;
`phone_sockets` at socket add/remove), wire.rs (`FEATURES` + `"measuring"`; `error_code` for the three new errors)}`,
`crates/integrations/src/measuring/mod.rs` (`phone_sockets`, the 60 s deadline in `next_deadline`),
`crates/core/src/services/measuring.rs` (if the per-pairing grace lives there), `apps/desktop/src-tauri/src/lib.rs`
(`run()`: `PhoneServer::set_measuring` after both start), `crates/testkit/src/phone.rs` (nothing, or a helper to open a
socket for a pairing), `crates/testkit/tests/suite/tape/{mod.rs, mt3_phone.rs}`.

**Core mechanisms:** the per-pairing grace (open-socket count; `gone_since`; detach at `gone_since + 60 000`), unit-tested
where it lives.

**Criteria**
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MT3·C1(a) | `GET /api/phone/v1/measuring` with the paired token | a run open on the Mac | 200; body equals `t.runtime.snapshot()` (same `rev`, same `run`) | MC-MT11, M-MT6 |
| MT3·C1(b) | same route, no token | — | 401 as every phone route | 10J PH |
| MT3·C1(c) | `GET /api/phone/v1/tape` | tape `connected`, battery 82 | 200; the whole tape state (`status`, `battery`, `text`) | MC-MT11 |
| MT3·C2(a) | `POST /measuring/open {session_id}` (active session) while the Mac has the run | — | 200; `measuring.run.run_id` = the Mac's; `views = {mac: true, phones: [<pairing id>]}` | MC-MT6 |
| MT3·C2(b) | `POST /measuring/leave {run_id}`; then the Mac closes too | — | after the first, `phones = []`, run open; after the Mac's close, `closed.why = views_left` | MC-MT6, M-MT7 |
| MT3·C2(c) | open with a session that is not active; with the active session Unassigned | — | 409 `session_changed`; 409 `nothing_to_measure`; no run | MC-MT6 |
| MT3·C3(a) | an open socket; a press on the Mac's run | — | the socket receives `{"type": "measuring", …}` whose fields equal the Mac's `MeasuringChanged` snapshot (same `rev`) | MC-MT11, M-MT6 |
| MT3·C3(b) | an open socket; `status(Reconnecting)` | — | the socket receives `{"type": "tape", "status": "reconnecting", …, "text": "Reconnecting…"}` | MC-MT11 |
| MT3·C3(c) | the socket's `hello` | — | `features` ends with `"measuring"` | MC-MT11 |
| MT3·C4(a) | the phone's socket closed; three Mac actions (a press, a choose, a typed value); the socket reopened | `GET /measuring` once | equals the Mac's latest snapshot (`rev` the highest emitted) | MC-MT11, M-MT6 |
| MT3·C5(a) | the phone the only view; its last socket closes | advance 59 999 + `wake()`; advance 1 + `wake()` | still open after the first; `closed.why = views_left` after the second | MC-MT6, M-MT7 |
| MT3·C5(b) | the phone the only view; socket closes; at +30 000 a socket of the same pairing opens | advance to +90 000, `wake()` | the run stays open; `phones = [pairing]` | MC-MT6 |
| MT3·C5(c) | the Mac and the phone view the run; the phone's sockets close | advance 60 000, `wake()` | `phones = []`; run open (the Mac still views it); one snapshot for the change | MC-MT6, M-MT7 |
| MT3·C5(d) | a pairing removed in Settings (its sockets closed by `close_pairing`) | advance 60 000, `wake()` | detached as C5(a) | MC-MT6 |

**Unit test commands:** `cargo test -p psm-testkit --test suite -- tape::mt3_phone::`

---

## U2 — Phone actions, Properties, drawing

**Files:** `crates/integrations/src/phone/measuring.rs`, `crates/integrations/src/phone/routes.rs`,
`crates/testkit/tests/suite/tape/mt3_phone.rs`, `docs/guide/{02_architecture.md, 04_change_impact.md, 05_working.md}`.

**Criteria**
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MT3·C6(a) | `POST /measuring/continue`, `/choose {step: 2}`, `/type {step: 1, text: "45,5"}`, `/count`, `/back`, `/done` in turn, each with its `run_id` | — | each 200 with `{measuring: snapshot}`; the same item values, history steps and snapshots as the Mac commands give for the same inputs (`depth = "45.5"`, history `Type Depth`) | MC-MT6, MC-MT7, MC-MT12 |
| MT3·C6(b) | `/type {text: "abc"}` | — | 400 `invalid_number`; nothing written | MC-MT7 |
| MT3·C6(c) | an action naming `run_id` 1 while run 2 is current | — | 409 `run_changed`; nothing changes; no snapshot | MC-MT6, M-MT6 |
| MT3·C6(d) | `/type {text: "88"}` sent twice with one `X-PSM-Request` id | — | applied once: one history step, `depth = "88"`; the second answer is the first's | MC-MT6, M-MT6, 10J RQ1 |
| MT3·C7(a) | `GET /measuring/properties?session_id=s` | — | equals the Mac command `measuring_properties(s)` | MC-MT12 |
| MT3·C7(b) | `POST /measuring/field {key: "extensions", value: 2}`; `{key: "price"}`; `/item_type {item_type: "table"}` on an item with none | — | `extensions = "2"` (history `Edit Extension count`), answer `{properties}`; `price` → 400 `invalid_value`; the item type set | MC-MT12 |
| MT3·C7(c) | `POST /tape/reconnect` | — | 200 `{}`; `FakeTape::calls()` ends with `Reconnect` | MC-MT5 |
| MT3·C8(a) | `TestApp::with_research_fakes_only()`, a session illustration of view 5 with line 9 placed (as `illustrator/id2_commands.rs` builds one); a run on that session | `GET /measuring/lines?view_id=5` | `[{line_id: 9, a: {x, y}, b: {x, y}}]` equal to `points_get`'s points | §4.6 |
| MT3·C8(b) | same | `GET /measuring/drawing?view_id=5&line_id=9` | 200, the bytes of `render(id, Some(9), false)`'s file, content type from its extension | §4.6, §6 |
| MT3·C8(c) | no illustration of view 6 but a kept reference; neither for view 7; no run | the drawing route for 6, 7; for 5 with no run | 200 with the reference render's bytes; 404 `not_found`; 409 `run_changed` | §4.6 |
| MT3·C8(d) | `TestApp::new()` (no illustrator) | `GET /measuring/lines?view_id=5` | 200 `[]` | §4.6 |

**Unit test commands:** `cargo test -p psm-testkit --test suite -- tape::mt3_phone::`

---

## Files expected to change
As each unit lists.

## Delegated choices (implementer decides; record under Assumptions)
- Where the per-pairing grace lives (core service or runtime), as long as it runs on the clock port.
- The `action_by` `kind` (log line) for the measuring actions (`measuring.<verb>`, or none).
- Whether `GET /measuring/properties` checks that `session_id` is the active session (refuse `session_changed` if so).

## Manual try-out (owner; on this Mac, about 5 minutes; nothing new on screen yet)
1. `cd ~/Desktop/Developer/Photo-Session-Manager-tape`
2. `cargo test -p psm-testkit --test suite -- tape::mt3_phone::` — every line ends `ok`.
3. Optional, with the development app of MT2 running and a phone paired: open the measuring popup on the Mac and press
   the dashed **Press tape** button; the phone's page does not change yet (MT4 builds it), but nothing breaks.

## Closing gate
`master_plan_tape.md` §7.3, once, in order.

## Guide files
`docs/guide/02_architecture.md` (the phone's measuring routes and messages; why answers nest the snapshot),
`04_change_impact.md` (a new measuring action → Mac command, phone route, `PHONE_CLASSES`), `05_working.md` (the test
stem).

## Review log
- 2026-12-12 implement r1 (codex): U1 added paired measuring and tape reads, socket messages and hello feature, phone views with the 60-second pairing grace, and desktop runtime wiring. U2 added phone measuring actions, Properties, reconnect, drawing and lines, and the guide. All 25 MT3 row tests and the grace unit test pass. Assumptions: grace lives in the core service on its injected clock; action log kinds are `measuring.<verb>`; Properties reads do not require the active session; a phone view opened without a socket begins grace; removed session illustration falls back to a kept reference. U2 also finished U1 files (`core/services/measuring.rs`, phone `routes.rs` and `ws.rs`) and made reconnect return the criterion's exact `{}`. Declared additions updated three exact hello feature-list tests. The full Rust suite failed on five CR18 process tests because `/bin/ps` was denied by the sandbox, plus three `psm-illustrate` Vision model load failures; the three feature-list failures were fixed and their files rerun green. Build, Clippy, typecheck, and UI tests pass. State BLOCKED under the shell runner's blocked-command rule; see the handoff.
- **2026-12-12 — review r1 (opus): CHANGES_REQUESTED.**
  - **Perimeter.** `9b3cfb97^..d4286657` has 18 paths, the same as the handoff's list. The three feature-list test
    edits are declared additions.
  - **Checks** (reviewer, HEAD `00f52124`): `tape::mt3_phone::` 25/25; cr23, cr24, lv2, lv3 and `tape::` 186/186;
    core grace unit 1/1; clippy, fmt and typecheck green. The orchestrator's full suite at `1e3ea5f0` (4 547/0) stands,
    since only docs changed after it.
  - **Rows.** C1–C7 and C8(a), (b), (d): each test observes its row's outcome at the phone boundary and fails on a wrong
    one. Weak spots are C4(a), which skips the socket close and reopen, and C6(a), which checks answers only as objects
    (backlog N7).
  - **Assumptions.** None contradicts 10I.
  - **Hard constraints.** H1–H8 hold.
  - **B1-1** (route: production). `phone/measuring.rs` `drawing` calls `render` for any card with an `illustration_id`
    that is not `removed`. A `failed` illustration has no drawing, so `render` refuses and the route answers 500
    `internal`. A reviewer probe confirmed it (temporary test, reverted). Per §4.6 and §6 it must serve the kept
    reference, or 404 `not_found` when there is none. The Mac's `StepDrawing` already does this.
    - Fix: fall back to `reference_render` when `render` refuses, and add the input to C8(c)'s test.
    - Files: `phone/measuring.rs`, `tape/mt3_phone.rs`.
  - **Notes N1–N8** in `backlog_tape/MT3_phone_api.md`:
    - the drawing choice is coded twice, Mac and phone;
    - `lines` ignores `removed`, and the Mac shows a removed drawing;
    - socket counts can drift;
    - blocking work runs on the socket task;
    - the reconnect route is string-matched in `action_by`;
    - a missing query parameter answers 400 before auth;
    - two tests take shortcuts on their inputs;
    - an unset runtime answers `run_changed`.
- **2026-12-12 — fix r2 (codex):** B1-1 is corrected in the phone drawing route: an
  `IllustrationActionRefused` from the session illustration now falls back to the kept reference, with
  the reference lookup preserving 404 `not_found` when none exists. C8(c) now covers a failed
  illustration without a reference, alongside the existing removed illustration with a kept reference.
  The MT3 behavior tests pass (25/25), as do build, clippy, fmt and typecheck. The plan's full Rust
  gate is blocked by sandbox-denied `/bin/ps` calls (five CR18 process tests), three Vision/ANE model
  load failures, and one unrelated LV2 socket timeout; `npm test` also has one unrelated split-grid
  stage-bar failure. Tracker remains `CHANGES_REQUESTED` pending a green closing gate and review.
  Details: `handoffs/implementer/handoff_MT3_phone_api_fix_r2.md`.
- **2026-12-12 — re-review r2 (opus): APPROVED_WITH_NOTES.**
  - **Gate.** The tracker read `CHANGES_REQUESTED`: the fix's gate was red only in the sandbox. The orchestrator's
    out-of-sandbox gate at `1891da32` was green (4 547/0; npm 2 255), and it set the fix handoff to DONE. Taken as met.
  - **Perimeter.** `1891da32` touches `phone/measuring.rs`, `tape/mt3_phone.rs`, this Review log and the fix handoff:
    exactly B1-1's allowance. `..HEAD` adds pipeline files only.
  - **B1-1 resolved.**
    - `drawing` now falls back to `reference_render` when `render` refuses (`IllustrationActionRefused`, the case with no
      drawing row). Other errors pass through.
    - C8(c) gained a failed illustration with no reference. It asserts 404 `not_found`, which the r1 code answered 500,
      so the test discriminates.
    - Not taken: the optional "failed + kept reference" test (same call as the proven `else` branch) and N2.
  - **Checks** (HEAD `295872d3`, clean): `tape::mt3_phone::` 25/25; `psm-integrations --lib` 173/173; clippy, fmt and
    typecheck green.
  - **Triage.** Nothing blocking remains.
  - **Note N9** (backlog): the phone falls back only on "no picture", while the Mac falls back on any render failure. A
    missing drawing file still gives 500 on the phone. Destination: N1.
