---
plan: VA3b_views_by_hand
role: implement
round: 1
state: DONE
date: 2026-12-10
actor: claude fable 5.2
---
# VA3b — The Views page, by hand — implement r1

**Read this first.** All 46 rows have a test and the whole closing gate is green. The page has **not been opened in
the real app**: it was built and checked against a pretend Mac in tests (jsdom has no layout and no pointer). Layout,
drawing with a real pointer and a real paid example drawing are unchecked. The manual try-out at the end is the next
thing to do.

An earlier launch of this phase stopped before writing anything (`d6991f9f STATUS: VA3b stopped`); this round started
from a clean tree with the tracker at NOT_STARTED.

## What was built
Settings → Dimensions → a view now opens the new **Views page**. The old Dimensions section and its line editor are
deleted.

- **The drawer.** The Views group lists the views with their shots ("Shot 1 · Front", "Detail of Front", "No shot"),
  from the chosen set when one is chosen. "+ New view" opens a dialog: name, detail of, the shot picked by its photo,
  and, when the shot already has a drawing somewhere, a free one to use instead of making one (about 3¢).
- **The header.** The view's name is the title (click to rename). The shot is chosen by its photo. "Set" appears when
  the template has sets. "⋯" moves the view earlier or later, removes it (asked first), or forgets its kept drawing.
  Undo and the save status sit at the right. There is no Save button.
- **The canvas.** It shows what the example drawing is doing: no shot yet; the shot's photo with "Make the example
  drawing (about 3¢)" and "Use a drawing from a recent piece"; "Making the example drawing…"; a failure with its reason
  and "Try again"; or the drawing. On the drawing: "Redraw example · about 3¢", "As published", and Drawing / Shot.
- **Lines by hand.** Drag across the drawing to make a line. Its ends jump to the piece's edges (⌥ stops that). A
  line drawn like this says "Pick measurement" until its measurement is picked. With a measurement chosen first from
  "+ Add line", the drawn line is confirmed at once. The selected line has a dot at each end to drag. The list beside
  the canvas names each line and its state; ↑/↓ swap two outside lines on one side.
- **The line's card** opens in the round Assistant at the bottom right: Measures (a measurement, "Sum of…", or "Add
  from shop: …"), Between, Drawn (Across / Outside), Kind, then "Fine placement" (Side, Distance, Number, and "Drawn
  at" for a gap drawn across), and "Delete line". ⌫ deletes the selected line. Esc lets go of the open menu, then
  the armed measurement, then the selection.
- **As published** shows the drawing as a customer will see it, with the numbers of the latest piece of the type.
- **Sets.** In a set a banner counts the view's differences from the Original. Rows say "Added in this set" or
  "Changed in this set". Lines the set leaves out are listed faded with "↺" to bring them back. Deleting a line in
  a set leaves it out. Only the set's commands run.
- **Undo.** ⌘Z takes back the last change: a line's placement, a confirmed line (the drawn line comes back), a
  rename, a free shot change, a row swap, a deletion. A paid drawing, a removed view, and going to another item type,
  set or view clear what can be undone.
- **Backend (small).** The five fixes carried from the VA3a review, and one new field: the example's answer now
  carries the ready drawing's file path, so the canvas shows it without another command.
- **Carried from the VA2 review.** A change still queued when the Measurements page goes to another item type or set
  is no longer reported as "Saved". The empty "+ Add from the shop" menu says "No shop fields yet: set up Shopify
  first." Leaving out a measurement a set added, which the set's lines draw, clears undo (already so; now tested).

## Tests → criterion rows
46 rows, each with one behaviour test named after it. All in `apps/desktop/src/features/settings/__tests__/` unless
a path is given.

