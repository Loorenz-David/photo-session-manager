---
plan: CR12_fewer_trips_and_fixes
role: implement
round: 1
state: DONE
date: 2026-12-01
actor: codex (implementer Claude Opus 5.5, PSM_IMPLEMENTER=claude)
---
# CR12 — Fewer trips and the day's fixes: implement r1

U1–U4 were built and checkpointed on 2026-11-30. The run then stopped at the usage limit during U5. A second session
(this one) finished U5 from the changes left in the working tree, ran the closing gate and wrote this handoff. The first
session left no notes, so the assumptions for U1–U4 below were rebuilt by reading their commits.

## What was built
- **The phone keeps up without re-reading (U1 + U2).**
  - Every session the Mac sends carries its revision (`rev`): `GET /session`, every action answer, every `session`
    message and the `capture` message.
  - Each action answer also carries the new session.
  - The phone shows a view only if it is not older than the one on screen.
  - A `session` message the phone already has starts nothing.
  - Several messages that arrive during one read cost one more read.
  - The phone's own taps, drags and swipes are answered with the new session and need no read.
  - The revision starts at the Mac's clock × 1000, so a relaunched Mac always counts higher.
- **Pictures and the app are kept on the phone (U1).**
  - The hashed app files are `immutable`.
  - The page is asked again with an `ETag` (the Mac answers `304` if it is unchanged).
  - A picture asked for under its current version (`v`) is kept for a year. Without its current version it is
    `no-store`.
  - The example picture's URL now carries its version.
  - A picture request no longer writes the database: `last_seen_at` is written at most once a minute.
  - A session read checks each picture file once (one `metadata`).
  - Every `phone.request` log line ends with its time in milliseconds (`ms=`).
- **A camera that was switched off comes back in seconds (U3, DF1).**
  - Before the helper reconnects to a cached Wi-Fi address, it first checks that the camera answers at all (3 s at
    most). It checks port 22 when SSH is used, else 15740.
  - If nothing answers, the connect fails at once with "camera not reachable" and the log line `connect.unreachable`.
    Before, it hung for macOS's 75 s.
- **Opening a session is immediate (U3, DF2).**
  - With the direct camera, opening or leaving a session returns as soon as the filing target is stored. Capture One
    follows on its own thread, in request order (A10 unchanged).
  - A photo taken right away lands in the new session.
  - With a camera tethered through Capture One, the command still waits, as before.
- **A storage warning that cannot change is told once (U3, DF3).**
  - "Product gone" says: "Not cleared: SKU — the product is no longer on Shopify; its files are kept".
  - "Images missing" says: "Not cleared: SKU — Shopify is missing n image(s); publish it again to replace them". Its log
    line names why: `missing=… not_uploaded=… no_media_id=… not_on_shop=…`.
  - Either one blocks the item. The shop is not read for it again, even after a relaunch, until the item is published
    again.
- **A file the camera ledger filed becomes a photo at once (U3, DF5).** The 1 s stability look stays only for files
  written by other means.
- **The freeze measurement (U4, DF4).** Every hop of the live picture now reports, per 10 s window, its longest gap
  between frames and how many gaps were ≥ 400 ms:
  - `liveview.stats new_gap_ms_max`, `new_gaps_400`;
  - `live.source gap_ms_max`, `gaps_400`;
  - `live.viewer gap_ms_max`, `gaps_400`;
  - the phone's `client_stats`: `rx_gap_ms_max`, `rx_gaps_400`, `gaps_400`.

  `05_working.md` has "How to read a freeze".
- **Compare: the crop previews together (U5, CP5a).**
  - With a comparison, the two shots' results sit in one row under the two pictures, side by side, touching and the
    same height (76 px).
  - The compared column has no padding or border any more, so both columns are the same width (the 12 px note from
    CR11).
  - Without a comparison, the card is unchanged.

