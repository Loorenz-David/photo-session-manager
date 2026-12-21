---
plan: NE19_chart_card
role: implement
round: 1
state: DONE
date: 2026-12-21
actor: opus
---
# NE19_chart_card — implement r1

Gate: intention RATIFIED; `NE17_perspective_compose` and `NE18_chart_calibration` Tracker lines read APPROVED;
NE19 was NOT_STARTED. Passed.

## What was built
- **Settings › Looks › Camera baseline** now does something. Each camera has a row: "Calibrated 21 Dec 2026 · ΔE mean
  1.4 · max 3.2", or "Not calibrated". The card has one **Calibrate from chart…** button and the note "The camera's
  colour is set here, never inside a look." With no baseline at all, the card keeps its "No camera baseline yet…" line
  and still offers the button.
- **Calibrate from chart** is a dialog in three steps:
  1. **Choose the chart photo** from the open session. Native photos can be chosen. A Capture One photo is shown
     greyed out with "Develop it natively first".
  2. **Place the corners.** The photo's preview shows the four handles from the editor's perspective tool. The
     instruction reads "Put the four corners on the chart's outer corners. Start at the brown patch (dark skin), then go
     clockwise." A second line says to use the corners of the 24 patches, not the card's edge, and that the chart should
     fill a good part of the photo. 24 small squares (the areas that are sampled) follow the handles. The arrow keys
     nudge the focused handle by 1 px, or 10 px with Shift.
  3. **Measure** shows "ΔE mean … · max …" and either "Within the target (mean ≤ 2.0, max ≤ 4.0)" or "Above the
     target". Save stays enabled either way, because the person decides. Below that, the 24 patches appear in chart
     order, each as reference | measured swatches with its ΔE to one decimal.
     - **Save as this camera's baseline** saves, closes the dialog, updates the card's row, and shows the toast
       "Baseline saved. Unpublished photos of this camera follow it."
     - **Place again** goes back to step 2.
     - Cancel or closing the dialog saves nothing.
- **Refused points.** If the four points are refused, the dialog says "Those four points do not form a usable
  rectangle", adds a hint to use a shot where the chart fills more of the frame, and stays on step 2.
- **Backend additions** (small; see Deviations). A baseline now reports when it was saved. A measurement now reports
  each patch's reference colour and its measured colour after calibration.

