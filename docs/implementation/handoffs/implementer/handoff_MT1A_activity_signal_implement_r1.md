---
plan: MT1A_activity_signal
role: implement
round: 1
state: DONE
date: 2026-12-12
actor: opus (Claude Opus 5.5, pipeline-implementer)
---
# MT1A_activity_signal — implement r1

**Gate:** intention RATIFIED; `MT1_tape_and_run` Tracker APPROVED 2026-12-12; MT1A was NOT_STARTED. Passed.

## What was built
- **Any photographer input now keeps Manager's time running.** Typing a value in the measuring form, setting a
  property in the item form, undo and redo, choosing the item type, editing the SKU or barcode, and every live press
  of the tape (even when no measuring run is open, while memory loads or at Done) end Manager's idle pause.
- **Writes the photographer did not make do not.** AI suggestions, "Fill defaults", research fills, shop and Manager
  reads, the bring-back of a session, and the tape's stored readings, repeats and unreadable messages leave the idle
  pause as it is.
- **One central entry.** `ports/activity.rs`: `ActivitySignal::signal(ActivitySource)` with sources `WindowInput`,
  `PhoneAction`, `PhotoCommitted { session_id }`, `Edit { session_id }`, `TapePress`. The work tracker implements it
  (`WorkService::activity`, which only records; the activity lane sends). The window report (`work_input`), the phone
  (`phone_signal`) and the photo hook (`PhotoSignal`) now go through it; their behaviour is unchanged.
- **Edits go through the history.** `History` holds the signal (`History::set_activity`, set in `App::build` once the
  work tracker exists) and sends `Edit` for every recorded step and every undo/redo. `Fill defaults` is recorded
  without the signal (`Act.not_an_edit`). Edits that record no step send it beside their write
  (`session_actions::edit_signal`).
- **Tape:** the measuring runtime sends `TapePress` for each reading with `origin = live`, before the run sees it.
- MT3's plan has one new line (§Goal, "MT1A hook"): `POST /measuring/open` is a phone action and reports the phone's
  target (`Cause::Phone`).
- With Manager off, a signal only updates the tracker's memory: no call reaches Manager (M-MG5).

## Tests → criterion rows
File `crates/testkit/tests/suite/manager/mt1a_activity.rs` (`mod mt1a_activity;` in `manager/mod.rs`), on
`TestApp::with_manager()` plus MT1's `TestTape` and the tape suite's `table_in` fixture (item `T-1`):
| Row | Test |
|---|---|
| MT1A·C1(a) | `mt1a_c1a_a_live_press_without_a_run_ends_idle`: idle → live press with no run → `desired()` = S7 task; attribute values unchanged |
| MT1A·C1(b) | `mt1a_c1b_stored_readings_and_repeats_do_not_end_idle`: sync + stored reading → Nothing; repeat of the seen id after the window → Nothing; malformed → Nothing |
| MT1A·C2(a) | `mt1a_c2a_a_typed_value_ends_idle`: run open, idle, `type_value` "88" → S7 task; `width` = "88" |
| MT1A·C2(b) | `mt1a_c2b_a_form_edit_ends_idle`: `set_value` (human) of `material` → S7 task |
| MT1A·C2(c) | `mt1a_c2c_undo_and_redo_end_idle`: idle → undo → task (value gone); idle → redo → task (value back) |
| MT1A·C3 | `mt1a_c3_ai_suggestions_and_defaults_are_not_activity`: `ai_suggest` → Nothing; `fill_defaults` fills 1 and records "Fill defaults" → still Nothing |
| MT1A·C4 | the MG3 suite `manager::mg3_*` unchanged and green (no MG3 test edited), in `manager::` (222 passed) and the full suite |
| MT1A·C5 | `mt1a_c5_manager_off_no_call_and_outcomes_as_before`: not configured; press, edit, undo, tick 60 s → fake Manager received no call; D = `Off(NotConfigured)`; the undo applied. The MT1 suite `tape::` stays green (90 passed) |

## Assumptions
1. **Port location:** `crates/core/src/ports/activity.rs` (a port, not a trait beside the tracker), so `History` and
   integrations depend on the trait, not on `WorkService`.
2. **How `History` holds it:** `Mutex<Option<Arc<dyn ActivitySignal>>>` set by `History::set_activity` after the work
   tracker is built; `History::new` / `with_store` are unchanged (absent in unit tests: no signal).
3. **No coalescing** of bursts: the tracker's signal is an in-memory update under its lock.
4. **`Edit` counts whatever the session** (the plan: "every other source is a signal"); only `PhotoCommitted` keeps
   its tracked-item rule.
5. **The undo/redo signal** is sent whenever the history changed: a successful undo/redo and one that dropped a
   step that could no longer apply (`StepCannotApply`). "Nothing to undo" sends nothing.
6. **Tape:** only a *reading* with origin live is a press. A refused negative item (`tape.refused`) sends nothing
   (it is not a reading; the smallest reading of "every reading with origin = live"). The signal goes to the work
   tracker of the current App handles, so it follows a settings rebuild.
7. **An edit with no session** (an item without a session) sends nothing: there is no session to name and such an item
   cannot be tracked.
