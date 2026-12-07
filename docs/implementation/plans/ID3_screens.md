---
phase: ID3_screens
title: The illustrator's screens — Settings → Dimensions (the guide per item type, dimensions, views and detail views, the line editor on the example, reference drawings), Settings → Illustrator and the drawings field in Shopify settings, the full Dimensions strip with every state and action, the large view with the photo beside it, Place points on the drawing, the Send back popover with its daily counter, Keep as guide with the replace dialog
difficulty: normal
projection: no
implementer: fable
depends_on: [ID2_guide_runs_strip]
blocked_on: none
---
# ID3 — The illustrator's screens

**Tracker:** APPROVED (2026-12-07, opus — re-review r2: APPROVED_WITH_NOTES; R1-1 resolved as written, perimeter exact, no remaining blocking item; r1 notes stay in `docs/implementation/backlog_illustrator/ID3_screens.md`; handoff `docs/implementation/handoffs/reviewer/handoff_ID3_screens_review_r2.md`)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is the Tracker line of the plan named there.)

## Goal
Book `08D` §5 (Settings → Dimensions, Settings → Illustrator), §7 (the full strip, the large view, Place points, Send
back), §8 (Keep as guide) and §10's settings field, on screen, over ID2's commands (master plan §4.6), looking like
the design page `docs/intention/evidence/design/08D_dimension_illustrator.html` (rules in
`docs/intention/evidence/design_handoff.md`). (U1) Settings → Dimensions: the guide, dimensions, views. (U2) the line
editor on the example. (U3) Settings → Illustrator and the drawings field in Shopify settings. (U4) the full strip and
the large view. (U5) Place points, Send back, Keep as guide. **Backend only where ID2 left a gap**, each addition
recorded in the handoff with its reason (none is expected). **Not here:** the drawings field's status pill and the
publish line (ID4: they need ID4's mapping), the tape (10I).

## How to work this plan (flow.md §10, master plan §3)
One runner phase of 5 units, in order; after each, its **Unit test commands**, then a `CHECKPOINT (not approved):`
commit of that unit's paths. Row ids `ID3·C<n>(<row>)`; tests named after their row (`id3_c4a_views_segment`). Open
details: the design page decides; where it is silent, the smallest option consistent with 08D and the existing
Settings screens, recorded under **Assumptions**. Reviewer notes: `docs/implementation/backlog_illustrator/
ID3_screens.md`.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Settings → Dimensions: item type, dimensions, views | 6 | 18 | yes (frontend) |
| U2 | Line editor on the example | 5 | 15 | yes (frontend) |
| U3 | Settings → Illustrator, drawings field | 5 | 15 | yes (frontend) |
| U4 | Full strip, every state, the large view | 6 | 20 | yes (frontend) |
| U5 | Place points, Send back, Keep as guide | 6 | 18 | yes (frontend) |
| **Total** | | **28** | **86** | |

## Read first (whole milestone)
`docs/process/flow.md` (§4, §7A, §10) · `master_plan_illustrator.md` §4.6, §5 IS, KG, §6 · book `08D` §5, §7, §8 ·
the design page (open it in a browser; every text used below is on it) and `design_handoff.md` · the ID2 plan (the
commands and DTOs; `bindings.ts`) · `apps/desktop/src/features/settings/{SettingsPage.tsx, SettingsNav.tsx,
TemplatesSection.tsx, TemplateExample.tsx, WriterSection.tsx, ResearchSection.tsx}` ·
`apps/desktop/src/features/workspace/{PhotoPanel.tsx, DimensionsStrip.tsx (ID2), Stage.tsx}` ·
`docs/guide/02_architecture.md` §Frontend.

## Points recorded by planning (each is one sentence in the narrative's "Choices made for you")
- **The drawings field's "Found / Not found / Not a file list" status comes with publishing (ID4),** because only
  then does the app read that field from the shop; until then the field is a plain text box.
- **Every change in Settings → Dimensions saves at once** and shows "Saved", like the design.
- **Removing a dimension used by lines asks first and names the views.**

## Carried from ID2 (orchestrator 2026-12-07, from the ID2 review notes; build these inside the units named)
- **U4 — cancel a view's first drawing.** A `drawing` card whose view has no illustration row yet still shows
  "Cancel"; it calls `illustration_cancel` with the session and the view's source photo (add the parameter shape the
  command needs if ID2's takes only an illustration id). One row in `id3_strip.test.tsx`.
- **U4 — needs-points words name the spot.** "Show where "<spot>" is" uses the unplaced **spot's** name (e.g. "Seat
  top"), not the dimension's, as C17(c) already says; fix ID2's strip text if it differs.
- **U4 — Use other attempt clears approval** (HD2: you approve the picture you see; a swapped attempt is a different
  picture, the same as a new drawing). Backend change in `illustrator/actions.rs` plus one row beside C19(c).
- Left in the backlog (not this milestone): render-file clean-up under `illustrations/render/`, restarting the quiet
  timer on a second change, scoping the trigger's scan to the session.

## Shared test boundary
Vitest + Testing Library on the component, with the service wrappers (`services/dimensionGuide.ts`,
`services/illustrations.ts`, `services/settings` as used today) mocked at the module boundary; assertions on what the
user sees (role, name, text) and on the wrapper calls and their arguments. Texts in quotes are the design page's,
verbatim. Trace `[rule design]` = the design page is the source.

## Unit 1 — Settings → Dimensions: item type, dimensions, views

**Unit id:** `ID3·U1` · **Rows:** ID3·C1–C6 · **Changes app files:** yes

### Goal
A "Dimensions" section in Settings right after "Shooting templates", per item type: the dimension list (drag to
reorder, label, hint, Required/Optional, remove with usage warning), the views segment ("Front · shot 1"), ＋ with
"New view" / "Detail view of <view>", view rename/source/remove, the reference drawing ("Kept <date>", remove), empty
states.

### Read first
Design page §Settings → Dimensions · `TemplatesSection.tsx` (item-type selection, template containers) · ID2·C3–C5.

### Files
New: `apps/desktop/src/features/settings/{DimensionsSection.tsx, __tests__/id3_dimensions_section.test.tsx}`. Edited:
`SettingsNav.tsx` (section `dimensions` after `shooting-templates`), `SettingsPage.tsx`.

### Core mechanisms (the only functions with unit tests)
None (UI; behaviour tests only).

### Ordered tasks
1. Nav entry and section; the item-type picker as Shooting templates has it.
2. Dimensions list over `dimension_guide_get` / `dimension_guide_fields` and the mutations; each mutation renders the
   returned guide and shows "Saved".
3. Views segment, ＋ menu, view settings, reference drawing block, empty states.
4. Tests.

### Criteria (6 criteria, 18 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| ID3·C1(a) | Settings nav | open Settings | "Dimensions" listed right after "Shooting templates"; selecting it shows the section | 08D §5 [rule design] |
| ID3·C1(b) | section | an item type without a template | "Make a shooting template first" with a link that opens Shooting templates | [rule design] |
| ID3·C1(c) | section | an item type with a template and an empty guide | an empty dimensions list with "＋" and no views segment entries | 08D §5.1 |
| ID3·C2(a) | add dimension | "＋" → pick `custom.width` from the eligible fields | `dimension_guide_dimension_add(item type, "custom.width")` called; the row shows the field's label and "Required"; "Saved" | IS6, 08D §5.1 |
| ID3·C2(b) | add dimension list | eligible fields from `dimension_guide_fields` | only those fields are offered; one already added is not offered again | DI1.2, IS6 |
| ID3·C2(c) | edit dimension | set label "Seat height", hint "Floor to seat top", toggle to "Optional" | `dimension_guide_dimension_update` with those values | IS6 |
| ID3·C2(d) | reorder | drag the second row above the first (keyboard sensor of dnd-kit) | `dimension_guide_dimensions_reorder` with the new order | IS6 |
| ID3·C3(a) | remove dimension | a dimension used by 2 views | a confirm naming both views; confirm → `dimension_guide_dimension_remove`; cancel → no call | IS6, master plan ID3 points |
| ID3·C3(b) | missing field | a dimension flagged `field_missing` | the row says the field is not in the shop | ID2·C6(e) |
| ID3·C4(a) | views segment | views Front (shot 1), "Front · details" (detail of Front, shot 1), Side (shot 2) | segments "Front · shot 1", "Front · details · shot 1", "Side · shot 2" in guide order | [rule design], 08D §5.2 |
| ID3·C4(b) | ＋ menu | press "＋" with Front selected | "New view" and "Detail view of Front" | [rule design] |
| ID3·C4(c) | new view | "New view", name "Back", shot 3 | `dimension_guide_view_add(item type, "Back", container of shot 3, null)`; the new view shows its two default lines | IS6, 08D §5.3 |
| ID3·C4(d) | detail view | "Detail view of Front" | `view_add` with `detail_of` = Front's id and Front's container | IS6 |
| ID3·C5(a) | view settings | rename Front to "Front straight"; change its shot to 2; reorder views | `dimension_guide_view_update` / `views_reorder` with those values | IS6 |
| ID3·C5(b) | remove view | remove Side | a confirm saying its drawings in sessions are removed too; confirm → `dimension_guide_view_remove` | master plan §6 |
| ID3·C6(a) | reference drawing | Front with a reference kept 4 Dec | "Reference drawing" block showing the drawing and "Kept 4 Dec" | KG.1 [rule design] |
| ID3·C6(b) | reference drawing | remove it | `dimension_guide_reference_remove(Front)`; the block shows none | KG |
| ID3·C6(c) | no reference | Side without one | the block says none is kept yet | [rule design] |

### Delegated choices
Exact layout and spacing (design page) · date format of "Kept" (the app's short date).

### Unit test commands
`cd apps/desktop && npx vitest run src/features/settings` · `npm run typecheck`

## Unit 2 — Line editor on the example

**Unit id:** `ID3·U2` · **Rows:** ID3·C7–C11 · **Changes app files:** yes

### Goal
For the selected view: the line list ("Outer edges · bottom · row 2"), the example image (the view's shot example from
the template, else its reference drawing) with the lines drawn, the line form: dimension, "Placed by" Outer edges /
Gap / Named spot, Gap height and pick, Side, row, Direction Straight / Aligned and Flip, named spot ends with floor.

### Read first
Design page §line editor · master plan §5 DI2.1 (spec JSON) · `TemplateExample.tsx` (the example image) · ID2·C5.

### Files
New: `apps/desktop/src/features/settings/{DimensionLineEditor.tsx, __tests__/id3_line_editor.test.tsx}`. Edited:
`DimensionsSection.tsx`.

### Core mechanisms (the only functions with unit tests)
None.

### Ordered tasks
1. Line list and selection (outlined in the list and on the example).
2. The form; each change calls `dimension_guide_line_set(view, dimension, spec)` and renders the returned guide.
3. The example: the template container's example image (`Container.example_*`) or the reference drawing, lines drawn
   from the reference geometry when present, else a schematic placement on the image box (the editor shows rules, not
   measurements).
4. Tests.

### Criteria (5 criteria, 15 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| ID3·C7(a) | line list | Front with extent bottom row 0 (Width), gap bottom row 1 (Leg gap), spots aligned (Seat width) | rows "Outer edges · bottom · row 1", "Gap · bottom · row 2", "Named spot · aligned" with their dimension names (rows shown 1-based) | [rule design] |
| ID3·C7(b) | selection | click the second row | it is outlined in the list and its line is highlighted on the example | [rule design] |
| ID3·C8(a) | Placed by | change Width's line to "Gap" | `line_set` with `{"rule": "gap", "at": 0.10, "pick": "outermost", …}` (defaults) | DI2.1, 08D §5.3 |
| ID3·C8(b) | Gap height | set 25 % and pick "widest" | `line_set` with `at` 0.25, `pick` "widest" | DI2.4 |
| ID3·C8(c) | Gap pick nth | choose "2nd gap" | `pick` `{"nth": 2}` | DI2.4 |
| ID3·C9(a) | Named spot | "Named spot", ends "front left corner of the seat" and "front right corner of the seat" | `line_set` spots with both names; Direction shows "Aligned" selected (default for two names) | DI2.1, IS6 |
| ID3·C9(b) | floor end | set end b to "Floor" | spec `b` = "floor"; Direction "Straight"; "Aligned" disabled | DI2.1 |
| ID3·C9(c) | invalid | the server answers `invalid_value` | the form shows the error next to the field; the list keeps the last saved line | DI2.1 |
| ID3·C10(a) | Side and row | Side "right", row 2 | `line_set` with `side` "right", `row` 1 | DI2.8 |
| ID3·C10(b) | Flip | Aligned line, toggle "Flip" | `flip` true | DI2.6 |
| ID3·C10(c) | Direction | Straight ↔ Aligned on a two-name spots line | `direction` follows the segment | DI2.6 |
| ID3·C11(a) | add line | "＋ Line" choosing Seat height | `line_set(view, seat height, {"rule": "extent", "side": "bottom", "row": 0, …})`; a dimension already in the view is not offered | IS6 |
| ID3·C11(b) | remove line | remove Leg gap | `dimension_guide_line_remove` | IS6 |
| ID3·C11(c) | example image | a view whose container has an example | the image shown; no example and no reference → a plain placeholder with the view name | [rule design] |
| ID3·C11(d) | reference lines | a view with a reference drawing | the reference drawing shown with its kept lines (no numbers) | KG.1 |

### Delegated choices
How the rows are numbered on screen (1-based here) · the schematic drawing of rules on an example photo.

### Unit test commands
`cd apps/desktop && npx vitest run src/features/settings` · `npm run typecheck`

## Unit 3 — Settings → Illustrator, drawings field

**Unit id:** `ID3·U3` · **Rows:** ID3·C12–C16 · **Changes app files:** yes

### Goal
A "Illustrator" section (shown where Research and Writer are shown): "Draw automatically", "Approve before
publishing", "House style" (instruction text, "＋ Example" up to 3, remove), "Numbers" (cm, read-only), "Corrections per
drawing per day", "Models … Edit" (style, check, spots: model, effort/quality, price rows, like Research). Shopify
settings gain the drawings field key input beside "Condition photos key".

### Read first
Design page §Settings → Illustrator · `WriterSection.tsx`, `WriterExamples.tsx`, `ResearchSection.tsx` (models and
prices editor) · `SettingsPage.tsx` (`shop(...)` fields) · master plan §4.5.

### Files
New: `apps/desktop/src/features/settings/{IllustratorSection.tsx, __tests__/id3_illustrator_section.test.tsx}`.
Edited: `SettingsNav.tsx`, `SettingsPage.tsx`. Backend only if missing: an upload of a style example into the research
file store (`illustrator_example_add(path) -> sha`), recorded if added.

### Core mechanisms (the only functions with unit tests)
None.

### Ordered tasks
1. Section over `illustrator_settings_get` / `_save` (field-by-field saves).
2. House style: instruction textarea (reset to the shipped text), examples.
3. Models editor reusing the Research editor's components.
4. Shopify settings: "Dimension drawings key" input, saved with `integration.dimension_illustrations_key`; the
   server's `invalid_value` shown.
5. Tests.

### Criteria (5 criteria, 15 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| ID3·C12(a) | nav | Research shown | "Illustrator" listed after "Writer"; hidden when Research is hidden | [rule design] |
| ID3·C12(b) | toggles | switch "Draw automatically" off; "Approve before publishing" off | `illustrator_settings_save({"auto": false})`; then `{"needs_approval": false}` | 08D §5.5, §4.5 |
| ID3·C12(c) | corrections | set "Corrections per drawing per day" to 3; then 25 | saved 3; 25 shows the server's error | §4.5 |
| ID3·C13(a) | house style | edit the instruction and leave the field | saved `{"style": {"instruction": …}}`; "Reset" restores the shipped text | 08D §5.5 |
| ID3·C13(b) | examples | "＋ Example" with an image file; 3 examples present | the example added (thumbnail); "＋ Example" disabled at 3 | §4.5 |
| ID3·C13(c) | examples | remove an example | saved without it | §4.5 |
| ID3·C14(a) | Numbers | — | "Numbers" shows "cm" and the text "Centimetres, plain number — "120 cm"." with no control | 08D §5.4 [rule design] |
| ID3·C14(b) | Models | "Edit" | the style model (gpt-image-2, quality), check and spots (model, effort) and the price rows editable like Research | §4.5 [rule design] |
| ID3·C14(c) | Models | save a blank model | the server's error shown, nothing else changes | §4.5 |
| ID3·C15(a) | Shopify settings | type "custom.test_illustration_drawings" in "Dimension drawings key" and save | the integration patch carries `dimension_illustrations_key` | §4.5, 08D §10 |
| ID3·C15(b) | Shopify settings | the same key as "Condition photos key" | the error "invalid value" shown on the field | §4.5 |
| ID3·C15(c) | Shopify settings | the key empty | saved empty (no drawings field) | 08D §10 |
| ID3·C16(a) | engine missing | `illustrator_settings_get` answers `research_unavailable` | the section shows the research-unavailable message used by Research | HD5 |
| ID3·C16(b) | load | slow load | a loading state, no flicker of defaults | [rule design] |
| ID3·C16(c) | save failure | `_save` rejects | the field reverts and a toast says it was not saved | [rule design] |

### Delegated choices
The field's label wording beside "Condition photos key" ("Dimension drawings key") · thumbnail size.

### Unit test commands
`cd apps/desktop && npx vitest run src/features/settings` · `npm run typecheck` · `cargo test -p psm-testkit --test
suite illustrator::` (only if a backend command was added)

## Unit 4 — Full strip, every state, the large view

**Unit id:** `ID3·U4` · **Rows:** ID3·C17–C22 · **Changes app files:** yes

### Goal
Replace ID2's simple strip with `DimensionCard` per state of 08D §7.1 (texts, pills, actions exactly as the table),
"Draw" on a removed card, the large view `DimensionStage` (the drawing large, Drawing/Photo switch, the reason line,
"Drawn without style — …", the stage buttons with Approve the only dark button).

### Read first
08D §7.1 · design page §strip, §stage · master plan §5 IS1–IS4 · ID2's `DimensionsStrip.tsx`, `Stage.tsx`.

### Files
New: `apps/desktop/src/features/workspace/{DimensionCard.tsx, DimensionStage.tsx, __tests__/id3_strip.test.tsx}`.
Edited: `DimensionsStrip.tsx`, `PhotoPanel.tsx` / `Stage.tsx` (opening the large view), `workspace.css`.

### Core mechanisms (the only functions with unit tests)
None.

### Ordered tasks
1. Card per state with the actions of 08D §7.1's table.
2. Large view with the photo switch and actions.
3. Tests.

### Criteria (6 criteria, 20 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| ID3·C17(a) | card `waiting` | Front waiting, shot 1 | "Front", "waiting for shot 1"; no action | 08D §7.1 [rule design] |
| ID3·C17(b) | card `drawing` | Side drawing | "Drawing…" with progress dots; "Cancel" → `illustration_cancel` | 08D §7.1, IS4 |
| ID3·C17(c) | card `needs_points` | unplaced "Seat top" | the pill "Needs points"; the unplaced line dashed in amber; text "Show where "Seat top" is"; actions Place points, Remove only | 08D §7.1 [rule design] |
| ID3·C17(d) | card `needs_check` | reason + other attempt available | pill "Needs check"; the reason; actions Approve, Use other attempt, Send back, Redraw, Remove | 08D §7.1 |
| ID3·C18(a) | card `to_check` | — | pill "To check"; actions Approve, Place points, Send back, Redraw, Remove, Keep as guide | 08D §7.1 |
| ID3·C18(b) | card approved | `to_check` + approved | pill "Approved" with a check mark; actions Unapprove, Place points, Send back, Redraw, Remove, Keep as guide | 08D §7.1 |
| ID3·C18(c) | card `out_of_date` | old WebP | pill "Out of date"; the drawing faded; actions Redraw, Remove | 08D §7.1, DI5.6 |
| ID3·C18(d) | card `failed` | reason "The piece could not be cut out of the photo" | pill "Failed"; the reason; Redraw, Remove | 08D §7.1 |
| ID3·C19(a) | removed | a removed view | an empty card with "Draw" → `illustration_draw(session, view)` | IS4, 08D §7.1 |
| ID3·C19(b) | Remove | Remove on any card | asks first; confirm → `illustration_remove` | 08D §7.1 |
| ID3·C19(c) | Use other attempt | click | `illustration_use_other` | IS3 |
| ID3·C20(a) | large view | click Front's card | the large view with the drawing; "Drawing" / "Photo" switch shows the source photo | 08D §7.1 [rule design] |
| ID3·C20(b) | large view | a code drawing with reason "no key" | "Drawn without style — no key" under the stage | [rule design], DI3.5 |
| ID3·C20(c) | large view buttons | a `to_check` drawing; a `needs_points` drawing | Place points, Send back, Redraw, Keep as guide, Remove, Approve with Approve the only primary (dark) button; for `needs_points` "Show where "<name>" is" with Place points primary | [rule design] |
| ID3·C20(d) | large view | Esc / close | back to the session, the strip unchanged | [rule design] |
| ID3·C21(a) | strip order | 3 views incl. a detail view | cards in guide order | IS1, 08D §6.7 |
| ID3·C21(b) | strip visibility | the item type has no view and no illustration | no Dimensions section | 08D §7.1 |
| ID3·C21(c) | event | `illustrations_changed` for this session | the cards update without closing an open large view | IS8 |
| ID3·C22(a) | keyboard | Tab to a card, Enter | opens the large view; actions reachable by keyboard | [rule design_handoff] |
| ID3·C22(b) | accessibility | the pills | each pill has its state as accessible text | [rule design_handoff] |

### Delegated choices
Card sizes, fade level, motion (design page) · where the large view mounts (over the stage like photos).

### Unit test commands
`cd apps/desktop && npx vitest run src/features/workspace` · `npm run typecheck`

## Unit 5 — Place points, Send back, Keep as guide

**Unit id:** `ID3·U5` · **Rows:** ID3·C23–C28 · **Changes app files:** yes

### Goal
`PlacePoints` (08D §7.2: on the drawing, the line's two ends as handles, drag or click, "1 of 2 · Seat height",
"Reset points", "Cancel", "Done"), `SendBackPopover` (08D §7.3: "Send back to the illustrator", the note, "2 of 5
today"), `KeepAsGuideDialog` (08D §8: toast on first keep; "Replace the reference drawing for Front?" with "Keep
current" / "Replace").

### Read first
08D §7.2, §7.3, §8 · design page §Place points, §Send back, §Keep as guide · master plan §5 IS5, DI5.8, KG.1.

### Files
New: `apps/desktop/src/features/workspace/{PlacePoints.tsx, SendBackPopover.tsx, KeepAsGuideDialog.tsx,
__tests__/id3_place_send_keep.test.tsx}`. Edited: `DimensionStage.tsx`, `DimensionCard.tsx`. Guide:
`docs/guide/02_architecture.md` §Frontend (the Dimensions screens), `docs/guide/04_change_impact.md` (row: the strip's
states follow `IllustrationState`).

### Core mechanisms (the only functions with unit tests)
The mapping from pointer position on the displayed drawing to normalised drawing coordinates (pure function).

### Ordered tasks
1. Place points over the large view's drawing: handles, live line, click-to-place order (end 1, end 2), Done → one
   `illustration_points_set` per changed line; Reset points → `illustration_points_reset`.
2. Send back popover with the counter from the list DTO (`corrections_today` / `max_corrections`).
3. Keep as guide with the toast and the replace dialog.
4. Tests; guide files.

### Criteria (6 criteria, 18 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| ID3·C23(a) | Place points | open on Side, one unplaced line (Seat height) | the drawing large with two handles; "Side · Seat height"; "Drag the two ends, or click where each end goes."; "Reset points", "Cancel", "Done"; no value shown, only names | 08D §7.2 [rule design] |
| ID3·C23(b) | click to place | click two spots on a 1000×1000 displayed drawing at (700, 410) and (700, 920) | Done → `illustration_points_set(id, line, [0.7, 0.41], [0.7, 0.92])` | IS5, HD3 |
| ID3·C23(c) | drag | an aligned line: drag end 1 by (+50, 0) displayed px on a 500 px wide view of the drawing; a straight right-side line: drag an end sideways | `a.x` sent moves by 0.1 (normalised); the straight line stays drawn vertical (only its length changes) | IS5, DI2.6 [rule design] |
| ID3·C24(a) | coordinate map (pure) | displayed rect with letterbox offsets; a point outside the drawing | normalised inside 0..1 (clamped) | IS5 |
| ID3·C24(b) | Reset points | press "Reset points" on a human line | `illustration_points_reset(id, line)` | IS5 |
| ID3·C24(c) | Cancel | move handles, press "Cancel" | no call; handles back | 08D §7.2 |
| ID3·C25(a) | several lines | a view with two unplaced lines (Seat height, Arm height) | a list "1 of 2 · Seat height" with next/previous, then "2 of 2 · Arm height"; Done sends both | 08D §7.2 [rule design] |
| ID3·C25(b) | photo for reference | the Drawing/Photo switch while placing | the photo shown; handles stay on the drawing (placing only on the drawing) | 08D §7.2 |
| ID3·C26(a) | Send back | open | "Send back to the illustrator"; "Say what is wrong in the drawing. Numbers come from the fields and cannot be changed here."; "2 of 5 today" from the DTO | 08D §7.3 [rule design] |
| ID3·C26(b) | Send back | note "the left armrest is missing", Send | `illustration_send_back(id, note)`; the popover closes; the card shows drawing | DI5.8 |
| ID3·C26(c) | Send back | empty note | Send disabled | DI5.8 |
| ID3·C27(a) | limit | `corrections_today` = `max_corrections` | Send disabled with "5 of 5 today"; a `correction_limit` answer shows its message | DI5.8 |
| ID3·C27(b) | failure | `illustration_send_back` rejects with another error | the note stays, the error shown | [rule design] |
| ID3·C28(a) | Keep as guide, first | answer `Kept` | a toast "Kept as the Front guide for Dining tables" | KG.1 [rule design] |
| ID3·C28(b) | Keep as guide, existing | answer `NeedsConfirm` | dialog "Replace the reference drawing for Front?" with "Keep current" / "Replace" | KG.1, 08D §8 |
| ID3·C28(c) | replace | "Replace" | `illustration_keep_as_guide(id, true)`; the toast | KG.1 |
| ID3·C28(d) | keep current | "Keep current" | no second call | KG.1 |
| ID3·C28(e) | Keep as guide offered | a `needs_check` card; a `removed` card | no "Keep as guide" action on either | 08D §7.1, KG.1 |

### Delegated choices
Handle look, live-line style, toast duration (design page) · whether Done sends one call per line or one per changed
line (per changed line here).

### Unit test commands
`cd apps/desktop && npx vitest run src/features/workspace` · `npm run typecheck`

## Closing gate (once, after the last unit; replaces the template's closing gate)
One command after the other: `cd apps/desktop && npm run build` · `cargo test --workspace` · `cargo clippy --workspace
--all-targets -- -D warnings` · `cargo fmt --all -- --check` · `cd apps/desktop && npm run typecheck` · `npm test`.

## Review mode
The reviewer reads the units in order and runs, once: `cd apps/desktop && npx vitest run src/features/settings
src/features/workspace` · `npm run typecheck`; `cargo test -p psm-testkit --test suite illustrator::` only if a backend
command was added. The implementer's full-suite stamp stands. Only B1–B4 block. Also check, by reading: no screen
writes a number into a drawing or sends one in a note; every action button maps to the §4.6 command 08D §7.1 names;
texts match the design page. Notes go to `docs/implementation/backlog_illustrator/ID3_screens.md`.

## Manual try-out (the narrative is built from this)
Uses the real model key; each drawing about $0.07–0.08.
1. Settings → Dimensions: pick "Dining chairs", add Width, Height and Seat height; on the Front view the two lines are
   already there; add a Side view on shot 2 with a Named spot line from "top of the seat at its front edge" to Floor.
2. Settings → Illustrator: look at the house style; leave "Approve before publishing" on.
3. Shopify settings: type the drawings field key (for trying, `custom.test_illustration_drawings`).
4. Shoot a chair: the Dimensions strip shows Front and Side drawing, then ready.
5. Open a card: switch Drawing/Photo; press **Place points** and move one end; **Done** — the line moves, no cost.
6. **Send back** with "the backrest is too thin": a new drawing comes; the counter says "1 of 5 today".
7. **Keep as guide** on Front: a toast; do it again: the replace question.
8. Settings → Dimensions → Front shows the kept drawing under "Reference drawing".

## Review log
- 2026-12-07 orchestrator (environment): `id1_clearing::id1_c2b_vision_cutout` fails **inside the Codex sandbox only**
  ("failed to load ANE model"); it passes on the host. An implementer or fix session records that one failure as
  environmental in its stamp and **does not BLOCK** on it; the reviewer runs it on the host. A git `index.lock`
  refusal is also environmental: leave the changes uncommitted, say so, and finish with STATE: DONE.
- 2026-12-07 implementer (claude fable, implement r1; the prompt names the actor `codex`, the session ran on Claude):
  - **Built:** U1 Settings → Dimensions, U2 the line editor, U3 Settings → Illustrator and "Dimension drawings key",
    U4 the full strip and the large view, U5 Place points, Send back, Keep as guide. One test per row (86), named
    after the rows; the pointer map `toNormalised` is the one unit-tested mechanism. Closing gate green.
  - **Deviation — backend additions (the plan expected the screens to sit on ID2's commands unchanged):**
    `illustration_cancel_source` (a view's first drawing has no illustration id, so `illustration_cancel(id)` cannot
    reach it), `illustration_points_get` (the delivered WebP has a 16 % margin, the stored points are in the drawing
    layer's frame), `illustration_reference_render` (the kept drawing with its lines for Settings),
    `illustrator_example_add` / `illustrator_examples` (a picked image must reach the file store and be showable),
    card fields `source_photo_id` and `style_note`, view field `item_type`, settings field
    `dimension_illustrations_key` on the integration DTO; and `illustration_use_other` now clears the approval of
    every view sharing the drawing. Tests for these are appended to `crates/research/tests/engine/id2_after.rs`.
  - **Assumptions:** see the handoff (17 listed). The ones a reviewer should look at first: Place points lists only
    the unplaced lines while any is unplaced; a straight line's ends move freely and only the drawn line keeps its
    axis; the `correction_limit` answer is shown as "No corrections left today for this drawing."; the needs-points
    dashed amber line on a card is a mark, not at the line's real place (the list carries no geometry).
  - **Not built (no row asks for it):** dragging a line on the example in the line editor (side and row are set with
    the controls); the amber outline of the differing band on a needs-check drawing (the list carries no band); the
    drawings field's status pill (ID4).
  - **Candidate criteria:** `id3_c19c_use_other_attempt_clears_approval`, `id3_c17b_cancel_the_first_drawing_of_a_view`,
    `id3_c23_points_get_is_in_the_frame_points_set_takes`, `id3_c13b_style_example_stored_and_listed` (engine);
    `id3_c17b_first_drawing_is_cancelled_by_its_source_photo`, `id3_c18a_approve_is_not_offered_when_approval_is_off`
    (strip); the large view holds back the workspace's own keys (asserted inside `id3_c22a`).
- 2026-12-07 review r1 (opus) — **CHANGES_REQUESTED**, one blocking finding:
  - **R1-1 (B1, route production).** The `needs_points` words name the dimension, not the spot. `wordsOf`
    (`DimensionCard.tsx`) builds `Show where "${card.unplaced[0]}" is`, but the card's `unplaced` carries the view's
    **line names** (the dimension label: `line_name` in `illustrator/actions.rs`, api doc "the names of the view's lines
    that could not be placed"); the spot name is only in `card.reason`, which the engine sets to exactly
    `Show where "<spot>" is` (`place::show_where(first_missing_spot)`, proven by `id2_c19b_spot_not_found_needs_points`).
    A chair's Side card says `Show where "Seat height" is` instead of `Show where "top of the seat at its front edge" is`,
    on the card and in the large view. Authority: rows C17(c) and C20(c), "Carried from ID2" U4 bullet 2, 08D §7.1.
    The row test passes only because its fixture puts a spot name in `unplaced`. Correction: for `needs_points` show
    `card.reason` (fallback to the present generic text when it is null); in `id3_strip.test.tsx` give C17(c) and C20(c)
    the DTO's real shape (`unplaced: ['Seat height']`, `reason: 'Show where "Seat top" is'`) and assert the spot text.
    Files: `apps/desktop/src/features/workspace/DimensionCard.tsx`, `…/workspace/__tests__/id3_strip.test.tsx`
    (and `id3_place_send_keep.test.tsx` only if a fixture there depends on it).
  - **Verified correct:** committed paths = declared files (range `333aa7c1^..728771f3`); vitest settings+workspace
    47 files / 333 tests green, typecheck clean, `cargo fmt --check` clean, `--test suite illustrator::` 24 passed,
    `psm-research --test engine id2_after::` 26 passed, `psm-desktop --lib id2_c29c` passed. Every other row's code and
    test read: card states/pills/actions match 08D §7.1 (Approve kept on needs-check with approval off, HD2); every
    action maps to its §4.6 command; Place points sends normalised drawing-frame points and never a value; Send back
    counter/limit/error; Keep as guide toast/dialog/no second call; Settings → Dimensions, line editor specs
    (DI2.1 defaults, 1-based rows), Illustrator field-by-field saves with revert, drawings key on the integration patch
    and its refusal on the field. Backend additions thin over services (H8), no external write (H1), no RAW touched
    (H2). Assumptions 1–17: none contradicts 08D. Texts spot-checked against the design page.
  - Notes → `docs/implementation/backlog_illustrator/ID3_screens.md`.
- 2026-12-07 implementer (claude fable, fix 1 / round 2):
  - **R1-1 resolved as written.** `wordsOf` (`DimensionCard.tsx`) returns `card.reason` for `needs_points`, with the
    generic "Show where the line goes" kept for a null reason; the card and the large view both read `wordsOf`, so
    both now say the engine's `Show where "<spot>" is`. `card.unplaced` is no longer read for the words.
  - **Tests.** `id3_c17c_needs_points_card` and the `needs_points` half of `id3_c20c_…` now carry the DTO's real
    shape (`unplaced: ['Seat height']`, `reason: 'Show where "Seat top" is'`) and assert `Show where "Seat top" is`.
    Red before the production edit (both showed `Show where "Seat height" is`), green after. No test added.
  - **Judgment calls.** (1) When the engine finds no spot name it sends "Place the points of a line" as the reason;
    the card shows that text as it comes (the correction says show `card.reason`). (2) `id3_c22b`'s fixture still has
    `unplaced: ['Seat top']`; it asserts pills only, does not depend on the words, and was left alone.
    `id3_place_send_keep.test.tsx` needed no change (its `needs_points` cards assert nothing about the words).
  - **Runs.** `npx vitest run src/features/workspace` 20 files / 154 tests passed; `npm run typecheck` clean;
    `cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets -- -D warnings` exit 0. No Rust file
    and no shared code changed, so the Rust suite was not run again (implement r1's stamp stands for it).
- 2026-12-07 reviewer (opus, re-review r2): **APPROVED_WITH_NOTES.**
  - **Perimeter.** `git show --stat f2ec096f`: `DimensionCard.tsx`, `id3_strip.test.tsx`, this plan (Tracker line +
    Review log entry), the fix handoff. Exactly the files R1-1 allowed; nothing else.
  - **R1-1 resolved.** `wordsOf` returns `card.reason` for `needs_points` (fallback "Show where the line goes"); the
    card and `DimensionStage` are its only callers. The engine's single `NeedsPoints` site
    (`place.rs::view_outcome`) always sets a reason: `show_where(spot)` or "Place the points of a line" (plus
    "; unknown unit" when DI1.5 applies), so the fallback is a guard only. C17(c) and C20(c) fixtures now carry the
    DTO's shape (`unplaced` = line names, `reason` = spot text) and the old code would render `"Seat height"` — the
    rows can fail on the wrong outcome.
  - **Runs (once, tree `2342efdb`, clean).** vitest `id3_strip` + `id3_place_send_keep` 2 files / 40 tests passed;
    `npm run typecheck` clean; `cargo fmt --all -- --check` exit 0; `cargo clippy --workspace --all-targets -- -D
    warnings` exit 0. No Rust file changed, so no Rust test was re-run; implement r1's full-suite stamp stands.
  - **Triage.** No blocking item remains; nothing to classify. No new notes; the six r1 notes stay in the backlog.
