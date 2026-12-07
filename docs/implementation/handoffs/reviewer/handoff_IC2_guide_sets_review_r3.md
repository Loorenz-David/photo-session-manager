---
plan: IC2_guide_sets
role: review
round: 3
verdict: APPROVED
state: DONE
date: 2026-12-07
actor: opus
---
# Re-review: IC2 guide sets, round 3 (after fix 2)

**Verdict: APPROVED.** R2-1 is resolved as its correction said. Nothing blocking remains, and this round adds no new
notes. The ten notes from earlier rounds stay in `docs/implementation/backlog_illustrator/IC2_guide_sets.md`. The
tracker now reads `APPROVED`, and the narrative is written.

**Review history.** r1 settled storage, `effective`/`marked`, set edits, cascades, the `for_session` readers, publish,
GS.7 (a)–(d) with `auto` on, commands, the Settings screen and H1–H8. r2 settled B1-1 (no run and no spots call with
`auto` off), B2-1 and B4-1. This round did not re-check any of that. It looked only at the changed seam: the
`auto`-off branch of `redraw_lines` and how it reaches `redraw_values`, plus the one changed test.

**Gate passed.** The plan's Tracker line read `IMPLEMENTED` (opus fix 2), and the Review log holds the orchestrator's
`FIX2_AUTHORISED` ruling for R2-1. The fix checkpoint `a331d04c` is in `git log`. Reviewed tree: `7abfecdd`, which is
`a331d04c` plus the runner's re-review prompt. `git status --porcelain` was clean before and after.

## ⚠ OWNER DECISIONS REQUIRED (0)

Nothing needs the owner. Review r1's card 1 was answered (a) by the orchestrator from the book. The narrative states
that choice under "Choices made for you", so the owner can still ask for (b).

## Perimeter check

`git show --stat a331d04c` lists 5 paths. The orchestrator's ruling allows exactly these, and they match the fix
handoff's "Files changed":
- `crates/research/src/illustrator/actions.rs` (R2-1)
- `crates/testkit/tests/suite/illustrator/ic2_sets.rs` (R2-1's test)
- `docs/guide/02_architecture.md` (the GS.7 clause)
- `docs/implementation/plans/IC2_guide_sets.md`: the Tracker line, plus one Review log entry appended at the end. No
  other line changed.
- `docs/implementation/handoffs/implementer/handoff_IC2_guide_sets_fix_r3.md`

There are no undeclared paths. `7abfecdd` adds only `prompts/reviewer/IC2_guide_sets_review_r3.md`.

## Checks (tree `7abfecdd`, one cargo command at a time, foreground)

| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite illustrator::` | 88 passed, including all 26 `ic2_sets` tests. This is the named stem and covers it. |
| `cargo test -p psm-research` | lib 306, engine 460 and doc 1 passed. |
| `cargo clippy --workspace --all-targets -- -D warnings` | Exit 0. |
| `cargo fmt --all -- --check` | Exit 0. |
| `cd apps/desktop && npm run -s typecheck` | Exit 0. |

No full workspace suite was run. The only production edit is one condition inside `redraw_lines`, an illustrator path
with no shared code. The suites above cover everything that change can reach (flow.md §4A).

## Findings resolved

**R2-1: resolved as corrected.**
- **The code.** `redraw_lines` now writes the snapshot and queues the `place` run only when
  `unanswered && illustrator_settings().auto`. With `auto` off, it falls through to the existing GS.7 (b) no-call
  path: `place_lines` → `recomposed` → `store_redrawn(.., "lines")`.
- **What I read along that path.**
  - `place_lines` leaves a spot that has no human point and no cached answer `Unplaced`, so `compose_view` /
    `view_outcome` gives `NeedsPoints` with the reason "Show where …".
  - `store_redrawn` writes `lines_snapshot` in the same transaction as the row. From then on `lines_differ` is false,
    so `redraw_values` no longer skips the view. DI5.7's value recompose resumes, still with no call.
  - No run is queued and no spots call is made, so 08D §5.2 holds.
- **The test.** `ic2_c7c_auto_off_new_named_spot_queues_nothing` now asserts:
  - the runs are exactly `[draw]` and there are 0 spots calls;
  - the state is `needs_points` and the stored reason is exactly `Show where "top of the back" is`;
  - the snapshot equals the effective lines;
  - then Depth 42 → 60 gives `values_snapshot` "60" and a new WebP sha, while the state stays `needs_points` and
    there is still no run and no call.

  This is the correction's test, and it can fail on the r2 tree: there the state was `to_check` and the depth stayed
  "42", as r2's probe showed.
- **The dropped WebP assertion is sound.** The fix declared that it dropped one assertion it had drafted ("WebP
  changes at the set change"). The only line the set change adds is the unplaced spots line, and an unplaced line is
  not drawn, so the WebP is identical. That is correct behaviour, and the correction did not ask for that assertion.
- **The guide row.** The GS.7 clause in `02_architecture.md` and the doc comment both describe the new behaviour
  accurately (flow.md §7A).

**The kept-approval assumption is safe.** `recomposed` clones the row, so the view keeps its approval while its card
is `needs_points`. I checked whether an approved `needs_points` view could still be published:
`core::mechanisms::illustrations::sendable` refuses `NeedsPoints` even when approved, and that function's own unit
test asserts it. `publish.rs` uses it. So a drawing with an unplaced line can never be sent to the shop. It shows as
not checked until the owner places the points. This is the same behaviour as C7(c)'s failed spots answer.

## Triage (flow.md §5)

No blocking items remain, so there is nothing to classify.

| Item | Class | Why |
|---|---|---|
| (none) | — | R2-1 is resolved. This round raised no new finding. |

## Remaining findings

None.

**Seen in passing (behaviour, not a defect, no backlog entry).** Say a view was recomposed with `auto` off and the
owner turns `auto` back on later. The snapshot already matches, so no `place` run is queued for that spot. The card
stays `needs_points` with **Place points** (or Redraw) until the owner acts. That is consistent with `auto` gating new
runs and not past ones (08D §5.2).

## Lessons for the plans

- r2's lesson held: the correction named the reader that waited on the gated run (`redraw_values`), so the fix
  converged in one round. Nothing new to fold back.

## Mutation-probe declaration / write perimeter (this session)

- **Written:**
  - this handoff;
  - `docs/implementation/plans/IC2_guide_sets.md` (Tracker line and one Review log entry);
  - `docs/implementation/narratives/IC2_guide_sets.md` (new).
- No production or test code touched. There were no probes this round.
- Build artefacts under `target/` only, and the clippy log at `/tmp/ic2r3_clippy.log`.
- No archgraph or other tool-recorded state.
- No backlog entries.
- Nothing committed.
