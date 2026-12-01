---
plan: corrections
role: plan
round: 2
state: DONE
date: 2026-11-29
actor: pipeline-planner (Claude Opus 5.5)
---
# Handoff — corrections track, plan round 2: milestone CR4 (A35 follow-up (10), (11))

**Summary.** Gate passed: the intention map reads **RATIFIED** (2026-10-24); A35 and its follow-up (10), (11) are
recorded in `16_changelog.md`, with the amendments in `08B` MC-A4, MC-A8, MC-A11. Planned one milestone,
`CR4_photo_numbers_and_paid_cost`: 2 units, 10 criteria, 22 rows (U1 4 criteria / 9 rows; U2 6 / 13; counted with
`grep` on `^| CR4·C<k>(<row>)`). `depends_on: [CR3_photos_while_checking]`, `difficulty: medium`, `projection: no`,
implementer Claude (`PSM_IMPLEMENTER=claude`, no `implementer:` key). Code and book untouched; nothing committed.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner: A35 (10), (11) and the book settle every semantic point. The rest are planning choices,
listed under "Choices made" below and in master plan §8.

## Files written (full write perimeter)
| File | Change |
|---|---|
| `docs/implementation/plans/CR4_photo_numbers_and_paid_cost.md` | new: the milestone plan (format of CR3: frontmatter, Tracker line `NOT_STARTED`, units table, Read first, what planning found, criteria tables, core mechanisms, delegated choices, notes, unit test commands, guide files, closing gate, review mode, manual try-out, empty Review log) |
| `docs/implementation/master_plan_corrections.md` | v2: header note; §1 goal (+A35 follow-up); §2 plans row; §3 CR4 delta (implementer Claude, projection off and why); §4.4 CR4 test stems; new §4.5 CR4 names; §5 **EK1 amended** (labels, dated, cites A35 (10)), new **EK1A** (one numbering: inputs, the table of the photos sent, marking photos, note photo, exact `OBSERVE`/`CONDITION` texts and schema descriptions, version 5, the reuse precondition, invariant); §5 SP: dated amendment note + **SP1/SP2/SP2A/SP4/SP5/SP6 v2** and **Invariant SP v2** (v1 text kept for the record); §6 texts; §7 tracker; §8 three v2 points; §10 CR4 row, totals (4 milestones, 13 units, 44 criteria, 171 rows) and sequencing |
| `docs/implementation/phases_corrections.txt` | header comment (CR4 implementer line) + `CR4_photo_numbers_and_paid_cost` appended |
| `docs/implementation/handoffs/reviewer/handoff_corrections_plan_r2.md` | this file |

No code, no book chapter, no other track's file, no tracker row of another phase, no archgraph state (none in this repo).

## The milestone in plain words
**U1 — one numbering.** Today the model is asked for photo **positions** in one place (a read's photos, the marking
photos, a condition note's photo) and photo **numbers** in another (its texts). CR4 asks for the form numbers everywhere
("2", "C1"), drops positions from what it is sent, maps every number it returns only through the photos actually sent
in that call (anything else names no photo), bumps the instructions version to 5, and refuses to reuse a photo look
made under an earlier version. After it: "From photos 2, 4" points at photos 2 and 4, and condition notes sit on the
right photo.
**U2 — paid cost stays.** Each cost-ledger row carries its own source and session, so it no longer needs its run.
Deleting a session (or expiring old call records) **detaches** the rows instead of losing them. Old "earlier run"
remainders become ledger rows once, so the Settings report and the day limit read the same rows and nothing else. A
deleted session shows as "Deleted session" among the costliest, as text that cannot be clicked. After it: delete a
researched session and Today / This month / Total, the sources and the stages do not move, and the day limit still
counts what that session spent.
**The owner can try:** the plan's Manual try-out, steps 1–5 (run research, check the "From photos" chips and "What
research saw", delete a test session, confirm AI spending is unchanged, optionally the day limit).

## What planning found beyond the prompt (verified in code)
1. **Two more numbers come back from the model** besides a read's `photos`: Observe's `marking_photos` (positions → the
   Labels units, `stages.rs:991–1003`) and a Condition note's `photo` (position → `Observation.photo_id`,
   `parse_note` `:389–420`). Both move to labels (EK1A). Labels returns no number. Decide's evidence and the writer
   only **receive** labels and return texts through `map_mentions`.
