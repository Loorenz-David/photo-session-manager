---
phase: SC10_plates_on_phone
title: The wide plate on the phone — the set's wide plate in the session's menu (the item drawer), Take wide plate and Retake wide plate, "Next shot is the wide plate…" and Cancel (amended N14; was per-shot plates)
difficulty: normal
projection: no
implementer: opus
depends_on: [SC9_cleanup_in_editor_and_shooting]
---
# SC10 — Plates on the phone (book `10L` §What the photographer gets 1, §Design "Shooting view (Mac and phone)", SR17; `10M` MC-SR7 §1, §5, MC-SR8 §4; amended N14)

**Tracker:** APPROVED (2026-12-21, opus: review r1 APPROVED_WITH_NOTES; perimeter = declared files + disclosed deviations (`20c7157b`, `048ba6e4`); `native::sc1_plates` 21/21, `cr13_prediction_cases` 1/1, phone + read-guard UI tests 61 files / 562 green, clippy, fmt, typecheck clean, implementer's full stamp stands; all 9 rows have a boundary test that fails on a wrong outcome; H1–H8 hold; 3 backlog notes)

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of
`plans/SC9_cleanup_in_editor_and_shooting.md` reads APPROVED.)

## Goal
The phone's session menu shows the set's wide plate and arms it, with the same words as the Mac.
**Amended by N14 (owner, 2026-12-20; 10L SR17, R53):** this phase was "plates on the phone" per template shot (a chip per
shot, "Camera moved since the plate" in the dock). There is no plate per shot in the first build, so the phase shrinks
to the wide plate on the phone. The file name and the phase id stay (`SC10_plates_on_phone`), so `phases_native.txt`,
the tracker and SC12's `depends_on` are unchanged.
**Not here:** any other clean-up control on the phone (the editor's controls are the Mac's); the outside region in the
phone's reframe editor (SC12); anything per template shot.

