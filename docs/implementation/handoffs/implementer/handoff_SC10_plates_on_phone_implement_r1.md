---
plan: SC10_plates_on_phone
role: implement
round: 1
state: BLOCKED
date: 2026-12-21
actor: claude-opus (pipeline-implementer)
---
# SC10_plates_on_phone — implement r1

**State: BLOCKED.** This is a plan defect on one half of one row, not a failed gate. Everything else is built,
tested and committed. Row SC10·C4(a) asks that **a Capture One session** shows no wide-plate row. The phone cannot
tell a Capture One session from a native one: the feed carries no development source, and fixing that needs a change
to the Mac's Rust code, which is outside this plan's files and its no-Rust closing gate. I stopped that half and
report it here (doctrine: plan defect → stop the row, report it, carry on with the rest).

Gate: the intention header reads RATIFIED, `plans/SC9_cleanup_in_editor_and_shooting.md` reads APPROVED, and SC10
was NOT_STARTED. The gate passed.

## What was built
- **The set's wide plate in the phone's session menu (the item drawer).** For a session whose feed carries
  `wide_plate`, on a Mac with the `plates` feature, the drawer has a "WIDE PLATE" section after the session actions
  and before Guides. It uses the Mac's words:
  - "Wide plate · 09:12" with **Retake wide plate**
  - "No wide plate yet" with **Take wide plate**
  - while armed: "Next shot is the wide plate…" with **Cancel**
- **Arming and cancelling.** Retake/Take sends one `POST /plates/arm {session_id}`. Cancel sends one
  `POST /plates/cancel`. Nothing changes on the phone until the Mac's view says so (the answer's session, or the feed
  read that follows).
- **Following the Mac.** An arm, cancel or plate arrival on the Mac sends a `session` message (SC1 L9). The phone then
  re-reads the feed once and the row follows.
- **The plate exposure never counts as a shot on the phone.** While the feed says armed, a press of the phone's own
  shutter is not shown as a shot being taken, and the current shot does not move on (`predict.ts`; the Mac's rule
  MC-SR7 §3).
- **Nothing per template shot and nothing in the dock** (N14).
- Guide: `02_architecture.md` §Studio clean-up has a paragraph on the phone's wide plate.

## Tests → criterion rows
| Row | Test (file › name) |
|---|---|
| SC10·C1 | `sc10_wide_plate_row.test.tsx` › `sc10_c1_present_reads_wide_plate_and_its_time_with_retake`, `sc10_c1_missing_reads_no_wide_plate_yet_with_take` |
| SC10·C2(a) | `sc10_wide_plate_arm.test.tsx` › `sc10_c2a_retake_calls_plate_arm_once_and_changes_nothing_until_the_feed_says_armed` (Mac held: one POST `{session_id: 7}`, row unchanged; released with a feed still unarmed: still unchanged) |
| SC10·C2(b) | `sc10_c2b_the_feed_says_armed_the_row_reads_next_shot_and_cancel_calls_plate_cancel_once` |
| SC10·C2(c) | `sc10_c2c_the_plate_arrives_with_a_new_time_and_the_shot_count_and_current_shot_are_unchanged`: the phone's shutter while armed, then `exposed`, then the feed (09:30). The drawer's Current shot and Images rows, the dock's current tile and the dock's tiles are equal before and after. I checked that it fails without the `predict.ts` change. |
| SC10·C3(a) | `sc10_wide_plate_row.test.tsx` › `sc10_c3a_no_plate_chip_line_or_button_on_any_shot_or_in_the_dock_when_{missing,present,armed}` |
| SC10·C4(a) | `sc10_c4a_no_wide_plate_row_without_the_plates_feature` (no row, no `/plates` request); `sc10_c4a_no_wide_plate_row_when_the_feed_carries_no_wide_plate`. **The Capture One half has no test: see the defect.** |
| SC10·C5(a) | `lib/query/__tests__/cr30_read_guard.test.ts`, unchanged and green (`plateArm`, `plateCancel` are ACTION in `PHONE_CLASSES` since SC1) |
| SC10·C5(b) | `sc10_wide_plate_arm.test.tsx` › `sc10_c5b_a_studio_change_notice_from_the_mac_reads_the_feed_once_and_the_row_follows` (exactly one `GET /session`; the row reads armed; no plate call) |

## Plan defect (row SC10·C4(a), Capture One half)
- **What the row needs:** a Capture One session → no wide-plate row.
- **What exists:** `PhoneSession` (both `phone_view.rs` and `api.ts`) has no development source, and `wide_plate` is
  always serialized (`PhoneWidePlate`, not optional). The phone cannot read the Mac's settings either. So nothing the
  phone receives tells a Capture One session from a native one.
- **Why I did not fix it here:** it needs a Rust change to the phone feed. That is outside the plan's Files list
  and its closing gate (the master plan §3 says a screen phase that changes no Rust uses the npm-only gate).
  Doctrine: stop the row and do not improvise around a hole in the plan.
