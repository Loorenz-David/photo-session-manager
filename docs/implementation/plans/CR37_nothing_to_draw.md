---
phase: CR37_nothing_to_draw
title: A line with nothing to draw never blocks a drawing — a line whose measurement has no value on the piece is not asked, not drawn and never makes the drawing Needs points (placed when the value comes: a rule line at once with no call, a named-spot or example line by one place run); a line of a measurement that is not required can be left out of one piece's drawing with "Not on this piece", kept through Redraw, recomposes, value changes and a new photo, reset when the guide line changes, undone with "Show it again"; unpublished drawings blocked only by such lines are recomposed once with no call; publishing unchanged
difficulty: high
projection: no
depends_on: [CR36_lines_across_and_sums, VA5b_try_on_pieces]
blocked_on: none
---
# CR37 — A line with nothing to draw never blocks a drawing (changelog E22; book `08D` §22 rules 1–3)

**Tracker:** APPROVED (2026-12-10, opus: review r1 APPROVED_WITH_NOTES; perimeter = the 3 checkpoints' declared paths (`579988f4`, `ac909171`, `ef6d0e88`; `readGuard.ts` a declared deviation); Review-mode commands all green (place lib 5, engine cr37_/va5a_/cr36_ 66, suite illustrator 128, workspace UI 38 files / 254); all 36 rows have a boundary test that fails on a wrong outcome; Review-mode reading checks hold; H1–H8 hold; 4 notes in `backlog_corrections/CR37_nothing_to_draw.md`.)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of each plan named there: CR36 in `master_plan_corrections.md`'s track, VA5b in
`master_plan_settings.md`'s track; both APPROVED on branch `feature/settings-kit`.)

## Goal
`master_plan_corrections.md` §5 **NV** (NV1–NV7): (U1) which lines count (NV1), no call for a line that does not count
(NV2), a value that comes later (NV3), "Not on this piece" and "Show it again" in the research service with their
storage and lifetime (NV4), approval asked again when a line becomes Needs points (NV5), the one recompose of
unpublished drawings that were Needs points (NV6); (U2) the card's data, the two commands and the window's buttons and
words (NV7); the guide.
**Not here:** publishing (the shop gets the measurement's value as today; PB.1 unchanged, book §22 rule 3); the guide,
the Settings Views page, the view's example drawing and Try on (TO.2 asks every example line as today, book §22 rule
3); Place points (it lists every line of the view as today, a left-out or value-less one included); Keep as guide and
the highlight render (unchanged); the phone (it shows no drawings); a sum line's missing-member caption (LA3 (f), kept);
the drawings of published sessions (they change only when composed for another reason, as book §20 rule 4).

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 2 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR37·C<n>(<row>)`. Tests are named after their row (`cr37_c2a_<slug>`).
- **Open details:** book `08D` §22 (rules 1–3), read with §6 steps 5–6, §7.1, §19 (Required), §21 rule 3;
  `master_plan_corrections.md` §5 **NV**, §4.32, §6 v23, §8 v23; `master_plan_illustrator.md` §5 DI3.7, DI4, DI5.6,
  DI5.7, IS1, IS5, GS.7; `master_plan_settings.md` §5 XC; then the smallest option. Record each under **Assumptions**
  in the Review log.
- §3's Perimeter rule applies. Existing suites stay green unchanged, except these **declared additions** (each listed in
  the handoff): the exact column lists of `illustrations` in `crates/testkit/tests/suite/p01_storage_identity.rs`
  (~372) and `crates/testkit/tests/suite/illustrator/id2_guide.rs` (~174) gain `not_on_piece`;
  `crates/research/tests/engine/cr36_lines.rs` ~527 `assert_eq!(place::LAYOUT_VERSION, 1)` becomes a contract
  assertion (`place::LAYOUT_VERSION >= 1`, rule 13: it pinned a literal NV6 raises); every
  `place::compose_view(…)` call in a test gains the new marks argument (an empty set); the `IllustratorApi` impl
  `BlockingFinish` in `apps/desktop/src-tauri/src/lib.rs` (~6665) gains the two methods; the command table of
  `id2_c29c_illustrator_commands_without_the_engine_answer_research_unavailable` (`lib.rs` ~5701–5960) gains the two
  commands; a vitest module mock of `@/services/illustrations` that a changed component now reads gains
  `illustrationNotOnPiece` / `illustrationShowAgain`; an existing test that asserts approval kept on a **transition
  into** `needs_points` by a value redraw or a `place` run (NV5) is re-derived. Any other re-derived test is named in
  the handoff with the reason.
- **CR32's plan check judges every new statement** (`cr32_query_plans`): `not_on_piece`'s read and write key by
  `(session_id, view_id)` (the table's `UNIQUE(session_id, view_id)`), as `lines_snapshot`'s do. Nothing is added to its
  lists.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR37_nothing_to_draw.md`.
- **Implementer:** the runner default (Codex; Claude Opus when Codex is out). The plan sets no `implementer:` key:
  U1 (research service, run, actions, store, ensure) is most of the work and all of its risk; U2's window part is one
  button, one line of words and a reload in two existing components, the pattern `DimensionActions` already has.
  **`difficulty: high`:** every NV rule must hold on every composition path (the run's result, `recomposed` through
  `redraw_lines`, `redraw_values`, `redraw_shape`, Place points, the two new actions), and each failure is silent: a
  paid call for a line with nothing to draw, a mark lost at a Redraw, every drawing recomposed at every start.
- **Never in the suite:** the network, Capture One, the shop, a real model. The research harness's fakes
  (`crates/research/tests/engine/harness.rs`; `id2_runs.rs` `Ill`; the model fake's `reply` / `requests`).
- **The fixtures** (research rows):
  - **`legs(required)`** = `va5a_example_call::fixture(true, false)` (Front of `ill()`: Width `extent` bottom and Height
    `extent` right with values 45 and 80 cm, the **Leg gap** `example` line with value 109 cm, a `ready` view example),
    then `DimensionGuideService::dimension_update(<Leg gap dimension>, None, None, required)`. `dimension_add` makes a
    dimension required (`core/src/services/dimension_guide.rs` ~939), so `legs(false)` is the owner's "not required".
  - **`bare(required)`** = `legs(required)` with the Leg gap value deleted before the draw: `DELETE FROM
    attribute_values WHERE item_id=<item> AND key='ill.leg_gap'` (the key `va5a_example_call::LEG`).
  - **draw** = `va5a_example_call.rs`'s private `draw` (cut, style, check, shoot 1, tick) copied into the new file as
    `draw_front`; **the example answer** = `recorded()["answer"]` (its `lines[2]` is the Leg gap; `found` set false for
    "not found"); `example_calls(s)` = the model fake's requests with stage `Example` (as `va5a_example_call.rs`).
  - **a value change** = `s.h.put(…)` of the key, then `cr34_parts::value_event(s)` (`illustrator_noted` + a tick).
  - **published** = `cr33_published.rs` `publish` (`published_at`, `published_seq`).
  - **the log** = `cr34_parts::logged`.
- **"No call"** = `cr34_parts::all_calls(s)` (rows of `research_calls`) unchanged and no new `illustrate` run
  (`s.runs()`), each measured across the row's action.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The rules in the research service: lines that count, no call for the others, the value that comes later, Not on this piece / Show it again with their storage and lifetime, approval asked again, the one recompose of drawings from before (NV1–NV6) | 7 | 24 | yes (research, infra ensure) |
| U2 | The card's data, the two commands and bindings, the card's and the large view's buttons and words; the guide (NV7) | 4 | 12 | yes (research list, desktop commands, window workspace, guide) |
| **Total** | | **11** | **36** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §5 **NV**, §4.32, §6 v23, §8 v23, the v23 notes; §5 **ES** (ES4's guards), **LA** (LA3
  (e)–(f) sums, LA6 (f)–(h) the layout version), **LC** (LC7 (c) a count change), **PD** (`may_queue`).
- `master_plan_illustrator.md` §5 DI3.7, DI4, DI5.6, DI5.7, IS1, IS2, IS5, GS.7; `master_plan_settings.md` §5 XC, TO.
- Book `08D` §22, §6 steps 5–6, §7.1, §19 rule 3 ("Required means at least one entry"), §21 rule 3.
- Code: `crates/research/src/illustrator/place.rs` (`view_outcome` ~989, `first_unplaced_reason` ~715, `compose_view`
  ~1049 with the example reason ~1071, `drawn_lines` ~874, `shown_values` ~1025, `settled_placements` ~214,
  `place_lines` ~432, `needed_spots` ~680, `parts_questions` ~473, `lines_snapshot` ~101, `LAYOUT_VERSION` ~179,
  `sum_value` ~311, `dimension_name` ~282, `sum_name` ~299); `run.rs` (`go` ~640: spots names ~688–701, example lines
  ~705–709; `result` ~812: approval ~876–878, the composition ~886–905, the transaction's writes ~928–948);
  `actions.rs` (`store_redrawn` ~113, `recomposed` ~243, `redraw_lines` ~295 with `unanswered` ~377–390,
  `redraw_values` ~458, `redraw_shape` ~579 with its reason ~627–633, `mark_out_of_date` ~664, `illustrations_list_of`
  ~723 with `unplaced` ~800–809, `set_approved` ~865, `replace_points` ~1042, `captions` ~1524, `line_name` ~1595);
  `example.rs` (`lines_for` ~57); `setup.rs` (Try on's `place_lines` / `compose_view` ~1873–1891); `api.rs`
  (`IllustrationCard` ~20, the trait's `points_set` / `points_reset` ~199–207); `api_impl.rs` (~530); `store.rs`
  (`put_illustration` ~994: its column list does not name the new column); `crates/infra/src/sqlite/ensure.rs`
  (`ensure_guide_set_tables` ~191–210); `apps/desktop/src-tauri/src/commands/illustrations.rs` (`IllustrationCardDto`
  ~48, `From` ~88, `illustration_points_reset` ~402); `apps/desktop/src-tauri/src/lib.rs` (registrations ~3471 and
  ~5772, the command table ~5932); `apps/desktop/src/services/illustrations.ts` (~55);
  `apps/desktop/src/features/workspace/{DimensionCard.tsx, DimensionStage.tsx, workspace.css}`.
- Tests to copy from: `crates/research/tests/engine/va5a_example_call.rs` (`fixture`, `recorded`, `answer`, `draw`,
  `geometry`, `example_calls`, `va5a_c3b`, `va5a_c4a`), `cr34_parts.rs` (`all_calls`, `value_event`, `logged`),
  `cr33_published.rs` (`publish`, `published_seq`), `cr36_lines.rs` (~446–530: `layout_version`, a row set back to an
  older version, `relaunch`), `id2_after.rs` (`id2_c22a`: a photo replaced in its container);
  `apps/desktop/src/features/workspace/__tests__/{id3_strip.test.tsx, id3_place_send_keep.test.tsx,
  cr35_frame_shown.test.tsx}`.

## What planning found (verified in code on this branch, 2026-12-10, HEAD 1fa30c8a)
- **Why the stool was blocked.** `view_outcome` (`place.rs` ~1001) makes a view `needs_points` when **any** entry of
  `placed` is not placed, and `compose_view` (~1071–1088) names the first unplaced `example` line ("Show where "Shelf
  height" goes"). `placed` has an entry for every line of the view (`place_lines` ~441). Nothing looks at the values:
  `drawn_lines` (~913–929) already skips a line with no value (`LineLabel::NoValue`) and `shown_values` already leaves it
  out of the snapshot, but the state does not.
- **Calls made for a value-less line.** The run's spots names come from `needed_spots(&lines, &human)` (~692) and its
  example lines from `example::lines_for` (~705), both over every line of the views; only `parts_questions` (~488) skips
  a list with no entries (`m >= 1`). The GS.7 line redraw's `unanswered` (`actions.rs` ~377–390) uses the same two, so
  an edit of any line of the stool's view would queue a `place` run that asks for the shelf again. The example call is
  skipped only when its list is empty (`run.rs` ~556).
- **No value is one test.** `values_now` (`place.rs` ~770) leaves a key out of the snapshot for no row, a cleared row,
  an invalid row, and a value `lengths::snapshot_value` refuses (`core/src/mechanisms/lengths.rs` ~13: a Dimension
  without value and unit, a decimal that is not a number, a list with no entries). So "has a value" = "the key is in the
  snapshot", and a sum's = "every member's key is" (`sum_value` ~325 already treats a member absent, or a list with no
  entries, as `Missing`).
- **Hand points live in `illustrations.human_points`** (JSON `{line id: NormEnds}`, `place::human_points` ~362 parses it
  into `HashMap<String, NormEnds>` and **drops every entry on a parse error**), so a mark of another shape cannot share
  that text. They are cleared by a source change (`mark_out_of_date` ~692, DI5.6) and by a new photo's run (`run.rs`
  ~863–865 keeps them only for the same photo); **no code clears them when a guide line changes** (book §22's "(as hand
  points are, §6)" — §6 step 6 keeps them while the photo is the same). The mark follows book §22's own words: "reset
  only when the guide line itself changes" (§8 v23).
- **A column the upsert does not name survives every row write.** `put_illustration` (`store.rs` ~994) upserts a fixed
  column list; `lines_snapshot`, `export_shape` and `layout_version` are written beside it by `run.rs` ~933–948 and
  `store_redrawn` ~121–138 and survive approve, remove and out of date. `illustrations.not_on_piece` follows them
  (ensure step, no migration).
- **Required is per dimension, in the effective guide.** `GuideDimension.required` (`core/src/domain/dimension_guide.rs`
  ~12); a set may change it (IC2), and every illustrator read goes through `effective_guide(session_id)` (GS.6).
- **The one recompose already exists.** `redraw_shape` (`actions.rs` ~579) recomposes an unpublished session's settled
  drawing with no call when its stored layout version is below `LAYOUT_VERSION` (~629); CR36 raised it to 1. NV6 adds
  version 2, which applies only to drawings that were `needs_points`.
- **The card.** `actionsOf` gives `needs_points` `['place', 'remove']` (`DimensionCard.tsx` ~64); `wordsOf` shows the
  stored reason (~47); the large view reuses `DimensionActions` and `wordsOf` (`DimensionStage.tsx` ~137, ~152). The
  card's `unplaced` names come from the stored geometry (`actions.rs` ~800–809) with no look at the values.
- **Try on shares `place_lines` and `compose_view`** (`setup.rs` ~1873–1891): placement stays as it is and the marks are
  passed empty there, so Try on's lines and `found` are unchanged (book §22 rule 3).

## Unit 1 — The rules in the research service

**Unit id:** `CR37·U1` · **Rows:** CR37·C1–C7 · **Changes app files:** yes

### Goal
NV1–NV6: a line counts only with a value and without a mark; only counted lines decide the state and the reason, are
drawn and are asked; a value that comes later places its line (rule at once, a call line by one place run, or needs
points without `may_queue`); the mark's storage, its two actions, its lifetime and its reset; approval asked again on a
transition into needs points; version 2 of the layout for drawings that were needs points.

### Files
New: `crates/research/tests/engine/cr37_nothing_to_draw.rs` (and `mod cr37_nothing_to_draw;` in
`crates/research/tests/engine/main.rs`). Edited: `crates/research/src/illustrator/{place.rs, run.rs, actions.rs}`,
`crates/research/src/illustrator/setup.rs` (Try on passes no marks), `crates/infra/src/sqlite/ensure.rs`, the declared
test lines of "How to work this plan".

### Core mechanisms
- `place::has_value` (NV1 (a)) — C1 (input → output on the real function, inline in `place.rs`).

### Ordered tasks
1. `place.rs` (NV1, §4.32): `has_value`, `counts`, `line_entry` (and `lines_snapshot` built from it, its text
   unchanged), `asked_line`; `compose_view(…, marked: &HashSet<i64>)`: the state, the reason and "unknown unit" from the
   counted lines only, the drawn lines without the marked ones, the geometry and the values snapshot of every line as
   today; `LAYOUT_VERSION = 2` and `layout_outdated`; `stored_not_on_piece`, `store_not_on_piece`,
   `not_on_piece_lines`, `kept_not_on_piece`.
2. `ensure.rs`: `illustrations.not_on_piece TEXT NOT NULL DEFAULT '{}'` beside `layout_version`; the two column lists.
3. `run.rs` (NV2, NV4 (f), NV5): `go` asks only counted lines (spots names, parts questions, example lines); `result`
   passes each view's marks to `compose_view`, writes `kept_not_on_piece` in its transaction beside `lines_snapshot`, and
   stores `approved` false on a transition into `needs_points` of a `place` run.
4. `actions.rs` (NV2–NV6): `recomposed` reads the row's marks and passes them, and fills the guide's missing dimension
   labels from the fields as `run.rs` `go` does (~660–667), so the reason names the line as the run does (NV1 (f));
   `store_redrawn` writes
   `kept_not_on_piece`; `redraw_lines`' `unanswered` over counted lines; `redraw_values`' newly counted call lines and
   the approval transition; `redraw_shape`'s `layout_outdated`; `illustration_not_on_piece`, `illustration_show_again`.
5. `setup.rs`: Try on passes an empty mark set.
6. Tests (C1–C7).

### Criteria (7 criteria, 24 rows)
Boundary for C1: `place::has_value` on a guide built in the test (`DimensionGuide` with dimensions `w`, `l` and a sum
line `sum_of [w, l]`). Boundary for C2–C7: the research harness (`ill()`), the fixtures, "no call", the log and
"published" of "How to work this plan"; `view(s)` = `s.view(s.front)`; "drawn" = `place::drawn_view` over Front's stored
geometry and values snapshot with the marked lines removed, as `va5a_c3d` reads it.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR37·C1(a) | a single line | values `{"w": {"value":"45","unit":"CENTIMETERS"}}`; the `w` line; the `l` line | `has_value` true for `w`; false for `l` (absent) | NV1 (a), 08D §22 rule 1 |
| CR37·C1(b) | a list and a zero | values `{"l": ["50.0"]}`; `{"l": "0"}` (a decimal); `{}` | true; true (zero is a value); false | NV1 (a) (an empty list is never in a snapshot, `snapshot_value` ~24) |
| CR37·C1(c) | a sum line | the sum line with values of `w` and `l`; with `w` only | true; false | NV1 (a), 08D §22 rule 1 ("for a sum line: any member without a value, as §21 rule 3") |
| CR37·C2(a) | no value, no call, not blocked | `bare(false)`; draw | the run's calls `["style", "check"]`; `example_calls` 0; Front `to_check`, `reason` `None`; a WebP; "drawn" has Width and Height and no Leg gap | NV1 (c)–(d), NV2 (a)–(b), 08D §22 rule 1 ("not placed, not drawn and never makes the drawing Needs points; no spots or example call") |
| CR37·C2(b) | required makes no difference without a value | `bare(true)`; draw | the same outcome as C2(a) | NV1 (b) (rule 1 holds for every line; Required is rule 2's) |
| CR37·C2(c) | a named-spot line without a value | `va5a_example_call::fixture(true, true)` (Front gains the Seat height `spots` line), the Seat height value deleted (`key='ill.seat_height'`), the example answered with `recorded()["answer"]`; draw | no model request of stage `Spots`; the run's calls `["style", "check", "example"]`; Front `to_check` | NV2 (a), DI4 ("one spots call per drawing, made when there are spot names") |
| CR37·C3(a) | a rule line's value comes | `legs(false)` with the Height value deleted before the draw, the example answered; draw (Front `to_check`, "drawn" without Height); then Height 80 cm (a value change) | no call; Front `to_check`; its `webp_sha` changed; "drawn" has Height `80 cm` | NV3 (d), 08D §22 rule 1 ("a rule line at once without a call") |
| CR37·C3(b) | an example line's value comes, found | `bare(false)`; draw; `illustration_approve(<Front>)`; the example answered with `recorded()["answer"]`; Leg gap 109 cm (a value change); ticks until no run is open | exactly one new `illustrate` run, kind `place`; `example_calls` 1; the Leg gap geometry entry has `origin` `model`; Front `to_check`, `approved` true | NV3 (a)–(b), NV5 (kept when the line is placed), 08D §22 rule 1 ("by one place run … (one call), as a new line would be") |
| CR37·C3(c) | the same, not found | as C3(b) with the answer's `lines[2].found` false | one new `place` run; `example_calls` 1; Front `needs_points`, reason `Show where "Leg gap" goes`, `approved` false | NV3 (b), NV5, 08D §22 rule 1 ("a line that becomes Needs points asks again") |
| CR37·C3(d) | a published session | `bare(false)`; draw; approve; published; Leg gap 109 cm (a value change) | no call; no new run; Front `needs_points`, reason `Show where "Leg gap" goes`, `approved` false | NV3 (c), NV5, PD1 (no automatic run for a published session) |
| CR37·C4(a) | another line's edit asks nothing | `bare(false)`; draw; Width's line moved (`line_set` of Width with its spec at `side` `top`, `row` 0); `tick(1_100)` | no call; no new run; Front `to_check`; the log has `illustrator.redrawn illustration=<Front> reason=lines calls=0` | NV2 (a) (GS.7's `unanswered`), 08D §22 rule 1 |
| CR37·C4(b) | the value-less line's own edit asks nothing | `bare(false)`; draw; the Leg gap line's spec changed (its `ends.a.x` 0.271 → 0.25, `line_set`); `tick(1_100)` | no call; no new run; Front `to_check` | NV2 (a) (XC.4 re-asks only a line that counts) |
| CR37·C5(a) | Not on this piece | `legs(false)`, the answer's `lines[2].found` false; draw (Front `needs_points`); captured: `illustration_not_on_piece(<Front>, <Leg gap line>)` | `Ok`; no call; no new run; Front `to_check`, `reason` `None`, `approved` false; the Leg gap geometry entry kept (`a` null, as stored); "drawn" has no Leg gap; `stored_not_on_piece` = `{"<line id>": line_entry(Leg gap)}`; the log has `illustrator.redrawn illustration=<Front> reason=not_on_piece calls=0`; then `illustration_approve(<Front>)` is `Ok` | NV4 (a)–(c), 08D §22 rule 2 ("so the drawing can reach To check and be approved") |
| CR37·C5(b) | a required measurement is refused | `legs(true)`, not found; draw; `illustration_not_on_piece(<Front>, <Leg gap line>)` | `Err(IllustrationActionRefused)`; Front `needs_points`; `stored_not_on_piece` = `{}` | NV4 (c), 08D §22 rule 2 ("A required measurement's line never offers it") |
| CR37·C5(c) | what cannot be left out | C5(a) before the action: the Side seat line's id on Front; then `illustration_remove(<Front>)` and the Leg gap line | `Err(NotFound)`; `Err(IllustrationActionRefused)` | NV4 (c) |
| CR37·C5(d) | Show it again | C5(a)'s state; captured: `illustration_show_again(<Front>, <Leg gap line>)`; then the same call again | first: `Ok`; no call; Front `needs_points`, reason `Show where "Leg gap" goes`; `stored_not_on_piece` = `{}`; the log has `reason=shown calls=0`; second: `Err(IllustrationActionRefused)` | NV4 (d), 08D §22 rule 2 ("Show it again puts the line back (… or Needs points)") |
| CR37·C6(a) | kept through Redraw | C5(a)'s state; the style, check and example fakes answered again; `illustration_redraw(<Front>)`; ticks until no run is open | the new run's calls `["style", "check"]` (no example call); Front `to_check`; the mark still applies (`stored_not_on_piece` unchanged) | NV2 (a), NV4 (e), 08D §22 rule 2 ("a Redraw … keep[s] it") |
| CR37·C6(b) | kept through a value change | C5(a)'s state; Leg gap 110 cm (a value change) | no call; no new run; Front `to_check`; the mark unchanged | NV3 (a) (a marked line is not newly counted), NV4 (e) ("a value change keep[s] it") |
| CR37·C6(c) | kept through a new photo | C5(a)'s state; Front's photo replaced in its container (as `id2_c22a`), the fakes answered for the new photo; ticks until no run is open | Front delivered from the new photo, `to_check`; no example request in its run; the mark unchanged | NV4 (e), 08D §22 rule 2 ("reset only when the guide line itself changes") |
| CR37·C6(d) | reset when its guide line changes | C5(a)'s state; the example answered with `recorded()["answer"]`; the Leg gap line's spec changed (`ends.a.x` 0.271 → 0.25); ticks until no run is open | `stored_not_on_piece` = `{}`; one new `place` run with one example call; the Leg gap entry has `origin` `model`; Front `to_check` | NV4 (f), XC.4, 08D §22 rule 2 ("it is reset only when the guide line itself changes") |
| CR37·C6(e) | Required switched on later | C5(a)'s state; `dimension_update(<Leg gap>, None, None, true)`; Leg gap 110 cm (a value change) | Front `needs_points`, reason `Show where "Leg gap" goes`; `stored_not_on_piece` still holds the entry | NV4 (b), (f) (a required measurement's mark does not apply) |
| CR37·C7(a) | a drawing from before is recomposed once | `bare(false)`; draw; then, as a drawing made before CR37: `UPDATE illustrations SET state='needs_points', reason='Show where "Leg gap" goes', layout_version=1 WHERE view_id=<Front>`; captured: `relaunch()`, `tick(1_100)` twice | no call; no new run; Front `to_check`, `reason` `None`, `approved` as before; `stored_layout_version` = `LAYOUT_VERSION` (2); the log has exactly one `illustrator.redrawn illustration=<Front> reason=layout calls=0` | NV6 (a)–(d), ES4, 08D §22 rule 1 |
| CR37·C7(b) | a published one is untouched | as C7(a), published before the `relaunch()` | Front `needs_points` with the same `webp_sha`; `stored_layout_version` 1; no `session_changes` row past `published_seq` | NV6 (c), 08D §20 rule 4 (by analogy, the planning prompt's constraint) |
| CR37·C7(c) | a settled drawing that was not needs points is not recomposed | `legs(false)`, found; draw (Front `to_check`); `UPDATE illustrations SET layout_version=1 WHERE view_id=<Front>`; captured: `relaunch()`, `tick(1_100)` | Front's `webp_sha` unchanged; `stored_layout_version` 1; no line containing `reason=layout` | NV6 (b) ("version 2 applies only to a drawing that was needs points") |

### Unit test commands
`cargo test -p psm-research --lib illustrator::place` ·
`cargo test -p psm-research --test engine -- cr37_ cr36_ cr35_ cr34_ cr33_ va5a_ id2_` ·
`cargo test -p psm-testkit --test suite -- illustrator:: p01_storage_identity:: cr32_query_plans::`

## Unit 2 — The card, the commands, the window; the guide

**Unit id:** `CR37·U2` · **Rows:** CR37·C8–C11 · **Changes app files:** yes

### Goal
NV7: the card's `unplaced`, `offer_not_on_piece` and `left_out`; the DTO; `illustration_not_on_piece` and
`illustration_show_again` through `IllustratorApi`, the commands and the bindings; the card's and the large view's
"Not on this piece" and "<name> is left out · Show it again"; the guide files.

### Files
New: `apps/desktop/src/features/workspace/__tests__/cr37_not_on_this_piece.test.tsx`. Edited:
`crates/research/src/illustrator/{api.rs, actions.rs}`, `crates/research/src/api_impl.rs`,
`crates/research/tests/engine/cr37_nothing_to_draw.rs` (C8),
`apps/desktop/src-tauri/src/commands/illustrations.rs` (and its inline tests, C9 (b)),
`apps/desktop/src-tauri/src/lib.rs` (two registrations, `BlockingFinish`, the command table),
`apps/desktop/src/services/{bindings.ts (generated), illustrations.ts}`,
`apps/desktop/src/features/workspace/{DimensionCard.tsx, DimensionStage.tsx, workspace.css}`, the guide files below.

### Core mechanisms
None (the rows are at the research service's list, the command layer and the rendered window).

### Ordered tasks
1. `api.rs` / `actions.rs` (NV7 (a)–(c)): `CardLine`; `IllustrationCard.{offer_not_on_piece, left_out}`; `unplaced` over
   counted lines; `IllustratorApi::{not_on_piece, show_again}` and `api_impl.rs`.
2. Commands (NV7 (d)–(e)): `CardLineDto`, the DTO fields, `illustration_not_on_piece`, `illustration_show_again`, both
   registrations, `BlockingFinish`, the command table; bindings regenerated (`cargo test -p psm-desktop
   export_bindings`); `illustrationNotOnPiece`, `illustrationShowAgain` in `services/illustrations.ts`.
3. Window (NV7 (f)–(g), §6 v23): `DimensionAction` `not_on_piece`, its label, `actionsOf`; the left-out line in
   `DimensionCard` and in `DimensionStage`'s notes; `.dimension-left-out` in `workspace.css` (the caption's type, the
   button as the card's text buttons).
4. Tests (C8–C11); the guide.

### Criteria (4 criteria, 12 rows)
Boundary for C8: `illustrations_list(<session>)`'s Front card, the research harness and fixtures as in U1. Boundary for
C9: the desktop crate's inline tests (`cd apps/desktop && npm run build` once, then `cargo test -p psm-desktop --lib`).
Boundary for C10–C11: the rendered components with `@/services/illustrations` mocked, as `id3_strip.test.tsx` and
`cr35_frame_shown.test.tsx` render them; the card `C` = `{illustration_id: 21, view_id: 3, name: 'Front', state:
'needs_points', reason: 'Show where "Leg gap" goes', webp_path: '/w.webp', unplaced: ['Leg gap'], …}` with the other
fields as `id3_strip.test.tsx`'s card.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR37·C8(a) | the card offers it | `legs(false)`, not found; draw | Front's card: `unplaced` `["Leg gap"]`; `offer_not_on_piece` `{line_id: <Leg gap line>, name: "Leg gap"}`; `left_out` `[]` | NV7 (a)–(b), 08D §22 rule 2 |
| CR37·C8(b) | not for a required measurement | `legs(true)`, not found; draw | `unplaced` `["Leg gap"]`; `offer_not_on_piece` `None` | NV7 (b), 08D §22 rule 2 ("A required measurement's line never offers it") |
| CR37·C8(c) | a left-out line is listed | C8(a), then `illustration_not_on_piece(<Front>, <Leg gap line>)` | state `to_check`; `unplaced` `[]`; `offer_not_on_piece` `None`; `left_out` `[{line_id: <Leg gap line>, name: "Leg gap"}]` | NV7 (a), (c), 08D §22 rule 2 ("Shelf height is left out · Show it again") |
| CR37·C8(d) | a value-less line is never listed | C7(b)'s published row from before (`needs_points`, its stored reason) | `unplaced` `[]`; `offer_not_on_piece` `None`; `left_out` `[]` | NV7 (a), 08D §22 rule 1 ("The card lists nothing for it") |
| CR37·C9(a) | the commands | `id2_c29c`'s command table with `("illustration_not_on_piece", {"id":1,"lineId":1})` and `("illustration_show_again", {"id":1,"lineId":1})`; `bindings.ts` | both answer `research_unavailable` without the engine; `bindings.ts` has `illustrationNotOnPiece` and `illustrationShowAgain` invoking `illustration_not_on_piece` and `illustration_show_again` with `{ id, lineId }` | NV7 (e) |
| CR37·C9(b) | the DTO | `IllustrationCardDto::from(card)` serialized (`serde_json::to_value`) for a card with `offer_not_on_piece` `Some(CardLine{line_id: 5, name: "Leg gap"})` and `left_out` `[CardLine{6, "Shelf height"}]`; and for one with `None` and `[]` | first: `offer_not_on_piece` = `{"line_id": 5, "name": "Leg gap"}`, `left_out` = `[{"line_id": 6, "name": "Shelf height"}]`; second: neither key present | NV7 (d) |
| CR37·C10(a) | the third button | `<DimensionCard>` of `C` with `offer_not_on_piece: {line_id: 7, name: 'Leg gap'}`; click `Not on this piece` | the card's buttons, in order: `Place points`, `Not on this piece`, `Remove`; `illustrationNotOnPiece` called once with `(21, 7)` | NV7 (f), §6 v23, 08D §22 rule 2 ("a third button beside Place points and Remove") |
| CR37·C10(b) | no offer, no button | `C` without `offer_not_on_piece` | the buttons `Place points`, `Remove` only | NV7 (f) |
| CR37·C10(c) | the left-out line | `C` with `state: 'to_check'`, `unplaced: []`, `left_out: [{line_id: 7, name: 'Shelf height'}]`; click `Show it again` | a paragraph whose text is `Shelf height is left out · Show it again`; `illustrationShowAgain` called once with `(21, 7)` | NV7 (g), §6 v23, 08D §22 rule 2 |
| CR37·C10(d) | only on a composed drawing | C10(c)'s card with `state` `out_of_date`, then `drawing` | no text containing `is left out` and no button `Show it again` | NV7 (g) |
| CR37·C11(a) | the large view offers it | `<DimensionStage>` on C10(a)'s card | among its actions the button `Not on this piece`; a click calls `illustrationNotOnPiece(21, 7)` | NV7 (f) (through `DimensionActions`) |
| CR37·C11(b) | the large view shows the left-out line | `<DimensionStage>` on C10(c)'s card | in its notes a paragraph `Shelf height is left out · Show it again`; a click on `Show it again` calls `illustrationShowAgain(21, 7)` | NV7 (g) |

### Unit test commands
`cargo test -p psm-research --test engine -- cr37_` ·
`cd apps/desktop && npm run build` (once, the desktop crate needs `dist/`) ·
`cargo test -p psm-desktop --lib -- commands::illustrations id2_c29c export_bindings` ·
`cd apps/desktop && npx vitest run src/features/workspace` · `npm run typecheck`

## Closing gate (once, after the last unit; master_plan_corrections.md §9)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace --no-fail-fast` (per crate when one command exceeds 10 minutes, each run listed in the handoff;
`master_plan_settings.md` §10 v8, v10) · `cargo clippy --workspace --all-targets -- -D warnings` ·
`cargo fmt --all -- --check` · `cd apps/desktop && npm run typecheck` · `npm test`. Known: three Vision cut-out tests
(`ic4_c4c`, `ic4_c4d`, `id1_c2b`) fail on a Mac whose Apple model file does not load (CR35 Review log); list them, do not
fix them.

## Guide files (flow §7A)
- `docs/guide/04_change_impact.md` §Persistence: the row "The guide's set tables … `illustrations.layout_version`" names
  `illustrations.not_on_piece` (CR37) beside it; a new row — **Lines that count (`place::{has_value, counts,
  asked_line}`, `illustrations.not_on_piece`; CR37, book `08D` §22) ↔ every composition and every call of the
  illustrator**: `compose_view`'s marks, the run's `go` (spots names, parts questions, example lines over counted lines)
  and `result` (marks, `kept_not_on_piece`, the place run's approval), `redraw_lines`' `unanswered`, `redraw_values`'
  newly counted call lines, `redraw_shape`'s `layout_outdated`, `store_redrawn`, the card's `unplaced` /
  `offer_not_on_piece` / `left_out`, the two commands — what breaks: a paid call for a line with no value or left out, a
  drawing stuck in Needs points for a line it cannot have, a mark lost at a Redraw or kept after its line changed, every
  drawing recomposed at every start; test `cargo test -p psm-research --test engine cr37_`.
- `docs/guide/03_rules_and_principles.md` §Dimension illustrator rules: one line — **A line with nothing to draw never
  blocks a drawing** (E22, book `08D` §22): a line whose measurement has no value (a sum: any member) or that is left out
  is not asked, not drawn and never makes a drawing Needs points; its value coming later places it (rule lines with no
  call, a call line by one place run); "Not on this piece" is only for a measurement that is not required, kept until
  its guide line changes; publishing never looks at it.
- `docs/guide/02_architecture.md` §Dimension illustrator: the **Illustrations** bullet names `not_on_piece` (the marks:
  `{line id: the line's entry}`); the **After the run** bullet gains Not on this piece / Show it again (no call) and the
  value that comes later; the **Screens** bullet: the card's third button on Needs points and its "… is left out · Show
  it again" line.
- `docs/guide/05_working.md` §Where the logs are: the reasons `not_on_piece` and `shown` of `illustrator.redrawn`.

## Review mode
The reviewer runs, once: `cargo test -p psm-research --lib illustrator::place` ·
`cargo test -p psm-research --test engine -- cr37_ va5a_ cr36_` · `cargo test -p psm-testkit --test suite --
illustrator::` · `cd apps/desktop && npx vitest run src/features/workspace`. The implementer's full-suite stamp stands.
Only B1–B4 block. Also check, by reading: every caller of `needed_spots`, `parts_questions` and `example::lines_for` in
`run.rs` and `actions.rs` passes counted lines only (Try on in `setup.rs` is the one caller that does not); every
`compose_view` caller passes the row's marks (Try on: empty); every write of a composed WebP writes `not_on_piece` with
`kept_not_on_piece` in the same transaction; `put_illustration`'s column list does not name `not_on_piece`; no line of
`crates/core/src/mechanisms/illustrations.rs` or `services/publish.rs` changed (book §22 rule 3).

## Manual try-out (the narrative is built from this)
On the work Mac, with its real data, on the owner's side tables.
1. A few seconds after the app opens, open the stool's session (Side Tables, "side flat"). Its drawing, which said
   "Needs points" for Shelf height, now reads To check with only its depth line, and can be approved. Settings → AI
   spending shows no new illustrator cost.
2. A side table with a shelf but no Shelf height typed yet: its drawing is To check without the shelf line. Type the
   shelf height: within seconds the drawing shows the line (one small AI call when the line is placed by example), or
   asks for points if the shelf was not found.
3. A piece whose shelf height has a value but whose drawing could not find the shelf: the card shows **Place points**,
   **Not on this piece**, **Remove**. Press Not on this piece: the card says "Shelf height is left out · Show it again",
   reads To check and can be approved. Press Redraw: the line stays out.
4. Press Show it again: the card asks for the shelf's points again.
5. Settings → Dimensions → Side Tables → Measurements: switch Shelf height to Required. On a piece where it was left
   out, change a value: the drawing asks for the shelf again. A Needs points card of a required line has no Not on this
   piece.
6. Publish a session whose shelf line was left out: the shop still receives its Shelf height value.

## Review log

### Implement r1 (2026-12-10, Claude Opus)

**Built.** U1 (`579988f4`): `place::{line_entry, has_value, line_required, counts, counted_lines, asked_line,
layout_outdated, stored_not_on_piece, store_not_on_piece, kept_not_on_piece, not_on_piece_lines}`; `compose_view` takes
the marks, decides state, reason and "unknown unit" from counted lines only and draws only counted lines (geometry and
values snapshot of every line as before); `LAYOUT_VERSION` 2; `illustrations.not_on_piece` (ensure step). `run.rs`:
`go` asks only counted lines (spots names, parts questions, example lines); `result` composes with the marks, writes
`kept_not_on_piece` beside `lines_snapshot`, and a `place` run that turns a drawing into `needs_points` stores
`approved` false. `actions.rs`: `recomposed` reads the marks and fills missing labels from the fields; `store_redrawn`
writes `kept_not_on_piece`; `redraw_lines`' `unanswered` over counted lines; `redraw_values`' newly counted call lines
(queue one `place` run with `may_queue`, else recompose now, `withheld` when auto is on) and the approval transition;
`redraw_shape` uses `layout_outdated`; `illustration_not_on_piece` / `illustration_show_again`. Try on passes no marks.
U2 (`ac909171`): `CardLine`, the card's `unplaced` over counted lines, `offer_not_on_piece`, `left_out`;
`IllustratorApi::{not_on_piece, show_again}`; the two commands, DTO fields (absent when empty), bindings;
`illustrationNotOnPiece` / `illustrationShowAgain`; the card's third button and the "<name> is left out · Show it
again" line (`LeftOutLines`) on the card and in the large view's notes; the four guide files.

**Assumptions.**
1. Example answers of a line that does not count are still used to **place** it (`redraw_lines` reads the latest
   example answers of every example line, as before CR37) and a changed example line's old answer is dropped whatever
   its value; only the decision to **ask** (`unanswered`) looks at counted lines (NV1 (e) "placement is unchanged",
   NV2 (a)). The U1 checkpoint had filtered the answers themselves to counted lines; corrected in U2's commit.
2. A `not_on_piece` text that does not parse reads as `{}` (no mark applies), as a row from before does.
3. NV5 in the run's result applies when there was a previous row whose state was not `needs_points`; a first draw has
   no approval to keep.
4. The left-out line's "Show it again" is disabled while the strip is busy, as the card's other buttons are.
5. The handoff's actor is `opus` (this session ran on Claude Opus), not the template's `codex`.

**Deviations.**
1. `apps/desktop/src/lib/query/readGuard.ts` (outside the plan's perimeter): the CR30 read guard requires every service
   export to be classified; `illustrationNotOnPiece` and `illustrationShowAgain` were added to the write class.
2. `cr36_lines.rs` ~527: the declared contract assertion is written `const { assert!(place::LAYOUT_VERSION >= 1) }`
   (clippy `assertions_on_constants` refuses a runtime `assert!` on a constant).
3. C9(a)'s bindings half is a new inline test `cr37_c9a_bindings_invoke_the_two_commands` in
   `commands/illustrations.rs` (the command table half is `id2_c29c`).
4. `recomposed_with_marks` carries `#[allow(clippy::too_many_arguments)]`, as `compose_view` does.
5. The U1 checkpoint was made by an earlier session of this run; this session checked it against NV1–NV6, finished U2
   and ran the closing gate.


### Review r1 (2026-12-10, opus) — APPROVED_WITH_NOTES
**Perimeter.** `git show --stat` of `579988f4` (U1, 10 paths), `ac909171` (U2, 16 paths), `ef6d0e88` (closing, 5 paths)
= the handoff's declared files; the one path outside the plan (`apps/desktop/src/lib/query/readGuard.ts`, the CR30 read
guard's write class) is a declared deviation the guard requires. `store.rs` (`put_illustration`), `core/src/mechanisms/
illustrations.rs` and `services/publish.rs` unchanged (book §22 rule 3).
**Checks (Review mode, once, tree `dfa97dee` clean).** `cargo test -p psm-research --lib illustrator::place` 5 passed ·
`cargo test -p psm-research --test engine -- cr37_ va5a_ cr36_` 66 passed · `cargo test -p psm-testkit --test suite --
illustrator::` 128 passed · `npx vitest run src/features/workspace` 38 files / 254 passed. The implementer's full-suite
stamp (4066 Rust, clippy, fmt, typecheck, `npm test` 2087) stands.
**Verified correct (by reading).**
- NV1: `has_value` = every key of `line_keys` in the snapshot (a sum: every member); `counts` = value and no applying
  mark; `compose_view` decides state, reason and "unknown unit" from `counted_placed` only and draws `counted` only;
  geometry and values snapshot over every line as before. `asked_line` follows NV1 (f)'s order; the reason uses
  `dimension_name` on a guide whose labels `recomposed` / the run's `go` fill from the fields.
- NV2: every session caller asks counted lines only — `go` (`needed_spots`, `parts_questions` over `counted`; the
  example lines retained only when no mark applies and the line has a value), `redraw_lines`' `unanswered` (changed
  examples ∩ counted, `needed_spots` / `parts_questions` over counted). `redraw_values`' `lines_for` and Place points'
  `lines_for` are placement, not asking. Try on (`setup.rs`) is the one caller that passes an empty mark set.
- Every `compose_view` caller passes the row's marks (run result: kept marks; `recomposed`: stored; the two actions:
  the changed object; Try on: empty). Every composed-WebP write writes `not_on_piece` with `kept_not_on_piece` in the same
  transaction (run result beside `lines_snapshot`; `store_redrawn`). `put_illustration`'s column list does not name it.
- NV3: newly counted call line = counts now, no value in the stored snapshot, stored entry not placed, no human points,
  a spots line with a named spot or an `example::lines_for` line; `may_queue` → one `place` run and `continue`, else
  recomposed now with `withheld` when auto is on. NV5: approval false on a transition into `needs_points` in
  `redraw_values`, Show it again and a `place` run's result; Not on this piece keeps it.
- NV4: storage, `applies` (entry equal and not required, a sum: no member required), the action's refusals and
  `NotFound` order, keep through every recompose and a new photo, reset at the first composition after the line changes.
- NV6: `layout_outdated` = `v < 1 || (v < 2 && needs_points)`; ES4's guards unchanged; written version 2 makes it once.
- NV7: card `unplaced` over counted lines and the stored geometry; `offer_not_on_piece` only on `needs_points` with a
  not-required asked line; `left_out` the applying marks in line order; DTO fields absent when empty; commands thin
  (H8); bindings; `actionsOf` and `LeftOutLines` on the card and in the large view.
- Every row C1(a)–C11(b) has its test at the row's boundary and each test fails on a wrong outcome of the row (handoff
  map checked test by test). H1–H8 hold (no publish change; no core table; commands thin).
**Assumptions** (handoff 1–5): none contradicts book §22 or NV; reported to the owner in the narrative.
**Notes** (`backlog_corrections/CR37_nothing_to_draw.md`, non-blocking): the run's result reads the marks before its
write transaction; four rows have a sub-outcome their test does not assert; the bindings test pins generated text; plans
adding a service export should name `readGuard.ts`.
