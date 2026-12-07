---
phase: IC2_guide_sets
title: The guide follows the template's sets — one Dimension guide per item type whose sets store only their differences (dimensions, views, a view's shot, lines added, changed or left out), the effective guide of a session from the set the template already chose, set shots as view sources, redraws when the set in use changes, publishing in the effective order, and Settings → Dimensions with a set switcher, Changed/Added marks, Leave out / Bring back and a shot picker by picture grouped by set
difficulty: high
projection: no
depends_on: [IC1_look_and_defects]
blocked_on: none
---
# IC2 — The guide follows the template's sets

**Tracker:** APPROVED (2026-12-07, opus re-review r3: R2-1 resolved as corrected; nothing blocking; 10 earlier notes in `backlog_illustrator/IC2_guide_sets.md`; narrative written)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is the Tracker line of the plan named there.)

## Goal
Book `08D` §16 item 6 (changelog E9), 10G §11–§12, §15 and its note dated 2026-12-07, by master plan illustrator §5
**GS** (guide sets) and the amended IS1, DI5.2, DI5.6, PB.1/PB.3. (U1) storage of a set's guide differences, the
effective-guide mechanism, the set edits in the guide service, cascades. (U2) the session's effective guide from the
set the template chose (`template_placement::session_view`), the illustrator's trigger, runs, cards and redraws reading
it, set shots as view sources, redraws when the set in use changes, publishing in the effective order. (U3) commands,
bindings, Settings → Dimensions: set switcher, marks, Leave out / Bring back, the shot picker by picture. **Not here:**
conditions of the guide's own (the template's set choice is the only choice; 10G §11 rule 3 is not re-implemented),
reordering dimensions, views or lines inside a set, sets in the dev tool's `guide-set` import, the tape (10I).

## How to work this plan (flow.md §10, master plan illustrator §3)
One runner phase of 3 units, in order; after each, its **Unit test commands**, then a `CHECKPOINT (not approved):`
commit of that unit's paths. Row ids `IC2·C<n>(<row>)`; tests named after their row (`ic2_c2b_left_out_dimension`).
Open details: the smallest option consistent with 08D §16 item 6, 10G §11–§12, §15 and master plan §5 GS, recorded
under **Assumptions**. Reviewer notes: `docs/implementation/backlog_illustrator/IC2_guide_sets.md` (new file). **No
test calls OpenAI, Shopify, Capture One, a camera or the phone**: fakes (`ResearchTestSeams`, `FakeImageEdit`,
`FakeCutout`, fake commerce) and recorded fixtures only. **An item type without sets behaves exactly as today**: every
existing `illustrator::` test passes unchanged except the rows IC1 re-derived. The Apple Vision test may fail inside the
Codex sandbox only (environmental); a git `index.lock` refusal is environmental too.

