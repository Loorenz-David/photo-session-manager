---
phase: DS6_waiting_for_sizes
title: A view is drawn only when it can be sized and its values are there; it starts by itself when they arrive, and nothing is paid before
difficulty: high
projection: done (r0 2026-12-25 AMENDMENTS_REQUIRED, no owner cards; L1–L15 folded in Amendments v2 by the orchestrator; no new round)
depends_on: [DS1_drawn_at, DS5_delivered_files]
---
# DS6 — Waiting for sizes (book `08D` MC-DI12, §32 points 3, 4, §32B point 2)

**Tracker:** APPROVED | 2026-12-25 | opus | review r1 APPROVED_WITH_NOTES: perimeter = the 44 committed paths (`6e9d99d0`); engine 818/818, core 462/462, suite `sheet:: illustrator:: cr28_kept_views:: tape::` 410/410, the 14 camera modules together 170/170, UI workspace 324/324, clippy, fmt, typecheck green (reviewer run); all rows have a boundary test that fails on a wrong outcome; H1–H8 hold; 4 backlog notes.

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker lines of `plans/DS1_drawn_at.md` and `plans/DS5_delivered_files.md` read APPROVED.)

## Goal
The illustrator asks DS1's size function before it spends anything. A view that is not set up or lacks a value says so,
costs nothing, and starts by itself once the reason is gone.
**Not here:** the sheet itself (DS7: drawings are still composed the old way here); "Too many lines to fit the sheet" (DS7,
the state is reserved); the cards' look and the link to Settings (DS10).

