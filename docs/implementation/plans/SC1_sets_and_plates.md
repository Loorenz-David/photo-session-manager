---
phase: SC1_sets_and_plates
title: Studio sets and the wide plate — the active set, arming Retake wide plate from the Mac or the phone, the plate exposure that never becomes a photo, the plate's storage and the set's current wide plate (amended N14)
difficulty: high
projection: done (r0 2026-12-21 AMENDMENTS_REQUIRED; card 1 settled from M-SR8 by the orchestrator, owner may override; L1–L19 folded in Amendments v2; no new round)
implementer: default
depends_on: [NE13_native_outputs]
---
# SC1 — Sets and plates (book `10M` MC-SR7; R-N8; `10L` SR17, MC-SR1; M-SR8; amended N14)

**Tracker:** IMPLEMENTED (2026-12-21, codex slot — ran on Claude Opus 5.5, sets + Retake wide plate arm + plate arrival with no photo + plate copy job + studio commands/phone routes; C1–C8 green)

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

## Amendments v2 (projection r0, 2026-12-21; orchestrator; these win over the text above where they differ)
Source: `handoffs/reviewer/handoff_SC1_sets_and_plates_projection_r0.md` (L1–L19, owner card 1). Every proposed routing
is accepted unless stated otherwise; the binding wording:

- **L1 / card 1 (settled from the ratified invariant; the owner may override).** MC-SR7 §2 is silent on the order of the
  file and the camera's exposure report, but the ratified invariant M-SR8 binds: "an armed exposure yields **exactly
  one plate and zero `photos` rows**". Branch B (the file becomes a photo when it arrives before its report) breaks it,
  so the plan takes branch A: with the direct adapter, while armed, a delivery with `completed_at ≥ armed_at` that the
  FIFO rule matches to no earlier exposure is the plate (outcome `plate`, the arm consumed); the exposure that later
  late-matches it (LR1, `LATE_REPORT_MS`) takes `kind = plate` and is excluded as §3 says. New row **SC1·C2(b)(iv)**: the
  plate's delivery completes before its exposure report (report 12 s later) → exactly one plate, zero `photos` rows, the
  exposure's `kind = plate`, `next_shot` unchanged. A clarifying line for MC-SR7 §2 is queued for the owner's next
  ratification (backlog).
