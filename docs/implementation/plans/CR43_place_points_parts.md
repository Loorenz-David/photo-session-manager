---
phase: CR43_place_points_parts
title: Place points with parts, and the crossing note's names — the handles and lines of Place points are drawn in the drawing's own box whatever the window's shape; a part's stored points are listed (and drawn) while another part of the line has none; Done that stored something and leaves a line or part without a place stays open on the first one and says so (a second Done or Cancel closes); every name Settings gives a line (the example drawing's crossing note, As published) is the Lines list's name, never a field key; placement, the parts rule, the drawing's states and how points are stored unchanged
difficulty: medium
projection: no
depends_on: [CR42_publish_approves_drawings]
blocked_on: none
---
# CR43 — Place points with parts, and the crossing note's names (changelog E26, defects)

**Tracker:** APPROVED (2026-12-11, opus: review r1 APPROVED_WITH_NOTES; perimeter = the 14 declared paths (`5b3bd6ab^..7d1d07c8`); Review mode green (Rust 32/32, workspace UI 269/269); 19/19 rows have a boundary test that fails on the wrong outcome; H1–H8 hold; 4 notes in `backlog_corrections/CR43_place_points_parts.md`.)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of `plans/CR42_publish_approves_drawings.md`: APPROVED on branch `feature/settings-kit`.)

## Goal
`master_plan_corrections.md` §5 **PX** (PX1–PX5), book `08D` §26 rules 1–4 (E26):
- **PX2** (rule 2): the points view (`illustration_points_get`) lists a part's stored human points while its parts line
  is still unplaced.
- **PX4** (rule 4): one naming helper, `place::line_name` with the fields' labels, names every `ExampleLine` and
  `TryLine`. The example drawing's crossing note, As published's fallback label and `published_labels` stop showing
  field keys.
- **PX1** (rule 1): Place points draws the drawing, its lines and its handles in one box, `.place-frame`, placed where
  the drawing is shown inside the surface (`shownRect`) and measured again on every resize.
- **PX3** (rule 3): a Done that stored something reads the points again. If a line or part still has no place, Place
  points stays open on the first one with a status line. A second Done stores and closes; Cancel closes.

**Not here:**
- No change to placement precedence (MC-DI2 / DI2.7), `place_parts`, §19 rule 4 (the drawing waits until every part
  has a place), the drawing's states and reasons, or the card.
- No change to how points are stored (`illustration_points_set` / `_reset`, the `<line>:<i>` keys), or to the large
  view's own picture.
- Try on's names are already right (they use the labels); they only move onto the shared helper.
- No change to the Views page's own line names (`lineModel.ts` `lineName`) or the crossing note's wording (§6 v26).
- No command, DTO, binding or schema change.

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 2 units. After each unit, run its **Unit test commands**, then make a `CHECKPOINT (not approved):`
commit of the unit's paths.
- **Row ids** are `CR43·C<n>(<row>)`. Tests are named after their row (`cr43_c1a_<slug>`), in Rust and TypeScript alike.
- **Open details** are settled from `master_plan_corrections.md` §5 **PX**, §4.38, §6 v28, §8 v28; book `08D` §26,
  §7.2, §17 item 3, §19 rule 4, §24 rule 3; then the smallest option. Record each under **Assumptions** in the Review
  log.
