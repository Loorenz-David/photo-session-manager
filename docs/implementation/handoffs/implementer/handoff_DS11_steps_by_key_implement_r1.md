---
plan: DS11_steps_by_key
role: implement
round: 1
state: DONE
date: 2026-12-25
actor: codex
---

# DS11_steps_by_key implement r1 handoff

The prompt names the actor `codex`; this session was run by Claude Opus 5.6.

## What was built

- **The measurements the sets depend on come first.** If a set asks for the width, Width is the first row. The other rows
  follow in the guide's order. A measurement a set asks for keeps its row even when the set in use leaves it out; it then
  has no line on the drawing.
- **The list follows the values.** After every value (tape, typed, the product form, the phone, an undo) the set in use is
  chosen again, and the rows, their order and the drawing change together. Hidden rows keep their values.
- **A row that appears above the place you have reached is visited at the end.** A row you skipped on purpose is not.
- **A quick second press is not written into the wrong row.** When a value changes which row is next, a press within half a
  second writes nothing and the screen says "The list changed — press again". When the next row stays the same, a quick
  second press works as before.
- **Every message names the field, not the row number.** A row that has just gone, or a phone page opened before the update,
  gets "The list changed — choose the row again" and nothing is written.
- **Start over** clears the rows listed at that moment, as one undo step. A value the set in use hides stays.
- On the Mac and the phone a typed value still shows at once. If it may change the list, the screen stays on that row until
  the app has the new list. The look is unchanged.

## Tests → criterion rows

Rust: `crates/testkit/tests/suite/tape/ds11_steps.rs` (15 tests; real runtime, fake tape, manual clock, real phone server).

| Row | Tests |
|---|---|
| C1 | `ds11_c1_one_step_per_field_also_for_a_condition_the_set_in_use_leaves_out` |
| C2 | `ds11_c2_what_the_sets_depend_on_comes_first_in_the_guides_order` |
| C3 | `ds11_c3a_actions_name_their_field_and_a_kept_count_stays_with_it`; C3(b) `ds11_c3b_a_count_that_leaves_its_own_step_out_goes_on_from_its_place`, `ds11_c3b_a_count_that_keeps_its_step_opens_the_first_missing_entry` |
| C4 | `ds11_c4_a_field_that_is_not_listed_is_refused_and_nothing_is_written`; phone screen `ds11_c4_a_tapped_row_that_is_gone_is_said_and_the_list_is_read_again`; Mac screen `ds11_c4_a_text_being_typed_never_carries_over_to_another_field_in_the_same_row` |
| C5 | `ds11_c5a_a_reading_changes_the_list_the_rule_and_the_drawings_together`; C5(b) `ds11_c5b_a_property_that_changes_the_set_shows_on_the_properties_page`; Mac screen (A3) two `ds11_c5a_…` tests in `ds11_mac_steps.test.tsx` |
| C6 | `ds11_c6a_a_step_that_joined_above_is_visited_last_and_a_skipped_one_is_not`; C6(b) `ds11_c6b_a_step_still_ahead_that_moves_above_is_visited`; `ds11_c6c_when_the_current_step_leaves_the_run_goes_on_from_its_place` |
| C7 | `ds11_c7a_a_quick_press_right_after_the_list_changed_writes_nothing`; C7(b) `ds11_c7b_an_added_step_that_is_the_only_one_left_waits_half_a_second_too`; `ds11_c7c_with_the_same_next_step_a_quick_second_press_is_used` |
| C8 | `ds11_c8_start_over_clears_what_is_listed_as_one_step` |

Core mechanism unit tests: in `mechanisms/measuring.rs` three new ones (`measuring_fields_are_…`, `ordered_steps_put_…`,
`next_empty_reaches_late_steps_last_and_skipped_ones_never`) and `steps_changed` rows in the `decide` table; the `run.ts`
mirror and prediction in `lib/measuring/__tests__/ds11_run.test.ts` (7 tests).

C3's and C4's "command" side is driven through `MeasuringRuntime`, which the Tauri commands call directly;
`mt_tests.rs` covers the command layer itself.

## Assumptions

1. The list is built when the run opens, also on the Properties page, so C5(b) has something to compare with.
2. At Done, and on a step reached as a late one, the whole list counts as passed: any step that joins then is late.
3. Continue clears every late mark (the run starts from the top again).
4. Typing on the current step is a measurement, not a hand choice; typing on another step is.
5. The 500 ms hold also applies when the current step leaves the list while its count is being asked, and when a value written
   outside the run during the pause changes the next target.
6. A guide saved in Settings raises `drawings_rev` as before and changes the list at the next action (A4 literally).
7. A phone message without a `key` is handled as an empty key, so `run_changed` and `invalid_number` still come first (A11).

## Deviations

- **Outside the plan's file list** (tests that address a step or move a `Position`): `sheet/ds6_start.rs`,
  `tape/ucf_opens.rs`, `tape/ucf_drawings.rs`.
