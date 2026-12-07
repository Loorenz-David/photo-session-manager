---
plan: CR4_photo_numbers_and_paid_cost
role: implement
round: 1
state: DONE
date: 2026-11-29
actor: claude (Opus 5.5, PSM_IMPLEMENTER=claude)
---
# Handoff — CR4 photo numbers and paid cost, implement r1

## What was built
**One numbering for photos (U1, A35 follow-up (10)).** Research now names every photo by its form number (1…n,
C1…Cn) both ways. Requests list photos by label only, with no list position anywhere (Observe `{label, role}`,
Condition and Labels `{label}`). The Observe and Condition instructions are EK1A's exact texts. The answer schema asks
for labels as strings, with EK1A's descriptions, in three places: a read's `photos`, `marking_photos`, and a Condition
note's `photo`. Each label maps to a photo through the call's table of the photos actually **sent**. A number, an empty
string, or a label not in that table names no photo. A marking label that names no photo is ignored, and the Observe
step's detail says `marking label 7 ignored: not among the photos sent`. `INSTRUCTIONS_VERSION` is 5. A photo look is
reused only from a run with the same instructions version, so a version-4 Condition look (photos read as positions) is
never copied.

**Paid AI cost stays counted (U2, A35 follow-up (11)).**
- The cost ledger has a new shape: each row carries its own source (research, writer or search window) and session.
- Ledger rows are never deleted. Retention clears only the row's call link. "Delete session" clears the call, run and
  session links and gives the rows a "deleted session" number.
- The first start after this change rebuilds the old ledger table once. Rows whose run is gone become orphans (counted
  as Research, no session), and old run remainders become "earlier runs" rows.
- Settings → AI spending and today's spend for the day limit now read exactly the same ledger rows. Deleting a session
  therefore changes neither.
- Among the costliest sessions, a deleted one shows as the text "Deleted session $x.xx". It is not a button.

## Tests → criterion rows
| Row | Test |
|---|---|
| CR4·C1(a) | engine `cr4_photo_numbers::cr4_c1a_requests_give_photos_by_label_only` |
| CR4·C1(b) | engine `cr4_photo_numbers::cr4_c1b_the_schema_asks_for_labels_and_refuses_numbers` |
| CR4·C1(c) | engine `cr4_photo_numbers::cr4_c1c_the_instructions_say_labels_and_the_run_is_version_5` |
| CR4·C2(a) | engine `cr4_photo_numbers::cr4_c2a_a_read_names_its_photos_by_label` |
| CR4·C2(b) | engine `cr4_photo_numbers::cr4_c2b_a_number_or_a_label_not_sent_names_no_photo` |
| CR4·C2(c) | engine `cr4_photo_numbers::cr4_c2c_a_condition_read_names_its_photo_by_label` |
| CR4·C3(a) | engine `cr4_photo_numbers::cr4_c3a_marking_labels_give_the_labels_units` |
| CR4·C3(b) | engine `cr4_photo_numbers::cr4_c3b_a_condition_note_names_its_photo_by_label` (committed note + `assemble`) |
| CR4·C4(a) | engine `cr4_photo_numbers::cr4_c4a_a_photo_look_of_another_version_is_looked_at_again` (with control) |
| CR4·C5(a) | engine `cr4_ledger::cr4_c5a_each_ledger_row_carries_its_source_and_session` |
| CR4·C5(b) | engine `cr4_ledger::cr4_c5b_retention_detaches_the_row_and_a_reused_call_id_keeps_its_own` |
| CR4·C6(a) | engine `cr4_ledger::cr4_c6a_copied_rows_keep_live_runs_and_orphans_lose_them` |
| CR4·C6(b) | engine `cr4_ledger::cr4_c6b_run_remainders_become_ledger_rows` |
| CR4·C6(c) | engine `cr4_ledger::cr4_c6c_a_second_ensure_changes_nothing` |
| CR4·C7(a) | inline `spending::tests::cr4_c7a_the_report_reads_live_deleted_and_orphan_rows_alike` (core mechanism) |
| CR4·C7(b) | inline `spending::tests::cr4_c7b_costliest_entries_order_live_then_deleted_on_ties` (core mechanism) |
| CR4·C8(a) | suite `research::cr4_paid_cost::cr4_c8a_deleting_a_session_never_lowers_spending` |
| CR4·C8(b) | suite `research::cr4_paid_cost::cr4_c8b_deleted_sessions_leave_detached_numbered_rows` |
| CR4·C8(c) | suite `research::cr4_paid_cost::cr4_c8c_ids_handed_out_again_never_adopt_paid_cost` |
| CR4·C9(a) | suite `research::cr4_paid_cost::cr4_c9a_the_day_limit_still_counts_a_deleted_sessions_cost` |
| CR4·C9(b) | suite `research::cr4_paid_cost::cr4_c9b_just_above_todays_spend_the_run_starts` |
| CR4·C10(a) | Vitest `features/settings/__tests__/cr4_deleted_session.test.tsx` `cr4_c10a_a_deleted_session_shows_as_text_not_a_button` |

