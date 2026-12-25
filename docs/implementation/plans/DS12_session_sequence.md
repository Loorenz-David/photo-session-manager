---
phase: DS12_session_sequence
title: New session's sequence behind both screens: which page comes first, what stays on Properties, what is required, Dimensions to take
difficulty: high
projection: no
depends_on: [DS11_steps_by_key]
---
# DS12 — The sequence (book `10I` MC-MT15, MC-MT16, MC-MT19, MC-MT20; rules 17, 18, 21)

**Tracker:** APPROVED | 2026-12-25 | opus | review r1 APPROVED_WITH_NOTES: perimeter = the 38 committed paths (`f09f0ce9`, = handoff list, 4 extras disclosed); reviewer run: suite `tape::`/cr23/cr24/cr25/cr28/cr32/lv2/sc1/cr13/cr21 422/0, core `mechanisms::measuring` 15/0, desktop `mt_tests` 7/0, integrations lib 202/0, clippy, fmt, typecheck, UI 667/667 (touched folders); all 8 rows have a boundary test that fails on a wrong outcome; shop read is best effort (never errors); gate in the service; no assumption contradicts 10I; H1–H8 hold; 5 backlog notes; handoff `handoff_DS12_session_sequence_review_r1.md`.

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of `plans/DS11_steps_by_key.md` reads APPROVED.)

## Goal
One backend function starts the sequence for the Mac and the phone: session active, shop values read, page decided, run
started or not. The service refuses Open session while a required value is missing, and a session tells which are missing.
**Not here:** the screens (DS13, DS14). Until they are built, the old screens keep working with the new field list.

## Read first
`master_plan_sheet.md` §4.1, §4.5, §5 (PC-1, PC-3) · book `10I` rules 17, 18, 21, MC-MT6, MC-MT12, MC-MT15, MC-MT16, MC-MT19,
MC-MT20 · `crates/integrations/src/{session_actions.rs (start, fields, set_field, rule_keys), item_pick.rs, kept.rs}`,
`crates/integrations/src/measuring/{mod.rs, properties.rs}`, `crates/integrations/src/phone/{routes.rs, measuring.rs, wire.rs}`,
`crates/core/src/services/{measuring.rs, phone_view.rs}`, `apps/desktop/src-tauri/src/commands/{measuring.rs, sessions.rs}`,
`crates/testkit/tests/suite/cr24_phone_start.rs`, `crates/testkit/tests/suite/tape/ucf_opens.rs`.

## Files expected to change
`crates/core/src/{error.rs, domain/measuring.rs, mechanisms/measuring.rs}`, `crates/core/src/services/{measuring.rs,
phone_view.rs}`, `crates/integrations/src/{session_actions.rs, kept.rs}`, `crates/integrations/src/measuring/{mod.rs,
properties.rs}`, `crates/integrations/src/phone/{routes.rs, measuring.rs, wire.rs}`,
`apps/desktop/src-tauri/src/commands/{measuring.rs, sessions.rs}`, `apps/desktop/src-tauri/src/lib.rs`,
`apps/desktop/src/services/{bindings.ts, measuring.ts}`, `apps/desktop/src/lib/query/readGuard.ts`,
`apps/desktop/src/phone/api.ts`, `apps/desktop/src/lib/measuring/run.ts`,
`crates/testkit/tests/suite/{cr24_phone_start.rs, tape/mod.rs}`, `crates/testkit/tests/suite/tape/ds12_sequence.rs` (new),
the phone's prediction fixture if its views change, `docs/guide/{02_architecture.md, 04_change_impact.md}`.

## Core mechanisms (the only functions that may have unit tests)
`mechanisms/measuring.rs`: `sequence_page`, `required_keys`, `blocking`.

## Tasks (in order)
1. Properties: item type, the condition keys that are not measuring fields, the count keys. One list for `fields`, `set`,
   `set_field` and the phone.
2. `needs_properties` as MC-MT16.
3. `required_keys` and `blocking`: "filled" for a size is DS1's `size_filled`; the exported views that can be sized come from
   DS1 too. `StepView.required` and `RunView.blocking`.
4. `RunOrigin`; `done` refused with `values_missing`; the "required" part of next empty (MC-MT18).
5. The sequence function: active session → shop read within its time limit, stored values on failure → page → run. The Mac's
   command and the phone's two routes call it.
6. `dimensions_to_take` in the session view and the phone feed, kept up to date by the messages that already tell of a changed
   value. Feature `"session_sequence"`. Guide.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| DS12·C1 | properties (service) and the phone's fields route | sets ask for width, material and a text dimension that has no step; one list with a count field | item type, material, the text dimension, the count field; width absent; setting width here is refused on both | MC-MT16, M-MT12 |
| DS12·C2 | the sequence (service) | no type; material empty; only width empty; only the count empty; all filled; no guide and no set fields | Properties; Properties; Dimensions; Dimensions if a step is empty, else the session; the session; the session with no run | MC-MT15, MC-MT16, M-MT12 |
| DS12·C3 | same | an optional dimension is the only empty one | Dimensions, and nothing blocks | MC-MT15, MC-MT19, M-MT12 |
| DS12·C4 | the sequence with the fake shop | the shop has the width; the read fails; the read runs past its limit | width not asked; the stored values decide in both other cases, and the session still starts | MC-MT15 |
| DS12·C5 | Mac and phone attach | a `tool` run of the same item, then New session; then the tape button; a session that was not active | origin becomes `new_session` and stays; the session is active before the run starts | MC-MT15 |
| DS12·C6 | `done` (command and phone route) | a `new_session` run without depth, which a Drawn at uses; then depth 45; a `tool` run without it | refused `values_missing` naming Depth, 409, nothing changed; then done; the tool run is never refused | MC-MT19, M-MT10 |
| DS12·C7 | the snapshot | a set field 0; a size 0; a list with count 0; a required field whose step is unavailable; an unconfirmed view's fields; a required step skipped earlier | filled; blocking; filled; named with its reason, not blocking; not required; it is visited before the end | MC-MT19, MC-MT18, PC-3, M-MT10 |
| DS12·C8 | the session view and the phone feed | an unpublished session without depth; depth written in the product form; a published one; a type without a guide | `["Depth"]`; empty after the write without a restart; empty; empty | MC-MT20, M-MT10 |