## Read first
`master_plan_sheet.md` §3 (re-derivations), §4.3, §4.5, §5 (PC-1, PC-3, PC-8) · book `08D` MC-DI12, §30 (UCl's view states),
§18, §32B · `crates/research/src/illustrator/{trigger.rs (scan_views, queue_illustrate, IllustratorLive), actions.rs
(illustrations_list_of, illustration_draw, illustration_redraw, illustration_send_back, illustration_shot_choose), run.rs,
place.rs (values_now), api.rs}`, `crates/core/src/mechanisms/{illustrations.rs, drawing_size.rs}`,
`crates/research/tests/engine/{id2_runs.rs, cr33_published.rs, cr37_nothing_to_draw.rs}`,
`crates/testkit/tests/suite/illustrator/{ucl_views.rs, ucl_cards.rs}`.

## Files expected to change
`crates/research/src/illustrator/sizes.rs` (new), `crates/research/src/illustrator/sheet_plan.rs` (new: `ViewWait` only),
`crates/research/src/illustrator/{mod.rs, trigger.rs, actions.rs, run.rs, api.rs, place.rs}`, `crates/research/src/store.rs`,
`crates/core/src/mechanisms/illustrations.rs`, `crates/integrations/src/lib.rs`,
`crates/research/tests/engine/{main.rs, id2_runs.rs}`, `crates/research/tests/engine/ds6_waiting.rs` (new),
`apps/desktop/src/features/workspace/drawingWords.ts` (the two new states' words), `docs/guide/{02_architecture.md,
03_rules_and_principles.md, 04_change_impact.md}`. Fixture builders of the older illustrator tests in
`crates/research/tests/engine/` and `crates/testkit/tests/suite/illustrator/` (Task 1).

## Core mechanisms (the only functions that may have unit tests)
None new (the size functions are DS1's).

## Tasks (in order)
1. **Fixtures first.** Every older test guide gets a confirmed Drawn at through its shared builder (`id2_runs.rs` `ill` and
   the testkit's), on fields that have values. Then the older suites must pass before anything else changes.
2. `sizes.rs`: guide, values, declared units and count values of a session → `FieldValues`.
3. The order of states of MC-DI12, derived when read. `not_ready` counts a delivered drawing in one of them.
4. `scan_views`: the check comes before a photo becomes a candidate. `placed_views` is marked only when a run is queued.
5. A run: a view of its photo that waits gets drawing and points stored, no file (PC-8).
6. Draw, Redraw, Send back and Use another shot answer with the view's sentence and queue nothing.
7. A change of any value, count field, guide or set notes the session. Guide.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| DS6·C1 | the card list (service) | views: not confirmed; confirmed, no photo; confirmed, photo, depth and height empty; all there | "Set up this view in Settings › Views"; "Waiting for shot 2"; "Waiting for measurements: Height, Depth" (guide order); today's state | MC-DI12 |
| DS6·C2(a) | scan with fakes | an unconfirmed view with its photo | zero provider calls, no run | MC-DI12, M-DI14 |
| DS6·C2(b) | same | a confirmed view with its photo, depth empty; scanned three times | zero calls, no run | M-DI14 |
| DS6·C3(a) | scan with fakes | photo first, then width, then height | exactly one run, after the last value | M-DI14 |
| DS6·C3(b) | same | the last value written by: the product form; a measuring reading; a count field of 0; a confirmed Drawn at; a set change | one run each time | MC-DI12 "Start" |
| DS6·C4 | same | a view that waited through two scans in this app run | it still starts when the value comes; a second scan queues nothing more | MC-DI12 "No call", M-DI14 |
| DS6·C5(a) | run with fakes | one photo, two exported views, one can be sized | one style call; a file for one view, none for the other; when its value comes, its file is made with zero calls | MC-DI12, PC-8, M-DI14 |
| DS6·C5(b) | same | a size cleared while the run is under way | the run ends normally, the drawing is stored, the view waits | MC-DI12 "In flight" |
| DS6·C6 | the four actions (service) | an unconfirmed view; a view without its depth | each is refused with the view's sentence; no run, no call | MC-DI12 "By hand" |
| DS6·C7 | card list and publish readiness | a delivered, approved drawing; clear its height; write it again | file and approval kept, state waiting, not ready; then ready again, zero calls | MC-DI12 |
| DS6·C8 | publish readiness | a published session, no sheet key on any drawing, its views not confirmed | its drawings are ready and unchanged; an unpublished session's are not | MC-DI12 "Exception" |

## Delegated choices
- Which events already note a session and which must be added; list them in the handoff.

## Manual try-out
Better after DS10. On the dev app: take the shot of a view whose depth is empty; the card names the depth. Type it: the drawing starts.

## Guide files
`02_architecture.md` (§Dimension illustrator: states), `03_rules_and_principles.md` ("A line with nothing to draw never blocks"
now holds for lines that are not the view's size), `04_change_impact.md` (attribute writes ↔ the illustrator's scan).

## Notes
- **Re-derivations expected:** E22 / CR37 rows in which a size field is empty (the view waits now). A line that gives no size
  behaves as before.
- A stored waiting state would outlive the value that ends it. Derive it (MC-DI12).
- A detail view is never refused and never waits for a size (§32B 5). A photo with only detail views is a candidate.

## Review log

### 2026-12-25 — implement r1 (tracker actor `codex`; run by claude-opus as pipeline-implementer)
**Built:** `sizes.rs` (`field_values`, `SessionSizes`), `sheet_plan.rs` (`ViewWait`); the check before a photo is a candidate, before a queued run
starts, before a redraw and before a delivered file is composed; derived card states; `Error::ViewNotReady`;
`PublishDrawings::waiting` (fails closed); the missing session notes; the words of the two states.
**Assumptions:** a removed drawing stays `removed` (it waits for nothing); old-layout published sessions show today's state but
refuse hand actions of an unsized view; Use the other attempt is refused too; "Back to shot N" on a waiting view drops the choice and
marks the row (`out_of_date`, no source photo) so the scan starts it once; spots of a waiting view are asked in the shared run (PC-8).
**Deviations:** files outside the list: `research/src/runs.rs`, `integrations/src/{item_pick,session_actions,phone/wire}.rs`,
`commands/attributes.rs`, `DimensionCard.tsx`, `testkit illustrator/ds6_ready.rs` (C7, C8 at publishing), a UI word test. `api.rs`, `place.rs`,
`store.rs` needed no change. Full lists in `handoffs/implementer/handoff_DS6_waiting_for_sizes_implement_r1.md`.

### 2026-12-25 — review r1 (Claude Opus, pipeline-reviewer): APPROVED_WITH_NOTES
**Verified correct.** Perimeter: the diff of `6e9d99d0` = the 44 declared paths; extra files are disclosed and each serves a row or an
amendment. Production: every path that queues a run or composes a delivered file asks `SessionSizes` (scan, `may_start_run`,
`redraw_{lines,values,shape}`, run result, recompose, the six hand actions), which calls DS1's `view_size` (PC-1 holds). The wait is
derived at read, first match as MC-DI12; `placed_views` is marked only when a run is queued. The publish reads `waiting` in the partition
shared by preview and confirm; an error stops both. A held-back queued run does not stop the runs behind it. Writers without an event
now note the session; template, set and guide saves note it by type; the first turn scans every session, so a quit loses nothing.
Rows C1–C8: each test asserts exact states, names, run counts, provider calls and file shas at its boundary. Re-derived older tests assert
the new book outcome and keep the old one on a field that is not a size.
**Checks:** see the Tracker line. The implementer's 105 full-run failures are all in camera modules; those 14 modules passed 170/170 here in one run.
**Assumptions:** none contradicts 08D; "removed stays removed" departs from the literal first match and is reported to the owner.
**Notes** (backlog): publishing makes a held-back drawing exempt; moving points or framing while waiting drops the file; `p42` is not in
the known-module list; two shop-read notes have no test of their own.

## Amendments v2 (projection r0, 2026-12-25; orchestrator; these win over the text above where they differ)
Source: `handoffs/reviewer/handoff_DS6_waiting_for_sizes_projection_r0.md`. Each entry takes the projection's recommended routing.

**Perimeter added:** `crates/core/src/services/publish.rs`, `crates/core/src/error.rs`,
`crates/testkit/tests/suite/sheet/{mod.rs, ds6_start.rs (new), fixtures.rs}`, and every older test file whose guide must gain a
Drawn at (A12). A missing "note the session" on a writer may be fixed where that writer lives (`integrations/src/lib.rs`, a core
service, or `apps/desktop/src-tauri/src/commands/{dimension_guide.rs, templates.rs}`); list each such change in the handoff.

- **A1 (L1) Readiness learns the wait through the port.** `PublishDrawings::waiting(session_id) -> Result<HashSet<i64>>` (master
  plan §4.1): the illustration ids whose view is not set up or waiting for values, with the MC-DI12 exception already applied
  (published and no row with `sheet_key` → empty set). Implemented in `integrations/src/lib.rs` `IllustratorPublishDrawings` over
  `IllustratorApi`. **Fails closed:** an error is returned by the preview and the confirm; it never lets a drawing through.
- **A2 (L2) Not sent.** In `drawing_partition` the waiting check comes first: a delivered drawing in the set from A1 is neither
  sendable nor frozen and counts in `drawings_not_ready`. Re-derive `id4_c6a` accordingly and say so in the handoff.
- **A3 (L3) The stored state of a view that waited in a run** is today's composed state with `webp_sha = None` (drawing and points
  kept); the card shows the derived wait. When the view becomes sized, `redraw_values` (run from the scan) accepts such a row and
  composes its file with no provider call.
- **A4 (L4) Redraw paths skip waiting views.** `redraw_values`, `redraw_lines` and `redraw_shape` skip, and queue nothing for, a
  row whose view is not set up or waiting, except in the MC-DI12 exception (A9). Older tests that clear a Drawn at field of a
  delivered view are re-derived; list them in the handoff.
- **A5 (L5) The refusal.** `Error::ViewNotReady { state, names }` → code `view_not_ready`, 409, data `state` = `not_set_up` |
  `waiting_values` and `names`. C6 asserts code and data, not English.
- **A6 (L6) The names on the card** travel in the existing `reason` (no DTO or bindings change). The labels are the guide
  dimension's `label`, else the field definition's label (as `run.rs:733` does). `drawingWords.ts` renders the sentence.
  **C1 restated:** states `not_set_up`; `waiting` with shot 2; `waiting_values` with names `["Height","Depth"]`; today's state.
- **A7 (L7) Hand actions test sizing only:** `NotSet` → `not_set_up`, `Missing` → `waiting_values`. A sized view without a photo
  stays choosable for Use another shot (§30.4). A refused action stores nothing.
- **A8 (L8) Other queueing actions.** `illustration_tap_piece` is refused as Send back is. `illustration_shot_follow` on a
  waiting view stores the choice but queues nothing; the scan starts it when the value comes. C6 gains one case for each.
- **A9 (L9) Old-layout published sessions (delegated, decided):** the card shows today's state, and today's value redraw runs as
  before until DS7.
- **A10 (L10) "Waiting for shot N" also covers a view with a row** (the book's literal first match). Card tests asserting
  `out_of_date` for an emptied container are re-derived to `waiting`; list them in the handoff.
- **A11 (L11) C3(b) moves to the testkit** (`crates/testkit/tests/suite/sheet/ds6_start.rs`), at the command or service each
  writer uses: product form save, a measuring reading, a count field of 0, `dimension_guide_view_drawn_at_set`, and a set change
  (both: a set's Drawn at difference saved, and the session's template moving to another set). C3(a) stays in the engine, with
  `quiet_seconds: 1` and the clock advanced, as `id2_c13a` does.
- **A12 (L12) Fixtures.** No new shared engine builder: `id2_runs.rs` `ill` gains the Drawn at, and every other file that calls
  `view_add` for a view that is drawn (`cr38_set_view_examples.rs`, `cr39_beside_the_part.rs`, `va3a_example.rs`, the testkit's
  illustrator, sheet, tape and `cr28_kept_views.rs` files) gets one confirm line, or uses a helper in `sheet/fixtures.rs`. Each
  file is enumerated in the handoff.
- **A13 (L13) C5(a)'s fixture:** the waiting view's lines are `extent` lines, so "zero calls" holds when its value comes.
- **A14 (L14)** `ViewWait::WaitingForValues` holds attribute keys; names are made only for the card.
- **A15 (L15)** A view with no container and no `detail_of`, drawn from a chosen shot, is checked as an exported view; record it in
  the handoff.
- **Criteria clarifications.** C2: the photo carries no other sizable view. C5(b): "the view waits" = card state `waiting_values`
  and the row is stored without a file. C7: written again with the **same** value: same sha, no recompose; also assert the drawing
  is absent from `drawings_sent` while it waits (M-DI14 "is not sent"). C8: "unchanged" = same `webp_sha`, `approved`, and counted
  in `drawings_sent`.