## Assumptions
1. A run snapshot whose `instructions_version` cannot be read (absent or unparsable) counts as a different version, so
   nothing is reused from it. The raw JSON field is read directly. `ResearchConfig::from_snapshot` is not used because
   its serde defaults would fill in today's version.
2. Backfill step 1 keeps an old row's `call_id` only if three things hold: the row's run is kept, and the call record
   has the same id, the same run **and** the same `started_at`. (The plan says "same `run_id`".) Without the extra checks,
   a call id and run id both handed out again after a delete would name a newer call, which breaks invariant SP v2.
3. Backfill step 2 writes a row for every call that has none, including zero-cost calls (cost 0, so no total changes).
4. The Labels call keeps its one-photo table, built before the call. Labels returns no photo number.
5. `spending::RunCost` is removed, because the report no longer reads runs.

## Deviations
- **Plan arithmetic (C8(a), C8(c), C9(a), C9(b)).** The plan's figures don't match its own fixture. It states a total of
  3 500 (and 3 570 in C8(c)), with day limits "0.0035" / "0.003501". But the listed costs, and the plan's own source
  figures (Research 2 500 + Writer 300 + Search window 200), sum to **3 000**. The tests keep the listed costs and assert
  3 000 / 3 070, with limits "0.003" / "0.003001": first equal to today's spend, then one micro-USD above. Each row's
  intent is unchanged.
- **C8(c) fixture.** SQLite gives a new row max(id)+1. With K's call written before S's, the call id that comes back is
  the **smallest** of S's deleted call ids, not the largest the plan names. The test asserts the smallest; the outcome
  assertions are unchanged.
- **Perimeter rule (b):** `crates/research/tests/engine/w2_writer_run.rs` (`w2_c13c`). Its hand-made call now records
  its ledger row, the same fixture fix the plan names for `lifecycle::a13_c8a`. It only showed up in the closing suite.
- **Perimeter rule (a):** `apps/desktop/src/services/research.ts`. `SpendingReport` = `SpendingDto_Serialize`, because
  specta split the DTO when `session_id` became optional.
- **Changed earlier tests beyond the list's wording (U1, version pins 4 → 5):** `photo_look::a26_c6b`,
  `stages::a12_c1c` (fingerprint identity), `w1_note::w1_c2b`.
- **Renamed for the new meaning:** `cr3_c7b_a_new_run_records_the_instructions_version`,
  `cr3_c9e_a_label_not_among_the_photos_sent_is_ignored`, `a26_c3c_a_label_not_among_the_photos_sent_is_ignored`, and
  `w1_c4b_a_note_photo_label_names_only_the_photos_sent` (it gains one line: the label of a photo dropped before the call
  names nothing).
- **Earlier tests changed as listed:** engine `cr3_mentions`, `cr3_evidence`, `photo_look` (incl. `a26_c7a`), `stages`
  (marking labels), `w1_note`, `cr1_spending` (`ledger()` Option, `c7a` reads `ledger_costs`, `c7d` backfills after its
  run), `lifecycle::a13_c8a`; testkit `research/cr3_evidence_seam`, `a17_delete_session` (one ledger row in the fixture;
  assertions unchanged), `p01_storage_identity::c1a` (column list); inline `stages::w1_parse_note_rules`, `schema.rs`
  tests, `spending.rs` `cr1_c7e`/`cr1_c7f`.

