---
phase: UCf_measuring_opens_and_drawings
title: Usage corrections UC18–UC19 — a measuring run opens on Dimensions when the set fields are filled (count fields never force Properties); each view shows the item's own drawing, else the example; the drawings refresh inside an open run; run ids never repeat after a restart
difficulty: normal
projection: no
depends_on: []
blocked_on: none
---
# UCf — Measuring opens on Dimensions, the item's drawing (book `10I` §Corrections after a work day 11–13; E43; corrections UC18–UC19)

**Tracker:** APPROVED (2026-12-16, opus, re-review r2: APPROVED_WITH_NOTES — UCf-R1-B1 resolved; notes N1–N6 in the lane backlog)

(This line is the milestone's tracker row. Sessions change only this line of this file. The first milestone of lane R:
no gate.)

## Goal
Measuring opens straight on the Dimensions page when the set fields (the type's rule fields) are already filled — an AI
suggestion counts, at any confidence — and the count fields that `10I` MC-MT12 (2) added never force the Properties
page. Each view on the page shows the item's own drawing when the item has one that is not removed or failed (any
approval state), with its lines where they are placed, else the view's example as today; both screens read the drawings
again when an illustration of the item, a view's example or a view's line set-up changes while the run is open. Run ids
are seeded from the clock (like `rev`), so a restart never reuses an id.
**Not here:** the tape (UCg); the framing of drawings (lane I, UC11 / 08D §28.5: "framed drawings are served framed"
becomes true when lane I serves framed layers through `points_get`; this milestone reads whatever `points_get` serves);
the Properties page's content (it still lists the set fields and the count fields, MC-MT12); Back to properties.

## How to work this plan (flow.md §10, master_plan_uc_review.md §3)
One runner phase of 2 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `UCf·C<n>(<row>)`. Tests are named after their row (`ucf_c2a_<slug>`).
- **Open details:** book `10I` §Corrections after a work day 11–13 (verbatim), MC-MT6 (pages), MC-MT11 (`rev`),
  MC-MT12 (2) (count fields); `master_plan_uc_review.md` §4.1 (names), §5 PF, NP, ID, DR (contracts), §6 D-R1–D-R4;
  then the smallest option. Record each under **Assumptions** in the Review log.
