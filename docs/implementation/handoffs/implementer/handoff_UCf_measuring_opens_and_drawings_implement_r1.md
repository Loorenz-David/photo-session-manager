---
plan: UCf_measuring_opens_and_drawings
role: implement
round: 1
state: DONE
date: 2026-12-16
actor: claude-opus-5.5 (runner fallback; U1 written by codex gpt-6-sol before Codex ran out of usage)
---
# Handoff — UCf_measuring_opens_and_drawings, implement r1

## What was built
- **Measuring opens on Dimensions when the item's set fields are filled.** An AI suggestion counts at any confidence.
  An invalid stored value counts as empty. The count fields never send the run to Properties. A blank item type, or an
  empty set field, still opens Properties. Only arming decides the page: a phone joining, or a field filled while the
  run sits on Properties, keeps the page until Continue (`property_filled`, `properties::needs_properties`,
  `MeasureCtx.needs_properties`).
- **Each view shows the item's own drawing.** That covers any approval state, but not a removed or failed drawing, or
  one still being drawn. Its lines are drawn where they are placed, and a parts line is shown as one line from its
  first part's start to its last part's end. Otherwise the view shows its example, exactly as before. Views can mix
  sources. The phone serves the same file through `view_drawing` when the sha matches the view's current drawing, else
  404 (`AppHandles::measuring_drawings`, phone `view_drawing`).
- **Drawings refresh inside an open run.** `RunView.drawings_rev` goes up by 1 on any of these:
  - `IllustrationsChanged` for the run's session;
  - any `GuideExampleChanged`;
  - any `GuideSaved`. This is a new internal event, raised whenever the illustrator is told a guide was saved, and it
    is not forwarded to the window.

  Each bump emits one whole snapshot. Both screens key their drawings read by `(run_id, rule_id, drawings_rev)` and
  keep the previous drawing until the new one has loaded.
- **Run ids never repeat after a restart.** The first id is `max(1, seed_ms) × 1000`, then +1 per run.
- Bindings regenerated (`MeasuringRunDto.drawings_rev`). Guide rows written in `01_product.md`, `02_architecture.md`
  and `04_change_impact.md`.

## Tests → criterion rows
| Row | Test |
|---|---|
| C1(a) | `crates/core/src/mechanisms/measuring.rs` `ucf_c1a_nonempty_values_are_filled` |
| C1(b) | same file `ucf_c1b_absent_and_empty_values_are_not_filled` |
| C1(c) | same file `ucf_c1c_ai_suggestion_counts_but_invalid_value_does_not` |
| C2(a) | `tape/ucf_opens.rs` `ucf_c2a_filled_set_fields_open_dimensions` |
| C2(b) | `ucf_c2b_empty_set_field_opens_properties` |
| C2(c) | `ucf_c2c_an_untyped_item_opens_properties` |
| C2(d) | `ucf_c2d_count_field_does_not_force_properties_or_change_on_join` |
| C2(e) | `ucf_c2e_filling_while_open_waits_for_continue` |
| C3(a) | `tape/ucf_drawings.rs` `ucf_c3a_item_drawing_is_read_with_its_lines` |
| C3(b) | `ucf_c3b_an_unillustrated_view_uses_its_example` |
| C3(c) | `ucf_c3c_removed_failed_or_undrawn_item_drawing_falls_back` |
| C3(d) | `ucf_c3d_parts_line_uses_outer_ends_only_when_all_parts_are_placed` |
| C3(e) | `ucf_c3e_reading_drawings_is_stable_and_does_not_write` |
| C4(a) | `ucf_c4a_phone_serves_the_item_drawing_listed_by_drawings` |
| C4(b) | `ucf_c4b_phone_refuses_the_replaced_example_sha` |
| C4(c) | `ucf_c4c_phone_serves_the_other_views_example` |
| C4(d) | `ucf_c4d_mac_drawings_command_reads_the_item_drawing` |
| C5(a) | `tape/ucf_drawings.rs` `ucf_c5a_illustration_change_refreshes_its_open_run` |
| C5(b) | `ucf_c5b_other_sessions_illustration_does_not_refresh` |
| C5(c) | `ucf_c5c_example_and_guide_changes_each_refresh` |
| C5(d) | `ucf_c5d_no_open_run_emits_no_drawing_change` |
| C5(e) | `ucf_c5e_guide_saved_emits_one_internal_event` |
| C6(a) | `tape/ucf_opens.rs` `ucf_c6a_run_id_uses_the_clock_seed` |
| C6(b) | `ucf_c6b_restarted_services_use_different_clock_seeds` |
| C6(c) | `ucf_c6c_one_service_assigns_consecutive_ids_even_with_zero_seed` |
| C7(a) | `apps/desktop/src/features/measuring/__tests__/ucf_drawings_rev.test.tsx` `ucf_c7a_…` |
| C7(b) | same file `ucf_c7b_…` |
| C7(c) | same file `ucf_c7c_…` |
| C8(a) | `apps/desktop/src/phone/__tests__/ucf_drawings_rev.test.tsx` `ucf_c8a_…` |
| C8(b) | same file `ucf_c8b_…` |