- **Proposed amendment (smallest):** in `crates/core/src/services/phone_view.rs`, make `wide_plate` an
  `Option<PhoneWidePlate>` with `skip_serializing_if = "Option::is_none"`. Fill it only when the session develops
  natively, using the Mac's `useNativeSession` rule: its photos' sources, or the new-session source for an empty
  session (`DevelopPort::session_source`). Add one Rust row in `native::sc1_plates` or a new `sc10` stem. **The phone
  side is already done:** a feed without `wide_plate` shows no row and makes no plate call (tested). The
  `prediction_cases.json` fixture would need regenerating if its views lose `wide_plate`.
- **Effect until it is fixed:** a Capture One session on a Mac with `plates` shows the row on the phone. Arming
  there works as on the Mac (SC1 arms in any session); only the row's visibility is wrong.

## Assumptions
- The row sits after the session actions and before Guides (the plan's delegated default). Its line is in the
  drawer's ink. While armed, it uses the live dot's colour (`--ph-live-dot`).
- The time is "09:12" in 24 h on the phone's clock, the same format as the Mac's `plateTime`. The phone keeps its own
  copy so the phone page does not import the Mac's Settings module and its Tauri services.
- The two actions go through `SessionSync.act`, not the pending-action lane. Nothing is predicted for them, which is
  what "no local change until the feed says armed" requires. A refusal shows the phone's usual refusal notice
  (`refusalNotice`, generic "That did not work. Try again." for unknown codes).

## Deviations
- `apps/desktop/src/phone/PhoneApp.tsx` (outside the Files list): this is where the drawer's props are built
  (feature check, the two actions). Wiring only.
- `apps/desktop/src/phone/predict.ts` (outside the Files list): row C2(c) requires that the phone's own capture while
  armed does not show as a shot being taken and does not move the current shot. This mirrors the Mac's rule (MC-SR7 §3)
  and adds two guarded early returns. Unarmed behaviour is unchanged, and `cr13_predict` / the prediction cases stay green.
- Files listed but unchanged: `api.ts`, `query.ts`, `sync.ts`. SC1 had already added the `wide_plate` type,
  `plateArm` and `plateCancel`. The kept session (`pk.session`, `pk.shown`) carries `wide_plate` as it stands, and
  the `session` message already re-reads the feed.

## Files changed
Code and docs (checkpoint commit):
- `apps/desktop/src/phone/components/WidePlateRow.tsx` (new)
- `apps/desktop/src/phone/components/ItemDrawer.tsx`
- `apps/desktop/src/phone/PhoneApp.tsx` (deviation)
- `apps/desktop/src/phone/predict.ts` (deviation)
- `apps/desktop/src/phone/state.ts`
- `apps/desktop/src/phone/phone.css`
- `apps/desktop/src/phone/__tests__/sc10_wide_plate_row.test.tsx` (new)
- `apps/desktop/src/phone/__tests__/sc10_wide_plate_arm.test.tsx` (new)
- `docs/guide/02_architecture.md`
- `docs/implementation/plans/SC10_plates_on_phone.md` (Tracker line, Review log)

This handoff file (committed by the runner). No Rust, no archgraph, no other role's files. No mutation probes.

## Checkpoint SHA
`20c7157b` — CHECKPOINT (not approved): SC10_plates_on_phone implement r1

## Stamp
Closing gate for a screen phase with no Rust (master plan §3), each run once, one after the other, from `apps/desktop`:
| Command | Result |
|---|---|
| `npm run build` | exit 0 (chunk-size warning only, pre-existing) |
| `npm run typecheck` | exit 0 |
| `npm test` | exit 0; 383 files, 2 599 tests passed |

While working, I ran only the two SC10 files: 7/7 and 4/4.

## Manual try-out
1. Pair the phone as usual and open a **native** session on the Mac. On the phone, tap the menu (Item) button. The
   drawer shows "WIDE PLATE" with "Wide plate · <time>" and **Retake wide plate**, or "No wide plate yet" and
   **Take wide plate**.
2. Tap **Retake wide plate**. The line becomes "Next shot is the wide plate…" and the button becomes **Cancel**. The
   Mac's workspace shows the same line.
3. Zoom out, empty the set and shoot once (from the phone's shutter or the camera). The line becomes "Wide plate ·
   <new time>". The drawer's Current shot and Images rows did not change, and the dock did not move on.
4. Tap **Retake wide plate**, then **Cancel**. Nothing is armed, and the next shot is a normal photo.
5. Arm from the Mac's session ⋯ menu instead. The phone's drawer follows by itself.
6. The dock and shot list show no plate chips.
7. (Known gap) A Capture One session still shows the row on the phone until the feed fix above is made.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. The defect above is for the orchestrator: it needs a plan amendment that allows the Rust feed change, not an
owner decision.
