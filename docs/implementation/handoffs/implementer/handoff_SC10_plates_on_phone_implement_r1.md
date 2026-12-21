---
plan: SC10_plates_on_phone
role: implement
round: 1
state: DONE
date: 2026-12-21
actor: claude-opus (pipeline-implementer)
---
# SC10_plates_on_phone — implement r1 (continued after the orchestrator note)

**State: DONE.** The first r1 session (checkpoint `20c7157b`) built the phone side and stopped the Capture One half of
row C4(a) as a plan defect: the phone's feed did not say whether a session develops natively. The orchestrator
accepted the defect and its proposed fix (plan § Orchestrator note). This session continued from `20c7157b` and made
the feed change. Every row now has a test.

Gate: the intention header reads RATIFIED. `plans/SC9_cleanup_in_editor_and_shooting.md` reads APPROVED. SC10 read
IMPLEMENTED (not APPROVED) with the orchestrator's note to continue. The gate passed.

## What was built
- **The set's wide plate in the phone's session menu (the item drawer)**, built in `20c7157b`. On a Mac with the
  `plates` feature, the drawer has a "WIDE PLATE" section after the session actions and before Guides. It uses the
  Mac's words:
  - "Wide plate · 09:12" with **Retake wide plate**
  - "No wide plate yet" with **Take wide plate**
  - while armed: "Next shot is the wide plate…" with **Cancel**
- **Only for a native session** (this session). The Mac sends the wide plate in the phone's feed only when the session
  develops natively, going by the session's stored development source. A Capture One session's feed has no
  `wide_plate` key, so the phone shows no row and makes no plate call. If the owner switches a session to native, the
  Mac's session-changed notice re-reads the feed, so the row appears.
- **Arming and cancelling** (`20c7157b`). Retake/Take sends one `POST /plates/arm {session_id}`, and Cancel sends one
  `POST /plates/cancel`. Nothing changes on the phone until the Mac's view says so.
- **Following the Mac.** An arm, cancel or plate arrival on the Mac sends a `session` message, and the phone re-reads
  the feed once.
- **The plate exposure never counts as a shot on the phone.** While the feed says armed, the phone's own shutter does
  not show a shot being taken and does not move the current shot on (`predict.ts`, MC-SR7 §3).
- **Nothing per template shot and nothing in the dock** (N14).

## Tests → criterion rows
| Row | Test (file › name) |
|---|---|
| SC10·C1 | `phone/__tests__/sc10_wide_plate_row.test.tsx` › `sc10_c1_present_reads_wide_plate_and_its_time_with_retake`, `sc10_c1_missing_reads_no_wide_plate_yet_with_take` |
| SC10·C2(a) | `sc10_wide_plate_arm.test.tsx` › `sc10_c2a_retake_calls_plate_arm_once_and_changes_nothing_until_the_feed_says_armed` |
| SC10·C2(b) | `sc10_c2b_the_feed_says_armed_the_row_reads_next_shot_and_cancel_calls_plate_cancel_once` |
| SC10·C2(c) | `sc10_c2c_the_plate_arrives_with_a_new_time_and_the_shot_count_and_current_shot_are_unchanged` |
| SC10·C3(a) | `sc10_wide_plate_row.test.tsx` › `sc10_c3a_no_plate_chip_line_or_button_on_any_shot_or_in_the_dock_when_{missing,present,armed}` |
| SC10·C4(a) | `sc10_c4a_no_wide_plate_row_without_the_plates_feature` (no row, no `/plates` request); `sc10_c4a_a_capture_one_session_whose_feed_carries_no_wide_plate_shows_no_row` (renamed this session; it is the phone half of the Capture One case) |
| SC10·C4(b) (new, orchestrator note) | `crates/testkit/tests/suite/native/sc1_plates.rs` › `sc10_c4b_the_feed_carries_the_wide_plate_only_for_a_native_session`: through the real HTTP feed, a Capture One session's `session` object has no `wide_plate` key; after `set_session_source(Native)` the same session's feed has `wide_plate = {"state": "missing", "taken_at": null, "armed": false}`. Before the Rust change, the first assertion fails because the key was always sent. |
| SC10·C5(a) | `lib/query/__tests__/cr30_read_guard.test.ts`, unchanged and green |
| SC10·C5(b) | `sc10_wide_plate_arm.test.tsx` › `sc10_c5b_a_studio_change_notice_from_the_mac_reads_the_feed_once_and_the_row_follows` |

## Assumptions
- **Native means the session's stored `development_source`,** as the orchestrator note says. A missing value reads as
  Capture One. The Mac's ⋯ menu uses `useNativeSession` (its photos' sources, or the new-session setting for an empty
  session). For a session whose photos were switched one by one without switching the session, the two can differ.
  The note chose the stored column, so I followed it.
- From r1 (unchanged): the row sits after the session actions and before Guides. The time is 24 h, like the Mac's
  `plateTime`. Arm and cancel go through `SessionSync.act` with nothing predicted. A refusal shows the phone's usual
  refusal notice.
- The plate and arm are still read for a Capture One session. An open arm there still limits how long the view stays
  valid (`holds_until`), as before. The note said that nothing else in the feed changes.

