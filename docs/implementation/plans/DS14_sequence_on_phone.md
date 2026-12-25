---
phase: DS14_sequence_on_phone
title: New session on the phone goes on into Properties and Dimensions; the Start shooting step ends; Dimensions to take on the measuring row
difficulty: normal
projection: no
implementer: opus
depends_on: [DS13_sequence_on_mac]
---
# DS14 — The sequence on the phone (book `10I` rules 17, 18, 21; MC-MT15, MC-MT19, MC-MT20)

**Tracker:** APPROVED | 2026-12-25 | opus | review r1 APPROVED_WITH_NOTES: perimeter = the 34 declared paths (`db54656c`); reviewer run: phone / query / measuring UI tests 688/688, suite modules cr24_phone_start, mg6_phone, cr25_rule_units, cr28_kept_views, ds12_sequence 83/83, clippy, fmt, typecheck green; implementer's full-suite stamp stands; all 7 rows have a boundary test that fails on a wrong outcome; H1–H8 hold; 5 backlog notes; handoff `handoff_DS14_sequence_on_phone_review_r1.md`.

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of `plans/DS13_sequence_on_mac.md` reads APPROVED.)

## Goal
The phone does what the Mac does, with the same words: an item picked in New session leads through the pages that have
something to fill and then to the session.
**Not here:** any rule or word of its own; the camera view.

