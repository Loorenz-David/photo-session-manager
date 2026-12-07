---
plan: ID3_screens
role: implement
round: 1
state: DONE
date: 2026-12-07
actor: claude (fable, pipeline-implementer)
---
# Handoff — ID3_screens, implement r1

Gate: intention RATIFIED; ID2 Tracker APPROVED (2026-12-07); ID3 Tracker was NOT_STARTED. The prompt names the actor
`codex`; this session ran on Claude, and the tracker line and this file say so.

## What was built

**For the photographer.**
- **Settings → Dimensions.** Pick an item type; list the dimensions to measure (add, rename, hint, required or
  optional, reorder, remove with a warning naming the views that use it); the views to draw (a view on a shot, or a
  detail of another view; rename, change shot, reorder, remove); and the kept reference drawing of a view ("Kept
  4 Dec", or "None kept yet…").
- **The line editor** of a view: the lines on the example photo (or the kept drawing), each line's rule ("Placed by":
  outer edges, gap, named spot), gap height and which gap, the two named ends with "is the floor", side and row,
  straight or aligned, flip. A refused value is shown next to its field.
- **Settings → Illustrator** (hidden with Research): draw automatically, approve before publishing, the house style
  text with Reset, up to three example drawings, the fixed number format (cm), corrections per drawing per day, and
  the models with their prices. Each field saves by itself; a refused save puts the field back and says so.
- **"Dimension drawings key"** in the Shopify settings, beside "Condition photos key". The same key as the condition
  photos field is refused on the field.
- **The Dimensions strip** below Condition: one card per view in the guide's order, in its state (waiting, drawing,
  needs points, needs check, to check, approved, out of date, failed, removed), with that state's actions.
- **The large view**: click a card and the drawing covers the photo stage; Drawing / Photo switches to the source
  photo; the reason and "Drawn without style — …" sit under it; Approve is the only dark button. Esc closes it.
- **Place points**: on the drawing, drag a line's two ends or click where each goes; step through several lines;
  Reset points; Cancel; Done.
- **Send back**: a note saying what is wrong, with the day's counter ("2 of 5 today").
- **Keep as guide**: a toast the first time; "Replace the reference drawing for Front?" when one is already kept.

**In the code.** Frontend: `features/settings/{DimensionsSection, DimensionLineEditor, IllustratorSection}.tsx`,
`features/workspace/{DimensionCard, DimensionStage, PlacePoints, SendBackPopover, KeepAsGuideDialog}.tsx`,
`DimensionsStrip.tsx` rewritten, a mount point in `Stage.tsx`. Backend additions are listed under Deviations.

## Tests → criterion rows

One behavioural test per row, named after the row. 86 rows, 86 row tests, plus 7 extra tests.

| Unit | Rows | Test file | Tests |
|---|---|---|---|
| U1 | ID3·C1–C6 (18) | `apps/desktop/src/features/settings/__tests__/id3_dimensions_section.test.tsx` | `id3_c1a` … `id3_c6c` (18) |
| U2 | ID3·C7–C11 (15) | `…/settings/__tests__/id3_line_editor.test.tsx` | `id3_c7a` … `id3_c11d` (15) |
| U3 | ID3·C12–C16 (15) | `…/settings/__tests__/id3_illustrator_section.test.tsx` | `id3_c12a` … `id3_c16c` (15) |
| U4 | ID3·C17–C22 (20) | `apps/desktop/src/features/workspace/__tests__/id3_strip.test.tsx` | `id3_c17a` … `id3_c22b` (20) + 2 extra |
| U5 | ID3·C23–C28 (18) | `…/workspace/__tests__/id3_place_send_keep.test.tsx` | `id3_c23a` … `id3_c28e` (18) |

- Core mechanism (the only unit test): `toNormalised` in `PlacePoints.tsx` ← `id3_c24a_pointer_position_maps_to_the_drawing_frame`.
- Extra, not rows (candidate criteria): `id3_c17b_first_drawing_is_cancelled_by_its_source_photo`,
  `id3_c18a_approve_is_not_offered_when_approval_is_off` (strip); in `crates/research/tests/engine/id2_after.rs`:
  `id3_c19c_use_other_attempt_clears_approval`, `id3_c17b_cancel_the_first_drawing_of_a_view`,
  `id3_c23_points_get_is_in_the_frame_points_set_takes`, `id3_c13b_style_example_stored_and_listed`; and the five new
  commands were added to `id2_c29c…research_unavailable`'s list in `src-tauri/src/lib.rs`.
