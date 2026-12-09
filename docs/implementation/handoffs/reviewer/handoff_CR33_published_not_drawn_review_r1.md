---
plan: CR33_published_not_drawn
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-09
actor: opus (pipeline-reviewer, Claude Opus 5.5)
---
# Review — CR33_published_not_drawn, round 1: APPROVED_WITH_NOTES

Gate passed: the plan's Tracker line read `IMPLEMENTED`, and the checkpoints 68daa2ce (U1), 5ca8383a (U2) and 2d6a2a26
(close) are in `git log`. The intention is RATIFIED. Reviewed tree: HEAD 3a2c3bd5, clean before this session's writes.
Production implements PD1–PD3 as written, every one of the 16 rows has a test that can fail at its boundary, and the
Review mode checks are green. There are no blocking findings, and four notes went to the backlog.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Verified correct
- **Perimeter.** `git show --stat`: U1 has 10 paths and U2 has 10 paths, exactly the handoff's "Files changed". The
  close commit holds only the plan and the implementer handoff. No phone, schema or archgraph file changed.
- **Checks (once each, flow §4A).** `cargo test -p psm-research --test engine -- cr33_ id2_`: 80 passed.
  `cargo test -p psm-testkit --test suite -- illustrator:: a10_`: 115 passed. `npx vitest run src/features/sessions`:
  20 files, 115 tests passed. The implementer's closing gate stands (workspace, clippy, fmt, typecheck, `npm test`).
- **PD1 (trigger).** `scan_session` reads `session_published` (`StoreTx::session(id).published_at.is_some()`) once,
  after `session_guide` and before the redraws. `redraw_lines(…, may_queue = auto && !published)` queues `place` only
  under `may_queue`. Otherwise it takes the auto-off recompose path, and `withheld` is set only when `auto` is on. The
  published branch runs `clear_timers(session_id, &[])`, queues nothing and logs once per service life through
  `skipped_published.insert`. With `auto` off the function returns earlier and writes no line. The review-mode grep
  matches PD1 (b) and (d): the automatic `queue_illustrate` callers are `scan_session` and `redraw_lines`, and the
  person actions are `illustration_draw`, `_redraw`, `_use_other`, `_send_back` and `_tap_piece`, all unchanged.
  `RunTrigger::Illustrate` is inserted only in `queue_illustrate_with`, and `runs.rs` only reads it.
- **PD2 (kinds).** `DrawingChange` is a required argument of `put_illustration`. `run.rs`'s result passes `Delivered`.
  `store_redrawn`, `mark_out_of_date`, `set_approved`, `illustration_remove` and Use other's approval clear pass
  `Redrawn`. The kind is bound as `?3`, and the `published_at IS NOT NULL` guard and the `change_seq` bump are unchanged.
  No caller exists outside `crates/research/src`.
- **PD3 (counts, window).** `new_drawings` is the COUNT of `drawing` rows and `drawings_redrawn` is the EXISTS of
  `drawing_redrawn` rows, both with `seq > published_seq` and with the constants as parameters. `app_edits` still reads
  only `app`, and `unrecorded` is unchanged. `PublishedChangesResponse`, `From`, the regenerated `bindings.ts` and
  `changeReasons` all match §6 v19's words and order, and the fallback only applies when there is no reason.
- **Rows, by reading:**
  - C1(a) and C1(b) use the same fixture and differ only by the publish, so C1(a) would see a `draw` run without the check.
  - C2(a) would queue at 1.1 s without the check.
  - C2(c)'s `illustrator_noted` rescan would write a second line without the once-only set.
  - C3(a) and C4(a) assert the exact `PublishedChanges`. C4(a) also asserts that the rows past the publish are exactly
    `["drawing_redrawn"]`.
  - C3(b) would read `new_drawings` 0 if `correct` passed `Redrawn`.
  - C4(b), C4(c) and C4(d) each observe their row's outcome.
  - C2(b) would show a `place` run and a spots call if `may_queue` ignored the publish.
  - C5 and C6 run the real `changeReasons` and render the real `ChangedPill`.
  - The re-derived tests are the ones the plan declared (`id4_c12a`, and the `none` constant of `a10_changed_after_publish`).
- **Assumptions.** (1) The settings are read once per scan. (2) The skip line requires `auto` on. Both agree with PD1 (f)
  and 08D §18, so neither is B1.
- **Deviations** change test inputs only, and each row's outcome is still observed. Deviation 1 (C3(b)) uses `tampered()`,
  so the WebP really changes. Deviations 2 and 3 (C4(d), C2(b)) are plan lessons, below.
- **H1–H8.** Nothing is written to the shop, and no RAW or pixel processing changed. The new kinds are domain words, not
  platform concepts (H7). The Tauri command is a field mapping (H8). The skip set lives only in memory, so a restart
  logs once again, which is idempotent (H4).
- **Guide (flow §7A).** Files 01–05 carry the rule, the coupling row, the architecture sentence and the log line.

## Findings
None blocking (flow §5 B1–B4: none applies).

## Notes written to backlog (`docs/implementation/backlog_corrections/CR33_published_not_drawn.md`)
1. **Plan lesson, C2(b).** In ic2's fixture the line change cannot produce `drawings_redrawn`, because the recompose is
   byte-identical. The test asserts it after the next value change instead, and the withheld place run is fully observed.
2. **Plan lesson, C4(d).** The row stated "no row" over the whole table, but A10 writes `arrival` and `app` rows on
   every session. The test compares the rows before and after, which is the row's real outcome.
3. `redraw_lines` reads `illustrator_settings()` a second time to decide `withheld`. It is harmless within a turn, but
   it means implement assumption 1 is only partly true.
4. The v19 fold into `master_plan_illustrator.md` (DI5.2, DI5.6, GS.7 (b), PB.6, §4.8) is still pending. It is the
   orchestrator's act.

## Carry-forward
| Note | Destination |
|---|---|
| 1, 2 (plan lessons) | orchestrator: fold into planning practice (fixtures must produce the outcome; absence rows must allow for the table's other writers) |
| 3 | backlog; any later illustrator-trigger phase |
| 4 | orchestrator: v19 fold into `master_plan_illustrator.md` |

## Write perimeter (this session)
- `docs/implementation/plans/CR33_published_not_drawn.md`: the Tracker line, and a Review log entry appended.
- `docs/implementation/backlog_corrections/CR33_published_not_drawn.md` (new).
- `docs/implementation/narratives/CR33_published_not_drawn.md` (new).
- This handoff (new).
- No production or test code was touched, and no probes were made (flow §4: no mutation regime). No archgraph, and no
  database state outside the test runs' temporary stores. Nothing was committed.
