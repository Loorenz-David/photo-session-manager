---
phase: SC1_sets_and_plates
title: Studio sets and plates — the active set, arming Take clean plate from the Mac or the phone, the plate exposure that never becomes a photo, the plate's storage and the current plate per shot
difficulty: high
projection: yes
implementer: default
depends_on: [NE13_native_outputs]
---
# SC1 — Sets and plates (book `10M` MC-SR7; R-N8; `10L` SR3, SR9, MC-SR1; M-SR8)

**Tracker:** NOT_STARTED

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of
`plans/NE13_native_outputs.md` reads APPROVED.)

## Goal
The studio's set-up data and the one new arrival path: an armed exposure becomes a plate (a RAW copy owned by the app)
and never a photo, whatever the order of hook, watcher and scan; with the commands and phone routes that arm it and
read each shot's plate.
**Not here:** registration and the states "camera moved" / "unchecked" (SC2: this phase reports `missing` or
`present`); any clean-up of a photo (SC3–SC6); the screens (SC8–SC10).

## Read first
`docs/process/flow.md` §4, §4A, §6 · `master_plan_native.md` §3 (two words; registries), §4.2–§4.8, §7 · book `10M`
**MC-SR7** · book `10L` SR3, SR9, §Domain model, MC-SR1 · book `05A` MC-1 (canonical paths), MC-2 (arrival, the row
invariant M9), MC-3 (hashing) · book `10E` (the capture ledger) · book `10J` MC-LV3 (current shot) · book `10G` §4, §11
(shot keys) · book `10F` (kinds) · `crates/core/src/services/{arrival.rs, camera_ledger.rs, current_shot.rs
(`bind_exposure`, `bind_arrival`), template_placement.rs}`, `crates/infra/src/sqlite/migrations/006_camera_ledger.sql`
(the CHECK lists of `camera_exposures` and `camera_deliveries`), `crates/integrations/src/phone/{routes.rs, wire.rs,
ws.rs}`, `crates/integrations/src/measuring/` (a feature wired beside the App).

## Files expected to change
`crates/core/src/domain/studio.rs` (new), `crates/core/src/domain/mod.rs`, `crates/core/src/ports/studio.rs` (new:
`StudioStore`), `crates/core/src/ports/mod.rs`, `crates/core/src/services/studio.rs` (new),
`crates/core/src/services/{mod.rs, arrival.rs, camera_ledger.rs, current_shot.rs, sessions.rs}`,
`crates/core/src/events.rs` (append `StudioChanged`), `crates/core/src/error.rs` (append `NoActiveSet`),
`crates/infra/src/sqlite/{ensure.rs (`ensure_studio_tables`), studio.rs (new), mod.rs, store.rs}`,
`crates/infra/src/media_store.rs` (`PlateFiles`), `crates/infra/src/paths.rs`, `crates/integrations/src/studio/mod.rs`
(new), `crates/integrations/src/lib.rs`, `crates/integrations/src/phone/{studio.rs (new), mod.rs, routes.rs, wire.rs}`,
`apps/desktop/src-tauri/src/commands/studio.rs` (new), `apps/desktop/src-tauri/src/{commands/mod.rs, lib.rs}`,
`apps/desktop/src/services/{bindings.ts, studio.ts (new)}`, `apps/desktop/src/lib/query/{keys.ts, reads.ts, bridge.ts,
readGuard.ts}`, `apps/desktop/src/phone/{api.ts, query.ts}`, `crates/testkit/tests/suite/native/{mod.rs, sc1_plates.rs}`,
`docs/guide/02_architecture.md`, `docs/guide/04_change_impact.md`.

## Core mechanisms (the only functions that may have unit tests)
`mechanisms::studio_cleanup::arm_state(arm, now, active_session) -> Armed | Ended(reason)` (MC-SR7 §1) and
`current_plate(plates) -> Option<PlateId>` (§5).

## Tasks (in order)
1. `ensure_studio_tables`: `studio_sets`, `plates`, `plate_sources`, `plate_arms` (master plan §4.4);
   `camera_exposures.kind`; `camera_deliveries.outcome` accepts `plate` (its CHECK list is widened by an idempotent
   table rebuild inside the ensure step: SQLite has no other way; the rebuild keeps every row and index).
2. `StudioService::active_set()` (creates the set "Studio", active, the first time one is needed), set rename and
   activation (one active set).
3. Arming (§1): `plate_arm(session_id, shot_key, kind)` writes one arm and ends the previous one; an arm ends at the
   first of: consumed, 10 minutes, Cancel, the active session changed. `kind = wide` arms the set's wide plate
   (`shot_key` empty).
4. Which exposure (§2): with the direct camera adapter, the first `camera_exposures` row with `exposed_at ≥ armed_at`
   while armed gets `kind = plate` when it is recorded, and the delivery matched to it is the plate's RAW; with the
   Capture One tether, the first RAW passing MC-2's filter whose stability completes after `armed_at`.
5. Not a shot (§3): a plate exposure is skipped by the shot count, `CurrentShots` (`bind_exposure`, `bind_arrival`,
   `advance`), the "Next" outline and `place_arrival`.
6. Arrival (§4): in the transaction that would create the photo row, write `plates` and `plate_sources(canonical path,
   raw_hash, plate_id)` instead; **no `photos` row**, then or at any later hook, watcher event or scan (the arrival
   filter consults `plate_sources` first). Hash (MC-3), copy to `plates/<set_id>/<plate_id>.<ext>` (temp + rename,
   hash checked), leave the RAW where it arrived. The plate stores the camera key and focal length from the engine's
   `raw_info`. The new plate sets `superseded_by` on the one before (§5).
