---
phase: DS11_steps_by_key
title: The measuring list by field: what the sets depend on first, the set chosen again after every value, no reading into the wrong field
difficulty: high
projection: yes
depends_on: [DS1_drawn_at]
---
# DS11 — Steps by field (book `10I` MC-MT17, MC-MT18; rules 19, 20)

**Tracker:** NOT_STARTED

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of `plans/DS1_drawn_at.md` reads APPROVED.)

## Goal
The Dimensions list starts with the measurements the sets depend on and follows the set in use live. Every message names the
field it is about, so a list that moves can never put a value in another field.
**Not here:** New session, required values and Open session (DS12); any change of look (the screens keep theirs and only send
`key`).

## Read first
`master_plan_sheet.md` §4.1, §4.5 · `master_plan_tape.md` (the run's names) · book `10I` MC-MT7, MC-MT8, MC-MT11, MC-MT17, MC-MT18,
§Corrections 11–13 · book `10G` §11 · `crates/core/src/{domain/measuring.rs, mechanisms/measuring.rs,
services/measuring.rs}`, `crates/integrations/src/measuring/mod.rs`, `crates/integrations/src/phone/{measuring.rs, wire.rs}`,
`apps/desktop/src-tauri/src/commands/measuring.rs`, `apps/desktop/src/lib/measuring/{run.ts, useRunLane.ts, words.ts}`,
`crates/testkit/tests/suite/tape/{mod.rs, mt1_run.rs, mt3_phone.rs, mtc1_corrections.rs, mtc2_start_over.rs}`.

## Files expected to change
`crates/core/src/{error.rs, domain/measuring.rs, mechanisms/measuring.rs, services/measuring.rs}`,
`crates/integrations/src/measuring/mod.rs`, `crates/integrations/src/phone/{measuring.rs, wire.rs}`,
`apps/desktop/src-tauri/src/commands/measuring.rs`, `apps/desktop/src/services/{bindings.ts, measuring.ts}`,
`apps/desktop/src/lib/measuring/{run.ts, words.ts, useRunLane.ts}`,
`apps/desktop/src/features/measuring/{runAction.ts, DimensionsStep.tsx, StepCard.tsx}`, `apps/desktop/src/phone/api.ts`,
`apps/desktop/src/phone/components/{PropertiesPage.tsx, measuring/PhoneDimensions.tsx}`,
`crates/testkit/tests/suite/tape/mod.rs`, `crates/testkit/tests/suite/tape/ds11_steps.rs` (new), the measuring tests that
address a step by its number (Rust and TypeScript: declared re-derivations),
`docs/guide/{02_architecture.md, 03_rules_and_principles.md, 04_change_impact.md}`.

## Core mechanisms (the only functions that may have unit tests)
`mechanisms/measuring.rs`: `measuring_fields`, `ordered_steps`, `next_empty`; their mirror in `lib/measuring/run.ts`.

## Tasks (in order)
1. `measuring_fields` and `ordered_steps`: which steps, one per field, total order (MC-MT17).
2. Position, `last_write`, kept counts, `choose`, `type` and `count` by key, in core, commands, phone routes, both clients and
   the prediction in `run.ts`. `index` stays for display. `Error::StepGone`, 409.
3. After every change of a value of the run's item, under the run's lock: choose the set again with 10G §11's one resolver,
   rebuild, raise `drawings_rev` once.
4. Position and next empty (MC-MT18), without the "required" part (DS12).
5. The quick second press: `steps_changed`, 500 ms.
6. Start over on the listed steps, one history step. Guide.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| DS11·C1 | the run's snapshot (testkit) | a type whose sets ask for width and depth; the set in use leaves depth out; another set redefines width | one step per field; depth has a step, without a highlight; width as the effective guide defines it | MC-MT17, M-MT12 |
| DS11·C2 | same | guide height, width, seat, depth; sets ask for depth and width; a condition field only a second set has | width, depth, then that field, then height, seat | MC-MT17, rule 19, M-MT12 |
| DS11·C3 | command and phone route | choose, type and count by key; a count kept, then the list rebuilt | the named field is written; the count is still kept for its field; both answer the same snapshot | MC-MT17 |
| DS11·C4 | same | a key not in the list; a message with only an index | `step_gone`, 409 on the phone; no value and no history written | MC-MT17, M-MT11 |
| DS11·C5 | a reading (fake tape) | width 182 where a set asks for more than 180 and adds a dimension | the next snapshot has the new steps, order and `rule_id` together and `drawings_rev` one higher; the current key stays; hidden steps keep their values | MC-MT18, M-MT11 |
| DS11·C6 | same; the product form | the current step leaves the list; a new step joins above the current one; one above was skipped on purpose | the next empty step from its place; the new one is visited at the end; the skipped one is not | MC-MT18, M-MT11 |
| DS11·C7 | two presses (fake tape, fake clock) | the first changes the next target; the second after 300 ms, a third after 600 ms | the second writes nothing, notice `steps_changed`; the third is written to the new target; with an unchanged target the second behaves as today | MC-MT18, M-MT11 |
| DS11·C8 | Start over (service) | a set that hides one filled step | the listed ones are cleared in one history step; the hidden value stays; undo brings all back | MC-MT18, M-MT11 |

## Delegated choices
- How the window's prediction behaves when a value would change the set: it waits for the answer rather than guess the list.

## Manual try-out (4 minutes; dev app with the dev tape or by typing)
1. An item type with a set for "Width greater than 180 cm". Open measuring: Width comes first.
2. Type 182: the list and the drawing change on the spot. Type 170: they change back.
3. Use the phone at the same time: it shows the same list.

## Guide files
`02_architecture.md`, `03_rules_and_principles.md` (§Measuring tape rules: a step is its field), `04_change_impact.md` ("A measuring
action", "The measuring lane").

## Notes
- **Re-derivations expected:** MT1, MT3, MT4, MTC1–3 and CR34 rows that send `step` or expect the guide's plain order, and the
  sentence "changes the next run, not this one" (rule 20).
- The set in use is read, never kept in the run.
- The phone page is served by this Mac, so page and routes change together. An old open page gets `step_gone`, not a wrong
  write (C4).

## Review log
