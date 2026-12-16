---
plan: UCa_illustrator_runtime
role: implement
round: 1
state: DONE
date: 2026-12-16
actor: claude (opus 5.5, pipeline-implementer; the runner fell back from Codex, out of usage)
---
# Handoff — UCa_illustrator_runtime, implement r1

Gate: intention RATIFIED; `depends_on: none`; the plan's Tracker line was NOT_STARTED. Process: `flow.md` §10 (2
units), `master_plan_uc_illustrator.md` §3–§8.

**Inherited state.** The runner's first session (Codex gpt-6-sol, 08:02–08:27) hit its usage limit and left both units'
work uncommitted in the tree, interleaved in the same files, with no handoff (its log was overwritten by this session's).
I reviewed every hunk against the plan and the §6 contracts, kept what was right, corrected five things (Deviations
below), and wrote or tightened every row's test.

## What was built
- **No local drawing unless asked for (LF, U1).** A new illustrator setting `local_fallback` (default **off**; a missing
  setting reads as off; anything but true/false is refused with "local_fallback must be true or false"). Off: when the
  AI drawing cannot be made (no key, day limit, cost limit, no price, offline, no credit, call failed) nothing is drawn;
  the run ends `failed` and every view of the photo is **failed** with the reason in plain words ("No AI key is set",
  "No AI credit left", "Offline", "The AI drawing failed: <text>", …), logged `illustrator.failed`. Nothing retries by
  itself; Redraw draws again. On: the rough local drawing as before.
- **Code drawings count as not drawn (CD, U1).** Draw and the automatic trigger look only for an AI (`styled`) drawing
  (`store::latest_styled_drawing`), so Draw on a view with a code drawing makes a real drawing; existing code drawings
  stay shown until replaced.
- **A refused tap answers (RT, U1).** Draw, Redraw, Send back, Tap the piece and Use other attempt answer the error
  `illustration_busy` with `state` = `waiting` (a run for that piece and photo is queued) or `drawing` (it is running)
  instead of a silent OK. Use other checks before swapping, so nothing changes. Tap the piece still stores the tap.
- **The view follows its current photo (FP, U1).** Redraw draws the photo now in the view's shot, not the photo the
  old drawing came from. When a view goes out of date because another photo now fills its shot, the trigger queues one
  drawing of that photo by itself (after the quiet time) unless it already has an AI drawing, has a run open or queued
  since, or its latest run failed; the old drawing stays on the card, out of date, until the new one arrives.
- **One queue state (QS, U2).** A card whose photo's run waits now says `queued` with `queue_before` (how many runs
  start before it, the running one counted); `drawing` means running. The research overview gains an `illustrator`
  entry per session (`drawing` / `waiting` with `before` / `needs_you` / `failed` / `done`, the counts and the item's
  SKU); a published session is listed only while a drawing run is open. Both read one source,
  `ResearchService::illustrate_line`. Queuing and starting a drawing run now refresh the drawings and the overview
  (`IllustrationsChanged` + `ResearchChanged`).
- **A follow-up placing run (FU, U2).** When a measurement arrives while a run is asking where its lines go, and that
  line ends unplaced, one more placing run is queued for the photo at once (only with `auto` on and the session not
  published), logged `illustrator.follow_up … lines=<n>`.
- **One log line per drawing (DL, U2).** `illustrator.drawing run= session= drawing= size= silhouette= fill= offset=
  mask= crop=` for every delivered drawing (`mask=none crop=none` for a place run), from the new `Mask::stats`
  (`crates/illustrate`), plus `Mask::cropped` for UCc.
- **Window plumbing.** `IllustrationCardDto.queue_before?` and `SessionResearchDto.illustrator?` (new
  `IllustratorOverviewDto`), optional so the window compiles unchanged; `bindings.ts` regenerated. No screen changes
  (UCb).
