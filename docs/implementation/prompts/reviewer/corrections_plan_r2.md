---
plan: corrections
role: plan
round: 2
date: 2026-11-29
---
# Plan one more milestone of the corrections track: CR4 (book changelog A35 follow-up (10), (11))

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-corrections` (git worktree, branch
`feature/corrections`; never touch the `main` checkout, `STATUS.md` or other tracks' files).

## Context
CR1–CR3 are APPROVED (`docs/implementation/STATUS_corrections.md`, narratives in `docs/implementation/narratives/CR*`).
After the CR3 review the owner decided two more corrections before the app goes to the work Mac. They are recorded as
the **A35 follow-up (10), (11)** in `docs/intention/book/16_changelog.md` (read A35 whole), with the amendments in
`08B_research_contracts.md` MC-A4 (evidence kind), MC-A8 (today's spend) and MC-A11 (cost ledger). Process:
`docs/process/flow.md` §10 (one milestone of ordered units, `CHECKPOINT (not approved):` commits, one review, one fix
budget, one narrative), §4 behaviour tests at boundaries, §7A guide. The master plan of this track
`docs/implementation/master_plan_corrections.md` holds the contracts; its §3 Perimeter rule applies.

## The two corrections and what was found (verify each before writing rows)
**(10) One numbering for photos.** Contract EK1 (master plan §5 EK) has the Observe (with photos) and Condition
schemas give each read `photos: [integer]` = the **indexes** (from 1) of the photos sent; `reads()`
(`crates/research/src/stages.rs:329-358`) maps them through `sent`. Contract PM2 tells the model, in the same
instructions (`MENTION_RULE`, appended at `stages.rs:153`), to name photos by their **label** (PN1: "1"…"n", "C1"…"Cn").
Nothing tells the model what `photos` holds (`OBSERVE`/`CONDITION` texts `stages.rs:47-68` unchanged; the schema
property has no description). Index and label differ when the order sent is not the form order (the CR3 review's C6(a)
case: index 3 = label "4"). Backlog: `docs/implementation/backlog_corrections/CR3_photos_while_checking.md`, first note.
The owner's rule (A35 (10)): **one numbering** — `photos` holds the form labels (strings), mapped to ids through the
same `label → photo id` table PM2 already builds for the call; a label not in that table names no photo; the schema
property gets a description and the instructions say it; `INSTRUCTIONS_VERSION` 4 → 5 (`config.rs:21`) so stage
outputs are not reused across the change (MC-A7). Amend EK1 in the master plan (dated, citing A35 (10)) and write rows
that would have caught the bug: a scripted model answer whose labels differ from the positions (labels in the order
sent "1","2","4","3") must give chips on exactly the photos named; a number given as an integer or a label not sent
names nothing; an old stage output (version 4) is not reused. Check whether any other call carries photo numbers back
(Labels' photo, Decide's evidence) and keep them on the same numbering.

**(11) Paid AI cost stays counted.** Deleting a session (`crates/infra/src/sqlite/session_delete.rs:103-150`) deletes
its `research_runs` and their `research_calls`. Then (a) `spending::report` (`crates/research/src/spending.rs`) skips
a ledger row whose run is gone (backlog `CR1_quick_fixes.md`, first note), so Today / This month / Total drop; (b) the
day limit's today's spend reads `research_calls` (`store::call_costs`, `store.rs:505`; `runs.rs:153-157`), so it drops
too. The owner's rule (A35 (11)): deleting never lowers either. Decide the smallest sound shape, for example: the
ledger row carries what the report needs without the run (its source from SP3, and its `session_id`), filled when the
row is written (SP2) and backfilled once from `research_runs` for rows whose run still exists (rows already orphaned
before this version count in the totals with source Research and no session — state it); the report counts every
ledger row; today's spend reads the ledger (so MC-A8's invariant and SP4's "`today.total` equals today's spend" hold);
the costliest-sessions list shows a deleted session as "Deleted session", not clickable (SP5 today leaves it out).
Session deletion must still leave no row that names a photo or a request (the ledger holds neither; say why it is
exempt from session_delete's "a new table that names a session … must be added here" comment, or adjust that
comment). Amend SP1–SP5 in the master plan (dated, citing A35 (11)) and write rows at the boundary: a researched
session is deleted → Settings report totals, by-source, by-stage and today's spend are unchanged, and the session
appears as "Deleted session"; the day limit still blocks a run after the session that spent it is deleted.

## Constraints
- **One milestone**, id `CR4_photo_numbers_and_paid_cost`, `depends_on: [CR3_photos_while_checking]`,
  `difficulty: medium`, projection off, two units ((10) then (11)), ≤ 8 criteria each. Implementer: Claude (the
  orchestrator launches with `PSM_IMPLEMENTER=claude`; owner 2026-11-28 "you can continue using claude"). No other
  backlog item is in scope (the owner: "after those two we will be ready").
- Format: as `plans/CR3_photos_while_checking.md` (frontmatter, Tracker line, units table, Read first, what planning
  found, criteria tables with row id, boundary, input, exact outcome, trace to A35 (10)/(11) or a contract; core
  mechanisms; delegated choices; manual try-out in owner words; guide files; closing gate; empty Review log).
- Guide updates in the same change (flow §7A): `docs/guide/01_product.md` §Research assistant (AI spending line) and
  any rule in `03`/`04` the change touches.
- The suite never needs a network, Shopify, Capture One or the camera.

## Write
- `docs/implementation/plans/CR4_photo_numbers_and_paid_cost.md`.
- Append `CR4_photo_numbers_and_paid_cost` to `docs/implementation/phases_corrections.txt` (and its header comment).
- Amend `docs/implementation/master_plan_corrections.md` §5 EK1 and SP, §4 names if any, §7 tracker, §10 sequencing.
- Handoff `docs/implementation/handoffs/reviewer/handoff_corrections_plan_r2.md` (frontmatter `plan: corrections`,
  `role: plan`, `round: 2`, `state`, `date`, `actor`): files written, counts, the milestone in plain words (what it
  changes, what the owner can try after it), `⚠ OWNER DECISIONS REQUIRED (n)` with cards verbatim only where A35 and
  the book leave a real gap; otherwise the smallest option under Delegated choices.
Commit nothing. Change no code. Do not edit the book.