## Tests → criterion rows
| Rows | Test |
|---|---|
| C1(a)–(c), C2(a)–(e), C3(a)–(d), C4(a)–(e), C5(a)–(b), C6(a) | `crates/testkit/tests/suite/cr12_sync.rs` `cr12_c1a…`–`cr12_c6a…` (one test per row) |
| C7(a)–(c), C8(a)–(e), C9(a), C10(a) | `apps/desktop/src/phone/__tests__/cr12_sync.test.tsx` |
| C11(a)–(c) | `native/camera-sidecar/tests/test_reach.cpp` `cr12_c11a…`, `cr12_c11b…`, `cr12_c11c…` |
| C12(a)–(d), C13(a)–(d), C14(a)–(b) | `crates/testkit/tests/suite/cr12_fixes.rs` |
| C15(a) | `native/camera-sidecar/tests/test_liveview.cpp` `cr12_c15a_new_frame_gaps_per_window` |
| C16(a)–(b) | `crates/testkit/tests/suite/cr12_freezes.rs` |
| C17(a) | `apps/desktop/src/phone/__tests__/cr12_freezes.test.tsx` |
| C17(b) | inline `crates/integrations/src/phone/client_stats.rs` `cr12_c17b_the_freeze_keys_are_optional_and_ranged` |
| C18(a)–(c) | `apps/desktop/src/features/settings/__tests__/cr12_compare_results.test.tsx` |

All 18 criteria and 51 rows have a boundary test. Earlier tests changed as the plan lists them:
- `lv2_phone_http.rs` and `lv3_server_carry.rs`: `["session"]` is null.
- `lv8_phone_sort.rs`: `["ok"] == true`, 3×.
- `lv10_phone_composition.rs`: `["revision"] == n`, 3×.
- `p62_retention_after_publish.rs` `c2a`: the new text.
- `p01_storage_identity.rs`: the `item_retention` columns (construction-only).

Other changed tests are under Deviations.

