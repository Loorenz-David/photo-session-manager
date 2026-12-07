---
plan: CR13_instant_actions
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-01
actor: opus (pipeline-reviewer, Claude Opus 5.5)
---
# CR13 — Instant actions: review r1

**Gate.** Passed. The Tracker line read `IMPLEMENTED`. Checkpoints `8de3cfee` (U1), `75744e51` (U2), `000a1fa4` (U3)
and the close commit `62c9b05d` are in `git log`. The working tree was clean at the start.

**Perimeter.** `git show --stat` of each unit shows exactly the paths the handoff declares for that unit. The handoff
discloses the additions beyond the plan's Files lists, each with its clause: `lv2_phone_http.rs` (`hello.boot`),
`socket.ts` (`get open()`), `cr12_sync.test.tsx` (type only), and four earlier phone tests. Nothing is undeclared.

## Verified correct
- **Checks (Review mode, run once each, in the foreground, one cargo command at a time).**
  - `cargo test -p psm-testkit --test suite -- cr13_requests:: cr13_prediction_cases::`: 9/9. C4 is green without
    `PSM_WRITE_CASES`.
  - `cd apps/desktop && npx vitest run src/phone`: 35 files, 384/384.
  - `npm run typecheck`: clean.
  - The implementer's closing-gate stamp stands, because the tree since `000a1fa4` changed only in docs. It covers the
    suite (1834), clippy, fmt, the sidecar, the build, and `npm test` (1493).
- **RQ1–RQ5 (Mac).**
  - `routes.rs::action` takes the phone's turn in the async handler, before the blocking call. The turn is a fair
    `tokio::sync::Mutex` per token, so arrival order holds. Inside the turn it recalls, runs and stores, and it releases
    the guard only after the response is built.
  - A remembered id answers its stored result fields, with `rev` and `session` read now (`with_session`), or its stored
    refusal.
  - A bad header gives `400 invalid_value` before the action runs, and nothing is stored.
  - The memory is kept per verified pairing: entries live for `600 000 ms` on the App's clock, and 64 are kept.
  - All 8 action routes go through `action`; `/focus` does not. `boot` is 8 `getrandom` bytes written as 16 hex
    characters. The log tail is `request=<id>|- repeat=<bool>`.
- **PL2 (`predict.ts`).**
  - Each branch matches §5 PL2's table and cites its Mac rule. `taken` counts `incoming`, `nextUntaken` wraps, and
    `settleCurrent` moves a current shot that is taken or gone, then recounts.
  - Checked by reading: re-applying an action that the Mac's view already holds is a no-op or a skipped refusal for
    every kind. So a read that overtakes an answer makes nothing jump. The one small exception is the composition
    revision (note 4).
  - The 25 recorded cases cover every row of the table (summary checked: refusals `shot_filled` ×2 incl. on-its-way,
    `no_template`, `not_in_template` ×2, `invalid_value`, `frame_unknown`, `session_changed`).
- **PL1 (`state.ts`).** One layer. `view = shownOf(mac, pending)` is computed only in `withPending`, which runs for
  `view` and `pending-*` and never per frame. PH9.5a's `Chain`, `arranged` and `shownNow` are gone. Every reader reads
  `state.view`. "Nothing lifts" reads `pending.length > 0`.
- **PL4–PL5 (`PhoneApp.tsx`).**
  - Ids are `<8 base-36>-<n>`. One action is in flight at a time, and each is predicted again on the view without it
    before it is sent.
  - (a) An answered action leaves at `macRev ≥ answered_rev`, or at the next view without `rev`.
  - (b) A refused action leaves through `dropWithDependants`, with its notice and one read; `session_changed` drops all
    of that session's actions.
  - (c) A rejection that is not an `ApiError` keeps the action shown, unsent. It is sent again with the same id 1 s
    later if the socket is open, or at the next open whose `hello.boot` matches.
  - (d) 8 s after the first send without an answer, the action leaves with its dependants: one read, no notice.
  - (e) Another `boot` drops every unanswered action.