## Files changed
**U1:**
- `crates/research/src/{stages.rs, adapters/openai/schema.rs, config.rs}`
- new `crates/research/tests/engine/cr4_photo_numbers.rs`, plus the `mod` line in `engine/main.rs`
- engine tests `cr3_mentions.rs`, `cr3_evidence.rs`, `photo_look.rs`, `stages.rs`, `w1_note.rs`
- `crates/testkit/tests/suite/research/cr3_evidence_seam.rs`
- `docs/guide/{01_product.md, 02_architecture.md, 03_rules_and_principles.md, 04_change_impact.md}`

**U2:**
- `crates/research/src/{store.rs, schema.rs, spending.rs, runs.rs, api_impl.rs}`
- `crates/infra/src/sqlite/session_delete.rs`
- `apps/desktop/src-tauri/src/commands/research.rs`
- `apps/desktop/src/services/{bindings.ts, research.ts}`
- `apps/desktop/src/features/settings/SpendingSection.tsx`
- new `apps/desktop/src/features/settings/__tests__/cr4_deleted_session.test.tsx`
- new `crates/research/tests/engine/cr4_ledger.rs`, plus the `mod` line
- engine tests `cr1_spending.rs`, `lifecycle.rs`
- new `crates/testkit/tests/suite/research/cr4_paid_cost.rs`, plus its line in `research/mod.rs`
- `crates/testkit/tests/suite/{a17_delete_session.rs, p01_storage_identity.rs}`
- guide 01–04

**Closing:**
- `crates/research/tests/engine/w2_writer_run.rs`
- `crates/testkit/tests/suite/research/cr4_paid_cost.rs` (an unused import that clippy found)
- `docs/implementation/plans/CR4_photo_numbers_and_paid_cost.md` (the Tracker line and Review log only)
- this handoff

No mutation probes: the regime is off (flow §4).

## Checkpoint SHA
1. U1 — `c4bae657` CHECKPOINT (not approved): CR4 U1 one numbering for photos
2. U2 — `b53e07b4` CHECKPOINT (not approved): CR4 U2 paid AI cost stays counted
3. Closing — the `CHECKPOINT (not approved): CR4 closing gate` commit that contains this file.

## Stamp
Run once, at the end, one command at a time, on the tree of U2 plus the closing fixes:

| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | built |
| `cargo test --workspace` | first run stopped at engine `w2_writer_run::w2_c13c` (fixture: see Deviations); after the fix, `cargo test --workspace --no-fail-fast` passed, 2 888 tests: engine 379, suite 1 689, research lib 290, others. That second run was needed because cargo stops at the first failing test program, so the app suite had not run. |
| `cargo clippy --workspace --all-targets -- -D warnings` | first run: one unused import in `cr4_paid_cost.rs`; fixed, then clean. The file was re-run: 5 passed. |
| `cargo fmt --all -- --check` | clean |
| `tools/sidecar/build.sh --stub --test` | 2/2 passed |
| `cd apps/desktop && npm run typecheck` | clean |
| `npm test` | 177 files, 1 320 tests passed |

There were no failures before this change.

## Manual try-out
On this Mac, with the app built from `feature/corrections` and the real data:
1. Open Settings → AI spending and note Today, This month and Total.
2. Open a session with several photos and choose Research → Run again. When the run finishes, open a suggestion's AI
   popover. "From photos …" should show the numbers of the photos that really show the value; hover a chip to check.
   Under "What research saw", each condition note should sit on the right photo. (This first real run also checks that
   OpenAI accepts the new label descriptions in its strict schema. If it refused them, the run's "Look at photos" step
   would fail.)
3. Back in Settings → AI spending, the totals should have grown by the run's cost (the research panel shows "Cost …").
4. Delete a test session that was researched (⋯ → Delete session). In Settings → AI spending, Today, This month, Total,
   the sources and the stages should be unchanged. Among the costliest sessions it should read "Deleted session" and
   not be clickable.
5. (Optional) In Settings → Research, set the day limit just below today's total, then press "Arranged — next" on
   another session. Research should wait with "Day limit reached", even though the session that spent the money is
   gone. Put the limit back afterwards.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
