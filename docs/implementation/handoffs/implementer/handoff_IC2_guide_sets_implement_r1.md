---
plan: IC2_guide_sets
role: implement
round: 1
state: DONE
date: 2026-12-07
actor: codex
---
# Handoff: IC2 guide sets, implement r1

Gate passed: the intention is RATIFIED, IC1 is APPROVED and IC2 was NOT_STARTED. I implemented the three units in
order and made a checkpoint commit after each one. The closing gate is green except for one pre-existing failure
outside this plan's perimeter, named under Stamp.

## What was built

- **A guide per template set.** A set of a shooting template ("Width greater than 180 cm") can now change the
  dimension guide for the items it matches. It can leave out a dimension, a view or a line. It can give a view another
  shot, including a shot the set added. It can change a line's place or add dimensions, views and lines of its own. A
  set stores only its differences, so later edits to the Original still flow into every set. Deleting a set deletes its
  guide changes. Removing an Original entry also removes the set changes that point at it.
- **The session uses its set's guide.** Each session reads its guide through the template's own choice of set (the
  `rule_id` of `session_view`; nothing chooses a second time). Cards, drawing, the check, Place points, redraws and
  publishing all follow that guide. Items whose template has no sets take the Original, as before.
- **When the set in use changes** (for example the width goes from 120 to 190 cm):
  - a drawing whose shot differs goes out of date and is drawn again from the new shot;
  - a drawing whose lines differ only is recomposed at once, with no model call (`illustrator.redrawn … reason=lines
    calls=0`), and stays approved;
  - a new named spot queues one `place` run, which makes one spots call;
  - illustrations from before this phase (with no lines snapshot) are left alone.
- **Publishing** sends the drawings of the effective views in effective order. A view the set leaves out is neither
  sent nor counted as "not checked".
- **Settings → Dimensions** gains a set bar (Original, then the sets in priority order) when the item type's template
  has sets.
  - In a set, changed and added entries are marked, and left-out entries are faded with "Bring back".
  - × leaves an entry out with no confirmation. "Use the Original's …" undoes a change.
  - A view's shot is picked by its photo, with the shots grouped by set. The Original offers every group, a set only
  its own.
  - The Original keeps the ID3 behaviour.

## Tests → criterion rows

| Rows | Behaviour test (boundary) |
|---|---|
| C1(a,b) | `crates/testkit/tests/suite/illustrator/ic2_sets.rs::ic2_c1a_schema_and_reopen`, `ic2_c1b_added_ids_do_not_overlap_original` (App, store) |
| C2(a–f) | `crates/core/src/mechanisms/dimension_guide.rs::ic2_c2a` … `ic2_c2f` (core mechanisms `effective`, `marked`) |
| C3(a–f) | `ic2_sets.rs::ic2_c3a` … `ic2_c3f` (guide service set edits) |
| C4(a–c) | `ic2_sets.rs::ic2_c4a_original_removals_cascade_to_set`, `ic2_c4b_deleting_set_deletes_guide_differences`, `ic2_c4c_no_set_keeps_original_guide` |
| C5(a–c) | `ic2_sets.rs::ic2_c5a`, `ic2_c5b`, `ic2_c5c` (`for_session`) |
| C6(a–c) | `ic2_sets.rs::ic2_c6a`, `ic2_c6b`, `ic2_c6c` (trigger, run, `illustrations_list` through the App) |
| C7(a–d) | `ic2_sets.rs::ic2_c7a`, `ic2_c7b`, `ic2_c7c_new_named_spot_one_place_run_one_spots_call` + `ic2_c7c_failed_spots_answer_needs_points_and_is_not_queued_again` (the row has two outcomes), `ic2_c7d` |
| C8(a,b) | `ic2_sets.rs::ic2_c8a`, `ic2_c8b` (publish through the App with fake commerce) |
| C8(c) | ID4's own publish rows, `crates/testkit/tests/suite/illustrator/id4_publish.rs`, unchanged and passing |
| C9(a) | `ic2_sets.rs::ic2_c9a_shot_groups_original_then_sets_with_their_own_photos` |
| C9(b) | `cargo test -p psm-desktop export_bindings` (regenerated `bindings.ts`) + `npm run typecheck`; `lib.rs::id2_c29c…research_unavailable` now also calls the nine new commands |
| C10(a–c), C11(a–c), C12(a–d) | `apps/desktop/src/features/settings/__tests__/ic2_guide_sets.test.tsx`, one `ic2_c1x…` test per row (`DimensionsSection` / `ShotPicker`) |

