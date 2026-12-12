---
plan: MT2_mac_measuring
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-12
actor: opus
---
# MT2_mac_measuring — review r1

**Verdict: CHANGES_REQUESTED.** One blocking finding (B1-1, route: production): the popup's Properties page shows a
list-valued (`decimal_list`) set field read-only. The book says it is drawn as the phone's start step draws it, and the
phone draws it editable. Everything else holds: the gate is green, the perimeter matches the declaration, and the other
41 rows' tests observe their outcomes and would fail on a wrong one. Five non-blocking notes are in the backlog.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Gate
- Tracker read `IMPLEMENTED 2026-12-12 (opus, implement r1)`. Checkpoints `20270b63` (U1), `9b990d60` (U2), `7d85c41c`
  (U3) and `5909e8f0` (close) exist in `git log`.
- Intention status: RATIFIED (book map header).

## Verified correct
**Perimeter.** `git show --stat` of each checkpoint equals the handoff's Files changed exactly: U1 18 paths, U2 11, U3 14,
close 1. Nothing extra and nothing missing. The declared deviations (`runAction.ts`, `useNotice.ts`, `serviceMock.ts`;
`va1_shell` / `t1_settings_drawer` list and count updates) fall within the plan's delegated component split and declared
additions. No `apps/desktop/src/services/*.ts` file changed, so the read guard is unaffected. No Rust file changed.