## Read first
`flow.md` §4 · `master_plan_sheet.md` §4.5 · book `10I` §The phone, rules 17–21, MC-MT15, MC-MT19, MC-MT20 · book `11` E14 rule 7 ·
`apps/desktop/src/phone/{PhoneApp.tsx, api.ts, query.ts, sessions.ts, sync.ts}`,
`apps/desktop/src/phone/components/{SessionsScreen.tsx, StartStep.tsx, NewItemSheet.tsx, PropertiesPage.tsx, ItemDrawer.tsx}`,
`apps/desktop/src/phone/components/measuring/`, `crates/integrations/src/phone/routes.rs` (DS12's answers).

## Files expected to change
`apps/desktop/src/phone/{PhoneApp.tsx, api.ts, query.ts, sessions.ts, state.ts, phone.css}`,
`apps/desktop/src/phone/components/{SessionsScreen.tsx, NewItemSheet.tsx, PropertiesPage.tsx, ItemDrawer.tsx}`,
`apps/desktop/src/phone/components/StartStep.tsx` (goes),
`apps/desktop/src/phone/components/measuring/{PhoneProperties.tsx, PhoneDimensions.tsx, PhoneCard.tsx, measuring.css}`,
`apps/desktop/src/lib/query/readGuard.ts`, `crates/integrations/src/{session_actions.rs, phone/routes.rs}` (the old answer of
`sessions/start` goes), `crates/testkit/tests/suite/cr24_phone_start.rs`, tests
`apps/desktop/src/phone/__tests__/{ds14_sequence.test.tsx, ds14_dimensions_to_take.test.tsx}` (new),
`apps/desktop/src/phone/__tests__/{cr24_start_session.test.tsx, mt4_properties.test.tsx, mt4_drawer.test.tsx}`,
`docs/guide/{01_product.md, 02_architecture.md, 04_change_impact.md}`.

## Core mechanisms (the only functions that may have unit tests)
None.

## Tasks (in order)
1. `sessions/start`'s answer carries the page and the run: go to that page, or to the session. The Start shooting step goes.
2. The last button, the disabled note, the required marks and the notice, with the Mac's words from `lib/measuring/words.ts`.
3. ‹ on any page opens the session.
4. The measuring row in the item drawer reads **Dimensions to take** while the feed lists any, and starts the sequence on
   Dimensions.
5. Remove what the old step alone used, in Rust too. Guide.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| DS14·C1 | the Sessions screen (DOM), mocked `api.ts` | pick an item answered `properties`; one answered `dimensions` | one `sessions/start`; that page with the run it answered; no Start shooting step | MC-MT15, M-MT12 |
| DS14·C2 | same | an item answered `session`; a new item from the new-item sheet | the camera view of that session; the page the answer names | MC-MT15 |
| DS14·C3 | Properties page | the answer's fields | item type, set fields and counts only; Continue goes to Dimensions, or reads Open session when nothing is left to measure | MC-MT16, M-MT12 |
| DS14·C4 | Dimensions page | a `new_session` run blocking Depth; Depth measured; a run opened from the drawer | Open session disabled, "Still needed: Depth"; enabled; Done | MC-MT19, M-MT10 |
| DS14·C5 | same | ‹ on each page; a 409 `values_missing` | the session's view, the run left; the page stays with the names | MC-MT19, M-MT10 |
| DS14·C6 | the item drawer | the feed's `dimensions_to_take` with Depth, then empty; tap the row | the row reads "Dimensions to take", then as today; one `POST /sessions/{id}/sequence` with `dimensions_to_take` | MC-MT20, M-MT10 |
| DS14·C7 | phone HTTP route (testkit) | `sessions/start` for an item, for an existing session's item, for a remote item | page and run; the same session, not a second one; refused as today | MC-MT15 |

## Delegated choices
- How the row in the drawer shows it (the present dot, the text, or both).

## Manual try-out (4 minutes; the phone paired as usual)
1. On the phone: **New session**, pick an item without measurements. Properties or Dimensions opens; the Mac shows the same run.
2. Measure or type the values; Open session wakes up when the last needed one is there.
3. Press ‹ halfway: the camera view opens. The item drawer shows **Dimensions to take**; tap it to go on.

## Guide files
`01_product.md`, `02_architecture.md` (the phone), `04_change_impact.md` ("The phone's measuring page", "The Mac's item and
session-creation commands").

## Notes
- **Re-derivations expected:** `cr24_start_session` (the step is replaced, MC-MT15) and `cr24_phone_start` (the answer).
- Every new export of `api.ts` gets its `PHONE_CLASSES` entry.

## Review log

### 2026-12-25 — implement r1 (Claude Opus 5.5)
- **Built.** `sessions/start` answers `{session_id, page, measuring}` only (the older page's `open_when_no_fields`,
  `start_for_the_older_page` and `opened` / `fields` / `set_in_use` went, in `session_actions.rs`, `phone/routes.rs`,
  `phone/wire.rs`). On the phone, `PhoneApp`'s start answer keeps the run and opens `PropertiesPage` over the session on the
  page named (no `measuring/open`: the sequence attached the phone already); `session` opens the camera view. `StartStep`,
  the `field` action, `sessionFields` / `setField` and their CSS went. `PhoneDimensions`: last button `lastButton(origin)`,
  disabled with "Still needed: <names>" on a `new_session` run, "Required" on rows and the card; `PhoneProperties` ends in
  Open session (`done`) on a `new_session` run with nothing empty or blocking; a `values_missing` refusal keeps the page with
  the names. ‹ on either page leaves the run and opens the session. The item drawer's measuring row reads "Dimensions to
  take" (dot) while the feed lists any and posts `/sessions/{id}/sequence {from: dimensions_to_take}`. Guide updated.
- **Assumptions.** ‹ leaves to the session for drawer-opened runs too (the plan: "on any page"); the refusal's names come
  from the wire's `message` ("Still needed: …"); the New item sheet keeps its "Start shooting" button; the row shows both the
  dot and the words; the tests use the phone's fake-Mac harness (real `api.ts`) as the existing phone tests do.
- **Deviations.** Outside the listed files: `phone/predict.ts` (the `field` action and `opened` went), `phone/wire.rs`
  (`StartBody`), and the callers of `start` / tests asserting the flag: `cr25_rule_units.rs`, `cr28_kept_views.rs`,
  `manager/mg6_phone.rs`, `mg8_phone_manager.test.tsx`, `mgcd_phone_sku.test.tsx`, `cr30_read_guard.test.ts`;
  `cr34_list_step.test.tsx` deleted with `StartStep`.
- **Re-derivations.** `cr24_phone_start` C2(a)–(d), C3(a); `cr24_start_session` C9(a)–(c), C10(a); `mt4_properties` C1(b),
  C4(b); and the deviations' files: old and new outcomes in the handoff.

### 2026-12-25 — review r1 (Claude Opus 5.6) — APPROVED_WITH_NOTES
- **Gate.** Tracker IMPLEMENTED; checkpoint `db54656c` in `git log`. Its 34 paths = the handoff's declared files.
- **Checks (default Review mode).** `vitest run src/phone src/lib/query src/lib/measuring src/features/measuring` 85 files /
  688 tests; `--test suite -- cr24_phone_start:: mg6_phone:: cr25_rule_units:: cr28_kept_views:: ds12_sequence::` 83/83;
  clippy `-D warnings`, fmt, typecheck exit 0. The implementer's full-suite stamp stands (known camera modules, 158/158 alone).
- **Verified correct, by row.** C1/C2: the `start` answer goes through `goOn`: run kept, page opened with that run, no
  `measuring/open`; `session` opens only the camera view. C3: Properties draws the Mac's field list and nothing of its own;
  Open session only on a `new_session` run with nothing empty or blocking. C4: the button is held by `run.blocking` on
  `new_session` only. C5: ‹ posts `leave` and closes to the photos on both pages; the refusal's names come from the wire's
  message, whose text `ds12_c6b` pins. C6: the row follows the feed and posts one `sequence`. C7: page, run, active session,
  no second session, `remote_item` with nothing switched.
- **Assumptions.** None contradicts 10I; ‹ on Dimensions follows MC-MT15 ("at any page").
- **H1–H8.** Hold: no shop write, no core change; the gate stays in the service, the phone only pictures it.
- **Notes → backlog (5).** Properties out of reach on the phone while dimensions are missing; text typed but not sent beside a
  grey Open session or ‹; "Start shooting" on the New item sheet; code left without a phone caller; names parsed from a sentence.
