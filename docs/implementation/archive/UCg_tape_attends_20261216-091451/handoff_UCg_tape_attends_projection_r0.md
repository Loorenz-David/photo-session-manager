---
plan: UCg_tape_attends
role: projection
round: 0
verdict: AMENDMENTS_REQUIRED
date: 2026-12-16
actor: opus (pipeline-projectionist)
---
# Projection of UCg_tape_attends (round 0)

The plan can be built, and the Bluetooth library calls it depends on are real and correctly described. But five gaps
would have an implementer guess, or would make a test fail against a correct build. The most important one: as planned,
the app asks the Mac for an already-connected tape only when measuring starts after the app's first minute. Opening
Measure right after launch, which is exactly the owner's try-out step 4, would never pick that tape up. The others are
mostly about the starting state of the tests, plus one expected list in which an arithmetic slip left out one attempt.
None of this needs the owner. The book already answers each point, so the coordinator can fold the amendments into the
plan and master plan, and then the implementer prompt can be compiled.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner: every finding is a plan amendment or a delegation the book already supports.

## Decision ledger
| # | Decision point | Classification | Proposed routing |
|---|---|---|---|
| L1 | **Retrieve when attending begins during a fast phase that is still searching.** AT.1 and UCg·C1(d) say "becomes the attend phase without restarting its scan" and push no `Retrieve`. At launch `measuring::startup` → `use_device` (`crates/integrations/src/measuring/mod.rs` 451–455) starts a 60 s fast phase. A run opened in that minute never asks the system for the held tape. A held tape does not advertise (S6), and AT.2 never retrieves again, so the scan cannot find it. Manual try-out step 4 ("app restarted … open Measure: takes the tape at once") fails whenever Measure opens within a minute of launch, and also within 60 s of any disconnect. 10I §14 says "it **first** asks the system for a tape it still holds connected". The "nothing when … already searching" clause covers starting a fast phase, not the retrieve. | plan gap (master plan §5 AT.1 + plan C1(d)) | Amend AT.1: a fast phase still searching becomes the attend phase with `Retrieve` and `Status(Searching)`, with no new `StartScan` and no `power`/`forget`. Amend C1(d)'s outcome to `Retrieve`, `Status(Searching)`: no second `StartScan`. Re-read the task-2 text of U1 to match. The coordinator may instead keep AT.1 as is, but must then reword try-out step 4 ("wait a minute after launch") and record why. |
| L2 | **Where "attending" lives and what keeps it.** AT.1 says "no chosen tape → nothing but remembering `attending`". U1 task 2 says the adapter calls `set_attending(true)` only with a chosen tape "and keeps `Idle` otherwise". Nothing says (i) who remembers the flag, (ii) whether `ReconnectPolicy::stop()` keeps it (it runs on `PoweredOff`, on a Fault and on `Use`), or (iii) what `Use(Some)`, `Reconnect` or `PoweredOn` do while attending. The policy's `on_reconnect` attend branch is also missing from U1 task 3's list. Three planned outcomes depend on it. **(a)** The declared re-derivation of `mt5_c6b`: `run_rig` opens the run **before** the tape is chosen (`mt5_reekon.rs` 279–302, then `connect()` 320–325). `attend(true)` therefore arrives with no tape, and only a remembered flag gives `[retrieve:<SYNC>, start_scan:<BATTERY>]` and `Searching` at the later disconnect. Without one, the test keeps its old outcome. **(b)** C5(d): `PoweredOff` → `policy.stop()` (`adapter.rs` 419), then `PoweredOn` must enter attend with `retrieve`. **(c)** C4(b): `Use` of a new tape while attending. | plan gap | Amend U1 task 2/3 and AT: the adapter keeps `attending` whatever the tape or link state. `stop()` does not clear it. Whenever the adapter starts looking for the chosen tape while attending (`Use(Some)`, `Reconnect`, a `PoweredOn` after `PoweredOff`, a disconnect), the policy enters the attend phase (AT.1 policy entry: `Retrieve`, `Status(Searching)`, `StartScan`). `power()`/`forget()` run only on `attend(true)`, Retry and `PoweredOn` (AT.6), never on `Use` or a disconnect, which keeps `mt5_c6b`'s `[retrieve, start_scan]`. Name `on_reconnect` among the attend branches. |
| L3 | **UCg·C1(b) expected list omits an attempt.** AT.2 from a failure at 0 s gives attempts at 0, 1, 3, 7, 15, 23, 31, **39**. The `trace` helper includes deadlines `<= to` (`reconnect.rs` 333–336), so a 0–40 s trace records `Connect` at 39. The row lists only up to 31. | plan gap (count) | Amend C1(b) to "`Connect` at 0, 1, 3, 7, 15, 23, 31, 39 s", or trace 0–38 s. |
| L4 | **Starting state of the adapter rows (C3, C5(d), C6).** "A tape chosen, not connected" can be read two ways. `use_device` + `step` leaves a fast phase still searching (`start_scan` already recorded), where AT.1 does no `power`/`forget` and (today's AT.1) no `retrieve`, so C3(a) and C3(b) fail. Entered from the slow phase, C6(a)'s "`start_scan` recorded once and no `stop_scan`" counts the fast phase's own `start_scan` and its `stop_scan` at 60 s unless the count starts at `attend(true)`. | plan gap (decidability) | Name one rig start for C3–C6: tape chosen (`use_device`, `step`), clock +60 s and `step` (fast phase ended unseen: `NotFound`, scan stopped). Calls and events are counted from `attend(true)` (C3, C6) or from the trigger (C5). With L1 adopted, C6(a) could instead start inside the fast phase; either way the plan must say which. |
| L5 | **UCg·C4(b) fixture is incomplete.** "Use another tape … `connect:<NEW>` recorded" needs NEW's advert: a second peer id and device id via `fixtures::tape_advert`, pushed after the `Use`. `ScriptedLink` reads are global per characteristic (`fake_ble.rs` 40, 128–131), so NEW's Serial Number read returns `A1B2…` ≠ NEW. That attempt mismatches and calls `disconnect:<NEW>`, which also hangs, inside the same `step`. "`disconnect` recorded once" then fails against a correct build. The row also does not say whether the adapter is attending (see L2). | plan gap (fixture) | Amend C4(b): set `reads[SERIAL_NUMBER]` to NEW's id before NEW's attempt, push NEW's advert, and state attending or not. The outcome stays "`disconnect:<PEER>` once, then `connect:<NEW>`". |
| L6 | **UCg·C5(c): order of the forget check and Retry's drop.** Today Retry calls `drop_peer` (`adapter.rs` 366), which disconnects the connected peer. Check "connected" after that and `forget` runs, so the row fails. Check it before (AT.6's sentence order: `power()`, `forget()` "not while a peer is connected", "then proceeds as today") and no `forget` is recorded. | plan gap (minor) | One sentence in U2 task 5: the "no peer connected" test for `forget` is taken **before** Retry drops the peer. |
| L7 | **UCg·C8(a)/(b) cannot fail on this phase's screen change.** `TapeMenu.tsx` 43 and `TapeDrawer.tsx` 18 already render `data-status={tape.status}` and the text (`statusLine` returns `tape.text` for any status other than connected, `lib/measuring/words.ts` 9–13). Both rows pass on `bbd5adc9` as they stand. The only screen change, the `[data-status='searching']` muted-dot selector, is CSS that jsdom does not apply. A reviewer could rate the rows B2 (flow §5). | plan gap (decidability) | Either state that C8 is a regression guard for the new wire value (exercised through the regenerated `bindings.ts` type by `npm run typecheck`) and add "the two `searching` dot selectors are present" to Review mode's read checks, or drop C8 and keep that read check. |
| L8 | Exactness of three outcome cells. C4(a) "no `Reconnecting` that stays" → "status after the elapsed attempt is `Searching`". C7(a)/(b): `FakeSleepInhibitor::held()` returns `Option<String>` (`fake_sleep.rs` 10–12) → `Some("Measuring with the tape")` / `None`. C7(c) "open item A, then open item B": `attach` requires the active session (`services/measuring.rs` 473). Switching the session queues `ActiveSessionChanged`, and that closes A (`SessionSwitched`) if pumped before `open(B)`, which gives `Attend(false)` then `Attend(true)`, not a rearm. | plan gap (wording) | Reword the three cells. For C7(c), name the rearm route of `mt1_run.rs` `mt1_c5f` (same session, the item swapped without an event, then `open`) or "no pump between the switch and `open(B)`". |
| L9 | Bound the other link calls (`retrieve_connected`, `power`, `forget`, `start_scan`, `stop_scan`) with `STEP_TIMEOUT_MS` too. They also wait on a CoreBluetooth reply (`corebluetooth/adapter.rs` retrieve/clear/state futures). A hang there holds the engine lock, which is the same "never ends" failure. The book names only connect steps and disconnect. | free choice | Delegate explicitly: "the implementer may bound them too; no row". |
| L10 | Whether failures counted in a fast phase carry into the attend phase's k (the 1/2/4/8 s ladder) when attending begins mid-fast-phase after a sighting. | free choice | Delegate: smallest option is to restart k at attend entry. Record it under Assumptions. |
| L11 | When attending begins during a fast phase that saw the tape and is waiting for a retry (scan stopped since the sighting), whether to restart the scan for the wait (AT.2 "the scan runs whenever no attempt runs"). C1(d) covers only "still scanning, no sighting". | free choice | Delegate: follow AT.2 (scan during the wait). No row. |
| L12 | Retrieved peers: "the first returned peer becomes the target". If the first is a serial mismatch (C3(c)), whether to try the next returned peer and whether peers in `ignored` are skipped (`ignored` today filters adverts only, `adapter.rs` 407). | free choice | Delegate: skip `ignored` peers, take the first remaining one, and do not iterate within one retrieve. No row. |
| L13 | Whether the adapter's `Disconnected` branch still emits `Reconnecting` before the policy's `Searching` while attending (`adapter.rs` 452–456). Only the final status is asserted (`mt5_c6b`). | free choice | Delegate: smallest option is to skip `Reconnecting` while attending. |
| L14 | What to do when `SleepInhibitor::hold` returns an error (AW). | free choice | Delegate: log `measuring.sleep hold error=…` and continue. No row. |
| L15 | Phone C8 test harness. The plan says `vi.mock('../api')`. The existing drawer tests run the phone against the fake Mac (`phone/__tests__/mt4_drawer.test.tsx`, `phoneEnv`, `mt4_helpers.tapeOf`). | free choice | Delegate: either harness. |

