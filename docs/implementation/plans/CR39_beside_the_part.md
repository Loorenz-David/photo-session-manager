---
phase: CR39_beside_the_part
title: A line can stand beside the part it measures — "Beside the part" is a line side stored beside the line's side, which stays its fallback; on each piece the line is drawn on the side nearer to what it measures (its ends, or for a whole-piece line where the piece reaches furthest), the fallback in a dead zone about the middle, never with a call; the landed side is kept with the ends and takes that side's next free row; the example drawing, As published and Try on show it; a switch recomposes unpublished drawings with no call, leaves published ones untouched and never asks the example call again; sets change it; the setup agent proposes it and the line card offers it with a hint; existing lines and drawings unchanged
difficulty: high
projection: no
depends_on: [CR38_set_view_examples]
blocked_on: none
---
# CR39 — A line can stand beside the part it measures (changelog E23; book `08D` §23 rules 1–5)

**Tracker:** APPROVED (2026-12-10, opus: review r1 APPROVED_WITH_NOTES; perimeter = the handoff's declared paths across `c5dc7588`, `7f45c220`, `98ba5e6e`, `460523a9`; Review-mode commands all green (core `domain::dimension_guide` 11 incl. cr39 3, illustrate engine cr39_ 5, research `illustrator::place` 11 incl. cr39 6, research engine cr39_/cr37_/va4a_ 75, UI cr39 8); all 46 rows have a boundary test that fails on a wrong outcome; Review-mode reading checks hold; no `LAYOUT_VERSION` change; H1–H8 hold; 4 notes in `backlog_corrections/CR39_beside_the_part.md`.)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of `plans/CR38_set_view_examples.md`: APPROVED on branch `feature/settings-kit`.)

## Goal
`master_plan_corrections.md` §5 **BE** (BE1–BE10): (U1) how Beside is stored and validated (BE1), what "nearer" is and
the dead zone (BE2), where the side is decided and kept (BE3, BE4), the rows of a line that moved (BE5); (U2) the
example drawing, As published and Try on (BE6), what a switch does on unpublished and published sessions and to the
example call (BE7), sets (BE8); (U3) the setup agent and the drafts (BE9), the line card (BE10); the guide.
**Not here:** publishing (the shop receives the same values; the drawing a published session already has is untouched,
book §23 rule 4); the spots call's and the example call's questions (they keep the fallback side: the measured ends do
not depend on it, BE3 (d)); Across and Aligned lines (no Beside, BE1 (b)); the phone (it shows no drawings); a new
`LAYOUT_VERSION` (BE5: no drawing changes at the update); the window's own canvas (it draws lines between their ends,
BE6 (a)).

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 3 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR39·C<n>(<row>)`. Tests are named after their row (`cr39_c4a_<slug>`).
- **Open details:** book `08D` §23 (rules 1–5), read with §3 "Line", §5.3, §16 rule 4, §20 rule 4, §21;
  `master_plan_corrections.md` §5 **BE**, §4.34, §6 v25, §8 v25; `master_plan_illustrator.md` §5 DI2, GS (GS.3, GS.7),
  LS.7; `master_plan_settings.md` §5 EX, XC (XC.4), TO, SC, DR; then the smallest option. Record each under
  **Assumptions** in the Review log.
- §3's Perimeter rule applies. Existing suites stay green unchanged, except these **declared additions** (each listed in
  the handoff): every struct literal of `GuideLineSpec` and of the engine's `LineSpec` (named in §3 CR39 "Perimeter")
  gains the new fields (`beside: false`; the engine's also `moved: false`); every literal of `LineDraft`, `NewDraft`,
  `DraftPatch`, `DraftProposal`, `ExampleLine`, `LineDraftDto`, `NewDraftDto`, `DraftPatchDto` gains `beside` (false /
  `None`); every call of `redraw_lines` gains its `published` argument; the vitest fixtures of `va3b_fixture.tsx` that
  build a `LineDraft` or `PageLine` gain `beside: false`; `p01_storage_identity.rs`'s exact column list of
  `dimension_line_drafts` (if it lists it) gains `beside`. Any other re-derived test is named in the handoff with the
  reason; no existing assertion on a line's side, row, geometry or rows changes (BE1, BE5: nothing changes without
  `beside`).
- **CR32's plan check judges every new statement** (`cr32_query_plans`): one column on `dimension_line_drafts` read and
  written by the existing statements; no new query shape. Nothing is added to its lists.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR39_beside_the_part.md`.
- **Implementer:** the runner default (Codex; Claude Opus when Codex is out). The plan sets no `implementer:` key: U1
  and U2 are Rust (engine, research, core) and carry the risk; U3's window part is one more option, a hint and two
  patches in the line card that already sends `side` and `row`. **`difficulty: high`:** every failure is silent: a line
  on the wrong side of a piece, two lines on one row, a paid example call on a side change, a published drawing
  recomposed by a switch, an existing drawing changed at the update.
