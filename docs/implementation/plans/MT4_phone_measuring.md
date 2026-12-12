---
phase: MT4_phone_measuring
title: Measuring from the phone — the Fill item properties page built to the owner's design (Properties, then Dimensions with the drawing, the card, the list, typing by the phone's keypad, the count question, notices, Done back to the photos) and the measuring tape drawer
difficulty: normal
projection: no
depends_on: [MT3_phone_api]
blocked_on: none
implementer: opus
---
# MT4 — Measuring from the phone (book `10I` §The phone, §The design, MC-MT5, MC-MT7, MC-MT8, MC-MT11, MC-MT12; screens)

**Tracker:** APPROVED 2026-12-12 (opus) — review r1: APPROVED_WITH_NOTES. Perimeter = the declared paths (`4764ebe6^..fd63c826`, 21 files, no Rust); build, typecheck, `npm test` 2283/2283 green (reviewer run); 25/25 rows hold at their boundaries; no assumption contradicts 10I; H1–H8 hold; 6 backlog notes.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of `plans/MT3_phone_api.md`.)

## Goal
The phone's Fill item properties page on MT3's routes: `master_plan_tape.md` §4.8, §4.9. **The owner's design
`docs/intention/evidence/design/10I_measuring_phone.dc.html` is the authority** for layout, sizes, states and words;
read it as text before starting. The page replaces the empty LV-D17 container
(`apps/desktop/src/phone/components/PropertiesPage.tsx`) that `PhoneApp.tsx` opens from the item drawer's
"Fill item properties".
**Not built from the design:** "Demo · press tape"; the "One at a time" focus style; any Save, Skip, Retake, Confirm or
Cancel button; any explanation line under the reading. **Not here:** any Rust change (a needed one is a declared
deviation and switches the closing gate to the full gate); the rest of the item form on the phone.

## How to work this plan (flow.md §10, master_plan_tape.md §3)
One runner phase of 2 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `MT4·C<n>(<row>)`. Tests named after their row.
- **Open details:** the design file; book `10I` §The phone, MC-MT5, MC-MT7, MC-MT8, MC-MT11, MC-MT12;
  `master_plan_tape.md` §4.6, §4.8, §4.9, §6, and MT2's delegated choices (the count question's sending rule, the
  refused typed value) which the phone follows the same way; then the smallest option. Record each under **Assumptions**.
- **Test homes:** `apps/desktop/src/phone/__tests__/{mt4_properties, mt4_dimensions, mt4_drawer}.test.tsx`, on the
  existing harness `phone/__tests__/helpers.ts` (`phoneEnv`, `FakeMac` answers by `"METHOD path"`, `FakeSocket`
  messages, `startPhone`): `api.ts` and `socket.ts` run for real; a row's outcome is the exact request, its
  `X-PSM-Request` header, or what shows. `FakeMac.hello.features` gains `"measuring"` in these tests.
- **Shared helpers:** reuse `@/lib/measuring/` (MT2: `typing.ts`, `zoom.ts`, `words.ts`); no copy.
- **Layout is not a criterion** (§3). Sizes to keep: a 390-wide page; header back 44 px with centred type and SKU and a
  vertical ⋯; the stage a 358 px square (radius 20, `#f5f5f3`); the card radius 18, name 26 px, value 40 px; rows 54 px;
  Done a 52 px pill; Properties selects full width 52 px at 17 px; − / + 56 px; the bottom gradient behind "Continue to
  measure"; the tape drawer from the bottom.
- §3's Perimeter rule applies. **Declared additions:** tests that assert the old empty container
  (`properties-container`) are updated to the new page (named in the handoff); `cr30_read_guard.test.ts`'s phone part
  stays green with the new `api.ts` exports in `PHONE_CLASSES`.
- **Reviewer notes** go to `docs/implementation/backlog_tape/MT4_phone_measuring.md`.
- **Implementer:** `implementer: opus` (owner 2026-12-12: Opus, not Fable).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | API, query keys, socket messages; the page shell (open/leave, header, back), Properties, the tape drawer | 4 | 13 | yes (phone) |
| U2 | Dimensions: the stage and drawing, the card, the list, typing by keypad, the count question, notices, Done; guide | 4 | 12 | yes (phone, guide) |
| **Total** | | **8** | **25** | |

---

## U1 — Page, Properties, drawer

**Files:** `apps/desktop/src/phone/{api.ts, query.ts, socket.ts}`, `apps/desktop/src/lib/query/readGuard.ts`
(`PHONE_CLASSES`), `apps/desktop/src/phone/components/PropertiesPage.tsx` (rewritten),
`apps/desktop/src/phone/components/measuring/{PhoneProperties.tsx, TapeDrawer.tsx, measuring.css}` (new),
`apps/desktop/src/phone/PhoneApp.tsx` (pass the session id and the close-to-photos callback; the page's open state
follows the snapshot), tests.

