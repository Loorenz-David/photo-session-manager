---
plan: MT1_tape_and_run
role: review
round: 2
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-12
actor: opus (claude-opus-5.5, pipeline-reviewer)
---

# MT1 tape and run: re-review r2 (after fix 1)

**Verdict: APPROVED_WITH_NOTES.** Both blocking findings from r1 (B1-1, B2-1) are resolved as their corrections said.
Nothing blocking remains, so there is nothing to triage as MUST. The open notes are N1–N8 from r1 plus N9–N10 from this
round, all in `docs/implementation/backlog_tape/MT1_tape_and_run.md`.

**Review history.** r1 settled the whole backend: the tape service, the run, writing, the count field, the holder,
the commands and H1–H8. All of that is listed under "Verified correct" in `handoff_MT1_tape_and_run_review_r1.md`, and
it is not re-verified here. r1 left two blocking findings, both routed `production`. This round covers only the fix
delta.

## ⚠ OWNER DECISIONS REQUIRED (0)

None. N5 (should the Mac's ordinary form also mark out-of-limits lengths invalid?) is still a fold-back. The
orchestrator raises it with the owner at a phase end. It does not hold this phase.

## Gate

- The tracker read `IMPLEMENTED 2026-12-12 (opus, fix 1)` with a fix note.
- Fix checkpoint `678a2365` (`CHECKPOINT (not approved): MT1 fix 1 …`) exists.
- The only later commit is `f6161ae1`, which adds just this round's prompt.
- Review tree: `f6161ae1`, `git status --porcelain` clean.

## Perimeter check

`git show --stat 678a2365` lists six files:

| File | Allowed by |
|---|---|
| `crates/core/src/services/measuring.rs` | B1-1 |
| `crates/testkit/tests/suite/tape/mt1_writes.rs` | B1-1 |
| `crates/testkit/src/tape.rs` | B2-1 |
| `crates/testkit/tests/suite/tape/mt1_tape.rs` | B2-1 ("only if an assertion has to follow") |
| `docs/implementation/plans/MT1_tape_and_run.md` | the fix session's own tracker line and Review log entry |
| `docs/implementation/handoffs/implementer/handoff_MT1_tape_and_run_fix_r2.md` | the fix session's own handoff |

Nothing changed outside the allowed files. `mt1_tape.rs` has a one-line change: the C4(e) assertion now reads
`t.runtime.candidates()`. This is the same defect as B2-1, and plan row MT1·C4(e) names `t.runtime.candidates()`, so
the fix brings the test in line with the plan. The fix declared it under Divergences (charter rule 14), and it is
sound.

## Checks run (as the re-review prompt directs, one cargo command at a time, foreground)

Tree `f6161ae1` (clean).

| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite tape::` (the findings' test files: `mt1_writes`, `mt1_tape`, plus the rest of the module) | 90 passed, 0 failed |
| `cargo test -p psm-core` (crate touched by the fix) | 303 passed |
| `cargo test -p psm-integrations` (the only other caller of `type_value`: `integrations/src/measuring`) | 171 passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `cd apps/desktop && npm run typecheck` | exit 0 |

**Not re-run: the full `psm-testkit` suite.** I recorded this reason before the runs. Every user of `TestTape` and of
`type_value` is under `tape::` or in `psm-integrations` (checked with grep), and both were run above. The implementer's
§7.3 stamp has testkit 2419 green on the same production tree, since `f6161ae1` adds only a prompt file. Re-running it
would add no new evidence (charter, over-evidence rule).

## Findings resolved

### B1-1 · resolved as the correction said

`type_value` still calls `choose`. It then writes to `self.run.position`, the position `choose` settled on. The
requested `Position` is used only as a fallback when there is no position, and a successful `choose` always sets one.
I read `choose` (measuring.rs, `choose`) to check this:
- For a list step in `Ready`, `choose` sets `entry = min(requested or first_missing, first_missing)`. That gives MC-MT7
  Choosing ("beyond the first missing … chooses the first missing one") and MC-MT8 (no gaps).
- A requested entry at or below the first missing one is kept. That is the replace-a-stored-entry case, and C13(c)
  still passes.
- When the list is full (no missing entry), the requested entry is kept. That is the same as before the fix.
- Non-list steps get `entry: None`. That is also the same as before.

The test `mt1_b1_1_a_typed_list_value_fills_the_first_missing_entry` drives `t.runtime.type_value`, which is the
boundary the command calls. It uses the review's two exact inputs and asserts the exact stored list in each case
(`["60","70"]` and `["60","71"]`). In each case the only reason the expected list holds is the position rule. Before the
fix, r1's probe produced `["70"]` and `Err(invalid_value)`, so the test can fail on the wrong outcome. It passes the
over-engineering test: it asserts stored values, not internals.

### B2-1 · resolved as the correction said

- `TestTape::state()` now returns `self.runtime.tape_state()`. That is the value `tape_get` answers and `tape_changed`
  carries.
- `TestTape::wake()` calls only `runtime.wake()`. The copy is no longer advanced.
- The copy stays as the source of `readings()`, which the correction allowed (r1 note N6 stands).
- The removed `clock` field was unused after the change. Clippy is green.

C2(a)/(b)/(c)/(e), C3(b)/(c) and C4(a)/(f) now assert the runtime's state and still pass. So the runtime's tape service
produces the statuses, the window end and the notes those rows name. The r1 concrete case is now caught: if
`MeasuringRuntime::wake` stopped advancing its tape service, C2(c) (`mt1_c2c_empty_sync_closes_at_exact_deadline`)
would read `Syncing` where it asserts `Connected` and go red.

## Changed seam, read adversarially

- **List step during `asking_count`.** `enter` keeps the requested entry in the position, so `type_value(…, Some(e), …)`
  writes to entry `e` (refused when `e > 1` on an empty list). It does not write to entry 1, as the fix handoff's
  Divergences section says. The behaviour is unchanged from before the fix, so this does not block. It belongs to the
  open question in N3, and I recorded the corrected statement as N9.
- **Error emission.** A `type_value` whose write fails after `choose` succeeded still loses that `choose`'s emit. That
  is unchanged and is N2 (destination now MT2, since the fix did not take it).
- **Dead fallback.** The `unwrap_or(Position { step, entry })` fallback cannot be reached after a successful `choose`.
  It is harmless and is not a finding.
- **Out of scope, seen in passing.** The fix's stamp saw `psm-research-tool` tests `u3_report_and_replay::a22_c3a` and
  `a22_c4b` fail once under the parallel workspace run and pass on reruns. That code is untouched here. I recorded it as
  N10 for the orchestrator.

## Triage (flow.md §5)

| Item | Class | Why |
|---|---|---|
| B1-1 | resolved | as above |
| B2-1 | resolved | as above |
| — | — | No blocking item remains, so there is no MUST and no DROP. |

## Remaining findings

None blocking. Notes, all in `docs/implementation/backlog_tape/MT1_tape_and_run.md`:

| Note | Destination |
|---|---|
| N1 two pumpers can swap events | MT5 |
| N2 a change before a command error is not emitted | MT2 (the fix did not take it) |
| N3 typing during the count question (now with N9's corrected statement) | orchestrator (book wording), MT2 plan |
| N4 brand word in a core status text | MT5 |
| N5 out-of-limits checked only for Measure/Type | orchestrator → owner (fold-back) |
| N6 reading rows read the harness copy | none |
| N7 Properties DTO proven only at the runtime | MT2 |
| N8 two names for the note file | orchestrator (prompt template) |
| N9 the fix handoff misstates the `asking_count` write position | joins N3 |
| N10 `psm-research-tool` a22_c3a / a22_c4b flaky under parallel workspace load | orchestrator |

## Lessons for the plans

- The r1 lessons stand: MC-MT7 should name the post-choose position for typed values, and a harness row should name
  the instance it observes. Both played out as predicted.
- When a fix handoff describes a side effect it did not test, the next reviewer should check that sentence against
  the code. N9 is a sentence that would have misled the MT2 planner about the count question.

## Probe declaration and write perimeter

- **Probes:** none. No production or test file was edited, not even temporarily. The only side effects are the
  rebuilt test binaries in `target/`, TestApp temp dirs, and `/tmp/psm_tc.log` (the typecheck output).
- **Files written by this review:**
  - this handoff
  - `docs/implementation/plans/MT1_tape_and_run.md`: the Tracker line, and one Review log entry appended
  - `docs/implementation/backlog_tape/MT1_tape_and_run.md`: a "Review r2" section appended (N9, N10)
  - `docs/implementation/backlog.md`: one pointer line appended
  - `docs/implementation/narratives/MT1_tape_and_run.md`: rewritten from the planner's draft, which says the
    reviewer rewrites it at approval
- **Not written:** no other role's prompt or handoff, no other phase's tracker, no archgraph. Nothing committed.