## Tests → criterion rows
| Row | Test (file › name) |
|---|---|
| NE19·C1(a) | `ne19_baseline_card.test.tsx` › `ne19_c1a_a_camera_without_a_measurement_reads_not_calibrated_and_one_with_reads_its_date_and_delta_e`; `ne19_c1a_no_baseline_at_all_still_offers_calibrate_from_chart` |
| NE19·C2(a) | `ne19_chart_dialog.test.tsx` › `ne19_c2a_native_photos_are_selectable_and_a_capture_one_photo_is_disabled_with_develop_it_natively_first` |
| NE19·C2(b) | › `ne19_c2b_the_24_squares_sit_in_a_4_by_6_grid_at_the_central_40_percent_of_each_cell_and_follow_the_handles` (each square's four corners against the book's bilinear 4 × 6 grid at 0.3/0.7 of the cell, before and after drags) |
| NE19·C2(c) | › `ne19_c2c_measure_sends_one_chart_measure_with_the_corners_as_fractions_in_the_placed_order_and_edition_2014` (a chart turned a quarter: the placed order is kept) |
| NE19·C3(a) | › `ne19_c3a_within_the_target_and_above_the_target_both_leave_save_enabled` (1.4/3.2 then 2.6/5.0); `ne19_c3a_a_max_over_4_alone_is_above_the_target` |
| NE19·C3(b) | › `ne19_c3b_24_swatch_pairs_in_chart_order_each_with_its_delta_e_to_one_decimal` (names in chart order, ΔE text per patch, reference then measured swatch colours) |
| NE19·C4(a) | › `ne19_c4a_save_confirms_the_token_once_closes_the_dialog_says_so_and_the_card_row_updates` |
| NE19·C4(b) | › `ne19_c4b_closing_the_dialog_or_place_again_without_saving_confirms_nothing` |
| NE19·C5(a) | › `ne19_c5a_perspective_invalid_says_the_points_do_not_form_a_usable_rectangle_and_shows_step_2_again` (the service's message differs from the UI text, so the code → text mapping is what is proven) |

Core mechanisms: none (as planned). No unit tests were added.

## Assumptions
1. **One button per card, not per camera row.** The camera comes from the chart photo's RAW, so the button works with
   zero cameras too.
2. **The edition select is hidden.** The evidence lists one edition (`'2014'`), so it is always sent (delegated choice).
3. **Swatch colours.** The result's linear sRGB values are encoded to sRGB and clamped to 0…1 (delegated choice). The
   measured swatch is the colour after calibration, the same value the ΔE is computed on.
4. **"A camera without a baseline"** in C1(a) is a `baselines_list` row with no ΔE. The read lists only cameras that
   have a revision. With no rows, the card shows its existing "No camera baseline yet…" line and the button.
5. **Date.** The Mac's medium date style (`Intl.DateTimeFormat(undefined, { dateStyle: 'medium' })`).
6. **Instruction text.** The plan's sentence is kept verbatim. A second line adds the orchestrator's notes: the corners
   are those of the 24 patches, not the card's edge, and the chart should fill a good part of the photo.
7. **Refusal text.** For `perspective_invalid`, the exact line is followed by a hint to use a shot where the chart fills
   more of the frame. This is the NE18 reviewer's note 1.
8. **The preview in step 2** is the develop view's `native_preview`, else the photo's adjusted preview. It is the
   source frame scaled, so its fractions are the source frame's. The outline turns the warning colour when
   `validatePoints` refuses the quad. Measure stays enabled, so the backend's refusal path is the one used.
9. **Row update after Save.** The confirmed baseline is written into the window's `qk.baselines()` answer. The bridge's
   `looks_changed` handler does not re-read `qk.baselines()` (it re-reads only looks), so this is done in the dialog
   rather than by editing the bridge.

## Deviations
The plan's Files list is UI-only, but two of its rows need data the NE18 commands did not return:
- **C1(a) "with its date".** `CameraBaseline` gained `created_at: Option<i64>` (`#[serde(default)]`), read from the
  existing `camera_baselines.created_at` column. `put_baseline` returns it. `BaselineDto` carries it.
  `ResolvedBaseline` (the recipe) is unchanged, so no recipe hash or render key moves.
- **C3(b) "reference | measured" swatches.** `ChartResult` and `ChartResultDto` gained `reference` and `measured`
  (24 × linear sRGB). A new `mechanisms/chart.rs::corrected` computes `M · (scale · sample)`, the same values
  `evaluate` scores.
- Bindings were regenerated (`apps/desktop/src/services/bindings.ts`, +8 lines).
- Changes the compiler required: `created_at: None` in the `CameraBaseline` literals of `services/readiness.rs`
  (test helper) and of the suite files `native/{ne1_recipes, ne6_pinning, ne13_outputs, ne14_readiness, ne18_chart}.rs`.
- `ne11_looks_list.test.tsx` (NE11·C6): the card line changed by design. The revision is no longer shown, and the
  literal gained `created_at: null`.
- Guide: `docs/guide/02_architecture.md`'s chart paragraph was updated too, besides `01_product.md`.
- Tracker actor: `opus`, not the prompt template's `codex`. This session ran on Claude Opus because the plan says
  `implementer: opus`.

## Files changed
Declared write perimeter, all in checkpoint `568e2edf`:
- UI: `apps/desktop/src/features/settings/looks/{BaselineCard.tsx, ChartDialog.tsx (new), ChartPatches.tsx (new)}`
- UI tests: `apps/desktop/src/features/settings/__tests__/{ne19_baseline_card.test.tsx (new), ne19_chart_dialog.test.tsx (new), ne11_looks_list.test.tsx}`
- Bindings: `apps/desktop/src/services/bindings.ts` (regenerated)
- Commands: `apps/desktop/src-tauri/src/commands/looks.rs`
- Core: `crates/core/src/domain/develop.rs`, `crates/core/src/mechanisms/chart.rs`, `crates/core/src/services/develop.rs`, `crates/core/src/services/readiness.rs`
- Storage: `crates/infra/src/sqlite/develop.rs`
- Suite tests: `crates/testkit/tests/suite/native/{ne1_recipes, ne6_pinning, ne13_outputs, ne14_readiness, ne18_chart}.rs`
- Docs: `docs/guide/01_product.md`, `docs/guide/02_architecture.md`, `docs/implementation/plans/NE19_chart_card.md` (Tracker line and Review log)
- This handoff (left for the runner to commit)

No archgraph state, no settings, no migrations. No mutation-probe files (flow.md: the named-mutation regime is off).

## Checkpoint SHA
`568e2edf` — CHECKPOINT (not approved): NE19_chart_card — Camera baseline card and Calibrate from chart dialog

## Stamp
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ok |
| `cargo test --workspace --no-fail-fast` | 5 183 passed, 36 failed. All 36 are the known child-process / "Bad file descriptor" kind (master plan §7.7) in `p48, p50, p51b, p54, p55, p57, p60, p63, ucn_settings_log`. The tool moved this run to the background after 600 s. |
| `cargo test -p psm-testkit --test suite -- <those 9 modules>::` (foreground) | 90 passed, 0 failed |
| `cargo clippy --workspace --all-targets -- -D warnings` | ok |
| `cargo fmt --all -- --check` | ok |
| `cd apps/desktop && npm run typecheck` | ok |
| `npm test` | 371 files, 2 544 tests passed |

During the work: `native::` and `cr32_query_plans::` gave 184 passed, and `export_bindings` ran ok.

## Manual try-out
About 6 minutes. A real ColorChecker Classic shot is needed for real figures; any chart photo proves the flow.
1. In a native session, shoot the chart under the studio light, filling about a third of the frame, without glare.
2. Go to Settings › Looks › Camera baseline and click **Calibrate from chart…**. Choose the chart photo. Capture One
   photos show "Develop it natively first".
3. Drag the four handles to the outer corners of the 24 patches. Start at the brown patch (dark skin) and go
   clockwise. The 24 small squares should sit inside the patches.
4. Click **Measure**. Read "ΔE mean" and "max" and the target line (mean ≤ 2.0, max ≤ 4.0). Compare the 24 reference
   and measured swatches.
5. Click **Save as this camera's baseline**. The card's row now reads "Calibrated <today> · ΔE mean … · max …".
   Unpublished photos of this camera re-develop with it; published ones stay as they are.
6. Settings › Capture One › readiness: "Colour from the chart" now shows the figures.
7. (NE18 projection N1) This check cannot be done from the card. **Measure** always develops the photo without a
   baseline (MC-ND16 §A.2), so measuring again repeats the same figures. Checking that the saved baseline is applied in
   the colour space it was measured in needs the engine's own check (`develop_check`, class C) or a later tool. This
   is left to the orchestrator.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