**Criteria**
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MT4·C1(a) | the item drawer's `Fill item properties` (active session 12) | tap | `POST /api/phone/v1/measuring/open` body `{session_id: 12}` with an `X-PSM-Request` id, and `GET /measuring/properties?session_id=12`; the page shows | MC-MT6, MC-MT12 |
| MT4·C1(b) | the page on Properties | tap the back button (aria `Back to the item`) | `POST /measuring/leave {run_id}`; the page closes to the item drawer | MC-MT6, design |
| MT4·C1(c) | a `measuring` socket message with `closed.why` `done`, then (another test) `session_switched` | message | the page closes; on `done` the session's photos show | MC-MT6 |
| MT4·C1(d) | `hello.features` without `"measuring"` (an older Mac) | tap `Fill item properties` | no request; the page shows the old empty container | compatibility |
| MT4·C2(a) | the vertical ⋯ (aria `More options`) | tap | a bottom drawer `MEASURING TAPE` with `Status` (a dot and the tape text), `Battery` (`82%`, hidden when unknown), `Reconnect tape`; `Close menu` closes it | MC-MT5, design |
| MT4·C2(b) | the drawer | tap `Reconnect tape` | `POST /tape/reconnect` | MC-MT5 |
| MT4·C2(c) | a `{"type": "tape", "status": "needs_action", "reason": "bluetooth_off", "text": "Turn Bluetooth on"}` message | message | the Status row reads `Turn Bluetooth on`; the ⋯ carries the needs-action mark | MC-MT5, MC-MT11 |
| MT4·C3(a) | Properties with `shape` (choice), `glass` (boolean), `extensions` (integer 2), `top_width` (decimal, a guide length) | render | header `Properties`-page fields drawn by kind: full-width selects, Yes / No, a number with `One fewer extensions` / `One more extensions` buttons, a number with `cm` | MC-MT12, design |
| MT4·C3(b) | same | choose `shape = round`; tap `One more extensions` | `POST /measuring/field {run_id, key: "shape", value: "round"}`, then `{key: "extensions", value: 3}`, each with its own request id; at 0, − sends nothing | MC-MT12, 10J RQ1 |
| MT4·C3(c) | properties with `item_type = ""` | choose `table` | `POST /measuring/item_type {run_id, item_type: "table"}` | MC-MT12 |
| MT4·C3(d) | Properties | tap `Continue to measure` | `POST /measuring/continue {run_id}` | MC-MT7 |
| MT4·C4(a) | the header | snapshot `header = {item_type: "Dining table", id_line: "4412"}` | the centred type `Dining table` and `4412` (monospace) | MC-MT12, design |
| MT4·C4(b) | Dimensions | tap the back button (aria `Back to properties`) | `POST /measuring/back {run_id}` | design, MC-MT7 |

**Unit test commands:** `cd apps/desktop && npx vitest run src/phone src/lib/query`

---

## U2 — Dimensions

**Files:** `apps/desktop/src/phone/components/measuring/{PhoneDimensions.tsx, PhoneCard.tsx, PhoneDrawing.tsx}` (new),
`measuring.css`, tests, `docs/guide/{02_architecture.md, 04_change_impact.md, 05_working.md}`.

