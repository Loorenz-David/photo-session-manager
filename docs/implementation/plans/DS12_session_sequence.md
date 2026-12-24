---
phase: DS12_session_sequence
title: New session's sequence behind both screens: which page comes first, what stays on Properties, what is required, Dimensions to take
difficulty: high
projection: no
depends_on: [DS11_steps_by_key]
---
# DS12 — The sequence (book `10I` MC-MT15, MC-MT16, MC-MT19, MC-MT20; rules 17, 18, 21)

**Tracker:** NOT_STARTED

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