## Reality checks
- Every path in the plan's Files lists exists or is marked new: `ucg_attend.rs`, `ucg_runtime.rs` and the two
  `ucg_searching.test.tsx` files are absent and new; `tape/mod.rs` has `ucf_*` but no `ucg_*` modules yet.
- The plan's line citations hold within a few lines: `adapter.rs` Engine 86–109, `status` 229, `command` 310–375,
  `event` 385–489, `sequence` 491–563, `impl TapePort` 645, `manual` 143; `measuring/mod.rs` `manual` 87, `start`
  120, `health` 189; `mechanisms/tape.rs` `status_text` 69; `camera/runtime.rs` `set_sleep_inhibitor` 397;
  `commands/measuring.rs` `TapeStatusDto` 237–245; `src-tauri/src/lib.rs` runtime start 3863.
- `psm-infra` is a dependency of `psm-integrations` (`crates/integrations/Cargo.toml` 16), so `IokitSleepInhibitor` is
  reachable. `TestTape` has no `sleep` field and `TapeCall` has no `Attend` variant: both are new, as declared.
- **btleplug 0.13.5 (charter rule 17), read in the installed source.** `RetrievePeripheralsOptions { identifiers,
  services }` (`api/mod.rs` 229–235). The default `retrieve_peripherals` is `NotSupported`; CoreBluetooth overrides it
  (`corebluetooth/adapter.rs` ~186–212): both selectors `None` → `NotSupported`, services given → request/reply.
  `clear_peripherals` doc (`api/mod.rs` 562–567): connected peripherals are disconnected silently on CoreBluetooth.
  `adapter_state` (`api/mod.rs` 598). All three match master plan §7.3. One small imprecision in §7.3: a retrieved
  peripheral emits `DeviceDiscovered` **only when it is new to the manager** (`adapter.rs` ~111–116; a known handle is
  reused, which is the stale-handle case `forget` exists for). Nothing in the plan depends on the event, because
  `retrieve_connected` returns the ids directly. That such a peripheral reaches our `events()` as an `Advert` with no
  manufacturer data, which `candidate_of` drops, is harmless.