- **Never in the suite:** the network, Capture One, the shop, a real model. The research harness's fakes
  (`crates/research/tests/engine/harness.rs`; `id2_runs.rs` `ill()`, `style`, `check`, `cut`, `shoot`, `draw`; the
  model fake's `reply` / `requests`).
- **The fixtures:**
  - **`bench(cabinet_left)`** (RGB, 400×300, white): a black filled rectangle `x 40..=139, y 40..=259` (the cabinet)
    and one `x 140..=359, y 160..=259` (the seat); `cabinet_left = false` mirrors it (`x ↦ 399 − x`). Its silhouette
    `bench_mask(cabinet_left)` = `Mask` of its black pixels (bbox `x 40..=359`, `y 40..=259`). By BE2 (c) the height's
    reach is the mean x of rows `40..=44` = 89.5 (cabinet left; `w = 319`, `10·d = 495 < 4·w = 1276` → Left) or 309.5
    (mirrored; `10·d = 2695 > 6·w = 1914` → Right).
  - **`pillar(p)`** (a `Mask` of 101×60): row block `x 0..=100, y 50..=59` and a pillar `x = p, y 0..=49` (bbox `x
    0..=100`, `w = 100`; the reach band `y 0..=1` holds only the pillar, so `p` is the reach exactly).
  - **`table_top(top_wider)`** (a `Mask` of 101×101): `x 0..=100, y 0..=9` (a top) and two legs `x 10..=19` and `x
    81..=90`, `y 10..=100`; `top_wider = false` flips it vertically (`y ↦ 100 − y`): the widest rows at the bottom.
  - **`drawn bench(cabinet_left)`** (research rows): `s = ill()`; `s.h.ill.cutout.set(FakeCutout::new(bench_mask(…)))`;
    `s.style(png(&bench(…)))`; `s.check("check:1", "sideboard_front")` (a passing check); `s.shoot(1,
    "sideboard_front")`; `s.draw()`. Front has Width (`extent`, bottom) and Height (`extent`, right) with 45 and 80 cm
    (`id2_runs.rs` `ill_with`). If the check's local backstop refuses the synthesized drawing, the implementer records
    under **Assumptions** which passing answer it used; the rows' outcomes do not change.
  - **`beside(H)`** = `DimensionGuideService::line_set(s.front, <Height dimension>, {"rule": "extent", "side":
    "right", "row": 0, "beside": true})`; **`fixed(H, side)`** = the same without `beside`, at `side`.
  - **`geometry(s)`**, **`drawn(s)`** = `cr34_parts.rs`'s (Front's stored geometry; `place::drawn_view` over it, rows
    stacked); **published** = `cr33_published.rs` `publish` (`published_at`, `published_seq`); **a value change** =
    `s.h.put(…)` then `cr34_parts::value_event(s)`; **the log** = `cr34_parts::logged`.
  - **"No call"** = `cr34_parts::all_calls(s)` unchanged and no new `illustrate` run (`s.runs()`), each measured across
    the row's action. **`example_calls(s)`** = the model fake's requests with stage `Example` (as
    `va5a_example_call.rs`).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The spec's `beside` and its validation, the side landed per piece (reach, ends, dead zone), where it is decided and kept with the ends, the rows of a moved line (BE1–BE5) | 5 | 20 | yes (core domain, engine lines/layer, research place/run/actions callers) |