**Checks** (plan §Closing gate, run once; HEAD `506aeb66`, which differs from `5909e8f0` only in pipeline docs, so the
app tree is the implementer's):
| Command (from `apps/desktop`) | Result |
|---|---|
| `npm run build` | green (the usual >500 kB chunk warning); `grep -l "Press tape" dist/assets/*.js` → no match |
| `npm run typecheck` | green |
| `npm test` | 2254 passed (317 files), 35 s |

**Rows.** For each row I read the production code that makes it true and then its test.
- C1(a)–(d): `TapeButton` is in `FormDialog`'s header (when `sessionId` is set) and inside the `DimensionsStrip` `h3`.
  Its tooltip comes from the `dimensionGuide` read (empty, or no type → `noGuide`). A refusal goes through
  `runAction` → `toast.error(message)`, with no snapshot written, so no dialog. The tests assert exact calls and texts.
- C2(a)–(d): `MeasuringHost` renders only while `run && run.views.mac`. The header shows the back button only on
  Dimensions; × and Escape → `measuringClose`. `measuringWindowLoadedOnce` uses a module flag, so it holds under
  StrictMode and a second mount. A `done` close empties `run` and shows no toast (all three toast spies asserted).
- C3(a)–(d) for the kinds the rows name. The values sent match `crates/core/src/mechanisms/values.rs`: boolean as a
  JSON bool, decimal as a decimal string (comma → dot), integer as a JSON integer, choice as its string. − is disabled
  at 0 and sends nothing. With no type there is only the item-type select. Continue → `measuringContinue`.
- C4(a)–(b): `statusLine` adds "· also open on the phone" only for `connected` with phones. Battery is hidden when null.
  `data-needs-action` appears only for `needs_action`. Reconnect → `tapeReconnect`.
- C5(a)–(c): the entries the backend sends are `1…max(n, |L|)` with `beyond_count` (`services/measuring.rs` ~l.224), so
  the per-entry rows are right. Beyond-count rows are disabled, consistent with MC-MT8 ("never written … by the run").
  Unavailable rows are disabled and carry the reason as their title.
- C6(a)–(c): the card's exact text is asserted. Type → `measuringType(run, step, entry, text)`. The field clears on a
  `last_write` for its step whose rev is above the one seen at send. No Save, Skip, Retake, Confirm or Cancel button in
  any of the four phases.
- C7(a)–(c): `useTyping` starts once per `rev`. A notice shows once per id for exactly 1600 ms (asserted at 1599 and
  1600). The card-move class is checked, and the list waits 1 s after a wheel event before a smooth scroll (asserted at
  999 and 1000).
- C8(a)–(c): − / + are debounced to one `measuringCount` 800 ms after the last click; Enter sends at once.
- C9(a)–(e): the Done note, focus and `data-focus` at `at_done`. The drawing picks the session card of view 5 (21, not
  20) and zooms to line 9's points (the fixture also has a line 8, so a wrong line choice fails). The fallback goes to
  the reference drawing, then to a plain square. The line label's midpoint and its typing in step with the card are
  asserted.
- C10(a)–(b): `vi.stubEnv('DEV')` toggles `import.meta.env.DEV`, and the release bundle contains no "Press tape".
- C11(a)–(d): Count field options are exactly `None`, then the type's integer fields from `ruleFields`. The Original
  write goes to `dimensionGuideCountFieldSet`; in a set the write goes to `dimensionGuideSetCountFieldSet` (the
  Original command is asserted not called), with the changed mark. A missing key shows as `<key> (not in the form)`.
- C12(a)–(c): `Tape` comes right after `Dimensions`. Scanning is on only while the page is active and stops on leaving.
  The chosen tape is first and is never repeated under Nearby, as in MC-MT5 (S6). A keyboard-mode tape has no button.
  The empty text matches.
- C13(a): `names.tape = 'Measuring tape'`. C13(b): not applicable (no kit part added).
- Core mechanisms (`words`, `useTyping`, `zoomTo`) are unit-tested on the real functions, input → output.
- Every test maps to a row or a named core mechanism: no orphans.

**Design (layout read, not a row).** `measuring.css` matches the design: popup `min(1000px, …)` × `min(620px, …)` over
a fixed dim; header 56 px; drawing 520 × 520 with `transform-origin: 0 0`; rows 44 px at one dimmed level; card value
36 px mono with a 14 px " cm"; Done 40 px dark (#303030) with a focus ring; card move 500 ms; reduced motion respected.

**Hard constraints H1–H8.** The diff is screen-only. Nothing writes to an external platform (H1), touches files (H2),
processes pixels (H3) or drives another app (H5). No device concept enters core (H7). Business rules stay in the
backend: the screens draw the snapshot and send actions (H8). No secrets, no live services in tests.

**Guide.** 02 / 04 / 05 describe the host, the highest-`rev` rule, the snapshot-shape coupling and the development
tape, all as built.

## Findings

### B1-1 · A list set field cannot be edited on the popup's Properties page — route: production
- **What is wrong.** `PropertiesStep.tsx` `FieldInput` sends `decimal_list` (and `other`) to the read-only branch
  ("… · change this in the product form"), as recorded in handoff Assumption 10.
- **Authority.** Book `10I` MC-MT12 "Drawn by kind": "`text`, `choices`, `decimal_list`, `other` → as the phone's start
  step draws them". The phone's `phone/components/StartStep.tsx` draws `decimal_list` as one number box per entry, with
  Add and a remove × per entry (CR34 LC8). A set field can be a `decimal_list`, because a rule condition may test a list
  (CR34 LC2; `property_rules.rs` `fits(DecimalList, …)`), and `session_actions::fields` then lists it on Properties.
  `other` matches the phone (read-only there too) and is not part of this finding.
- **Failure scenario.** A type's set rule conditions on `leaf_lengths`, so the item's Properties shows "Leaf lengths
  60, 55". On the phone's start step the photographer can change 55 to 50, or add a third entry. In the Mac popup the
  field is text plus "change this in the product form", so the set-choosing value cannot be changed where the book says
  it can.
- **Correction.** In `PropertiesStep`, draw `decimal_list` as the phone's start step does: one box per stored entry,
  an Add button, and a remove button per entry. The list is sent as `measuringFieldSet(run, key, list)` when a changed
  box is left and at once on remove: comma → dot, blank boxes dropped, an empty list → `null`, nothing sent while a box
  is not a number. Add one behaviour test in `mt2_properties.test.tsx` (for example `["60","55"]`, change entry 2 to
  `50,5` and leave → `(3, "leaf_lengths", ["60","50.5"])`; remove entry 1 → `(3, "leaf_lengths", ["55"])`). Record the
  test as a candidate row `MT2·C3(e)` in the Review log.
- **Files the fix may touch.** `apps/desktop/src/features/measuring/PropertiesStep.tsx`,
  `apps/desktop/src/features/measuring/measuring.css`,
  `apps/desktop/src/features/measuring/__tests__/mt2_properties.test.tsx`; optionally one new helper file in
  `apps/desktop/src/lib/measuring/`. Leave `phone/` unchanged.
- **Fix checks.** `cd apps/desktop && npx vitest run src/features/measuring src/lib/measuring`, then the plan's closing
  gate (`npm run build`, `npm run typecheck`, `npm test`).

## Notes written to backlog
In `docs/implementation/backlog_tape/MT2_mac_measuring.md`, with a one-line pointer in `docs/implementation/backlog.md`:
1. N1: the count question prefills `0` for an empty list (MC-MT8 says prefill only when above 0). It could ride along
   with the fix if cheap.
2. N2: reopening the popup on the same run types the last value in again and shows a pending notice again → MT4.
3. N3: Health reads "Measuring tape" above "Measuring tape: …" → orchestrator (book wording).
4. N4: MT1's N3 is settled for the Mac (no Type field during the count question) → MT4 plan for the phone keypad.
5. N5: MT1's N2 and N7 are not closed by MT2 (no Rust change; Properties tests mock the service) → MT3.

## Carry-forward dispositions
| Note | Destination |
|---|---|
| N1 | MT2 fix 1 if cheap, else MT4 |
| N2 | MT4 |
| N3 | orchestrator (10I MC-MT5 Health sentence) |
| N4 | MT4 plan |
| N5 (MT1 N2, N7) | MT3 |

## Lessons for the plans
- A plan row set for a "drawn by kind" contract should list one row per kind the contract names, or at least each kind
  the contract defines by reference to another screen ("as the phone draws them"). C3 covered choice, boolean, integer
  and decimal only, so the `decimal_list` reading was left to an implementer assumption.

## Write perimeter (this session)
- `docs/implementation/plans/MT2_mac_measuring.md`: the Tracker line, and a Review log entry appended.
- `docs/implementation/backlog_tape/MT2_mac_measuring.md` (new).
- `docs/implementation/backlog.md`: one line appended.
- This handoff.
- `apps/desktop/dist/` was rebuilt by `npm run build` (a build output, not tracked).
- No production or test file edited, no probe applied, no Rust built, no narrative written (CHANGES_REQUESTED).
- Nothing committed; the runner commits these files.
