---
plan: MG7_completion_outbox
role: implement
round: 1
state: DONE
date: 2026-12-12
actor: codex
---
# MG7 — The completion outbox: implement r1

## What was built
- **The photographer is frozen at confirmation.** When a publish is confirmed, the photographer chosen on this Mac
  is stored on the publish (`publish_items.frozen_worker`). Changing the photographer later does not change who
  completes it.
- **One completion row, written with the publish or not at all.** When the item's publish commits, one
  `work_completions` row (`pending`) goes into the same database transaction as `published_at`. It is written only
  when time tracking is on, a key is stored and a photographer was frozen. A failed, cancelled or rolled-back publish
  leaves no row. Each row records the item reference as it was at the commit (SKU, barcode, Manager id), the accepted
  task reference (if any), and whether this Mac ever tracked the item (`untracked`).
- **The sender (`services/work/outbox.rs`).** On its own lane (`psm-work-outbox`, every 1 s) it takes the oldest due
  pending row. It reads the item's status in Manager, then sends one completion; both calls carry the `background`
  header and are never in flight together. `markTimeInaccurate` is true only for an open step in `pending` that this
  Mac never tracked. A reference mismatch is re-sent once without the reference.
- **Answers.**
  - Completed / already completed / no task / step not open / item unknown → `final`, kept 30 days.
  - 5xx → backoff: 1 s doubling, capped at 600 s.
  - 401, not deployed, worker or item refusals, any other 422 → `held` with a reason. Held rows never block the
    others, and Settings → Manager lists them.
  - Every save of Settings → Manager (the photographer picker included) and every key set or clear releases held
    rows.
  - No key → the sender does nothing.
- **Never waking Manager.** The outbox never calls the wake service or joins the wake flow. If Manager is asleep
  outside Stockholm's always-awake hours (Mon–Fri 07–20, Sat–Sun 10–20), the row waits for the next start of the
  hours, or for Manager to show it is awake: any other call answered, or a photographer's wake reaching `READY`.
  Inside the hours an asleep answer uses the backoff.
- **Lifecycle.**
  - At launch it prunes final rows older than 30 days, and again after each delivery.
  - Deleting a session keeps what is owed: pending and held rows are detached (`session_id`, `item_id` set to NULL)
    and final ones are deleted.
  - Health shows `work_completions_held` (`<n> completion(s) to Manager waiting · Settings → Manager`) while rows are
    held.
- **No screen changes.** Health's display name for the new item is left to MG8.

