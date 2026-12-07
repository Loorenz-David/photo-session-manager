---
plan: ID2_guide_runs_strip
role: review
round: 2
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-07
actor: opus (pipeline-reviewer)
---

# ID2 guide, runs and a simple strip — re-review r2

**Verdict: APPROVED_WITH_NOTES.** R1-1 is fixed as the correction asked. No blocking item is left, so nothing needs
triage. Two new notes went to the backlog, which now holds 7 open notes. Tracker → `APPROVED`. Narrative written.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Review history
- **r1** settled the whole phase except R1-1 (see the r1 handoff "Verified correct"): perimeter, gateway as the only
  door, `attribute_values` read-only, human points, approval, no image bytes in the record, DI3.x/DI4/DI5.1/DI5.5,
  deletion and retention, strip actions, H1–H8. None of that was re-verified here.
- **r2** covers the fix checkpoint `3a009e4f` only, plus anything seen in passing.

## Gate
- The plan's Tracker line read `IMPLEMENTED (2026-12-07, fix 1 — R1-1 …)`.
- `3a009e4f` exists. HEAD was `c39cbbd7` and the tree was clean (`git status --porcelain` empty).

## Perimeter check
- `git show --stat 3a009e4f`:
  - `crates/research/src/illustrator/trigger.rs`: allowed by R1-1.
  - `crates/research/tests/engine/id2_runs.rs`: allowed by R1-1.
  - `docs/implementation/plans/ID2_guide_runs_strip.md`: the Tracker line and one Review log entry only. These are the
    implementer's own lines.
- `git diff --stat 3a009e4f c39cbbd7`: the fix handoff and the r2 prompt only, both written by the runner.
- Nothing is outside the perimeter. The fix handoff's Files changed list matches.

## Checks
These ran once on `c39cbbd7`, one cargo command at a time, as the r2 prompt step 2 directs. The tree differs from the
fix stamp's tree in docs only.

| Command | Result |
|---|---|
| `cargo test -p psm-research` | lib 276, engine 406 (incl. `id2_runs::id2_r1_1_an_ended_run_is_not_queued_again_by_the_trigger`), doc 1: all pass |
| `cargo test -p psm-testkit --test suite illustrator::` | 24 pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | clean |
| `cd apps/desktop && npm run typecheck` | clean |

## Findings resolved
### R1-1 · B1 · production — resolved as its correction said
- **Code.** `scan_session` now builds `item_runs` from every `illustrate` run of the item, in any state. It skips a
  photo when any of those runs' jobs names that photo (`had_run`). The old open-runs-only check is a subset of this one.
- **The photo is readable from every ended run.**
  - A queued run's snapshot is `{illustrator: job}` (`queue_illustrate`).
  - A started run's snapshot is the config with `illustrator = job` (`runs.rs:623`), and the start writes it.
  - Cancel (`actions.rs:504`) and failure (`set_run_state`) keep the snapshot.
  - So `job_of` returns the photo for finished, failed and cancelled runs alike.
- **Actions still queue.** Draw, Redraw, Send back and Use other attempt go through `queue_illustrate`, which is
  unchanged. Its busy check still refuses only an open run.
- **A new photo still triggers.** A new photo has no run, so it is a candidate. DI5.6 (a retake or replacement is a
  new photo id) and M-DI4 ("redraws it") hold. C13 and C22 are green.
- **Swap-back edge, checked.** Photo A failed, then B was placed and drawn, then A was put back. A is not auto-drawn.
  Its card shows out of date with Redraw (08D §7.1). This matches M-DI4's "exactly one run" per source shot and the r1
  correction. It is not a finding.
- **Failed first run.** It leaves a `failed` illustration row, so the strip offers Redraw. There is no stuck card. The
  test reads `s.view(s.front)` as `Failed` and redraws from its id.
- **The test can fail.**
  - It asserts exact values: run count 1, then `[Failed, Cancelled]`, then 3 runs with the third queued for the same
    photo.
  - It runs with `auto` on (the harness default), a 1 s quiet time and 1.1 s ticks, each preceded by a session note.
  - Under the old condition (`!drawn && !busy`, open runs only), every tick would queue again. The implementer reported
    9 runs before the change, and reading the code agrees.
  - It traces to R1-1 and C13(b)'s trigger expectation. It is not an orphan test.
- **Divergences declared: none.** The item-wide key matches `queue_illustrate`'s key. That choice is sound.

## Triage
| Item | Class | Why |
|---|---|---|
| — | — | No blocking item remains after the fix. |

## Remaining findings
None blocking. Notes appended to `docs/implementation/backlog_illustrator/ID2_guide_runs_strip.md`:
6. **The trigger reads every illustrate run app-wide on each scan.** It covers all sessions and states, and parses each
   snapshot. Scoping the read to the session gives the same answer. This is efficiency only.
7. **The agent guide's "Runs" row** (`docs/guide/02_architecture.md`) does not say a photo is auto-queued only once
   (flow §7A).

### Carry-forward dispositions (open notes)
| # | Note | Destination |
|---|---|---|
| 1 | Use other attempt keeps an earlier approval | ID3 / owner (HD2) |
| 2 | Renders under `illustrations/render/` never cleaned up | ID3 |
| 3 | A view's first run cannot be cancelled from the strip | ID3 |
| 4 | Quiet timer not restarted by a second change | ID3 (with the Illustrator settings screen) |
| 5 | Needs-points words name the dimension, not the spot | ID3 (full strip) |
| 6 | Trigger reads all illustrate runs app-wide | ID3 or the next trigger change |
| 7 | Guide row for illustrate runs | orchestrator, with the DI5.2 fold |

## Lessons for the plans
- **Master plan illustrator §5 DI5.2.** This repeats r1's lesson, which is now proven by the fix. Fold "a ready source
  photo with **no drawing**" into "a ready source photo with **no earlier `illustrate` run for (item, photo)**". After
  that, only an action queues it again.
- **Trigger rows** should enumerate the run's end states (finished, failed, cancelled), one row each, by rule 2.

## Probe declaration
- No probes. No file was touched outside the write perimeter below.
- No production code was edited, even temporarily.
- No database was touched beyond the tests' own temporary folders.

## Write perimeter
- `docs/implementation/plans/ID2_guide_runs_strip.md`: the Tracker line (→ `APPROVED`) and the r2 Review log entry.
- `docs/implementation/backlog_illustrator/ID2_guide_runs_strip.md`: two notes appended.
- `docs/implementation/narratives/ID2_guide_runs_strip.md` (new).
- This handoff.
- No commits. No architecture-graph delta: the project keeps none.