8. **Write paths, signal / no signal** (every history step is the photographer's except `Fill defaults`):
   - Item form value set / clear / title (`AttributesService::set_value`, `clear`, `write_title`; Mac, phone form,
     search's keep-link and Lens fills that the photographer picks) — records a step — **signal**.
   - AI review decisions: `accept`, `accept_all`, `keep_previous` — the photographer's decision, step — **signal**.
   - Measuring run: typed value, live-reading fill, Properties `Set`, count answer with a count field — step via
     `set_value_as` — **signal** (a live reading also sends `TapePress`).
   - Count answer **without** a count field writes nothing — not an edit — no `Edit` (the window or phone input that
     carried it signals on its own).
   - Photos: classify, reorder, move/copy, delete, template hand placement, compositions (apply, compose, reset) —
     steps — **signal**. Undo/redo of any step — **signal**.
   - Item type (`session_actions::set_type`: Mac `item_type_set`, phone, measuring Properties) — no step — **signal**
     beside the write. SKU / barcode (`item_update_identity`) — no step — **signal** beside the write.
   - `ai_suggest` (AI, research suggestions) — no step — **no signal**.
   - `fill_defaults` — step "Fill defaults" — **no signal**; `prefill_defaults` (at item/session creation) — **no
     signal**; `default_set` (Settings' "Save as default") — not an item edit — **no signal**.
   - Shop reads (`read_integration_values`, `refresh`, the publish's type sync), Manager reads and picks
     (`link_supplier_item`), the bring-back (`bring_back`) — **no signal**.
   - Item and session creation (`create_local`, `adopt`, `create`) — **no signal** (not an edit of an item; MG3's
     "idle at launch" rows rely on it).

## Deviations
Files outside U1's Files list (each one line or a registry addition):
- `crates/integrations/src/session_actions.rs`: `edit_signal` and its call in `set_type` (the photographer's item type
  path; `ItemsService::set_type` is also used by shop reads, which must not signal, so the signal sits at the
  photographer's entry, not in `items.rs`).
- `apps/desktop/src-tauri/src/commands/items.rs`: the identity edit's signal.
- `crates/integrations/src/work/mod.rs`: `PhotoSignal`, the photo-arrival call site (named in the plan by role).
- `docs/implementation/master_plan_tape.md` §4.12: the registry entry the plan asks for.
- `crates/core/src/services/{items,measuring}.rs` unchanged (no write there needed it).

## Files changed
Code: `crates/core/src/ports/activity.rs` (new), `crates/core/src/ports/mod.rs`, `crates/core/src/services/work/tracker.rs`,
`crates/core/src/services/history.rs`, `crates/core/src/services/attributes.rs`, `crates/integrations/src/lib.rs`,
`crates/integrations/src/measuring/mod.rs`, `crates/integrations/src/phone/routes.rs`,
`crates/integrations/src/session_actions.rs`, `crates/integrations/src/work/mod.rs`,
`apps/desktop/src-tauri/src/commands/work.rs`, `apps/desktop/src-tauri/src/commands/items.rs`.
Tests: `crates/testkit/tests/suite/manager/mt1a_activity.rs` (new), `crates/testkit/tests/suite/manager/mod.rs`.
Docs: `docs/implementation/plans/MT1A_activity_signal.md` (Tracker line, Review log),
`docs/implementation/plans/MT3_phone_api.md` (one line), `docs/implementation/master_plan_tape.md` (§4.12),
`docs/guide/02_architecture.md`, `docs/guide/04_change_impact.md`, this handoff.
No tool-recorded state (no archgraph in this repo). No mutation-probe files (flow §4: none).

## Checkpoint SHA
One unit, one commit: see the `CHECKPOINT (not approved): MT1A_activity_signal U1` commit (its SHA is in the final
chat line of the session; `git log --grep "CHECKPOINT (not approved): MT1A"`).

## Stamp
| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite manager::` | 222 passed |
| `cargo test -p psm-testkit --test suite tape::` | 90 passed |
| `cargo check --workspace` | ok |
| `cd apps/desktop && npm run build` | built |
| `cargo test --workspace --no-fail-fast` | exit 0; all test programs ok (suite 2641 passed) |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo fmt --all -- --check` | first run: formatting of two new/changed files; `rustfmt` applied, re-check exit 0 |
| `cd apps/desktop && npm run typecheck` | exit 0 |
| `npm test` | 308 files, 2207 tests passed |
Pre-existing failures: none.

## Manual try-out
1. Start the local Manager (`tools/manager_local/run.sh`), then the app; Settings → Manager configured against it,
   idle pause 1 minute.
2. Open a session; wait one minute without touching anything: the time indicator shows the idle pause.
3. Without touching the Mac: type a value in the phone's item form (or, once MT2 is in, press "Press tape" with
   `PSM_DEV_TAPE=1`): the indicator shows the time running again.
4. Wait for idle again; undo from the phone (its undo button): time runs again. (On the Mac any key or click already
   counts, so the phone and the tape are where the new signal shows.)

## ⚠ OWNER DECISIONS REQUIRED (0)
none
