---
plan: MG4_wake_flow
role: implement
round: 1
state: DONE
date: 2026-12-12
actor: claude (opus, pipeline-implementer; runner default "codex")
---
# Handoff: MG4_wake_flow, implement r1

Gate: the intention is RATIFIED (book map header; 09D RATIFIED 2026-12-11). `depends_on: [MG3_activity_tracker]` has
Tracker APPROVED (2026-12-12). MG4's Tracker was `NOT_STARTED`. Both units were worked in order, each with its own
checkpoint, and the closing gate ran once at the end.
**I did not try it in the running app or against the local Manager.** The proof is the suite and vitest.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## What was built
- **A sleeping Manager is woken once, by whoever needs it.** Manager may be asleep when:
  - the photographer opens or switches a session,
  - a heartbeat goes out, or
  - the photographer presses Test connection.

  In each case the Mac starts **one** wake for the whole app. It checks Manager's status every few seconds and shows
  the phase ("Starting the database" … "Final checks"). When Manager is ready, the same message is sent again with the
  same sequence, so Manager books from the moment it lands. If that message still fails it is retried a few times.
  Nothing wakes Manager a second time for it.
- **Everyone waits on the same wake.** While the wake runs:
  - if the photographer switches session again, only the newest session is sent once Manager is ready;
  - if they leave the session, switch tracking off or close Settings, the wake stops: nobody waits any more;
  - no heartbeats go out.
