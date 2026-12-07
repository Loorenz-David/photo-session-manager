---
plan: CR4_photo_numbers_and_paid_cost
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-11-29
actor: opus (Opus 5.5, pipeline-reviewer)
---
# Review — CR4 photo numbers and paid cost, round 1

**Summary.** Both units hold. U1: research names every photo by its form label in both directions, maps the labels through the table of the photos sent, and is at instructions version 5 with the reuse precondition. U2: the cost ledger is never deleted from, only detached, and Settings and the day limit read the same rows. All 22 rows have a test at their boundary that fails on a wrong outcome. The checks are green. No blocking finding. Three notes are in the backlog.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Gate
- The tracker read `IMPLEMENTED (2026-11-29, claude)`.
- Checkpoints `c4bae657` (U1), `b53e07b4` (U2) and `cbfa2381` (closing) are in `git log`.

## Verified correct
**Perimeter (step 1).**
- `git show --stat` of the three checkpoints equals the handoff's Files changed: U1 15 paths, U2 23, closing 4.
- Two deviations are disclosed, and both fall under master_plan_corrections §3:
  - `crates/research/tests/engine/w2_writer_run.rs`, rule (b): fixture only, the same fix as `lifecycle::a13_c8a`.
  - `apps/desktop/src/services/research.ts`, rule (a): specta split `SpendingDto` into `_Serialize`/`_Deserialize`.
- The other changed earlier tests are the ones the plan lists, plus three version pins (4 → 5) and four renames, all
  disclosed. No assertion about behaviour was weakened. Read in the diff: `cr3_evidence`, `cr1_spending`, `lifecycle`,
  `a17_delete_session` (one ledger row added, assertions unchanged), `p01_storage_identity` (column list).

**Checks (step 2, Review mode, once, one cargo command at a time).**
| Command | Result |
|---|---|
| `cargo test -p psm-research --test engine -- cr4_photo_numbers:: cr4_ledger::` | 14 passed |
| `cargo test -p psm-research --lib spending::` | 4 passed |
| `cargo test -p psm-testkit --test suite -- research::cr4_paid_cost:: a17_delete_session::` | 13 passed |
| `cd apps/desktop && npx vitest run src/features/settings` | 27 files, 141 passed |
| `npm run typecheck` | clean |
The implementer's full-gate stamp (workspace 2 888, clippy, fmt, sidecar stub, 1 320 UI) stands. It is on the same
tree as `cbfa2381`.

**U1: one numbering (rows C1–C4), read against §5 EK1 (amended) and EK1A.**
- **Inputs.** Observe sends `{label, role}`; Condition and Labels send `{label}`. No `"index"` is left anywhere in
  `crates/research/src`. C1(a) walks every request recursively for an `index` key.
- **Texts.** `OBSERVE`, `CONDITION` and the three schema descriptions (`READ_PHOTOS_DESCRIPTION`,
  `MARKING_PHOTOS_DESCRIPTION`, `NOTE_PHOTO_DESCRIPTION`) equal EK1A character for character. C1(b) and C1(c) pin them
  against copies of the contract text, not against the crate's constants.
- **The call's table.**
  - Observe and Condition now build `ctx.table_of(&sent_ids)` **after** `ctx.ask` returns the gateway's `dropped`.
    Before, Observe built it from the rendered photos and Condition from `attached`.
  - That table maps `reads`, the `marking_photos` loop, `parse_note`'s `photo` and `map_note`'s mentions, all through
    `photo_of_label`: a non-string or a label not in the table gives `None`.
  - Repeats are kept once (the `contains` guard). The ignored marking keeps a string as given and anything else as its
    JSON text. The detail line is exact.
  - A dropped photo keeps its input entry but leaves the table. That matches the plan's Notes: no row covers it, and
    `w1_c4b` gains the line.
- **Discrimination.**
  - C2(a): labels "2","4" → [10, 20]. Reading them as positions would give [10, 21].
  - C2(b): integer `2`, `"9"`, and `"C1"` (a real label, but not sent to Observe) → [].
  - C2(c): "C2" → 30. Under the old code a string was ignored, so this row fails on the pre-CR4 code.
  - C3(a): "4" → `photo:20`; "7" → no Labels call and the exact detail line.
  - C3(b): checked both in the committed stage-6 note and in `assemble`'s observations.
  - C4(a): version 4 → new Observe and Condition requests with `reused_from_run_id` None. The version-5 control →
    zero requests, both outputs reused from the first run.
- **Reuse.** `Ctx::reuse` refuses an Observe or Condition copy unless the earlier run's raw snapshot
  `instructions_version` equals this run's. An unreadable snapshot counts as another version (assumption 1, within the
  Delegated choice). The check comes before W1's note check. `INSTRUCTIONS_VERSION` = 5.

**U2: paid cost stays (rows C5–C10), read against §5 SP v2.**
- **SP1 v2 shape** as specified (`id` PK, `call_id UNIQUE`, nullable `run_id`/`session_id`/`deleted_session`/`stage`,
  `source NOT NULL`). `schema::ensure` runs rename → `create_tables` → backfill → drop in **one** research
  transaction, guarded by the absent `source` column. A current table skips the backfill (C6(c): rows and ids
  identical after two more ensures).
