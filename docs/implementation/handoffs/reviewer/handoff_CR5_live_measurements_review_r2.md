---
plan: CR5_live_measurements
role: review
round: 2
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-11-29
actor: opus (pipeline-reviewer, Opus 5.5)
---
# Re-review: CR5 live measurements and no help texts, round 2

**Verdict: APPROVED_WITH_NOTES.**
- The single r1 blocking finding, CR5-R1-F1, is resolved as the correction asked.
- The fix stayed inside its allowed files. Every check is green.
- No blocking item remains, so the triage has no MUST and nothing to drop.
- The "notes" in the verdict are the two r1 notes. They were already in the CR5 backlog file and nothing new was added.
- Tracker → `APPROVED`. The narrative is written.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Review history
- **r1 settled** (not re-verified here): the perimeter of U1 and U2, rows C1–C6, C7(a) and C7(c)–(e), C8 and C9,
  Invariant LM, H1–H8, the guide, and the assumptions.
- **r1 left open:** only CR5-R1-F1. This is a phone-side reconnect entry that a failed retry overwrites.
- **This round:** the fix seam (`socket.ts` `connect`/`onclose`) and its test, at full depth.

## Gate
- The Tracker line read `IMPLEMENTED (2026-11-29, opus) — fix 1: …`.
- The fix checkpoint `353a6211` is in `git log`.
- The working tree was clean at the start (HEAD `ba42d067`).

## Perimeter check
- `git show --stat 353a6211` lists 3 paths:
  - `apps/desktop/src/phone/socket.ts` (+6/−2): allowed.
  - `apps/desktop/src/phone/__tests__/cr5_client_stats.test.tsx` (+20): allowed.
  - `docs/implementation/plans/CR5_live_measurements.md`: the Tracker line and the fix Review log entry. This is the
    standing session bookkeeping.
- `stats.ts` was allowed and is unchanged. No guide file changed. None was needed, since no guide sentence describes a
  failed attempt.
- `git diff 353a6211 ba42d067 --stat` lists only the runner's fix handoff and the r2 prompt.
- **Result: clean.** Nothing changed outside the finding's list.

## Checks
Run once, one command at a time, on tree `ba42d067` (its code = `353a6211`):

| Command | Result |
|---|---|
| `cd apps/desktop && npx vitest run src/phone` | 24 files, 293/293 (r1: 292, +1 new test) |
| `npm run typecheck` | clean |
| `cargo fmt --all -- --check` | clean (exit 0) |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean (exit 0) |

- The finding names no Rust test file, and the fix touched no crate. No `cargo test` applies.
- The r1 results for the sidecar ctest, the integrations lib and the suite (`cr5_live_measurements::`) stand on an
  unchanged Rust/C++ tree.
- The fixer's `npm test` 1330/1330 was not re-run. It is outside the re-review's named checks, and `src/phone` covers
  every file the fix touched.

## Findings resolved
### CR5-R1-F1 (B1): resolved as its correction said
- **What changed.** `PhoneSocket.connect` declares `let opened = false` per socket.
  - `onopen` sets the flag after its `this.socket !== socket` guard, so a stale socket never sets it.
  - `onclose` calls `this.stats.closed(...)` only `if (opened)`.
  - `ClientStatsCollector` is unchanged.
- **Why this meets the correction.** The correction was: "record a close only for a socket that had opened. Keep that
  close, the first since the last open, until the next open: a failed attempt neither replaces it nor adds an entry."
  - Between two opens, at most one opened socket closes. So `pendingClose` is set exactly once per drop, by that drop.
  - A retry that fails cannot reach `closed`.
  - The next `opened` turns it into one entry, with `down_ms` = open − drop.
- **Paths read adversarially:**
  - `stop()`: it sets `stopped` and nulls `this.socket`, so `onclose` returns at the guard. This is unchanged.
  - Revoke 4401: it returns before the flag line. This is unchanged.
  - A drop while hidden: the flag is set, the close is recorded and no retry is made. On visible, `connect` runs, then
    `opened` reports the drop with `down_ms` across the hidden time. This is correct under LM7 ("close → next open").
  - A first connect that fails before any open records nothing. The fixer's divergence note explains this and it
    matches the correction's wording. It is not a regression of C7(b): the direct path test is unchanged and still
    green.
  - The flag is a closure local, so nothing leaks between sockets.
- **The test** (`cr5_c7b_a_retry_that_never_opened_keeps_the_drop_and_adds_no_entry`, at the `FakeSocket.sent`
  boundary):
  - I re-derived the timeline with `reconnectDelay`. The drop at +12 000 gives attempt 0, so socket 2 opens 500 ms
    later, at +12 500. Socket 2 is dropped with 1006 at +15 500, which gives attempt 1, so socket 3 opens 1 000 ms later,
    at +16 500. Socket 3 is accepted at +17 000, and the report follows at +27 000.
  - The expected `[{code: 4408, reason: '', down_ms: 5000}]` is asserted with exact `toEqual` on the whole array.
  - Each of these fails the test: a wrong code (1006), a wrong `down_ms` (1500) or a second entry.
  - The red baseline the fixer reports (1006/1500) is the r1 probe's value.
  - It passes flow §4's over-engineering test: it asserts only the message the Mac receives.

## Triage
| Item | Class | Why |
|---|---|---|
| — | — | No blocking item remains after fix 1. Nothing to classify. |

## Remaining findings
- **Blocking:** none.
- **Seen in passing:** nothing new.
- **Naming nit (not written to the backlog):** both C7(b) tests share the prefix `cr5_c7b_a_`. That is cosmetic.

## Carry-forward dispositions (open notes)
| Note | Destination |
|---|---|
| The Mac does not enforce the phone's report rate (r1) | `backlog_corrections/CR5_live_measurements.md` → the cure phase after the measured session |
| A doubled stop writes `final` and `liveview.stopped` twice (r1, pre-existing) | `backlog_corrections/CR5_live_measurements.md` → backlog; look at it only if a measured log shows doubled stop lines |

## Lessons for the plans
- The r1 lesson held. A row about "each X followed by Y" now has a fixture with an X that no Y follows. The planner
  should write that path into such rows from the start, so it does not cost a fix cycle.

## Probe declaration
- No mutation probes and no scratch files. No production file was edited.
- No database or app state was touched.
- Build outputs refreshed by the checks: clippy's `target/` cache only.

## Write perimeter
- This handoff.
- In `docs/implementation/plans/CR5_live_measurements.md`: the Tracker line, set to `APPROVED`, and the Review log entry
  "re-review r2".
- `docs/implementation/narratives/CR5_live_measurements.md` (new).
- No backlog change, because there are no new notes. No commits.