- **A failed wake never knocks again by itself.** These are the outcomes when the wake does not succeed:
  - **"Manager couldn't start":** waits for **Try again** (with "contact the Manager admin" when Manager says an
    operator is needed). Meanwhile nothing is sent at all, even with the photographer at work.
  - **"Manager is taking too long to start"** (15 minutes), **"Manager unavailable"** (an answer we don't know) and a
    refused wake address: retries and heartbeats stay quiet. The photographer's next real action may wake again.
  - A refused wake address also appears on Settings → Manager as "The wake address was refused (403)".
- **Never woken by:** the launch check, the quit message, Settings' photographer and reason lists, and any answer that
  shows Manager is awake (401, 404, 409, 422).
- **Test connection while asleep** answers "Starting Manager…" at once. It changes to "Connected" when Manager is up.
  Closing the page stops the wait.
- **Commands:** `work_wake_retry` (Try again) and `work_test_stop`, both thin. Their bindings, `workWakeRetry` and
  `workTestStop` in `services/work.ts`, and the read-guard class ACTION. ManagerPage calls `workTestStop` when it
  closes. The indicator's look is MG5's; this milestone sets `TrackerState::Waking { phase }`, `WakeFailed`,
  `WakeTooLong`, `WakeRefused` and `Unavailable`.

## Tests → criterion rows
Every row has one test at its boundary (`TestApp` over the fake Manager; the wake routes are scripted).
`crates/testkit/tests/suite/manager/mg4_wake.rs` (U1):

| Row | Test | What it asserts |
|---|---|---|
| MG4·C1(a) | `mg4_c1a_one_flow_then_the_same_set` | exact timeline set@0, wake@0, status@3/6/9, set@9; equal bodies; one wake |
| MG4·C1(b) | `mg4_c1b_the_phases_shown` | `work_state` phase after each check Database/Server/Application/HealthCheck/none, then Tracking |
| MG4·C2(a) | `mg4_c2a_sleeping_then_starting` | set, wake, wake, status, set |
| MG4·C2(b) | `mg4_c2b_asleep_again_mid_flow` | second wake after SLEEPING status; one `work.wake start` log line |
| MG4·C3(a) | `mg4_c3a_failed_with_an_operator` | no further status; `WakeFailed{true}`; 30 min of ticks, input, heartbeats and retries due → zero calls |
| MG4·C3(b) | `mg4_c3b_only_try_again` | target(B) → no call; `wake_retry` → wake, status, B's set (takeOver true, newer sequence) |
| MG4·C4(a) | `mg4_c4a_429_on_status` | status@3 (429), @8, @11 READY, set@11 |
| MG4·C4(b) | `mg4_c4b_the_wake_service_fails` | wake@0 (Hang), wake@5, status@8, set@8 |
| MG4·C5(a) | `mg4_c5a_fifteen_minutes` | last status at 897 s; `WakeTooLong` at 900 s; no wake-service call after |
| MG4·C5(b) | `mg4_c5b_after_too_long` | 3 min with heartbeats/retries due → zero calls; target(C) → set (takeOver) then a new wake |
| MG4·C6(a) | `mg4_c6a_a_refused_wake_address` | 403 and 404: flow ends; `WakeRefused`; settings `wake_refused` + detail |
| MG4·C6(b) | `mg4_c6b_an_unknown_version_or_state` | version 2 / state DOZING → ends; `Unavailable` |
| MG4·C6(c) | `mg4_c6c_the_key_never_goes_to_the_wake_address` + `assert_wake_calls_clean` at the end of every C1–C6 test | host `wake.test`, `key_sent: false`, no `X-Beyo-Activity`; API calls carry the key to `manager.test` only |
| MG4·C6(d) | `mg4_c6d_try_again_without_a_failed_wake` | no call |

`crates/testkit/tests/suite/manager/mg4_joiners.rs` (U2):

| Row | Test | What it asserts |
|---|---|---|
| MG4·C7(a) | `mg4_c7a_after_ready_one_502` | sets at 0, 3, 6 with the same bytes; one wake |
| MG4·C7(b) | `mg4_c7b_after_ready_still_502` | sets at 0, 3, 6, 9, 12, then 13, 15, 19 (1 s, 2 s, 4 s); same bytes; one wake |
| MG4·C8(a) | `mg4_c8a_one_flow_for_many` | heartbeat 503 + `work_test()` 503 → `waking` at once; one wake; Test once after READY; one heartbeat on rhythm with the same activity; status `connected` |
| MG4·C8(b) | `mg4_c8b_a_newer_set_replaces_the_waiting_one` | after READY only B (sequence A+1, takeOver true) |
| MG4·C8(c) | `mg4_c8c_stale_ignored_after_ready` | sets at 0, 3 only; `Tracking` PSMT-01 |
| MG4·C9(a) | `mg4_c9a_leaving_the_session_ends_the_flow` | `work.wake end outcome=nobody`; no set nothing, no status call; `Idle` |
| MG4·C9(b) | `mg4_c9b_test_connections_page_closes` | `nobody` at the next tick; only the first wake |
| MG4·C9(c) | `mg4_c9c_switching_off_ends_it` | `nobody`; one `work.wake start`; no call after the save |
| MG4·C10(a) | `mg4_c10a_a_heartbeat_waits_without_being_re_sent` | heartbeats at 60, 120; READY at 63 |
| MG4·C10(b) | `mg4_c10b_no_heartbeat_while_a_flow_runs` | 3 min of flow, zero heartbeats |
| MG4·C11(a) | `mg4_c11a_non_joiners_never_wake` | launch GET 503, launch set 503, quit set 503, both lists 503 → zero calls to `wake.test` |
| MG4·C11(b) | `mg4_c11b_non_asleep_answers_never_wake` | 401, 404 Not Found, 409 SUPERSEDED, 422 INVALID_REQUEST → zero calls to `wake.test` |
| MG4·C12(a) | `mg4_c12a_test_connection_wakes` | `waking` at once, status `waking`; wake, status, workers; then `connected` |
| MG4·C12(b) | `mg4_c12b_barred_after_failed` | after FAILED: `network` / `Manager couldn't start`, no new wake; `wake_retry` → a wake |
| MG4·C13(a) | `mg4_c13a_headers_over_a_session` | get/set/heartbeat/reasons `user`; Test `background`, list `user`; wake calls none |
| MG4·C13(b) | `mg4_c13b_the_quiet_hour` | set nothing answered `paused`; 60 min of ticks → zero calls |

Declared re-derivations (each keeps its input and changes only its expected outcome):
- `mg1_settings.rs`: `mg1_c13c_no_answer_starts_a_wake` (was `…_is_a_network_error_without_waking`). The answer is now
  `waking`, and one `POST /system/wake` follows.
- `mg3_sender.rs`: `mg3_c9d_asleep_starts_the_wake_flow` (was `…_interim_asleep_is_retried_without_a_wake`). There is
  one `set`, then the flow's wake, and the `set` is not sent again.

No unit tests were added. The status machine is proved through rows C1–C6.

## Assumptions
1. After READY a waiting heartbeat is not re-sent. C8(a)'s "the heartbeat's bytes once" is read as **one heartbeat
   naming the same activity**, sent on its rhythm. This follows MC-MG15 §2 ("it is not re-sent") and C10(a).
2. While a flow runs, or FAILED bars the next one, a `set` naming nothing is **not sent**. It is done at once and the
   applied activity becomes null (WJ.4). This covers leaving the session (C9(a)) and the switch-off farewell (C9(c)).
3. Bars:
   - Under any bar, no heartbeat and no retry leaves.
   - Under FAILED, no new `set` leaves either. It waits parked, and Try again starts the flow with it.
   - Under the other bars a new `set` may leave. Only a `takeOver` `set` or Test connection may start a flow.
   - Any non-asleep answer from Manager lifts the other bars.
   - A Settings save leaves a bar as it is.
4. R-MG4's 60 s takeover window also applies to a `set` waiting in a flow. That `set` is replaced by a `takeOver: false`
   one, which waits in its place.
5. A started flow always sends its first wake. So Try again with nobody waiting sends one wake and then ends `nobody`.
6. Test connection:
   - It always makes its own call, even while a flow runs. Asleep, it joins.
   - If a flow ends without READY while Test waits, the settings status becomes `network` with that ending's text.
   - If it is still asleep after its 3 re-sends, the status is `Manager did not answer`.
   - `work_test_stop` resets a stored `waking` to untested.
7. The indicator shows `Waking` only while a `set` or heartbeat waits. A bar's end state shows app-wide while the bar
   holds.
8. `WakeError::Unavailable` (another status, an unreadable body, a bad wake address) ends the flow as `unknown`.
9. `Joiner` has three variants: `Set`, `Heartbeat`, `Test`. MG6 adds `Search` and `Correction`. WJ.3's
   `last_awake_mono` is not built here (it has no MG4 row and is read only by MG7's outbox), so MG7 adds it.
10. Within one lane turn the calls go in this order: the tracker's request, then the flow's call, then the re-sends after
    READY. They run one after the other.

## Deviations
- **Unit split:** U1 already contains the joining of `set`, heartbeat and Test connection (U2's task 1). U1's own rows
  (C1, C3(b)) and its declared re-derivations need them. U2 then added the tests and the guide; its listed production
  files needed no further change.
- **Undeclared test edit:** `mg3_sender.rs` `mg3_c6b_one_request_in_flight` now scripts a 500 where it scripted a
  time-out. With MG4 an asleep A waits in the flow and B waits in its place (MG4·C8(b)), which is not that row's
  subject. Its expected outcome is unchanged.
- **Fixture line:** the module mock in `apps/desktop/src/features/manager/__tests__/mg2_settings_page.test.tsx` gains
  `workTestStop`. The declared ManagerPage cleanup calls it on unmount, and vitest throws on a missing mock export.
- **Re-derived tests renamed** after their new outcome (above).
- **The full suite ran detached.** `cargo test --workspace` needs more than the tool's 10-minute foreground limit. No
  other command ran while it was running.

## Files changed (write perimeter)
- Production:
  - `crates/core/src/services/work/wake.rs` (new)
  - `crates/core/src/services/work/{mod.rs, tracker.rs}`
  - `apps/desktop/src-tauri/src/{commands/work.rs, lib.rs}`
  - `apps/desktop/src/services/{work.ts, bindings.ts (generated)}`
  - `apps/desktop/src/lib/query/readGuard.ts`
  - `apps/desktop/src/features/manager/ManagerPage.tsx`
- Tests:
  - `crates/testkit/tests/suite/manager/{mg4_wake.rs, mg4_joiners.rs}` (new)
  - `crates/testkit/tests/suite/manager/{mod.rs, mg1_settings.rs, mg3_sender.rs}`
  - `apps/desktop/src/features/manager/__tests__/mg2_settings_page.test.tsx`
- Docs:
  - `docs/guide/{02_architecture.md, 03_rules_and_principles.md, 04_change_impact.md}`
  - `docs/implementation/plans/MG4_wake_flow.md` (Tracker line, Review log)
  - this handoff
- Mutation-probe files: none (flow.md: no mutation regime).
- Not committed: `.pipeline/runs/mg4_close_test.log` (the suite log; `.pipeline/` is the runner's, uncommitted).

## Checkpoint SHA
- U1 `8811a9da`: the flow, joining, commands, re-derivations.
- U2 `e2ea80ae`: the joiner tests, the guide.
- Close: the `CHECKPOINT (not approved): MG4 close` commit that holds this handoff, the Tracker line and the Review log.

## Stamp
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ✓ |
| `cargo test --workspace` | exit 0; 4 310 passed, 0 failed |
| `cargo clippy --workspace --all-targets -- -D warnings` | ✓ |
| `cargo fmt --all -- --check` | ✓ |
| `cd apps/desktop && npm run typecheck` | ✓ |
| `npm test` | 301 files, 2 153 tests ✓ |
| Unit commands: `manager::mg4_wake::` (14 ✓); `manager::mg4_joiners:: manager::mg4_wake:: manager::mg1_settings:: manager::mg3_sender::` (61 ✓); `manager::` (all MG1/MG3/MG4: green) | |

No failure existed before this milestone.

## Manual try-out
Use the local Manager, with the dev app configured as in MG2: both addresses at the launcher (wake address
`http://127.0.0.1:8766`), key pasted, a photographer and the reason chosen, tracking on.
1. Open the `PSMT-01` session and click in the window. `tools/manager_local/run.sh read PSMT-01` shows it working.
2. In a second Terminal, run `tools/manager_local/run.sh sleep`. The local Manager stops as if asleep.
3. Wait a minute, until the next heartbeat finds it asleep. The launcher's log shows the wake stub receiving one wake,
   then status checks. The local Manager starts again, and `read PSMT-01` shows it working again.
4. Run `sleep` again, then go back to the Sessions page. Nothing wakes Manager: the launcher's log shows no wake.
5. Open Settings → Manager and press **Test connection** while it sleeps. It says **Starting Manager…**, then
   **Connected**.
