---
plan: MT3_phone_api
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-12
actor: opus
---
# MT3_phone_api — review r1

**Verdict: CHANGES_REQUESTED.** One blocking finding (B1-1, route: production). When the session's drawing of a view
exists but has no picture (it failed), the phone's drawing route answers 500 `internal`. The plan says it should serve
the view's kept reference drawing, or 404 `not_found` when there is none. The Mac popup shows the reference in the same
case. Everything else holds:
- the perimeter matches the declaration;
- the phase tests, the touched suites, clippy, fmt and typecheck are green;
- each of the 25 rows has a test at the phone boundary that fails on a wrong outcome;
- H1–H8 hold;
- no assumption contradicts 10I.

Eight non-blocking notes are in `docs/implementation/backlog_tape/MT3_phone_api.md`.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Gate
- Tracker line read `IMPLEMENTED 2026-12-12 (codex)`. Checkpoints `9b3cfb97` (U1), `e2c6e3a8` (U2) and `d4286657`
  (closing repair + handoff) exist in `git log`.
- The implementer's BLOCKED state was a sandbox artefact (`/bin/ps` denied; the Vision model could not load). The
  orchestrator ran the full closing gate outside the sandbox at `1e3ea5f0`: fmt PASS, `cargo test --workspace` 4 547
  passed, 0 failed. `1e3ea5f0`…HEAD (`00f52124`) changes only pipeline docs, so that stamp is for the tree I reviewed and
  stands.

## Verified correct
**Perimeter.** `git diff --stat 9b3cfb97^ d4286657`: 18 paths, the same as the handoff's Files changed.
- U1: desktop `lib.rs`, core `services/measuring.rs`, phone `{measuring, mod, routes, server, wire, ws}.rs`, tape
  `{mod, mt3_phone}.rs`.
- U2: the same core and phone files, plus `docs/guide/{02,04,05}`.
- Closing repair: the three exact-feature-list tests `cr23_session_actions`, `cr24_phone_start` and `lv2_phone_http`.
  Each is a one-line append of `"measuring"`, a declared addition.
- Plan tracker and Review log; implementer handoff.

`measuring/mod.rs` did not change because the grace lives in the core service (a delegated choice). Nothing is extra
and nothing is missing.

