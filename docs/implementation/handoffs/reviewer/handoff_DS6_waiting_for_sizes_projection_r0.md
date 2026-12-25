---
plan: DS6_waiting_for_sizes
role: projection
round: 0
verdict: AMENDMENTS_REQUIRED
date: 2026-12-25
actor: opus (pipeline-projectionist)
---
# Projection of DS6_waiting_for_sizes (round 0)

The plan can be built, but not yet without guessing. An implementer would have to choose five things that decide whether
the owner pays for drawings that cannot be right, or whether a waiting drawing is still sent to the shop:
- how the publish count learns that a drawing is waiting;
- what makes the file of a view that waited once its value arrives;
- whether the existing "redraw on a value change" paths keep running on a waiting view;
- which error a refused action returns;
- where the card carries the missing measurements' names.

Each has an answer in the book or an obvious smallest option, so nothing needs the owner. The orchestrator should fold the
amendments below into the plan, add the missing files to its perimeter, and then compile the implementer prompt.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner. Every point below is a plan gap or a free choice that the book (08D MC-DI12, M-DI14) already
settles, or that the plan can delegate.

## Gate check
- Intention `docs/intention/intention.md`: **RATIFIED**. The 08D §32/§32A/§32B amendments E48, E50 and E51 are ratified
  (map row 08D).
- `depends_on`: `plans/DS1_drawn_at.md` Tracker APPROVED (2026-12-24); `plans/DS5_delivered_files.md` Tracker APPROVED
  (2026-12-25).
- No upstream handoff for DS6 sits in `OWNER_DECISIONS_PENDING`. The tree is clean at `f2218e28`
  (branch `feature/drawing-sheet`).

