---
phase: DS11_steps_by_key
title: The measuring list by field: what the sets depend on first, the set chosen again after every value, no reading into the wrong field
difficulty: high
projection: done (r0 2026-12-25 AMENDMENTS_REQUIRED, no owner cards; L1–L22 folded in Amendments v2 by the orchestrator; no new round)
depends_on: [DS1_drawn_at]
---
# DS11 — Steps by field (book `10I` MC-MT17, MC-MT18; rules 19, 20)

**Tracker:** APPROVED | 2026-12-25 | opus | review r1 APPROVED_WITH_NOTES: perimeter = the 57 committed paths (`35d93c2b`; `7d7567f6` only corrects counts); `tape::` 189, core 466, 133 in the touched neighbours, `mt_tests` 6, 636 UI tests, clippy, fmt, typecheck green (reviewer run); all 8 rows have a boundary test that fails on a wrong outcome; two notes in `backlog.md`; handoff `handoff_DS11_steps_by_key_review_r1.md`.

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

- 2026-12-25 implement r1 (Claude Opus 5.6, launched as `codex`): Steps, position, last write, kept counts and the three
  actions are addressed by attribute key in core, commands, phone routes and both screens; the list is built by
  `measuring_fields` + `ordered_steps` and rebuilt with the set in use at the start of every input and after each write;
  late marks, the 500 ms hold with `steps_changed`, `drawings_rev` once per input, Start over on the listed steps.
  - **Re-derivations (old → new, book sentence):**
    - `mt1_c7d` (renamed `…_shows_at_the_next_action`): a guide edit gave 4 steps until Back and Continue → 5 steps at the
      next action, the position stays, `drawings_rev` 1 (A4; the E50 note on MC-MT7).
    - `mt1_c10e`: a field deleted from the shop during a run gave the row's reason "Not in this item's form: add it with
      Customize fields" → "This field is not in the shop" (MC-MT18: the list is built again for the press, so the guide's own
      "missing" mark is current). Position, notice and "nothing written" are unchanged.
    - Address only, outcome unchanged: `mt1_run` (others, incl. `mt1_c13e`), `mt1_writes`, `mt1_settings`, `mt3_phone`,
      `mtc1_corrections`, `mtc2_start_over`, `mt1a_activity`, `ucf_opens`, `ucf_drawings`, `ds6_start`, `mt_tests`, and the
      TypeScript `mt2_*`, `mtc2_*`, `mtc3_*`, `mt4_dimensions`, `ucf_drawings_rev`.
  - Assumptions, deviations and the gate's full record: the handoff.

- **2026-12-25, review r1 (Claude Opus, `pipeline-reviewer`): APPROVED_WITH_NOTES.** Verified by reading and by the runs in the Tracker
  line. List, `rule_id` and position come from one rebuild (`relist`), run at the start of every input and after each write; the
  choice goes through `template_of` only. All three actions resolve a key or refuse `step_gone` before any write. The late marks,
  the 500 ms hold and the refusal order match A2, A7, A8, A11–A15. The value writers outside the run that were found by search all
  reach the run (`item_changed`, `SessionChanged` or `ResearchChanged`). Both changed outcomes (`mt1_c7d`, `mt1_c10e`) follow
  MC-MT18; `mt1_c10e` was not in the plan's list and is accepted: only the row's reason changed, to the true one. No blocking finding.
  Notes in `backlog.md`: a guide sentence on the order; the notice's words when a value, not the list, moved the next step.

## Amendments v2 (projection r0, 2026-12-25; orchestrator; these win over the text above where they differ)
Source: `handoffs/reviewer/handoff_DS11_steps_by_key_projection_r0.md`. Each entry takes the projection's recommended routing.

**Perimeter added:** `crates/core/src/events.rs`, `crates/integrations/src/kept.rs`, `apps/desktop/src-tauri/src/lib.rs` (event
match), `apps/desktop/src/features/measuring/CountQuestion.tsx`, `apps/desktop/src/phone/components/measuring/PhoneCard.tsx`,
`apps/desktop/src-tauri/src/mt_tests.rs`, `crates/testkit/tests/suite/manager/mt1a_activity.rs`.

- **A1 (L1)** New internal `AppEvent::ItemValuesChanged { item_id }`, emitted by `KeptViews::item_changed` **before** its
  `started()` check. RT's observer queues it and `ResearchChanged`, never taking the run lock in the callback. Do not send
  `SessionChanged` instead. C6 writes through the form's own path and emits nothing by hand.