**Checks** (reviewer run, HEAD `00f52124`, clean tree; one cargo command at a time):
| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite -- tape::mt3_phone::` | 25 passed |
| `cargo test -p psm-testkit --test suite -- cr23_session_actions:: cr24_phone_start:: lv2_phone_http:: lv3_ tape::` | 186 passed |
| `cargo test -p psm-core --lib services::measuring` | 1 passed (grace mechanism) |
| `cargo clippy --workspace --all-targets -- -D warnings` | green |
| `cargo fmt --all -- --check` | green (the implementer's lost fmt result is now settled) |
| `cd apps/desktop && npm run typecheck` | green |

**Rows.** For each row I read the production code, then its test.
- **C1(a)–(c).** `get` and `tape` serve `snapshot()` and `tape_state()` themselves through `api` (paired token). The tests
  compare the whole JSON with the runtime's value. A missing token gives 401 `pairing_unknown` from `api`'s `verify`.
- **C2(a)–(c).** `open` goes through `action_by`, so it gets the activity signal `PhoneAction` (MT1A hook) and request
  ids. It then calls `rt.open(View::Phone(pairing))` and `WorkService::target(Some(s), Cause::Phone)`. `attach` refuses
  a session that is not active (`session_changed`) and an Unassigned session (`nothing_to_measure`) before it arms
  anything; the test asserts that no run is armed. The views are exact (`{mac: true, phones: [pairing]}`). Leave, then
  the Mac's close, gives `views_left`.
- **C3(a)–(c).** `AppEventsBridge` maps `MeasuringChanged` and `TapeChanged` to `{"type": …, …whole}` messages. The
  test strips `type` and compares the rest with the runtime's snapshot, with the same `rev`. The tape message carries
  `reconnecting` / `Reconnecting…`. The socket `hello` now carries `features`, and it ends with `measuring`.
- **C4(a).** GET reads the holder's current snapshot after a press, a choose and a typed value. It equals the latest
  snapshot, with `depth = "45.5"`. The test skips the socket close and reopen (N7); GET does not depend on the socket.
- **C5(a)–(d).** Core `MeasuringService`:
  - keeps a per-pairing count of open sockets (`socket_counts`) and, per run, `(count, gone_since)`;
  - `next_deadline` includes `gone + 60 000`;
  - `advance` detaches the pairings whose deadline has passed and closes the run with `views_left` when no view is left;
  - a socket opened again clears `gone`;
  - `attach` with zero sockets starts the grace at once (Assumption, consistent with MC-MT6).
  The tests run on the `ManualClock` with `wake()` and wait for the server to see the socket close. They check exact
  59 999 / +1 boundaries, a reopen at +30 000, a Mac view kept with exactly one new `MeasuringChanged`, and
  `close_pairing` followed by detach.
- **C6(a)–(d).** Each verb's route calls the same `MeasuringRuntime` method as the Mac command, inside `action_by`.
  - (a): the test observes `depth = "45.5"`, the count's history step, and `closed.why = done`. It checks each answer
    only as an object (N7).
  - (b): 400 `invalid_number`; the snapshot is unchanged and nothing is stored.
  - (c): 409 `run_changed`; the snapshot is unchanged and nothing is stored.
  - (d): `first == second` discriminates. A second write would bump `last_write.rev` and the session feed's `rev` in the
    answer. One `Type Depth` step, `depth = "88"`.
- **C7(a)–(c).**
  - (a): properties equal `runtime.properties(s)`, which is what `measuring_properties` returns.
  - (b): `extensions` stored, with history `Edit Extension count`. The `price` field is refused with 400
    `invalid_value`. The item type is set on an untyped item through a new run.
  - (c): the answer is exactly `{}`, because `action_by` skips `with_session` for this route (N5), and
    `FakeTape::calls()` ends with `Reconnect`.
- **C8(a)–(d).** `lines` returns points from `points_get` of the view's card, keeping only lines with both ends. It
  answers `[]` with no illustrator, no run or no card. `drawing` serves `render(id, Some(line), false)` with the
  content type from the file's extension. It falls back to `reference_render` for a removed card (Assumption), answers
  404 for a view with neither, and 409 `run_changed` with no run. The tests compare bytes and the MIME type with the
  illustrator's own output.

**Assumptions** (none contradicts 10I):
- The grace lives in the core service on its injected clock (delegated).
- A phone view opened with no live socket starts its 60 s at once. MC-MT6 says "no open socket for 60 s".
- Log kinds are `measuring.<verb>` (delegated).
- Properties GET does not require the active session (delegated).
- A removed session drawing falls back to the kept reference. This is a sensible reading of §4.6, but see N2 for
  `lines`.

**Hard constraints.**
- H1: phone writes go through the same local attribute path as the Mac; nothing reaches Shopify.
- H2, H3: no RAW is touched and no new pixel work is done; the route serves the illustrator's existing renders.
- H4: request ids are replayed through the existing RQ memory.
- H5, H6: not touched.
- H7: core gained only per-pairing counts on the existing `View::Phone`.
- H8: routes call `MeasuringRuntime`. The drawing-choice logic sits in the route (N1), the same as the plan's §4.6
  places it; it is not a violation.
- No live services in tests, no secrets.

**Guide.** `02_architecture`, `04_change_impact` and `05_working` each gained the MT3 paragraph that the plan's Guide
files list.

## Findings

### B1-1 · Drawing route answers 500 for a view whose session drawing has no picture (route: production)
- **What is wrong.** `phone/measuring.rs` `drawing` takes the card's `illustration_id` whenever it is set and the state
  is not `removed`, then calls `api.render(id, …)?`. An illustration row in state `failed` has `drawing_id = None`
  (`research/src/illustrator/run.rs` creates it that way), so `illustration_render` returns
  `IllustrationActionRefused`. `wire::error_code` maps that to 500 `internal`. The route never reaches
  `reference_render`.
- **How it was confirmed.** A temporary test in `mt3_phone.rs` built `artwork()` with no cutout and a faulted image
  call, which gives card state `failed` with `illustration_id = Some(1)`. Then
  `GET /measuring/drawing?view_id=<v>&line_id=<l>` answered
  `500 {"error":{"code":"internal",…}}`. With no kept reference the plan's answer is 404 `not_found`; with one, the
  reference's bytes. The temporary test was reverted and the file checksum-verified byte-identical.
- **Authority.**
  - `master_plan_tape.md` §4.6, the `GET /measuring/drawing` row: "the run session's illustration of that view (…
    `render`…), else the view's kept reference drawing (`reference_render`); … none … → 404 `not_found`".
  - §6: "the session's drawing … without one, the view's kept reference drawing".
  - 10I §The phone: the two screens show the same step. The Mac popup (`StepDrawing.tsx`) falls back to the reference
    on any render failure.
  - The phone page of MT4 consumes this route.
- **Correction.** Serve the kept reference whenever the session's illustration has no drawable picture: fall back to
  `reference_render` when `render` refuses, as the Mac does. A view with neither then still gets 404 `not_found`. Add
  this input to C8(c)'s test, for example a failed illustration with no reference → 404 and, if the fixture allows, a
  failed one with a kept reference → the reference bytes.
- **Files the fix may touch.** `crates/integrations/src/phone/measuring.rs`,
  `crates/testkit/tests/suite/tape/mt3_phone.rs`. Optionally, in the same function, give `lines` the same card choice
  (N2).

## Notes written to backlog
`docs/implementation/backlog_tape/MT3_phone_api.md` (plan: reviewer notes go there), N1–N8:
- N1: the drawing choice is coded twice (Mac TS, phone Rust).
- N2: `lines` ignores the `removed` state and the Mac shows a removed drawing.
- N3: socket counts can drift (startup window, ignored error).
- N4: the run lock and store reads run on the async socket task.
- N5: `action_by` string-matches the reconnect route.
- N6: a missing query parameter answers 400 before auth.
- N7: the C4(a) and C6(a) tests take shortcuts on their inputs.
- N8: an unset runtime answers `run_changed`.

## Lessons for the plans
- A route that "falls back" should name the fallback's trigger as an input row. C8(c) said "no illustration", and the
  implementer read that as removed. The case that fails in practice (an illustration that exists without a picture)
  had no row.
- When a Mac screen and a phone route must make the same choice, the plan should name one shared function (N1). Two
  implementations drifted within one milestone.

## Probe declaration
- One temporary edit, to `crates/testkit/tests/suite/tape/mt3_phone.rs` only: an `artwork_failed()` copy and a
  `zz_probe_failed_illustration_drawing` test. It was reverted with `git checkout`, and `shasum -c` against the
  pre-probe checksum `1facb675…` gave OK.
- No production file was edited. The only side effects are test build artefacts in the target directory; no app data
  was touched.

## Write perimeter of this session
- `docs/implementation/handoffs/reviewer/handoff_MT3_phone_api_review_r1.md` (new)
- `docs/implementation/backlog_tape/MT3_phone_api.md` (new)
- `docs/implementation/plans/MT3_phone_api.md` (Tracker line and Review log entry only)