## Decision ledger
| # | Decision point (where the artifacts stop deciding) | Class | Proposed routing |
|---|---|---|---|
| L1 | **How publish readiness learns a delivered drawing waits.** Readiness is computed in core (`services/publish.rs:367` `drawing_partition`, calls `not_ready(state, has_webp)`). The derived state needs `FieldValues`, which only research's new `sizes.rs` builds; core cannot call research. Core also has no `sheet_key` on `PublishIllustration` (`domain/publish.rs:244`), so it cannot apply the C8 exception itself. `services/publish.rs` is **not** in "Files expected to change", and the registry names no port method. | plan gap | Amend: add a method to the `PublishDrawings` port (`services/publish.rs:58`), e.g. `waiting(session_id) -> Result<HashSet<i64>>`: illustration ids whose view is not set up or waiting, with the MC-DI12 exception already applied (published and no row with `sheet_key` → empty). Implement it in `integrations/src/lib.rs` `IllustratorPublishDrawings` over `IllustratorApi` (`api.rs`). Register the name in master plan §4.5. Add `crates/core/src/services/publish.rs` to the perimeter. **Fail closed:** unlike `lines_missing` (`unwrap_or_else` → no count, `publish.rs:409`), an error here must not let a drawing through as sendable. State which way it fails (recommended: the preview and confirm return the error). |
| L2 | **"Not ready" vs "not sent".** Task 3 changes only `not_ready`. In `drawing_partition`, the `sendable` arm matches first (`publish.rs:382`), so a waiting `to_check` drawing with a file would still be **sent** and never counted. M-DI14 says it "is not sent". | plan gap | Amend Task 3: a delivered drawing in a derived wait state is neither sendable nor frozen. It counts in `drawings_not_ready`. Say whether `sendable`/`not_ready` gain a `waiting: bool` parameter or the partition checks it first, and re-derive `illustrations.rs` `id4_c6a` accordingly. |
| L3 | **What composes a stored no-file row when its value arrives (PC-8, C5(a) "its file is made with zero calls").** No scan step does this today. `redraw_values` and `redraw_shape` skip rows with `webp_sha == None` (`actions.rs:635`, `820`). The candidate loop only places views **without** a row (`trigger.rs:538` `bare`), and a photo that already had a run is never drawn again (`had_run`). The plan names no task for it. | plan gap | Amend Task 5 (or add a task): name the stored state of a "drawing and points stored, no file" row (recommended: today's composed state with `webp_sha = None`, so the derived wait shows on the card). Name the scan step that composes it, with no call, once its view is sized (e.g. `redraw_values` accepts a row with a drawing and no file when `view_size` is `Sized`). |
| L4 | **Do the existing no-call and auto paths run on a waiting view?** Clearing Height on a delivered view makes `redraw_values` recompose it without the height line (E22: an empty line is dropped) and write a new file. C7 requires "file and approval kept". `redraw_values` and `redraw_lines` can also queue a `place` run (spots call) for a newly counted line (`actions.rs:723–757`). That is a provider call for a waiting view, against M-DI14. | plan gap | Amend Task 4/5: `redraw_values`, `redraw_lines` and `redraw_shape` skip, and queue nothing for, a row whose view is not set up or waiting, except in the MC-DI12 exception (L9). Declare this as a re-derivation for any older test that clears a Drawn at field of a delivered view. |
| L5 | **The refusal's error (C6).** "Refused with the view's sentence": no variant carries a sentence. `Error::IllustrationActionRefused` has no payload (`core/src/error.rs:23`). `Error::ValuesMissing { labels }` is registered for DS11/DS12 and does not exist yet. `core/src/error.rs` is not in the perimeter. | plan gap | Amend: name the error and its code. Recommended: a new `Error::ViewNotReady { state, names }` → code `view_not_ready`, data `state` = `not_set_up`\|`waiting_values`, `names` (409). Register it in §4.1 and add `error.rs` to the perimeter. C6 then asserts the code and data, not English. |
| L6 | **Where the card carries the names (C1).** `IllustrationCard` (`api.rs:21`) has no field for "Height, Depth". A new field also changes `apps/desktop/src-tauri/src/commands/illustrations.rs` (DTO `From` at 121, struct literal at 666) and `bindings.ts`. Neither is in the perimeter, and `drawingWords.ts` needs the names to render the sentence. | plan gap | Amend: either carry the names in the existing `reason` (no DTO change; recommended, smallest), or add a named field (e.g. `waiting_for: Vec<String>`) and put `commands/illustrations.rs`, `bindings.ts` and the `export_bindings` step in the perimeter. Also name the label source: guide dimension `label`, else the field's definition label (as `run.rs:733` does). |
| L7 | **The sentence of a view both without its photo and without a value, for C6.** By MC-DI12 first match, its card says "Waiting for shot N". Refusing **Use another shot** "with the view's sentence" would answer "Waiting for shot 2" to a person who is choosing a shot. | plan gap | Amend Task 6: the hand actions test sizing only (`NotSet` → not set up, `Missing` → waiting for values). The shot clause does not refuse them: a sized view without a photo stays choosable (§30.4). |
| L8 | **Other actions that queue runs.** `illustration_tap_piece` queues a `correct` run with a style call ("refused as Send back is", `actions.rs:1808`). `illustration_shot_follow` (Back to shot N) queues Draw's rule (`actions.rs:1283`). Neither is among MC-DI12's four, but both would make a paid call for a waiting view (M-DI14 "zero provider calls"). | plan gap | Amend Task 6: `tap_piece` is refused as Send back is. `shot_follow` drops the choice and queues nothing for a waiting view; the scan starts it when the value comes. Add one case to C6 or declare them out of scope with a reason. |
| L9 | **The C8 exception beyond readiness.** For a published session still on the old layout, the plan does not say what the card shows (derived wait vs today's state), or whether today's value redraw still recomposes its drawings in DS6. MC-DI12 moves such a product "onto the sheet" on a value change, which is DS7's job. | free choice | Delegate explicitly. Recommended: the card shows today's state (its files are ready), and today's value redraw runs as before until DS7. Record it in "Delegated choices". |
| L10 | **"Waiting for shot N" now also covers a view with a row.** The MC-DI12 order applies to every exported view. A delivered row whose container was emptied shows `out_of_date` today (DI5.6). Under first-match it becomes `waiting` (shot N). Tests asserting `"out_of_date"` on cards exist (`uca_runtime.rs`, `cr42_publish_approves.rs`, `ic2_sets.rs`, `ucm_shot_choice.rs`). Some may hit this case. | plan gap | Amend Notes: declare this re-derivation, or scope the shot clause to views without a row and say why. The book's literal reading is the former. |
| L11 | **Where C3(b) can be tested.** Its five writers (product form, measuring reading, count field, Drawn at confirm, set change) reach the engine only through app wiring: `ResearchObserver` in `integrations/src/lib.rs:2669`, and `guide_save`/`announce` in `apps/desktop/src-tauri/src/commands/{dimension_guide.rs:351, templates.rs:437}`. The research engine harness writes values straight to the store with no event (`harness.rs:1100` `put`). In `crates/research/tests/engine/ds6_waiting.rs`, C3(b) could only call `illustrator_noted` by hand, which proves nothing about the writers. | plan gap | Amend: C3(b) lives in the testkit suite (e.g. `crates/testkit/tests/suite/sheet/ds6_start.rs`, registered in `sheet/mod.rs`; §4.6 updated) at the command/service boundary each writer uses. The delegated choice "which events note a session" then has a test that fails when one is missing. Name which perimeter files a missing note may touch: today only `integrations/src/lib.rs` is listed. If the measuring or form path emits no heard event, the fix lands in core or `src-tauri`. |
| L12 | **Task 1's shared testkit builder does not exist.** No shared illustrator builder exists in `crates/testkit/tests/suite/illustrator/` (`mod.rs` declares modules only). Each file builds its own guide: `view_add` appears in 14 illustrator, sheet, tape and kept-view files, about 60 calls. Tests that draw are outside `illustrator/` too (`tape/ucf_drawings.rs`, `sheet/ds5_files.rs`, `cr28_kept_views.rs`). In the engine, `id2_runs.rs` `ill_with` is shared by about 24 files, but `cr38_set_view_examples.rs`, `cr39_beside_the_part.rs` and `va3a_example.rs` call `view_add` themselves. | plan gap | Amend Task 1 and the perimeter: list the files whose guides must gain a Drawn at, by name (or say "every test file that drives a run or a card over a guide view, enumerated in the handoff"). Say whether a shared testkit builder is to be **created** (e.g. `sheet/fixtures.rs`, already promised in §4.6) or each builder gets one line. |
| L13 | **C5(a)'s "zero calls" when the value arrives depends on the waiting view's line rules.** In the run, spots and examples are asked only for counted lines, i.e. lines with a value (`run.rs:776` `counted_lines`). If the arriving value belongs to a `spots`/`example` line of the waiting view, today's DI5.7 rule queues a `place` run, a call. | plan gap | Amend C5(a)'s fixture: the waiting view's lines are `extent` (rule-placed), or its missing field is a Drawn at field with no line. Or state that a newly counted spots line follows DI5.7 (one `place` run), and assert that count instead. |
| L14 | **`ViewWait::WaitingForValues(Vec<String>)` holds keys or names.** `ViewSize::Missing` gives attribute keys in guide order. | free choice | Delegate: keys inside, names only at the card (recommended), so DS7's sheet plan compares keys. |
| L15 | **A view with no container and no `detail_of`, drawn from a chosen shot.** It is neither exported nor a detail view, so MC-DI12's candidate rule says nothing about it. | free choice | Delegate: treat it as exported for the check (it has a size question like any exported view) and record that in the handoff. |

## Reality checks
- Every existing path in "Read first" and "Files expected to change" resolves: `trigger.rs`, `actions.rs`, `run.rs`,
  `place.rs`, `api.rs`, `mod.rs`, `store.rs`, `core/src/mechanisms/{illustrations.rs, drawing_size.rs}`, `id2_runs.rs`,
  `cr33_published.rs`, `cr37_nothing_to_draw.rs`, `ucl_views.rs`, `ucl_cards.rs`,
  `apps/desktop/src/features/workspace/drawingWords.ts`, `docs/guide/{02,03,04}_*.md`. `sizes.rs`, `sheet_plan.rs` and
  `ds6_waiting.rs` are correctly marked new.
- **Missing from the perimeter** (found by walking the tasks): `crates/core/src/services/publish.rs` (L1, L2),
  `crates/core/src/error.rs` (L5), and either `apps/desktop/src-tauri/src/commands/illustrations.rs` + `bindings.ts` or
  nothing (L6). Also the testkit file for C3(b) (L11) and the enumerated fixture files (L12).
- "Fixture builders of … `crates/testkit/tests/suite/illustrator/` (Task 1)" and Task 1's "the testkit's" builder do
  not resolve to a symbol (manifest property 2; L12).
- DS1's outputs are present as the registry says: `FieldValues`, `ViewSize::{NotSet, Missing, Sized}`, `view_size`,
  `size_filled`, `exported_views` (`drawing_size.rs:9–134`). `view_size` already returns `NotSet` for a Drawn at naming a
  key that is not a dimension of the guide (PC-3, `measurable`). `Missing` lists keys in guide-dimension order, each once,
  which matches MC-DI12 "guide order, each once".
- DS5's outputs are present: `Illustration.file_format`, `sheet_key` (written `None` everywhere in the old composition,
  `run.rs:1035`, `trigger.rs:575`). So in DS6 **every** published session is in the MC-DI12 exception. C8 is satisfiable,
  and its "unpublished" half is the only half where the gate bites.
- `placed_views` is already set only after `Queued::Queued` (`trigger.rs:670`). Task 4's second sentence is a
  constraint to keep, not a change.
- §4.5 names the card states `not_set_up` and `waiting_values`, with `waiting` kept for the shot. That is consistent with
  C1 once L6 settles where the names go.

## Criteria decidability (can the test be written now · is the fixture producible)
| Row | Writable now? | Fixture producible? | Finding |
|---|---|---|---|
| C1 | No: the expected outcome is English sentences at a service boundary that returns `state` strings. | Yes (DS1 Drawn at, `ill`-style guide; labels from definitions) | Restate as `state` + names per L6: `not_set_up`; `waiting` with `shot = 2`; `waiting_values` with names `["Height","Depth"]` (guide lists Height before Depth); today's `state`. |
| C2(a), C2(b) | Yes | Yes (engine fakes count calls; scan via `illustrator_scan`) | The photo must carry no other, sizable view; say so in the fixture. |
| C3(a) | Yes, in the engine with a hand-called `illustrator_noted` after each write | Yes | Requires quiet time elapsed (fixture `quiet_seconds: 1` plus clock advance), as `id2_c13a` does. |
| C3(b) | **No** at the named boundary | Not in the engine program: the writers are app wiring | L11. Also "a set change" is ambiguous: a set's Drawn at difference saved, or the session's template moving to another set. Name one or both. |
| C4 | Yes | Yes | None. |
| C5(a) | Only after L3 | Depends on the line rules | L3 (what composes) and L13 (zero calls only with rule-placed lines). |
| C5(b) | Yes after L3 names the stored state | Yes: clear the value between the run's start and `result` (the fakes' style answer callback or a second store write before `execute` ends) | "The view waits" = derived card state `waiting_values`; the row is stored without a file (L3). |
| C6 | Only after L5, L7, L8 | Redraw and Send back need an illustration row: the fixture must deliver first, then clear the depth or un-confirm | Expected error code per L5. Say whether "Use another shot" stores the choice when refused (recommended: nothing stored). |
| C7 | Only after L1, L2, L4 | Yes | "Write it again" with the same value: `shown == stored`, no recompose, the same sha. State that it is the same value. |
| C8 | Only after L1 | Yes (no row has `sheet_key` in DS6) | "Unchanged" = same `webp_sha`, `approved`, and counted in `drawings_sent`. |

