---
plan: UCf_measuring_opens_and_drawings
role: review
round: 2
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-16
actor: opus (pipeline-reviewer)
---
# Re-review — UCf_measuring_opens_and_drawings, round 2 (after fix 1)

**Gate.** The tracker read `IMPLEMENTED` with the fix-1 note, and the fix checkpoint `f84c6580` exists. Passed.

**History.** Round 1 settled every row except C2(e): PF, NP, ID, DR, the run-id seed, both screens' keys, the
re-derivations, assumptions 1–5, and H1–H8. It raised one blocking finding, UCf-R1-B1, which was test-only. This round
covers only that finding's delta.

## Perimeter check
`git show --stat f84c6580` lists two paths:
- `crates/testkit/tests/suite/tape/ucf_opens.rs` (+21/−1). This is the one file UCf-R1-B1 allowed.
- `docs/implementation/plans/UCf_measuring_opens_and_drawings.md` (+11/−1). This is the fix session's own tracker line
  and Review log entry.

No production file changed. Nothing is outside the perimeter. The fix handoff is outside the checkpoint, as it says,
because it records the checkpoint's SHA.

**Checks.** Each ran once, one after the other:

| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite -- tape::ucf_opens::` | 8/8 passed |
| `cargo clippy -p psm-testkit --all-targets -- -D warnings` | ok |
| `cargo fmt --all -- --check` | ok |
| `npm run typecheck` | ok |

The only change was to the testkit's test program, so no other crate's tests were rerun.

## Findings resolved
- **UCf-R1-B1: resolved as its correction said.**
  - **The write now goes through the runtime.** C2(e) sets `material` with
    `t.runtime.field_set(run.run_id, "material", Some(json!("oak")))`. I read
    `MeasuringRuntime::field_set` (`crates/integrations/src/measuring/mod.rs:394`). It writes through
    `properties::set`, then runs `MeasuringService::session_changed` while still holding the holder lock, in the same
    call.
  - **Both checks can fail.** After the write, `t.runtime.snapshot()` returns the snapshot produced by that field
    write. If a field write re-ran the arming decision, both checks would fail: the one over the emitted
    `MeasuringChanged` pages and the one on the held snapshot.
  - **Final step kept.** Continue → `Dimensions` is unchanged.
  - **One gap, already covered.** `all(..)` over the emitted pages passes vacuously when nothing is emitted. The
    held-snapshot assertion covers that case, so this is not a finding.
  - **Helper.** `page_changes` reads only public events and serves C2(e) alone. It is not an orphan.
  - **Over-engineering test passed.** The test would change only if the behaviour changed.

## Triage
No blocking items remain, so there is nothing to classify.

| Item | Class | Why |
|---|---|---|
| — | — | No blocking items left after fix 1 |

The round 1 notes N1–N6 stay where round 1 wrote them, in `docs/implementation/backlog_uc_review/UCf_measuring_opens_and_drawings.md`
with one line in `docs/implementation/backlog.md`. This round adds no new notes.

**Carry-forward dispositions.**

| Note | Destination |
|---|---|
| N1: `keepPreviousData` across a `run_id` change | lane backlog (owner told in the narrative's Choices) |
| N2: phone image route re-reads all drawings; a `list` error has no fallback | lane backlog |
| N3: an unreadable item opens on Properties | owner told in the narrative's Choices |
| N4: a guide save for any item type bumps the run | owner told in the narrative's Choices |
| N5: plan lesson on literal run ids | coordinator |
| N6: three timing flakes outside the milestone | lane backlog |

## Remaining findings
None.

## Lessons for the plans
None new. The round 1 lesson stands: a row about a running run names the runtime call (`MeasuringRuntime::field_set`).

## Write perimeter
- This handoff.
- The plan's tracker line, changed to `APPROVED`, and a Review log entry for re-review r2.
- The narrative `docs/implementation/narratives/UCf_measuring_opens_and_drawings.md`, rewritten from the built result.
  It replaced the planner's draft.

**Mutation-probe declaration.** None: flow.md §4 forbids probes. No production or test file was edited, and no
database or state was changed. Nothing was committed.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