**Criteria**
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| MT4·C5(a) | socket `measuring` messages with `rev` 20, then 19, then 21 | messages | the page shows 20, keeps 20, then shows 21 | MC-MT11, M-MT6 |
| MT4·C5(b) | the socket reopens (`FakeSocket` closes and the app reconnects) | — | `GET /measuring` and `GET /tape` sent once each; the page shows their answers | MC-MT11, M-MT6 |
| MT4·C5(c) | `last_write = {step: 0, value: "121", rev: 30}`; a notice `{id: 7, code: "syncing", text: "Tape memory still loading"}` | advance 60, 120, 180 ms; then 1 600 ms | the card types `1`, `12`, `121`; the notice shows once where the value is and is gone after 1.6 s | MC-MT11, design |
| MT4·C6(a) | a step with `drawing = {view_id: 5, view_name: "Front", line_id: 9}` | render | the stage image's URL is `/api/phone/v1/measuring/drawing?view_id=5&line_id=9` (with the token as the phone's other images carry it); `GET /measuring/lines?view_id=5` sent; the zoom equals `zoomTo` of line 9; `FRONT` in the corner | §4.6, §6 |
| MT4·C6(b) | the drawing route answers 404 | render | a plain square with `FRONT` | §6 |
| MT4·C6(c) | 4 available steps, 2 valued, a list with `count = 2` and one entry | render | the card `2 of 4`, the name, the value with ` cm`; rows (54 px) for every step and entry in order, `—` for empty; tapping `Height` → `POST /measuring/choose {run_id, step: 2}`; tapping `Extensions 2` → `{step: 3, entry: 2}` | MC-MT7, MC-MT8, design |
| MT4·C7(a) | the card | tap the value | an `<input inputmode="decimal">` (aria `Type a value in cm`) takes focus; type `45,5` and submit (Enter) → `POST /measuring/type {run_id, step, text: "45,5"}` | MC-MT7 typed values |
| MT4·C7(b) | the type route answers 400 `invalid_number` | submit `abc` | the notice slot shows `Type a number of 0 or more` for 1.6 s; the text stays | MT2 delegated choice |
| MT4·C7(c) | `phase = asking_count` on `Extensions`, `count = 2` | render; tap + twice; wait 800 ms | `How many extensions?` with − / + (56 px) showing 2, then 4; one `POST /measuring/count {run_id, step, count: 4}` | MC-MT8 |
| MT4·C8(a) | `empty_count = 2`; then `0` | render | under Done: `2 not measured · next: session photos`; then `Next: session photos` | MC-MT7, design |
| MT4·C8(b) | Done (52 px pill) | tap | `POST /measuring/done {run_id}`; on the closing snapshot the session's photos show | MC-MT6, MC-MT7 |
| MT4·C8(c) | the page in every phase | query buttons | no Save, Skip, Retake, Confirm or Cancel; no line under the reading besides the hint | owner |

**Unit test commands:** `cd apps/desktop && npx vitest run src/phone src/lib/measuring`

---

## Files expected to change
As each unit lists. No Rust file.