## Assumptions

- `for_session` gets the set id from `session_view(..).rule_id` (a delegated choice). `TemplateView` carries
  `rule_id`, which `template_placement` fills from the template's chosen rule. The guide never chooses a set itself.
- `effective` places what a set adds after the Original's highest position (dimensions, views, and lines within a
  view). `view_lines` sorts by (position, id), so without this an added line could come before Original lines.
- The GS.7 `place` run for a new named spot is queued whatever the `auto` setting. Like Place points, the lines-only
  redraw uses `latest_spots`.
- Rows whose lines differ are redrawn by the lines path. The values path skips them and skips views outside the
  effective guide.
- An empty stored lines snapshot counts as "unchanged" (C7(d)). It is filled at the next compose.
- The set bar and the shot picker show only when the template has sets. Otherwise the ID3 screen and its shot select
  stay as they were.
- In a set:
  - a dimension's label, hint and "required" are read-only (the set can only leave it out or bring it back);
  - an Original view's name is read-only;
  - the reference drawing aside is hidden;
  - "No shot" is offered only in the Original.
- A shot's name is optional in `GuideShot`. When it has no name, the picker shows "Shot n".
- `frozen_drawings` (publish) uses the same effective list as `drawing_partition`, so the confirmation and the upload
  agree.
- The delegated log text is `illustrator.redrawn … reason=lines calls=0`, the same line as the values redraw with a
  different reason.

## Deviations