- **Backfill.**
  - Step 1: a row becomes an orphan when its run is missing or `started_at < queued_at`. `call_id` is kept only on the
    same id, run **and** `started_at` (assumption 2). That is stricter than "same run_id", and it is what keeps
    invariant SP v2 when ids are handed out again. `UNIQUE(call_id)` cannot collide, because v1's `call_id` was a
    primary key.
  - Step 2 goes through `record_call_cost` (the SP2 v2 shape).
  - Step 3 writes one stage-less remainder per run where cost > Σ rows, dated `started_at`, else `queued_at`
    (C6(b): Σ rows = cost for R1, R2, R3).
  - The source comes from `Source::of`: one SP3 mapping, no SQL `CASE` copy.
- **SP2 v2 write rule.** `record_call_cost` fills run, the run's session, and `Source::of(trigger)`. On conflict it
  updates the cost only. The three gateway sites are unchanged: `end_call` followed by `record_call_cost` in the same
  transaction.
- **SP2A v2 detaching.**
  - `store::delete_call` sets `call_id` NULL before the delete, and it is the only `DELETE FROM research_calls` outside
    `session_delete`.
  - `session_delete` takes `n = COALESCE(MAX(deleted_session),0)+1` and updates `WHERE run_id IN (runs) OR
    session_id = s`. Both happen in its transaction, before the research tables are cleared, and only when the
    `deleted_session` column exists.
  - The header comment says why the ledger is detached and not deleted.
  - `deleted_session` does not end in `session_id`/`run_id`, so A17's `dangling` check covers the ledger unchanged.
  - C8(b) asserts no row names a deleted run or session.
- **SP4/SP5 v2 one reader.** `report(calls, sessions, now, tz)` reads ledger rows and sessions only (`RunCost` removed,
  assumption 5). `runs::today_spend` → `store::ledger_costs` over `research_call_costs`. That is the only `day_spend`
  caller, so the report's `today.total` and the day limit read the same rows. The sessions order matches SP5 v2:
  greater first, then live entries by id, then deleted entries by number, five kept (C7(b)). C7(a) re-derived:
  1 200 / [700, 300, 200]; 2 250 / [1 750, 300, 200]; earlier 50; entries 1 000 / 950 / 200.
- **Discrimination at the app seam.** On the pre-CR4 code, C8(a) loses S's 2 500 (the v1 report skipped rows whose run
  was gone). C9(a) starts the run, because today's spend from `research_calls` is 500 < 3 000 after the delete. So
  both tests fail on the wrong outcome.
- **SP6 v2.** `SessionSpendDto.session_id: Option<i64>` serialises as `null`. `SpendingSection` renders
  `<li>Deleted session $x.xx</li>` with no button, and a live entry stays a button that opens `#/session/<id>`
  (C10(a)).
- **Plan arithmetic** (deviation (a)/(b)) re-derived independently: K 500 + S (1 200 + 800 + 300 + 200) = 3 000;
  C8(c) 3 070. With K's call id 1 and S's calls 2–5 deleted, max(rowid)+1 hands back 2, the **smallest** of S's ids.
  The tests assert the derived values. Each row's intent is unchanged.

**Assumptions (step 4).** All five are within §5 and the plan's Delegated choices. None contradicts the intention.
Narrated for the owner.

**Hard constraints (step 5).**
- H1, H5, H6: no external write, no automation, nothing commerce-related touched.
- H2, H3: no file or pixel work.
- H4: the backfill runs in one transaction and is idempotent (C6(c)). The delete detaches inside its own transaction.
- H7: no device or platform concept in core. The ledger lives in research tables.
- H8: the logic is in the research and infra crates; the Tauri DTO is a thin mapping.
- No live service in the suite. No secret touched.

**Guide (§7A).** 01 (AI spending; book-pending row for the MC-A7 reuse precondition), 02 (§Research: labels in and
out, the table of the photos sent, version 5 and reuse; the ledger's v2 paragraph), 03 (two rules) and 04 (the
AI-text row, the Delete session row, the cost-write row) are all updated. None is stale for the changed areas.

## Findings
None blocking (B1–B4). No should-fix.

## Notes written to backlog
File: `docs/implementation/backlog_corrections/CR4_photo_numbers_and_paid_cost.md`. The plan's Review mode and
master_plan_corrections §3 name this file for the corrections track, in place of `backlog.md`.
1. OpenAI's acceptance of `description` on strict-schema properties has not been seen live. Owner try-out step 2 is
   the first proof.
2. After the backfill, no run remainder is ever rebuilt. Invariant SP v2 relies on every cost write going through
   `record_call_cost`, a rule guide 04 already states.
3. Lesson for plans: the C8/C9 totals and C8(c)'s "largest" call id were not derived from the plan's own fixture.

## Carry-forward dispositions
| Note | Destination |
|---|---|
| 1 strict-schema `description` live | owner try-out step 2 (this narrative); a probe in any later research session if it fails |
| 2 remainders not rebuilt | process: any phase that adds a cost write reads guide 04's cost-write row |
| 3 plan arithmetic | planner lesson (coordinator folds upstream) |

## Lessons for the plans
- Work out every expected total and id in a row from the fixture's listed values. The implementer caught both slips
  here and disclosed them, but a less careful session could have bent a fixture to fit the plan's numbers.

## Mutation probes
None. The regime is off (flow §4). No production or test file was edited, and no database state was changed. Files
this session wrote: this handoff, the plan's Tracker line and Review log entry, the backlog file above, and the
narrative `docs/implementation/narratives/CR4_photo_numbers_and_paid_cost.md`.
