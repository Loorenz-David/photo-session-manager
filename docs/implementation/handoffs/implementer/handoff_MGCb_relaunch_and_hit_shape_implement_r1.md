---
plan: MGCb_relaunch_and_hit_shape
role: implement
round: 1
state: DONE
date: 2026-12-12
actor: opus
---
# Handoff — MGCb_relaunch_and_hit_shape, implement r1

Both units are built and committed; the live check against the local Manager ran in this session (31 passed,
0 failed, both MGCb·C5 rows included); the closing gate ran once (see **Stamp**).

**How this session ran.** The runner started Codex (gpt-6-sol). It built U1 and committed it (`b8291072`), started
U2 and then stopped (Sol at capacity, then Codex out of usage), so the runner continued on Claude Opus. This Opus
session picked up the tree as Codex left it: it read U1's commit against the plan, kept it, made the U1 tests
assert every "answered 200" the rows name, ran the live check, finished and verified U2, and ran the closing gate.

## What was built
- **After a crash the relaunched app takes back its own time (MGC2, E36).** The Mac now remembers which launch it
  was last (one row in a new `work_instance` table). At the next launch it swaps that row for the new launch first,
  then reads Manager's activity: only when Manager's running activity is owned by exactly that previous launch does
  the launch `set` carry `takeOver: true`. Manager accepts it, the new launch owns the time, there is no "Continued
  on another device", and opening the session again books time without pressing Track here. Another Mac's activity,
  an activity from two launches ago, a first launch ever, or an unreadable record all give `takeOver: false`
  (fail closed); a failed read still sends nothing and never wakes Manager.
- **A Manager hit is the preview only (MGC1 backend, E36).** Upholstery and the swatch left every layer we own: the
  domain hit, Manager's wire parsing (Manager's `upholstery` field is now ignored, not rejected), the search view,
  the command DTO and the generated bindings, the phone's hit JSON, and the image kinds (`which=swatch` is refused on
  the phone exactly like any unknown kind; the window's IPC type is `"preview"` only).
- **One listed photographer is the one shooting (MGC3 backend, E37).** `mechanisms::work::shooting`: an explicit
  choice that is still listed wins; otherwise, when exactly one photographer is listed, that one; otherwise none.
  Every settings read (`WorkService::config()`) applies it, and `save_with` applies it after the patch and before
  "complete" is computed, so one save with one photographer, a key and a pause reason turns tracking on, and the
  choice is stored.

## Tests → criterion rows
Suite file `crates/testkit/tests/suite/manager/mgcb_relaunch.rs` (U1), `mgcb_shape.rs` (U2); unit tests in
`crates/core/src/mechanisms/work.rs` and `apps/desktop/src-tauri/src/commands/work.rs`.

