---
plan: MG3_activity_tracker
role: implement
round: 1
state: DONE
date: 2026-12-12
actor: claude (opus, pipeline-implementer; runner default "codex")
---
# Handoff: MG3_activity_tracker, implement r1

Gate: intention RATIFIED (book map header; 09D RATIFIED 2026-12-11); `depends_on: [MG2_settings_page]` Tracker
APPROVED (2026-12-11); MG3 Tracker was `NOT_STARTED`. This session **resumed** the first one, which a usage limit cut
off during Unit 4 (the plan's resume note). Units 1–3 were already checkpointed and were not redone. This session kept
the uncommitted Unit 4 work (all of it was right), finished Unit 4, checkpointed it, and ran the closing gate once.
**Not tried in the running app or against the local Manager.** The proof is the suite, the IPC tests and vitest.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## What was built
- **Time follows what the photographer works on.** With Settings → Manager filled in and Time tracking on, the Mac
  tells Manager, moment to moment, what the photographer at this Mac is doing:
  - photography-task time on the item whose session is on screen;
  - published-item time when that item is already published (an archived or shop-only item opened to look at counts
    too, although the camera never switches to it);
  - nothing after the idle minutes with no key, pointer or wheel input, no phone action and no new photo of the
    tracked item. A locked screen or a sleeping Mac goes idle at once.
- **Manager hears it once per change.** One request at a time. Quick switches end in one message naming where the
  photographer ended up. A heartbeat goes every minute while time runs. Failures are retried with the same message for
  up to about a minute, then replaced.
- **What Manager answers is followed.**
  - Stopped in Manager, or continued on another Mac: this Mac stays quiet until the photographer acts (Continue / Track
    here, opening another session, picking another photographer).
  - An item with no photography task is booked as the pause reason (e.g. *Product photos*). An item Manager can't
    identify is booked without the item, and the log says which.
  - A refused key, worker or reason switches tracking off until the next save of the settings.
  - Accepted task work is remembered per item (`work_items`).
- **Photographer change and switching off.** Changing **Who's shooting?** stops the old photographer's time, then
  starts the new one's. Switching tracking off stops the time.
- **Launch and quit.**
  - At launch the Mac reads Manager's activity and says "nothing". It never wakes a sleeping Manager.
  - Quitting says "nothing" once and waits at most 2 seconds.
- **Not in this phase.** No indicator is drawn yet (MG5). The state is readable through `work_state`, and
  `work_changed` re-reads it.
- **Manager off changes nothing else.** With no key, a refused key, Manager not deployed or no network, capture,
  search and publish behave exactly as without Manager. No command waits on Manager.

## Units and checkpoint SHAs (in order)
| Unit | What | SHA |
|---|---|---|
| U1 | Inputs and D: the tracked session, idle, published? with the write-once shop-pictures fact and its backfill, Off | `d816d82f` |
| U2 | The sender: one in flight, sequence, coalescing, `takeOver` causes, retry identity, the takeover window, heartbeats | `85acf1c5` |
| U3 | Answers: reconcile, ended reasons, latches, fallbacks, Off answers, accepted task work, the photographer pair, switching off | `5a0508fe` |
| U4 | Launch, quit, the activity lane, phone hooks, screen lock, the window's two reports, `work_state` and the tracker commands, guide | `97bad952` |
| close | Closing-gate fixes (lazy Keychain read, clippy), tracker line, Review log, this handoff | see **Checkpoint SHA** |

## Tests → criterion rows
- **U1** `crates/testkit/tests/suite/manager/mg3_inputs.rs`: `mg3_c1a`…`mg3_c1e`, `mg3_c2a`…`mg3_c2d`, `mg3_c3b`,
  `mg3_c3c`, `mg3_c4a`…`mg3_c4c`, `mg3_c5a`, `mg3_c5b`. C3(a) is a unit test of `mechanisms::work::published`
  (`crates/core/src/mechanisms/work.rs` tests; a core mechanism the plan lists).
- **U2** `crates/testkit/tests/suite/manager/mg3_sender.rs`: `mg3_c6a`, `mg3_c6b`, `mg3_c7a`…`mg3_c7c`, `mg3_c8a`…`mg3_c8c`,
  `mg3_c9a`…`mg3_c9d`, `mg3_c10a`, `mg3_c11a`…`mg3_c11d`.
- **U3** `crates/testkit/tests/suite/manager/mg3_answers.rs`: `mg3_c12a`, `mg3_c12b`, `mg3_c13a`…`mg3_c13d`, `mg3_c14a`,
  `mg3_c14b`, `mg3_c15a`…`mg3_c15c`, `mg3_c16a`…`mg3_c16c`, `mg3_c17a`, `mg3_c17b`, `mg3_c18a`…`mg3_c18c`.
- **U4**
  - `crates/testkit/tests/suite/manager/mg3_lifecycle.rs`: `mg3_c19a_launch_reads_then_says_nothing_as_a_new_instance`,
    `mg3_c19b_launch_never_wakes`, `mg3_c19c_another_mac_owns_it`, `mg3_c20a_quit_says_nothing`,
    `mg3_c20b_quit_is_bounded_and_quiet` (a blocking transport; measured with `Instant`), `mg3_c23a_phone_hooks` (real
    HTTP to `TestPhone`), `mg3_c23b_a_camera_photo_ends_idle`, `mg3_c24a_manager_off_changes_nothing_else`.
  - `crates/integrations/src/quit.rs` tests: `mg3_c20c_the_quit_has_a_work_step`.
  - `apps/desktop/src-tauri/src/commands/work.rs` `tests::mg3` (through the IPC with `tauri::test`):
    `mg3_c24b_nothing_waits_on_manager` (the lane is inside a 2 s call while the three commands run, each < 50 ms),
    `mg3_c25a_state_and_event` (one `WorkChanged` after `started`, none after the unchanged heartbeat; `work_state`'s
    JSON).
  - `apps/desktop/src/features/manager/__tests__/mg3_target_report.test.tsx`: `mg3_c21a_the_window_reports_its_own_target`,
    `mg3_c21b_a_follow_is_not_reported`.
  - `apps/desktop/src/features/manager/__tests__/mg3_input.test.ts`: `mg3_c22a_input_signals_at_once_then_once_per_15_s`.
  - `apps/desktop/src/lib/query/__tests__/mg3_bridge.test.ts`: `mg3_c25b_work_changed_reads_every_kept_work_query_again_once`.

## Assumptions
1. **Launch reconciliation in the lane's tick.** The launch runs as the activity lane's first tick after the window's
   first report, or 5 s after the tracker was created (the per-process `Tracker` memory holds `launched`). There is no
   separate `WorkService::start` called from `open_with_adapter_bind`. The outcome is the same and only one place sends.
2. **The activity lane is per App.** The thread is started in `App::build` with `run_startup` and joined within
   `BACKGROUND_JOIN_BOUND` in `shutdown`, like the conversations lane. The tracker's own lane lock keeps the threads of
   two Apps from interleaving across a settings rebuild. The tracker memory (`WorkRuntime`) survives rebuilds (TK.4).
3. **Quit waits for a call already in flight.** The quit `set` waits for a lane call that is still running (one request
   in flight, MC-MG11 §2), so it may not leave at all within its 2 s bound. Quit still returns within 2 s.
4. **C24(a) baseline and step order.**
   - The comparison app is `TestApp::with_fake_shop()` (the base of `with_manager()`). `TestApp::new()` has no shop to
     publish to.
   - The steps run publish → capture → search. The publish helper renders only its own Main photo.
   - The helper's clock-stamped file name is normalised.
5. **C25(a) at the command layer.** It is tested through the desktop IPC (`work_state`'s DTO and the event count
   together), not in the Rust suite.
6. **`ended · completed` is remembered.** It is stored like a fallback (per item and item reference), so the next `set`
   names the item as published-item work (09D §6.4).
7. **The key's presence is read lazily.** It is read only when it decides something: a photographer and a pause reason
   are set, or a `set` nothing is owed. Without this, every launch of an app that never set up Manager read the Keychain
   (P50's rule: an app without camera support reads no Keychain secret).
8. **A quick relaunch can show "continued on another device".** Taken from the fake's model of probe P4, which the plan
   cites: a relaunch while Manager still holds the previous instance's activity gets 409 `INSTANCE_SUPERSEDED` for its
   launch `set`. The tracker then shows Superseded until the photographer acts (C19(a)/(c); 09D §6.5 says this is shown,
   not fought). After a crash the owner may see it until they open a session or press Track here; Manager's 3-minute
   sweeper ends the old time.

## Deviations
- **`crates/infra/src/sqlite/session_delete.rs`** is not in the plan's file lists. `work_items` was added to the item
  tables deleted with the session's item, as `master_plan_manager.md` §4.4 requires. Without it, deleting a session left
  a `work_items` row naming a deleted item id. No test row covers it, and `a17_delete_session` stays green unchanged.
- **`mg3_answers.rs` helpers made `pub(crate)`.** `refusal`, `tracking_a` and `stopped_in_manager` are now shared with
  `mg3_lifecycle.rs`. Test-only type aliases were added in `mg3_answers.rs` / `mg3_inputs.rs` (clippy `type_complexity`).
- **`crates/core/src/services/work/tracker.rs` `Step::Send` is boxed** (clippy `large_enum_variant`).
- **No change to `apps/desktop/src/services/events.ts`.** `onWorkChanged` already existed (MG1).

## Files changed
Declared write perimeter of the phase, over `d816d82f^..HEAD`:
- **Core:** `crates/core/src/{domain/work.rs, mechanisms/work.rs, ports/store.rs, services/remote.rs,
  services/work/mod.rs, services/work/tracker.rs}`.
- **Infra:** `crates/infra/src/sqlite/{ensure.rs, store.rs, session_delete.rs}`.
- **Integrations:** `crates/integrations/src/{lib.rs, session_actions.rs, quit.rs, phone/routes.rs, work/mod.rs}`.
- **Testkit:**
  - `crates/testkit/src/test_app.rs`;
  - `crates/testkit/tests/suite/{cr1_session_row.rs, cr32_query_plans.rs, h1_remote_record.rs, h2_row_pictures.rs,
    p01_storage_identity.rs}` (the declared additions);
  - `crates/testkit/tests/suite/manager/{mod.rs, mg3_inputs.rs, mg3_sender.rs, mg3_answers.rs, mg3_lifecycle.rs}`.
- **Desktop:** `apps/desktop/src-tauri/{Cargo.toml, src/lib.rs, src/screen_lock.rs, src/commands/work.rs}`, `Cargo.lock`.
- **Window:** `apps/desktop/src/{App.tsx, services/work.ts, services/bindings.ts (generated), lib/query/{keys.ts,
  reads.ts, bridge.ts, readGuard.ts}, features/manager/useWorkInput.ts}`.
- **Window tests:** `apps/desktop/src/features/manager/__tests__/{mg3_target_report.test.tsx, mg3_input.test.ts}`,
  `apps/desktop/src/lib/query/__tests__/mg3_bridge.test.ts`.
- **Guide:** `docs/guide/{02_architecture.md, 03_rules_and_principles.md, 04_change_impact.md}`.
- **Process:** `docs/implementation/plans/MG3_activity_tracker.md` (Tracker line, Review log) and this handoff.

No archgraph or other tool-recorded state. No mutation-probe files.

## Checkpoint SHA
U1 `d816d82f` · U2 `85acf1c5` · U3 `5a0508fe` · U4 `97bad952` · the close checkpoint: the commit that adds this
handoff (`git log -1 -- docs/implementation/handoffs/implementer/handoff_MG3_activity_tracker_implement_r1.md`).

## Stamp
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ✓ |
| `cargo test --workspace` | 1 failure: `p50_camera_settings_and_support::c5e_no_support_does_not_read_keychain_secrets` (MG3's tracker read the Keychain at each tick since U1). Fixed (Assumption 7); re-ran `cargo test -p psm-testkit --test suite -- manager:: p50_camera_settings_and_support::` → 113 passed; `cargo test -p psm-desktop --lib mg3` → 2 passed. Every other target green: suite 2419/2420, core 704, desktop 156, integrations 173, … |
| `cargo clippy --workspace --all-targets -- -D warnings` | ✓ (after the box and the aliases) |
| `cargo fmt --all -- --check` | ✓ |
| `cd apps/desktop && npm run typecheck` | ✓ |
| `npm test` | ✓ 301 files, 2153 tests |

Unit 4 commands, before its checkpoint:
- `manager::mg3_lifecycle::` 9 ✓ (C25(a) then moved to the IPC test);
- `cargo test -p psm-integrations --lib quit` 4 ✓;
- `cargo test -p psm-desktop --lib` 156 ✓;
- `export_bindings` ✓ (bindings unchanged after regeneration);
- vitest `src/features/manager src/lib/query src/features/shell` 22 files ✓;
- typecheck ✓;
- `cr18_smooth_updates::cr18_c3` ✓ (the quit steps with `work` added).

## Manual try-out
Follow the plan's Manual try-out (local Manager: `tools/manager_local/run.sh up`; the dev app configured as in MG2:
addresses `http://127.0.0.1:8765` / `http://127.0.0.1:8766`, key, `psm-test` and `psm-test-2`, **Product photos**,
Time tracking on, **Who's shooting?** = `psm-test`):
1. New session for `PSMT-01`; **click anywhere in the window** (the app starts idle). `tools/manager_local/run.sh read
   PSMT-01` shows Photography **working** for `psm-test`.
2. Back to the Sessions page; `read PSMT-01`: **paused**.
3. Open the session again, then don't touch the Mac for the idle minutes (set **Idle pause after** to 1 minute first),
   or lock the screen: `read` shows paused. Touch the window: working again.
4. A session for `PSMT-04` (no task in Manager): `read PSMT-04` shows the time booked as **Product photos**.
5. Switch **Who's shooting?** to `psm-test-2` while `PSMT-01` is open: `psm-test` paused, `psm-test-2` working.
6. Quit with ⌘Q: `read` shows nothing running.

There is no indicator yet (MG5). The app log (`psm::work` lines: `work.set`, `work.heartbeat`, `work.answer`,
`work.quit`) shows what was sent. After relaunching right away, the first launch message may be refused as "continued
on another device" (Assumption 8). Opening a session sends again with takeover.