No row's fixture is owned by an external dependency (rule 17 does not bite). Provider calls are the engine's own fakes.

## Trace verification
- Every row traces to MC-DI12, M-DI14 or PC-8. Master plan §10 gives M-DI14 to C2–C5.
- **M-DI14's "is not sent" is served by no row.** C7 asserts "not ready", which is not the same (L2). Amend C7 to also
  assert that the drawing is absent from the frozen items (`drawings_sent`), or add the case to C2.
- M-DI14's "from any screen" is served only once C3(b) is at a boundary where the screens' writers run (L11).
- MC-DI12 "Exception" → C8; "By hand" → C6; "In flight" → C5(b); "No call" → C2, C4; "Start" → C3. All served.

## Write perimeter of this session
- Written: this file only. No code, plan, intention, tracker or prompt edited. No commit. No archgraph in this repo.

## Appendix (non-authoritative; discard): the skeleton that produced the ledger
`sizes.rs::field_values(tx, guide, item_id) -> FieldValues`: keys = every Drawn at key plus `count_key`s;
`values_now`, `unit_lengths`, counts. Then `view_wait(guide, view, values, source) -> Option<ViewWait>`, MC-DI12 first
match, applied to exported views only. The card list applies it before `run_place` and the row state. `scan_views` drops
waiting views from `views` per photo before the `bare`/`any_open` computation; a photo with no remaining drawable
exported view and at least one exported view is skipped. `result()` re-checks `view_wait` per view and skips
`put_delivered` for a waiting one. The redraw paths skip waiting views. The actions call `view_wait` (sizing part only)
first. The `PublishDrawings` port's `waiting` feeds `drawing_partition`.