## Delegated choices
- Where the sequence function lives (beside `session_actions::start`), and what the old `opened` and `fields` answers of
  `sessions/start` carry until DS14.

## Manual try-out
Nothing new on screen before DS13.

## Guide files
`02_architecture.md` (the sequence), `04_change_impact.md` (rows "The New session dialog or `createSession`", "The Mac's item and
session-creation commands").

## Notes
- **Re-derivations expected:** CR24's start (fields now without dimensions; the shop read comes before the answer whenever the type
  has a guide or set fields) and UCf's opening-page rows (an empty dimension no longer opens Properties).
- `dimensions_to_take` is derived at every read. Check `cr28_kept_views` and `cr32_query_plans`.
- Closing is never refused, on either screen.

## Review log

- 2026-12-25 implement r1 (Claude Opus 5.6): `session_actions::sequence` is the one function behind
  `session_sequence_begin`, `POST /sessions/{id}/sequence` and `POST /sessions/start` (active session → shop read → page →
  run). One property list (`property_fields`); `required_keys`, `blocking`, `sequence_page`; `done` refused `values_missing` on a
  `new_session` run; `dimensions_to_take` in the session view and the phone's feed, derived at each build.
  - **Delegated choices:** the function lives beside `start`. A `sessions/start` that sends `open_when_no_fields: true` (the
    phone page until DS14) keeps the older answer: `opened`, `fields`, the page the sequence would open, `measuring: null`, no
    run armed. Without that flag the sequence runs and `opened` is true. **DS14 must stop sending the flag.**
  - **Re-derivations (old → new, book sentence):**
    - `ds11_c5b`: Width written on Properties changed the set → Material does (MC-MT16: `set` refuses a measuring field).
    - `ds11_steps`' `form()` helper wrote width and depth through `set_field` → through the product form's write and notice
      (MC-MT16); no outcome changed.
    - `cr23_c7a`, `cr24_c5a`, `lv2_phone_http`'s hello, `mt3_c3c`, `sc1_plates`: the feature list ends with
      `session_sequence` (§4.5).
    - CR24's start and UCf's opening-page rows, expected to change, kept their outcomes: CR24's set field is a whole number
      and its phone sends the flag; UCf's set fields are no dimensions. `cr24_c2a` also checks `page` and `measuring`.
  - Assumptions, deviations and the gate's full record: the handoff.
- 2026-12-25 review r1 (opus): **APPROVED_WITH_NOTES.** Gate: tracker IMPLEMENTED, checkpoint `f09f0ce9` in the log.
  - **Perimeter:** `git show --stat f09f0ce9` = 38 paths = the handoff's list (plan's files + the 4 disclosed extras: `instant.rs`,
    `mt_tests.rs`, `fake_commerce.rs`, the measuring UI fixture; `phone/measuring.rs` unchanged, as the routes needed none).
  - **Checks (reviewer run, tree `f09f0ce9`):** suite filters `tape:: cr23_ cr24_ cr25_ cr28_ cr32_ lv2_phone_http sc1_plates
    cr13_prediction cr21_mac_prediction` 422/0; `psm-core` `mechanisms::measuring` 15/0; `psm-desktop` `mt_tests` 7/0; `psm-integrations`
    lib 202/0; clippy `-D warnings`, fmt, typecheck green; vitest on `lib/measuring`, `features/measuring`, `phone/__tests__`, `lib/query`,
    `lib/instant` 667/667. Implementer's full-suite stamp stands (failures only in known modules + `p42`, each passing alone).
  - **Verified correct:** C1 `property_fields` is the one list behind `fields`, `set_field`, `needs_properties` and the phone (measuring
    keys from the run's own build; text dimension stays). C2/C3 `sequence_page` first match, optional steps open Dimensions but never
    block. C4 `read_shop_first` runs after `switch_to` and before the page; `item_pick::read_values` never errors, so failure/timeout
    leave stored values. C5 `join` only raises origin; `switch_to` precedes `begin` (event order asserted). C6 `done` gate in
    `MeasuringService` (H8), `ValuesMissing` → 409 `values_missing` on the phone and `code`/`data.labels` on the command; tool runs and
    `leave` never refused. C7 `blocking` = available ∧ required ∧ ¬filled, sizes through `drawing_size::size_filled` (PC-1), conditions
    any valid value; unconfirmed views give no keys (PC-3). C8 derived at each build, `offer_session` tells `SessionChanged` when the
    list changes, published-and-clean is empty. Each row's test fails on the wrong outcome by reading.
  - **Assumptions:** none contradicts 10I; all twelve go to the owner narrative in plain words.
  - **Notes → backlog (5):** TS `blocks` prediction vs PC-1; `run.ts` return-target prediction untested; `dimensions_to_take` optional in
    the TS type; derivation cost per kept-view build; `p42` flake again.