## Delegated choices (implementer decides; record under Assumptions)
- The page's internal state machine (Properties / Dimensions follows `run.page`).
- Whether the drawing's lines are drawn as an SVG over the image (as the design does) or only the zoom uses them.
- Haptics on a written reading (`navigator.vibrate`, as the phone's other actions do), if any.

## Manual try-out (owner; this Mac and your phone, about 10 minutes)
1. Start the development app as in MT2's try-out:
   `cd ~/Desktop/Developer/Photo-Session-Manager-tape/apps/desktop` then
   `PSM_DEV_TAPE=1 PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev`.
2. Settings › Phone: pair your phone (as you did for the live preview) and open the phone page.
3. On the phone, open a session of a type with measurements, open the item drawer and tap **Fill item properties**.
4. Set a property, then **Continue to measure**. The drawing zooms to the first line.
5. On the Mac, press the dashed **Press tape** button in the popup (open it with **Measure** in the product form): the
   phone shows the value typing in. Both screens show the same step.
6. On the phone, tap the value and type `45,5` on the keypad: the Mac shows it.
7. Close the phone's page with the back arrow, then reopen it: same step, same values.
8. Tap **Done**: the phone returns to the session's photos; the Mac popup closes too.
9. Put the phone away without leaving the page: a minute later the Mac's ⋯ menu no longer says "also open on the phone".

## Closing gate
`cd apps/desktop && npm run build` · `npm run typecheck` · `npm test` (§3; the full gate of §7.3 if a Rust file changed).

## Guide files
`docs/guide/02_architecture.md` (the phone page on the snapshot and socket), `04_change_impact.md` (snapshot shape →
both screens), `05_working.md` (trying the phone page with the development tape).

## Review log
- **2026-12-12 — implement r1 (opus).** Checkpoints: U1 `4764ebe6`, U2 `fd63c826` (this entry and the tracker line in a
  last checkpoint). **Built:** `phone/api.ts` (the 16 exports of §4.8, each in `PHONE_CLASSES`; the snapshot, tape and
  Properties types are the Mac's own), `phone/query.ts` (keys `['measuring']`, `['tape']`, `['measuring','properties',s]`;
  `keepMeasuring` keeps the highest `rev`; `readMeasuring`, `readTape`, `useMeasuringProperties`), `phone/socket.ts`
  (`measuring` and `tape` messages), `PhoneApp.tsx` (keeps both messages, counts socket opens, opens the page with the
  session id and `closeMeasuring`), `components/PropertiesPage.tsx` (the measuring page, or the old empty container for
  a Mac without `measuring`), `components/measuring/` (`PhoneProperties`, `PhoneDimensions`, `PhoneCard`, `PhoneDrawing`,
  `TapeDrawer`, `measuring.css`), `lib/measuring/words.ts` `phoneDoneNote`, the guide (02, 04, 05). **Judgment calls**
  (each in the handoff's Assumptions): the page shows only the run its own `open` answer named and closes when the kept
  snapshot no longer holds it (Done → the session's photos, anything else → the item drawer); back on Properties leaves
  at once (a back before the open's answer leaves the run that answer names); measuring actions are sent directly with
  their own request ids, not on the shooting send queue (no resend after a lost answer; a refusal is a toast and
  `run_changed` reads the snapshot again); a Properties write is shown at once and replaced by its answer; "cm" on a
  decimal Properties field whose key is one of the run's step keys; boolean is a Yes / No select; the value's keypad
  opens on tap and sends on Enter only (leaving an empty field closes it, a typed one stays); the count question follows
  MT2 (800 ms after the last − / +, Enter, or leaving after a change; 0…99); the drawing is an `<img>` (lines not drawn
  as SVG; the zoom and the value over the line's middle use `GET /measuring/lines`), zoom margin 40 px of 358; no haptics
  on a reading; reads of `GET /measuring` and `GET /tape` at page open and each socket reopen while the page shows; the
  ⋯ drawer closes on Reconnect tape (no toast). **Deviations:** `cr30_read_guard.test.ts`'s pinned `PHONE_CLASSES.READ`
  / `ON_DEMAND` lists gained the new exports (declared); `lib/measuring/words.ts` gained `phoneDoneNote` (§4.9's phone
  note; not in U2's Files list); a test helper `phone/__tests__/mt4_helpers.ts` beside the three test homes; the page
  imports `useNotice` from `features/measuring/` (MT2's, shared, not copied). The old-container test
  (`lv3_drawers` C24) is unchanged: it is the older-Mac case (no `measuring` feature).
- **2026-12-12 — review r1 (opus): APPROVED_WITH_NOTES.** **Perimeter:** `git diff --stat 4764ebe6^ fd63c826` = the
  21 paths the handoff declares (U1 + U2; deviations `words.ts` `phoneDoneNote`, `mt4_helpers.ts`, the pinned
  `cr30_read_guard` lists, all declared); closing checkpoint `441f8c20` = tracker + handoff. No Rust file. **Gate run by
  the reviewer** (code tree `fd63c826`, clean): `npm run build` exit 0 (chunk-size warning only), `npm run typecheck`
  exit 0, `npm test` 320 files / 2283 tests passed. **Verified correct:** all 25 rows have a test at their boundary
  (the real `api.ts`/`socket.ts` against `FakeMac`/`FakeSocket`) that fails on a wrong outcome: C1(a) exact open body,
  request id and one Properties GET; C1(b) leave body + drawer back at 0%; C1(c) `done` → drawer at 105% (photos),
  `session_switched` → closed; C1(d) no request after the tap and the empty container; C2(a–c) drawer content, battery
  hidden at `null`, reconnect with id, needs-action mark from a socket `tape` message; C3(a–d) kinds, exact field
  bodies with distinct ids, − disabled at 0, item_type, continue; C4(a–b); C5(a) 20 → 20 → 21 (keepMeasuring's `>=`
  drop); C5(b) one GET each after `drop`/`accept` with the new answers shown; C5(c) `1`/`12`/`121` at 60 ms steps and
  the notice once for 1.6 s, same id ignored; C6(a) exact URL with `pair`, one lines GET, `data-zoom` = `zoomTo(line 9)`;
  C6(b) image gone after its `error`, `Front` kept; C6(c) `2 of 4`, row order and values, exact choose bodies; C7(a–c)
  keypad input focused with `inputmode=decimal`, `45,5` sent as typed, refusal text kept + notice 1.6 s, one count of 4
  at 800 ms; C8(a–c). Layout read against the design file (390 / 44 / 358 r20 `#f5f5f3` / card r18, 26 / 40 px / 54 px
  rows / 52 px pills and fields at 17 px / 56 px − +): matches. **Assumptions 1–12** read against 10I §The phone,
  §The design, MC-MT6, MC-MT11, MC-MT12: none contradicts. **H1–H8**, secrets, no live services: hold (UI only; the
  pairing token in the drawing URL as the phone's other images). **Notes** (6, `backlog_tape/MT4_phone_measuring.md`):
  a run's lingering notice flashes at page open (shared `useNotice`, Mac too); half-typed card text lost when a tape
  press moves the card; no resend of measuring actions after a lost answer; MT3 N2 (lines of a removed illustration)
  still open; master plan §3's "cr30 unchanged" line contradicts its pinned lists; C6(b)'s 404 answer is decorative.