- Existing tests touched: `t1_settings_drawer` (the pinned section list gains Dimensions and Illustrator);
  `id2_dimensions_strip` (fixtures gain the new card fields; the approved mark is now read as the "Approved" pill).

## Assumptions

1. **Place points shows the drawing layer alone**, not the delivered WebP: the WebP has a 16 % margin and the stored
   points are in the drawing layer's frame. Hence `illustration_points_get`.
2. **Place points lists only the unplaced lines while any is unplaced**, otherwise every line of the view.
3. **Clicks place end 1, then end 2, then end 1 again**; on a half-placed line the first click fills the missing end.
4. **A straight line's ends move freely; the drawn line keeps its side's axis** (vertical for left/right, at end 1's
   position). The plan row says "stays drawn vertical (only its length changes)"; locking the handle itself would make
   it impossible to move the line sideways by dragging.
5. **Done sends one call per changed line with both ends placed**; a line with one end placed is not sent.
6. **Reset points** is enabled only on a line the photographer placed, calls at once (not at Done), then reloads.
7. **`correction_limit`** is shown as "No corrections left today for this drawing." (the engine's message is the bare
   code). Any other failure shows the engine's message.
8. **Approve is hidden on a to-check drawing when "Approve before publishing" is off** (design page §1); a
   needs-check drawing always offers it.
9. **The needs-points dashed amber line on a card is a mark**, not at the line's real place: the list carries no
   geometry. The words are built from the first unplaced name: `Show where "Seat top" is`.
10. **Cancel on a view's first drawing** (no illustration yet) goes by session and source photo
    (`illustration_cancel_source`).
11. **The large view** is a portal into `#dimension-stage-root` inside `Stage.tsx`. While it is open, the workspace's
    own keys (A, C, ⌫, arrows, Space, F, I) do not reach the photo under it; Esc leaves Place points first, then the
    view. It is not a focus trap.
12. **"Photo"** uses the session's preview of `source_photo_id`; the switch is disabled when that photo is gone.
13. **Illustrator saves**: a patch's top-level field replaces the stored one, so `style` and `models` travel whole.
    **Reset** saves the style without an instruction and the engine answers its shipped text (no copy of the text in
    the frontend).
14. **Engine missing**: the section shows the error's own message, as Research does.
15. **Drawings key refusal** is recognised by `invalid_value` naming `dimension_illustrations_key` and shown on the
    field as "Invalid value: the drawings field cannot be the same as the condition photos field."
16. **Settings styles** live in `features/workspace/workspace.css` (the plan names no settings stylesheet).
17. **Smaller choices** (U1/U2): the dimension drop is played in tests through the captured `onDragEnd`; views are
    reordered with "Move earlier / Move later"; a detail view is named "<view> · details"; removing an unused
    dimension does not ask; line summaries follow the plan rows ("Gap · bottom · row 2"); nav order is Research,
    Writer, Shooting templates, Dimensions, Illustrator (design page).

## Deviations

1. **Backend additions.** The plan builds the screens "over ID2's commands"; these were needed and added:
   - `illustration_cancel_source(session_id, photo_id)`; `illustration_points_get(id)`;
     `illustration_reference_render(view_id, highlight)`; `illustrator_example_add(path)`; `illustrator_examples()`.
   - `IllustrationCard` gains `source_photo_id`, `style_note`; `IllustrationsView` gains `item_type`;
     `IntegrationSettingsDto` gains `dimension_illustrations_key` (`#[serde(default)]`).
   - `illustration_use_other` now clears `approved` on every view sharing the drawing (a swapped drawing was never
     approved) and emits `illustrations_changed`.
   - Example display copies are written to `<data>/dimension_guide/examples/` (the asset scope was not widened).
2. **`Settings` / `IntegrationSettings` types loosened** in `services/settings.ts` so other features' fixtures still
   typecheck without the new optional key.
3. **Native `<select>` first, then corrected.** U1–U3 were first committed with native selects; the guide forbids
   them (owner 2026-11-16). Commit `0e876998` replaces all six with `ChoiceSelect` and moves the tests to
   `src/test/select.ts`.