2. **The version bump alone does not stop reuse of a Condition look.** The Condition unit identity (MC-A7 table,
   `stages.rs:252–259`) holds no `instructions_version`, and `Ctx::reuse` copies units in every run but `manual`. EK1A
   adds a precondition: copy an Observe or Condition unit only from a run with the same `instructions_version` (W1
   precedent). Row CR4·C4(a), with a version-5 control. **Book row for the orchestrator:** 08B MC-A7 reuse does not say
   this; CR4 adds the row to guide `01_product.md` §Book pending updates (master plan §8).
3. **Observe's table is built from the photos rendered, not the photos sent** (`:961` vs `sent_ids` `:976–981`). EK1A
   narrows it to the photos sent (A35 (10) "not among the photos it was sent"), which also narrows PM2's wording for
   Observe and Condition (stated in EK1A).
4. **SQLite reuses the newest deleted ids** (`sessions`, `research_runs`, `research_calls`: `INTEGER PRIMARY KEY`
   without `AUTOINCREMENT`). With the v1 ledger keyed by `call_id`, a new call that reuses a deleted (or expired) call's
   id **overwrites the paid row's cost** through the upsert while keeping its old run, stage and date. A reused run or
   session id would adopt old rows. This affects CR1's code today. Hence SP1 v2: a surrogate key; `call_id`, `run_id`
   and `session_id` are nullable and stay set only while the row they name exists. The ledger is rebuilt once in
   `schema::ensure`. Rows CR4·C5(b) (the retention path) and C8(c) (the delete path) assert the reuse as a precondition.
5. **The delete's schema check** (`a17_delete_session.rs::dangling`) fails on any `research_*`.`*run_id` or
   `session_id` that names a deleted row. Detaching (NULL) plus a `deleted_session` **number** (given at deletion,
   never an id) keeps A17's rule and its check without an exemption. The a17 fixture gains one ledger row so the check
   covers the ledger. `session_delete.rs`'s header comment is adjusted to say why the ledger is detached, not deleted
   (it holds money only: no photo, request, response, text or image).
6. **"Earlier runs" of a deleted session would also drop.** v1 computes them from `research_runs`. SP1 v2's backfill
   turns every run remainder into a stage-less ledger row once. After that the report needs no runs at all, and every
   later cost change writes its row (SP2).
7. **A test builds the day-limit state by hand** (`lifecycle.rs::a13_c8a`, `insert_call` + `end_call`, no ledger
   row). Its fixture records the ledger row. It is listed among the changed tests with the others (p01 column list,
   a17 fixture, `cr1_spending` helper/c7a/c7d, inline `cr1_c7e`/`c7f`; for U1 the scripted replies and expected
   requests that carry positions or version 4).
8. **External fact (rule 17), no row:** OpenAI strict structured outputs accept `description` on a property. Grounded
   in the public contract: the canonical strict function-calling example carries descriptions, and structured
   outputs share that schema subset. Our `check` ignores the keyword. I could not re-confirm it live (web search was
   not permitted in this session). A refusal would show as a failed Observe call on the owner's first run, which
   try-out step 2 covers. Stated in the plan's Notes.

## Choices made (smallest option; the narrative states them)
- Orphans from before CR4 (sessions deleted under CR1–CR3) count in every period and stage as source Research, in no
  session entry (their run is gone).
- One "Deleted session" entry per deletion (two deleted sessions are two lines), ties after live sessions.
- Request entries lose `index` entirely (labels only), so nothing invites a position.
- The ignored-marking detail line becomes `marking label <items> ignored: not among the photos sent`. It never reads
  "photo <digit>", so PM1's check holds.
- The replay tool is unchanged (a pre-CR4 recording replays its own old instructions; the tool compares values).

## For the orchestrator
- Launch: `PSM_IMPLEMENTER=claude tools/pipeline/run_phase.sh phase CR4_photo_numbers_and_paid_cost` after CR3's
  Tracker line (APPROVED, verified).
- Book folds after approval (not done here): 08B MC-A7 reuse precondition (EK1A); MC-A11's "each row carries its own
  source and session" is met as SP1 v2 states it (a deleted session's rows keep a deletion number, not its id).
- Counts: CR4 10 criteria, 22 rows; track totals 4 milestones, 13 units, 44 criteria, 171 rows (grep over the four
  plan files).