- §3's Perimeter rule applies. Existing suites stay green, except these **declared re-derivations and additions**. List
  each in the handoff with its old and new outcome:
  - `crates/research/tests/engine/cr38_set_view_examples.rs` `cr38_c3b_set_example_renders_as_published`:
    `name == W` (the field key `ill.width`) becomes `name == "Width"` (PX4: the field's label names the line).
  - `apps/desktop/src/features/workspace/__tests__/id3_place_send_keep.test.tsx` `id3_c23b_two_clicks_place_end_1_then_end_2`:
    - Today the fake answers every `illustrationPointsGet` with the line unplaced. The real `illustration_points_get`
      never does that after a store.
    - Re-derived: the fake answers the first read as today and later reads with the stored ends
      (`{ x: 0.7, y: 0.41 }`, `{ x: 0.7, y: 0.92 }`, origin `human`).
    - Its outcome is unchanged: one store, then Place points closes.
  - `crates/research/tests/engine/cr40_cut_at_crossings.rs`: `ready_table_example` becomes `pub(crate)` (C2's world).
    Nothing else in that file changes.
  - Any other existing test that pinned a field key as a line's name in `lines_on_example`, `published_labels`, the
    example render or the setup call's `lines[].name` for a sum line: re-derived to the label name. Each is named in
    the handoff (PX4 (c)).
  - Any other window test that clicks Done after a store and expects Place points to close: its fake's later answer
    carries the stored ends, as for `id3_c23b`.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR43_place_points_parts.md`.
- **Implementer:** the runner default (Codex; Claude Opus when Codex is out). The plan sets no `implementer:` key: one
  small research change and one component.
  **`difficulty: medium`:** every failure is visible to the owner but silent in the suite today (a handle drawn off
  its point, a stored part read as unplaced, a Done that says nothing, a key in a note). The changes are local, and
  each row compares a click with a drawn position, or a store with what is listed.
- **Never in the suite:** the network, Capture One, the shop, a real model. U1 uses the research engine harness
  (`crate::id2_runs::ill`, the fake model, `cr34_parts::tables`). U2 uses jsdom with `@/services/illustrations` mocked,
  as `id3_place_send_keep.test.tsx` does.
- **The fixtures, U1** (`crates/research/tests/engine/cr43_place_points_parts.rs`; `use crate::{cr34_parts::{tables,
  tables_undrawn, line_of, parts, all_calls, MX}, cr34_lengths::{MW, guides, dimension_of}, cr40_cut_at_crossings::
  ready_table_example, va4a_setup_call::LEG, id2_runs::W}`):
  - **`ext(s)`** = `line_of(&s, MX)`; **`id(s)`** = `s.view(s.front).id`.
  - **`listed(s, line)`** = `s.h.service.illustration_points_get(id(s)).unwrap().lines` filtered to `line_id == line`,
    as `(part, name, a, b, origin)`.
  - **`none_found()`** = `tables(json!(["50", "50"]), false, Some(Vec::new()))`. Front is `needs_points`, reason
    `Show where each extension starts and ends` (as `cr34_c16b`).
  - **"no call"** = `all_calls(&s)` and `s.runs().len()` unchanged.
- **The fixtures, U2** (`apps/desktop/src/features/workspace/__tests__/cr43_place_points.test.tsx`):
  - Copy from `id3_place_send_keep.test.tsx`: the `vi.mock` block, `card`, `photo`, `panel`, `placing`, `surface`,
    `line`, `place`, the `box` and `getBoundingClientRect` stub.
  - **`frame(group)`** = `group.querySelector('.place-frame')`; **`px(v)`** = `parseFloat(v)`.
  - **`drawnAt(group, node)`** = `[box.left + px(frame.style.left) + px(node.style.left) / 100 * px(frame.style.width),
    box.top + px(frame.style.top) + px(node.style.top) / 100 * px(frame.style.height)]`. This is where a handle is drawn
    on the screen: the surface's box, then the frame inside it, then the handle's percent of the frame. Compared with
    `toBeCloseTo(…, 6)`.
  - **`observers`**: `globalThis.ResizeObserver` is replaced for the file by a class that pushes its callback to
    `observers` and whose `observe` / `disconnect` do nothing. **`resized()`** = `act(() => observers.forEach(cb =>
    cb([], {} as ResizeObserver)))`.
  - **`width`** = `line({ line_id: 1, name: 'Width', side: 'bottom', a: { x: 0.1, y: 0.9 }, b: { x: 0.9, y: 0.9 },
    origin: 'rule' })`.
  - **`part(i, partial = {})`** = `line({ line_id: 7, name: \`Extension ${i}\`, side: 'top', part: i, ...partial })`.
  - **`placedPart(i, a, b)`** = `part(i, { a, b, origin: 'human' })`.
  - **`reads(...views)`** = `vi.mocked(illustrationPointsGet)` answering `views[0]`, then `views[1]`, … (the last one
    for every later read).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The points view lists a part's stored points (PX2); one helper names every example and Try on line with the fields' labels (PX4); the guide | 2 | 7 | no (`crates/research` only, and the guide) |
| U2 | Place points draws in the drawing's own box, measured again on resize (PX1); Done says what is still missing (PX3); the guide | 2 | 12 | yes (`PlacePoints.tsx`, `workspace.css`, the guide) |
| **Total** | | **4** | **19** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §5 **PX**, §4.38, §6 v28, §8 v28, the v28 notes; §5 **QC** (QC2, QC7), **LC** (LC7),
  **XG** (XG8, XG9).
- Book `08D` §26 (rules 1–4), §7.2, §17 item 3, §19 rule 4, §24 rule 3; `master_plan_illustrator.md` §5 DI2.7, PP.
- Code:
  - `crates/research/src/illustrator/actions.rs`: `illustration_points_get` ~1460, the parts branch ~1515–1535,
    `line_name` ~1889, `illustration_points_reset` ~1448.
  - `crates/research/src/illustrator/place.rs`: `dimension_name` ~533, `sum_name` ~550, `human_points` ~613,
    `part_key` ~659, `part_humans` ~671.
  - `crates/illustrate/src/lines.rs`: `place_parts` ~429 (unchanged).
  - `crates/research/src/illustrator/setup.rs`:
    - `ExampleLine` ~309 and `lines_on_example` ~591 (the name at ~703);
    - `published` ~815 (the fallback label ~880) and `published_labels` ~886;
    - `example_crossings` ~943;
    - the setup call's `lines` ~1545–1562;
    - `crossings_of` ~1876;
    - `try_on` ~1924 (its labels ~1939, its names ~2060).
  - `apps/desktop/src/features/workspace/PlacePoints.tsx` (all of it) and `workspace.css` ~237–258 (`.place-*`).
  - `apps/desktop/src/lib/query/{keys.ts (points ~48), reads.ts (points ~96), client.ts (windowClient)}`.
  - `apps/desktop/src/features/settings/dimensions/words.ts` ~176–188 (the notes, unchanged).
- Tests to copy from:
  - `crates/research/tests/engine/cr34_parts.rs` (`tables`, `cr34_c16b`, `cr34_c17b`–`c17d`);
  - `crates/research/tests/engine/cr40_cut_at_crossings.rs` (`the_pair`, `cr40_c7a`, `cr40_c7b`);
  - `apps/desktop/src/features/workspace/__tests__/{id3_place_send_keep.test.tsx, cr34_parts_points.test.tsx}`.

## What planning found (verified in code on this branch, 2026-12-11, HEAD 7a11c573)
- **Rule 1, why the handles drift.**
  - `.place-surface` (`workspace.css` ~245: `max-width: 100%; max-height: 100%; height: 100%` plus an inline
    `aspect-ratio`) takes the stage's full height. When the stage is narrower than height × ratio, `max-width` caps
    the width, so the surface is **taller** than the drawing.
  - Inside it, the `<img>` is `object-fit: contain`: letterboxed and centred. The `<svg viewBox="0 0 1 1"
    preserveAspectRatio="none">` and the handles (`left`/`top` in % of the surface) fill the whole surface.
  - `toNormalised` maps a click into the letterboxed drawing correctly, so the **stored points are right**.
  - What is drawn is scaled about the surface's centre: points above the middle are drawn higher, points below it
    lower. The owner's tabletop is in the upper half, so the handles appeared "well above the taps".
  - A surface wider than the drawing does not arise from this CSS today. The fix must still hold for it, because the
    box comes from the layout.
- **Rule 2, why a stored part reads "not placed".**
  - In `illustration_points_get`, a parts line lists its parts' ends only from `PartsPlacement::Placed(segments)`.
  - `place_parts` returns `Placed` from human points only when **every** part has them (`lines.rs` ~447). Otherwise
    it uses the model's parts, which are none (`NotFound`) or the wrong count (`Count`). In both cases the result is
    `Unplaced`, so the human points of the parts that have them are not listed.
  - `Reset points` is enabled only for `origin === 'human'`, so it cannot be reached on such a part either.
  - The stored points (`human_points` key `<line>:<i>`) and the redraw (`reason=points calls=0`) are right. The
    owner's log shows four of them.
- **Rule 3.** `PlacePoints.done()` stores every changed complete line or part, invalidates `qk.points(id)` with
  `refetchType: 'none'`, and calls `onDone()`, which closes. Nothing is read again, so nothing can say what is missing.
- **Rule 4, the field keys.**
  - `lines_on_example` names each `ExampleLine` with `dimension_name` / `sum_name` over an **empty** labels map
    (`&Default::default()`). A guide dimension without its own label is therefore named by its field key, for example
    `measurements.extensions` and `measurements.width + measurements.extensions`.
  - `example_crossings` takes its names from `lines_on_example`, and so does the Views page note
    (`exampleCrossingNote`, which prints what the Mac sends).
  - The same name is As published's fallback label for a line with no number (`published` ~880, SV.2 "shows the
    measurement's name"). It is also `published_labels`' first element and the setup call's name for a sum line (~1559
    looks up a dimension label, which a sum slot has none of).
  - `try_on` builds the fields' labels (~1939) and names its `TryLine`s with them, so **Try on's note is already
    right**. `cr40_c7a` asserts `"Leg gap"`, `"Width"`.
  - `actions.rs` `line_name` (private) is the same naming with labels.
  - `cr40_c7b` compared `example_crossings` with `lines_on_example`'s own names. That comparison is circular, which is
    why the defect passed.
  - The window's Views page reads `ExampleLine` for its ends only (`lineModel.ts` ~97) and names lines itself
    (`lineName`).

## Unit 1 — The points view lists stored parts; one name for a line

**Unit id:** `CR43·U1` · **Rows:** CR43·C1–C2 · **Changes app files:** no (`crates/research` and the guide)

### Goal
PX2 and PX4: the parts branch of `illustration_points_get`, `place::line_name`, `ResearchService::field_labels`, and the
names of `lines_on_example` and `try_on`.

### Files
- New: `crates/research/tests/engine/cr43_place_points_parts.rs` (and `mod cr43_place_points_parts;` in
  `crates/research/tests/engine/main.rs`).
- Edited:
  - `crates/research/src/illustrator/{actions.rs, place.rs, setup.rs}`;
  - `crates/research/tests/engine/cr40_cut_at_crossings.rs` (`ready_table_example` → `pub(crate)`);
  - `crates/research/tests/engine/cr38_set_view_examples.rs` (`cr38_c3b`, declared);
  - the guide files below.

### Core mechanisms
None. Every row is at the research service's boundary: `illustration_points_get`, `illustration_points_set` /
`_reset`, `lines_on_example`, `example_crossings` and `published_labels`, through the engine harness.

### Ordered tasks
1. `place.rs` (PX4 (a)): `pub fn line_name(guide: &DimensionGuide, line: &GuideLine, labels: &HashMap<String, String>)
   -> String`, moved from `actions.rs` with its body unchanged. `actions.rs` uses it, and its private copy is removed.
2. `ResearchService::field_labels(&self) -> Result<HashMap<String, String>>`: `DimensionGuideService::fields()` as
   key → label. It replaces the inline copies in `illustration_points_get` and `try_on` (PX4 (a)).
3. `setup.rs` (PX4 (b)):
   - `lines_on_example` reads `field_labels()` once and names each `ExampleLine` with `place::line_name`.
   - `try_on` names its `TryLine`s with `place::line_name` and keeps its fallback that turns an empty name into the
     line id.
   - Nothing else in `setup.rs` changes. `example_crossings`, `published`, `published_labels` and the setup call
     follow through `ExampleLine.name`.
4. `actions.rs` (PX2): in `illustration_points_get`'s `Placed::Parts` branch, when the placement is
   `PartsPlacement::Unplaced(_)`, part `i` lists the stored human points of `place::part_key(&line.id.to_string(), i)`
   (`a`, `b` as stored, origin `"human"`) when there are any, else no ends. `Placed(segments)` is unchanged.
5. Tests (C1–C2), the declared re-derivations, the guide.

### Criteria (2 criteria, 7 rows)
Boundary: the research service in the engine harness, with the U1 fixtures of "How to work this plan".
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR43·C1(a) | one part placed by hand, none found | `s = none_found()`; `illustration_points_set(id(s), ext(s), Some(1), (0.2, 0.1), (0.4, 0.1))`; captured: `listed(s, ext(s))` | exactly `[(Some(1), "Extension 1", Some((0.2, 0.1)), Some((0.4, 0.1)), Some("human")), (Some(2), "Extension 2", None, None, None)]` (coordinates within 1e-9); Front's state is still `needs_points` with reason `Show where each extension starts and ends`; the Width line is listed once with `part` `None` and both ends | PX2 (a), (c); book `08D` §26 rule 2, §19 rule 4 |
| CR43·C1(b) | one part placed by hand, the count differs | `s = tables(json!(["50", "50"]), false, Some(parts(3)))`; `illustration_points_set(id(s), ext(s), Some(2), (0.6, 0.1), (0.9, 0.1))`; captured: `listed(s, ext(s))` | exactly `[(Some(1), "Extension 1", None, None, None), (Some(2), "Extension 2", Some((0.6, 0.1)), Some((0.9, 0.1)), Some("human"))]`; state `needs_points`, reason `Found 3 extensions, the field has 2` | PX2 (a) (any `Unplaced` reason), §26 rule 2 |
| CR43·C1(c) | Reset on such a part | C1(a)'s world; `illustration_points_reset(id(s), ext(s), Some(1))`; captured: `listed(s, ext(s))` | both parts `(…, None, None, None)`; the illustration's `human_points` JSON has no key `"<ext>:1"`; state `needs_points` | PX2 (b) (Reset works, origin human); §7.2 Reset points |
| CR43·C1(d) | the last part placed completes the line | C1(a)'s world; `illustration_points_set(id(s), ext(s), Some(2), (0.6, 0.1), (0.8, 0.1))`; captured: `listed(s, ext(s))`, Front's state | state `to_check`; both parts listed with their stored ends and origin `human` (part 1 (0.2, 0.1)–(0.4, 0.1), part 2 (0.6, 0.1)–(0.8, 0.1)) | PX2 (c) (the waiting of §19 rule 4 unchanged: C1(a) waits with one part, this completes it) |
| CR43·C2(a) | the example drawing's crossing note names | `s = ready_table_example()` (CR40's: Leg gap's guide lines cross Width; the fields `ill.leg_gap` "Leg gap", `ill.width` "Width", no guide labels); captured: `example_crossings(s.front, None)` | exactly `[Crossing { first: line_of(&s, LEG), second: line_of(&s, W), first_name: "Leg gap", second_name: "Width", side: Some(Side::Top) }]`; no call | PX4 (b); book `08D` §26 rule 4, §24 rule 3; XG8 (c) |
| CR43·C2(b) | a sum line and a parts line are named as the Lines list names them | `s = tables_undrawn(json!(["50", "50"]), false, None)` (fields `measurements.width` "Width", `measurements.extensions` "Extensions"; the guide's dimensions have no label of their own); `guides(&s).line_sum_add(s.front, &[dimension_of(&s, MW), dimension_of(&s, MX)])`; captured: `lines_on_example(s.front, None)` | the Width line's `name` is `"Width"`, the Extensions line's `"Extensions"`, the sum line's (the one line that is neither) `"Width + Extensions"`; no `name` contains `measurements.` | PX4 (a), (b); §26 rule 4 (the owner's "Extensions and Width + Extensions") |
| CR43·C2(c) | As published names lines the same way | C2(a)'s world; captured: `published_labels(s.front, None)` | non-empty; every first element is one of `"Width"`, `"Height"`, `"Leg gap"`; `"Width"` and `"Leg gap"` both appear; none is `ill.width`, `ill.height` or `ill.leg_gap` | PX4 (c) (`published`'s fallback label, SV.2) |

### Unit test commands
- `cargo test -p psm-research --test engine -- cr43_ cr34_parts:: cr38_set_view_examples:: cr40_cut_at_crossings::
  va3a_ va4a_ va5a_ cr39_beside_the_part::`
- `cargo check --workspace`

## Unit 2 — Place points draws in the drawing's box; Done says what is missing

**Unit id:** `CR43·U2` · **Rows:** CR43·C3–C4 · **Changes app files:** yes

### Goal
PX1 and PX3: `shownRect`, the `.place-frame`, the measurement on resize, and the read after Done with its status line.

### Files
- New: `apps/desktop/src/features/workspace/__tests__/cr43_place_points.test.tsx`.
- Edited:
  - `apps/desktop/src/features/workspace/{PlacePoints.tsx, workspace.css}`;
  - `apps/desktop/src/features/workspace/__tests__/id3_place_send_keep.test.tsx` (`id3_c23b`, declared);
  - the guide files below.

### Core mechanisms
None. Every row is at the component's boundary: the rendered Place points, with the bridge (`@/services/illustrations`)
faked.

### Ordered tasks
1. `PlacePoints.tsx` (PX1 (a)): `export function shownRect(box: { width: number; height: number }, natural: { width:
   number; height: number }): Box`, the drawing's rect inside `box` relative to its top-left corner. `toNormalised`
   uses it, so its results are unchanged: `id3_c24a` stays green as it is.
2. PX1 (b), (c):
   - The surface fills the stage body.
   - Inside it, one `.place-frame` sits at `shownRect(surface.getBoundingClientRect(), view)`, its inline `left`,
     `top`, `width` and `height` in px. It holds the `<img>` (filling the frame), the `svg.place-lines` and the
     handles (% of the frame, as today).
   - The frame is measured in a layout effect once the view is there, and again on every `ResizeObserver` callback on
     the surface; the observer is disconnected on unmount.
   - The click mapping (`at`) is unchanged.
   - `workspace.css`: the surface's size rules and the frame's absolute position (no aspect-ratio sizing).
3. PX3: `done()` as PX3 (a)–(d), with a `told` state, a `status` text in `.dimension-stage-notes` (`role="status"`),
   and the texts of §6 v28.
4. Tests (C3–C4), `id3_c23b`'s fake, the guide.

### Criteria (2 criteria, 12 rows)
Boundary: `PhotoPanel` rendered in jsdom with `@/services/illustrations` mocked, Place points opened from the card
(`placing`), the box stubbed (`getBoundingClientRect`), with the U2 fixtures of "How to work this plan". The card is
`card({ state: 'needs_points' })` (illustration 22) unless a row says otherwise.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR43·C3(a) | a surface taller than the drawing | `box = { left: 0, top: 0, width: 600, height: 1000 }`; a square drawing (`place([line({})])`, 1000 × 1000); clicks at (300, 260) and (300, 740); then Done | the frame's `left, top, width, height` are 0, 200, 600, 600; `drawnAt` of handle End 1 is (300, 260) and of End 2 is (300, 740); the drawing's `img`, `svg.place-lines` and both handles are inside `.place-frame`; `illustrationPointsSet(22, 5, { x: 0.5, y: 0.1 }, { x: 0.5, y: 0.9 })` | PX1 (a), (b), Invariant PX1; book `08D` §26 rule 1 (the owner's case) |
| CR43·C3(b) | a surface wider than the drawing, away from the corner | `box = { left: 100, top: 50, width: 1000, height: 500 }`; square drawing; one line with stored ends (0.5, 0.1)–(0.5, 0.9), origin `rule`; a click at (600, 100) | the frame is 250, 0, 500, 500; before the click, `drawnAt(End 1)` is (600, 100) and `drawnAt(End 2)` is (600, 500); after the click (End 1 moved to where it was) both are unchanged | PX1 (b), Invariant PX1 |
| CR43·C3(c) | a wide drawing in a square surface | `box = { left: 0, top: 0, width: 1000, height: 1000 }`; `{ ...place([line({ side: 'bottom', a: { x: 0.25, y: 0.5 }, b: null })]), width: 1600, height: 1000 }`; a click at (750, 500) | the frame is 0, 187.5, 1000, 625; `drawnAt(End 1)` is (250, 500); after the click `drawnAt(End 2)` is (750, 500) | PX1 (a) (any drawing size), (b) |
| CR43·C3(d) | the window changes shape while open | `box` 1000 × 1000 at (0, 0); square drawing; one line with stored ends (0.5, 0.1)–(0.5, 0.9); then `box = { left: 0, top: 0, width: 600, height: 1000 }` and `resized()`; then Done | before: the frame is 0, 0, 1000, 1000 and `drawnAt(End 1)` is (500, 100); after `resized()`: the frame is 0, 200, 600, 600 and `drawnAt(End 1)` is (300, 260); Done stores nothing (`illustrationPointsSet` not called) and Place points closes | PX1 (c) (measured again on every resize) |
| CR43·C4(a) | Done stored one part, another is still missing | `reads(place([width, part(1), part(2)]), place([width, placedPart(1, { x: 0.2, y: 0.1 }, { x: 0.4, y: 0.1 }), part(2)]))`; open (Extension 1 picked); clicks (200, 100), (400, 100); Done | `illustrationPointsSet` called once, `(22, 7, 1, { x: 0.2, y: 0.1 }, { x: 0.4, y: 0.1 })`; `illustrationPointsGet` called twice; Place points is still open; its `status` reads exactly `Saved. Extension 2 still needs its points.`; the list reads `Width`, `Extension 1`, `Extension 2 · not placed`, with `Extension 2 · not placed` pressed | PX3 (a), (b); §6 v28; book `08D` §26 rule 3 |
| CR43·C4(b) | a second Done closes | C4(a), then Done | `illustrationPointsSet` still called once; Place points is closed | PX3 (c) |
| CR43·C4(c) | placing what was missing, then Done | C4(a), then clicks (600, 100), (800, 100) (Extension 2 is picked), then Done | the second `illustrationPointsSet` call is `(22, 7, 2, { x: 0.6, y: 0.1 }, { x: 0.8, y: 0.1 })`; Place points is closed | PX3 (c) (a second Done stores, then closes) |
| CR43·C4(d) | nothing missing after the store | `reads(place([width, part(1)]), place([width, placedPart(1, { x: 0.2, y: 0.1 }, { x: 0.4, y: 0.1 })]))`; clicks (200, 100), (400, 100); Done | `illustrationPointsSet` called once; Place points is closed; no `Saved.` text was shown | PX3 (b) (closes as today) |
| CR43·C4(e) | Done with nothing changed | `reads(place([width, part(1), part(2)]))`; open; Done | `illustrationPointsSet` not called; `illustrationPointsGet` called once; Place points is closed | PX3 (a) (nothing stored: as today) |
| CR43·C4(f) | Cancel after the message | C4(a), then Cancel | `illustrationPointsSet` still called once; Place points is closed | PX3 (c) |
| CR43·C4(g) | a half-placed part is kept | as C4(a), but before Done also `Extension 2 · not placed` picked and one click at (600, 100) | `illustrationPointsSet` called once (part 1 only); the status reads `Saved. Extension 2 still needs its points.`; the handle `Extension 2 · start` is shown and `drawnAt` of it is (600, 100) | PX3 (b) (drafts of what was not stored are kept) |
| CR43·C4(h) | two still missing | `reads(place([width, part(1), part(2), part(3)]), place([width, placedPart(1, { x: 0.2, y: 0.1 }, { x: 0.4, y: 0.1 }), part(2), part(3)]))`; clicks (200, 100), (400, 100); Done | the status reads exactly `Saved. Extension 2 and 1 more still need their points.`; `Extension 2 · not placed` pressed | PX3 (b); §6 v28 |

### Unit test commands
- `cd apps/desktop && npx vitest run src/features/workspace`
- `npm run typecheck`

## Closing gate (once, after the last unit; master_plan_corrections.md §9)
Run these one after the other, never in the background, never piped into `head`:
- `cd apps/desktop && npm run build`
- `cargo test --workspace --no-fail-fast` (per crate when one command exceeds 10 minutes, each run listed in the
  handoff; `master_plan_settings.md` §10 v8, v10)
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo fmt --all -- --check`
- `cd apps/desktop && npm run typecheck`
- `npm test`

Known failures to list, not fix:
- three Vision cut-out tests (`ic4_c4c`, `ic4_c4d`, `id1_c2b`) fail on a Mac whose Apple model file does not load
  (CR35 Review log);
- the sandbox may refuse `/bin/ps` for `cr18_smooth_updates` (CR38, CR41 Review logs).

## Guide files (flow §7A)
- `docs/guide/02_architecture.md` §Dimension illustrator, the paragraph on `PlacePoints.tsx`:
  - the drawing, its lines and handles sit in one `.place-frame` at `shownRect` (the same rect `toNormalised` maps
    into), measured again on resize;
  - Done reads the points again after a store and stays open once on the first line or part without a place (CR43);
  - `illustration_points_get` lists a part's stored human points while the parts line is unplaced (CR43).
- `docs/guide/03_rules_and_principles.md` §Dimension illustrator rules, one line: **A line's name for the owner is the
  Lines list's** (CR43). It comes from `place::line_name` with the fields' labels (`ResearchService::field_labels`),
  never from an empty labels map. A new place that names a line uses it.
- `docs/guide/04_change_impact.md` §Dimension illustrator, two rows:
  - **Place points' layout (`workspace.css` `.place-*`, `PlacePoints.tsx` `.place-frame`) ↔ `toNormalised` /
    `shownRect`.** What breaks: handles drawn away from the clicks while the stored points are right. Test:
    `npx vitest run src/features/workspace/__tests__/cr43_place_points.test.tsx`.
  - **A line's name (`place::line_name`) ↔ every reader of `ExampleLine.name` / `TryLine.name` (the crossing notes,
    As published, the setup call) and `PlaceLine.name`.** What breaks: field keys in Settings' notes. Test:
    `cargo test -p psm-research --test engine -- cr43_`.

## Review mode
The reviewer runs, once:
- `cargo test -p psm-research --test engine -- cr43_ cr38_set_view_examples:: cr40_cut_at_crossings::`
- `cd apps/desktop && npx vitest run src/features/workspace`

The implementer's full-suite stamp stands. Only B1–B4 block.

Also check, by reading:
- `place_parts`, `settled_placements`, `illustration_points_set` / `_reset` and `replace_points` are unchanged in the
  diff.
- `PartsPlacement::Placed` is listed as before.
- `toNormalised`'s results are unchanged (`id3_c24a` not edited).
- No `ExampleLine` / `TryLine` name is built with an empty labels map.
- Done with nothing stored closes without a read.
- The declared re-derivations are exactly those listed.

## Manual try-out (the narrative is built from this)
On the work Mac, with its real data.
1. Open the extending table session whose "flat front extended" drawing needs points ("Show where each extension
   starts and ends").
2. Make the window narrow and tall, then open Place points. Tap where Extension 1 starts and ends on the tabletop. The
   handles and the line appear exactly where you tapped. Resize the window: they stay on the tabletop.
3. Click Done. Place points stays open on Extension 2 and says "Saved. Extension 2 still needs its points."
4. Click Done again: it closes. Open Place points again: Extension 1 is placed (no "not placed"), and Reset points
   works on it.
5. Place Extension 2 and click Done: it closes, and the drawing leaves Needs points.
6. Settings → Dimensions → Tables → "flat front extended": if the lines cross on the example drawing, the note reads
   "Extensions and Width + Extensions cross on the example drawing. …", never `measurements.…`.

## Review log

### Implement r1 — 2026-12-11 (codex)
- Built PX2/PX4 in U1: the points view shows stored human ends of each part even while its line is unplaced; one `place::line_name` with field labels names example and Try on lines and their readers. Built PX1/PX3 in U2: the drawing, SVG and handles share a measured `.place-frame` that follows resize; a Done that stores points reads again, stays open once on the first missing line or part, and says what remains.
- Assumptions: used the existing part-list order as the missing order; kept a half-placed draft while dropping drafts just stored; a second Done closes whether or not it stores another point, as §26 rule 3 says. No change to placement or storage semantics.
- Declared re-derivations: `cr38_c3b` expected `ill.width`, now expects `Width`; `id3_c23b`'s later fake read now returns its stored human ends, with the same one-store-and-close outcome. `cr40`'s `ready_table_example` became `pub(crate)`. No other existing test needed a name or Done re-derivation.
- Deviations: the bare root `npm test` in the closing list found no root `package.json`; ran it in `apps/desktop`, where the npm package and all 2,125 tests live. The full Rust suite failed only on the documented three Vision model-load tests and five `cr18_smooth_updates` process-isolation tests; a targeted `cr18_c6a` rerun reproduced its process cleanup assertion. No product deviation.
- Unit checkpoints: `5b3bd6ab` (U1), `7d1d07c8` (U2).

### Review r1 — 2026-12-11 (opus) — APPROVED_WITH_NOTES
- **Gate and perimeter.** Tracker IMPLEMENTED; checkpoints `5b3bd6ab` (U1), `7d1d07c8` (U2) exist.
  `git diff --stat 5b3bd6ab^ 7d1d07c8` = the 14 declared code, test and guide paths (the plan and handoff came in
  `31cb6ea6`). No extra or missing path.
- **Checks (Review mode).** `cargo test -p psm-research --test engine -- cr43_ cr38_set_view_examples::
  cr40_cut_at_crossings::`: 32 passed. `npx vitest run src/features/workspace`: 40 files, 269 tests passed. The
  implementer's full-suite stamp stands (known Vision and `cr18` process-isolation failures only; clippy, fmt,
  typecheck, build green).
- **Verified correct, by reading.**
  - PX2: the `Unplaced(_)` parts branch lists `human[part_key(line, i)]` clamped, origin `human`, else no ends;
    `Placed(segments)` listed as before. `place_parts`, `settled_placements`, `illustration_points_set` / `_reset` and
    `replace_points` are not in the diff. C1(a)–(d) assert exact parts, names, ends, origin and the state/reason.
  - PX4: `place::line_name` is the moved body unchanged; `field_labels()` replaces the three inline copies;
    `lines_on_example` and `try_on` both name with it. No `ExampleLine` / `TryLine` name uses an empty labels map. The
    setup call's sum line now falls back to the labelled `l.name`. C2(a) pins the crossing names (no longer circular),
    C2(b) the sum and parts lines, C2(c) `published_labels`.
  - PX1: `shownRect` is the contract formula; `toNormalised` gives the same results (same offsets, same zero guard;
    `id3_c24a` untouched). One `.place-frame` holds img, svg and handles; measured in a layout effect and on every
    `ResizeObserver` callback, disconnected on unmount. C3(a)–(d) compare `drawnAt` with the clicks for a tall, a wide
    off-corner, a wide-drawing and a resized surface; each fails on the old surface-relative drawing.
  - PX3: nothing stored → closes with no read; stored → `fetchQuery(staleTime 0)`; missing empty → close; else first
    time: `told`, pick `missing[0]`, drop only the stored drafts, §6 v28 text, enabled again; once told → store and
    close. The removed `invalidateQueries(refetchType 'none')` is covered: the read writes the key, and the view reads
    again at every open (`refetchOnMount: 'always'`). C4(a)–(h) assert the calls, the open/closed state, the exact
    texts and the pressed line.
  - Declared re-derivations: exactly `cr38_c3b` (`W` → `"Width"`) and `id3_c23b` (later read carries the stored ends);
    plus `ready_table_example` → `pub(crate)`. `cr40` also made `LEG` `pub(crate)` (undeclared, harmless; note).
  - H1–H8: no external write, no pixel work (CSS layout only), no Tauri dependency in the research changes, no live
    service in the suite.
- **Assumptions** (first missing = service order; half-placed draft kept; second Done closes regardless) agree with
  PX3 and book `08D` §26 rule 3. None contradicts the intention.
- **Notes** (`backlog_corrections/CR43_place_points_parts.md`): the card reason `Show where "<key>" goes` still uses
  an empty labels map (kept by PX5); after the stay-open Done a half-placed part's next click moves its start;
  `cr40`'s `LEG` visibility; the closing gate's bare `npm test`.