- **A2 (L2, L3)** Book MC-MT18 amended (see 10I): from a step reached as "joined above", the next is its own list's missing
  entries, then only other joined steps; a hand choice returns to the forward rule. A step still ahead and now above counts as
  joined. The mark is lost on forward entry, on a hand choice from it, or when it leaves the list. **C6(b):** sets ask width and
  depth, the wide set leaves out width; after 182 on Width the order is Depth, Width, and Depth is visited.
- **A3 (L4)** `StepView` and its DTO gain `chooses_set: bool` (its key or count key is a condition key) and `late: bool` (A2).
  Prediction: a typed value or count on a `chooses_set` step shows the value and stays on that step until the answer; Start over
  does the same when such a step holds a value. Otherwise as today. `run.ts`'s `nextEmpty` honours `late`.
- **A4 (L5)** One private function chooses the set and rebuilds; it is called at the start of `advance` (every action, reading
  and wake) and again after each write in `write`, `answer_count` and `start_over`. A guide edited in Settings shows at the next
  action. `mt1_c7d` is a declared re-derivation (E50 note on MC-MT7).
- **A5 (L6)** The snapshot's `rule_id`, steps and position come from the same rebuild. The run may keep the last guide and
  `rule_id` only to compare and to show; the choice is always read again.
- **A6 (L7)** `drawings_rev` rises once per handled input when the effective guide (dimensions, views, lines), the step order or
  `rule_id` differs from the last built. Not on the first build, not on Continue without a change, not twice for one input.
- **A7 (L8)** The quick second press: any rebuild during `reviewing` compares the target before and after, by key and entry. If
  `ready(p)` and p leaves the list, the same 500 ms hold applies. Target none → the pause runs on, row 7. Unknown count →
  `asking_count`, row 5. The 500 ms run from the reading's `received_at` for its own write, else from the clock at the rebuild. At
  exactly 500 the press counts. An ignored press does not extend it.
- **A8 (L9)** The run keeps `steps_changed_until`. Row 10 gives the notice only while it is set and not passed; choosing a row or
  Start over clears it. `decide` gets a `StepsChanged` outcome; `decide` is added to Core mechanisms (its table test exists).
- **A9 (L10)** C5 pinned: Depth is empty and stays next, so Width stays current and `reviewing`. **C7(b):** everything else filled
  and the added step is next → `ready` on it, held 500 ms.
- **A10 (L11)** Phone bodies take `key: Option<String>`; absent → `StepGone`. C4's index-only case is phone only. `wire.rs`
  `error_code` gains the row (409); `PropertiesPage.tsx` `refusalText` gains a sentence.
- **A11 (L12)** Order of refusals: `run_changed`, `invalid_number`, (Properties page) `invalid_value`, `step_gone`, then
  unavailable or no count asked → `invalid_value`.
- **A12 (L13)** Current step gone: start just after the nearest earlier step still listed (top if none).
- **A13 (L14)** At Done, an outside change that adds a step: the run stays at Done and the row shows as not measured. After a
  **reading** that adds the only empty step, A7 moves there.
- **A14 (L15)** A count that chooses the set: write, rebuild; own step still listed → its first missing entry; gone → A12.
  **C3(b).**
- **A15 (L16)** Start over forgets only the listed keys' count answers and clears every late mark: clear, rebuild, then the first
  empty step of the new list.
- **A16 (L17)** `Position` and `LastWrite` become `{ key, entry, … }` without `step`; the core `next_empty` test helper changes.
- **A17 (L18)** Only `next_empty` has a mirror in `run.ts`; the screens never compute the list.
- **A18 (L19)** Two definitions of one key in the effective guide: the first in effective order (the Original's) counts; the
  step's drawing is the first line of either. C1: the other set adds Width before the Original does; assert `dimension_id` is
  the Original's.
- **A19 (L20–L22) Delegated:** an unavailable condition dimension is placed by its key and is never current; how
  `measuring_fields` gets the form and guides (bound: "available" is one function taken out of `step_views`, for DS12); the text
  of `StepGone` near "The list changed — choose the row again".
- **Criteria additions.** C5(b): a property write on the Properties page that changes the set. C8: the undo raises `drawings_rev`
  once more and does not move the run.
- **Re-derivations corrected:** files that address steps by number: `mt1_run`, `mt1_writes`, `mt1_settings`, `mt3_phone`,
  `mtc1_corrections`, `mtc2_start_over`, `mt1a_activity` (not CR34). `mt1_c13e` changes only its address. Check
  `cr32_query_plans`: one read per rebuild.
