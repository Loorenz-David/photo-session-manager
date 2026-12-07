---
plan: IC2_guide_sets
role: review
round: 2
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-07
actor: opus
---
# Re-review: IC2 guide sets, round 2 (after fix 1)

**Verdict: CHANGES_REQUESTED.** One MUST item: **R2-1**. The three r1 findings (B1-1, B2-1, B4-1) are resolved as
their corrections said. B1-1's correction ("with `auto` off, leave the illustration as it is") has a side effect that
r1 did not foresee. The skipped view's lines snapshot is never written, and `redraw_values` keeps skipping every view
whose lines differ, because it waits for a `place` run. With `auto` off that run never comes. From then on, the
drawing stops following value changes and shows an old measurement. A reviewer probe confirmed this (below). The fix
budget is spent (flow.md §5), so the orchestrator decides: `FIX2_AUTHORISED` or a card.

Review history: r1 settled storage, `effective`/`marked`, set edits, cascades, `for_session` readers, publish, GS.7
(a)–(d) with `auto` on, commands, the Settings screen and H1–H8. None of that was re-verified here. Effort went to the
changed seam (`redraw_lines` / `redraw_values` with `auto` off) and to the three test edits.

Gate passed. The plan's Tracker line read `IMPLEMENTED` (opus fix 1). The fix checkpoint `57b28b90` is in `git log`.
Reviewed tree: `a24c8a44` (`57b28b90` plus the runner's re-review prompt). `git status --porcelain` was clean before
and after.

## ⚠ OWNER DECISIONS REQUIRED (0)

This round adds no new card. Review r1's **card 1** (Original guide edits redraw existing drawings) is still open with
the orchestrator. It is unchanged and not re-issued here.

## Perimeter check

`git show --stat 57b28b90` lists 6 paths, which match the fix handoff's "Files changed" exactly:
- `crates/research/src/illustrator/actions.rs`: B1-1, allowed.
- `crates/testkit/tests/suite/illustrator/ic2_sets.rs`: B1-1 (optional test) and B2-1, allowed.
- `crates/research/tests/engine/id2_after.rs`: B4-1, allowed.
- `docs/guide/02_architecture.md`: not named by a finding. This is a declared divergence: one clause added to the GS.7
  row so that it states the `auto` condition. It is sound, because flow.md §7A requires the guide row to change with
  the behaviour.
- `docs/implementation/plans/IC2_guide_sets.md`: Tracker line and one Review log entry, allowed.
- `handoff_IC2_guide_sets_fix_r2.md`: allowed.

There are no undeclared paths. `a24c8a44` adds only the re-review prompt.

## Checks (tree `a24c8a44`, one cargo command at a time, foreground)

| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite illustrator::` | 90 passed. That is 88 plus the 2 temporary probe tests below, and it includes `ic2_sets` 26/26. |
| `cargo test -p psm-research` | lib 306, engine 460 and doc 1 passed. `id2_after::id2_c27c` is green, so B4-1's red is gone. |
| `cargo clippy --workspace --all-targets -- -D warnings` | Exit 0. It ran after the probe revert. |
| `cargo fmt --all -- --check` | Exit 0. |
| `cd apps/desktop && npm run -s typecheck` | Exit 0. |

No full workspace suite was run. The only production edit is inside `redraw_lines`, an illustrator path, so the
illustrator suite plus psm-research is the radius (flow.md §4A).

## Findings resolved

- **B1-1: resolved as corrected.** In `redraw_lines`, when a view has an unanswered named spot and
  `illustrator_settings().auto` is false, the code now runs `continue` before the snapshot write and before
  `queue_illustrate`, so nothing is queued or written. The new test `ic2_c7c_auto_off_new_named_spot_queues_nothing`
  turns `auto` off, then changes Width to 190. It asserts:
  - the runs are exactly `[draw]`, so no `place` run is queued;
  - there are 0 `spots` calls;
  - Side's state and WebP are unchanged;
  - the snapshot does not equal the effective lines.

  The test can fail: without the gate, a `place` run and a `spots` call appear, as the two `auto: true` siblings
  show. The withdrawn assumption is recorded. The side effect is R2-1 below.
- **B2-1: resolved.** `ic2_c4a` counts the set's `dimension_guide_set_changes` rows on the removed dimension, view and
  line: **3 before** the removals and **0 after**. The non-zero before-count shows that the entity strings match the
  stored form, so the assertion can fail when the cascade is missing. The `set_lines` half asserts 0 with no non-zero
  before-count. This is a declared divergence: the plan's input has no set lines on the removed entries. It is sound
  for B2, because the change-rows half already discriminates, and it is noted for the backlog.
- **B4-1: resolved.** "Ink" now means within ±8 per channel of TEXT `#5C5550`, and `numbered > plain` is kept. The
  test is green.

## Triage (flow.md §5)

| Item | Class | Why |
|---|---|---|
| R2-1: with `auto` off, a view held back by B1-1's skip stops following value changes and shows an old measurement | **MUST** | User-visible wrong outcome. The card shows, and an approved drawing would publish, a number the item no longer has. Probe-confirmed; not speculative. |
| B2-1's `set_lines` count has no non-zero before | DROP | More tests. The row already discriminates through the change rows. Moved to the backlog. |

## Remaining findings

**R2-1 · MUST · B1 · route: production · with `auto` off, the skipped view stops following value changes (DI5.7) and
gives no sign that it is stale.**
- **What is wrong.** B1-1's `continue` in `redraw_lines` (`crates/research/src/illustrator/actions.rs`) leaves the
  view's `lines_snapshot` different from its effective lines. `redraw_values` skips every row where
  `lines_differ(..)` is true ("lines that differ wait for their `place` run"). With `auto` off that run is never
  queued, so the view's values are never recomposed again.
- **No visible sign.** The card stays `to_check`, approval is kept, and nothing is highlighted. 08D §7.1 offers no
  **Draw** on a `to_check` card, so the "Draw or Redraw composes it" in the fix's comment and in the guide row is only
  Redraw in practice, which means a full paid pass.
- **Probe** (test-only, reverted; see the probe declaration). The r2 auto-off fixture was used: Width 120 → 190 with
  "Wide" adding a spots line on Side. Then Depth was changed 42 → 60 and the scan was run.
  - With `auto` off: `state=to_check`, the WebP is unchanged, Side's `values_snapshot` depth is still "42", the runs
    are `[draw]`, and there are 0 spots calls.
  - Control with `auto` on: the WebP is changed and the depth shown is "60".
- **Authority.**
  - Master plan illustrator §5 DI5.7: on every value event, a differing `values_snapshot` → recompose, no call. This
    is not gated on `auto`.
  - 08D §6.5.
  - 08D §5.2: `auto` gates runs, not no-call recomposes.
- **Correction** (smallest, no call).
  - With `auto` off, do not skip. Fall through to GS.7 (b)'s no-call path, `place_lines` → `recomposed` →
    `store_redrawn(.., "lines")`, so the unanswered named spot is left `Unplaced`. `view_outcome` then gives
    `needs_points` "Show where "top of the back"", which is 08D §7.1's state for a line without points, with
    **Place points** on the card. This is the same outcome C7(c)'s failed spots answer already gives.
  - The snapshot is written by `store_redrawn`, so value redraws resume and nothing is queued again.
  - Adjust the comment and the `02_architecture` GS.7 clause.
  - Change the test `ic2_c7c_auto_off_new_named_spot_queues_nothing` so that it expects `needs_points` with that
    reason, no run and 0 spots calls, and a later value change that **is** shown on the drawing.
- **Files:** `crates/research/src/illustrator/actions.rs`, `crates/testkit/tests/suite/illustrator/ic2_sets.rs`,
  `docs/guide/02_architecture.md`.

## Seen in passing (notes, not blocking)

- With `auto` off, the skipped view's snapshot is not written. If `auto` is turned on later, the next scan queues the
  `place` run, which is one spots call. This is consistent with `auto` semantics. R2-1's correction removes the case
  anyway.

## Notes written to backlog

`docs/implementation/backlog_illustrator/IC2_guide_sets.md`: one entry (B2-1's `set_lines` half has no non-zero
before-count).

## Lessons for the plans

- **A correction that gates an automatic path must say what happens to everything waiting on that path.** r1's B1-1
  correction ("leave the illustration as it is") did not consider `redraw_values`' "wait for the `place` run" skip. A
  run that may now never come turns that wait into a permanent freeze. When a contract adds an `auto` gate, list the
  readers that defer to the gated run.

## Mutation-probe declaration / write perimeter (this session)

- **Written:**
  - this handoff;
  - `docs/implementation/plans/IC2_guide_sets.md` (Tracker line and one Review log entry);
  - `docs/implementation/backlog_illustrator/IC2_guide_sets.md` (one appended entry).
- **No production code touched.**
- **Test-only probe:** two temporary tests (`zz_r2_probe_auto_off_then_depth_changes`,
  `zz_r2_probe_auto_on_then_depth_changes`) were inserted into `crates/testkit/tests/suite/illustrator/ic2_sets.rs`
  and run in the `illustrator::` command above. They were reverted with `git checkout`, and `shasum -c` confirmed the
  file is byte-identical (`b8869ace…`).
- Temp databases were created only inside the tests' own TestApp directories.
- No archgraph or other tool-recorded state.
- No narrative, because the phase is not approved.
- Nothing committed.