| Rows | Test file | Tests |
|---|---|---|
| C1(a)–(b), C2(a)–(d) | `va3b_new_view.test.tsx` | `va3b_c1a_…`, `va3b_c1b_…`, `va3b_c2a_…` – `va3b_c2d_…` |
| C3(a)–(c), C4(a)–(d), C5(a), C6(a) | `va3b_views_page.test.tsx` | `va3b_c3a_…` – `va3b_c6a_…`, plus `va3b_c4c_a_refused_redraw_keeps_the_drawing` |
| C7(a)–(b) | `dimensions/__tests__/snap.test.ts` | `va3b_c7a_every_shared_case_snaps_as_the_table_says`, `va3b_c7b_the_option_key_never_snaps` (16 cases of `crates/illustrate/fixtures/snap_cases.json`) |
| C8(a)–(b), C9(a)–(c), C10(a), C11(a)–(c) | `va3b_drawing.test.tsx` | `va3b_c8a_…` – `va3b_c11c_…` (C8(a) has a second test for a line drawn downwards) |
| C12(a), C13(a)–(c), C14(a)–(b), C15(a)–(b), C16(a)–(c) | `va3b_line_card.test.tsx` | `va3b_c12a_…` – `va3b_c16c_…` (C14(b) has a second test: a line that goes Outside never takes a held row) |
| C17(a), C18(a)–(b), C19(a)–(d), C20(a)–(b) | `va3b_sets_and_preview.test.tsx` | `va3b_c17a_…` – `va3b_c20b_…` |
| C19 (core mechanism `inverseOfViews`) | `dimensions/__tests__/guideUndo.test.ts` | six `va3b_c19_…` unit tests |
| AS (the kit's Assistant changes) | `apps/desktop/src/components/settings-kit/__tests__/va3b_assistant.test.tsx` | `va3b_a_page_that_registers_inline_…`, `va3b_esc_goes_to_the_pages_layer_first_…` |
| Carried VA2 1, 2 | `va2_measurements.test.tsx` | `va3b_carried_va2_1_…`, `va3b_carried_va2_2_…` |
| Carried VA2 5 | `va2_measurements_sets.test.tsx` | `va3b_carried_va2_5_…` |
| Carried VA3a 1 | `crates/illustrate/tests/engine/va3a_lines.rs` | `va3b_carried1_tilted_across_ends_take_their_mean_height` |
| Carried VA3a 2, and the new path | `crates/research/tests/engine/va3a_example.rs` | `va3b_carried2_a_refused_redraw_keeps_the_ready_example`, `va3b_example_path_is_the_ready_drawings_file` |
| Carried VA3a 3, 4, 5 | `crates/research/tests/engine/va3a_setup_reads.rs` | `va3b_carried3_…`, `va3b_carried4_…`, `va3b_carried5_…` |

Totals for this plan: 60 frontend tests, 6 Rust tests.

**Declared retirements** (the plan's list, each covered by the rows it names): the files
`id3_dimensions_section.test.tsx`, `id3_line_editor.test.tsx`, `ic1_line_editor.test.tsx`, `ic2_guide_sets.test.tsx`,
`cr34_parts_editor.test.tsx`, `cr36_line_editor.test.tsx` are deleted; the `../DimensionsSection` mock is removed from
`id3_illustrator_section.test.tsx` and `id4_drawings_field.test.tsx`.

**Test edits beyond that list** (carried VA2 item 3 asks to name them):
- `components/settings-kit/__tests__/va1_shell.test.tsx`: its `@/features/settings/DimensionsSection` mock removed
  (the module is gone). No assertion changed.
- `va2_measurements_sets.test.tsx`: `va2_c11a_the_old_list_is_gone` now asserts that a Views row opens the Views page
  (title "Front") and that nothing of the old list is there; a `@/services/viewSetup` mock was added; the carried
  test 5 was added.
- `va2_measurements.test.tsx`: the carried tests 1 and 2 were added.

## Assumptions
Open details the plan left; the smallest option each time. The same list is in the plan's Review log.
1. New view offers a free drawing as a small choice list, shown only when the chosen shot has one.
2. The canvas draws each line straight between its two ends. The outside offset, extension lines and numbers are
   seen with As published, not rebuilt in the window.
3. Views order, a draft added and a draft edited can be undone, although the undo table does not list them. Removing
   the kept drawing and leaving a view out of a set clear the stack.
4. In a set, "⋯" has "Leave out of this set", "Use the Original's shot" and "Bring back <view>". Only a view the
   set added can be renamed there.
5. "Between" reads the ends' words when they have some, else words by the line's rule. Fine placement is offered
   for confirmed lines only. Drawn is fixed for outer-edge and repeated-parts lines.
6. A confirmed line the example cannot place must be placed (select it, drag) before its measurement can be changed.
7. As published is asked again when the view's lines change while it is on, and goes off when the shot is changed.
8. A line that goes Outside keeps its row when free, else takes the first free row on its side. A Side change takes
   the first free row. (The Mac refuses a side and row another line holds.)
9. Texts not in the master plan's text list, written plainly: "Every measurement is on this view.", "No recent piece
   has a drawing from this shot yet.", "This view has no shot yet. Choose its shot in the header.", "No view yet. A
   view is one drawing of the piece, made from one shot of the template.", "Remove <name>?" / "Its drawings on pieces
   go too.", "Place this line on the drawing first: select it and drag across the drawing.", the ⋯ items ("Move
   earlier", "Move later", "Remove the kept drawing", "Remove view"), "The shooting template has no shot yet.",
   "Example drawing".
10. The drawer's Measurements count stays the Original's when a set is chosen.

## Deviations
1. **Rust changed** in a milestone whose closing gate lists only the frontend commands. The plan's own "Carried from
   VA3a review" asks for it, so the full six-command gate was run.
2. **C11(b)** ↑/↓ makes three `…LineSet` calls, not two: the first line is parked on a free row, then the two rows
   are written. The Mac refuses a line set onto a side and row another line holds. The undo is the same swap.
3. **C10(a)**: the test drags to (698, 463), inside the 800 × 520 stage. The plan's (720, 560) lies outside it; ends
   are clamped to the drawing.
4. **C11(a)**: the row's state dot is the kit's `data-dot`, not `data-state`.
5. `viewDraftAdd` always carries `sum_of: []` (the DTO requires the key).
6. A refused Redraw with a ready drawing keeps the drawing and shows the refusal as the page's alert, not the failed
   state.
7. **Kit parts extended**: `Menu` (`aria-label`, `open` / `onOpenChange`), `CanvasStage` (`aspect`), the Assistant
   (`Registration.layer`; Esc typed in a field never closes the card; `useAssistant` follows only `open`), and
   `kit.css` (the Views page's layout and line layer, following VA2's precedent of page layout in `kit.css`).
8. **Files outside the plan's lists**: `dimensions/lineModel.ts`; the test helpers `va3b_mocks.ts` and
   `va3b_fixture.tsx`; `va3b_assistant.test.tsx`; `dimensions/__tests__/guideUndo.test.ts`; type exports in
   `services/viewSetup.ts`.
9. **Old CSS**: besides the three rules the plan names, every other `.guide-*` and `.shot-picker*` rule of
   `workspace.css` that only the deleted files used is gone. `.guide-field-error` and `.guide-number` stay (the
   Illustrator section uses them).
10. **Carried VA2 item 1**: a dropped change is rejected, so it reads "Not saved". Its Retry cannot succeed from the
    other item type or set; it is refused again. The plan allowed "reject it, or do not track it".
11. **One test added after the gate**: `va3b_c14b_a_line_that_goes_outside_never_takes_a_row_another_line_holds`.
    Its file (12 passed) and the typecheck were run alone afterwards. No production code changed after the gate.

**Known rough edges, not fixed here.**
- The "↺" button's accessible name is the glyph itself.
- While As published is on, ⌫ still deletes the selected line (its card stays open); the picture is then asked again.

## Files changed
**Created**
- `apps/desktop/src/features/settings/dimensions/`: `ViewsPage.tsx`, `ViewCanvas.tsx`, `LineCard.tsx`,
  `NewViewDialog.tsx`, `ShotSelect.tsx`, `lineModel.ts`, `snap.ts`, `words.ts`, `useStageSize.ts`,
  `__tests__/snap.test.ts`, `__tests__/guideUndo.test.ts`
- `apps/desktop/src/features/settings/__tests__/`: `va3b_mocks.ts`, `va3b_fixture.tsx`, `va3b_new_view.test.tsx`,
  `va3b_views_page.test.tsx`, `va3b_drawing.test.tsx`, `va3b_line_card.test.tsx`, `va3b_sets_and_preview.test.tsx`
- `apps/desktop/src/components/settings-kit/__tests__/va3b_assistant.test.tsx`
- `crates/illustrate/fixtures/snap_cases.json`
- `docs/implementation/handoffs/implementer/handoff_VA3b_views_by_hand_implement_r1.md` (this file)

**Modified**
- Frontend: `features/settings/SettingsPage.tsx`; `features/settings/dimensions/{guideUndo.ts, useDimensionsNav.ts,
  MeasurementsPage.tsx}`; `components/settings-kit/{Menu.tsx, CanvasStage.tsx, Assistant.tsx, AssistantProvider.tsx,
  kit.css}`; `features/workspace/workspace.css`; `services/viewSetup.ts`; `services/bindings.ts` (generated)
- Tests: `components/settings-kit/__tests__/va1_shell.test.tsx`; `features/settings/__tests__/{id3_illustrator_section,
  id4_drawings_field, va2_measurements, va2_measurements_sets}.test.tsx`
- Rust: `crates/illustrate/src/lines.rs`; `crates/research/src/{api_impl.rs, illustrator/api.rs,
  illustrator/setup.rs}`; `apps/desktop/src-tauri/src/{commands/view_setup.rs, lib.rs}`; tests
  `crates/illustrate/tests/engine/va3a_lines.rs`, `crates/research/tests/engine/{va3a_example.rs,
  va3a_setup_reads.rs}`
- Docs: `docs/guide/{01_product.md, 02_architecture.md, 03_rules_and_principles.md, 04_change_impact.md}`;
  `docs/implementation/master_plan_settings.md` (one bullet in the text list: the two "+ Add from the shop" captions);
  `docs/implementation/plans/VA3b_views_by_hand.md` (the Tracker line and the Review log entry only)

**Deleted**
- `apps/desktop/src/features/settings/{DimensionsSection.tsx, DimensionLineEditor.tsx, GuideSetBar.tsx,
  ShotPicker.tsx}`
- `apps/desktop/src/features/settings/__tests__/{id3_dimensions_section, id3_line_editor, ic1_line_editor,
  ic2_guide_sets, cr34_parts_editor, cr36_line_editor}.test.tsx`

No database migration. No new dependency. No secret touched. No external service called by any test.

## Checkpoint SHA
In order, all on `feature/settings-kit`, none pushed:
1. `e5ac0c4e` — backend: the five fixes carried from the VA3a review and the example drawing's file path
2. `f0e6691d` — U1: views in the drawer, the New view dialog
3. `ede191e3` — U2: the page's header and the example drawing's states
4. `55b286c6` — U3: drawing lines, snapping, the line list
5. `bffc57ff` — U4: the line card in the Assistant
6. `8a105640` — U5: As published, sets, undo, the old section removed, the guide
7. The closing commit after `8a105640`: this handoff, the plan's Tracker line and Review log, and the one test added
   after the gate. Its SHA is in the final message (a file cannot name its own commit).

## Stamp
The closing gate, run once, one command after the other, at `8a105640`:

| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | passed (exit 0; the usual "chunks larger than 500 kB" notice) |
| `cargo test --workspace` | passed: 3985 passed, 0 failed, 0 ignored (24 result lines, exit 0) |
| `cargo clippy --workspace --all-targets -- -D warnings` | passed (exit 0, no warning) |
| `cargo fmt --all -- --check` | passed (exit 0) |
| `cd apps/desktop && npm run typecheck` | passed (exit 0) |
| `npm test` | passed: 285 files, 2047 tests, 0 failed |

After the gate, for the one added test: `npx vitest run src/features/settings/__tests__/va3b_line_card.test.tsx` →
12 passed; `npm run typecheck` → passed. The whole frontend suite was not run again after that test was added.

No pre-existing failure was met.

## Manual try-out
**Not done by this session.** On the work Mac, with its real data. **Paid:** each example drawing made is about 3¢
(two or three in this try-out: about 10¢ in total).
1. Settings → Dimensions → Tables: the views are listed in the drawer with their shots. Open an existing view: it
   shows its shot's photo with "Make the example drawing (about 3¢)" and "Use a drawing from a recent piece". Use a
   recent piece's drawing (free): its lines appear on it; a line the example cannot place says "Place it on the
   drawing".
2. "+ New view": the shots show their photos; pick one, name it, Create (about 3¢): "Making the example drawing…",
   then the drawing.
3. Drag across the legs: the ends jump to the legs' edges (hold ⌥ to stop that); the line says "Pick measurement";
   pick Leg gap: it is confirmed. "+ Add line" › Depth, draw it: confirmed at once.
4. Select a line: the round Assistant opens its card on the right; set Drawn Across, move Fine placement's Distance
   and Number; ⌘Z undoes each.
5. Switch "As published": the drawing as it will be published, with the numbers of your latest table (a name where
   no table has the value).
6. Switch "Shot": the black-and-white photo; back to "Drawing".
7. On a type with sets: choose a set; the banner counts the differences; leave a line out and bring it back (↺).
8. Smallest window: the whole drawing stays visible; nothing cut off at the right.

What to watch for, since no test can see it: whether the lines sit exactly on the drawing when the window is resized;
whether a drag ends where the pointer is; whether the side panel and the Assistant's card overlap the list's last
row.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