| U2 | A switch on unpublished and published drawings and the example call, sets, the example drawing, As published and Try on (BE6–BE8) | 4 | 13 | yes (research actions/trigger/setup) |
| U3 | The setup agent's proposal, the drafts, the line card; the guide (BE9–BE10) | 3 | 13 | yes (research setup, core drafts, infra ensure/store, desktop commands and bindings, window line card, guide) |
| **Total** | | **12** | **46** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §5 **BE**, §4.34, §6 v25, §8 v25, the v25 notes; §5 **LA** (Across, extension lines,
  sum lines), **NV** (NV1, NV4: `line_entry`), **PD** (PD1 (e)), **VS** (CR38: a set's view).
- `master_plan_illustrator.md` §5 DI2, GS.3, GS.7, LS.7; `master_plan_settings.md` §5 EX, XC.4, TO, SC, DR, RC.
- Book `08D` §23, §3 "Line", §5.3, §16 rule 4, §20 rule 4, §21.
- Code: `crates/core/src/domain/dimension_guide.rs` (`GuideLineSpec` ~37 and its deserializer ~61, `extent` ~253,
  `validate` ~269, `trimmed` ~374, `DraftProposal` ~491, `LineDraft` ~513, `NewDraft` ~537, `DraftPatch` ~552);
  `crates/core/src/services/dimension_guide.rs` (`draft_add` ~57, `draft_update` ~101, `draft_confirm` ~157, `line_move`
  ~258, `new_line_spec` ~1531, `set_line_set` ~743); `crates/core/src/mechanisms/dimension_guide.rs` (`next_free_row`
  ~213, `marked` ~97); `crates/illustrate/src/lines.rs` (`Side` ~9, `LineSpec` ~100, `place` ~316, `layout` ~472);
  `crates/illustrate/src/layer.rs` (`stacked_rows` ~57, `canvas_margin` ~89); `crates/illustrate/src/compose.rs` (~136);
  `crates/research/src/illustrator/place.rs` (`line_spec` ~58, `settled_placements` ~310, `place_lines` ~528,
  `parts_questions` ~569, `geometry_json` ~664, `placements_from` ~712, `drawn_view` ~1069, `compose_view` ~1170);
  `actions.rs` (`recomposed` ~257, `lines_differ` ~322, `redraw_lines` ~339 with `changed_examples` ~406–417 and
  `unanswered` ~426); `trigger.rs` (`scan_session` ~253, its `redraw_lines` call ~265); `run.rs` (`place_lines` ~923);
  `setup.rs` (`setup_schema` ~90, `SetupAnswer` ~157, `accept_answer` ~171, `ExampleLine` ~303, `lines_on_example`
  ~600, `line_move` ~719 (copies ~750–756), `published_drawn` ~888, `setup_render` ~947, the instruction literal ~1488,
  `try_on` ~1771 with `place_lines` / `compose_view` ~1873–1891); `crates/infra/src/sqlite/{ensure.rs
  (ensure_view_setup_tables ~218), store.rs (guide_draft_put ~3043, guide_draft_get ~3050)}`;
  `apps/desktop/src-tauri/src/commands/view_setup.rs` (`LineDraftDto`, `NewDraftDto`, `DraftPatchDto`);
  `apps/desktop/src/features/settings/dimensions/{LineCard.tsx (Side ~169–171, proposal ~185–189), ViewsPage.tsx
  (setSpec ~627, takenRows/firstFree ~640–642, setPlacement ~647, setSide ~664), lineModel.ts, words.ts}`.
- Tests to copy from: `crates/illustrate/tests/engine/cr36_lines.rs` (~265 `stacked_rows`), `layer.rs`'s inline
  `ic1_c3b_stacked_rows`; `crates/research/tests/engine/{id2_runs.rs, cr34_parts.rs (tables, drawn, spots_requests,
  value_event, logged, all_calls), cr33_published.rs (publish), va5a_example_call.rs (fixture, recorded,
  example_calls), va5a_try_on.rs, va4a_setup_call.rs (answer, the schema test ~286–300), cr37_nothing_to_draw.rs}`;
  `crates/testkit/tests/suite/illustrator/ic2_sets.rs`; `apps/desktop/src/features/settings/__tests__/{va3b_fixture.tsx,
  va3b_mocks.ts, va3b_sets_and_preview.test.tsx}`.

## What planning found (verified in code on this branch, 2026-12-10, HEAD 5c2e3585)
- **A side is fixed everywhere.** `GuideLineSpec.side` (one of four) is copied into the engine's `LineSpec` by
  `place::line_spec`'s JSON round-trip; `lines::place` puts an `extent` line's ends on the bbox edge of `spec.side`
  (~342–347); `layout` offsets every Outside Straight line from the bbox edge of `spec.side` (~502–507); an Aligned line
  already picks its side from the piece's middle (~481–499) and an Across line has none (`drawn_layout` ~212).
- **The rows are stacked once per drawing.** `stacked_rows` (`layer.rs` ~57) walks the drawn lines in order and bumps a
  row while `(side, row)` is taken; `drawn_view` (~1069) and `compose` (~136) call it. With `moved` false on every line
  BE5's first pass is this walk unchanged.
- **The geometry is read back with the guide's spec.** `compose_view` writes `geometry_json(placed)` and draws
  `drawn_view(geometry)`, which rebuilds each spec from the guide (`placements_from` → `line_spec`): a side decided in
  `place_lines` is lost unless it is stored with the ends (BE4). `settled_placements` keeps stored entries and places
  only lines without one.
- **A switch reaches drawings through GS.7.** `redraw_lines` (`actions.rs` ~339) recomposes every view whose lines
  snapshot differs, placing all lines again with no call (rule lines, stored spots and example answers, human points);
  `trigger.rs` ~265 calls it for every session, published ones too (PD1 (e)), with `may_queue = auto && !published`.
  `changed_examples` (~406–417) compares the whole spec JSON, so today a side change of an example line drops its
  answer and asks again (XC.4).
- **Old rows serialize the same.** `GuideLineSpec` serializes every optional key with `skip_serializing_if`; a
  `beside` skipped when false keeps `lines_snapshot` (GS.7), `line_entry` (NV4's marks) and the set diffs
  byte-identical, so no drawing is recomposed at the update.
- **The setup schema is strict and flat.** `setup_schema()` lists every top-level property in `required` with
  `additionalProperties: false`; `SetupAnswer` is `deny_unknown_fields`; `va4a`'s schema test compares with
  `setup_schema()` itself, and its fixture answer has no `beside` (read false with `#[serde(default)]`).
- **Drafts are stored by column** (`dimension_line_drafts`, `ensure_view_setup_tables` ~218, `last_proposal` added by an
  ensure step): `beside` follows `last_proposal`.
- **The card.** `LineCard.tsx` shows the Side segmented control only for an Outside line (~169) inside Fine placement,
  and for a proposal (~185); `setSide` (`ViewsPage.tsx` ~664) sends `{side, row: firstFree, number_side: undefined}`
  for a confirmed line and `draftUpdate {side}` for a draft; `setPlacement` (~647) sends `{placement}` only.

## Unit 1 — The side decided per piece

**Unit id:** `CR39·U1` · **Rows:** CR39·C1–C5 · **Changes app files:** yes

### Goal
BE1–BE5: `GuideLineSpec.beside` (old rows unchanged) and its two refusals; the engine's `beside` and `moved`;
`place::reach`, `landed_side`, `land`; `place_lines` decides the side (extent by reach first, others from the ends);
`geometry_json` stores it, `placements_from` and `settled_placements` read it; `stacked_rows`' second pass.

### Files
New: `crates/illustrate/tests/engine/cr39_rows.rs` (and `mod cr39_rows;` in `crates/illustrate/tests/engine/main.rs`),
`crates/research/tests/engine/cr39_beside_the_part.rs` (and `mod cr39_beside_the_part;` in
`crates/research/tests/engine/main.rs`). Edited: `crates/core/src/domain/dimension_guide.rs` (and its inline tests,
C1), `crates/illustrate/src/{lines.rs, layer.rs}`, `crates/research/src/illustrator/place.rs` (and its inline tests,
C2), the declared literal sites of "How to work this plan".

### Core mechanisms
- `place::landed_side` (BE2) — C2 (input → output on the real function, inline in `place.rs`).
- `layer::stacked_rows` (BE5) — C3 (input → output, engine tests).

### Ordered tasks
1. Core (BE1, §4.34): `beside` on `GuideLineSpec` and `Raw`; `validate`'s two refusals; `trimmed` keeps it;
   `is_beside`.
2. Engine (BE1 (d), BE5): `LineSpec.{beside, moved}`; `other_side`; `stacked_rows`' second pass.
3. Research `place.rs` (BE2–BE4): `DEAD_ZONE_TENTHS`, `reach`, `landed_side`, `land`; `place_lines` per BE3;
   `geometry_json` writes `"side"`; `placements_from` applies it; `settled_placements` decides for a Beside entry
   without one.
4. Tests (C1–C5).

### Criteria (5 criteria, 20 rows)
Boundary for C1: `GuideLineSpec` (serde and `validate`), inline in `core/src/domain/dimension_guide.rs`. Boundary for
C2: `place::landed_side` / `place::place_lines` on the masks of "How to work this plan", inline in `place.rs`, with
`spec` = `place::line_spec` of a `GuideLine` built in the test. Boundary for C3: `layer::stacked_rows` on `DrawnLine`s
built as `cr36_lines.rs` ~265 builds them (`drawn` = placed with a label). Boundary for C4–C5: the research harness and
fixtures of "How to work this plan".
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR39·C1(a) | an old spec reads and writes the same | the texts `{"rule":"extent","side":"right","row":0}`, `{"rule":"gap","at":0.5,"pick":"widest","side":"bottom","row":1,"placement":"across"}` read with `serde_json::from_str::<GuideLineSpec>` and written back with `to_string` | `beside` false; each written text has no key `beside` and reads back equal | BE1 (a), book §23 rule 4 ("Existing lines keep their fixed side") |
| CR39·C1(b) | a Beside spec | `{"rule":"extent","side":"right","row":0,"beside":true}` | `beside` true; `validate()` `Ok`; written back with `"beside":true`; `trimmed()` keeps it; `is_beside()` true | BE1 (a), (c) |
| CR39·C1(c) | the two refusals | `beside: true` with `placement: across`; `beside: true` with `direction: aligned` | `validate()` = `Err("a line drawn across has no side to choose")`; `Err("an aligned line has no side to choose")` | BE1 (b), §6 v25 |
| CR39·C1(d) | the engine reads it | `place::line_spec` of a `GuideLine` whose spec is C1(b)'s; and of C1(a)'s first | `beside` true, `moved` false, `side` `Right`; `beside` false, `moved` false | BE1 (d) |
| CR39·C2(a) | a height lands by reach | `bench_mask(true)` and `bench_mask(false)`; Height `extent` spec with `beside`, fallback `Right`; `place_lines` | `Left`, ends `a = (40, 40)`, `b = (40, 259)`, `moved` true; `Right`, ends at `x = 359`, `moved` false | BE2 (b)–(c), BE3 (a), book §23 rule 1 ("for a height its highest point") |
| CR39·C2(b) | the dead zone's edges | `pillar(39)`, `pillar(40)` with fallback `Right`; `pillar(60)`, `pillar(61)` with fallback `Left`; the same extent spec | `Left`; `Right` (fallback); `Left` (fallback); `Right` | BE2 (d) (exact integer comparison) |
| CR39·C2(c) | a width lands by the widest row | `table_top(true)` with Width `extent`, `beside`, fallback `Bottom`; `table_top(false)` with fallback `Top` | `Top`; `Bottom` | BE2 (c), book §23 rule 1 ("for a width its widest row") |
| CR39·C2(d) | other lines land from their ends | `bench_mask(true)`; a `spots` line (fallback `Right`, `beside`) placed with `a = (60, 40)`, `b = (60, 259)` (the spot map); a parts line (fallback `Left`, `beside`, 2 entries) whose model parts (`PartEnds`, normalised on 400×300) run `(0.75, 0.57)–(0.75, 0.67)` and `(0.75, 0.70)–(0.75, 0.83)` (x = 300 px; mid x 300 of bbox x 40..=359: `10·260 = 2600 > 6·319 = 1914`) | the spots line `Left`, its ends unchanged; the parts line `Right`, `moved` true, its segments unchanged | BE2 (b), BE3 (b) |
| CR39·C2(e) | hand ends, no measure | `bench_mask(true)`; the Height extent spec with `beside`, fallback `Left`, and human points `a = (0.85, 0.2)`, `b = (0.85, 0.85)` (normalised, x = 340); a `spots` line with `beside`, fallback `Right`, and no spot answered; the Height spec, fallback `Right`, on an empty mask | `Right`, `moved` true (from the hand ends; the reach would say Left); `Right`, `moved` false (unplaced → fallback); unplaced (`NoOutline`), side `Right` | BE2 (b) (human points are ends), (b) "unplaced → fallback" |
| CR39·C3(a) | no moved line, today's rows | the inputs of `ic1_c3b_stacked_rows` (`layer.rs` ~282) and of `cr36_lines.rs` ~265, every line `moved` false | exactly the rows those two tests assert today (copied, not re-derived) | BE5 (no moved line ⇒ today's rows), Invariant BE5 |
| CR39·C3(b) | a moved line takes the lowest free row | `[Left row 0, Left row 3 (moved)]`; `[Left row 1, Left row 0 (moved)]` | `[0, 1]`; `[1, 0]` | BE5 ("starting at row 0, the first row no line holds") |
| CR39·C3(c) | fixed lines keep their rows first | `[Left row 0 (moved), Left row 0]` | `[1, 0]` (the fixed line keeps 0 though listed second) | BE5 (two passes), book §23 rule 2 |
| CR39·C3(d) | two moved lines in order | `[Right row 0, Left row 0 (moved), Left row 0 (moved)]` | `[0, 0, 1]` | BE5 ("in line order") |
| CR39·C3(e) | a moved parts line | `[Top row 0, parts group g (moved, Top, 2 segments), its total]` | `[0, 1, 1, 2]` | BE5 (a group's segments share a row; its total the next row out) |
| CR39·C4(a) | a bench's height beside its cabinet | `beside(H)`; `drawn bench(true)`; then a second fixture with `drawn bench(false)` | Front `to_check`; `geometry(s)[<Height line>]` has `"side": "left"` and `a.x = b.x = 40`; `drawn(s)`'s Height line has `side` `Left`; mirrored: `"side": "right"`, `a.x = 359`, `drawn` side `Right` | BE3 (a), BE4 (a)–(b), book §23 rule 1 (the owner's benches) |
| CR39·C4(b) | the row follows the side | as C4(a) with the cabinet left, plus Width set `fixed(W, left)` (`{"rule":"extent","side":"left","row":0}`) before the draw | `drawn(s)`: Width `Left` row 0; Height `Left` row 1 | BE5, book §23 rule 2 ("takes that side's next free row there") |
| CR39·C4(c) | no Beside, no change | `drawn bench(true)` without `beside(H)` | no geometry entry has a key `side`; Height's entry `a.x = 359`; `drawn(s)` rows equal the specs' rows (Width 0, Height 0) | BE1 (a), BE4 (a), Invariant BE1 |
| CR39·C5(a) | a recompose keeps the side | C4(a) (cabinet left), then Height 81 cm (a value change) | no call; Front `to_check`; its `webp_sha` changed; Height still `"side": "left"` and drawn `Left` | BE4 (b), Invariant BE4 |
| CR39·C5(b) | hand points decide | C4(a) (cabinet left); `illustration_points_set(<Front>, <Height line>, None, (0.85, 0.2), (0.85, 0.85))` | no call; Height's entry `origin` `human`, `"side": "right"`; drawn `Right` | BE2 (b) ("placed by hand"), book §23 rule 1 |
| CR39·C5(c) | the spots call asks with the fallback | `cr34_parts::tables_undrawn(json!(["50","50"]), false, Some(parts(2)))` with the Extensions line set `beside` (`{"rule":"parts","part":"extension","total":false,"side":"top","row":0,"beside":true}`); `s.styled(1, DRAWING)`, `s.draw()` | the spots request's parts question names side `top` (as without `beside`); the line is placed | BE3 (d) |

### Unit test commands
`cargo test -p psm-core --lib domain::dimension_guide` ·
`cargo test -p psm-illustrate --lib layer` · `cargo test -p psm-illustrate --test engine -- cr39_ cr36_ ic1_ id1_` ·
`cargo test -p psm-research --lib illustrator::place` ·
`cargo test -p psm-research --test engine -- cr39_ cr37_ cr36_ cr34_ id2_`

## Unit 2 — Switches, published drawings, sets, the example and Try on

**Unit id:** `CR39·U2` · **Rows:** CR39·C6–C9 · **Changes app files:** yes

### Goal
BE6–BE8: `side_free` and XC.4's comparison; `redraw_lines`' `published` argument and its skip; the example's lines,
`ExampleLine.side`, `published_drawn` (made `pub`) and Try on on the landed side; sets.

### Files
Edited: `crates/research/src/illustrator/{place.rs, actions.rs, trigger.rs, setup.rs}`,
`crates/research/tests/engine/cr39_beside_the_part.rs` (C6–C9), the declared lines of "How to work this plan".

### Core mechanisms
None (the rows are at the research service and its scan).

### Ordered tasks
1. `place.rs` / `actions.rs` (BE7): `side_free`; `changed_examples` compares it; `redraw_lines(…, published)` skips a
   published view whose changes are only Beside switches; `trigger.rs` passes `published`.
2. `setup.rs` (BE6): `lines_on_example` places a Beside extent line by reach on the example and fills
   `ExampleLine.side`; `published_drawn` (`pub`) lands each line; Try on goes through `place_lines` (no change beyond
   U1).
3. Tests (C6–C9).

### Criteria (4 criteria, 13 rows)
Boundary: the research harness and fixtures of "How to work this plan"; `set` = `TemplateRulesService::rule_add` (as
`va3a_setup_reads.rs` `va3b_carried5`). A **switch** is `beside(H)` (on) or `fixed(H, right)` (off), followed by
`s.h.tick(1_100)` (the scan).
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR39·C6(a) | switched on, unpublished | `drawn bench(true)` (Height fixed right); `illustration_approve(<Front>)`; captured: a switch on | no call; no new run; the log has `illustrator.redrawn illustration=<Front> reason=lines calls=0`; Height `"side": "left"`, `a.x = 40`; Front `approved` true | BE7 (b), book §23 rule 4 ("unpublished drawings … recomposed without one") |
| CR39·C6(b) | switched off again | C6(a)'s state; captured: a switch off | no call; Height's entry has no `side` and `a.x = 359`; drawn `Right` | BE7 (b), BE4 (b) |
| CR39·C6(c) | an example line's switch asks nothing | `va5a_example_call::fixture(true, false)` drawn with the example answered (`recorded()["answer"]`; Front `to_check`); captured: the Leg gap line's spec with `beside: true` (`line_set`), `tick(1_100)`; then its spec back at `side` `top` (a fixed side change), `tick(1_100)` | both: `example_calls` unchanged; no new run; `reason=lines calls=0` | BE7 (a), XC.4 ("its ends or their words"), the planning prompt ("XC.4 must not re-ask on a side change") |
| CR39·C6(d) | an ends change still asks | C6(c)'s state; the Leg gap line's `ends.a.x` 0.271 → 0.25 (`line_set`) with the example answered again; ticks until no run is open | one new `place` run; `example_calls` + 1 | BE7 (a)/(d) (unchanged XC.4) |
| CR39·C7(a) | a published drawing is untouched | `drawn bench(true)`; approve; published; captured: a switch on | Front's `webp_sha`, `geometry` and stored lines snapshot unchanged; no call; no new run; no `session_changes` row past `published_seq`; no `IllustrationsChanged` for the session | BE7 (c), book §23 rule 4 ("published ones are not touched"), §20 rule 4 |
| CR39·C7(b) | drawn on the next composition | C7(a)'s state; Height 81 cm (a value change) | no call; Front recomposed (`webp_sha` changed); Height `"side": "left"`, drawn `Left` | BE4 (c), BE7 (c) ("the next composition … draws the switch"), PD1 (e) |
| CR39·C7(c) | a switch with another change is today's | `drawn bench(true)`; approve; published; Height set `{"rule":"extent","side":"right","row":0,"beside":true,"distance":1}`; `tick(1_100)` | no call; Front recomposed (`reason=lines calls=0`); Height drawn `Left` | BE7 (c)–(d) (only a pure switch is skipped) |
| CR39·C8(a) | a set changes it | `set`; `set_line_set(set, s.front, <Height>, <beside spec>)` | `set_get(TYPE, set).guide`'s Height line has `beside` true and its mark is `changed`; `get(TYPE)`'s Height line has no `beside` | BE8, book §23 rule 5 |
| CR39·C8(b) | a set's line lands on the set's example | C8(a)'s state; the set's view `v` = CR38's `set_view(s.containers[0])` with Height `beside` on it (`set_line_set(set, v, …)`); the set's example made from `bench(true)` (`ready(v, containers[0])` with the style fake answering `png(&bench(true))`); `lines_on_example(v, Some(set))` | Height's `ExampleLine`: `side` `Left`, `ends.a.x = 40/400`, `origin` `rule` | BE6 (a), BE8, VS1 |
| CR39·C9(a) | the example drawing in Settings | Original Front's example made from `bench(true)` (`ready` with the style fake answering it); `beside(H)`; `lines_on_example(s.front, None)` | Height: `side` `Left`, `ends.a.x = 40/400`, `ends.b.x = 40/400`; Width: `side` `Bottom` | BE6 (a), book §23 rule 4 ("show where it lands") |
| CR39·C9(b) | the fallback in the dead zone | as C9(a) with the example from `drawing("sideboard_front")` (a piece whose reach is about its middle) | Height: `side` `Right`, `ends.a.x` = the right bbox edge / width | BE2 (d), BE6 (b), book §23 rule 1 ("the fallback … on the example drawing when they do") |
| CR39·C9(c) | As published | C9(a)'s state; `published_drawn(s.front, None, 400, 300, None)` | Height's `DrawnLine.spec.side` `Left`, `moved` true; Width's `Bottom`, `moved` false | BE6 (b) |
| CR39·C9(d) | Try on | C4(a)'s drawn bench (cabinet left) as the recent piece; `try_on(s.front, None, &[<its illustration>])` | Height's `TryLine` `found` true, `a.x = 40/400` (the landed edge) | BE6 (c), book §23 rule 4 ("Try on recent pieces … show where it lands") |

### Unit test commands
`cargo test -p psm-research --test engine -- cr39_ cr38_ cr37_ cr33_ va3a_ va5a_` ·
`cargo test -p psm-testkit --test suite -- illustrator::`

## Unit 3 — The setup agent, the drafts, the line card; the guide

**Unit id:** `CR39·U3` · **Rows:** CR39·C10–C12 · **Changes app files:** yes

### Goal
BE9–BE10: the schema's `beside`, `SETUP_INSTRUCTION`, `accept_answer`; `beside` on drafts (column, patch, proposal,
confirmation, `line_move`); the DTOs and bindings; the line card's third option, its hint and its patches; the guide.

### Files
New: `apps/desktop/src/features/settings/__tests__/cr39_beside_the_part.test.tsx`. Edited:
`crates/research/src/illustrator/setup.rs`, `crates/core/src/domain/dimension_guide.rs`,
`crates/core/src/services/dimension_guide.rs`, `crates/infra/src/sqlite/{ensure.rs, store.rs}`,
`apps/desktop/src-tauri/src/commands/view_setup.rs`, `apps/desktop/src/services/bindings.ts` (generated),
`apps/desktop/src/features/settings/dimensions/{LineCard.tsx, ViewsPage.tsx, lineModel.ts, words.ts}`,
`crates/research/tests/engine/cr39_beside_the_part.rs` (C10), the guide files below.

### Core mechanisms
None (the rows are at the research service, the drafts service and the rendered card).

### Ordered tasks
1. Research (BE9 (a)–(c), §6 v25): `setup_schema`'s `beside`; `SetupAnswer.beside`; `SETUP_INSTRUCTION` (the literal
   at ~1488 replaced); `accept_answer`.
2. Drafts (BE9 (d)–(f)): the four structs; the ensure column; `guide_draft_put` / `guide_draft_get`; `draft_update`;
   `draft_confirm`; `line_move` keeps `beside`.
3. Commands: the three DTOs; bindings regenerated (`cargo test -p psm-desktop export_bindings`).
4. Window (BE10, §6 v25): `PageLine.beside`, `SideChoice`, `besideHint`; `LineCard`'s options and hint; `setSide` and
   `setPlacement` patches (an undo's `before` carries `beside`).
5. Tests (C10–C12); the guide.

### Criteria (3 criteria, 13 rows)
Boundary for C10: the research harness (`va4a_setup_call.rs`: a ready example, a draft, the model fake answering stage
`Setup`) and `DimensionGuideService`. Boundary for C11–C12: the rendered `ViewsPage` with `@/services/viewSetup` and
`@/services/dimensionGuide` mocked, as `va3b_sets_and_preview.test.tsx` renders it (`va3b_fixture.tsx`); a line's
Side control is inside **Fine placement** (opened by its disclosure).
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR39·C10(a) | the schema and the instruction | `setup_schema()`; the setup request a turn sends (`va4a` `answer()` with `"beside": true` added) | `properties.beside` = `{"type":"boolean"}`; `required` contains `beside`; `additionalProperties` false; the request's instructions equal `SETUP_INSTRUCTION`, which equals §6 v25's text | BE9 (a)–(b), book §23 rule 3 |
| CR39·C10(b) | the proposal carries it | `va4a` `answer()` with `"beside": true`, `mode` `outside`; then one with `mode` `across`; then `answer()` as it is (no `beside`) | the drafts' `beside`: true (and `last_proposal.beside` true); false; false | BE9 (a), (c), (d) |
| CR39·C10(c) | a draft keeps it | `draft_update(<draft>, DraftPatch{beside: Some(true), ..})`; `draft_get` | `beside` true (read back from `dimension_line_drafts.beside`) | BE9 (d) |
| CR39·C10(d) | confirmation | C10(c)'s draft (Outside, Straight) confirmed (`draft_confirm` with the rule `rule_for` gives); then a second draft with `beside` true switched to `placement` across and confirmed | the first line's spec has `beside` true, its `side` the draft's, its row the next free row of that side; the second's spec has no `beside` and `Ok` (no refusal) | BE9 (e) |
| CR39·C10(e) | moving the ends keeps it | the first line of C10(d); `line_move(s.front, None, <its dimension>, <new a>, <new b>)` | the moved line's spec has `beside` true, its row unchanged | BE9 (f) |
| CR39·C11(a) | the third option | a confirmed Outside Straight Height line drawn up-down (side `right`), Fine placement opened | the Side control's options `Left`, `Right`, `Beside the part`; value `right`; no hint | BE10 (a), §6 v25 |
| CR39·C11(b) | choosing it | C11(a); click `Beside the part` | `dimensionGuideLineSet` called once with a spec that has `beside: true`, `side: 'right'`, `row` as before; after the answer the value is `Beside the part` and the text `Stands beside the part it measures on each piece; otherwise right.` is shown | BE10 (b)–(c), §6 v25 |
| CR39·C11(c) | back to a fixed side | a confirmed Beside line (side `right`, row 0) with a Left line on row 0; click `Left` | `dimensionGuideLineSet` with `side: 'left'`, `row: 1`, no `beside`, no `number_side` | BE10 (c) |
| CR39·C11(d) | where it is not offered | a left-right Width line (side `bottom`); an Across line; an Aligned spots line | `Top`, `Bottom`, `Beside the part` (hint `… otherwise bottom.` once chosen); no Side control (as today); options `Left`, `Right` only | BE10 (a), BE1 (b) |
| CR39·C12(a) | a proposal | a proposed draft with `beside: true`, side `right` | its Side shows `Beside the part` selected and the hint `Stands beside the part it measures on each piece; otherwise right.`; clicking `Left` calls `viewDraftUpdate(<id>, {side: 'left', beside: false})` | BE10 (a)–(b), (d), book §23 rule 3 ("the owner can change it like any other part of a proposal") |
| CR39·C12(b) | choosing it on a draft | a proposed draft with `beside: false`; click `Beside the part` | `viewDraftUpdate(<id>, {beside: true})` | BE10 (d) |
| CR39·C12(c) | in a set | set `7` chosen (`va3b_c1b`'s world), a confirmed Outside line of `Extended`; click `Beside the part` | `dimensionGuideSetLineSet(7, 6, <dimension>, <spec with beside: true>)` called once; `dimensionGuideLineSet` not called | BE10 (e), BE8 |
| CR39·C12(d) | Across clears it | a confirmed Beside line; click `Across` in Drawn | `dimensionGuideLineSet` with `placement: 'across'` and no `beside` | BE10 (f), BE1 (b) |

### Unit test commands
`cargo test -p psm-research --test engine -- cr39_ va4a_ va3a_` ·
`cargo test -p psm-core --lib` · `cargo test -p psm-testkit --test suite -- p01_storage_identity:: cr32_query_plans::` ·
`cd apps/desktop && npm run build` (once, the desktop crate needs `dist/`) ·
`cargo test -p psm-desktop --lib -- commands::view_setup export_bindings` ·
`cd apps/desktop && npx vitest run src/features/settings` · `npm run typecheck`

## Closing gate (once, after the last unit; master_plan_corrections.md §9)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace --no-fail-fast` (per crate when one command exceeds 10 minutes, each run listed in the handoff;
`master_plan_settings.md` §10 v8, v10) · `cargo clippy --workspace --all-targets -- -D warnings` ·
`cargo fmt --all -- --check` · `cd apps/desktop && npm run typecheck` · `npm test`. Known: three Vision cut-out tests
(`ic4_c4c`, `ic4_c4d`, `id1_c2b`) fail on a Mac whose Apple model file does not load (CR35 Review log); list them, do not
fix them.

## Guide files (flow §7A)
- `docs/guide/04_change_impact.md` §Dimension illustrator: a new row — **A line's landed side
  (`GuideLineSpec.beside`, `place::{reach, landed_side, land}`, the geometry's `"side"`, `stacked_rows`' second pass;
  CR39, book `08D` §23) ↔ every placement and composition**: `place_lines`, `geometry_json`, `placements_from`,
  `settled_placements`, `drawn_view`, `lines_on_example`, `published_drawn`, Try on, `redraw_lines`' `side_free` and its
  published skip, the drafts' `beside` column, the setup schema — what breaks: a line on the wrong side, two lines on a
  row, a paid re-ask on a side change, a published drawing recomposed by a switch; test `cargo test -p psm-research
  --test engine cr39_`. §Persistence: `dimension_line_drafts.beside` (ensure step).
- `docs/guide/03_rules_and_principles.md` §Dimension illustrator rules: one line — **A line's side may be Beside the
  part** (E23, book `08D` §23): decided per piece by the app from where the line's ends landed (a whole-piece line from
  where the piece reaches furthest), the fallback in the middle fifth, never with a call; kept with the ends; a switch
  never asks again and never touches a published drawing.
- `docs/guide/02_architecture.md` §Dimension illustrator: the **Lines** bullet names Beside the part, the landed side in
  the geometry and the moved lines' rows; the **Settings Views** bullet: the card's third Side option and its hint, the
  setup agent's `beside`.

## Review mode
The reviewer runs, once: `cargo test -p psm-core --lib domain::dimension_guide` · `cargo test -p psm-illustrate --test
engine -- cr39_` · `cargo test -p psm-research --lib illustrator::place` · `cargo test -p psm-research --test engine --
cr39_ cr37_ va4a_` · `cd apps/desktop && npx vitest run src/features/settings/__tests__/cr39_beside_the_part.test.tsx`.
The implementer's full-suite stamp stands. Only B1–B4 block. Also check, by reading: every caller of `place_lines` gets
the landed spec and none passes the landed side into a call's question (`parts_questions`, `spots_input_text`,
`example::lines_for` read the guide's spec); `geometry_json` writes `"side"` only for a line with `beside`;
`stacked_rows` with no moved line is today's walk; `changed_examples` and the published skip both use `side_free`; no
`LAYOUT_VERSION` change; `GuideLineSpec` without `beside` serializes as before (no `beside` key).

## Manual try-out (the narrative is built from this)
On the work Mac, with its real data, on the owner's seating benches.
1. Settings → Dimensions → Seating Benches → the front view → the Height line → Fine placement → Side: choose **Beside
   the part**. The hint reads "Stands beside the part it measures on each piece; otherwise right." The example drawing
   shows the height beside the cabinet.
2. **Try on recent pieces**: on a bench whose cabinet is on the left the height stands on the left; on one with the
   cabinet on the right, on the right. **As published** shows the same.
3. Open an unpublished bench session: its drawing now has the height beside the cabinet. Settings → AI spending shows
   no new illustrator cost.
4. Open a published bench session: its drawing is as it was.
5. Draw a new line on a view and ask the assistant, saying "the cabinet's height": the proposal's Side reads Beside the
   part and its sentence says why.
6. Switch the Height back to Right: unpublished drawings return to the right side, with no cost.

## Review log

### 2026-12-10 — implement r1 (codex runner slot, run on Claude Opus 5.5)
**Built.** U1: `GuideLineSpec.beside` (serialized only when true) with its two refusals and `is_beside`; the engine's
`LineSpec.{beside, moved}` and `other_side`; `place::{DEAD_ZONE_TENTHS, reach, landed_side, land}`; `place_lines`
lands a Beside line (extent by reach first, others from their ends); `geometry_json` writes `"side"` for a Beside line,
`placements_from` / `settled_placements` read it; `stacked_rows`' second pass for moved lines. U2: `place::side_free`;
`changed_examples` and `redraw_lines(…, published)`'s skip of a pure switch on a published view (`trigger.rs` passes
`published`); `ExampleLine.side`, `lines_on_example` lands a Beside extent line by reach, `published_drawn` (now `pub`)
draws the landed side, Try on through `place_lines`. U3: the setup schema's required `beside`, `SETUP_INSTRUCTION`
(§6 v25), `accept_answer` (Outside only); `beside` on `LineDraft`, `NewDraft`, `DraftPatch`, `DraftProposal`, the
`dimension_line_drafts.beside` ensure column, `draft_update`, `draft_confirm` (dropped for Across / Aligned), research
`line_move` keeps it; the three DTOs (`NewDraftDto.beside` serde default false) and regenerated bindings; the line card's
third Side option `Beside the part` with `besideHint(side)`, `setSide` / `setPlacement` patches; the guide rows.
**Assumptions.** (1) A draft sent from the window carries `beside` only when it is on (`NewDraftDto.beside` is optional,
default false), so the window's existing draft payloads are unchanged. (2) The Side control keeps showing for an Aligned
Outside line (options without Beside) and for every proposal (an Across proposal: its two sides only), as before CR39.
(3) The example drawings of C8(b)/C9 are written as a `ready` `dimension_view_examples` row over a PNG of the fixture
mask (no style call), the stored-row form `va5a` uses. (4) C6(c): the va5a Leg gap line is first made Outside (side
Top) before drawing, because Beside on an Across line is refused (BE1 (b)); the row then checks Beside on, Beside off
and a fixed side change Top → Bottom (row 5, free). (5) C12(c) renders the Views page on the set's view (`viewId 6`,
`setId 7`) directly, as `va3b_c18b` does, instead of choosing the set through Settings. (6) C10(d)'s second line is
Floor clearance (added to the guide for the row) since a view holds one line per measurement.
**Deviations.** `guide_draft_put` / `guide_draft_get` are implemented in `crates/infra/src/sqlite/guide.rs`
(`DRAFT_JSON`, `draft_put`), not `store.rs` (the store only forwards). `va4a_setup_call.rs`'s `answer`, `fixture`,
`run` and `LEG` are made `pub(crate)` so C10 uses the va4a harness (no assertion changed).


