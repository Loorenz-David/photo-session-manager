---
phase: SC1_sets_and_plates
title: Studio sets and the wide plate — the active set, arming Retake wide plate from the Mac or the phone, the plate exposure that never becomes a photo, the plate's storage and the set's current wide plate (amended N14)
difficulty: high
projection: yes
implementer: default
depends_on: [NE13_native_outputs]
---
# SC1 — Sets and plates (book `10M` MC-SR7; R-N8; `10L` SR17, MC-SR1; M-SR8; amended N14)

**Tracker:** NOT_STARTED

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of
`plans/NE13_native_outputs.md` reads APPROVED.)

## Goal
The studio's set-up data and the one new arrival path: an armed exposure becomes a plate (a RAW copy owned by the app)
and never a photo, whatever the order of hook, watcher and scan; with the commands and phone routes that arm it and
read the set's wide plate.
**Amended by N14 (owner, 2026-12-20; 10L SR17, R53):** the only plate the first build takes is the set's **wide plate**,
armed by Retake wide plate (a session's three-dot menu, Settings › Studio set). No plate per shot: `plates.kind = shot`
is reserved and never written; there is no shot key on an arm.
**Not here:** registration (SC2); any clean-up of a photo (SC3–SC6); the screens (SC8–SC10).

## Read first
`docs/process/flow.md` §4, §4A, §6 · `master_plan_native.md` §3 (two words; registries), §4.2–§4.8, §7 · book `10M`
**MC-SR7** · book `10L` SR17, §Domain model, MC-SR1 · book `05A` MC-1 (canonical paths), MC-2 (arrival, the row
invariant M9), MC-3 (hashing) · book `10E` (the capture ledger) · book `10J` MC-LV3 (current shot) · book `10G` §4 · book
`10F` (kinds) · `crates/core/src/services/{arrival.rs, camera_ledger.rs, current_shot.rs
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
`current_plate(plates) -> Option<PlateId>` (§5: the set's current wide plate).

## Tasks (in order)
1. `ensure_studio_tables`: `studio_sets`, `plates`, `plate_sources`, `plate_arms` (master plan §4.4);
   `camera_exposures.kind`; `camera_deliveries.outcome` accepts `plate` (its CHECK list is widened by an idempotent
   table rebuild inside the ensure step: SQLite has no other way; the rebuild keeps every row and index).
2. `StudioService::active_set()` (creates the set "Studio", active, the first time one is needed), set rename and
   activation (one active set).
3. Arming (§1, N14): `plate_arm(session_id)` writes one arm for the active set's wide plate and ends the previous one;
   an arm ends at the first of: consumed, 10 minutes, Cancel, the active session changed. There is no shot key (arming
   per shot is anticipated with per-shot plates, not built).
4. Which exposure (§2): with the direct camera adapter, the first `camera_exposures` row with `exposed_at ≥ armed_at`
   while armed gets `kind = plate` when it is recorded, and the delivery matched to it is the plate's RAW; with the
   Capture One tether, the first RAW passing MC-2's filter whose stability completes after `armed_at`.
5. Not a shot (§3): a plate exposure is skipped by the shot count, `CurrentShots` (`bind_exposure`, `bind_arrival`,
   `advance`), the "Next" outline and `place_arrival`.
6. Arrival (§4): in the transaction that would create the photo row, write `plates` and `plate_sources(canonical path,
   raw_hash, plate_id)` instead; **no `photos` row**, then or at any later hook, watcher event or scan (the arrival
   filter consults `plate_sources` first). Hash (MC-3), copy to `plates/<set_id>/<plate_id>.<ext>` (temp + rename,
   hash checked), leave the RAW where it arrived. The plate stores the camera key and focal length from the engine's
   `raw_info`. The plate is written with `kind = wide` and `shot_key` NULL (`shot` is reserved, 10L SR17). It sets
   `superseded_by` on the set's previous wide plate (§5).
7. Reads and events: `studio_get` carries the set's wide plate (`missing`, or `present` with its capture time) and the
   open arm (`armed`, with its session); `StudioChanged` after every change. No per-shot read (N14: no plate state per
   shot).
8. Phone: `POST /plates/arm {session_id}`, `POST /plates/cancel` through `routes.rs` `action`; the session feed gains
   `wide_plate: {state, taken_at, armed}`; `FEATURES` gains `"plates"` (last); `api.ts` `plateArm`, `plateCancel`
   (`PHONE_CLASSES`: ACTION).
9. Guide: plates; change-impact row "a new arrival path must consult `plate_sources`".

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| SC1·C1(a) | Tauri command `plate_arm` + `studio_get` | `plate_arm(active session)` (Retake wide plate) | one open arm for the active set; `studio_get` shows `armed = true` with that session; `studio_changed` once | MC-SR7 §1, 10L SR17 |
| SC1·C1(b) | same | a second `plate_arm` while the first is open | the first arm is ended; exactly one open arm | MC-SR7 §1 |
| SC1·C1(c) | `arm_state` (unit) + `studio_get` with a stepped clock | 9 min 59 s after arming; 10 min; Cancel; another session made active | armed; ended `expired`; ended `cancel`; ended `session` | MC-SR7 §1, M-SR8 |
| SC1·C2(a) | `TestApp::with_camera`: an app-initiated exposure after arming, its delivery, `tick` | armed | the exposure row has `kind = plate`; one `plates` row (kind `wide`, `shot_key` NULL) and one `plate_sources` row; **0 new `photos` rows**; the delivery's outcome is `plate` | MC-SR7 §2, §4, M-SR8 |
| SC1·C2(b) | same, three runs | the RAW announced by (i) the hook first, (ii) the watcher first, (iii) only the startup scan after a kill before any event | in each: exactly one plate, zero `photos` rows; a later scan and a repeated hook add nothing | MC-SR7 §4, M-SR8, 05A MC-2 |
| SC1·C2(c) | `TestApp` (Capture One tether, no ledger) | armed; then two RAWs complete stability, the first of which started before arming and completes after | the first RAW to complete after `armed_at` is the plate; the second is an ordinary photo | MC-SR7 §2 |
| SC1·C3(a) | the session's shot count, `CurrentShots::current`, the "Next" shot, placement | a typed session at shot 2 of 4; an armed plate exposure arrives | shot count, current shot and Next are unchanged; the next ordinary exposure lands on shot 2 | MC-SR7 §3, M-SR8, 10J MC-LV3 |
| SC1·C4(a) | the plate file and the source RAW | a plate arrival | `plates/<set_id>/<plate_id>.<ext>` exists with the RAW's SHA-256; the RAW is still at its arrival path, byte-identical | MC-SR7 §4, H2 |
| SC1·C4(b) | `TestApp::kill_and_restart` between the transaction and the copy | a plate arrival interrupted | after the restart the copy exists once, hash checked; still zero `photos` rows | MC-SR7 §4, H4 |
| SC1·C5(a) | `current_plate` (unit) + `studio_get` | two wide plates for set 1, the second newer; one for set 2 | set 1's current wide plate is the second (`studio_get` names it, with its capture time); the first has `superseded_by` = the second; set 2's is its own | MC-SR7 §5 |
| SC1·C5(b) | the `plates` table after C2 and C5(a); a row inserted by the test with `kind = 'shot'` | — | every row the app wrote has `kind = wide`; the test's `shot` row is accepted by the schema (the value is reserved, never written by the app) | MC-SR7 §5, 10L SR17 |
| SC1·C6(a) | arm, let it expire (clock + 10 min), then an exposure | — | an ordinary photo; no plate | MC-SR7 invariant, M-SR8 |
| SC1·C6(b) | arm, Cancel, then an exposure | — | an ordinary photo; no plate | M-SR8 |
| SC1·C7(a) | phone `POST /api/phone/v1/plates/arm` with a paired token; without one | `{session_id}` | 200 and the same arm as the Mac command; 401 without a token; the feed shows `wide_plate.armed = true`; `hello.features` ends with `"plates"` | MC-SR7 §1, 10L SR17 |
| SC1·C8(a) | `cr30_read_guard.test.ts` and the phone guard (unchanged) | the new exports | pass: `studioGet` READ; the rest ACTION | E14 rule 7 |

## Delegated choices (decide the smallest option; record under Assumptions)
- How an arm is matched to an exposure when both are recorded in the same millisecond (`≥` as the contract says).
- Whether the expiry is checked lazily on read or by the app's tick (C1(c) must hold either way).

## Manual try-out (owner; about 2 minutes; the entries come with SC8, SC9 and SC10)
1. `cargo test -p psm-testkit --test suite -- native::sc1_plates::` — every line ends `ok`.

## Guide files
`docs/guide/02_architecture.md` (new section "Studio clean-up": sets, plates, arming),
`docs/guide/04_change_impact.md` (rows: "a new arrival path", "a new place that counts shots").

## Notes
- Projection: MC-SR7 §4 amends 05A MC-2 and M9 — every path that creates a photo row from a RAW on disk
  (hook, watcher, scan, import, bring back, quick pictures) against "consults `plate_sources`"; the CHECK-list rebuild
  against the existing ledger tests.
- Plates are never cleared by the storage budget in this phase; SC6 adds the rule for superseded, unreferenced ones.
- N14 (2026-12-20): C1, C2(a), C5 and C7 were re-scoped from per-shot plates to the set's wide plate; the criteria count
  is unchanged. Per-shot plates are anticipated (10L SR17): `plates.kind = shot` and `plates.shot_key` stay in the
  schema, unused.

## Review log
