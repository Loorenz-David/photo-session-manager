---
plan: UCg_tape_attends
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-16
actor: opus (pipeline-reviewer)
---
# Review: UCg_tape_attends, round 1

**Gate.** The plan's Tracker line read `IMPLEMENTED`. The checkpoints `9eb4b5d2` (U1), `d9234b25` (U2), `8b795e15` (U3)
and `751d2c77` (closing) are in `git log`. The gate passed.

## Verified correct
**Perimeter.** `git diff --stat 9eb4b5d2^ 751d2c77` lists exactly the 27 paths the handoff declares: nothing extra,
nothing missing.

**Checks.** Each ran once, in the plan's Review mode, one after the other, in the foreground:
| Command | Result |
|---|---|
| `cargo test -p psm-integrations --lib measuring::reconnect` | 11 passed |
| `cargo test -p psm-core mechanisms::tape` | 5 passed |
| `cargo test -p psm-testkit --test suite -- tape::` | 174 passed |
| `cd apps/desktop && npx vitest run src/features/measuring src/phone` | 67 files, 580 passed |

The implementer's closing stamp stands: workspace 4701, clippy, fmt, typecheck, npm test 2356.

**Review-mode read checks.**
- **Non-attending paths of `reconnect.rs` are unchanged.** Every change is a new method, an `if self.attending` arm or a
  `Phase::Attend` arm. `mt5_c4a`, `mt5_c4b` and `mt5_c4c` are untouched and pass.
- **Every `sequence` link call and every `disconnect` sits inside the bound.**
  - The `try_step!` macro wraps each step in `bounded(ms, …)`.
  - `disconnect` is bounded in `drop_peer` and in the Fault, Mismatch and Failed outcomes.
  - `drop_peer` takes the peer before the call, so a hung disconnect still lets the handle go (AT.5).
  - Scan, retrieve, power and forget are bounded too (L9).
- **`forget` is never called with a peer connected or with `target` set.** `ReekonTape::forget` returns early when
  `e.peer` is set and clears `target` before the link call (P1). Retry samples `connected` before `drop_peer` (L6).
- **Both `[data-status='searching']` dot selectors are present.** One is in the Mac's measuring CSS, one in the phone's.
- **`BtleplugLink` matches §7.3.** It calls `retrieve_peripherals(RetrievePeripheralsOptions { identifiers: None,
  services: Some(services) })`, adds each retrieved peer to the peers map, and uses `adapter_state()` and
  `clear_peripherals()`, then empties the peers and notifications maps.
- **No test creates a btleplug `Manager`.**

**Rows.** For each row I read the production code that makes it true and then its test. Each test observes the row's
outcome at the row's boundary, with exact values, and would fail on a wrong outcome.
- **C1(a)–(h): the policy** (the `trace` helper, exact action lists).
  - `enter_attend` resets k and drops a pending attempt (L10), then pushes `Retrieve`, `Searching` and `StartScan`
    (unless already scanning).
  - `set_attending(true)` from a fast phase still scanning adds no second scan (C1(d)).
  - Retries come at 0/1/3/7/15/23/31/39 s, then every 8 s to 300 s. The test reads `wants_scan()` at every wait, and the
    status assertions exclude away, not_found and connect_failed.
  - `attend(false)` gives the slow phase anchored at `now`, with the status chosen by `ever_seen`, and the next scan at
    +60 s.
  - C1(h) is `mt5_c4a` unchanged, plus `ucg_c1h`.
- **C2(a)(b):** the exact text, the wire name `searching`, and the round trip back.
- **C3–C6 (`ReekonTape` over `ScriptedLink`).**
  - The rig is plan v3's: a manual clock, the tape chosen, and a fast phase that ended unseen. The rig itself asserts
    `NotFound` and `[start_scan, stop_scan]`.
  - C3(a), C3(b), C3(c), C5(a), C5(b) and C5(d) assert the exact call lists counted from the trigger. C3(c) also proves
    that the mismatched peer stays ignored on a second run.
  - C4(a)–(c) use real `std::future::pending` hangs with a 50 ms bound, and the next attempt waits on the manual clock
    (999 ms → none, 1000 ms → one).
  - C6(a) checks that the only status over 300 s is `Searching`, with one `start_scan` and no `stop_scan`. C6(b) checks
    `stop_scan`, then `NotFound`, then one 10 s scan at exactly +60 s.
- **C7 (runtime).**
  - `follow_runs` runs after every `with_ctx` action, even one that fails, and in `wake`.
  - Opening a run gives `Attend(true)` and the hold "Measuring with the tape". Done gives `Attend(false)` and a release.
  - A rearm through `mt1_c5f`'s route, followed by a phone joining, calls nothing and keeps one hold.
  - Health is set only for `NeedsAction` (C7(d), with `Searching` fed through the fake).
- **C8(a)(b):** the Mac menu and the phone drawer show the exact text with `data-status="searching"`, and the ⋯ button
  carries no needs-action mark.

**Re-derivations.** `mt5_c6b` changed `Reconnecting` → `Searching` and `[start_scan]` → `[retrieve, start_scan]`.
`mt5_c6c` changed `[start_scan]` → `[power, forget, start_scan]`. Both are exactly as declared, and no other `mt5_*`
test changed. `mt5_c6b` landing in U3 is disclosed and correct (its outcome needs AW).

**Assumptions 1–10.**
- None contradicts 10I §14–15 or contracts AT and AW.
- 1 and 8 are delegated choices (P2; L9–L15).
- 2, 3, 5, 9 and 10 read AT.1, AT.6 and AW literally.
- 4 (`ignored` not cleared on `attend(true)`) and 7 (Retry and `PoweredOn` still emit `Reconnecting` first) are the
  smallest options. They are in the narrative.

**Hard constraints H1–H8 hold.**
- No platform writes, no RAW or pixel work, no UI automation.
- Core gains only the generic `TapeStatus::Searching` and `TapePort::attend`, with no Bluetooth concept in core (H7).
- The Tauri change is one DTO variant (H8).
- No live services in tests.

**Guide.** The rows in `01`–`04` were updated as the plan lists them.

## Findings
None blocking (B1–B4). No should-fix.

## Notes written to backlog
In `docs/implementation/backlog_uc_review/UCg_tape_attends.md`, with a summary line in `docs/implementation/backlog.md`:
- **N1.** Retry, or Bluetooth coming back during a run, emits `Reconnecting` then `Searching` in one step, which may
  flash on screen. → owner's hardware check, step 3.
- **N2.** The system is asked for an already-connected tape only when the attend phase begins. → hardware check, step 4.
- **N3.** The closing full suite ran detached (flow §4A). This is a process note for the orchestrator.

**Carry-forward.** N1 and N2 go to the owner's hardware check (10I §16), the narrative's steps 3 and 4. N3 goes to the
orchestrator (flow §4A).

**Lessons for the plans.** None new. Plan v3's rig, counting origins and P1 wording made every row decidable.

**Probe declaration.** No production file was edited, and no file was touched by a probe. The review created or changed
only these files:
- the plan's Tracker line and its Review log entry;
- `docs/implementation/backlog.md` (one line);
- `docs/implementation/backlog_uc_review/UCg_tape_attends.md` (new);
- `docs/implementation/narratives/UCg_tape_attends.md` (new);
- this handoff.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