- **`AppEvent::MeasuringChanged` holds a boxed snapshot.** Keys made the snapshot larger and clippy's `large_enum_variant`
  failed. The message on the wire is the same; four test files read the boxed value.
- **A refused action now still sends the list when something moved.** Before, a refusal after a passed pause could move the run
  without telling the screens.
- **Re-derived outcomes:** `mt1_c7d` and `mt1_c10e`, both declared in the plan's Review log. `mt1_c10e` is **not** in the plan's
  list of expected re-derivations: please check it.
- **A field deleted from the shop during a run keeps the name the run knew** (small addition; otherwise the notice would show
  the field's key instead of its label).

## Files changed

Production (Rust): `crates/core/src/{error.rs, events.rs, domain/measuring.rs, mechanisms/measuring.rs,
services/measuring.rs}`, `crates/integrations/src/{kept.rs, measuring/mod.rs, phone/measuring.rs, phone/wire.rs}`,
`apps/desktop/src-tauri/src/{lib.rs, commands/measuring.rs}`.

Production (TypeScript, under `apps/desktop/src/`): `services/{bindings.ts (generated), measuring.ts}`,
`lib/measuring/{run.ts, useRunLane.ts, words.ts}`, `features/measuring/{runAction.ts, DimensionsStep.tsx, StepCard.tsx,
CountQuestion.tsx}`, `phone/api.ts`, `phone/components/PropertiesPage.tsx`,
`phone/components/measuring/{PhoneDimensions.tsx, PhoneCard.tsx}`.

Tests, new: `crates/testkit/tests/suite/tape/ds11_steps.rs`,
`apps/desktop/src/lib/measuring/__tests__/ds11_run.test.ts`,
`apps/desktop/src/features/measuring/__tests__/ds11_mac_steps.test.tsx`,
`apps/desktop/src/phone/__tests__/ds11_phone_steps.test.tsx`.

Tests, changed: `crates/testkit/tests/suite/tape/{mod, mt1_run, mt1_writes, mt1_settings, mt3_phone, mtc1_corrections,
mtc2_start_over, ucf_opens, ucf_drawings}.rs`, `crates/testkit/tests/suite/manager/mt1a_activity.rs`,
`crates/testkit/tests/suite/sheet/ds6_start.rs`, `apps/desktop/src-tauri/src/mt_tests.rs`,
`apps/desktop/src/features/measuring/__tests__/{fixtures.ts, mt2_dimensions, mt2_drawing, mt2_popup, mtc2_dimensions,
mtc2_drawing, mtc3_mac_lane, ucf_drawings_rev}`, `apps/desktop/src/phone/__tests__/{mt4_dimensions, mtc3_drawing, mtc3_phone,
ucf_drawings_rev}`.

Documents: `docs/guide/{02_architecture, 03_rules_and_principles, 04_change_impact}.md`, the plan (Tracker line and Review log
only), this handoff. No mutation probes (project process), no other tool state.

## Checkpoint SHA

`35d93c2b29988c0d1987ee63e45f6ce515b0e1ad` (all 57 paths). A second checkpoint commit changes only this file and the plan's
Tracker line: two test counts were wrong by one (amending is not allowed).

## Stamp

- `npm run build`: passed.
- `cargo test --workspace --no-fail-fast`: **5 464 passed, 103 failed**. All 103 are in the modules the prompt names as known
  ("Bad file descriptor"): `p45` 4, `p46` 24, `p48` 30, `p49` 1, `p50` 15, `p51b` 4, `p53` 1, `p54` 6, `p55` 2, `p57` 6,
  `p60` 5, `p63` 2, `ucn_settings_log` 3. Each of these 13 modules, run alone directly after, passed completely.
- This run took longer than the tool's 10-minute foreground limit, so **the tool moved it to the background by itself** and I
  waited for it there. It ran once, with no other cargo command beside it.
- `cargo clippy --workspace --all-targets -- -D warnings`: failed once (`large_enum_variant`, above); passed after the fix.
- `cargo fmt --all -- --check`, `npm run typecheck`: passed. `npm test`: 394 files, **2 700 passed**.
- **After the workspace run** I changed two things: the boxed event, and one more C3(b) test. Run again after the boxed event:
  `tape::` 188 passed, `psm-desktop mt_tests` 6 passed. After the test was added: `tape::ds11_steps::` 15 passed, clippy and fmt
  passed. The whole workspace was not run a second time.

## Manual try-out

4 minutes; dev app with the dev tape, or by typing. Not done in this session.

1. An item type with a set for "Width greater than 180 cm". Open measuring: Width comes first.
2. Type 182: the list and the drawing change on the spot. Type 170: they change back.
3. Use the phone at the same time: it shows the same list.

⚠ OWNER DECISIONS REQUIRED (0): none.
