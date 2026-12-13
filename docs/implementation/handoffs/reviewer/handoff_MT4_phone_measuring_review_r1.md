---
plan: MT4_phone_measuring
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-12
actor: opus
---
# Review — MT4_phone_measuring, round 1

**Verdict: APPROVED_WITH_NOTES.** The phone's Fill item properties page measures as the plan and book 10I say. All 25
rows are proven at their boundaries, and the closing gate is green on the reviewer's run. No blocking finding. There
are 6 notes in `docs/implementation/backlog_tape/MT4_phone_measuring.md`.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Gate
- Tracker line read `IMPLEMENTED 2026-12-12 (opus, implement r1)`. Checkpoints `4764ebe6` (U1), `fd63c826` (U2) and
  `441f8c20` (closing) are in `git log`. Intention RATIFIED. The gate passed.

## Verified correct
- **Perimeter.** `git diff --stat 4764ebe6^ fd63c826` lists 21 paths. They are exactly the handoff's declared files
  for U1 and U2. The closing checkpoint holds only the plan (tracker and Review log) and the handoff. No Rust file, no
  binding, no tool state. The declared deviations are all present and justified:
  - `lib/measuring/words.ts` gains `phoneDoneNote` (the §4.9 text).
  - `phone/__tests__/mt4_helpers.ts` is a test helper used by all three test files.
  - The pinned `PHONE_CLASSES` lists in `cr30_read_guard.test.ts` gained the new exports (the plan's declared addition).
  - `useNotice` is imported from MT2, shared rather than copied.
- **Checks, run once by the reviewer** on code tree `fd63c826` (clean; HEAD `a125e9b8` adds only the prompt):
  `cd apps/desktop && npm run build` exited 0 (the usual chunk-size warning) · `npm run typecheck` exited 0 ·
  `npm test` passed 320 files / 2283 tests.
- **Rows.** Each row's test drives the real `api.ts` and `socket.ts` against `FakeMac`/`FakeSocket`, observes the row's
  outcome, and would fail on a wrong one. Production code read for each row:
  - C1(a): the exact `open` body `{session_id: 12}`, a request id, and exactly one Properties GET; the page shows.
  - C1(b): the exact `leave` body; the item drawer is back at `translateY(0%)`.
  - C1(c): on `done` the page closes and the item drawer goes too (`105%`, the photos). On `session_switched` the page
    closes. The production routing is `closed.run_id === joined && why === 'done'`.
  - C1(d): no request after the tap; the old empty container shows.
  - C2(a): the drawer content, the dot's status, `82%`, Close menu.
  - C2(a): the battery is hidden at `null`.
  - C2(b): reconnect is sent once, with an id.
  - C2(c): a socket `tape` message sets the needs-action mark and the status text.
  - C3(a): fields drawn by kind (select, Yes / No select, − / + with their aria labels, decimal with `cm`; the fixture
    step key `top_width` matches).
  - C3(b): exact bodies `shape = round`, then `extensions = 3`, with distinct request ids; − at 0 sends nothing (the
    button is disabled).
  - C3(c): the exact `item_type` body. C3(d): continue.
  - C4(a): header text and monospace. C4(b): `back` is sent, no `leave`, and the page stays.
  - C5(a): shows 20 → 20 → 21. `keepMeasuring` drops a `rev` that is lower or equal.
  - C5(b): after drop and accept, one GET each, and the new answers are shown.
  - C5(c): `1` / `12` / `121` at 60 ms steps. The notice shows once, in the value's slot, is gone after 1.6 s, and the
    same id shows nothing again.
  - C6(a): the exact URL with `pair=`, one lines GET, and `data-zoom` equal to `zoomTo(line 9)`. Line 8 would differ.
  - C6(b): the image is gone after its `error` and `Front` stays (see N6).
  - C6(c): `2 of 4`, the name, `60 cm`; the full row and list order with `—`; the exact choose bodies, including
    `entry: 2`.
  - C7(a): an `inputmode=decimal` input with focus; `45,5` is sent as typed.
  - C7(b): a 400 `invalid_number` keeps the text and shows the message for 1.6 s.
  - C7(c): `How many extensions?`, 2 → 4, nothing at 799 ms, exactly one count of 4 at 800 ms.
  - C8(a): both notes. C8(b): the `done` body; the closing answer sends the page to the photos.
  - C8(c): in every phase, no forbidden button and the card holds only its allowed parts.
- **Over-engineering test.** No test asserts internals, call counts or query text. Assertions are requests, bodies,
  request ids and what shows. `data-zoom` is the zoom the stage applies, compared with the shared `zoomTo`.
- **Layout** (not a criterion; checked by reading `measuring.css` against `10I_measuring_phone.dc.html`): it matches.
  Page 390 wide, header icons 44, stage 358 square with radius 20 and `#f5f5f3`, card radius 18, name 26, value 40,
  rows 54, Done and Continue as 52 px pills, selects and fields 52 px at 17 px, − / + 56 px, bottom gradient, drawer
  from the bottom.
- **Assumptions 1–12** were read against 10I §The phone, §The design, MC-MT6 (views, closing reasons, `done` → photos),
  MC-MT11 (highest `rev`, reads at open and at each reopen, D31 prediction) and MC-MT12 (drawn by kind, cm on a guide
  length, empty allowed). None contradicts the intention. Each is in the narrative in plain words.
- **H1–H8** hold: the change is UI only, writes nothing outside the app, and contains no business logic beyond the
  screen's own timing. **Secrets**: the drawing URL carries the pairing token as `?pair=`, as the phone's other image
  URLs already do. **No live services** in tests.
- **Guide** 02/04/05 updated for the page, its keys and how to try it. Accurate against the code.

## Findings
None blocking.

## Notes written to backlog
`docs/implementation/backlog_tape/MT4_phone_measuring.md`:
- **N1** — a run's lingering notice flashes once when the page opens mid-run (shared `useNotice`; the Mac popup does the
  same).
- **N2** — half-typed text on the card is lost if a tape press moves the card meanwhile.
- **N3** — measuring actions are not resent after a lost answer (visible toast; Assumption 3).
- **N4** — MT3 N2 is still open: the lines of a removed illustration, a Rust-side fix.
- **N5** — `master_plan_tape.md` §3 says "cr30 … unchanged", which contradicts its pinned lists (fold-back for the
  orchestrator).
- **N6** — C6(b)'s `FakeMac` 404 answer is never requested (jsdom); the row still discriminates.

## Lessons for the plans
- A screen milestone's "read guard stays green unchanged" cannot hold while the guard test pins its lists. Word it as
  "the pinned lists gain the new exports" (N5).
- Rows whose outcome is a browser image load (C6(b)) can only be observed from the `<img>` `error` event in jsdom. Say
  so in the row so the fake answer is not read as end-to-end.

## Write perimeter (this session)
- `docs/implementation/plans/MT4_phone_measuring.md` (Tracker line, Review log entry)
- `docs/implementation/backlog_tape/MT4_phone_measuring.md` (new)
- `docs/implementation/narratives/MT4_phone_measuring.md` (rewritten)
- this handoff
- `/tmp/mt4_review_npmtest.log` (the test run's output, outside the repo)

No production or test file touched, no probe applied, no commit made. `npm run build` rewrote the ignored build
output in `apps/desktop/dist` as every build does.