## Tests → criterion rows
| Rows | Tests |
|---|---|
| C1(a), C1(b) | `crates/testkit/tests/suite/manager/mg7_row.rs`: `mg7_c1a_the_photographer_is_frozen`, `mg7_c1b_nobody_chosen_at_confirmation` |
| C2(a)–C2(c) | `mg7_row.rs`: `mg7_c2a_the_first_publish`, `mg7_c2b_republish_and_changes_only`, `mg7_c2b_a_selection_of_two_items`, `mg7_c2b_details_only_and_after_bring_back`, `mg7_c2b_a_held_item_released`, `mg7_c2c_failures_write_nothing` |
| C3(a), C4(a) | `mg7_row.rs`: `mg7_c3a_written_iff`, `mg7_c4a_atomic` |
| C5(a)–C5(c) | `mg7_row.rs`: `mg7_c5a_tracked_item`, `mg7_c5b_untracked_item`, `mg7_c5c_the_reference_at_the_commit` |
| C6(a)–C6(e) | `mg7_row.rs`: `mg7_c6a_publish_never_waits_on_manager`, `mg7_c6b_manager_off_does_not_change_publish`, `mg7_c6c_no_row_without_manager_configured`, `mg7_c6d_the_switch_to_published_item_work_follows`, `mg7_c6e_one_row_per_commit` |
| C7(a), C7(b) | `crates/testkit/tests/suite/manager/mg7_sender.rs`: `mg7_c7a_id_order_one_at_a_time`, `mg7_c7b_held_rows_never_block` |
| C8(a)–C8(e) | `mg7_sender.rs`: `mg7_c8a_the_mark_on_a_never_worked_step`, `mg7_c8b_worked_steps_are_never_marked`, `mg7_c8c_tracked_here`, `mg7_c8d_not_open`, `mg7_c8e_the_status_read_fails`; core unit `mechanisms::work::tests::mg7_c8_mark_wanted` |
| C9(a), C9(b) | `mg7_sender.rs`: `mg7_c9a_final_success`, `mg7_c9b_final_nothing_to_complete` |
| C10(a), C10(b) | `mg7_sender.rs`: `mg7_c10a_reference_mismatch`, `mg7_c10b_mismatch_again` |
| C11(a)–C11(c) | `mg7_sender.rs`: `mg7_c11a_held_answers`, `mg7_c11b_a_save_releases_them`, `mg7_c11c_the_photographer_picker_releases_too` |
| C12(a), C12(b) | `mg7_sender.rs`: `mg7_c12a_backoff`, `mg7_c12b_capped_and_later_rows_wait` |
| C13(a), C13(b) | `mg7_sender.rs`: `mg7_c13a_headers_and_fields`, `mg7_c13b_never_a_wake` |
| C14(a)–C14(d) | `crates/testkit/tests/suite/manager/mg7_hours.rs`: `mg7_c14a_asleep_at_night_waits_for_the_morning`, `mg7_c14b_another_answer_releases_it`, `mg7_c14c_a_wakes_ready_releases_it`, `mg7_c14d_asleep_inside_the_hours` |
| C15(a), C16(a) | `mg7_hours.rs`: `mg7_c15a_weekend_and_summer_time`, `mg7_c16a_no_key_idle` |
| C17(a), C17(b) | `mg7_hours.rs`: `mg7_c17a_across_a_crash`, `mg7_c17b_across_a_network_loss` |
| C18(a), C18(b) | `mg7_hours.rs`: `mg7_c18a_retention`, `mg7_c18b_pruned_after_a_delivery` |
| C19(a), C19(b) | `mg7_hours.rs`: `mg7_c19ab_deleting_a_session_keeps_what_is_owed` (one test, both rows, with a17's schema check) |
| C20(a)–C20(c) | `mg7_hours.rs`: `mg7_c20ab_health` (both rows), `mg7_c20c_the_lane` |

## Assumptions
- `session_ref` is the session id in decimal ("S7" read as session 7).
- A failed status read follows the same answer table as the completion (5xx → backoff, asleep → the hours, 401 /
  not deployed → held).
- An unknown refusal, and any other 422, is held as `invalid_request`. A bad reply follows the backoff.
  `NotConfigured` → idle.
- The photographer picker releases held rows through `save_with`, like any save. Key set and key clear release too.
- The asleep wait lives in memory only. After a restart, rows wait for their stored `next_at`.
- An open status's `photographyRef` is stored in `work_items` (as a done answer's is).
- `frozen_worker` is the current photographer whatever the switch's state. Whether a row is written is decided at the
  commit, where the key is read fresh.
- `attempts` is not reset when a held row is released.
- C6(a)/C6(b): the baseline is `TestApp::with_fake_shop()`. A publish needs commerce, and `TestApp::new()` has none.
- The outbox looks for a due row before it reads the key, so a Mac with nothing owed never reads the keychain
  (`p50_camera_settings_and_support::c5e`).

## Deviations
- **C12(b):** with 1 s doubling the 10th wait is 512 s, not 600 s (MC-MG12 §5; MG1's `outbox_backoff_ms` caps at
  600 s). The test asserts 10th = 512 s, 11th = 600 s, 12th = 600 s (twelve 500 answers). The plan's
  "10th and 11th are 600 s" is off by one wait.