**Strengthened during verification (U1 rows written by the earlier session):**
- **C3(a):** the fixture's item drawing was a blank page with no outline. `points_get` therefore left every line
  unplaced, and the test compared `None` with `None`. The drawing now has an outline, both Front lines are placed by
  hand, and the test asserts their exact fractions and dimension ids.
- **C3(c):** the test now asserts the example's path and sha. Before, it checked only width and height, and the item
  drawing had the same size. It also covers "waiting, no drawing row" (`state='drawing', drawing_id=NULL`).
- **C4(a):** asserts that the listed sha is not the example's.
- **C4(d):** follows the command body (the open run's session → `measuring_drawings`).

## Assumptions
1. `needs_properties` answers true (open on Properties) when its read fails, for example no item or a store error.
   Properties is the page where the person can fix the item.
2. Both screens keep the previous drawing while the new key loads, using `placeholderData: keepPreviousData`. This was
   the plan's delegated choice.
3. `MeasuringRunDto.drawings_rev` carries `#[serde(default)]`, like `RunView.drawings_rev`, so its Deserialize binding
   is optional.
4. `01_product.md` had no measuring row to edit, so one vocabulary row, "Measuring run", was added.
5. C3(c)'s "waiting with no drawing row" is seeded as an illustration in state `drawing` with no `drawing_id`, which is
   what `points_get` refuses.

## Deviations
**Declared re-derivations** (old → new outcome):
- `mt1_run.rs` `mt1_c5a`: `run_id == 1` → `== max(1, seed_ms) × 1000`.
- `mt1_run.rs` `mt1_c5b`: `run_id == 1` → `== max(1, seed_ms) × 1000`.
- `mt1_run.rs` `mt1_c5f`: ids 1 and 2 → `seed` and `seed + 1`.
- `mt1_settings.rs` `mt1_c19d`: `done(1)` → `done(<the opened run's id>)`.
- `mt1_settings.rs` `mt1_c18a`: first snapshot `Properties`, 7 snapshots → `Dimensions`, 6 snapshots (Continue is a
  no-op). Every snapshot is still whole, with `rev` strictly increasing.
- The window and phone fixtures gain `drawings_rev: 0`.

**One undeclared re-derivation**, the same kind as `mt1_c5f`:
- `mt1_run.rs` `mt1_c6f_an_old_run_id_cannot_type_into_the_new_run`: `open(..) == 2` → `== old + 1`. The test
  hard-coded a run id. Its point, that an old id is refused, is unchanged.

**History:** U1 was committed (`3d1ac13d`) before it was verified. The strengthened U1 tests therefore land in the U2
checkpoint; no history was rewritten.

**Stayed green unchanged:** every `tape::mtc1_*` row, every `tape::mt3_phone` row, every `illustrator::*` row and
`cr30_read_guard.test.ts`.

## Files changed
**Write perimeter, U1 (`3d1ac13d`):**
- `crates/core/src/mechanisms/measuring.rs`
- `crates/core/src/services/measuring.rs`
- `crates/integrations/src/lib.rs`
- `crates/integrations/src/measuring/mod.rs`
- `crates/integrations/src/measuring/properties.rs`
- `crates/integrations/src/phone/measuring.rs`
- `crates/testkit/tests/suite/tape/mod.rs`
- `crates/testkit/tests/suite/tape/mt1_settings.rs`
- `crates/testkit/tests/suite/tape/ucf_drawings.rs` (new)
- `crates/testkit/tests/suite/tape/ucf_opens.rs` (new)

**Write perimeter, U2 (`5d1f35d1`):**
- Core: `crates/core/src/domain/measuring.rs`, `crates/core/src/events.rs`, `crates/core/src/services/measuring.rs`
- Integrations and research: `crates/integrations/src/measuring/mod.rs`,
  `crates/integrations/src/measuring/properties.rs`, `crates/research/src/illustrator/trigger.rs`
- Tauri: `apps/desktop/src-tauri/src/commands/measuring.rs`, `apps/desktop/src-tauri/src/lib.rs`
- Window: `apps/desktop/src/features/measuring/StepDrawing.tsx`, `apps/desktop/src/lib/query/keys.ts`,
  `apps/desktop/src/lib/query/reads.ts`
- Phone: `apps/desktop/src/phone/components/measuring/PhoneDimensions.tsx`,
  `apps/desktop/src/phone/components/measuring/PhoneDrawing.tsx`, `apps/desktop/src/phone/query.ts`
- Bindings (regenerated): `apps/desktop/src/services/bindings.ts`
- UI fixtures and tests: `apps/desktop/src/features/measuring/__tests__/fixtures.ts`,
  `apps/desktop/src/features/measuring/__tests__/ucf_drawings_rev.test.tsx` (new),
  `apps/desktop/src/phone/__tests__/mt4_helpers.ts`, `apps/desktop/src/phone/__tests__/ucf_drawings_rev.test.tsx`
  (new)
- Rust tests: `crates/testkit/tests/suite/tape/mt1_run.rs`, `mt1_settings.rs`, `ucf_drawings.rs`, `ucf_opens.rs`
- Guide: `docs/guide/01_product.md`, `docs/guide/02_architecture.md`, `docs/guide/04_change_impact.md`
- Plan: `docs/implementation/plans/UCf_measuring_opens_and_drawings.md` (Tracker line and Review log only)

**Not committed by me:** this handoff (the runner commits it).

No archgraph and no mutation probes (flow.md §4).

## Checkpoint SHA
1. U1: `3d1ac13d` (Codex).
2. U2, with the U1 test strengthening: `5d1f35d1`.

## Stamp
Unit commands, run once each:
- `cargo test -p psm-core mechanisms::measuring`: 8 passed.
- `cargo test -p psm-testkit --test suite -- tape::`: 157 passed.
- `-- illustrator::`: 144 passed.
- `cargo test -p psm-desktop --lib`: 164 passed.
- `npx vitest run src/features/measuring src/phone`: 578 passed.
- `npm run typecheck`: ok.

Closing gate, once, one command after the other:
1. `cd apps/desktop && npm run build`: ok.
2. `cargo test --workspace --no-fail-fast`, run as two commands so each stays under the 10-minute command limit.
   `--exclude psm-testkit`: all ok. `-p psm-testkit`: 2759 of 2762 passed. The 3 failures are timing flakes outside
   this milestone, and all pass when re-run alone:
   - `manager::mg7_row::mg7_c6a_publish_never_waits_on_manager` (a time ratio under load);
   - `p29_master_and_output_render::c8b_…` (`NotFound("job-2")`);
   - `p50_camera_settings_and_support::c6b_…` (a count of 1 vs 2).
3. `cargo clippy --workspace --all-targets -- -D warnings`: ok, after a type alias in `ucf_drawings.rs`.
4. `cargo fmt --all -- --check`: ok, after formatting two of this milestone's files.
5. `npm run typecheck`: ok.
6. `npm test`: 332 files, 2354 tests passed.

After those two fixes, `tape::ucf_` was re-run: 22 passed.

## Manual try-out
In this worktree, start the app on scratch data:
`cd apps/desktop && PSM_DATA_DIR=$HOME/psm-uc-review-dev PSM_DEV_TAPE=1 npm run tauri -- dev`. Use an item type that
has views and lines set up and a rule on two fields.
1. Open an item whose two rule fields are filled, one of them an unchecked AI suggestion, and choose Measure. The page
   opens on Dimensions.
2. Empty one rule field and Measure again. It opens on Properties. Fill the field and press Continue.
3. On an item with a drawing (approved or not), Measure. Each view shows the item's own drawing with its lines; a view
   without a drawing shows the example.
4. With the measuring page open, redraw the item's drawing or move a line in Settings › Views. The page updates by
   itself within a moment. Repeat with the phone's measuring page open.
5. Quit and restart the app, then Measure on another item. That item's drawings show, never the previous item's.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