7. Reads and events: `studio_get`, `plates_state(session_id)` (per template shot of the session's item: `missing` or
   `present` with the plate's time, and `armed`); `StudioChanged` after every change.
8. Phone: `POST /plates/arm`, `POST /plates/cancel` through `routes.rs` `action`; the session feed's shots gain
   `plate: {state, taken_at, armed}`; `FEATURES` gains `"plates"` (last); `api.ts` `plateArm`, `plateCancel`
   (`PHONE_CLASSES`: ACTION).
9. Guide: plates; change-impact row "a new arrival path must consult `plate_sources`".

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| SC1·C1(a) | Tauri command `plate_arm` + `plates_state` | Take clean plate on the Front shot of the active session's item | one open arm for (set, Front); the shot's state has `armed = true`; `studio_changed` once | MC-SR7 §1 |
| SC1·C1(b) | same | a second arm on the Side shot | the Front arm is ended; exactly one open arm (Side) | MC-SR7 §1 |
| SC1·C1(c) | `arm_state` (unit) + `plates_state` with a stepped clock | 9 min 59 s after arming; 10 min; Cancel; another session made active | armed; ended `expired`; ended `cancel`; ended `session` | MC-SR7 §1, M-SR8 |
| SC1·C2(a) | `TestApp::with_camera`: an app-initiated exposure after arming, its delivery, `tick` | armed on Front | the exposure row has `kind = plate`; one `plates` row (kind `shot`, shot Front) and one `plate_sources` row; **0 new `photos` rows**; the delivery's outcome is `plate` | MC-SR7 §2, §4, M-SR8 |
| SC1·C2(b) | same, three runs | the RAW announced by (i) the hook first, (ii) the watcher first, (iii) only the startup scan after a kill before any event | in each: exactly one plate, zero `photos` rows; a later scan and a repeated hook add nothing | MC-SR7 §4, M-SR8, 05A MC-2 |
| SC1·C2(c) | `TestApp` (Capture One tether, no ledger) | armed; then two RAWs complete stability, the first of which started before arming and completes after | the first RAW to complete after `armed_at` is the plate; the second is an ordinary photo | MC-SR7 §2 |
| SC1·C3(a) | the session's shot count, `CurrentShots::current`, the "Next" shot, placement | a typed session at shot 2 of 4; an armed plate exposure arrives | shot count, current shot and Next are unchanged; the next ordinary exposure lands on shot 2 | MC-SR7 §3, M-SR8, 10J MC-LV3 |
| SC1·C4(a) | the plate file and the source RAW | a plate arrival | `plates/<set_id>/<plate_id>.<ext>` exists with the RAW's SHA-256; the RAW is still at its arrival path, byte-identical | MC-SR7 §4, H2 |
| SC1·C4(b) | `TestApp::kill_and_restart` between the transaction and the copy | a plate arrival interrupted | after the restart the copy exists once, hash checked; still zero `photos` rows | MC-SR7 §4, H4 |
| SC1·C5(a) | `current_plate` (unit) + `plates_state` | two plates for (set, Front), the second newer; one for Side | Front's current plate is the second; the first has `superseded_by` = the second; Side's is its own | MC-SR7 §5 |
| SC1·C5(b) | `plate_arm` with `kind = wide`, an exposure | — | one `plates` row of kind `wide`; `studio_get` names it as the set's wide plate; no shot's state changes | MC-SR7 §5 |
| SC1·C6(a) | arm, let it expire (clock + 10 min), then an exposure | — | an ordinary photo; no plate | MC-SR7 invariant, M-SR8 |
| SC1·C6(b) | arm, Cancel, then an exposure | — | an ordinary photo; no plate | M-SR8 |
| SC1·C7(a) | phone `POST /api/phone/v1/plates/arm` with a paired token; without one | `{session_id, shot_key}` | 200 and the same arm as the Mac command; 401 without a token; the feed's shot shows `plate.armed = true`; `hello.features` ends with `"plates"` | MC-SR7 §1, 10L §Design |
| SC1·C8(a) | `cr30_read_guard.test.ts` and the phone guard (unchanged) | the new exports | pass: `studioGet`, `platesState` READ; the rest ACTION | E14 rule 7 |

## Delegated choices (decide the smallest option; record under Assumptions)
- How an arm is matched to an exposure when both are recorded in the same millisecond (`≥` as the contract says).
- Whether the expiry is checked lazily on read or by the app's tick (C1(c) must hold either way).
- `shot_key`'s stored form (`c:<container id>` / `a:<added-shot id>`).

## Manual try-out (owner; about 2 minutes; the buttons come with SC9 and SC10)
1. `cargo test -p psm-testkit --test suite -- native::sc1_plates::` — every line ends `ok`.

## Guide files
`docs/guide/02_architecture.md` (new section "Studio clean-up": sets, plates, arming),
`docs/guide/04_change_impact.md` (rows: "a new arrival path", "a new place that counts shots").

## Notes
- Projection: MC-SR7 §4 amends 05A MC-2 and M9 — every path that creates a photo row from a RAW on disk
  (hook, watcher, scan, import, bring back, quick pictures) against "consults `plate_sources`"; the CHECK-list rebuild
  against the existing ledger tests.
- Plates are never cleared by the storage budget in this phase; SC6 adds the rule for superseded, unreferenced ones.

## Review log