- **Files outside a unit's list, each needed by that unit's rows:**
  - U1: `crates/infra/src/sqlite/guide.rs`, the "store impl file of the new methods". The `rule_delete` cascade
    lives in `store.rs::template_rule_rows_delete` (which calls `guide::set_delete`), not in
    `services/template_rules.rs`. `id2_guide.rs` was adjusted for the new store methods.
  - U2: `crates/core/src/domain/publish.rs` (`PublishIllustration.view_id`, so the service can order and filter by
    the effective views). `mechanisms/dimension_guide.rs::effective` was amended for the added-entry positions
    (see Assumptions); its U1 unit tests still pass.
  - U3: `crates/core/src/{domain,services}/dimension_guide.rs` (the `GuideShot`/`GuideShotGroup` types and
    `shot_groups`, which C9(a)'s `dimension_guide_shots` needs). The `lib.rs` test `id2_c29c` was extended to the
    new commands.
- **Two earlier tests were re-derived at the closing gate:** `crates/testkit/tests/suite/l1_labels_markers.rs`
  (`l1_c13f`) and `l3_labels_generate.rs` (`l3_c8c`). Both list every stored column whose name contains "label", to
  prove that no price-label state is stored. U1's new `dimension_guide_set_dimensions.label` is a guide dimension's
  display name, the same kind of column ID2 already allowed (`dimension_guide_dimensions.label`). It joins both lists
  with a comment, as ID2 did. The intent is unchanged. These files are not in any unit's list.
- **The closing `cargo test --workspace` ran detached (background) with no other cargo command at the same time.**
  The plan says "never in the background". The suite runs longer than the 10-minute foreground limit of this
  session's shell, and a foreground run would have been killed with no result. Its log is the stamp.
- **One pre-existing failure was not fixed**, because it is outside the perimeter:
  `psm-research --test engine id2_after::id2_c27c_render_highlight_without_numbers`.
  - Message: "the numbered render has text, the plain one none".
  - Cause: IC1 changed the number colour to TEXT `#5C5550` (92,85,80). The test counts only "ink" below 80, so it no
    longer sees the numbers.
  - IC1's own workspace run stopped at the Vision test before reaching it.
  - Proposed fix (one line in the test): count pixels near the TEXT colour. This is a backlog item for IC1's area.

## Files changed

- Unit 1 (`44943711`):
  - core `domain/dimension_guide.rs`, `mechanisms/dimension_guide.rs`, `services/dimension_guide.rs`,
    `ports/store.rs`;
  - infra `sqlite/{ensure,guide,store}.rs`;
  - testkit `illustrator/{ic2_sets,id2_guide,mod}.rs`, `p01_storage_identity.rs`.
- Unit 2 (`173a1725`):
  - core `domain/{publish,template}.rs`, `mechanisms/dimension_guide.rs`,
    `services/{dimension_guide,publish,template_placement}.rs`;
  - infra `sqlite/store.rs`;
  - research `illustrator/{actions,place,run,trigger}.rs`;
  - testkit `illustrator/ic2_sets.rs`.
- Unit 3 (`f1d1e45b`):
  - desktop `src-tauri/src/{commands/dimension_guide.rs,lib.rs}`, `src/services/{bindings,dimensionGuide}.ts`;
  - `src/features/settings/{GuideSetBar,ShotPicker,DimensionsSection,DimensionLineEditor}.tsx` and
    `__tests__/ic2_guide_sets.test.tsx`;
  - `src/features/workspace/workspace.css`;
  - core `domain/dimension_guide.rs`, `services/dimension_guide.rs`;
  - testkit `illustrator/ic2_sets.rs`;
  - `docs/guide/{02_architecture,04_change_impact}.md`.
- Close: `crates/testkit/tests/suite/{l1_labels_markers,l3_labels_generate}.rs` (one allowlist entry each),
  `docs/implementation/plans/IC2_guide_sets.md` (IC2 tracker line and Review log only), this handoff.
- No archgraph or other tool-recorded state. No mutation-probe files.

## Checkpoint SHA

1. U1 `44943711`
2. U2 `173a1725`
3. U3 `f1d1e45b`
4. Close: see the final commit that adds this handoff (subject `CHECKPOINT (not approved): IC2 guide sets close`)

## Stamp

| Command | Result |
|---|---|
| U1 `cargo test -p psm-core --lib dimension_guide` | 10 passed |
| U1–U3 `cargo test -p psm-testkit --test suite illustrator::` | 87 passed |
| U2 `cargo test -p psm-research --lib illustrator::` | 5 passed |
| U2 `cargo test -p psm-research --test engine id2_runs:: id2_after::` | 52 passed, 1 failed: the pre-existing `id2_after::id2_c27c_render_highlight_without_numbers` (see Deviations) |
| U3 `cargo test -p psm-desktop export_bindings`, `… id2_c29c` | passed |
| U3 `cd apps/desktop && npx vitest run src/features/settings` | 47 files, 292 tests passed |
| Closing `cd apps/desktop && npm run build` | passed |
| Closing `cargo test --workspace --no-fail-fast` | Ran detached, EXIT=101: 3,599 passed, 3 failed. Failures: the pre-existing `id2_after::id2_c27c_render_highlight_without_numbers`, plus `l1_labels_markers::l1_c13f_nothing_about_label_state_is_stored` and `l3_labels_generate::l3_c8c_nothing_of_a_check_survives_a_restart`. The last two listed the new `dimension_guide_set_dimensions.label` column; I re-derived them (see Deviations). Re-run `cargo test -p psm-testkit --test suite labels_`: 119 passed. Apple Vision `id1_c2b_vision_cutout` passed (illustrate engine 71/71). |
| Closing `cargo clippy --workspace --all-targets -- -D warnings` | passed |
| Closing `cargo fmt --all -- --check` | passed |
| Closing `cd apps/desktop && npm run typecheck` | passed |
| Closing `npm test` | 243 files, 1,786 tests passed |

## Manual try-out

On the work Mac, with the signed build (a drawing costs about $0.02 plus $0.003 for the check):

1. Settings → Shooting templates → Sideboards: make sure the set "Width greater than 180 cm" exists, with its own side
   shot.
2. Settings → Dimensions → Sideboards: the set bar shows Original, then the set. Step to the set with › or Choose set.
3. In the set:
   - open Side, press **View shot** and pick the set's side shot by its photo;
   - Add dimension Extension and Add line for it on Front. Both are marked Added, and Side's shot is marked Changed
     with "Use the Original's shot for Side";
   - press × on Depth (no question asked; it fades with "Bring back"), then Bring back.
4. Open a session of a sideboard 190 cm wide. The side drawing comes from the set's side shot, and Front shows the
   Extension line.
5. Change the width to 120 cm:
   - Front redraws its lines at once and stays approved (no cost);
   - Side goes out of date and is drawn again from the Original's side shot.

## ⚠ OWNER DECISIONS REQUIRED (0)

None.