4. **`cargo fmt` failed once at the gate** on two of this phase's Rust files; formatted, check re-run green, the
   reformatted test file re-run (26 pass), commit `cb6ab64b`.
5. **Not built (no row asks for it; the design page shows it):** dragging a line on the example in the line editor;
   the amber outline of the differing band on a needs-check drawing; the drawings field's status pill (ID4); the
   third number in the Publish count.
6. **Actor.** The prompt says `codex`; the tracker line says `claude fable`.

## Files changed

Frontend, new: `apps/desktop/src/features/settings/{DimensionsSection, DimensionLineEditor, IllustratorSection}.tsx`
· `…/settings/__tests__/{id3_dimensions_section, id3_line_editor, id3_illustrator_section}.test.tsx`
· `apps/desktop/src/features/workspace/{DimensionCard, DimensionStage, PlacePoints, SendBackPopover, KeepAsGuideDialog}.tsx`
· `…/workspace/__tests__/{id3_strip, id3_place_send_keep}.test.tsx`.

Frontend, edited: `features/settings/{SettingsNav, SettingsPage}.tsx` · `features/settings/__tests__/t1_settings_drawer.test.tsx`
· `features/workspace/{DimensionsStrip, PhotoPanel, Stage}.tsx` · `features/workspace/workspace.css`
· `features/workspace/__tests__/id2_dimensions_strip.test.tsx` · `services/{illustrations, settings}.ts`
· `services/bindings.ts` (generated).

Backend, edited: `crates/research/src/illustrator/{api, actions}.rs` · `crates/research/src/api_impl.rs`
· `crates/research/tests/engine/id2_after.rs` · `apps/desktop/src-tauri/src/commands/{illustrations, settings}.rs`
· `apps/desktop/src-tauri/src/lib.rs`.

Docs: `docs/guide/02_architecture.md` · `docs/guide/04_change_impact.md` · `docs/implementation/plans/ID3_screens.md`
(the Tracker line and one Review log entry) · this handoff.

Not touched and not committed: `docs/implementation/STATUS_illustrator.md` (the orchestrator's; it shows as modified
in the working tree).

## Checkpoint SHA

In order:
1. `333aa7c1` — U1, Settings → Dimensions and the backend additions
2. `800fbf6f` — U2, the line editor
3. `77088ed4` — U3, Settings → Illustrator and the drawings field
4. `fabb61be` — U4, the full strip and the large view
5. `21ef4a95` — U5, Place points, Send back, Keep as guide; guide files
6. `0e876998` — correction: the app's drop-down in place of native selects (U1–U3 files)
7. `cb6ab64b` — correction: rustfmt on the illustrator additions
8. the closing commit with the plan file and this handoff (its SHA is in the final message)

## Stamp

Closing gate, run once at the end, one command after the other, on the host (no sandbox):

| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | built |
| `cargo test --workspace` | exit 0; 24 result lines, all `0 failed`; 2955 passed (`id1_c2b_vision_cutout` passed too) |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo fmt --all -- --check` | **failed** on `illustrator/actions.rs` and `tests/engine/id2_after.rs` (this phase's edits) → `cargo fmt --all`, re-check exit 0; `cargo test -p psm-research --test engine id2_after::` 26 passed |
| `cd apps/desktop && npm run typecheck` | clean |
| `npm test` | 168 files, 1333 tests passed |

The formatting fix came after the `cargo test --workspace` and clippy runs; it changed whitespace only, and only the
reformatted test file was run again.

## Manual try-out

Not done by this session: the screens were exercised only through the tests (jsdom), not in the running app, so
layout, spacing and the real pointer drag are unseen. The plan's try-out steps 1–8 apply as written. Worth a look
while trying:
- Place points on a real drawing: the ends should land where clicked (the `aspect-ratio` box hugging the drawing).
- The large view over the stage: that it covers the photo and that A / ⌫ do nothing to the photo under it.
- The card with six actions at the strip's 140 px card width: it wraps to several rows.
- Settings → Illustrator → "＋ Example" with a real PNG, and the thumbnail.

## ⚠ OWNER DECISIONS REQUIRED (0)

None.