The fixture throughout (as the owner's try-out): item type **Sideboards**, template with shots 1 (front) and 2 (side);
guide Original: dimensions Height, Width, Depth (`custom.height_dimension`, `custom.width_dimension`,
`custom.depth_dimension`), view Front (shot 1: Width bottom, Height right), view Side (shot 2: Depth bottom, Height
right). Template set **"Wide"** = "Width Dimension is greater than 180 cm" (one condition, through the template rules
service) that adds a shot "Side wide" (an added shot, id ≥ 2^40) with its own example photo and replaces shot 1's photo.
The guide's set "Wide": adds dimension Extension (`custom.extension_dimension`), changes Side's shot to "Side wide", adds
an Extension line on Front.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Storage, effective guide, set edits, cascades | 4 | 17 | yes (core, infra) |
| U2 | Session's effective guide, illustrator and publish on it, redraw when the set changes | 4 | 13 | yes (core, research, publish) |
| U3 | Commands, bindings, Settings → Dimensions with sets | 4 | 12 | yes (desktop, frontend) |
| **Total** | | **12** | **42** | |

## Read first (whole milestone)
`docs/process/flow.md` (§4, §4A, §6, §7A, §10) · `master_plan_illustrator.md` (§3, §4.2, §4.4, §4.6, §4.9, §5 GS,
IS1, IS6, DI5.2, DI5.6, PB; **names and contracts are exact**) · book `08D` §5.1, §6.5–§6.6, §7.1, **§16 item 6** ·
`10G` §11 (rules 2, 3, 4, 7), §12 (rules 1–3), §15 and the note at its end · `docs/guide/02_architecture.md`
§Shooting templates, §Dimension illustrator · the IC1 plan (SL: starting lines, `line_add`, `line_set`, refusal).

## Points recorded by planning (each is one sentence in the narrative's "Choices made for you")
- **The guide has no conditions of its own**: the set the shooting template uses for the item is the guide's set too
  (one choice, made once, by the template).
- **In a set, the dimensions, views and lines keep the Original's order**; what a set adds comes after the Original's.
- **A view's name is changed in the Original only**; a set changes a view's shot, not its name (a view the set added
  is named in the set).
- **In the Original, a view's shot may be any shot of the template, including a shot a set added**; in a set, a
  view's shot is one of that set's shots.
- **When the set in use changes and only a view's lines change, the drawing is kept and only its lines are redrawn**
  (a named spot the drawing does not know yet costs one small spots call, about $0.003); when the view's shot changes,
  the drawing goes out of date and is drawn again from the new shot.
- **A drawing of a view the set in use leaves out is kept but not shown or published**; it comes back if the set
  changes back.
- **Deleting a set in Shooting templates also deletes its guide changes.**

## Unit 1 — Storage, effective guide, set edits, cascades

**Unit id:** `IC2·U1` · **Rows:** IC2·C1–C4 · **Changes app files:** yes (core, infra)

### Goal
GS.1 (additive tables and the `illustrations.lines_snapshot` column by `ensure`), GS.2 (`mechanisms::dimension_guide::
effective` and `marked`), GS.3–GS.4 (the set edits of `DimensionGuideService` and shot validity), GS.8 (cascades from
Original removals and from deleting a template set).

### Read first
Master plan §4.9, §5 GS.1–GS.4, GS.8, SL · `crates/infra/src/sqlite/ensure.rs` (`ensure_template_rule_tables`: the
`RULE_SHOT_ID_BASE` seeding; `ensure_illustrator_tables`; `has_column`) · `crates/core/src/{domain/dimension_guide.rs,
services/dimension_guide.rs, mechanisms/template.rs (effective, left_out), services/template_rules.rs (rule_delete),
ports/store.rs}` · `crates/testkit/tests/suite/illustrator/{id2_guide.rs, ic1_guide.rs}` · the template rules tests
that build a set (`crates/testkit/tests/suite/` `cr8_*`, `cr10_*`, `cr20_*` stems).

### Files
New: `crates/testkit/tests/suite/illustrator/ic2_sets.rs`. Edited: `crates/core/src/{domain/dimension_guide.rs,
mechanisms/dimension_guide.rs, services/dimension_guide.rs, services/template_rules.rs (rule_delete cascade),
ports/store.rs}`, `crates/infra/src/sqlite/{ensure.rs, store.rs}` (+ the store impl file of the new methods),
`crates/testkit/tests/suite/{illustrator/mod.rs, p01_storage_identity.rs}`.

### Core mechanisms (the only functions with unit tests)
`mechanisms::dimension_guide::{effective, marked}`.

### Ordered tasks
1. `ensure_guide_set_tables` (GS.1), called beside `ensure_illustrator_tables`; sequences of the three added-row
   tables seeded at `GUIDE_SET_ID_BASE − 1`; `illustrations.lines_snapshot` added when missing; p01's table list.
2. Domain types (§4.9) and `effective` / `marked` (GS.2) with unit tests.
3. Store reads/writes of a set's differences (one transaction per edit); `DimensionGuideService` set edits (GS.3),
   shot validity (GS.4) for the Original's `view_add` / `view_update` too.
4. Cascades (GS.8).
5. Tests.

### Criteria (4 criteria, 17 rows)
Boundary: the full App built by testkit (`TestApp`, fake commerce with the four dimension fields) calling
`DimensionGuideService` and the template rules service through the App's handles; `mechanisms::dimension_guide`
(unit) for C2.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| IC2·C1(a) | store open | a fresh data dir; then the same dir opened again; then a data dir written by the IC1 build (illustrations without `lines_snapshot`) | the four `dimension_guide_set_*` tables of GS.1 exist with those columns; `illustrations.lines_snapshot` exists (`''` on old rows); a second open changes nothing; `p01_storage_identity`'s list contains the new tables | GS.1, master plan §3 (data) |
| IC2·C1(b) | set edits | the first added dimension, view and line of a set | ids ≥ 2^40 (`GUIDE_SET_ID_BASE`), never equal to an Original row's id | GS.1 |
| IC2·C2(a) | `effective` (unit) | the fixture Original; no set; then set "Wide" with no differences | both equal the Original exactly (dimensions, views, lines, references, order) | GS.2, 08D §16 item 6 |
| IC2·C2(b) | `effective` (unit) | "Wide" leaves out Depth | no Depth dimension; Side has only its Height line; Front unchanged | GS.2 |
| IC2·C2(c) | `effective` (unit) | "Wide" leaves out view Side; then instead changes Side's shot to "Side wide" | no Side view; then Side with `container_id` = the added shot's id, its lines unchanged | GS.2 |
| IC2·C2(d) | `effective` (unit) | "Wide" changes Front's Width line to bottom row 1; leaves out Front's Height line; adds Extension and an Extension line on Front (bottom row 0) | Front's lines in order: Width (bottom row 1), Extension (bottom row 0); no Height line on Front | GS.2 |
| IC2·C2(e) | `effective` (unit) | after (d), the Original renames Front to "Front view" and adds a Depth line on Front | the set shows "Front view" and the Depth line (it follows the Original where it did not change it) | GS.2, 10G §11 rule 2 |
| IC2·C2(f) | `marked` (unit) | the set of (b)–(d) | Width line `changed`, Extension and its line `added`, Depth and Front's Height line `left_out` (listed), everything else `original` | GS.2, 08D §16 item 6 (marks) |
| IC2·C3(a) | `set_get`, `set_leave_out`, `set_restore` | leave out Depth in "Wide"; restore it; leave out the set-added Extension | Depth `left_out` then `original`; Extension and its lines deleted (an added row has nothing to come back to) | GS.3 |
| IC2·C3(b) | `set_dimension_add` | `custom.extension_dimension`; again; `custom.designer` (text); `custom.depth_dimension` while it is left out in the set | added; `invalid_value` (already in the set's guide); `not_a_dimension_field`; Depth brought back (no added row) | GS.3, DI1.2 |
| IC2·C3(c) | `set_view_update` | Side → "Side wide"; then Side → shot 2 (the Original's own shot); then Side renamed "Side 2" in the set | the change stores `container_id`; setting the Original's shot clears the change (mark `original`); renaming an Original view in a set → `invalid_value` | GS.3 |
| IC2·C3(d) | `set_view_add` | "Top" on shot 1 in "Wide" (dimensions effective: Height, Width, Depth, Extension) | an added view with starting lines Width bottom row 0, Height right row 0 (SL.2 over the set's dimensions) | GS.3, SL.2 |
| IC2·C3(e) | `set_line_set`, `set_line_add` | Front's Width line → bottom row 1 in "Wide"; set it back to the Original's spec; add Extension on Front; move Extension to a place another effective line holds | change stored, then cleared; Extension bottom on the next free row; `line_place_taken` | GS.3, SL.3, SL.4 |
| IC2·C3(f) | set shot validity | Original Front → "Side wide" (a set's added shot); "Wide"'s Side → a shot "Wide" leaves out; a set id of another item type's template | accepted; `view_source_invalid`; `invalid_value` | GS.4, 08D §16 item 6 |
| IC2·C4(a) | Original removals | `dimension_remove(Depth)`, `view_remove(Side)`, `line_remove(Front's Width line)` with "Wide" holding changes on each | the set rows on them are gone; `set_get("Wide")` lists none of them | GS.8 |
| IC2·C4(b) | template set deleted | delete "Wide" with the template rules service | every `dimension_guide_set_*` row of "Wide" is gone in the same write; illustrations of "Wide"'s added views are deleted (as `view_remove`) | GS.8, master plan §6 (removing a view) |
| IC2·C4(c) | an item type with no sets | every ID2 and IC1 guide row | unchanged (the Original is the guide) | 08D §16 constraint ("old guides keep working") |

### Delegated choices
Store method names · the JSON column encodings · whether `marked` returns one list per entity or a tagged list ·
where the item type of a set is read (`template_rules.template_id` → its template's `item_type`).

### Unit test commands
`cargo test -p psm-core --lib dimension_guide` · `cargo test -p psm-testkit --test suite illustrator::
p01_storage_identity::` · `cargo clippy --workspace --all-targets -- -D warnings`

## Unit 2 — Session's effective guide, illustrator and publish on it, redraw when the set changes

**Unit id:** `IC2·U2` · **Rows:** IC2·C5–C8 · **Changes app files:** yes (core, research, publish)

### Goal
Shaper's finding 5 and GS.5–GS.7, PB amended. `TemplateView.rule_id`; `DimensionGuideService::for_session`; every guide
read of the illustrator (`trigger.rs` ~:198, `run.rs` ~:532, `actions.rs` ~:82 and ~:860) through it; a set's shot is
a valid source (the trigger already finds photos through `session_view`'s effective containers); the set-change
redraw (GS.7); publishing reads the effective guide: today `publish_illustrations` joins `dimension_guide_views`
(`infra/sqlite/store.rs` ~:4935), so a set's added view would never be sent.

### Read first
Master plan §5 GS.5–GS.7, DI5.2, DI5.6, DI5.7, IS1, PB.1, PB.3 · `crates/core/src/{domain/template.rs (TemplateView),
services/template_placement.rs (session_view_at), services/current_shot.rs (template_of), services/template_rules.rs
(settle), services/publish.rs (drawing_partition, frozen_drawings)}` · `crates/research/src/illustrator/{trigger.rs,
run.rs, actions.rs, place.rs}` · `crates/testkit/tests/suite/illustrator/id2_commands.rs` (the App with
`ResearchTestSeams` fakes, `App::research_tick`) · `crates/testkit/tests/suite/illustrator/` ID4 publish rows.

### Files
Edited: `crates/core/src/{domain/template.rs, services/template_placement.rs, services/dimension_guide.rs,
services/publish.rs}`, `crates/infra/src/sqlite/store.rs` (`publish_illustrations` no longer drops views outside
`dimension_guide_views`), `crates/research/src/illustrator/{trigger.rs, run.rs, actions.rs, place.rs}`,
`crates/testkit/tests/suite/illustrator/ic2_sets.rs`, the template view DTO only if it must carry `rule_id`.

### Core mechanisms (the only functions with unit tests)
None beyond U1 (the lines-snapshot comparison is a plain equality).

### Ordered tasks
1. `TemplateView.rule_id` (= `template.rule.map(|r| r.id)`); `for_session` (GS.5).
2. The illustrator reads `for_session` everywhere it read `dimension_guide_get` (GS.6); cards = the effective views.
3. GS.7: on each scan and value event, the view's effective shot (DI5.6 as is) and its lines (`lines_snapshot`).
4. Publish: membership and order from `for_session` (PB.1, PB.3 amended).
5. Tests.

### Criteria (4 criteria, 13 rows)
Boundary: the App (testkit) with `ResearchTestSeams` fakes (`FakeImageEdit` replaying `drawings/sideboard_front.png`
and `sideboard_side.png` with their style usage, `FakeModel` replaying `checks.json` passes, `FakeCutout` as ID2·U3),
`App::research_tick`, the store and the files; publish through the App with fake commerce and the drawings key set (as
ID4). The item's Width value decides the set (190 cm → "Wide"; 120 cm → the Original).
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| IC2·C5(a) | `for_session` | a Sideboards session whose item has Width 190 cm | the guide of "Wide" (Extension present; Side on "Side wide"); `session_view(..).rule_id` = "Wide"'s id | GS.5, 08D §16 item 6 |
| IC2·C5(b) | `for_session` | Width 120 cm; an item type with no template; a template without sets | the Original each time | GS.5 |
| IC2·C5(c) | `for_session` | Width changed from 120 to 190 cm in the open session | the next read gives "Wide"'s guide (the template chose again, 10G §11 rule 4) | GS.5 |
| IC2·C6(a) | trigger and run (App) | Width 190 cm; a photo placed in "Side wide" (the added shot) with an adjusted preview; ticks past the quiet time | one `illustrate` run of kind `draw` for that photo; Side delivered `to_check` with the Depth and Height lines; one style call | GS.6, DI5.2, M-DI4 |
| IC2·C6(b) | run (App) | Width 190 cm with Extension "45"; shot 1's photo ready | Front's WebP has three lines (Width row 1, Height, Extension with "45 cm"); the stored `values_snapshot` holds Extension | GS.6, DI1, M-DI1 |
| IC2·C6(c) | `illustrations_list` (App) | Width 190 cm, a variant of "Wide" that leaves out Side; then that set adds view "Top" | cards: Front only; then Front, Top (effective order); never a Side card while "Wide" is in use | GS.6, IS1 amended |
| IC2·C7(a) | set change, shot differs | Width 190 cm, Side delivered from "Side wide"'s photo and approved; Width changed to 120 cm; Side's Original shot 2 holds a ready photo | Side `out_of_date`, `approved` false; then (auto) one `draw` run for shot 2's photo; `illustrator.out_of_date` logged | GS.7, DI5.6, 08D §16 item 6 |
| IC2·C7(b) | set change, lines differ only | Front delivered and approved under the Original (Width 120 cm, no spots lines); "Side wide" holds no photo; Width changed to 190 cm ("Wide": Width row 1, Extension added, Extension value set) | within one tick: a new `webp_sha` with three lines; **zero** style and check calls; `approved` still true; `lines_snapshot` updated; log `illustrator.redrawn … reason=lines calls=0` | GS.7, 08D §6.5 |
| IC2·C7(c) | set change, a new named spot | "Wide" adds on Side a spots line ("top of the back" → floor) and Side has a drawing with no human points for it | one `place` run: one `spots` call, no style or check call; Side recomposed; a failed spots answer gives `needs_points` and the scan does not queue it again | GS.7, DI4, DI5.2 (R1-1 lesson) |
| IC2·C7(d) | old illustrations | an illustration with `lines_snapshot` `''` (written by the IC1 build), the set unchanged | no recompose, no new `webp_sha`, no event; the snapshot is filled at its next compose | GS.7 |
| IC2·C8(a) | publish (App) | Width 190 cm; Front and "Top" (a "Wide"-added view) approved with WebPs | the confirmation counts 2 drawings sent; `frozen_illustrations` = [Front, Top] in the effective order; both uploaded and written to the drawings field | PB.1, PB.3 amended, M-DI5 |
| IC2·C8(b) | publish (App) | the variant of "Wide" that leaves out Side; Width changed to 190 cm after Side (Original shot 2) was approved | Side is neither sent nor counted "not checked"; Front is sent | PB.1 amended, GS.6 |
| IC2·C8(c) | publish (App) | an item type without sets (ID4's own fixture) | the ID4 publish rows still pass unchanged | 08D §16 constraint |

### Delegated choices
How `for_session` reaches the set id (`session_view` or `template_rules::settle` directly, never a second choice) ·
whether `publish_illustrations` keeps its SQL and the service filters and orders, or the SQL changes · the log line's
exact text beyond `reason=lines calls=0`.

### Notes
- The trigger's container → photo lookup already goes through the effective containers of `session_view`; a set's
  added shot needs no new placement code (shaper's finding 5 is in the guide service's validity, U1, and the reads,
  here).

### Unit test commands
`cargo test -p psm-testkit --test suite illustrator::` · `cargo test -p psm-research --lib illustrator::` · `cargo test
-p psm-research --test engine id2_runs:: id2_after::` · `cargo clippy --workspace --all-targets -- -D warnings`

## Unit 3 — Commands, bindings, Settings → Dimensions with sets

**Unit id:** `IC2·U3` · **Rows:** IC2·C9–C12 · **Changes app files:** yes (desktop, frontend)

### Goal
§4.6 amended commands for the set edits and the shot picker; Settings → Dimensions shows a set switcher like Shooting
templates (Original first, then the template's sets in priority order), the set's guide with Changed / Added marks,
left-out entries faded with Bring back, × = Leave out in a set, and a shot picker with example thumbnails grouped by
set. In the existing style; simple (owner: "simple and easy system to use").

### Read first
Master plan §4.6 (amended), §4.9, §5 GS.3, GS.4, GS.9 · `apps/desktop/src-tauri/src/commands/dimension_guide.rs` ·
`apps/desktop/src/features/settings/{DimensionsSection.tsx, DimensionLineEditor.tsx, SetBar.tsx (the look and the
stepping), TemplatesSection.tsx (marks, Bring back), TemplateExample.tsx}` · `apps/desktop/src/services/
{dimensionGuide.ts, templateRules.ts}` · tests `id3_dimensions_section.test.tsx`, `cr10_set_bar.test.tsx`,
`cr20_set_photos.test.tsx`.

### Files
New: `apps/desktop/src/features/settings/{GuideSetBar.tsx, ShotPicker.tsx, __tests__/ic2_guide_sets.test.tsx}`.
Edited: `apps/desktop/src-tauri/src/{commands/dimension_guide.rs, lib.rs (specta_builder)}`, `apps/desktop/src/
services/{dimensionGuide.ts, bindings.ts (generated)}`, `apps/desktop/src/features/settings/{DimensionsSection.tsx,
DimensionLineEditor.tsx}`, `apps/desktop/src/features/workspace/workspace.css` (the Dimensions settings styles live
there, `guide-*`), `crates/testkit/tests/suite/illustrator/ic2_sets.rs` (C9 rows).

### Core mechanisms (the only functions with unit tests)
None.

### Ordered tasks
1. Commands (§4.6 amended) with DTOs carrying marks; `dimension_guide_shots(item_type)`; bindings regenerated.
2. `GuideSetBar`: read-only stepping through Original and sets (prev/next, a list to jump), shown only when the
   template has sets; the set's sentence ("Sideboards where Width Dimension is greater than 180 cm") and a line
   "Sets are made in Shooting templates".
3. `DimensionsSection` / `DimensionLineEditor` in a set: marks, Leave out / Bring back / "Use the Original's", the set
   commands for add and change; drag-to-reorder hidden in a set.
4. `ShotPicker`: thumbnails grouped by set (Original first), the set's own photo where it replaced one; in the Original
   every group, in a set only that set's group.
5. Tests.

### Criteria (4 criteria, 12 rows)
Boundary: the desktop commands through their service calls on the App (testkit) for C9; the Dimensions section with
Vitest and Testing Library (services mocked at `services/dimensionGuide.ts` and `services/templateRules.ts`) for
C10–C12.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| IC2·C9(a) | `dimension_guide_shots` (App) | the fixture template with "Wide" | groups [Original: shot 1, shot 2 with their examples; "Wide": shot 1 with **the set's replaced photo**, shot 2, "Side wide" with its own example]; a left-out shot is not in its set's group | GS.9, 10G §15 rule 1, 08D §16 item 6 |
| IC2·C9(b) | bindings | `cargo test -p psm-desktop export_bindings` | `bindings.ts` holds every §4.6 set command and `dimension_guide_shots` with their DTOs; `npm run typecheck` passes; without the engine each answers `research_unavailable` like the other guide commands | §4.6 amended, HD5 |
| IC2·C10(a) | `DimensionsSection` | Sideboards with sets "Wide" and "Narrow" | the set bar shows Original first, then Wide, Narrow (priority order); choosing Wide calls `dimensionGuideSetGet(Sideboards, Wide's id)` and shows "Editing set Wide" with its condition sentence | GS.9, 10G §12 rule 2 |
| IC2·C10(b) | `DimensionsSection` | an item type whose template has no sets | no set bar; the screen as in ID3/IC1 | GS.9, 08D §16 constraint |
| IC2·C10(c) | `DimensionsSection` in Wide | the set view of C2(f) | Width line marked Changed, Extension and its line Added, Depth and Front's Height line faded and marked Left out with a Bring back button; unmarked entries carry no mark | GS.9, 08D §16 item 6 |
| IC2·C11(a) | Leave out / Bring back | in Wide: × on Depth; Bring back on Depth; × on Extension | `dimensionGuideSetLeaveOut(Wide, "dimension", Depth)` with no confirmation; `dimensionGuideSetRestore(Wide, "dimension", Depth)`; `dimensionGuideSetLeaveOut(Wide, "dimension", Extension)` | GS.3, 10G §12 rule 3 |
| IC2·C11(b) | the Original | × on a dimension in the Original | the ID3 behaviour (asks first, `dimensionGuideDimensionRemove`) | 10G §12 rule 3, IS6 |
| IC2·C11(c) | add and change in a set | in Wide: Add dimension Extension; Add line Extension on Front; Side's Height line → Side top row 0 | `dimensionGuideSetDimensionAdd`, `dimensionGuideSetLineAdd`, `dimensionGuideSetLineSet` with Wide's id; never an Original command | GS.3 |
| IC2·C12(a) | `ShotPicker` | open the view's Shot picker in the Original | groups "Original" then "Wide", each shot a thumbnail with its number and name; "Wide"'s shot 1 shows the set's photo | GS.9, 08D §16 item 6 |
| IC2·C12(b) | `ShotPicker` | pick "Side wide" for Side in Wide | `dimensionGuideSetViewUpdate(Wide, Side, "Side", Side wide's id)`; Side marked Changed with "Use the Original's" | GS.3, GS.9 |
| IC2·C12(c) | `ShotPicker` | open it in Wide | only "Wide"'s group | GS.4, GS.9 |
| IC2·C12(d) | "Use the Original's" | on Side's changed shot in Wide | `dimensionGuideSetRestore(Wide, "view", Side)` | GS.3 |

### Delegated choices
Component names beyond `GuideSetBar` and `ShotPicker` · whether the bar reuses parts of `SetBar.tsx` · thumbnail size
(the template cards' small size) · where "Sets are made in Shooting templates" links.

### Unit test commands
`cargo test -p psm-testkit --test suite illustrator::` · `cargo test -p psm-desktop export_bindings` · `cd apps/desktop
&& npx vitest run src/features/settings` · `npm run typecheck` · `cargo clippy --workspace --all-targets -- -D warnings`

## Closing gate (once, after the last unit; replaces the template's closing gate)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` ·
`cd apps/desktop && npm run typecheck` · `npm test`.

## Guide files (flow §7A)
`docs/guide/02_architecture.md` §Dimension illustrator (guide sets: tables, `effective`, `for_session`, the set edits)
and §Shooting templates (the guide is the second user of the sets) · `docs/guide/04_change_impact.md`: a row "template
sets (`template_rules`, `template_rule_shots`, `rule_delete`) ↔ the guide's set differences (`dimension_guide_set_*`):
deleting a set deletes its guide changes; a set's shot ids are view sources; `session_view`'s `rule_id` decides the
guide" and the guide tables row (new tables, `lines_snapshot`) · `docs/guide/03_rules_and_principles.md` only if a hard
rule is added (none planned).

## Review mode
The reviewer reads the units in order and runs, once: `cargo test -p psm-core --lib dimension_guide` · `cargo test -p
psm-testkit --test suite illustrator:: p01_storage_identity::` and the template rules stems the cascade touches · `cargo
test -p psm-research --lib illustrator::` · `cd apps/desktop && npx vitest run src/features/settings` · clippy, fmt. The
implementer's full-suite stamp stands. Only B1–B4 block. Also check, by reading: nothing re-implements "narrowest
wins" (the set id comes from the template's choice); every illustrator guide read goes through `for_session`; a set
stores differences only (no copy of an Original row); an item type without sets takes no new path that can change its
outcome. Notes go to `docs/implementation/backlog_illustrator/IC2_guide_sets.md`.

## Manual try-out (the narrative is built from this)
On the work Mac, with the signed build. A drawing costs about $0.02 (low quality) plus $0.003 for the check.
1. Settings → Shooting templates → Sideboards: the set "Width greater than 180 cm" exists (make it if not: condition
   Width Dimension is greater than 180 cm), with its own side shot (Add shot to the set, Replace photo if you like).
2. Settings → Dimensions → Sideboards: the set bar shows Original, then your set. Step to the set.
3. In the set: open the Side view, press its Shot, and pick the set's side shot **by its picture** (the set's group).
   Add the dimension Extension (or another dimension field) and Add line for it on Front. The changed and added
   things are marked; leave out Depth and bring it back.
4. Open a session of a sideboard 190 cm wide: the drawings follow the set (the side drawing comes from the set's side
   shot, Front shows the extra line). Change the width to 120 cm: Front redraws its lines at once (no cost); the side
   drawing goes out of date and is drawn again from the Original's side shot.

## Review log
- 2026-12-07, codex implement r1: Built the guide's set differences (storage keyed by `template_rules.id`,
  `effective`/`marked`, set edits, cascades on Original removals and set deletion), `for_session` through
  `session_view(..).rule_id` (new `TemplateView.rule_id`), the illustrator (trigger, run, actions, Place points) and
  publish on the effective guide, the GS.7 set-change redraws (shot differs → out of date; lines differ → recompose
  with `lines_snapshot`, no call; new named spot → one `place` run), and Settings → Dimensions with the set bar, marks,
  leave out / bring back and the grouped shot picker. Checkpoints `44943711`, `173a1725`, `f1d1e45b`. Assumptions:
  `effective` places set additions after the Original's highest positions; the GS.7 place run is queued regardless of
  `auto`; an empty stored snapshot counts as unchanged; the set UI appears only for templates with sets, and in a set
  dimension fields, Original view names and the reference aside are read-only/hidden. Deviations: files outside a
  unit's list (`infra/sqlite/guide.rs`, `domain/publish.rs` `view_id`, U3's `shot_groups` in core, `lib.rs`'s
  `id2_c29c`); `l1_c13f` and `l3_c8c`'s label-column lists re-derived to allow
  `dimension_guide_set_dimensions.label` (a display name, as ID2 did); the workspace test run was detached because it exceeds the session's 10-minute foreground limit; the
  pre-existing `id2_after::id2_c27c_render_highlight_without_numbers` failure (IC1's TEXT number colour vs the test's
  ink threshold) is not fixed and is proposed for the backlog. Handoff
  `handoffs/implementer/handoff_IC2_guide_sets_implement_r1.md`.
- 2026-12-07, opus review r1: **CHANGES_REQUESTED** (tree `b3a3c8a2`; handoff
  `handoffs/reviewer/handoff_IC2_guide_sets_review_r1.md`). Perimeter = declared paths. Review-mode checks green: core
  `dimension_guide` 10; testkit illustrator + p01 + cr8/cr10/cr20 stems 169; research lib illustrator 5; vitest
  settings 292; clippy; fmt. Verified correct: GS.1 storage and ALTER path; `effective`/`marked`; differences-only
  storage; set edits and shot validity; GS.8 cascades (inside the delete transactions only, never on rule save); no
  second set choice (`session_view.rule_id`); every illustrator guide read goes through `for_session`; publish
  membership and order from the effective guide; GS.7 (a)–(d); commands and bindings; Settings set bar, marks, Leave
  out / Bring back, shot picker; H1–H8. Blocking:
  - **B1-1** the GS.7 `place` run is queued with `auto` off (assumption vs 08D §5.2): gate it on `auto` in
    `actions.rs`;
  - **B2-1** `ic2_c4a` cannot fail without the cascade. Probe: dangling rows are invisible to `set_get`, and a reused
    Original id then shows Left out. Assert the stored set rows in `ic2_sets.rs`;
  - **B4-1** workspace red on the pre-existing `id2_after::id2_c27c` (IC1's TEXT colour vs `< 80` ink): count TEXT
    pixels in `id2_after.rs`.

  Owner card 1: Original guide edits now redraw existing drawings everywhere, published items included (GS.7 does not
  know why the lines changed; probe confirmed). 9 notes in `backlog_illustrator/IC2_guide_sets.md`.
- 2026-12-07, opus fix 1 (round 2): **IMPLEMENTED**. Resolved the three blocking findings, nothing else:
  - **B1-1** `redraw_lines` (`crates/research/src/illustrator/actions.rs`) skips the illustration when a new named spot
    needs a `place` run and `illustrator.auto` is off: no run, no snapshot write; Draw or Redraw composes it. The
    implement-r1 assumption "queued regardless of `auto`" is withdrawn. New test
    `ic2_c7c_auto_off_new_named_spot_queues_nothing` (the C7(c) helper gained an `auto` flag; the two existing C7(c)
    tests pass `true`, unchanged in substance).
  - **B2-1** `ic2_c4a` now counts the set's `dimension_guide_set_changes` rows on the removed ids (3 before the
    removals, 0 after) and its `dimension_guide_set_lines` rows on the removed view and dimension (0 after), by SQL.
  - **B4-1** `id2_after::id2_c27c` counts pixels within ±8 per channel of TEXT `#5C5550` instead of `< 80`;
    `numbered > plain` kept.

  Runs: `ic2_sets` 26 passed; `cargo test -p psm-research` 306 + 460 + 1 passed (suite red item gone);
  `--test suite illustrator::` 88 passed; clippy, fmt, `npm run typecheck` green. No full workspace run: no shared code
  changed (flow.md §4A, fix). Owner card 1 (review r1) is unaffected and still pending. Handoff
  `handoffs/implementer/handoff_IC2_guide_sets_fix_r2.md`.
- 2026-12-07, opus re-review r2: **CHANGES_REQUESTED** (tree `a24c8a44`; handoff
  `handoffs/reviewer/handoff_IC2_guide_sets_review_r2.md`). Perimeter = the 6 declared paths (the `02_architecture`
  GS.7 clause is a sound §7A divergence). Runs: `--test suite illustrator::` green (88 + 2 temporary probes,
  reverted); `cargo test -p psm-research` 306 + 460 + 1; clippy, fmt, typecheck green. B1-1, B2-1, B4-1 resolved as
  corrected. Triage, one MUST:
  - **R2-1** (B1, MUST): with `auto` off, `redraw_lines` leaves the view's `lines_snapshot` unwritten, so
    `redraw_values` (which skips views whose lines differ, waiting for a `place` run) never recomposes it again. Probe:
    Depth 42 → 60, Side still shows 42, `to_check`, no sign (DI5.7, 08D §6.5). Correction: with `auto` off, fall
    through to GS.7 (b)'s no-call recompose, leave the unanswered spot `Unplaced` → `needs_points` "Show where …"
    (as C7(c)'s failed answer), snapshot written; adjust the test and the guide clause.

  DROP: B2-1's `set_lines` half has no non-zero before (backlog). Fix budget spent: the orchestrator decides
  (`FIX2_AUTHORISED` or a card). Review r1's owner card 1 still pending.
- **2026-12-07, orchestrator ruling on re-review r2.** FIX2_AUTHORISED: R2-1 only, exactly as the re-review's
  correction says. With `auto` off, `redraw_lines` must not skip a view that has an unanswered named spot. It falls
  through to GS.7 (b)'s no-call path (`place_lines` → recompose → `store_redrawn(.., "lines")`), leaving the spot
  `Unplaced`, so the card shows `needs_points` "Show where …" with **Place points**, and the snapshot is written so
  value redraws resume. Adjust the code comment and the `docs/guide/02_architecture.md` GS.7 clause. Change
  `ic2_c7c_auto_off_new_named_spot_queues_nothing` to expect `needs_points` with that reason, no run, 0 spots calls,
  and a later value change that is shown on the drawing. Files: `crates/research/src/illustrator/actions.rs`,
  `crates/testkit/tests/suite/illustrator/ic2_sets.rs`, `docs/guide/02_architecture.md`, this plan's Tracker and
  Review log, the fix handoff. Nothing else.
- **2026-12-07, orchestrator answer to review r1's card 1 (Original guide edits redraw existing drawings): (a), as
  built. No code change.** The owner delegated card answers to the intention's direction. 08D §16 item 6 says
  everything a set does not change "follows the Original, including later edits". The owner is tuning guides now and
  needs to see an edit on the drawings without paying for a Redraw. The recompose is free; a new named spot costs one
  spots call (about $0.003) and is gated by `auto`. Nothing reaches the shop behind the owner's back: a published item
  shows "Changed after publishing", and only the owner's Publish replaces its drawings. The narrative states this
  under "Choices made for you", so the owner can still ask for (b).
- 2026-12-07, opus fix 2 (round 3): **IMPLEMENTED**. Resolved R2-1 only, as the orchestrator's ruling says:
  - `redraw_lines` (`crates/research/src/illustrator/actions.rs`) no longer skips a view with an unanswered named spot
    when `illustrator.auto` is off. It falls through to GS.7 (b)'s no-call path (`place_lines` → `recomposed` →
    `store_redrawn(.., "lines")`): the spot's line stays unplaced, the card is `needs_points` "Show where "top of the
    back" is", and the snapshot is written, so `redraw_values` recomposes later value changes. Comment and the
    `02_architecture` GS.7 clause adjusted.
  - `ic2_c7c_auto_off_new_named_spot_queues_nothing` now expects `needs_points` with that reason, runs `[draw]`, 0
    spots calls, the snapshot written, then Depth 42 → 60 shown (`values_snapshot` "60", a new WebP), still no run and
    no call.

  Runs: `ic2_sets` 26 passed; `--test suite illustrator::` 88 passed; `cargo test -p psm-research` 306 + 460 + 1
  passed; clippy, fmt, `npm run typecheck` green. No full workspace run: no shared code changed (flow.md §4A, fix).
  Handoff `handoffs/implementer/handoff_IC2_guide_sets_fix_r3.md`.
- 2026-12-07, opus re-review r3: **APPROVED** (tree `7abfecdd`; handoff
  `handoffs/reviewer/handoff_IC2_guide_sets_review_r3.md`). Perimeter = the 5 paths the FIX2 ruling allows. Runs:
  `--test suite illustrator::` 88 passed (`ic2_sets` 26); `cargo test -p psm-research` 306 + 460 + 1; clippy, fmt,
  typecheck green. **R2-1 resolved as corrected**: with `auto` off, `redraw_lines` falls through to GS.7 (b)'s no-call
  recompose. The spot is left `Unplaced` → `needs_points` "Show where …", and `store_redrawn` writes the snapshot, so
  `redraw_values` recomposes later value changes (DI5.7). No run and no call (08D §5.2). The test asserts that state,
  that reason, the snapshot, and then Depth 60 shown with a new WebP, still with no run or call. The approval kept
  while `needs_points` is safe: `sendable` refuses `NeedsPoints`, so no drawing with a missing line is published.
  No new notes.