## Read first
`docs/process/flow.md` §4, §6 · `master_plan_native.md` §3 (read guard: `PHONE_CLASSES`), §4.8, §6 · book `10L` SR17,
§Design · book `10M` MC-SR7 §1, §5, MC-SR8 §4 · book `11` E14 rule 7 (one query client per phone) ·
`apps/desktop/src/phone/{api.ts, query.ts, socket.ts, sync.ts, state.ts, phone.css}`,
`apps/desktop/src/phone/components/{ItemDrawer.tsx, TemplateLayer.tsx}` (the item drawer behind the menu button is the
session's menu on the phone), `crates/integrations/src/phone/studio.rs` (SC1's routes),
`apps/desktop/src/features/workspace/WidePlateLine.tsx` (SC9, the Mac's words).

## Files expected to change
`apps/desktop/src/phone/components/{WidePlateRow.tsx (new), ItemDrawer.tsx}`,
`apps/desktop/src/phone/{api.ts, query.ts, sync.ts, state.ts, phone.css}`, tests
`apps/desktop/src/phone/__tests__/{sc10_wide_plate_row.test.tsx, sc10_wide_plate_arm.test.tsx}` (new),
`docs/guide/02_architecture.md`.

## Core mechanisms (the only functions that may have unit tests)
None.

## Tasks (in order)
1. The feed carries `wide_plate: {state, taken_at, armed}` (SC1); the phone's types and its kept data read it. A phone
   talking to a Mac whose `hello.features` lacks `"plates"` shows nothing of this.
2. `WidePlateRow` in the item drawer (the session's menu on the phone), for a native session: `present` → "Wide plate ·
   <time>" with **Retake wide plate**; `missing` → "No wide plate yet" with **Take wide plate**.
3. Arming: the button calls `plateArm(sessionId)`; while armed the row reads "Next shot is the wide plate…" and the
   button is **Cancel** (`plateCancel`); the state arrives through the feed (the socket's change notice re-reads the
   feed), never by guessing locally.
4. No chip, line or button per template shot, and none in the dock (N14).
5. A non-native session shows no wide-plate row.
6. Guide.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| SC10·C1 | `WidePlateRow` (DOM), one test per state | `present` (09:12), `missing` | "Wide plate · 09:12" with Retake wide plate; "No wide plate yet" with Take wide plate | MC-SR7 §5, MC-SR8 §4 (N14), 10L SR17 |
| SC10·C2(a) | the item drawer (DOM) + the mocked `api.ts` | Retake wide plate tapped | one `plateArm(sessionId)`; no local change until the feed says `armed` | MC-SR7 §1 |
| SC10·C2(b) | same | the feed then reports `wide_plate.armed = true` | the row reads "Next shot is the wide plate…" and the button is Cancel; tapping it calls `plateCancel()` once | MC-SR7 §1, 10L SR17 |
| SC10·C2(c) | same | the feed reports the arm ended and the wide plate `present` with a new time | the row reads "Wide plate · <new time>"; the shot count and current shot shown by the phone are unchanged by the plate exposure | MC-SR7 §3, M-SR8 |
| SC10·C3(a) | the shot list and the dock (DOM) | a native session with template shots, the wide plate missing, present and armed | no plate chip, plate line or plate button on any shot or in the dock | 10L SR9 (withdrawn N14), SR17 |
| SC10·C4(a) | the item drawer | `hello.features` without `"plates"`; a Capture One session | no wide-plate row in either case; no plate call is made | master plan §4.8, MC-SR11 §1 |
| SC10·C5(a) | the phone's read guard test (unchanged) | `plateArm`, `plateCancel` | pass as ACTION | E14 rule 7 |
| SC10·C5(b) | `sync.ts` (the socket's change notice) | a studio change notice from the Mac | the feed is re-read once (the row follows the Mac's Retake wide plate too) | E14 rule 7 |

## Delegated choices (decide the smallest option; record under Assumptions)
- Where the row sits in the item drawer (after the session actions, before Guides, unless the layout says otherwise)
  and its colours (tokens of `phone.css`).

## Manual try-out (owner; about 3 minutes; the phone paired as usual)
1. Open the native session on the phone and open its menu (the item drawer). It shows the wide plate line.
2. Tap **Retake wide plate**: it reads "Next shot is the wide plate…". The Mac shows the same.
3. Zoom out, empty the set, shoot once: the line becomes "Wide plate · <time>"; the shot counter did not move.
4. Tap **Retake wide plate**, then **Cancel**: nothing is armed; the next shot is a normal photo.
5. The shot list shows no plate chips.

## Guide files
`docs/guide/02_architecture.md` (§Studio clean-up: the phone's wide plate row comes from the feed).

## Notes
- Phone wording follows the Mac's (SC9: "Take wide plate", "Retake wide plate", "Next shot is the wide plate…").
- N14 (2026-12-20): before N14 this phase had 5 criteria (8 rows) for per-shot chips, arming per shot and the dock's
  "Camera moved since the plate". Now 5 criteria (8 rows) for the wide plate. That the item drawer is the phone's
  "session three-dot menu" is a planning reading of 10L SR17 (the phone has no other session menu).
- Per-shot chips are anticipated with per-shot plates (10L SR17), not built.

## Orchestrator note (2026-12-21; binds this plan; continue from checkpoint 20c7157b)
The implementer's r1 plan defect (C4(a), Capture One half) is accepted, and so is its proposed fix. Everything else in r1 stands.
1. **Feed change (Rust, now in the perimeter):** in `crates/core/src/services/phone_view.rs`, `PhoneSession.wide_plate` becomes
   `Option<PhoneWidePlate>` with `#[serde(skip_serializing_if = "Option::is_none")]`. It is filled only when the session
   develops natively: the session's stored `development_source` (`DevelopPort::session_source` semantics; a missing value
   reads Capture One, as today). Read it in the same transaction that builds the feed rows. Do not add a new port method if
   the stored column can be read there; if it cannot, call `session_source`. Nothing else in the feed changes.
2. **Bindings and the phone type:** `api.ts`'s `wide_plate` becomes optional (it already reads "absent = no row"). Regenerate
   `bindings.ts` if the type is exported. Regenerate `prediction_cases.json` only if its views change, and say so in the handoff.
3. **New Rust row SC10·C4(b)** in `crates/testkit/tests/suite/native/sc1_plates.rs` (or a new `sc10_feed.rs` registered in
   `native/mod.rs`): a Capture One session → the feed JSON has no `wide_plate` key; a native session → it has
   `wide_plate` with `state`. Name the test `sc10_c4b_…`.
4. **Perimeter widened:** `crates/core/src/services/phone_view.rs`, `crates/testkit/tests/suite/native/{mod.rs, sc1_plates.rs, sc10_feed.rs}`,
   `apps/desktop/src/phone/api.ts`, `apps/desktop/src/bindings.ts`, the prediction fixture. Also, after the fact, the r1 deviations
   `PhoneApp.tsx` and `predict.ts`.
5. **Closing gate:** the npm gate (build, typecheck, test), plus `cargo test -p psm-testkit --test suite native::sc1_plates`
   (and `native::sc10` if added), `cargo test -p psm-core --lib phone_view` if it has unit tests,
   `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo fmt --check`.

## Review log

### Implement r1 (2026-12-21, implementer session on Opus)
**Built.** `phone/components/WidePlateRow.tsx` (new) in `ItemDrawer` after the session actions, before Guides: "Wide plate ·
<time>" + Retake wide plate, "No wide plate yet" + Take wide plate, armed "Next shot is the wide plate…" + Cancel (the
Mac's words, in `state.ts` `TEXT`; `widePlateLine`, `plateTime` 24 h like the Mac's). `PhoneApp` shows it when
`hello.features` has `"plates"` and the feed carries `wide_plate`; the buttons call `plateArm(token, session_id, id)` /
`plateCancel(token, id)` through `SessionSync.act` (off the lane, no prediction): the row changes only from the answer's
session or the feed read that follows. A studio change on the Mac reaches the phone as a `session` message (SC1 L9) and
re-reads the feed once (no `sync.ts` change needed). `predict.ts`: while the feed says armed, the phone's own capture
binds no shot (`taking` and `predict` leave the view as it is; MC-SR7 §3), so the shot count and current shot do not move
before the Mac's view arrives. CSS in `phone.css` (`.ph-wide-plate-line`, armed in `--ph-live-dot`). Guide §Studio clean-up.
**Plan defect (C4(a), Capture One half).** The phone's session feed carries no development source (`PhoneSession` has
no `source`; `wide_plate` is always present, `phone_view.rs`), and the phone cannot read the Mac's settings, so a Capture
One session cannot be told from a native one on the phone. Doing it needs a Rust change to the feed (outside this plan's
files and its no-Rust closing gate). Proposed fix: `phone_view.rs` sends `wide_plate` only for a native session
(`DevelopPort::session_source`, the Mac's `useNativeSession` rule), `Option<PhoneWidePlate>` skipped when `None`; the phone
already hides the row when the feed has no `wide_plate` (tested). Row stopped, everything else done.
**Assumptions.** Row placement after the session actions, before Guides (the delegated default); its line in the drawer's
ink, armed in the live dot's colour. A refused arm/cancel shows the phone's generic refusal notice (`refusalNotice`).
**Deviations.** `PhoneApp.tsx` (the drawer's props are built there: wiring only) and `predict.ts` (C2(c): the plate
exposure fired from the phone must not show as a shot; the C2(c) test fails without it) are outside the Files list.
`api.ts`, `query.ts`, `sync.ts` unchanged (SC1 already added the type, `plateArm`, `plateCancel` and the read-guard rows).
**Tests.** `sc10_wide_plate_row.test.tsx` (C1 ×2, C3(a) ×3 states, C4(a) ×2), `sc10_wide_plate_arm.test.tsx` (C2(a), C2(b),
C2(c), C5(b)); C5(a) = `cr30_read_guard.test.ts` unchanged and green. Gate: `npm run build` 0, `npm run typecheck` 0,
`npm test` 383 files / 2 599 tests passed.

### Implement r1, continuation after the orchestrator note (2026-12-21, implementer session on Opus)
**Built.** `phone_view.rs`: `PhoneSession.wide_plate` is `Option<PhoneWidePlate>` (`skip_serializing_if = "Option::is_none"`),
filled only when the session's stored `development_source` is `native`, read in the view's transaction. Row SC10·C4(b):
`native::sc1_plates` › `sc10_c4b_the_feed_carries_the_wide_plate_only_for_a_native_session` (a Capture One session's
feed has no `wide_plate` key; the same session switched native has `{"state": "missing", "taken_at": null, "armed": false}`).
`sc1_c7a` now switches its session to native first (its feed assertions need the key). `prediction_cases.json`
regenerated (`PSM_WRITE_CASES=1`): its sessions are Capture One, so only the 52 `wide_plate` objects went. `api.ts`:
doc comment only (`wide_plate` was already optional). `bindings.ts`: unchanged (`PhoneSession` is not exported). The
phone test for a feed without `wide_plate` is renamed for the Capture One case. Guide §Studio clean-up updated.
**Deviation.** The note asks to read the column in the view's transaction without a new port method if possible, else
call `DevelopStore::session_source`. `StoreTx` had no reader, and `phone_view`/`phone_view_build` only get `&dyn Store`,
so calling `session_source` meant changing their signature and all 15 call sites (13 test files, `kept.rs`, `routes.rs`).
I added one reader instead, `StoreTx::session_development_source` (one implementation, `SqliteTx`), sharing
`session_source_in` with `DevelopStore::session_source` (same semantics: absent reads Capture One). Files outside the
widened perimeter: `crates/core/src/ports/store.rs`, `crates/infra/src/sqlite/{store.rs, develop.rs}`.
**Gate.** `cargo fmt --check` 0; `cargo clippy --workspace --all-targets -- -D warnings` 0; `native::sc1_plates` 21/21;
`cr13_prediction_cases::` 1/1; `psm-core --lib phone_view` 0 tests (none exist); `npm run build` 0; `npm run typecheck` 0;
`npm test` 2 598/2 599: the one failure `p33_split_grid.test.tsx` C4(d) (Mac workspace, untouched) passes alone twice.

### Review r1 (2026-12-21, reviewer on Opus) — APPROVED_WITH_NOTES
**Perimeter.** `git diff --stat 20c7157b^ 048ba6e4`: the plan's files, the orchestrator note's widened perimeter, and the
disclosed deviations (`PhoneApp.tsx`, `predict.ts`, `ports/store.rs`, `sqlite/{store.rs, develop.rs}`); nothing undeclared
(the runner's handoff and state files aside). Working tree clean.
**Checks (run once each).** `cargo fmt --check` 0; `cargo clippy --workspace --all-targets -- -D warnings` 0;
`native::sc1_plates` 21/21; `cr13_prediction_cases::` 1/1; `npm run typecheck` 0; `vitest run src/phone
cr30_read_guard.test.ts` 61 files / 562 tests green. The implementer's full `npm test` stamp stands (its one failure is the
known `p33_split_grid` C4(d) flake, backlog P35 → P33).
**Verified correct.** C1: `WidePlateRow` + `widePlateLine` give the Mac's words and time format (`plateTime` identical to
`useStudio.plateTime`); tests pin exact text and the single button label. C2(a): one `POST /plates/arm {session_id: 7}`,
row unchanged while held and after an `{ok}` answer whose re-read still says unarmed. C2(b): armed only from the feed;
Cancel → one `/plates/cancel`. C2(c): `predict.ts` `taking`/`capture` return the view unchanged while armed (MC-SR7 §3);
the test fires the phone shutter while armed and pins facts, current shot and dock tiles through press, exposure and the
Mac's new view. C3(a): three states, nothing plate-like outside the drawer. C4(a): no `plates` feature → no row and no
`/plates` request; feed without the key → no row. C4(b): `phone_view_build` sets `wide_plate` only when
`StoreTx::session_development_source == Native` in the view's transaction; `session_source_in` is a pure extraction of the
old `session_source` body (absent/unparseable → Capture One); the HTTP test sees no key for Capture One and the exact
object after `set_session_source(Native)` (which emits `SessionChanged`, so a paired phone re-reads). C5(a): `plateArm`,
`plateCancel` classed ACTION in `readGuard.ts`, guard test green. C5(b): a `session` message → exactly one `GET /session`,
row follows. H1–H8: no external write, no RAW touch, H7 grep clean, logic in core service with routes thin (H8).
**Findings.** None blocking.
**Notes (backlog).** (1) Phone "native" = stored `development_source`; Mac ⋯ menu = `useNativeSession` (photo sources /
new-session setting): can differ. (2) A Capture One session's open arm still shortens `holds_until` though the phone shows
no row. (3) Plan lesson: Files list missed `PhoneApp.tsx` (where drawer props are built) and `predict.ts` (C2(c) needs it).