## Assumptions
1. **SY1 seed.** `PhoneServer::start` reads `AppHandles.clock` (the App's clock, as C1(b) needs). If the handles cannot be
   resolved yet, it falls back to `SystemClock`. The seed is `max(1, now_ms) × 1000`.
2. **SY2 helper.** One function (`routes.rs` `with_session`) builds every action answer. It reads `rev` first, then
   builds the view. If the view build fails after a committed action, the answer has no `session`. Refusals keep the
   exact `{error}` body.
3. **SY4.**
   - `wire::CacheRule` has five rules: `Immutable`, `Versioned`, `Revalidate`, `Day`, `NoStore`. The plan's table has a
     fifth string, `private, max-age=31536000, immutable`; that is the `Versioned` rule.
   - The page's `ETag` is `"<len>-<modified ms>"`.
   - `example_version` is the example file's token.
4. **SY5.** The once-a-minute rule lives in the store's `UPDATE … WHERE last_seen_at IS NULL OR last_seen_at < at −
   60000`, with `wire::SEEN_WRITE_MS` documenting it.
5. **SY3.** `SessionSync` is a class in `phone/sync.ts`.
   - It holds `shown`, `wanted`, `reading` and `acting`.
   - A socket open resets `shown`.
   - A view without `rev` is applied and leaves `shown` unchanged.
   - PH9.5a's end (a) is now on revisions.
   - Every `exampleUrl` caller passes the version: `TemplateLayer.tsx`, `Dock.tsx` (2×) and `Preview.tsx`.
6. **DF1.**
   - The probe is a non-blocking TCP connect with a 3 s limit (`kReachTimeoutMs`).
   - These errors mean the camera did not answer: `ETIMEDOUT`, `EHOSTUNREACH`, `ENETUNREACH`, `EHOSTDOWN`. Any other
     outcome, `ECONNREFUSED` and `EACCES` included, counts as an answer and the connect goes on as today.
   - Only cached `direct-ip:` endpoints are probed.
7. **DF2.**
   - `session_switch::switch` takes the A10 ticket, then claims the target in order.
   - With a claimed (direct) target it spawns the thread `capture-one-switch` for `CAPTURE_TARGET_ORDER.run`. A failure
     there is logged as `capture_one.switch_failed` and reaches the person through `editor_not_following` as before.
   - Without a claimed target, the command runs it inline.
8. **DF3.**
   - The block is stored in `item_retention`: `blocked_reason`, `blocked_seq` and also `blocked_missing` (the image
     count, so the health text reads the same after a relaunch, C13(b)).
   - `Error::NotFound` from the shop's read means `ProductGone`. Any other error is still "could not be read" and is
     retried as before.
9. **DF5.** `observe` asks the store for a `done` delivery whose final path is this file (`filed_delivery_size`). If the
   size matches, the file is accepted at once. Otherwise it gets the usual look.
10. **DF4.** The hub measures its publish gap between consecutive forwarded publishes (`take_publish_gaps`, read and
    reset at each `live.source` line). The viewer's gap is measured between completed binary writes. A window with fewer
    than two frames shows `-` for the max and 0 for the count.
11. **CP5a.**
    - `PresetPreview` takes `result` (default true) and `onShown`.
    - `TemplateCardBody` keeps each preview's `PresetShown` (frame and crop position, a drag's draft included) in state,
      so the result row follows a drag live.
    - Both results are 76 px high. The own result is pushed right and the compared one left, so they touch in the
      middle.

## Deviations
Each item is a file outside a unit's list, or a changed earlier test the plan does not list (master plan corrections
§3).
- `crates/integrations/src/camera/direct/adapter.rs` (U1).
  - What changed: a `CaptureExposed` event is applied to the live hub only after the ledger has recorded the exposure.
  - Why: the binding's `SessionChanged` then comes first, so the `capture` message's `rev` counts it (C3(c)).
  - Also edited in U4: the `live.source` line.
- `crates/testkit/tests/suite/lv2_phone_ws.rs` (U1).
  - What changed: `lv2_c27…` removes `rev` before comparing the `capture` message.
  - Why: the message gains a field. What the test asserts is unchanged.
- `crates/core/src/domain/storage.rs` (U3).
  - What changed: it holds the `RetentionBlock` type and the `ItemRetention.blocked` field.
  - Why: this is where the type lives.
- `blocked_missing` (U3): a third retention column beyond §4.13's two (see Assumption 8).
- `native/camera-sidecar/tests/test_transport_manager.cpp` (U3).
  - What changed: P57's cached-endpoint case injects a probe that answers `Reachable`.
  - Why: without it the test would send a packet to 192.0.2.5. What it asserts is unchanged.
- `crates/testkit/tests/suite/cr5_live_measurements.rs` (U4).
  - What changed: `cr5_c6a`'s expected `client_stats` line gains `rx_gap_ms_max=- rx_gaps_400=- gaps_400=-`.
  - Why: an older report without the optional keys (LM6a).
- `apps/desktop/src-tauri/src/lib.rs` `h4_c2c_session_activate_of_an_archived_item_keeps_the_filing_target` (close).
  - Why: with the direct camera, DF2 makes `session_activate(B)` return before Capture One follows. B's Capture One
    steps then landed after the test's "before" count.
  - What changed: the test now waits (≤ 10 s) for Capture One's `set_current_collection:…/B-CAM` before counting.
  - What the test asserts is unchanged: activating the archived item adds no Capture One step and keeps B active.
  - Found by the closing gate.
- `crates/testkit/tests/suite/p49_capture_one_alongside.rs` `c3c_late_variant_recovers_with_backoff_and_no_failure`
  (close).
  - Why: with DF5, the ledger-filed photo is taken at the watcher event, one second before `clear`. The testkit's
    `take_in_photo` sends the event and then ticks 1 s.
  - What changed: the expected poll times are the old list counted from the photo, shifted by that second (the poll at
    1 s falls before `clear`).
  - The backoff schedule itself (1…15 s, then 15, 16, 18, 22, 30, 46 s after the photo) is unchanged.
  - Found by the closing gate.
- `crates/testkit/tests/suite/p65_capture_sync_waiting_jobs_and_inventory.rs` `c1a_filed_photo_is_synced_and_styled_within_the_sync_delay`
  (close).
  - What changed: "filed" is stamped before `arrival_photo`. With DF5 that is the moment the photo is filed, and not
    1 s later.
  - Why: the asserted window (the preview 3–4 s after filing) is unchanged. Before DF5, the new stamp would have read
    4 000 ms, still inside it.
  - Found by the closing gate.
- `apps/desktop/src/services/bindings.ts` (close).
  - What changed: running the desktop tests regenerated it with U3's doc comments on `session_activate` and
    `session_deactivate`.
  - Why: it is a generated file, with no type change.

## Files changed
- **U1 (`698d96df`):**
  - `crates/core/src/services/phone_view.rs`
  - `crates/infra/src/sqlite/store.rs`
  - `crates/integrations/src/camera/direct/adapter.rs`
  - `crates/integrations/src/phone/{routes.rs, server.rs, wire.rs, ws.rs}`
  - `crates/testkit/tests/suite/cr12_sync.rs` (new)
  - `crates/testkit/tests/suite/{lv10_phone_composition.rs, lv2_phone_http.rs, lv2_phone_ws.rs, lv3_server_carry.rs, lv8_phone_sort.rs, main.rs}`
  - `docs/guide/{02_architecture.md, 04_change_impact.md, 05_working.md}`
- **U2 (`3f641853`):**
  - `apps/desktop/src/phone/{PhoneApp.tsx, api.ts, socket.ts}`
  - `apps/desktop/src/phone/sync.ts` (new)
  - `apps/desktop/src/phone/components/{Dock.tsx, Preview.tsx, TemplateLayer.tsx}`
  - `apps/desktop/src/phone/__tests__/cr12_sync.test.tsx` (new)
  - `docs/guide/{02_architecture.md, 04_change_impact.md}`
- **U3 (`01c6ee90`):**
  - `apps/desktop/src-tauri/src/commands/sessions.rs`
  - `crates/core/src/domain/storage.rs`
  - `crates/core/src/ports/store.rs`
  - `crates/core/src/services/{arrival.rs, retention.rs, storage.rs}`
  - `crates/infra/src/sqlite/{ensure.rs, store.rs}`
  - `crates/integrations/src/lib.rs`
  - `crates/integrations/src/session_switch.rs` (new)
  - `crates/testkit/tests/suite/cr12_fixes.rs` (new)
  - `crates/testkit/tests/suite/{main.rs, p01_storage_identity.rs, p62_retention_after_publish.rs}`
  - `docs/guide/{02_architecture.md, 04_change_impact.md, 05_working.md}`
  - `native/camera-sidecar/{CMakeLists.txt, include/crlab/camera.hpp, src/sdk_adapter.cpp, tests/test_transport_manager.cpp}`
  - `native/camera-sidecar/{include/crlab/reach.hpp, src/reach.cpp, tests/test_reach.cpp}` (new)
- **U4 (`7d9763c0`):**
  - `apps/desktop/src/phone/{socket.ts, stats.ts}`
  - `apps/desktop/src/phone/__tests__/cr12_freezes.test.tsx` (new)
  - `crates/core/src/services/live_view.rs`
  - `crates/integrations/src/camera/direct/adapter.rs`
  - `crates/integrations/src/phone/{client_stats.rs, ws.rs}`
  - `crates/testkit/tests/suite/cr12_freezes.rs` (new)
  - `crates/testkit/tests/suite/{cr5_live_measurements.rs, main.rs}`
  - `docs/guide/{04_change_impact.md, 05_working.md}`
  - `native/camera-sidecar/{include/crlab/liveview.hpp, src/live_runner.cpp, tests/test_liveview.cpp}`
- **U5 (`c999d6e6`):**
  - `apps/desktop/src/features/settings/{PresetPreview.tsx, TemplatesSection.tsx}`
  - `apps/desktop/src/features/settings/__tests__/cr12_compare_results.test.tsx` (new)
  - `apps/desktop/src/styles/globals.css`
  - `docs/guide/{01_product.md, 02_architecture.md}`
- **Close:**
  - `apps/desktop/src-tauri/src/lib.rs` (`h4_c2c`)
  - `crates/testkit/tests/suite/{p49_capture_one_alongside.rs, p65_capture_sync_waiting_jobs_and_inventory.rs}`
  - `apps/desktop/src/services/bindings.ts` (regenerated)
  - `docs/implementation/plans/CR12_fewer_trips_and_fixes.md` (the Tracker line and the Review log)
  - this handoff

Write perimeter: the files above only. No archgraph deltas. There are no mutation-probe files (flow.md: no mutation
regime). Not written:
- the narrative (written after review, as for CR11);
- the backlog file (the plan reserves it for reviewer notes);
- `STATUS_corrections.md` (the orchestrator's).

## Checkpoint SHA
- U1 `698d96df`
- U2 `3f641853`
- U3 `01c6ee90`
- U4 `7d9763c0`
- U5 `c999d6e6`
- close: the `CHECKPOINT (not approved): CR12 implement r1 close` commit that contains this file.

## Stamp
| Command | Result |
|---|---|
| U5 unit: `npx vitest run src/features/settings/__tests__/cr12_compare_results.test.tsx` | 3 passed |
| U5 unit: `npx vitest run src/features/settings` | 36 files / 206 passed |
| U5 unit: `npm run typecheck` | clean |
| U1–U4 unit commands | the first session ran them before each checkpoint, but their output was lost with that session; the closing gate below covers every unit |
| Gate 1: `cd apps/desktop && npm run build` | built |
| Gate 2: `cargo test --workspace` | see the four runs below; final state all green |
| ↳ run 1 | `psm-desktop` lib 132/133: `h4_c2c` failed (DF2) |
| ↳ after the fix: `cargo test -p psm-desktop --lib` | 133 passed |
| ↳ runs 2 and 3 | stopped by the background time limit while the Mac slept (no failures shown; `psm-research --test engine` alone then passed 379/379 in 86 s) |
| ↳ run 4 (with `caffeinate -dims`) | every crate before the suite green; suite 1823 passed, 2 failed (`p49 c3c`, `p65 c1a`; DF5); 3081 passed in all |
| ↳ after the fix: `cargo test -p psm-testkit --test suite -- p49_capture_one_alongside:: p65_capture_sync_waiting_jobs_and_inventory::` | 29 passed |
| ↳ `cargo test --workspace --doc` (the targets after the suite) | 1 passed |
| Gate 3: `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| Gate 4: `cargo fmt --all -- --check` | clean (after `rustfmt` of the `h4_c2c` edit) |
| Gate 5: `tools/sidecar/build.sh --stub --test` | 2/2 ctest (34 cases each), 0 failed |
| Gate 6: `cd apps/desktop && npm run typecheck` | clean |
| Gate 7: `npm test` | 199 files / 1447 passed |

There were no failures from before CR12. All three failures were earlier tests that timed what DF2 and DF5 changed (see
Deviations).

## Manual try-out
The orchestrator builds the app from this branch with the camera helper built `--sdk`. Use a real session, wireless.
1. **Fewer trips.** On the phone, tap empty shots, press Next, drag and swipe.
   - A change of shot shows as soon as the Mac answers, with no second step.
   - The day's log shows about one `GET /session` per change made on the Mac, not 3–5.
   - Each `phone.request` line now ends with `ms=`.
2. **Pictures kept.** Close and reopen the phone app. The app and the pictures already seen come back without loading
   again.
3. **Camera off and on.** Switch the camera off for a minute, then on.
   - It is back within a few seconds.
   - While it was off, the log shows `connect.unreachable transport=wifi port=22 duration_ms=…` lines.
4. **Open a session.** Open another session.
   - The Mac shows it at once, and Capture One follows a moment later.
   - Shoot right away: the photo lands in the new session.
5. **Storage.**
   - The warning about the five items shows once and says why for each: "product is no longer on Shopify" or "missing n
     image(s)".
   - The log no longer repeats it every 15 minutes, also after a relaunch.
   - Publishing such an item again makes it eligible again.
6. **Compare.** Settings → Shooting templates. A card with a comparison shows the two crop previews side by side,
   touching, under the two pictures. Both columns are the same width.
7. **Freezes.** When the live picture freezes, note the clock time and bring back that day's log:
   `~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log`. "How to read a freeze" is in
   `05_working.md`.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