- **§6 v8 notices.** `refusalNotice` matches the table exactly. C12(c) checks every code, an unknown code, and a 500
  without a body.
- **Rows → tests.** All 37 rows have a test that observes the row's outcome at its boundary and would fail on a wrong
  one. These were checked by reading the code each test exercises:
  - C1(b) and C1(f) move the current shot to Free first, so "not done" can be told apart from "done".
  - C1(c) runs after a retake made A current, so a shared id would answer with A, not B.
  - C1(e) would fail if 65 ids were kept.
  - C12(b)'s toast ("That move is not possible") tells dependant-dropping apart from the send-time re-prediction,
    which would show "That shot already has a photo".
  - C11(b) starts from a framing that is not the default (`composed45Session`), so a Reset that does nothing would fail.
  - C14(a) advances only 500 ms before the open, so the resend comes from the open, not from the 1 s timer.
- **Changed earlier tests.** The plan's three changed as listed (`lv10_c14d`, `lv10_c15b`, `lv8_c15c`). The four extra
  changes (`lv8_c6a`, `lv8_c15e`, `lv9_c8e`, `lv9_c9c`) each follow from PL1 or PL4, which is the clause the handoff
  names (note 2).
- **H1–H8.** All hold.
  - H1: no external write.
  - H2: no file touched.
  - H4: strengthened by RQ.
  - H3, H5: no pixel work, no automation of other apps.
  - H7: core unchanged.
  - H8: the rules stay the Mac's. The phone only predicts, and the suite-written case file pins the prediction to the
    Mac.
  - No live service is used in the suite. No secrets.
- **Assumptions 1–11.** None contradicts 10J LV-D23 or §5 RQ/PL. They go to the owner in plain words in the narrative.
- **Guide (flow §7A).** These guide files are updated: `01_product`, `02_architecture` (§The phone server: request ids,
  `boot`, the pending layer, the queue, the ends), `03_rules_and_principles`, `04_change_impact` (three rows),
  `05_working` (the log fields, rewriting the case file).

## Findings
None blocking (B1–B4: none).

## Notes written to backlog
Written to `docs/implementation/backlog_corrections/CR13_instant_actions.md`. That is the file the plan's Review mode
names for this track; the prompt's generic `backlog.md` is the main track's file.
1. Case 23 `compose_reset` starts from the default framing. That case alone cannot catch a Reset prediction that does
   nothing; C11(b) covers it at the phone. Plan lesson: a parity case should start from a state that the action
   changes.
2. The plan's "Earlier tests expected to change" missed four tests that PL1 and PL4 imply (plan lesson).
3. The inputs of C12(b) (a drag while pending) and C13(b) (a message during an action starts a read) contradict PL1
   and SY3 (2). The tests use equivalent inputs and prove the rows' outcomes (plan lesson).
4. A composition save re-applied over a Mac view that already holds it shows a revision one too high. This needs a
   narrow race (a read overtakes the save, then Reframe is reopened before the answer). The cost is one harmless
   "Framing changed" notice.
5. `/capture` holds the pairing's turn for the provider's capture call, as RQ1/RQ3 say. An action queued behind it
   waits that long on the Mac. Route: CR14.

**Carry-forward.** Notes 1, 4 → the next phase that touches `predict.ts` or the case file. Note 5 → CR14. Notes 2, 3 →
coordinator (planning checklist).

**Lessons for the plans.** Check each row's input against the plan's own state rules (PL1's "nothing lifts", SY3 (2))
before writing it. Give each parity case a `before` that the action actually changes. List the earlier tests that read
a changed shared reader (the Preview's kicker) or a changed sending order.

**Probe declaration.** No production or test file was edited, even temporarily. No database or state side effects.
Files written by this review are the plan's Tracker line and Review log entry, this handoff, the backlog notes file and
the narrative `docs/implementation/narratives/CR13_instant_actions.md`.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