| Row | Test | Asserts the row's exact outcome? |
|---|---|---|
| Core: `swap_work_instance` (C1) | through C1(a)–(c) at the database boundary (no separate unit test: the store's only body is SQLite, exercised by the suite) | yes |
| Core: `launch_take_over` (C2) | `mechanisms::work::tests::mgcb_c2_launch_take_over_value_table` | yes: own running → true; other id, empty, none, nothing running, no owner → false |
| Core: `shooting` (C8) | `mechanisms::work::tests::mgcb_c8_shooting_value_table` | yes: six cases |
| MGCb·C1(a) | `mgcb_c1a_launch_records_the_sent_instance` | yes: exactly one row = the launch `set`'s `instanceId` |
| MGCb·C1(b) | `mgcb_c1b_restart_replaces_the_one_row` | yes: one row, the new launch's id, different from (a)'s |
| MGCb·C1(c) | `mgcb_c1c_off_restart_does_not_replace_the_row` | yes: no activity call after the restart; row still I1 |
| MGCb·C2(a) | `mgcb_c2a_own_leftover_is_taken_back` (+ twin `mg3_c19a_launch_reads_then_takes_back_its_own_leftover`) | yes: GET(user) then PUT(user); set, activity null, takeOver true, I2 ≠ I1, sequence 1; applied (fake owner I2, lastSequence 1); not Superseded |
| MGCb·C2(b) | `mgcb_c2b_another_mac_is_not_claimed` | yes: takeOver false; Superseded; 300 s send nothing |
| MGCb·C2(c) | `mgcb_c2c_own_idle_instance_does_not_need_takeover` | yes: takeOver false; applied (fake owner = the PUT's instance, lastSequence = its sequence) |
| MGCb·C2(d) | `mgcb_c2d_no_previous_instance_fails_closed` | yes: takeOver false; Superseded |
| MGCb·C2(e) | `mgcb_c2e_two_launches_ago_is_not_claimed` | yes: I3's launch takeOver false |
| MGCb·C2(f) | `mgcb_c2f_failed_read_still_swaps_but_never_wakes` | yes: the only call in 35 s is the GET (no PUT, no wake); the row changed (see Assumption 2) |
| MGCb·C3(a) | `mgcb_c3a_shooting_resumes_without_track_here` | yes: exactly the launch set then a set of photography_task PSMT-01, takeOver true, from I2; applied (fake owner I2, lastSequence its sequence, current PSMT-01); Tracking PSMT-01 |
| MGCb·C3(b) | `mgcb_c3b_heartbeat_follows_the_new_instance` | yes: one heartbeat from I2 in 60 s; applied (fake lastSequence = its sequence); still Tracking |
| MGCb·C4(a) | `mgcb_c4a_shared_manager_never_claims_other_mac` | yes: B takeOver false; B Superseded (the 409); fake owner still A; A's next heartbeat applied |
| MGCb·C4(b) | `mgcb_c4b_second_mac_restart_still_does_not_claim_first_mac` | yes: B's launch takeOver false |
| MGCb·C5(a) | live row in `crates/testkit/examples/manager_live.rs`; **PASS** in `docs/intention/evidence/manager_live_check.md` | yes |
| MGCb·C5(b) | live row, same; **PASS** | yes |
| MGCb·C6(a) | `mgcb_c6a_search_view_keeps_identity_and_ignores_upholstery` | yes: every hit's keys exactly the six; PSMT-01 found though the fake sends `upholstery` |
| MGCb·C6(b) | `mgcb_c6b_phone_hit_has_only_the_new_shape` | yes: every item's keys exactly the seven |
| MGCb·C6(c) | `mgcb_c6c_generated_binding_has_only_preview` | yes: both `SupplierHitDto_*` without `upholstery`/`has_swatch`; no `SupplierUpholsteryDto`; `SupplierImageDto = "preview"` |
| MGCb·C7(a) | `commands::work::tests::mgcb_c7a_only_preview_deserializes` | yes |
| MGCb·C7(b) | `mgcb_c7b_phone_refuses_swatch_like_any_unknown_kind` | yes: swatch == other (status and body), not 200; no request to the swatch's image; preview answers a `data:image/jpeg` URL |
| MGCb·C8(a) | `mgcb_c8a_legacy_one_photographer_reads_as_shooting` | yes |
| MGCb·C8(b) | `mgcb_c8b_two_need_choice_but_one_selects_itself` | yes: null and Off(NotConfigured); then `photographer(None)` answers wrk-a |
| MGCb·C8(c) | `mgcb_c8c_one_save_enables_tracking_and_persists_choice` | yes: the save's answer and the slot: enabled true, current wrk-a |
| MGCb·C8(d) | `mgcb_c8d_removing_other_photographer_selects_the_only_one` | yes: answer and slot |
| MGCb·C8(e) | `mgcb_c8e_tracker_sends_to_the_only_photographer` | yes: the first task `set` goes to `/workers/wrk-a/activity` |

Every test in the two new files maps to a row above; no orphan tests.

**Declared re-derivations (old → new outcome).**
- `mg3_lifecycle.rs` `mg3_c19a_…` renamed `mg3_c19a_launch_reads_then_takes_back_its_own_leftover` (doc names E36):
  launch `set` `takeOver: false` (refused 409) → `takeOver: true`, applied (fake owner = the new instance).
  `mg3_c19b`, `mg3_c19c` unchanged and green.
- `mg1_settings.rs` `mg1_c11b_a_save_round_trips_across_a_restart`: slot `"current": null` → `"current": "wrk-a"`.
- `mg6_search.rs` `mg6_c2a_the_answer`: the expected first view loses `upholstery`; the images case asserts
  `has_preview` only (was `(has_preview, has_swatch) = (true, true)`); the "no address" assertion stays.
- `mg6_phone.rs` `mg6_c15a_same_search_as_the_mac`: the `upholstery: null` key assertion removed;
  `mg6_c15c_no_url_ever`: the upholstery-object assertion removed, the no-`http` assertion stays. (The file's
  `Phone` helper became `pub(super)` so `mgcb_shape.rs` can reuse it; no behaviour change.)
- `mg6_pick.rs` `mg6_c10d_the_swatch_the_same_way`: deleted (C7(b) proves the refusal).
- `mg8_search_group.test.tsx`, `mgca_cards.test.tsx`: type-only fixture edits (no `upholstery`, `has_swatch`).
- MG9 live rows: none changed (all PASS).

## Assumptions
1. **"Answered 200" is asserted through the fake's applied state** (owner and `lastSequence` equal the request's),
   because the fake's call log records requests, not statuses. In the fake, a refused `set`/heartbeat changes
   neither. `fake_manager.rs` is unchanged.
2. **C2(f) "the row holds the new instance"** is asserted as "the row changed from the previous launch's id": with
   the read failing no request carries the new instance's id, so it is not observable at the suite's boundary
   without a new test seam. The swap-before-read order is also readable in `tracker.rs` `launch()`.
3. **`shooting` drops an explicit choice that is no longer listed** (then falls to the single-photographer rule or
   none). `save_with` already cleared an unlisted `current`; this keeps reads consistent with it.
4. **A legacy slot is not rewritten on read**: `config()` applies `shooting` to what it reads; the slot gets
   `current` written at the next save. C8(a) is a read.
5. **C6(a)'s boundary is the serialized `SupplierHitView`** (what `items_supplier_search` returns before the DTO
   mapping); the DTO has the same fields and C6(c) checks the DTO in the generated bindings.