- **Declared re-derivations** (master plan §8; listed in the handoff with old and new outcome): `mt1_run.rs` `mt1_c5a`,
  `mt1_c5b`, `mt1_c5f` (literal run ids → seed-based); `mt1_settings.rs` `mt1_c19d` (`done(1)` → the opened run's id);
  `mt1_settings.rs` `mt1_c18a` (opens on Dimensions now; whole snapshots with increasing `rev` still asserted); any
  other tape test that fails **only** because a count field no longer forces Properties, re-derived the same way; the
  window and phone measuring fixtures gain `drawings_rev: 0`.
- **Must stay green unchanged:** every `tape::mtc1_*` drawings row (examples still served when the item has no drawing),
  every `tape::mt3_phone` route row except a declared one, every `illustrator::*` row (the illustrator's API is read,
  never changed, apart from the one `GuideSaved` emit), `cr30_read_guard.test.ts`.
- **Never in the suite:** Bluetooth, OpenAI, Shopify. Illustrations are seeded as rows and files (the
  `crates/testkit/tests/suite/illustrator/id2_delete.rs` `illustrated` pattern), never drawn by a model.
- **Test homes:** C1 unit tests in `crates/core/src/mechanisms/measuring.rs`; C2, C6 in
  `crates/testkit/tests/suite/tape/ucf_opens.rs` (new); C3–C5 in `crates/testkit/tests/suite/tape/ucf_drawings.rs` (new);
  `crates/testkit/tests/suite/tape/mod.rs` gains both; C7 in `apps/desktop/src/features/measuring/__tests__/
  ucf_drawings_rev.test.tsx` (new); C8 in `apps/desktop/src/phone/__tests__/ucf_drawings_rev.test.tsx` (new).
- **The build dir is absent in this worktree:** the first cargo command builds cold (tens of minutes). Run it once, in
  the foreground, and let it finish (flow §4A).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | "Filled", the opening page, the item's drawing per view (Mac read and phone file route) | 4 | 17 | yes (core, integrations, testkit) |
| U2 | Drawings refresh inside a run (`drawings_rev`, `GuideSaved`), clock-seeded run ids, both screens' keys, bindings, guide | 4 | 13 | yes (core, research, integrations, desktop, testkit, guide) |
| **Total** | | **8** | **30** | |

## Read first (whole milestone)
- Book `10I_measuring_tape.md` §Corrections after a work day (points 11, 12, 13; the D46 corrections 1–10 they build
  on), MC-MT6, MC-MT11, MC-MT12; `08D` §19 (parts lines), §22 (the item's illustration states).
- `master_plan_uc_review.md` §3, §4.1, §5 (PF, NP, ID, DR), §6, §8; `master_plan_tape.md` §4 (the measuring names).
- Evidence: `docs/intention/evidence/usage_2026-12-15.md` (the measuring section: runs opened on Properties for count
  fields; the "drawings did not appear until reopened" lines; run id 1 reused after restarts).
- Code: `crates/integrations/src/measuring/mod.rs` (`with_ctx` ~150–170: the `has_properties` closure; the `Observer`
  forwarding only `SessionChanged`/`ActiveSessionChanged`; `wake`); `crates/integrations/src/measuring/properties.rs`
  (`fields`: the set fields plus the count keys); `crates/integrations/src/session_actions.rs` (`fields` ~723,
  `field_view` drops invalid values); `crates/core/src/services/measuring.rs` (`MeasureCtx` ~43, `new` (`next_run = 1`),
  `attach` ~444, `refresh`, `continue_to_dimensions` ~564); `crates/core/src/domain/measuring.rs` (`RunView`,
  `MeasuringDrawings`, `MeasuringViewDrawing`, `MeasuringDrawingFile`, `MeasuringPlacedLine`);
  `crates/core/src/mechanisms/measuring.rs`; `crates/core/src/domain/attribute.rs` (`Value::is_live`, `Value::json`);
  `crates/integrations/src/lib.rs` (`AppHandles::measuring_drawings` ~419–514: examples only);
  `crates/research/src/illustrator/api.rs` (`IllustratorApi::list` → `IllustrationsView.cards` with `illustration_id`,
  `view_id`, `state`; `points_get` → `PlaceView { drawing_path, width, height, lines: Vec<PlaceLine> }`; `guide_saved`);
  `crates/research/src/illustrator/actions.rs` (`illustration_points_get` ~1464 refuses Removed and no drawing row;
  `render_to_file` ~1735 writes `illustrations/render/<sha256>.webp`); `crates/research/src/illustrator/trigger.rs`
  (`illustrator_guide_saved` ~71); `crates/core/src/events.rs` (`AppEvent`: `IllustrationsChanged`,
  `GuideExampleChanged`, `MeasuringChanged`); `apps/desktop/src-tauri/src/lib.rs` (the `AppEvent` match that forwards
  events to the window); `crates/integrations/src/phone/measuring.rs` (`drawings` ~ rewrites paths to
  `view_drawing?run_id&view_id&sha`; `view_drawing` ~357 examples only); `apps/desktop/src-tauri/src/commands/
  measuring.rs` (`MeasuringRunDto` ~31, `measuring_drawings_get`); `apps/desktop/src/lib/query/keys.ts` ~164,
  `reads.ts` ~221, `apps/desktop/src/features/measuring/StepDrawing.tsx` ~50; `apps/desktop/src/phone/query.ts` ~43,
  ~243 (`useMeasuringDrawings`), `apps/desktop/src/phone/components/measuring/PhoneDrawing.tsx` ~26.
- Tests to copy patterns from: `crates/testkit/tests/suite/tape/mod.rs` (`table`, `table_in`, `counted`,
  `round_rule`); `tape/mtc1_corrections.rs` (`drawings_fixture`: views, examples, lines);
  `illustrator/id2_delete.rs` (`illustrated`: seeding an illustration and its drawing); `tape/mt3_phone.rs` (phone
  calls); `tape/mt1_run.rs` ~220 (`a.app.handles().events.emit(…)`).

## What planning found (verified 2026-12-16, HEAD `bbd5adc9`)
- The opening page bug is exactly one closure: `with_ctx` sets `has_properties = |s| properties::fields(&h,
  s).is_ok_and(|f| !f.fields.is_empty() || f.item_type.trim().is_empty())` — "some field exists", counted fields
  included, filled or not. `attach` opens on Properties whenever it is true.
- `measuring_drawings` reads only `example_get` / `example_path` / `lines_on_example`; the item's illustration is
  never read. `points_get` already renders the drawing layer (no lines) to a content-addressed file and lists every
  line's placed ends as fractions, once per part for parts lines: everything the page needs, with a stable sha (the
  file stem).
- `points_get` refuses an illustration with no drawing row (waiting, drawing) and a removed one; a failed one has no
  delivered drawing to show. Approval does not matter to it.
- No event reaches the runtime when an illustration or a view changes: the `Observer` forwards two events. Settings ›
  Views line changes raise no app event at all (they call `IllustratorApi::guide_saved`, which marks drawings out of
  date in memory and the database).
- Run ids start at 1 for every `MeasuringService::new`, so runs after a restart reuse ids; the window keys
  `measuringDrawings(runId, ruleId)` then hit a stale kept entry (the evidence's "old drawing after a restart").

## Unit 1 — "Filled", the opening page, the item's drawing

**Unit id:** `UCf·U1` · **Rows:** UCf·C1–C4 · **Changes app files:** yes

### Goal
The arming decision reads the set fields' values through one pure "filled" rule; `measuring_drawings` serves the
item's drawing per view (fallback: the example), on the Mac command and through the phone's file route.

### Files
New: `crates/testkit/tests/suite/tape/ucf_opens.rs`, `crates/testkit/tests/suite/tape/ucf_drawings.rs`. Edited:
`crates/core/src/mechanisms/measuring.rs` (`property_filled`), `crates/core/src/services/measuring.rs`
(`MeasureCtx.needs_properties`, `attach`), `crates/integrations/src/measuring/properties.rs` (`needs_properties`),
`crates/integrations/src/measuring/mod.rs` (`with_ctx`), `crates/integrations/src/lib.rs` (`measuring_drawings`),
`crates/integrations/src/phone/measuring.rs` (`view_drawing`), `crates/testkit/tests/suite/tape/mod.rs`; the declared
re-derivations of `mt1_run.rs` / `mt1_settings.rs` that the page change needs.

### Core mechanisms (the only place unit tests are allowed)
- `property_filled(value: Option<&Value>) -> bool` (master plan §5 PF) — C1.

### Ordered tasks
1. `property_filled` per PF with a doc line citing `10I` §11 and D-R1; unit tests are C1.
2. Rename `MeasureCtx.has_properties` → `needs_properties` (compiler-led; every construction site). `attach` reads it
   only when arming (joining keeps the run's page: today's behaviour, now asserted by C2(d)).
3. `properties::needs_properties(h, session_id)`: the session's item; blank `item_type` → true; else for each key of
   `session_actions::fields(h, session_id)` (the set fields, **not** `properties::fields`, which adds the count keys)
   read the form value and return true at the first key that is not `property_filled`. `with_ctx` calls it.
4. `measuring_drawings` per ID: call `api.list(session_id)` once; for each guide view, the card of that view with an
   `illustration_id` and a state other than `removed`/`failed` → `api.points_get(id)`; `Ok(place)` → `drawing =
   Some(MeasuringDrawingFile { path: place.drawing_path, sha: <file stem>, width, height })`, `lines` from
   `place.lines` (parts lines folded per D-R3; `dimension_id` from the guide line of that `line_id`); `Err(_)` or no
   card → the example branch unchanged. Keep views in guide order.
5. Phone `view_drawing`: look up the view in `measuring_drawings(session)` and serve its `drawing.path` when the query
   `sha` equals its `drawing.sha`, else 404 `not_found` (one code path for both sources).
6. Re-derive the tape rows the page change breaks (§How to work); run the unit commands.

### Criteria (4 criteria, 17 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| UCf·C1(a) | `property_filled` (unit) | live valid values with JSON `"oak"`, `3`, `0`, `false`, `["a"]`, `{"w":1}`, `12.5` | `true` each | 10I §11 "a set field is filled when it holds a value" |
| UCf·C1(b) | `property_filled` (unit) | `None`; JSON `null`; `""`; `"   "`; `[]`; a `Cleared` row with JSON `"oak"` | `false` each | 10I §11, PF |
| UCf·C1(c) | `property_filled` (unit) | a live `ai`, `suggested`, confidence `low` value `"oak"`; a stored value with `valid = false` and JSON `"oak"` | `true`; `false` | 10I §11 "an AI suggestion counts as filled, at any confidence"; D-R1 |
| UCf·C2(a) | `MeasuringRuntime::open` → first `MeasuringChanged` snapshot (`ucf_opens.rs`, `table()` + `round_rule`) | `shape` set by the owner, `material` an `ai` `low` suggestion, the count field `extensions` empty; open | `run.page == Dimensions`; `run.step` is the first empty dimension | 10I §11 (the owner's decision: AI suggestion counts; count fields never force) |
| UCf·C2(b) | the same | `shape` set, `material` empty; open | `run.page == Properties` | 10I §11 |
| UCf·C2(c) | the same | the item's type blank; open | `run.page == Properties` | 10I §11, MC-MT6 |
| UCf·C2(d) | the same, `counted(a)` fixture (count field only, no rule) | open; then the phone joins the open run (a second `open` of the same session) | first snapshot `page == Dimensions`; the join emits no page change (`page` still `Dimensions`, same `run_id`) | 10I §11 "count fields never force the Properties page"; MC-MT6 (join keeps the page) |
| UCf·C2(e) | the same, a run on Properties (C2(b)) | `material` set to `"oak"` through `field_set` while the run is on Properties | the run stays on `Properties` until Continue (`continue_to_dimensions`), then `Dimensions` | 10I §11 "only arming reads it", MC-MT6 |
| UCf·C3(a) | `AppHandles::measuring_drawings(session)` (`ucf_drawings.rs`, `drawings_fixture` + an illustration of view `Front` in state `needs_check`, not approved, with a drawing and both Front lines placed) | read | `views[0].drawing.path` = the `points_get` file, `sha` = its file stem, `width`/`height` = `points_get`'s; `views[0].lines` = the two lines with `a`/`b` = their placed fractions | 10I §12 "the item's own drawing … any approval state" |
| UCf·C3(b) | the same | view `Side` has no illustration | `views[1]` equals the example answer of `bbd5adc9` for `Side` (path, sha, size, lines from `lines_on_example`) | 10I §12 "else the example"; views mix |
| UCf·C3(c) | the same | the Front illustration `removed`; then (a second case) `failed`; then (a third) `waiting` with no drawing row | `views[0]` is Front's example in all three | 10I §12 "not removed or failed"; ID (`points_get` refusal → example) |
| UCf·C3(d) | the same | Front's illustration has a parts line of 3 parts, all placed | one `MeasuringPlacedLine` for it: `a` = part 1's `a`, `b` = part 3's `b`; part 2 unplaced instead → `a = None`, `b = None` | D-R3, 08D §19 |
| UCf·C3(e) | the same | Front illustration unapproved, Back to Settings › Views (no change); read twice | both reads equal (same sha); nothing is written to `illustrations` or `illustration_drawings` (row counts and `updated_at` unchanged) | 10I §12 (reading never changes the illustration) |
| UCf·C4(a) | phone `GET /api/phone/v1/measuring/drawings` then `GET …/view_drawing?run_id&view_id&sha` (paired phone, `mt3_phone.rs` pattern) | C3(a)'s state, a run open | `drawings` lists Front with the rewritten URL carrying the item drawing's sha; the `view_drawing` URL answers `200` with the bytes of the `points_get` file | 10I §12 "on both screens" |
| UCf·C4(b) | the same | `view_drawing` for Front with the **example's** sha | `404` `not_found` | ID (one current drawing per view) |
| UCf·C4(c) | the same | `view_drawing` for Side with the example's sha | `200`, the example's bytes (as at `bbd5adc9`) | 10I §12 "else the example" |
| UCf·C4(d) | the Mac command `measuring_drawings_get(run_id)` body (`MeasuringRuntime`/`AppHandles` call it uses) | C3(a)'s state | the same views as C3(a) | 10I §12 |

### Unit test commands
`cargo test -p psm-core mechanisms::measuring` · `cargo test -p psm-testkit --test suite -- tape::ucf_` ·
`cargo test -p psm-testkit --test suite -- tape::` (whole measuring suite; re-derive only the declared rows)

## Unit 2 — Drawings refresh, run ids, the screens

**Unit id:** `UCf·U2` · **Rows:** UCf·C5–C8 · **Changes app files:** yes

### Goal
An open run's `drawings_rev` moves when the item's illustrations, a view's example or a guide's line set-up change; both
screens key their drawings by it; run ids are clock-seeded.

### Files
Edited: `crates/core/src/domain/measuring.rs` (`RunView.drawings_rev`), `crates/core/src/services/measuring.rs`
(`drawings_changed`, `new` seeding `next_run`, `refresh`), `crates/core/src/events.rs` (`AppEvent::GuideSaved`,
appended), `crates/research/src/illustrator/trigger.rs` (emit `GuideSaved` in `illustrator_guide_saved`),
`crates/integrations/src/measuring/mod.rs` (`Observer` forwards three more events; queue handling),
`apps/desktop/src-tauri/src/lib.rs` (the `GuideSaved` arm: nothing sent), `apps/desktop/src-tauri/src/commands/
measuring.rs` (`MeasuringRunDto.drawings_rev`), `apps/desktop/src/services/bindings.ts` (regenerated),
`apps/desktop/src/lib/query/keys.ts`, `apps/desktop/src/lib/query/reads.ts`, `apps/desktop/src/features/measuring/
StepDrawing.tsx`, `apps/desktop/src/phone/query.ts`, `apps/desktop/src/phone/components/measuring/PhoneDrawing.tsx`,
`apps/desktop/src/phone/api.ts` if its run type is hand-written, `apps/desktop/src/features/measuring/__tests__/
fixtures.ts`, `apps/desktop/src/phone/__tests__/mt4_helpers.ts`; new tests `apps/desktop/src/features/measuring/
__tests__/ucf_drawings_rev.test.tsx`, `apps/desktop/src/phone/__tests__/ucf_drawings_rev.test.tsx`; the declared
run-id re-derivations; guide files (below).

### Core mechanisms
None new (C5–C6 are service rows).

### Ordered tasks
1. `RunView.drawings_rev` (0 at arming; kept across refreshes; `#[serde(default)]`), `MeasuringService::drawings_changed`
   per §4.1 and DR; `new(seed)`: `next_run = max(1, seed) × 1000`.
2. `AppEvent::GuideSaved { item_type }` appended; `illustrator_guide_saved` emits it through the research service's
   `events` after its own work; the Tauri event match gets an arm that forwards nothing; every other exhaustive match
   the compiler names.
3. The `Observer` queues `IllustrationsChanged` (with its session), `GuideExampleChanged`, `GuideSaved`; the queue
   handler calls `drawings_changed`; log `measuring.drawings_changed run=<id> rev=<n>`.
4. `MeasuringRunDto.drawings_rev`; regenerate bindings (master plan §7.1).
5. Window: `qk.measuringDrawings(runId, ruleId, drawingsRev)`, `reads.measuringDrawings(…)`, `StepDrawing` passes
   `run.drawings_rev`; the frame keeps the previous drawing while the new key loads (its `kept` state, MTC2; if `data`
   is `undefined` during the new key's load the frame would empty, so give the read `placeholderData:
   keepPreviousData` — a delegated choice, recorded under Assumptions). Phone: `pk.measuringDrawings`, `useMeasuringDrawings(…, drawingsRev)`,
   `PhoneDrawing` likewise. Fixtures gain `drawings_rev: 0`.
6. Re-derive the run-id rows (§How to work), regenerate the guide rows, run the unit commands and the closing gate.

### Criteria (4 criteria, 13 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| UCf·C5(a) | the runtime over the app's events (`ucf_drawings.rs`; `a.app.handles().events.emit(…)`, then `pump`) | a run open on the session; `IllustrationsChanged { session_id: <run's session> }` | exactly one new `MeasuringChanged` snapshot; `run.drawings_rev` 0 → 1; `rev` higher; `run_id`, `page`, `step` unchanged | 10I §13 "refresh within an open run", DR |
| UCf·C5(b) | the same | `IllustrationsChanged { session_id: <another session> }` | no new `MeasuringChanged`; `drawings_rev` still 0 | DR |
| UCf·C5(c) | the same | `GuideExampleChanged { .. }`; then `GuideSaved { item_type: "table" }` | two snapshots; `drawings_rev` 1 then 2 | 10I §13 "an example or a view's lines change", D-R4 |
| UCf·C5(d) | the same, no run open | `IllustrationsChanged`, `GuideExampleChanged`, `GuideSaved` | no `MeasuringChanged` event | DR "no run → nothing" |
| UCf·C5(e) | `IllustratorApi::guide_saved("table")` on a research app | called once | the app's events contain exactly one `AppEvent::GuideSaved { item_type: "table" }` | D-R4 |
| UCf·C6(a) | `MeasuringRuntime::open` on a `TestTape` whose clock reads `seed_ms` | open | `run.run_id == max(1, seed_ms) × 1000` | 10I §13 "run ids seeded from the clock, like rev" |
| UCf·C6(b) | two `MeasuringService::new` (a restart) with seeds `5` then `6` ms, one run each | arm one run in each | ids `5000` and `6000` (the second never repeats the first) | 10I §13 |
| UCf·C6(c) | one service, two runs (done, then open another item) | seed 0 | ids `1000` and `1001` | 10I §13, MC-MT11 (`max(1, seed)`) |
| UCf·C7(a) | Mac `StepDrawing` (service mocked; `vi.mock('@/services/measuring')`) | a run with `drawings_rev: 0`; then the same run with `drawings_rev: 1` (the snapshot through the kept run) | `measuringDrawingsGet` called twice (once per rev); the image shown has the second answer's path | 10I §13, fast-data rule (key change → one read) |
| UCf·C7(b) | the same | the second read held pending | the first image stays shown (no empty frame) until the second resolves | 10I §13; MTC2 keep-previous behaviour |
| UCf·C7(c) | the same | a snapshot with the same `drawings_rev` and a higher `rev` (a reading arrived) | `measuringDrawingsGet` not called again | fast-data rule ("read once per key") |
| UCf·C8(a) | phone `PhoneDrawing` (`vi.mock('../api')`) | run `drawings_rev` 0 → 1 over the phone socket's run message | the drawings route fetched twice; the new image URL shown | 10I §13 "on both screens" |
| UCf·C8(b) | the same | the second fetch pending | the first image stays shown | 10I §13 |

### Unit test commands
`cargo test -p psm-testkit --test suite -- tape::` · `cargo test -p psm-testkit --test suite -- illustrator::` ·
`cargo test -p psm-desktop --lib` · `cd apps/desktop && npx vitest run src/features/measuring src/phone` ·
`npm run typecheck`

## Closing gate (once, after the last unit; master_plan_uc_review.md §7.2)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace --no-fail-fast` · `cargo clippy --workspace --all-targets -- -D warnings` ·
`cargo fmt --all -- --check` · `npm run typecheck` · `npm test`.

## Guide files (flow §7A)
- `docs/guide/01_product.md` the measuring row: opens on Dimensions when the set fields are filled (AI suggestions
  count; count fields never force Properties); each view shows the item's own drawing, else the example.
- `docs/guide/02_architecture.md` §Measuring: `needs_properties`, `property_filled`; `measuring_drawings` reads
  `IllustratorApi::list` + `points_get` then falls back to examples; `drawings_rev` and the three events the runtime
  follows; `AppEvent::GuideSaved`; clock-seeded run ids.
- `docs/guide/04_change_impact.md` (append): "Change the item's drawing read or `points_get`'s file naming → also
  `measuring_drawings`, the phone `view_drawing` sha check, `ucf_drawings.rs`"; "Add an event that changes a view or an
  illustration → also the measuring runtime's `Observer` (`drawings_changed`)".

## Review mode
The reviewer runs, once: `cargo test -p psm-core mechanisms::measuring` · `cargo test -p psm-testkit --test suite --
tape::` · `cd apps/desktop && npx vitest run src/features/measuring src/phone` · `npm run typecheck`. The implementer's
closing stamp stands. Also check by reading: `needs_properties` uses `session_actions::fields` (not the count keys);
`measuring_drawings` falls back to the unchanged example branch on any `points_get` error; the declared re-derivations
are exactly those listed, each with old and new outcome in the handoff.

## Manual try-out (the narrative is built from this)
In this worktree, start the app on scratch data (`cd apps/desktop && PSM_DATA_DIR=$HOME/psm-uc-review-dev PSM_DEV_TAPE=1
npm run tauri -- dev`), with an item type that has views and lines set up and a rule on two fields.
1. Open an item whose two rule fields are filled (one of them an AI suggestion you have not checked) and choose Measure:
   the page opens on Dimensions, not Properties.
2. Empty one of the rule fields and open Measure again: it opens on Properties. Fill it and Continue.
3. On an item with a drawing (any state, approved or not), open Measure: each view shows the item's own drawing with
   its lines; a view without a drawing shows the example.
4. With the measuring page open, redraw the item's drawing or move a line in Settings › Views: the page shows the
   change by itself within a moment, without closing it. Do the same with the phone's measuring page open.
5. Quit and restart the app, open Measure on another item: the page shows that item's drawings, never the previous
   one's.

## Review log

### 2026-12-16 · implement r1 (U1 by Codex gpt-6-sol, checkpoint `3d1ac13d`; Codex ran out of usage mid-U2, the runner continued on Claude Opus, which finished U2 and verified both units)
**Built.** U1: `property_filled` (PF) with the C1 unit tests; `MeasureCtx.needs_properties` (renamed), read only when
arming; `properties::needs_properties(h, s) -> bool` over `session_actions::fields` (the set fields, not the count keys);
`AppHandles::measuring_drawings` reads `IllustratorApi::list` once and, per view in guide order, the illustration's
`points_get` layer and placed lines (parts lines folded per D-R3), any refusal/removed/failed/no card → the example branch
unchanged; the phone `view_drawing` serves the view's current drawing from `measuring_drawings` when the sha matches,
else 404. U2: `RunView.drawings_rev` (`#[serde(default)]`), `MeasuringService::drawings_changed`, run ids seeded
`max(1, seed_ms) × 1000`; `AppEvent::GuideSaved { item_type }` emitted by `illustrator_guide_saved`, an arm in the Tauri
event match that sends nothing; the runtime's `Observer` queues `IllustrationsChanged`, `GuideExampleChanged`,
`GuideSaved` → `drawings_changed` (log `measuring.drawings_changed run=<id> rev=<n>`); `MeasuringRunDto.drawings_rev`
(`#[serde(default)]`), bindings regenerated; window `qk`/`reads.measuringDrawings(runId, ruleId, drawingsRev)` and phone
`pk`/`useMeasuringDrawings(…, drawingsRev)` with `placeholderData: keepPreviousData`; fixtures gain `drawings_rev: 0`;
guide rows (01, 02, 04).
**Tests strengthened during verification (U1 rows).** C3(a)/C4(d): the fixture's item drawing now has an outline (a
blank page has no silhouette, so `points_get` left every line unplaced and the old C3(a) compared `None` with `None`);
both Front lines are placed by hand and their exact fractions and dimension ids are asserted; C3(c): asserts Front's
**example** path and sha (the old test compared only width/height, which the item drawing shared) and covers "waiting,
no drawing row" as `state='drawing', drawing_id=NULL`; C3(a)'s state is `needs_check` as the row says; C4(a) asserts the
listed sha is not the example's; C4(d) follows the command body (the open run's session → `measuring_drawings`).
**Assumptions.** (1) `needs_properties` answers true (Properties) when its read fails (no item, a store error): the page
that lets the person fix the item is the safe one. (2) The window/phone read keeps the previous drawing with
`placeholderData: keepPreviousData` (the plan's delegated choice). (3) `MeasuringRunDto.drawings_rev` carries
`#[serde(default)]` like `RunView`'s, so its Deserialize binding is optional. (4) `01_product.md` had no measuring row;
one vocabulary row "Measuring run" was added.
**Deviations.** One undeclared re-derivation, same kind as the declared `mt1_c5f`: `mt1_run.rs`
`mt1_c6f_an_old_run_id_cannot_type_into_the_new_run` `open(..) == 2` → `== old + 1` (literal run id; the row's point,
the old id refused, unchanged). The U1 test strengthening lands in the U2 checkpoint (U1 was committed before
verification; no history rewrite).
**Closing gate.** `npm run build` ok · `cargo test --workspace --no-fail-fast` run as `--exclude psm-testkit` (ok) then
`-p psm-testkit` (2759/2762; the 3 failures `mg7_c6a`, `p29 c8b`, `p50 c6b` are timing flakes outside this milestone,
all pass re-run alone) · clippy ok · fmt ok · typecheck ok · `npm test` 2354/2354.


### 2026-12-16 · review r1 (opus) — CHANGES_REQUESTED
**Perimeter.** `3d1ac13d` + `5d1f35d1` = the declared paths exactly (10 + 27; `PhoneDimensions.tsx` disclosed in the
handoff, needed to pass `drawings_rev`). **Checks (Review mode, once):** `cargo test -p psm-core mechanisms::measuring`
8/8 · `--test suite -- tape::` 157/157 · `vitest run src/features/measuring src/phone` 578/578 · `npm run typecheck` ok.
Implementer's closing stamp stands (3 flakes outside the milestone, see notes).
**Verified correct.** PF exactly per §5 (live+valid, null/blank/`[]` empty, `0`/`false`/object values, provenance
ignored). NP: `needs_properties` reads `session_actions::fields` (set fields, not the count keys), blank type → true,
no set fields → false; read only on arming in `attach`. ID: `list` once, card of the view with an id and state not
`removed`/`failed`, `points_get` error → the unchanged example branch; sha = file stem; parts fold per D-R3; guide order.
Phone `view_drawing` serves `measuring_drawings`' current file only on a sha match (one path for both sources). DR:
Observer forwards the three events, `drawings_changed` bumps only the open run (session filter for
`IllustrationsChanged`), no run → no snapshot; `GuideSaved` emitted in `illustrator_guide_saved`, Tauri arm sends
nothing; DTO built by serde from `RunView` so `drawings_rev` reaches both screens. Run ids `max(1,seed)×1000`, +1 per run.
Window/phone keys carry `drawings_rev` with `keepPreviousData`. Rows C1(a–c), C2(a–d), C3(a–e), C4(a–d), C5(a–e),
C6(a–c), C7(a–c), C8(a–b) each observe their outcome at the row's boundary and fail on a wrong one. Declared
re-derivations match the list with old/new outcomes; one undeclared (`mt1_c6f`, a literal run id, same kind as
`mt1_c5f`) accepted. Assumptions 1–5 do not contradict the book. H1–H8 hold.
**Findings.** **UCf-R1-B1 (B2, route: production — test file only).** `ucf_c2e_filling_while_open_waits_for_continue`
sets `material` with `put` (the attributes service directly), never through the runtime's `field_set`, and never
pumps; `t.runtime.snapshot()` then just returns the held snapshot, so "the run stays on Properties" cannot fail even if
a field write re-ran the arming decision. Authority: plan row C2(e) (input "`field_set` while the run is on Properties",
10I §11 "only arming reads it", NP). Correction: set the value with `t.runtime.field_set(run.run_id, "material",
Some(json!("oak")))` and assert the page from its effect (`t.runtime.snapshot()` after it, and/or the emitted
`MeasuringChanged` snapshots) is still `Properties`, then Continue → `Dimensions`. Files: `crates/testkit/tests/suite/tape/ucf_opens.rs`.
**Notes** → `docs/implementation/backlog_uc_review/UCf_measuring_opens_and_drawings.md` (N1–N6).

### 2026-12-16 · fix r2 (fix 1, Claude Opus)
**UCf-R1-B1.** `ucf_c2e_filling_while_open_waits_for_continue` now sets `material` through
`t.runtime.field_set(run.run_id, "material", Some(json!("oak")))` (the runtime's write, which runs `session_changed`
inside the runtime) instead of the attributes service. It asserts that every `MeasuringChanged` snapshot that call
emitted is on `Properties` (it emits one) and that the held snapshot is still `Properties`; then Continue →
`Dimensions` as before. Helper `page_changes` added in the same file. Production code unchanged.
**Checks.** `--test suite -- tape::ucf_opens::` 8/8 · `-- tape::` 157/157 · `cargo clippy -p psm-testkit --all-targets
-- -D warnings` ok · `cargo fmt --all -- --check` ok · `npm run typecheck` ok. Full suite not run (no shared code
changed, flow §4A).

### 2026-12-16 · re-review r2 (opus) — APPROVED_WITH_NOTES
**Perimeter.** `git show --stat f84c6580` = `crates/testkit/tests/suite/tape/ucf_opens.rs` (the one file UCf-R1-B1
allowed) + this plan's tracker line and Review log (the fix session's own entries). No production file. Clean.
**Checks (once each, one at a time):** `--test suite -- tape::ucf_opens::` 8/8 · `cargo clippy -p psm-testkit
--all-targets -- -D warnings` ok · `cargo fmt --all -- --check` ok · `npm run typecheck` ok. No crate other than the
testkit's test program changed, so no other crate's tests were rerun.
**UCf-R1-B1 resolved as its correction said.** C2(e) now writes through `MeasuringRuntime::field_set`
(`crates/integrations/src/measuring/mod.rs:394`), which writes via `properties::set` and then runs
`MeasuringService::session_changed` under the holder lock, synchronously. So the held snapshot read afterwards is the
result of the field write, and both assertions (every emitted `MeasuringChanged` page and `t.runtime.snapshot()` on
`Properties`) would fail if a field write re-armed the page. The `all(..)` over emitted pages is vacuous on zero
emissions, but the held-snapshot assertion still covers that case. Continue → `Dimensions` kept. Helper `page_changes`
traces to C2(e) only. Settled areas of r1 not re-verified.
**Triage.** No blocking items remain, so nothing to classify MUST/DROP. Notes N1–N6 from r1 stay in
`docs/implementation/backlog_uc_review/UCf_measuring_opens_and_drawings.md`; no new notes.
