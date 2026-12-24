---
phase: DS6_waiting_for_sizes
title: A view is drawn only when it can be sized and its values are there; it starts by itself when they arrive, and nothing is paid before
difficulty: high
projection: yes
depends_on: [DS1_drawn_at, DS5_delivered_files]
---
# DS6 — Waiting for sizes (book `08D` MC-DI12, §32 points 3, 4, §32B point 2)

**Tracker:** NOT_STARTED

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