- **Guide.** `02_architecture.md` (illustrator section: the runtime after UCa; events list), `04_change_impact.md`
  (appended table: queue position → card and pill, events, local fallback, "drawn", follow, follow-up, log line),
  `05_working.md` (log table: `illustrator.failed`, `.drawing`, `.follow_up`).

## Tests → criterion rows
| Row | Test | Shape |
|---|---|---|
| UCa·C1(a) | `psm-research` lib `illustrator::config::tests::uca_c1a_missing_local_fallback_is_off` | as specified |
| UCa·C1(b) | `…config::tests::uca_c1b_local_fallback_type` | as specified |
| UCa·C2(a) | engine `uca_runtime::uca_c2a_no_key_fails_without_a_drawing` | as specified (run error, 0 drawing rows, view failed + reason, no WebP, no `code` output, no calls) |
| UCa·C2(b) | `uca_runtime::uca_c2b_out_of_credit_is_plain_failure` | the one `style:1` call's **three** failed attempt rows (MC-A9 retries a 429; Assumption 2), no check call, no drawing, view failed "No AI credit left" |
| UCa·C2(c) | `uca_runtime::uca_c2c_offline_is_plain_failure` | as specified |
| UCa·C2(d) | `uca_runtime::uca_c2d_failure_waits_for_redraw` | as specified (3 noted scans → still 1 run; Redraw → one queued `draw` for the photo) |
| UCa·C2(e) | `psm-research` lib `illustrator::place::uca_failure_tests::uca_c2e_plain_failure_words` | as specified, all eight inputs |
| UCa·C3 | `uca_runtime::uca_c3_local_fallback_keeps_the_code_drawing` | as specified |
| UCa·C4(a) | `uca_runtime::uca_c4a_code_drawing_draws_again` | as specified |
| UCa·C4(b) | `uca_runtime::uca_c4b_styled_drawing_places_again` | as specified |
| UCa·C4(c) | `uca_runtime::uca_c4c_code_drawing_stays_visible_until_replaced` | as specified |
| UCa·C5(a) | testkit `illustrator::uca_commands::uca_c5a_queued_draw_refuses_a_second_draw` | as specified (`code_and_data`, one open run, one `queue_refused` line) |
| UCa·C5(b) | `illustrator::uca_commands::uca_c5b_running_draw_refuses_redraw_send_back_and_tap` | as specified (run set running by SQL as the row says) |
| UCa·C5(c) | `illustrator::uca_commands::uca_c5c_use_other_does_not_swap_a_busy_drawing` | as specified (shas and approval unchanged) |
| UCa·C5(d) | `psm-desktop` lib `uca_busy_error_test::uca_c5d_illustration_busy_command_error` | as specified |
| UCa·C6(a) | `uca_runtime::uca_c6a_redraw_uses_the_photo_now_in_the_slot` | as specified |
| UCa·C6(b) | `uca_runtime::uca_c6b_follow_queues_one_draw_for_the_new_photo` | as specified (B's earlier run *finished* with a code drawing; card `out_of_date` with A's WebP after the scan; B's result replaces it) |
| UCa·C6(c) | `uca_runtime::uca_c6c_finished_follow_run_is_not_queued_again` | as specified |
| UCa·C6(d) | `uca_runtime::uca_c6d_styled_new_photo_needs_no_follow_run` | as specified |
| UCa·C6(e) | `uca_runtime::uca_c6e_failed_follow_waits_for_a_manual_redraw` | as specified |
| UCa·C7(a) | engine `uca_status::uca_c7a_card_queues_behind_a_running_research_run` | as specified |
| UCa·C7(b) | `uca_status::uca_c7b_third_queued_illustrator_card_counts_all_prior_runs` | as specified |
| UCa·C7(c) | `uca_status::uca_c7c_running_card_has_no_queue_position` | as specified (started by the runner's turn) |
| UCa·C8(a) | `uca_status::uca_c8a_overview_shows_illustrator_waiting_without_a_research_run` | as specified (incl. SKU) |
| UCa·C8(b) | `uca_status::uca_c8b_overview_shows_running_illustrator` | as specified |
| UCa·C8(c) | `uca_status::uca_c8c_overview_counts_attention_and_failures` | as specified |
| UCa·C8(d) | `uca_status::uca_c8d_published_entry_only_while_a_run_is_open` | as specified |
| UCa·C9(a) | `uca_status::uca_c9a_queue_emits_both_changes_and_refusal_emits_none` | as specified |
| UCa·C9(b) | `uca_status::uca_c9b_start_emits_another_illustrations_change` | as specified (exactly one more) |
| UCa·C10(a) | `uca_status::uca_c10a_value_arriving_during_spots_queues_one_follow_up` | as specified (L2 unplaced in geometry, one queued `place` for the photo, the `follow_up … lines=1` line) |
| UCa·C10(b) | `uca_status::uca_c10b_no_arriving_value_queues_no_follow_up` | as specified |
| UCa·C10(c) | `uca_status::uca_c10c_auto_off_withholds_the_follow_up` | as specified (`auto` off variant) |
| UCa·C10(d) | `uca_status::uca_c10d_follow_up_places_the_arrived_line_once` | as specified |
| UCa·C11(a) | `uca_status::uca_c11a_delivered_drawing_logs_its_stored_silhouette_and_crop` | as specified (expected line built from `Mask::stats` of the stored PNG's cleared silhouette and `style_rect`) |
| UCa·C11(b) | `uca_status::uca_c11b_place_logs_no_mask_and_a_failure_logs_no_drawing` | as specified |
| UCa·C11(c) | `psm-illustrate` lib `mask::uca_tests::uca_c11c_stats_and_empty_mask` | as specified (values computed from the definition) |

Every test in the new files maps to a row above; no other tests were added.

## Assumptions
1. **One checkpoint commit for both units**, not one per unit (see Deviations).
2. **C2(b) "one style call recorded (failed)"** = the one `style:1` call; MC-A9 (`rules/calls.rs`) classifies a 429 as
   transient and makes three attempts, each recorded as a failed call row. The test pins exactly those three rows and
   no check call. Changing the retry policy for out-of-credit 429s is outside this plan (the OpenAI adapter never sets
   `quota`, R8 note 1).
3. **A card's waiting/drawing state follows the card's source photo** (QS.2: the drawing's photo, else the shot's
   photo), so an out-of-date card stays `out_of_date` with its old drawing while the run for the new photo waits or
   runs (C6(b)). Consequence for UCb: after Redraw on an out-of-date card, that card does not answer `queued`; RT.4's
   "Waiting…" should also end on the next `illustrations_changed` (or the 4 s).
4. **FP.2 with several out-of-date views of one shot** uses the latest mark ("some view with no run since its mark" ⇔
   no run since the latest mark); the rule also excludes a photo with an open run and (LF.3) one whose latest run failed.
5. **`Mask::stats` centre** is measured on pixel areas (a box over columns 10..=29 is centred at 20; canvas centre =
   width ÷ 2), giving the plan bullet's −0.30; its "−0.70" is read as a slip (the definition gives −0.30 for y too).
6. **`illustrator.failed`** is logged for every run that ends with no drawing, also with the unchanged no-cut-out
   reason (§4.6 "when a run ends with no drawing").
7. **Delegated choices:** `Delivery` carries `failure: Option<String>` (written by `result` as run `error` and view
   `reason`) and `mask: Option<Mask>` (for DL); the asked-with values are `go`'s values snapshot, read before the spots,
   parts and example questions, passed to `result` as an argument (nothing stored); `illustrate_line` shares
   `runs_in_line` with `line()`; the overview takes the open drawing runs and their places from the line it already
   reads, and the rows from one statement (`illustrator_overview`: a `UNION` of two index-driven selects grouped by
   session, so the query-plan check `cr32_query_plans` passes with no ALLOWED entry); log fields in §4.6's order.
8. **The new DTO fields are optional in TypeScript** (`queue_before?`, `illustrator?`), so the window compiles
   unchanged until UCb. Until UCb the window does not know `queued`: such a card shows its name with no words and no
   Cancel button.
9. **C10(c)** is tested with `auto` off (the row allows "published (or `auto` off)").
10. **Tap the piece, refused,** still emits `IllustrationsChanged`: its tap row was stored (TP2), which the card shows.

## Deviations
- **One checkpoint commit for U1 + U2** instead of one per unit: the interrupted session left both units' changes
  interleaved in the same files (`run.rs`, `actions.rs`, `trigger.rs`, `runs.rs`, tests); a U1-only commit would need
  interactive staging and would never have been tested on its own. All of both units' test commands were run.
- **Corrections to the inherited code** (each re-tested): (1) the card's photo had been switched to "the shot's photo
  first" (changing `source_photo_id`, `corrections_today`, `piece_tap` of out-of-date cards, contradicting C6(b)):
  reverted; (2) the follow rule used the earliest mark and lacked the open-run and LF.3 exclusions: fixed;
  (3) `Mask::stats` mixed index and area centres: fixed; (4) `illustrator.failed` only for LF failures: now every
  no-drawing end; (5) `illustrate_line` duplicated `line()`'s reading: one source; (6) its overview query scanned
  `sessions` and `illustrations` (refused by `cr32_query_plans` at the gate): rewritten index-driven.
- **Re-derivations beyond §8's list** (same assertions, the premise restated): `id2_c19c_spots_cannot_run_needs_points`
  and the no-key half of `cr34_c16b_none_found_or_no_call_asks_where_each_part_is` set `local_fallback: true` (old: the
  no-key code drawing by default; new: the same with the local drawing switched on); `id2_c15a_full_styled_run` and
  testkit `id2_c30a_one_event_after_the_run_commits`: `IllustrationsChanged` count old 1 → new 3 (queue, start, result;
  QS.3); `id2_calls::id2_c7a_defaults_field_by_field`: old 9 fields → new 10 (`local_fallback: false`).
- **§8 declared re-derivations, done:** `id2_c14b`, `id2_c18a`, `id2_c18b` (both halves), `id2_c18c`, `id3_c23` (no-key
  half): old code drawing by default → new the same assertions with `local_fallback: true`; `id3_c17b`, `id2_c29b`:
  card state old `"drawing"` → new `"queued"`; `id2_c18d`: unchanged. No existing test expected `Ok` from a busy
  Draw/Redraw/Send back/Tap/Use other.
- Compile-only or visibility-only test edits: `overview.rs` row literal (`illustrator: None`), the desktop test card
  literal (`queue_before: None`), `id2_after::logged` and `id2_commands::Ill` helpers made `pub(crate)`.

## Files changed
Production: `crates/core/src/error.rs`; `crates/illustrate/src/mask.rs`; `crates/research/src/{api.rs, runs.rs,
store.rs}`; `crates/research/src/illustrator/{actions.rs, api.rs, config.rs, place.rs, run.rs, trigger.rs}`;
`apps/desktop/src-tauri/src/commands/{illustrations.rs, research.rs}`; `apps/desktop/src-tauri/src/lib.rs` (one test
module); `apps/desktop/src/services/bindings.ts` (generated).
Tests: new `crates/research/tests/engine/{uca_runtime.rs, uca_status.rs}`,
`crates/testkit/tests/suite/illustrator/uca_commands.rs`; edited `crates/research/tests/engine/{main.rs, id2_after.rs,
id2_calls.rs, id2_runs.rs, overview.rs, cr34_parts.rs}`, `crates/testkit/tests/suite/illustrator/{mod.rs,
id2_commands.rs}`.
Docs: `docs/guide/{02_architecture.md, 04_change_impact.md, 05_working.md}`; the plan file (Tracker line, Review log);
this handoff.
No mutation probes (flow §4: the regime is off); no file was changed and reverted for probing.

## Checkpoint SHA
`ac46aa51` — `CHECKPOINT (not approved): UCa_illustrator_runtime U1+U2 …` (one commit for both units; Deviations).
This handoff is not in it (it records the SHA); the runner commits it.

## Stamp
Tree: the checkpoint commit below (working tree clean of this phase's paths after it).
| Command | Result |
|---|---|
| `cargo test --workspace --no-run` | built |
| `cargo test --workspace` (once) | core 326, desktop lib 165, illustrate 12 + engine 136, infra 20, integrations 191, tape check 2, research lib 323 ok; research engine **731 passed, 1 failed** (`cr34_parts::cr34_c16b…`, a no-key code-drawing premise → re-derived); cargo stopped there, so the programs after it had not run |
| `cargo test -p psm-research --test engine cr34_parts::` | 20 / 0 |
| `cargo test -p psm-research-tool -p psm-testkit --no-fail-fast` (the programs that had not run) | research tool 34 / 0; app suite **2736 passed, 7 failed** (`cr32_query_plans::*`: the new overview statement scanned `sessions`/`illustrations`) → query rewritten |
| `cargo test -p psm-testkit --test suite cr32_query_plans::` | 22 / 0 |
| `cargo test -p psm-research --test engine -- uca_status:: overview::` | 19 / 0 |
| `cargo test --workspace --doc` | ok (1 doc-test) |
| `cargo clippy --workspace --all-targets -- -D warnings` | 3 findings (2 collapsible `if`, 1 needless borrow) → fixed → exit 0 |
| `cargo test -p psm-research --test engine uca_` (after the clippy edits) | 28 / 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `cd apps/desktop && npm run typecheck` | exit 0 |
| `npm test` | 330 files, 2349 tests, all passed |
Pre-existing failures: none. The full suite ran as one detached cargo process (its ≈ 9 min is near the tool's 10-minute
foreground limit); no other cargo command ran while it did. Unit test commands of U1 and U2 (plan) were all run and
green (`uca_runtime::`, `--lib illustrator::`, `id2_`, `illustrator::`, `illustration_busy`, `uca_status::`,
`--lib mask::`, `overview::`, `export_bindings`).

## Manual try-out
On this Mac with the dev data (`cd apps/desktop && PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev`):
1. Settings › Illustrator shows nothing new yet (the switch comes with UCb); the local drawing is off.
2. Settings › Research › keys: remove the OpenAI key. Open a session with a Dimensions view and press **Redraw** on a
   drawing: after a moment the card says **Failed** — "No AI key is set" — and no rough local drawing appears. Ticking
   on (waiting, switching sessions) never retries it.
3. Put the key back and press **Redraw**: a real drawing comes.
4. In a chair session, re-order the photos so another photo fills the drawing's shot: the old drawing fades (out of
   date) and, after the quiet second, a new drawing is made from the new photo by itself.
5. Press **Draw** twice quickly: the second press is refused (the log shows `illustrator.queue_refused`; the words on
   the card come with UCb). A queued card shows no words until UCb.
6. Log (`~/Library/Application Support/com.loorenz.sessionmanager/logs/`): each delivered drawing has one
   `illustrator.drawing …` line; a failed one an `illustrator.failed … reason=…` line.

## For the orchestrator (fold upstream)
- UCb: Assumption 3 (an out-of-date card does not answer `queued` after Redraw; end "Waiting…" on the next
  `illustrations_changed`).
- UCb: until it lands, the window shows a `queued` card with no words and no Cancel (Assumption 8).
- Plan bullet C11(c) "(−0.30, −0.70 …)": from the definition the offset is (−0.30, −0.30) (Assumption 5).

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