6. **The phone's refusal text** for an unknown `which` became `which: preview` (was `which: preview or swatch`);
   status unchanged.
7. **The launch's swap error** is logged `work.launch previous=unreadable` and the launch goes on as "no previous"
   (fail closed); there is no test that forces a SQLite failure (no seam; the rule is the plan's verbatim).

## Deviations
None from the plan's production design. **Two inherited table registries** went red on the new table and now list it
(files outside the plan's declared list; no outcome changed, the registries just name every table):
`crates/testkit/tests/suite/cr32_query_plans.rs` `SETTLED` gains `work_instance` ("one row: the last launch's instance
id (MGCb)"); `crates/testkit/tests/suite/p01_storage_identity.rs` `c1a` gains `work_instance` (`id`, `instance_id`,
`launched_at`). A clippy fix in the declared `mg6_search.rs` (`assert!(…has_preview)`). Tests made stricter than Codex's first version (U1 follow-up commit). The
live evidence was regenerated while U2's changes were still uncommitted in the tree (the run built that tree).

**Left untouched, outside the perimeter (notes for the backlog):** `apps/desktop/src/services/work.ts` doc comments
(~92, ~109) still mention `has_swatch` / "preview or swatch"; `apps/desktop/src/phone/__tests__/mgca_phone_cards.test.tsx`
comments say the Mac "still sends a hit's upholstery (until MGCb)" and keep a `sent(hit, upholstery)` fixture that
adds an extra key (harmless: the phone ignores it).

## Files changed
U1 (`b8291072`, Codex): `crates/core/src/mechanisms/work.rs`, `crates/core/src/ports/store.rs`,
`crates/core/src/services/work/tracker.rs`, `crates/infra/src/sqlite/ensure.rs`, `crates/infra/src/sqlite/store.rs`,
`crates/testkit/examples/manager_live.rs`, `crates/testkit/src/test_app.rs`,
`crates/testkit/tests/suite/manager/mg3_lifecycle.rs`, `crates/testkit/tests/suite/manager/mgcb_relaunch.rs` (new),
`crates/testkit/tests/suite/manager/mod.rs`.
U1 follow-up (`f204ad1a`): `crates/testkit/tests/suite/manager/mgcb_relaunch.rs`,
`crates/testkit/tests/suite/manager/mg3_lifecycle.rs`, `docs/intention/evidence/manager_live_check.md`.
U2 (`b33203af`): `apps/desktop/src-tauri/src/commands/work.rs`, `apps/desktop/src/services/bindings.ts` (regenerated),
`apps/desktop/src/features/manager/__tests__/mg8_search_group.test.tsx`,
`apps/desktop/src/features/manager/__tests__/mgca_cards.test.tsx`, `crates/core/src/domain/work.rs`,
`crates/core/src/mechanisms/work.rs`, `crates/core/src/services/work/mod.rs`, `crates/core/src/services/work/supplier.rs`,
`crates/integrations/src/phone/routes.rs`, `crates/integrations/src/session_actions.rs`,
`crates/integrations/src/work/manager/wire.rs`, `crates/testkit/tests/suite/manager/{mg1_settings.rs, mg6_phone.rs,
mg6_pick.rs, mg6_search.rs, mod.rs, mgcb_shape.rs (new)}`, `docs/guide/02_architecture.md`,
`docs/guide/03_rules_and_principles.md`, `docs/guide/04_change_impact.md`.
Close (the commit that adds this handoff, subject `CHECKPOINT (not approved): MGCb close`): `crates/testkit/tests/suite/cr32_query_plans.rs`, `crates/testkit/tests/suite/p01_storage_identity.rs`,
`crates/testkit/tests/suite/manager/mg6_search.rs`, `docs/implementation/plans/MGCb_relaunch_and_hit_shape.md`
(tracker line, Review log), this handoff.
`fake_manager.rs` unchanged. No mutation probes (flow.md §4). No other tool-recorded state.

## Checkpoint SHA
U1 `b8291072` · U1 follow-up `f204ad1a` · U2 `b33203af` · close: the commit that adds this handoff (`CHECKPOINT (not approved): MGCb close`).

## Stamp
Closing gate, once, one command after the other, on the tree of `b33203af` plus the close's three test-file edits:
- `cd apps/desktop && npm run build` → built.
- `cargo test --workspace` → 16 binaries, 4433 passed, **2 failed**: `cr32_query_plans::cr32_c1c_every_table_classified_once`
  and `p01_storage_identity::c1a_open_creates_all_domain_columns` (both: the new `work_instance` table was not in their
  table registries). Fixed (see Deviations); re-ran only those files:
  `cargo test -p psm-testkit --test suite -- cr32_query_plans:: p01_storage_identity::` → 42 passed, 0 failed. The
  suite binary was the last test binary, so the fail-fast stop skipped only the doc tests: `cargo test --workspace --doc`
  → green (1 passed). Net: suite 2565 / 2565, desktop lib 158, every other binary green.
- `cargo clippy --workspace --all-targets -- -D warnings` → 1 error (`bool_assert_comparison` in `mg6_search.rs:182`),
  fixed; re-run → clean. `cargo test -p psm-testkit --test suite -- manager::mg6_search::` → 13 passed.
- `cargo fmt --all -- --check` → clean.
- `npm run typecheck` → clean. `npm test` → 309 files / 2232 tests passed.
- Earlier in the session: `cargo test -p psm-testkit --test suite -- manager::` → 236 passed; `cargo test -p psm-core work`
  → 19 passed; `cargo test -p psm-desktop --lib work` → 7 passed; `tools/manager_local/run.sh live` → 31 passed, 0 failed.
No pre-existing failures.

## Manual try-out
With the local Manager up (`tools/manager_local/run.sh up`) and the dev app on scratch data
(`cd apps/desktop && PSM_DATA_DIR=$HOME/psm-manager-dev npm run tauri -- dev`), Settings → Manager configured:
1. In Settings → Manager keep only `psm-test` as photographer: the avatar shows its letter without picking anyone,
   and Time tracking turns on in one go.
2. Open `PSMT-01`'s session and click in the window. In a second Terminal, `tools/manager_local/run.sh read PSMT-01`:
   its Photography step is working.
3. Crash the app: `pkill -9 -x psm-desktop`. Start it again with the same command within a minute.
4. Open the avatar: no "Continued on another device". Open `PSMT-01`'s session again and click in the window:
   `run.sh read PSMT-01` shows the step working again, without pressing Track here.
5. New session, type `PSMT`: the "In Manager" cards still show their pictures.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