- **L2.** `hold_times` (and with it `TemplateView.incoming`, slot owners and the phone's `incoming` / `incoming_quick`)
  excludes `kind = plate` exposures; no quick picture is kept for a plate exposure. C3(a) adds: `TemplateView.incoming`
  and `PhoneSession.incoming` do not contain the plate exposure, also for an untemplated session.
- **L3.** The session end is written eagerly: `plate_arms.ended_by = 'session'` inside the store's
  `set_active_session_id` when the id differs from the open arm's session (covers both callers). `arm_state` keeps the
  lazy check as a second guard. C1(c) adds "A → B → A, then an exposure → an ordinary photo". "Lazy or tick" stays
  delegated for expiry only.
- **L4.** The plate transaction inserts a durable `jobs` row (kind `plate_copy`, target `plate_id`); the App's job
  runner in `integrations/studio/mod.rs` runs it with `PlateFiles` (temp + rename, hash checked; skip when the file
  exists with the hash). C4(b): a plate arrival by hook (accepted without a tick), `kill_and_restart`, `tick` → one copy,
  hash equal, 0 `photos`.
- **L5.** The `plate_sources` lookup, the open arm and its consumption (`ended_by = 'exposure'`), and the insert of
  `plates` / `plate_sources` **or** the `photos` row all happen in the one arrival transaction (`arrival_insert` or a
  sibling store method on the same connection).
- **L6.** In `accept`, a path with a `camera_deliveries` row is a plate iff that delivery's outcome is `plate`
  (`delivery_for_path` returns the outcome). The "first RAW after `armed_at`" rule applies only to paths with no
  delivery row.
- **L7.** `Plate` files like `Photo` (the session's target folder, left where it arrived); on a name collision it keeps
  `Plate` with `__dupN`. Same bytes → `Duplicate` as today (not a plate; the arm stays open).
- **L8.** The plate is created regardless of the engine. `camera_key` / `focal_mm` are filled best effort in the L4 job;
  on failure they stay NULL with a log line. C2/C4 fixtures need no engine.
- **L9.** Arm, cancel, session end and plate arrival also emit `SessionChanged { session_id: active }`. `wide_plate`
  lives on `PhoneSession` (`core/src/services/phone_view.rs`). C7(a)'s fixture reads `/session` once before arming.
- **L10.** Files adds: `crates/core/src/mechanisms/studio_cleanup.rs` (new), `crates/core/src/mechanisms/mod.rs`,
  `crates/core/src/domain/camera.rs`, `crates/core/src/ports/store.rs`, `crates/core/src/services/phone_view.rs`,
  `crates/integrations/src/camera/runtime.rs`, `apps/desktop/src-tauri/src/ne_tests.rs`,
  `crates/testkit/tests/suite/p01_storage_identity.rs`, `crates/infra/src/ftp/session.rs`; the test run adds
  `p01_storage_identity::` and `cr32_query_plans::` (a new table must be classified).
- **L11.** New row **SC1·C5(c)**: boundary `SqliteStore` open over a file built with the 006 shape holding
  `camera_deliveries` rows of each outcome; outcome every row equal field by field, the six indexes
  (`camera_deliveries_file_key`, `_final_path`, `_written_path`, `_exposure`, `_session`, `_state_completed`) present, an
  insert with `outcome = 'plate'` accepted, a second open leaves `sqlite_master.sql` unchanged. Trace MC-SR7 §2, H4.
  How idempotence is detected is delegated.
- **L12.** C3(a)'s "shot count" is replaced by: `session_view_with_current(…).next_shot` unchanged,
  `CurrentShots::current` unchanged, `TemplateView.incoming` and `PhoneSession.incoming` without the plate,
  `TemplateView.photos.len()` unchanged.
- **L13.** C1(c) per case: `arm_state` returns the exact `Ended(reason)`; `studio_get` shows `armed = false`;
  `plate_arms.ended_by` is asserted for `cancel`, `session` and `exposure`, and for `expired` only if the tick was chosen.
- **L14.** `plate_arm(session_id)` requires `session_id` = the active session, else `InvalidValue`; Settings passes the
  active session and refuses with none. C1 adds that case.
- **L15.** C5(a)'s second set is inserted directly into `studio_sets` by the test and activated with
  `studio_set_active`; both plates of set 1 come through arrivals.
- **L16.** C1 adds a sub-row: the rename persists; activating set 2 leaves exactly one active set. `Error::NoActiveSet`
  is not added in SC1 (nothing can raise it).
- **L17.** C2(c)'s fixture: RAW 1 is seen before arming and becomes stable on an earlier tick than RAW 2.
- **L18 (delegated with these proposals).** (a) "while armed" is judged at `exposed_at`; (b) `<ext>` lower-cased;
  (c) `plates.captured_at` = MC-2 rule 0 (exposure time, else completion, else mtime); (d) hashed before the
  transaction, so `plate_sources.raw_hash` is never NULL (the direct adapter reuses the delivery's `sha256`); (e) how the
  ledger and arrival reach the `StudioStore` is the implementer's.
- **L19.** The plates folder's size in the storage view is a backlog line (SC8).

## Review log

### 2026-12-21 · implement r1 (the prompt named actor `codex`; this session ran on Claude Opus 5.5)
**Built.** Studio sets (`studio_sets`, one active by a partial unique index; "Studio" created on first need by
`StudioService::active_set`), rename and activation. Retake wide plate: `plate_arm(session_id)` (the active session
only, else `invalid_value`, L14) writes one `plate_arms` row for the active set and ends the previous open arm; Cancel;
the store's `set_active_session_id` ends another session's open arm `session` (L3); `arm_state` judges the 10 minutes
lazily. Which exposure: `bind_exposure` makes the first exposure at or after the open arm `kind = plate` (no binding,
no advance, arm consumed `exposure`); the ledger files its delivery with outcome `plate`; a delivery completed while
armed and matched to no exposure is the plate (L1) and its late exposure takes `kind = plate` (all three
`match_late_exposure` paths); tether: the first RAW whose stability completes while armed. Arrival (L5, L6): one
`arrival_insert` transaction looks up `plate_sources`, the delivery's outcome or the open arm and writes `plates`
(`wide`, `shot_key` NULL, older wide plates of the set superseded), `plate_sources` and a durable `plate_copy` job, and
no `photos` row. The job (`integrations/studio::PlateCopyJob`) copies to `plates/<set>/<plate>.<ext>` (temp + rename,
hash checked, skipped when present with the hash) and fills `camera_key`/`focal_mm` best effort (L8). `hold_times`
skips plate exposures and no quick picture is kept for one (L2). `camera_exposures.kind`; `camera_deliveries.outcome`
widened by an idempotent SAVEPOINT rebuild keeping rows and the six indexes (L11). Commands `studio_get`, `plate_arm`,
`plate_arm_cancel`, `studio_set_name`, `studio_set_active`; event `studio_changed` (+ `SessionChanged`, L9); phone
`POST /plates/arm`, `/plates/cancel`, feed `wide_plate {state, taken_at, armed}`, `FEATURES` + `"plates"` last;
`services/studio.ts`, `qk.studio()`, `reads.studio()`, the bridge, the read guard, `phone/api.ts` `plateArm`/`plateCancel`.
Guide 02 (§Studio clean-up) and 04 (two rows).
**Assumptions.** (1) Delegated: "while armed" uses `≥` at `exposed_at` (the delivery-first case at `completed_at`);
expiry is lazy on read, so `ended_by = 'expired'` is written only when a new arm replaces one already 10 minutes old
(a replaced younger arm ends `cancel`). (2) L18: `<ext>` lower-cased; `captured_at` = MC-2 rule 0; the hash is taken
before the transaction (the ledger's `sha256` for a delivered file); `focal_mm` is `raw_info`'s 35 mm-equivalent
`f35` (the engine reports no other focal length). (3) The plate of a delivered file belongs to the set of the newest
arm consumed by an exposure (else the active set); the lookup is `MAX(id)` over a new index
`plate_arms_ended_by(ended_by, id)` so CR32's plan check sees a search. (4) The session-end `ended_at` is the system
time (the store has no clock). (5) A plate freezes the item folder key like a photo. (6) `studio_changed` on a session
switch is emitted only when another session's arm was open. (7) `StudioService` is built on demand (no App field);
`plate_copy` runs on the App's general job runner. (8) The studio writes are ACTION in the read guard.
**Deviations.** `Error::NoActiveSet` not added (L16). `apps/desktop/src/phone/query.ts` and
`crates/integrations/src/camera/runtime.rs` unchanged (no need). Extra files, each forced by a declared change:
`crates/testkit/tests/suite/cr32_clearing.rs` (calls `arrival_insert`, whose signature gained the plate hash and an
`ArrivalInserted` answer), `cr32_query_plans.rs` (classification: `studio_sets` SETTLED, `plates`, `plate_sources`,
`plate_arms` GROWING; seed values for the new columns), `lv2_phone_http.rs`, `cr23_session_actions.rs`,
`cr24_phone_start.rs` (the exact `features` list now ends `"plates"`), `tape/mt3_phone.rs` (its "measuring last" now
reads `…, "measuring", "plates"`), and `apps/desktop/src/phone/__tests__/fixtures/prediction_cases.json` (rewritten by
`PSM_WRITE_CASES=1`: every view gains `wide_plate {state: missing, taken_at: null, armed: false}`, nothing else; the
phone's `predict.ts` passes it unchanged). `ArrivalInserted::Photo` boxes its photo (clippy's large-variant rule). The Tauri rows C1(a)/C1(b) are in `ne_tests.rs` `mod sc1` (marked `#[cfg(test)]` so CR32's collector skips
its SQL).

**Closing verification (codex continuation, 2026-12-21).** The interrupted implementation commit
`b13cb465` was resumed without production edits. SC1's 20 behaviour tests, the four Tauri command
tests, four `studio_cleanup` mechanism tests, `p01_storage_identity::` (20), `cr32_query_plans::`
(22), and the read guard (15) pass. Build, clippy, fmt, typecheck and all 2,544 UI tests pass.
The one full Rust workspace gate reached all SC1 tests green but was red from sandbox/environment
failures: `/bin/ps` refused the `cr18_` process tests; `psm-illustrate` could not load Vision's ANE
model; the inherited `PSM_APPLE_TESTS=1` activated optional framework tests, whose `CIContext`
returned null; camera and isolated-process timing failures passed when their affected test modules
were rerun individually. The Apple test file passed 30/30 with the optional flag unset. The
orchestrator's unsandboxed gate remains the authoritative full-suite check (flow §4A and launch
wrapper).