- The `ScriptedLink` shapes planned (`retrieve:` id list, `power` → `LinkState`, `forget` → `Ok`, hang = a future that
  never completes) are shapes btleplug can produce. Whether a CoreBluetooth call can hang is the evidence's claim
  (usage 2026-12-15 §Measuring and tape).
- The declared counts are right: 8 criteria, 29 rows (U1 8+2, U2 4+3+4+2, U3 4+2).
- The existing `FakeTape` call-list assertions with a run open (`mt1_settings.rs` 164–177, `mt3_phone.rs` 575,
  `src-tauri/src/mt_tests.rs` 143/158) use `.last()`, check no open run, or check before any run, so adding
  `Attend(..)` does not break them. Among the run-rig tests in `mt5_reekon.rs`, only `mt5_c6b` asserts calls (sliced
  after `connect()`).

## Criteria decidability (both questions: test writable now with one exact outcome? fixture producible?)
| Row | Writable now | Producible | Note |
|---|---|---|---|
| C1(a) | yes (pick `t` between slow scans, for example 61 s) | yes (pure) | — |
| C1(b) | **no as written** | yes | L3: the outcome list is missing 39 s. Filter the trace to `Connect` and `Status`. |
| C1(c) | yes | yes | A custom loop is needed to check `wants_scan()` at each `Wait`. |
| C1(d) | yes | yes | Outcome changes if L1 is adopted. |
| C1(e)–(h) | yes | yes | — |
| C2(a), C2(b) | yes | yes (serde internally tagged + flatten round-trips a unit variant) | — |
| C3(a), C3(b) | **no** (start state) | yes | L4. With the policy pushing `[Retrieve, Status(Searching), StartScan]` (C1(a)), "no `start_scan` before connect" forces the attend `on_seen` to clear the policy's scan flag. That is determined by C1(a)+C3(a) together; noted for the implementer. |
| C3(c) | yes once L4 is fixed | yes (set `reads[SERIAL_NUMBER]` ≠ `DEVICE`) | The policy must re-show `Searching` after a mismatch (the row says so). |
| C3(d) | yes | yes | — |
| C4(a) | yes after the L8 wording | yes (hang + real 50 ms bound; manual clock for the 1 s retry) | The calls are a subsequence, not an exact list (scan stop/start around attempts is the implementer's call). |
| C4(b) | **no** | **no as written** | L5. |
| C4(c) | yes | yes | — |
| C5(a), C5(b) | yes (slice calls from the Retry) | yes | — |
| C5(c) | **no as written** | yes | L6. |
| C5(d) | **no** | yes | L2(b), L4. |
| C6(a) | **no** | yes | L4. |
| C6(b) | yes | yes | — |
| C7(a), C7(b) | yes after the L8 wording | yes | — |
| C7(c) | **no as written** | yes | L8 (rearm route). |
| C7(d) | yes | yes | It passes on `bbd5adc9` too (a regression guard on Health). Acceptable, because the row names D-R5. |
| C8(a), C8(b) | yes | yes | L7: they cannot fail on the phase's change. |

Trace check: every row cites 10I §14/§15, an AT/AW clause, D-R5/D-R6 or MC-MT5/MC-MT13, and each of AT.1–AT.6 and AW
is served by at least one row. Nothing is untraced. AT.5's "an elapsed `disconnect` drops the peer handle" is served
only by C4(b), which is undecidable until L5 is fixed.

## Write perimeter
This handoff file only. No plan, intention, code or tracker edit, and no commit.
