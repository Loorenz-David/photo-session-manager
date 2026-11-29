---
phase: CR4_photo_numbers_and_paid_cost
title: One numbering for photos — the model names the photos behind each value, its marking photos and its condition notes by their form numbers (1…n, C1…Cn), never by their place in the list it was sent, and a number not among the photos sent names no photo; and paid AI cost stays counted — deleting a session never lowers Settings → AI spending nor today's spend that the day limit checks, the deleted session showing as "Deleted session"
difficulty: medium
projection: no
depends_on: [CR3_photos_while_checking]
blocked_on: none
---
# CR4 — Photo numbers and paid cost (changelog A35 follow-up (10), (11))

**Tracker:** APPROVED (2026-11-29, opus) — review r1 APPROVED_WITH_NOTES: perimeter = U1 `c4bae657` + U2 `b53e07b4` + closing `cbfa2381`, all paths declared (2 deviations disclosed under perimeter rule (a)/(b)); review-mode checks green (engine 14/14, spending lib 4/4, suite 13/13, settings Vitest 141/141, typecheck); all 22 rows have a boundary test that fails on a wrong outcome (plan arithmetic re-derived: 3 000 / 3 070, smallest call id); EK1A texts, labels-only requests, table of the photos sent, version 5 + reuse precondition, SP v2 ledger/backfill/detach/one reader read against §5; H1–H8 hold; 3 backlog notes.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
Changelog **A35 follow-up** (owner 2026-11-29, after the CR3 review):
(U1) **one numbering** (A35 (10)): every photo the model names in its answer (a read's photos, the marking photos, a
Condition note's photo) is a PN1 label (`"1"`…, `"C1"`…), the same label it is given and uses in its texts, mapped to
a photo through the call's table of the photos sent; a label not in that table, or a number that is not a label
string, names no photo; nothing in a request gives a photo a list position; `INSTRUCTIONS_VERSION` 5, and no photo
look committed under an earlier version is reused (§5 EK1, EK1A).
(U2) **paid cost stays** (A35 (11)): each cost-ledger row carries its own source and session, is detached (not
deleted) when its call, run or session goes, and the old run remainders become ledger rows once; the Settings report
and today's spend for the day limit both read the ledger alone; a deleted session shows as "Deleted session", not
openable (§5 SP1–SP6).
**Not here:** value or confidence rules (MC-A4 unchanged); the evidence display (CR3 EK4 unchanged); the export of
research files; any other backlog note (the owner: "after those two we will be ready"); the replay tool (Notes).

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 2 units, in order; after each, its **Unit test commands**, then a `CHECKPOINT (not approved):`
commit of that unit's paths. Row ids `CR4·C<n>(<row>)`; tests named after their row (`cr4_c2a_<slug>`). Open details:
A35 (10)/(11) first, then `master_plan_corrections.md` §5 (EK1, EK1A, SP) and §6, then the smallest option; recorded
under **Assumptions**. §3's Perimeter rule applies. Reviewer notes:
`docs/implementation/backlog_corrections/CR4_photo_numbers_and_paid_cost.md`. **Implementer: Claude** (the orchestrator
launches with `PSM_IMPLEMENTER=claude`; owner 2026-11-28 "you can continue using claude"); no `implementer:` key.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | One numbering: labels in, labels out, version 5, no reuse across it (EK1, EK1A; A35 (10)) | 4 | 9 | yes (Rust research crate, guide) |
| U2 | Paid cost stays: ledger rows that need no run, detached on delete, one read for report and day limit (SP1–SP6; A35 (11)) | 6 | 13 | yes (Rust research + infra + desktop DTO, TypeScript, guide) |
| **Total** | | **10** | **22** | |

## Read first (whole milestone)
`docs/process/flow.md` (§4, §4A, §6, §7A, §10) · `master_plan_corrections.md` §3, §4.3, **§4.5, §5 PN, PM, EK (EK1
amended, EK1A), SP (amended)**, §6, §8, §9 · changelog **A35** whole, then its **follow-up (10), (11)** · book `08B`
MC-A4 (its A35 (10) clause), MC-A7 (units, identities, reuse), MC-A8 (cost, the day; its A35 (11) sentence), MC-A11
(the ledger; "Paid cost stays") · plans `CR3_photos_while_checking.md` U2–U3 (labels, tables, EK1 as first built),
`CR1_quick_fixes.md` U3 (the ledger and report as first built) · backlog `backlog_corrections/CR3_photos_while_checking.md`
(first note) and `CR1_quick_fixes.md` (first note) · guide `02_architecture.md` §Research, `03_rules_and_principles.md`
(research rules), `04_change_impact.md` (Delete session row; research cost-write row).

## What planning found (the causes; each unit fixes its own)
- **(10) Two numberings in one call.** `OBSERVE` (`crates/research/src/stages.rs:48–55`) lists photos "by its index"
  and asks for "the indexes of the photos that show a label"; `CONDITION` (`:65–68`) asks for a note "per photo, by its
  index"; the read's `photos` has no description (`adapters/openai/schema.rs:101–111`, items `integer`); the input
  entries carry `index` beside `label` (`stages.rs:951–959`, `:1434`, `:1486`). `reads()` (`:329–358`), the
  `marking_photos` loop (`:991–1003`) and `parse_note` (`:389–420`) map **integers as positions** of the photos sent,
  while `MENTION_RULE` (appended at `:153`) tells the model to name photos by **label**. In CR3's own fixture the
  Observe order sent is labels "1","2","4","3" (`tests/engine/cr3_mentions.rs:166–169`), so position 4 is label "3":
  a read the model gives as "photo 4" lands on the wrong photo and "From photos" shows wrong chips. No test could see
  it: the fake model answers what the test scripts.
- **(10) The table already exists, but is built too wide.** PM2's `label → id` table of Observe is built from the
  photos rendered (`ctx.table_of(&rendered_ids)`, `:961`) before the gateway drops photos removed since (`gateway.rs:236–243`,
  MC-A5); the photos actually sent are `sent_ids` (`:976–981`). A label of a dropped photo must name nothing (A35 (10)
  "not among the photos it was sent").
- **(10) Other numbers the model returns.** Observe's `marking_photos` (positions → the Labels units) and a Condition
  note's `photo` (position → `Observation.photo_id`, "What research saw") are photo numbers carried back; both move to
  labels. Labels returns no photo number (its one photo is known; `text` already passes `map_mentions`). Decide only
  **receives** labels (`decide.rs:209–222`, EK3) and returns reasons through `map_mentions` (`:310–324`). The writer
  receives `[photo C<n>]` and returns texts through `map_mentions` (`writer/run.rs:926`). Nothing else returns a number.
- **(10) The version bump alone does not stop reuse of a Condition look.** `INSTRUCTIONS_VERSION` (`config.rs:21`) is in
  the Observe identity (`stages.rs:234–247`) and the Labels identity (`:1404–1410`), **not** in the Condition identity
  (`:252–259`, as MC-A7's table defines it). `Ctx::reuse` (`:529–569`) copies a unit whose fingerprint matches in any
  run but `manual` (an arranged retry after a failed run, a `look` run, an older build's follow-up). A Condition unit
  committed under version 4 (reads' photos mapped as positions) would be copied under 5. Precedent for a reuse
  precondition outside the identity: W1's "a photo look committed before the note existed is looked at again"
  (`:551–555`).
- **(11) Delete drops paid cost from both readers.** `session_delete.rs:103–150` (infra) deletes the session's
  `research_runs` and their `research_calls`; the ledger rows stay but (a) `spending::report` skips a row whose run is
  gone (`spending.rs:155–158`) and (b) today's spend reads `research_calls` (`store::call_costs`, `store.rs:505`;
  `runs.rs:153–157`). Old run remainders ("Earlier runs") are computed from `research_runs` (`spending.rs:164–175`), so
  a deleted session's earlier-run cost goes too.
- **(11) Ids come back.** `sessions`, `research_runs` and `research_calls` are `INTEGER PRIMARY KEY` without
  `AUTOINCREMENT` (`infra/sqlite/migrations/002_domain.sql:23–24`, `research/src/store.rs:16–17, 51–52`): SQLite gives
  a new row max(rowid)+1, so deleting the newest rows hands their ids to the next rows (SQLite "ROWIDs and the
  INTEGER PRIMARY KEY", the default algorithm without AUTOINCREMENT). Then a new call reusing a deleted (or expired:
  retention, `retention.rs:50–75`) call's id hits the ledger's `ON CONFLICT(call_id) DO UPDATE SET cost_micro_usd`
  (`store.rs:330–340`) and **overwrites the paid row's cost** while keeping the old row's run, stage and date; a
  reused run id adopts the old rows; a reused session id would show a deleted session's cost under a new item. So a
  ledger row may name a call, run or session only while that row exists.
- **(11) The delete's schema check.** `a17_delete_session.rs::dangling` (`:81–157`) fails on any `research_*` column
  ending in `run_id` or any `session_id` column that still names a deleted row. Detaching (setting them NULL) keeps the
  check whole without an exemption; the grouping key of a deleted session is a new column the check does not match
  (`deleted_session`, a number given at deletion, never an id).
- **(11) Tests that build ledger state by hand.** `lifecycle.rs::a13_c8a` (`:321–376`) inserts a call with
  `insert_call` + `end_call` and no `record_call_cost`: with today's spend read from the ledger its fixture must record
  the ledger row (the gateway always does, SP2).

## Shared for all units
- **Rust boundaries:** the research `Harness` (`crates/research/tests/engine/harness.rs`; `FakeModel` scripted replies
  and its request log; `queue_follow_up`, `first_arranged_run`-style helpers as `photo_look.rs` uses them) for the
  engine; `TestApp::with_research()` (`crates/testkit`) for the app seam, where `psm_integrations::session_delete::delete`
  (as `a17_delete_session.rs` calls it) and `a.app.research` (`ResearchApi`: `spending`, `arranged`, `status`) are
  reachable and `a.set_research_settings` sets `max_cost_per_day`.
- **Photo fixture F** (as CR3): Main 10 (position 2), 11 (position 1); unreviewed 20 (`captured_at` 9), 21
  (`captured_at` 5); Condition 30 (position 2), 31 (position 1). PN1: 11 "1", 10 "2", 21 "3", 20 "4", 31 "C1", 30 "C2".
  The Observe order sent (photo plan) is 11, 10, 20, 21 = labels "1","2","4","3" (`cr3_mentions.rs:166–169`); the
  Condition order sent is 31, 30 = "C1","C2". Ids are the fixture's own (the test maps them as CR3's tests do).
- **Core mechanisms** (the only unit tests, flow §4): `spending::report` (U2, rows C7). U1 adds none (its mapping is
  proven at the engine boundary).

## Unit 1 — One numbering (A35 (10); EK1, EK1A)

**Unit id:** `CR4·U1` · **Rows:** CR4·C1–C4 · **Changes app files:** yes (Rust research crate, guide)

### Goal
Requests give photos by label only (no `index`); `OBSERVE` and `CONDITION` say so (texts in §5 EK1A); the schema's
read `photos`, `marking_photos` and the Condition note's `photo` are label strings with descriptions; each call's table
is the labels of the photos **sent**; `reads`, the marking loop and `parse_note` map labels through it and ignore
anything else; `INSTRUCTIONS_VERSION` 5; a photo look is reused only from a run of the same instructions version.

### Read first
`crates/research/src/{stages.rs (OBSERVE, CONDITION, Ctx::table_of, map_note, reads, parse_note, observe, labels,
condition, Ctx::reuse), adapters/openai/schema.rs (photo_read_naming_photos, note, schema_for, check), config.rs
(INSTRUCTIONS_VERSION, from_snapshot)}` · tests `crates/research/tests/engine/{cr3_mentions.rs, cr3_evidence.rs,
photo_look.rs, w1_note.rs, stages.rs}`.

### Files
New: `crates/research/tests/engine/cr4_photo_numbers.rs` (+ `mod cr4_photo_numbers;` in `engine/main.rs`). Edited:
`crates/research/src/{stages.rs, adapters/openai/schema.rs, config.rs}`. **Earlier tests expected to change** (only
where a scripted reply or an expected request carries a position, the old instruction text or version 4; each listed in
the handoff): engine `cr3_mentions.rs` (C6(a) input entries lose `index`; `marking_photos` as labels; C7(b) version 5),
`cr3_evidence.rs` (reads' `photos` as labels; C9(e) becomes a label not sent), `photo_look.rs` (input entries; marking
labels; the "marking index … ignored" detail; `a26_c7a` schema/answer), `stages.rs` (marking labels), `w1_note.rs`
(Condition input entries; note `photo` labels); testkit `research/cr3_evidence_seam.rs` (read `photos` label);
inline `stages.rs::w1_parse_note_rules` and `schema.rs` tests that pin `photos`/`photo` as `integer`. Guide:
`02_architecture.md` §Research (labels in and out of every photo call; the table of the photos sent; the reuse
precondition), `03_rules_and_principles.md` (research: one numbering), `04_change_impact.md` (the AI-text-with-photos
row: photo references the model returns are labels), `01_product.md` §Book pending updates (one row: MC-A7 reuse of a
photo look needs the same instructions version).

### Core mechanisms
None (rows at the engine boundary).

### Ordered tasks
1. Inputs: drop `index` from the Observe, Condition and Labels `photos` entries (Observe `{label, role}`, Condition and
   Labels `{label}`); `OBSERVE`, `CONDITION` as EK1A; `INSTRUCTIONS_VERSION` 5.
2. Schema: read `photos` and `marking_photos` = arrays of strings, the Condition note's `photo` = string, each with
   EK1A's description; `check` follows (it already ignores `description`).
3. Mapping: one table per call = labels of the photos sent (after the gateway's drop); `reads`, the marking loop and
   `parse_note` take that table; a non-string element or a label not in the table names nothing; repeats once; the
   ignored-marking detail text of EK1A; note mentions use the same table.
4. Reuse: `Ctx::reuse` copies an Observe or Condition unit only when the earlier run's snapshot
   `instructions_version` equals this run's (EK1A).
5. Tests; changed tests; guide.

### Criteria (4 criteria, 9 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR4·C1(a) | the model requests (FakeModel log) | a run on fixture F (Main and unreviewed observed, Condition looked at, a marking on photo 21) | Observe input `photos` = `[{"label":"1","role":"wide"},{"label":"2","role":"closer"},{"label":"4","role":"closer"},{"label":"3","role":"closer"}]`; Condition `[{"label":"C1"},{"label":"C2"}]`; the Labels request for 21 `[{"label":"3"}]`; no entry of any request has a key `index` | EK1A (labels in), A35 (10) ("never by their place in the list") |
| CR4·C1(b) | `schema_for` / `check` | an Observe request with `photos`; a Condition request | the read's `photos` = `{"type":"array","items":{"type":"string"},"description":<EK1A read text>}`; `marking_photos` = the same shape with EK1A's marking text; the Condition note item's `photo` = `{"type":"string","description":<EK1A note text>}`; `check` accepts a reply whose read has `"photos": ["2"]` and refuses `"photos": [2]` with `$.reads.<key>.photos[0] is not of type string` | EK1 (schema description), EK1A |
| CR4·C1(c) | the model requests; the run's snapshot | the run of (a) | the Observe request's instructions = `OBSERVE` + " " + `MENTION_RULE` with EK1A's `OBSERVE` text exactly, the Condition request's likewise; neither contains the word "index"; the run's `settings_snapshot.instructions_version` = 5 | EK1A, MC-A7 |
| CR4·C2(a) | stored value (engine run) | a visible field (the woods field, as CR3·C9 uses): Observe reply read `{value: ["Teak"], sure: true, photos: ["2","4"]}`, no listings | the value written as MC-A4's visible row "v, sure; `w` none" (Teak, `medium`); `ai_evidence` = `{photos, [10, 20]}` (a position reading would give `[10, 21]`) | EK1 (labels mapped through the table), A35 (10) |
| CR4·C2(b) | stored value | as (a) with `photos: [2, "9", "C1"]` (an integer; a label no photo has; a label of a photo not sent to Observe) | `ai_evidence` = `{photos, []}`; value and confidence as (a) | EK1 ("a label not in that table names no photo"), A35 (10) |
| CR4·C2(c) | stored value | a condition field: Condition reply read `{value, sure: true, photos: ["C2"]}`; then (a second run) `photos: [2]` | first: `ai_evidence` `{photos, [30]}`, confidence `medium`; second: `{photos, []}`, confidence `medium` | EK1, MC-A4 (condition rows unchanged) |
| CR4·C3(a) | the Labels units and the Observe step | Observe reply `marking_photos: ["4"]`; then (a fresh harness) `marking_photos: ["7"]` | first: exactly one Labels request, unit key `photo:20`, its step summary "Read the marking on [[photo:20]]"; second: no Labels request, and the Observe step's detail has the line `marking label 7 ignored: not among the photos sent` | EK1A (marking labels), PM1 |
| CR4·C3(b) | the product note's observations (`ResearchApi` note / the committed stage 6 note) | Condition reply note entries `{photo: "C2", text: "scratch", keys: []}`, `{photo: 2, text: "dent", keys: []}`, `{photo: "", text: "wear", keys: []}` | their `photo_id` are 30, null, null | EK1A (note photo label), A35 (5) ("What research saw") |
| CR4·C4(a) | stage outputs and the FakeModel log | fixture F: a finished arranged run (Observe and Condition committed); its stored `settings_snapshot.instructions_version` set to 4; then `queue_follow_up` and `tick`; **control** (fresh harness): the same with the snapshot left at 5 | with 4: the log has one more Observe and one more Condition request, and the new run's `observe` and `condition` outputs have `reused_from_run_id` = None; with 5: no new Observe or Condition request and both outputs have `reused_from_run_id` = the first run | EK1A (reuse precondition), MC-A7, A35 (10) |

### Delegated choices
How the table of the photos sent is passed to `reads` / `parse_note` (a slice of `(label, id)`; `Ctx::table_of(&sent_ids)`) ·
whether the ignored marking keeps the given text verbatim (a string label as given, a non-string as its JSON text) ·
how `Ctx::reuse` reads the earlier run's version (`store::run` + `ResearchConfig::from_snapshot`; a snapshot that cannot
be read counts as a different version: no reuse).

### Notes
- The old one-photo Observe schema (input without `photos`, a replay of a pre-R12 run) is unchanged.
- The replay tool (`crates/research-tool/src/replay.rs`) re-sends a recorded request with today's schema: a run recorded
  before this change carries the old instructions and `index` entries, so its replies' `photos` would be read as labels
  only by an engine, never by the tool (the tool compares values, not photos). Not changed here.
- A photo dropped by the gateway between the render and the call keeps its entry (and label) in the input but is not in
  the call's table: a reply naming it names nothing. No row (the drop needs a photo deleted inside the call's first
  transaction); the contract states it and the reviewer reads it.
- OpenAI's strict structured outputs accept `description` on a property: the public contract's canonical
  function-calling example is a `"strict": true` schema whose properties carry `description`, and structured outputs
  share that schema subset. No row tests the provider (rule 9); a refusal would show as a failed Observe call on the
  owner's first run (try-out step 2).

### Unit test commands
`cargo test -p psm-research --test engine cr4_photo_numbers::` · `cargo test -p psm-research --test engine --
cr3_mentions:: cr3_evidence:: photo_look:: w1_note:: stages::` · `cargo test -p psm-research --lib --
adapters::openai::schema stages::` · `cargo test -p psm-testkit --test suite research::cr3_evidence_seam::` ·
`cargo clippy -p psm-research --all-targets -- -D warnings`

## Unit 2 — Paid cost stays (A35 (11); SP1–SP6)

**Unit id:** `CR4·U2` · **Rows:** CR4·C5–C10 · **Changes app files:** yes (Rust research + infra + desktop, TypeScript, guide)

### Goal
The ledger's new shape (SP1) and its one-time backfill (copied rows, orphans, run remainders); the write rule fills
source and session (SP2); retention and the delete detach rows (SP2A); the report and today's spend read the ledger
alone (SP4, SP5); `SessionSpend.session_id` is optional and the UI shows "Deleted session" as text (SP6).

### Read first
`crates/research/src/{store.rs (TABLES, record_call_cost, call_costs, delete_call), schema.rs, spending.rs, runs.rs
(today_spend, day_limit_reached), retention.rs, rules/cost.rs (day_spend), gateway.rs (the three record_call_cost
sites)}` · `crates/infra/src/sqlite/session_delete.rs` · `apps/desktop/src-tauri/src/commands/research.rs`
(`SessionSpendDto`) · `apps/desktop/src/features/settings/SpendingSection.tsx` · tests
`crates/research/tests/engine/{cr1_spending.rs, lifecycle.rs (a13_c8a)}`, `crates/testkit/tests/suite/{a17_delete_session.rs,
p01_storage_identity.rs (c1a), research/r7_export_schedule.rs}`, `apps/desktop/src/features/settings/__tests__/cr1_spending.test.tsx`.

### Files
New: `crates/research/tests/engine/cr4_ledger.rs` (+ `mod` line in `engine/main.rs`),
`crates/testkit/tests/suite/research/cr4_paid_cost.rs` (+ line in `research/mod.rs`),
`apps/desktop/src/features/settings/__tests__/cr4_deleted_session.test.tsx`. Edited:
`crates/research/src/{store.rs, schema.rs, spending.rs, runs.rs, api_impl.rs}`, `crates/infra/src/sqlite/session_delete.rs`
(detach + its header comment), `apps/desktop/src-tauri/src/commands/research.rs` (+ bindings),
`apps/desktop/src/features/settings/SpendingSection.tsx`. **Earlier tests expected to change** (fixture or signature
only; listed in the handoff): `p01_storage_identity::c1a` (the ledger's column list), `a17_delete_session` (its fixture
gains one ledger row for the deleted run, so the schema check covers the ledger; its assertions unchanged),
`cr1_spending.rs` (`ledger()` reads `call_id` as `Option`; `c7a` reads today's spend from the ledger function; `c7d`
builds its run-without-calls before the backfill), `spending.rs` inline `cr1_c7e`/`cr1_c7f` (the report's new inputs),
`lifecycle.rs::a13_c8a` (its hand-made call records its ledger row with `store::record_call_cost`). Guide:
`01_product.md` §Research assistant (the AI spending line), `02_architecture.md` §Research (the ledger line and the
tables list), `03_rules_and_principles.md` (research: paid cost is never lowered), `04_change_impact.md` (the Delete
session row: the ledger is detached, not deleted; the cost-write row: source and session filled; the retention path).

### Core mechanisms
`spending::report` (rows C7).

### Ordered tasks
1. SP1: the new shape and its one-time backfill in `schema::ensure` (rebuild of the old shape, or creation where absent;
   copied rows, orphans, remainders), idempotent.
2. SP2/SP2A: `record_call_cost` fills `run_id, session_id, source` from the call's run; `store::delete_call` detaches
   the call's ledger row; `session_delete.rs` detaches the session's rows with a new `deleted_session` number.
3. SP4/SP5: `spending::read` and `report` over the ledger alone; `today_spend` over the ledger (`call_costs` replaced).
4. SP6: `SessionSpend.session_id: Option<i64>`, the DTO and bindings; `SpendingSection` shows "Deleted session".
5. Tests; changed tests; guide.

### Criteria (6 criteria, 13 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR4·C5(a) | the ledger (engine, gateway calls) | three runs of the harness session, triggers `arranged`, `write`, `browse`, one scripted gateway call each (costs 600, 300, 200; stages observe, write, read) | three ledger rows, each `(call_id, run_id, session_id, source, stage, started_at, cost_micro_usd)` = the call's id, run, the run's session, `research` / `writer` / `search_window`, the call's stage, `started_at` and cost; `deleted_session` NULL | SP2, SP3 |
| CR4·C5(b) | the ledger after retention | one run; its newest call A (cost 400); `purge_expired(now + 40 days)`; then a call B (cost 90) whose id equals A's (asserted) | A's row: `call_id` NULL, its run, stage, `started_at` and cost 400 kept; B's own row with cost 90; `spending().total.total_micro_usd` = 490 | SP2A (retention detaches), A35 (11) |
| CR4·C6(a) | the ledger after `schema::ensure` | old-shape table (CR1's five columns) holding: row P (call c1 of run R1, `write`, harness session, cost 700; c1 and R1 exist, R1's cost 700); row O (call 9 001, run 9 999 that does not exist, stage read, 250); row Q (run R1, but `started_at` before R1's `queued_at`, stage observe, 40) | P → `call_id` c1, `run_id` R1, `session_id` the session, `source` writer, stage write, 700; O → `call_id`, `run_id`, `session_id`, `deleted_session` NULL, `source` research, stage read, 250; Q → the same detached shape as O, stage observe, 40 | SP1 backfill (orphans: source Research, no session) |
| CR4·C6(b) | same | run R2 (`arranged`, `started_at` t2, cost 1 000) with one old row of 600; run R3 (`look`, never started, `queued_at` q3, cost 300) with no row | a row `(NULL, R2, session, research, stage NULL, t2, 400)`; a row `(NULL, R3, session, research, stage NULL, q3, 300)`; for every run, Σ its rows = its `cost_micro_usd` | SP1 (remainders become ledger rows), invariant SP |
| CR4·C6(c) | same | `schema::ensure` again after (a) and (b) | every ledger row and column identical to after the first ensure | SP1 (idempotent) |
| CR4·C7(a) | `spending::report` (pure; `Local`; now = today 12:00) | rows: session 5 research observe today 600; session 5 writer write today 300; deleted 1 search_window read today 200; deleted 2 research decide before this month 1 000; no session research condition today 100; session 5 research stage None before this month 50; sessions `[(5, "Chair", "C-1")]` | today = month: total 1 200, sources [700, 300, 200], stages [observe 600, read 200, condition 100, write 300], earlier 0; total: 2 250, sources [1 750, 300, 200], stages [observe 600, read 200, condition 100, decide 1 000, write 300], earlier 50; sessions `[(None, "", "", 1 000), (Some(5), "Chair", "C-1", 950), (None, "", "", 200)]` | SP4, SP5 |
| CR4·C7(b) | `spending::report` | totals: live 1 = 500, live 3 = 500, deleted 1 = 500, live 4 = 900, deleted 2 = 100, live 6 = 50 | sessions in order: 4 (900), 1 (500), 3 (500), deleted (500), deleted (100); live 6 left out | SP5 (order: greater first; ties live by id, then deleted by deletion number; 5 kept) |
| CR4·C8(a) | `ResearchApi::spending` around the app's delete (`TestApp::with_research`) | session K (kept): one `arranged` run, call 500; then session S (newest): `arranged` run calls observe 1 200 + decide 800, a `write` run call 300, a `browse` run call 200, all today, runs ended; report R1; `session_delete::delete(S)`; report R2 | R2.today = R1.today, R2.month = R1.month, R2.total = R1.total (each `Period` equal: total 3 500; sources Research 2 500, Writer 300, Search window 200; stages); R1.sessions = `[(Some(S), …, 2 500), (Some(K), …, 500)]`, R2.sessions = `[(None, "", "", 2 500), (Some(K), …, 500)]` | SP2A, SP4, SP5, A35 (11) ("never lowers"; "Deleted session") |
| CR4·C8(b) | the ledger table | after (a), delete a second session S2 (one call 100) | S's four rows: `call_id`, `run_id`, `session_id` NULL, `deleted_session` 1; S2's row `deleted_session` 2; no ledger row has a `run_id` of a deleted run or a `session_id` of a deleted session | SP2A, A17 (nothing names a deleted row) |
| CR4·C8(c) | report after id reuse | after (a): a new session whose id equals S's (asserted; S was the newest), a run in it with one call of 70 whose call id equals the largest of S's deleted call ids (asserted) | the deleted entry still 2 500; the new session's own entry `(Some(S), <its name>, <its sku>, 70)`; `total.total_micro_usd` = 3 570 | SP1 (rows name live rows only), A35 (11) |
| CR4·C9(a) | the day limit (app seam) | after (a)'s delete, `max_cost_per_day` = "0.0035" (3 500 micro-USD = today's spend); a session B with one main photo and no run (A19: K's finished run means arranging K queues nothing) `arranged`, `tick` | `spending().today.total_micro_usd` = 3 500; B's queued run stays `queued`; B's status names the prerequisite `DayLimit` ("Day limit reached") | MC-A8 (A35 (11) sentence), SP4 |
| CR4·C9(b) | same | as (a) with `max_cost_per_day` = "0.003501" | the run leaves `queued` | MC-A8, SP4 (`today.total` equals today's spend) |
| CR4·C10(a) | `SpendingSection` (Vitest, `researchSpending` mocked) | `sessions` = `[{session_id: 12, name: "Chair", sku: "C1-281126", micro_usd: 2 500 000}, {session_id: null, name: "", sku: "", micro_usd: 1 200 000}]` | first item a button "Chair · C1-281126 $2.50" (click sets `#/session/12`); second item's text "Deleted session $1.20" with no button inside it | SP6, §6, A35 (11) ("not openable") |

### Delegated choices
Whether the backfill maps source in Rust (`Source::of`, the one SP3 mapping) or reads triggers and maps them there (one
mapping either way, never a second `CASE` copy) · the rebuild technique (create the new table, copy, drop, rename, in
one transaction, guarded by the absence of the `source` column) · whether `report` keeps `RunCost` (it no longer needs
runs) · the React key of a deleted row (its index) · whether `store::call_costs` is renamed or replaced (one function
for today's spend over the ledger).

### Notes
- Rows already orphaned before this version (a session deleted under CR1–CR3) count in every period and stage, with
  source Research and no session entry: their run is gone, so neither source nor session can be known.
- A session deleted by a build without the new shape (research not wired) leaves its old-shape rows; the next ensure
  treats them as orphans.
- The earlier-run line of the report stays ("Earlier runs (not split by stage)") and now reads the stage-less ledger
  rows; after the backfill none is ever added (every cost change writes its row, SP2).

### Unit test commands
`cargo test -p psm-research --lib spending::` · `cargo test -p psm-research --test engine -- cr4_ledger:: cr1_spending::
lifecycle::` · `cargo test -p psm-testkit --test suite -- research::cr4_paid_cost:: a17_delete_session::
p01_storage_identity::` · `cargo test -p psm-desktop export_bindings` · `cd apps/desktop && npx vitest run
src/features/settings` · `npm run typecheck` · `cargo clippy -p psm-research -p psm-infra --all-targets -- -D warnings`

## Guide files (flow §7A)
Named per unit above. In short: `01_product.md` (§Research assistant: AI spending survives a deleted session, shown as
"Deleted session"; §Book pending updates: the MC-A7 reuse precondition), `02_architecture.md` (§Research: labels in and
out, the call's table of the photos sent, the reuse precondition; the ledger's columns, backfill, detaching and its two
readers), `03_rules_and_principles.md` (research: one numbering; paid cost is never lowered), `04_change_impact.md`
(AI text with photos; Delete session; research cost write; retention).

## Closing gate (once, after the last unit)
`cd apps/desktop && npm run build` (first) · `cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D
warnings` · `cargo fmt --all -- --check` · `tools/sidecar/build.sh --stub --test` · `cd apps/desktop && npm run
typecheck` · `npm test`. One command at a time.

## Review mode
The reviewer reads the units in order and runs, once: `cargo test -p psm-research --test engine -- cr4_photo_numbers::
cr4_ledger::` · `cargo test -p psm-research --lib spending::` · `cargo test -p psm-testkit --test suite --
research::cr4_paid_cost:: a17_delete_session::` · `cd apps/desktop && npx vitest run src/features/settings` · `npm run
typecheck`. Only B1–B4 block. Also check, by reading: no request of any stage gives a photo an `index`; every photo
number the model returns (read `photos`, `marking_photos`, a note's `photo`) is mapped through the table of the photos
**sent** and nothing else; `OBSERVE`/`CONDITION` and the three descriptions are EK1A's text; `INSTRUCTIONS_VERSION` is 5
and the reuse precondition covers Observe and Condition; every ledger column naming a call, run or session is NULL or
names a live row (SP invariant); the report and the day limit read the same ledger rows; the session delete still
leaves no row naming a photo or a request; the changed tests are exactly those listed. Notes go to
`docs/implementation/backlog_corrections/CR4_photo_numbers_and_paid_cost.md`.

## Manual try-out (the narrative is built from this)
On this Mac, the app built from this branch, with the real data:
1. Open Settings → AI spending and note Today, This month and Total.
2. Open a session with several photos, Research → Run again. When it finishes, open a suggestion's AI popover: "From
   photos …" shows the numbers of the photos that really show the value (hover a chip: the photo shows it). Check
   "What research saw": each condition note sits on the right photo.
3. Back in Settings → AI spending: the totals grew by the run's cost (the research panel shows "Cost …").
4. Delete a test session that was researched (⋯ → Delete session). Settings → AI spending: Today, This month, Total, the
   sources and the stages are what they were; among the costliest sessions it reads "Deleted session" and cannot be
   clicked.
5. (Optional) Settings → Research: set the day limit just below today's total, then "Arranged — next" on another
   session: research waits with "Day limit reached", even though the session that spent it is gone. Put the limit back.

## Review log

### 2026-11-29 — implement r1 (Claude Opus 5.5, `PSM_IMPLEMENTER=claude`)
**Built.** U1 (`c4bae657`): Observe/Condition/Labels requests list photos by label only (`{label, role}`, `{label}`);
`OBSERVE`/`CONDITION` are EK1A's texts; the schema's read `photos`, `marking_photos` and the Condition note's `photo` are
strings with EK1A's descriptions (`adapters/openai/schema.rs` constants `READ_PHOTOS_DESCRIPTION`,
`MARKING_PHOTOS_DESCRIPTION`, `NOTE_PHOTO_DESCRIPTION`); one table per call = `Ctx::table_of(&sent_ids)` (after the
gateway's drop) maps reads, marking labels, note photos and note mentions (`stages::photo_of_label`); ignored marking
items give `marking label <items> ignored: not among the photos sent`; `INSTRUCTIONS_VERSION` 5; `Ctx::reuse` copies an
Observe or Condition unit only when the earlier run's snapshot has the same `instructions_version`. U2 (`b53e07b4`):
`research_call_costs` in its SP1 v2 shape with the one-time backfill in `schema::ensure` (rename the CR1 table, create,
copy, drop, one transaction, guarded by the absent `source` column); `record_call_cost` fills run, session and source
(`spending::Source::of`, the one SP3 mapping, in Rust); `store::delete_call` detaches; `session_delete.rs` detaches with a
`deleted_session` number (header comment says why); `spending::report(calls, sessions, now, tz)` and today's spend
(`store::ledger_costs`, replacing `call_costs`) read the ledger alone; `SessionSpend.session_id: Option<i64>`, DTO +
bindings; `SpendingSection` shows "Deleted session <money>" as text. Guide 01–04 updated per unit.
**Assumptions.** (1) A snapshot whose `instructions_version` cannot be read (absent, unparsable) counts as another
version (the raw JSON field is read, not `ResearchConfig::from_snapshot`, whose serde defaults would fill in today's
version). (2) Backfill step 1 keeps a CR1 row's `call_id` only when its run is kept and the call record has the same id,
run **and** `started_at` (the plan says "same `run_id`"; a call id and run id both handed out again after a delete
would otherwise name a newer call, breaking invariant SP v2). (3) Backfill step 2 writes a row for every call with none,
zero-cost calls included (cost 0; no effect on any total). (4) The Labels call keeps its one-photo table built before the
call (Labels returns no photo number; EK1A). (5) `RunCost` removed (the report no longer needs runs).
**Deviations.** (a) CR4·C8(a)/(c), C9(a)/(b): the plan's totals 3 500 / 3 570 and limits "0.0035" / "0.003501" do not match
its own fixture: the listed costs and its own sources (2 500 + 300 + 200) sum to 3 000; tests assert 3 000 / 3 070 and use
"0.003" / "0.003001" (limit = today's spend, then one micro-USD above), the row's intent unchanged. (b) CR4·C8(c): SQLite
gives a new row max(id)+1, so with K's call before S's the call id that comes back is the **smallest** of S's deleted
call ids, not the largest; the test asserts that (the outcome rows unchanged). (c) Perimeter (§3 rule (b)):
`crates/research/tests/engine/w2_writer_run.rs` `w2_c13c` (hand-made call now records its ledger row, as `lifecycle`'s
named fixture) — fixture only; (§3 rule (a)) `apps/desktop/src/services/research.ts` (`SpendingReport` =
`SpendingDto_Serialize`: specta split the DTO when `session_id` became optional). (d) U1 changed tests beyond the list's
wording, all for version 4 → 5 pins: `photo_look::a26_c6b`, `stages::a12_c1c` (fingerprint identity),
`w1_note::w1_c2b` (two lines); renamed for the new meaning: `cr3_c7b_…_instructions_version`,
`cr3_c9e_a_label_not_among_the_photos_sent_is_ignored`, `a26_c3c_a_label_not_among_the_photos_sent_is_ignored`,
`w1_c4b_a_note_photo_label_names_only_the_photos_sent` (gains a dropped-photo label → null line).
**For the reviewer.** `cargo test --workspace` stops at the first failing test program; after fixing `w2_c13c` the gate
was run once more with `--no-fail-fast` so the app suite ran (it had not). No live probe: the OpenAI acceptance of
`description` on strict schema properties is untested here (plan Notes); the owner's try-out step 2 shows it.

### 2026-11-29 — review r1 (Opus 5.5, pipeline-reviewer): APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED; checkpoints `c4bae657`, `b53e07b4`, `cbfa2381` exist. **Perimeter.** Committed paths =
the handoff's Files changed (U1 15, U2 23, closing 4); `w2_writer_run.rs` (perimeter rule (b), fixture only) and
`services/research.ts` (rule (a), specta split the DTO) disclosed. **Checks (Review mode, once).** engine
`cr4_photo_numbers:: cr4_ledger::` 14/14; `--lib spending::` 4/4; suite `research::cr4_paid_cost:: a17_delete_session::`
13/13; `vitest run src/features/settings` 141/141; `npm run typecheck` clean. The implementer's full-gate stamp stands.
**Verified correct.** No request of any stage carries `index` (Observe `{label, role}`, Condition/Labels `{label}`;
grep: no `"index"` left in `crates/research/src`). `OBSERVE`, `CONDITION` and the three schema descriptions are EK1A's
text, char for char. One table per call = `Ctx::table_of(&sent_ids)` after the gateway's drop (Observe and Condition),
and it maps reads, `marking_photos`, a note's `photo` and note mentions through `photo_of_label`. A non-string or a
label not in the table → nothing; repeats are kept once; the ignored-marking line is exact. `INSTRUCTIONS_VERSION` 5;
`Ctx::reuse` checks the earlier snapshot's raw `instructions_version` for Observe and Condition before W1's note check.
SP1 v2 shape; the rename→create→backfill→drop runs in one research transaction, guarded by the absent `source`
column. Step 1 orphans on a missing run or `started_at < queued_at`; the extra `started_at` match for keeping
`call_id` (assumption 2) is stricter than the contract and keeps invariant SP v2. Step 2 goes through
`record_call_cost`; step 3 gives the remainders. `record_call_cost` fills run/session/source by `Source::of` (the one
SP3 mapping). The three gateway cost sites are unchanged. `delete_call` detaches before deleting. `session_delete`
numbers and detaches inside its transaction, before the research tables are cleared. `deleted_session` does not match
A17's `dangling` check. `report` and `today_spend` (`ledger_costs`, the only `day_spend` caller) read the same ledger
rows. `SessionSpendDto.session_id` `Option` → `null`; `SpendingSection` renders the text "Deleted session <money>" with
no button. Each row's test discriminates: C2(a) label "4" → 20 vs position → 21; C8/C9 would fail on the pre-CR4 reads
(today's spend from `research_calls` = 500 after the delete). Assumptions 1–5 sit within §5 and the Delegated choices;
none contradicts the book. H1–H8 hold (H4: backfill idempotent, C6(c); H8: logic in the research and infra crates, the
DTO is thin). Guide 01–04 updated for both units.
**Notes** (`backlog_corrections/CR4_photo_numbers_and_paid_cost.md`): strict-schema `description` acceptance is
unproven live (try-out step 2); no remainder is rebuilt after the backfill (relies on the cost-write rule); plan
arithmetic slips (lesson for plans).