### 2026-12-10 — review r1 (opus): APPROVED_WITH_NOTES
Gate: tracker IMPLEMENTED; `c5dc7588`, `7f45c220`, `98ba5e6e`, `460523a9` in `git log` on `feature/settings-kit`.
Perimeter: the four commits' paths equal the handoff's declared files per unit (U1 16, U2 5, U3 22, closing 5; the
closing `setup.rs` change is rustfmt layout only). Review mode, once each, in the foreground: `cargo test -p psm-core
--lib domain::dimension_guide` 11 ok (with `cr39` filter: 3 ok); `cargo test -p psm-illustrate --test engine -- cr39_` 5
ok; `cargo test -p psm-research --lib illustrator::place` 11 ok (6 cr39); `cargo test -p psm-research --test engine --
cr39_ cr37_ va4a_` 75 ok; `npx vitest run …/cr39_beside_the_part.test.tsx` 8 ok. The implementer's full-suite stamp
stands (the one UI failure, `p33_split_grid` C4(d), is the known load-dependent one in an untouched file).
**Verified by reading:** BE1 (`beside` `skip_serializing_if` false, `Raw` default, the two refusal texts exact, `trimmed`
keeps it, `is_beside`); BE2 (`reach`: rows `y0..=y0+k`, `k = round(0.02·h)`; widest rows with tolerance `max(1,
round(0.02·w))`; `landed_side` compares `10·d` with `4·w` / `6·w` exactly; extent+origin `rule` by reach, parts by first
`a`/last `b`, others by ends' midpoint, unplaced/no bbox/`w = 0` → fallback); BE3 (`place_lines` re-places an extent
line without human points on the landed side; every other line keeps its ends; `land` sets `moved`); BE3 (d): the
spots question (`parts_questions`, `spots_input_text` in `run.rs`) and `example::lines_for` read `place::line_spec` of
the guide line, never the landed spec; every `place_lines` caller (run, `redraw_lines`, Place points, Try on,
`settled_placements`, `lines_on_example`) gets the landed spec; BE4 (`geometry_json` writes `"side"` only when
`spec.beside`; `placements_from` lands a stored side on the fallback's axis; `settled_placements` decides a Beside entry
stored without a side); BE5 (`stacked_rows`: pass `moved = false` is the old walk, pass `moved = true` starts at row 0,
groups/totals as before); BE7 (`side_free` drops `beside`, `side`, `row`, `number_side`; `changed_examples` and
`pure_beside_switch` both use it; the published skip requires the same line ids and dimensions, equal `side_free` specs
and a changed `beside`; `trigger.rs` passes `published`; `redraw_values` lets a pending pure switch be drawn by the next
value composition, which C7(b) needs); BE9 (schema `beside` required, `SETUP_INSTRUCTION` = §6 v25 byte for byte,
`accept_answer` Outside only, the ensure column with a `has_column` guard (H4), `draft_put`/`DRAFT_JSON`,
`draft_update`, `draft_confirm` drops `beside` for Across/Aligned before `validate`, `line_move` copies it); BE10 (third
option only for an Outside non-aligned line; hint text = §6 v25; fixed side sends `beside: undefined`, `number_side:
undefined`, first free row; drafts `{beside: true}` / `{side, beside: false}`; Across sends `beside: undefined`; undo
`before` carries `beside`). No `LAYOUT_VERSION` change. Every row C1–C12 has a test at its boundary that fails on the
phase's wrong outcome (C6(c) fails if `changed_examples` compared the whole spec: a `place` run and an example call would
follow). H1–H8 hold. Assumptions (1)–(6) contradict nothing in the book; (4)–(6) are fixture choices. **Notes** (4,
`backlog_corrections/CR39_beside_the_part.md`): a published Beside line switched off keeps its landed ends at the next
value composition (contract gap in BE4); C3(a) copies only `ic1_c3b`'s inputs (cr36's input still guarded by
`cr36_c4a`); C7(a) does not assert the stored lines snapshot; `land` mirrors all four number sides where BE3 (c) names
the cross-axis pair (unreachable from the card). The prompt names `backlog.md`; this plan's `backlog_corrections/` file
was used, as for CR37 and CR38.