## Deviations
- **A `StoreTx` reader instead of calling `DevelopStore::session_source`.** The note's order was: read the column in
  the view's transaction without a new port method if possible, otherwise call `session_source`. `StoreTx` had no reader
  for the column. `phone_view` and `phone_view_build` receive only `&dyn Store`, so calling `session_source` would have
  changed their signature and all 15 call sites (13 test files, `integrations/src/kept.rs` and
  `integrations/src/phone/routes.rs`). I added one reader instead, `StoreTx::session_development_source`. It has one
  implementation (`SqliteTx`) and reads in the view's transaction, which the note asked for first. It shares the new
  `session_source_in` helper with `DevelopStore::session_source`, so the semantics are the same. Files outside the
  widened perimeter: `crates/core/src/ports/store.rs`, `crates/infra/src/sqlite/store.rs` and
  `crates/infra/src/sqlite/develop.rs` (a refactor with no behaviour change).
- `sc1_c7a_the_phone_arms_the_same_wide_plate` (SC1's test) now switches its session to native before reading the feed.
  It asserts the `wide_plate` key, which now exists only for native sessions. Its assertions are otherwise unchanged.
- No `sc10_feed.rs`. The row lives in `native::sc1_plates`, which the note allows, so `native/mod.rs` is unchanged.
- `bindings.ts` is unchanged because `PhoneSession` is not an exported Tauri type. `api.ts`: doc comment only, because
  `wide_plate` was already optional.
- From r1: `PhoneApp.tsx` and `predict.ts` were outside the original Files list. The note accepted them after the fact.

## Files changed
This session (checkpoint `048ba6e4`):
- `crates/core/src/services/phone_view.rs`: `wide_plate: Option<PhoneWidePlate>`, skipped when `None`, set only for native
- `crates/core/src/ports/store.rs`: `StoreTx::session_development_source` (deviation)
- `crates/infra/src/sqlite/store.rs`: its `SqliteTx` implementation (deviation)
- `crates/infra/src/sqlite/develop.rs`: shared `session_source_in` (deviation, refactor)
- `crates/testkit/tests/suite/native/sc1_plates.rs`: row C4(b); `sc1_c7a` setup
- `apps/desktop/src/phone/__tests__/fixtures/prediction_cases.json`: **regenerated** with `PSM_WRITE_CASES=1`. Its
  sessions are Capture One, so the only change is that the 52 `wide_plate` objects were removed.
- `apps/desktop/src/phone/__tests__/sc10_wide_plate_row.test.tsx`: one test renamed
- `apps/desktop/src/phone/api.ts`: doc comment
- `docs/guide/02_architecture.md`: §Studio clean-up (the native-only feed; the "Open:" line is gone)
- `docs/implementation/plans/SC10_plates_on_phone.md`: Tracker line, Review log

Earlier in r1 (checkpoint `20c7157b`): `phone/components/WidePlateRow.tsx` (new), `phone/components/ItemDrawer.tsx`,
`phone/PhoneApp.tsx`, `phone/predict.ts`, `phone/state.ts`, `phone/phone.css`, `phone/__tests__/sc10_wide_plate_row.test.tsx` (new),
`phone/__tests__/sc10_wide_plate_arm.test.tsx` (new), `docs/guide/02_architecture.md`, the plan file.

This handoff is committed by the runner. No archgraph, no other role's files, no mutation probes.

## Checkpoint SHA
1. `20c7157b`: CHECKPOINT (not approved): SC10_plates_on_phone implement r1 (the phone side)
2. `048ba6e4`: CHECKPOINT (not approved): SC10_plates_on_phone implement r1 (continued), the native-only feed

## Stamp
The closing gate from the orchestrator note. Each command ran once, one after the other:
| Command | Result |
|---|---|
| `cargo fmt --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test -p psm-core --lib phone_view` | exit 0 (0 tests: none exist) |
| `cargo test -p psm-testkit --test suite native::sc1_plates` | 21 passed |
| `cargo test -p psm-testkit --test suite cr13_prediction_cases::` | 1 passed (after the regeneration) |
| `npm run build` (apps/desktop) | exit 0 |
| `npm run typecheck` | exit 0 |
| `npm test` | 382/383 files, 2 598/2 599 tests. The one failure is `features/workspace/__tests__/p33_split_grid.test.tsx` › C4(d), in the Mac workspace, which this phase did not touch. It received "Main 6 of 6…" under full-suite load. Re-run alone, it passed twice (7/7): a pre-existing timing flake. |

Shared code changed (`phone_view.rs`), so I also ran the neighbouring feed modules, all green:
`cr28_kept_views::` 15, `cr15_shutter_first::` 22, `cr21_mac_prediction_cases::` 1, `native::ne12_source::` 15. I did not
run the full Rust suite. The note's gate does not include it, and no other module asserts on the feed's `wide_plate`.

## Manual try-out
1. Pair the phone as usual. On the Mac, open a session that develops **natively**. On the phone, tap the menu (Item)
   button. The drawer shows "WIDE PLATE" with "Wide plate · <time>" and **Retake wide plate**, or "No wide plate yet"
   and **Take wide plate**.
2. Tap **Retake wide plate**. The line reads "Next shot is the wide plate…" and the button is **Cancel**. The Mac shows
   the same.
3. Zoom out, empty the set and shoot once. The line becomes "Wide plate · <new time>". The shot counter and the current
   shot did not move.
4. Tap **Retake wide plate**, then **Cancel**. Nothing is armed, and the next shot is a normal photo.
5. Open a **Capture One** session. The phone's drawer has no wide-plate section.
6. The dock and shot list show no plate chips.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