- **Files beyond the plan's lists** (needed for the rows):
  - `crates/testkit/src/test_app.rs`: `TestApp::tick` also ticks the outbox; `pause_outbox` / `resume_outbox`.
  - `crates/core/src/domain/{publish.rs, work.rs}`, `crates/core/src/services/publish.rs`,
    `crates/infra/src/sqlite/ensure.rs`.
  - `crates/integrations/src/work/manager/wire.rs`: `photographyRef` is omitted when none.
  - Declared test additions: `p01_storage_identity.rs` (the new column and table) and `cr32_query_plans.rs` (a
    GROWING row for `work_completions`).
- **Combined tests:** the C19 rows are one test (`mg7_c19ab_…`), and C20(a)/(b) are one test (`mg7_c20ab_health`).
- **Left to MG8:** Health's window name for `work_completions_held` (`apps/desktop/src/features/health/HealthPage.tsx`,
  outside this perimeter). The Health item and its detail text exist in the backend now; the page has no friendly
  name for it yet.

## Files changed
- **Code:**
  - `crates/core/src/domain/{publish.rs, work.rs}`
  - `crates/core/src/mechanisms/work.rs`
  - `crates/core/src/ports/store.rs`
  - `crates/core/src/services/publish.rs`
  - `crates/core/src/services/work/{outbox.rs (new), mod.rs, wake.rs}`
  - `crates/infra/src/sqlite/{ensure.rs, store.rs, session_delete.rs}`
  - `crates/integrations/src/{lib.rs, work/mod.rs, work/manager/wire.rs}`
  - `crates/testkit/src/test_app.rs`
- **Tests:**
  - `crates/testkit/tests/suite/manager/{mod.rs, mg7_row.rs (new), mg7_sender.rs (new), mg7_hours.rs (new)}`
  - `crates/testkit/tests/suite/{p01_storage_identity.rs, cr32_query_plans.rs}` (declared additions)
- **Docs:**
  - `docs/guide/{02_architecture.md, 03_rules_and_principles.md, 04_change_impact.md}`
  - `docs/implementation/plans/MG7_completion_outbox.md` (Tracker line, Review log)
  - this handoff
- **Not touched:** no frontend file and no generated bindings. No tool-recorded state. No mutation files (no
  mutation regime, flow.md).

## Checkpoint SHA
8b257c75 (U1) · b9a4ab6a (U2) · 2112773f (U3) · the close commit (the gate fix in `outbox.rs`, the plan, this handoff).

## Stamp
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ok |
| `cargo test --workspace` | first run: 4410 passed, 1 failed (`p50_camera_settings_and_support::c5e_no_support_does_not_read_keychain_secrets`: the outbox read the keychain on every tick). Fixed (due row before key). Re-run of the failing file with `manager::mg7_`: 71 passed. `cargo test --workspace --doc` (not reached in the first run): ok. |
| `cargo clippy --workspace --all-targets -- -D warnings` | ok, no warnings |
| `cargo fmt --all -- --check` | ok |
| `cd apps/desktop && npm run typecheck` | ok |
| `npm test` | ok (303 files, 2173 tests) |

## Manual try-out
With the local Manager up (`tools/manager_local/run.sh`), the dev app configured as in MG2 and a Shopify dev store
connected on the scratch data (`PSM_DATA_DIR=$HOME/psm-manager-dev`):
1. Shoot `PSMT-05` (a never-started Photography step) **with time tracking switched off**. Switch tracking back on,
   then publish. `tools/manager_local/run.sh read PSMT-05`: the step is **completed** and its time is **marked
   inaccurate**.
2. Shoot and publish `PSMT-01` with tracking on. `read PSMT-01` shows the step completed with real minutes, **not**
   marked. The header now says **Tracking · PSMT-01 · published**.
3. `tools/manager_local/run.sh sleep`, then republish `PSMT-01`. Settings → Manager shows nothing held, and the
   launcher's log shows no wake. When you open a session again (which wakes Manager), the completion is delivered
   (`already_completed`).
4. Replace the key with `wrong` and publish `PSMT-02`. Health shows **1 completion(s) to Manager waiting**. Paste the
   right key back and save: it is delivered.

## ⚠ OWNER DECISIONS REQUIRED (0)
none
