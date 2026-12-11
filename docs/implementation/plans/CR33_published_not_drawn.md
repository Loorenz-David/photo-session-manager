---
phase: CR33_published_not_drawn
title: Published sessions are not drawn on their own — the illustrator's automatic trigger (the start-up scan, a photo's arrival, the quiet timer, the place run of a line change) never starts a run for a session with published_at set, logs the skip once per session, and keeps the no-call line and value redraws; a drawing's session change gets its own kinds (drawing, drawing_redrawn), counted in PublishedChanges and named in the "Changed after publishing" note ("New dimension drawing", "n new dimension drawings", "Dimension drawing redrawn") instead of "edited in the app"
difficulty: medium
projection: no
depends_on: [CR32_database_stays_fast]
blocked_on: none
---
# CR33 — Published sessions are not drawn on their own (changelog E16; book `08D` §18 rules 1–2)

**Tracker:** APPROVED (2026-12-09, opus: review r1, APPROVED_WITH_NOTES; U1 68daa2ce + U2 5ca8383a match the declared files; Review mode green (engine 80, suite 115, vitest 115); PD1–PD3 verified by reading, all 16 rows' tests can fail; no blocking item; notes in `backlog_corrections/CR33_published_not_drawn.md`; handoff `handoffs/reviewer/handoff_CR33_published_not_drawn_review_r1.md`)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
`master_plan_corrections.md` §5 **PD** (PD1–PD3): (U1) the automatic trigger skips a published session (PD1): no `draw`
run from the start-up scan, an arrival or a quiet timer, no `place` run from a line change, one `illustrator.skipped`
line per session per app run; the no-call redraws go on; a drawing's session change is written with its own kind
(`drawing` for a run's delivered result, `drawing_redrawn` for a no-call redraw), and `PublishedChanges` counts them
(PD2, PD3); (U2) the window's response and bindings carry the two new fields and the "Changed after publishing" note names
them (§6 v19).
**Not here:** what is published or how (book §18: "Nothing here changes what is published"); the drawings and the
`app` rows already written (they stay, book §18 last paragraph); the person's actions (Draw, Redraw, Send back, tap the
piece, Use other attempt, Place points: unchanged, they still run on a published session); a run queued before the
publish (§8 v19); the phone (it shows no reasons); the Sessions page's reads (CR29's client, unchanged).

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 2 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR33·C<n>(<row>)`. Tests are named after their row (`cr33_c1a_<slug>`).
- **Open details:** book `08D` §18 (rules 1–2), §6 steps 1, 5, 6, §10's last bullet; A10 (book `07` "Dirty");
  `master_plan_corrections.md` §5 **PD**, §4.28, §8 v19; `master_plan_illustrator.md` §5 DI5.2, DI5.6, DI5.7, PB.6 (as
  amended by PD, v19 notes); then the smallest option. Record each under **Assumptions** in the Review log.
- §3's Perimeter rule applies. Existing suites stay green unchanged, except: `id4_c12a_redraw_after_publish_marks_the_
  session_changed` (`crates/testkit/tests/suite/illustrator/id4_publish.rs`: it counted kind `app`; re-derived to kind
  `drawing_redrawn`, PD2) and the `none` constant of `apps/desktop/src/features/sessions/__tests__/
  a10_changed_after_publish.test.tsx` (gains `new_drawings: 0, drawings_redrawn: false`, a declared addition). Any other
  re-derived test is named in the handoff.
- **CR32's plan check judges every new statement** (`cr32_query_plans`): the reads of PD3 go through
  `session_changes_session (session_id, seq)`; the trigger's published read is `StoreTx::session` (by id). Nothing is added
  to its lists.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR33_published_not_drawn.md`.
- **Implementer:** the runner default (Codex; Claude Opus when Codex is out). The plan sets no `implementer:` key.
- **Never in the suite:** the network, Capture One, the shop, a real model. The fakes of the research harness
  (`crates/research/tests/engine/harness.rs`, `id2_runs.rs`'s `Ill`) and `TestApp::with_research`.
- **A published session in a fixture** is made by writing the two columns a publish's completion writes:
  `UPDATE sessions SET published_at=<now>, published_seq=change_seq WHERE id=<s>` (the completion's statement:
  `crates/infra/src/sqlite/store.rs` ~4192 `SET published_at=?1,published_seq=(… confirmed_change_seq …)`); the trigger
  reads only `published_at` (PD1 (a)) and `published_changes` reads `published_seq` and `published_at` (PD3). Running a
  real publish is not needed for these rows (`id4_publish.rs` already proves the publish writes them).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The trigger skips a published session; the skip line; the drawing kinds written and counted (PD1–PD3) | 4 | 11 | yes (Rust: core, infra, research; engine and suite tests) |
| U2 | The response and bindings; the note's texts; the guide (PD3, §6 v19) | 2 | 5 | yes (desktop crate, bindings, window; vitest) |
| **Total** | | **6** | **16** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §5 **PD**, §4.28, §6 v19, §8 v19; §3 (Perimeter rule, Row ids, Data).
- `master_plan_illustrator.md` §5 **DI5** (2, 6, 7), **PB.6**, §4.8 (log lines).
- Book `08D` §18, §6, §10 (last bullet); book `07` "Dirty" (A10).
- Code: `crates/research/src/illustrator/{trigger.rs, actions.rs (redraw_lines, redraw_values, store_redrawn,
  illustration_draw, illustration_redraw, illustration_use_other, replace_points, illustration_send_back,
  illustration_tap_piece), run.rs (the result unit)}`, `crates/research/src/store.rs` (`put_illustration`),
  `crates/infra/src/sqlite/store.rs` (`published_changes`, `record_change`), `crates/core/src/domain/session.rs`
  (`PublishedChanges`), `apps/desktop/src-tauri/src/commands/sessions.rs` (`PublishedChangesResponse`),
  `apps/desktop/src/features/sessions/ChangedPill.tsx`.
- Tests to copy from: `crates/research/tests/engine/id2_runs.rs` (`Ill`, `ill()`, `id2_c13a`), `id2_after.rs`
  (`logged`), `harness.rs` (`relaunch`, `tick`, `query`); `crates/testkit/tests/suite/illustrator/ic2_sets.rs`
  (`spots_line_on_side`, `ic2_c7c_auto_off_new_named_spot_queues_nothing`), `id4_publish.rs` (`app_changes`, C12);
  `apps/desktop/src/features/sessions/__tests__/a10_changed_after_publish.test.tsx`.

## What planning found (verified in code on this branch, 2026-12-09; CR32 in progress in the same tree, so line numbers may shift)
- **Every automatic run comes from two places.** (1) `ResearchService::scan_session` (`trigger.rs` ~220–313) queues a
  `draw` run (`queue_illustrate` ~301) for each candidate photo once its quiet time has passed. It is reached by
  `illustrator_scan` (~160–197) for three sets of sessions: those noted since the last turn (an arrival, a value or
  placement change: `illustrator_noted`, called from `runs.rs` ~283, `api_impl.rs` ~412 and the wiring in
  `crates/integrations/src/lib.rs` ~2040–2055), those with a pending quiet timer, and **on the first turn of a service
  every session with an item** (`SELECT id FROM sessions WHERE item_id IS NOT NULL`: the start-up scan of the
  2026-12-09 log). The candidate rule (any view of the container open, source ready, not drawn, no earlier `illustrate`
  run of the item for that photo) reads nothing about publishing. (2) `redraw_lines` (`actions.rs` ~212–277), called by
  `scan_session` before the candidates, queues a `place` run (~251–268) when the view's lines changed and a spots line
  has no answer, **only while `illustrator.auto` is on**; with `auto` off it recomposes the view with that spot unplaced
  (`needs_points`, reason "Show where …") and writes the lines snapshot.
- **Every other `queue_illustrate` caller is a person's action** (`grep -rn "queue_illustrate\|RunKind::"
  crates/research/src`): `illustration_draw` (~568: `place` when the photo has a drawing, else `draw`),
  `illustration_redraw` (~604, `draw`), `illustration_use_other` (~657, `place`), `illustration_send_back` (~855,
  `correct`), `illustration_tap_piece` (~884, `correct` via `queue_illustrate_with`). No other code inserts an
  `illustrate` run (`RunTrigger::Illustrate` is inserted only in `queue_illustrate_with`).
- **The no-call paths:** `mark_out_of_date` (~334–377; no new WebP), `redraw_lines` without a run and `redraw_values`
  (~281–330), and `replace_points` (Place points, ~693–726) all write through `store_redrawn` (~111–137) →
  `store::put_illustration`.
- **The session change.** `put_illustration` (`crates/research/src/store.rs` ~966–988) records, when the row's
  `webp_sha` is a new `Some`, `change_seq+1` and one `session_changes` row of kind **`'app'`** on a session with
  `published_at IS NOT NULL` (PB.6). Its callers: `run.rs` result (~821, a run's delivery: `draw`, `correct`, `place`),
  `store_redrawn` (values, lines, points), and four that never write a new WebP (`set_approved`, `illustration_remove`,
  `mark_out_of_date`, `illustration_use_other`'s approval clear). `published_changes`
  (`crates/infra/src/sqlite/store.rs` ~900–919) turns any `app` row past `published_seq` into `app_edits = true` →
  `changeReasons` (`ChangedPill.tsx` ~6–15) "edited in the app". `session_changes` has no check on `kind`
  (`017_session_changes.sql`).
- **Who shows the reasons:** `ChangedPill` (the Sessions page's `SessionRow.tsx` ~85, the header's `Header.tsx` ~216).
  The phone does not: nothing under `apps/desktop/src/phone/` reads `changes`, `PublishedChanges` or `app_edits`.
- **`PublishedChanges`** (`crates/core/src/domain/session.rs` ~28–40) is built in one place (`published_changes`) and
  mapped to `PublishedChangesResponse` (`apps/desktop/src-tauri/src/commands/sessions.rs` ~83–102, a struct literal, so
  a new field that is not mapped fails to compile); `bindings.ts` is regenerated with
  `cargo test -p psm-desktop export_bindings`.
- **Tests that read the old kind:** only `id4_c12a` (`id4_publish.rs` ~794–804, through `app_changes()` ~439–448).
  `a10_arrival_and_published_changes.rs` reads fields, not a struct literal (compiles unchanged).
- **A relaunch's first turn in a test** is `Harness::relaunch()` (`harness.rs` ~445–458: a new service and runner over
  the same store; `scanned_once` starts false).

## Unit 1 — The trigger skips a published session; the drawing kinds

**Unit id:** `CR33·U1` · **Rows:** CR33·C1–C4 · **Changes app files:** yes

### Goal
PD1: `scan_session` reads whether the session is published (`session_published`, once per scan); the no-call paths run
as today; `redraw_lines` queues a `place` run only when `may_queue` (= `auto` on **and** not published), else recomposes
as with `auto` off; for a published session the candidates are not queued, its quiet timers are dropped, and the first
time in this service's life that a candidate or a place run is withheld for it, `illustrator.skipped session=<id>
reason=published` is written. PD2: `put_illustration` takes the change's kind (`DrawingChange`) and writes `drawing` or
`drawing_redrawn` instead of `app`. PD3: `published_changes` counts `drawing` rows (`new_drawings`) and sees
`drawing_redrawn` rows (`drawings_redrawn`); `app_edits` still reads only `app` rows.

### Files
New: `crates/research/tests/engine/cr33_published.rs` (and its `mod cr33_published;` line in
`crates/research/tests/engine/main.rs`). Edited: `crates/core/src/domain/session.rs`, `crates/infra/src/sqlite/store.rs`
(`published_changes`), `crates/research/src/store.rs` (`put_illustration`, `DrawingChange`),
`crates/research/src/illustrator/{trigger.rs, actions.rs, run.rs}`, `crates/testkit/tests/suite/illustrator/ic2_sets.rs`
(the C2(b) test beside `ic2_c7c_auto_off_new_named_spot_queues_nothing`; its fixture may gain a way to publish the session
before the change, existing callers unchanged), `crates/testkit/tests/suite/illustrator/id4_publish.rs` (`id4_c12a`
re-derived).

### Core mechanisms
None (the rows are at the research service, the runner and the store).

### Ordered tasks
1. Core (§4.28): the kind constants `SESSION_CHANGE_DRAWING`, `SESSION_CHANGE_DRAWING_REDRAWN`; `PublishedChanges` gains
   `new_drawings: i64`, `drawings_redrawn: bool` (doc comments as PD3).
2. Research store (PD2): `pub enum DrawingChange { Delivered, Redrawn }`; `put_illustration(conn, row, change)`; the
   `INSERT INTO session_changes` takes the kind as a parameter (`drawing` / `drawing_redrawn`); the `published_at IS NOT
   NULL` guard and the `change_seq` bump unchanged. Callers: `run.rs` result → `Delivered`; `store_redrawn` → `Redrawn`;
   the four that never write a new WebP → `Redrawn` (inert; PD2 (b)).
3. Infra (PD3): `published_changes` reads the two counts (`kind=? AND seq>published_seq`, the kind constants as
   parameters); `unrecorded` unchanged (any row past the publish is a recorded reason).
4. Trigger (PD1): `session_published`; `IllustratorLive.skipped_published`; in `scan_session` the published read after
   `session_guide`, `redraw_lines(…, may_queue)` returning whether it withheld a place run, then for a published session:
   `clear_timers(session_id, &[])`, the line when a candidate or a place run was withheld and the session is not yet in
   `skipped_published`, return before the quiet timers. `auto` off behaves as today (no line: nothing is withheld *for
   being published*).
5. Tests (C1–C4); `id4_c12a` re-derived (its helper counts `drawing_redrawn`; the row still expects +1 and `dirty`).

### Criteria (4 criteria, 11 rows)
Boundary: the research service, runner and store of the research harness (`Ill` from `id2_runs.rs`: Front on shot 1,
Side on shot 2 with a spots line; `quiet_seconds` 1; the style, cut-out and check fakes set as `styled` does) for C1,
C2(a), C2(c), C3, C4; `TestApp::with_research` with ic2's `spots_line_on_side` fixture for C2(b). "Published" = the
fixture of "How to work this plan". `changes` = `h.app.store().session(<s>).changes`. The log is captured as
`id2_after.rs`'s `logged` captures it.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR33·C1(a) | the start-up scan skips a published session | Front's photo shot with its adjusted preview, never drawn, no `illustrate` run ever; the session published; no tick before `relaunch()`; then `tick(1_100)` three times | no `illustrate` run of the item (`illustrate_runs` empty); no illustration row for Front | PD1 (a), 08D §18 rule 1 ("not at the start-up scan"), 2026-12-09 log |
| CR33·C1(b) | the same scan still draws an unpublished session | C1(a)'s input without the publish | exactly one `illustrate` run, kind `draw`, for Front's photo | PD1 (a) (the predicate is publishing alone), DI5.2 |
| CR33·C2(a) | a quiet timer started before the publish | Front's photo shot (the session noted); `tick(500)` (nothing queued); the session published; `tick(600)`; `tick(5_000)` | no `illustrate` run | PD1 (b), 08D §18 rule 1 ("not at a photo's arrival … not after its quiet time") |
| CR33·C2(b) | the place run of a line change is withheld | ic2's spots-line fixture with `auto` on: Side delivered, the session published, then Width 120 → 190 cm (Side's lines change, its spots line has no answer) and one turn | the runs are `[("draw", Side's photo)]` (no `place`); zero `spots` calls; Side `needs_points` with reason `Show where "top of the back" is`; Side's lines snapshot equals the view's effective lines; `changes.drawings_redrawn` = true | PD1 (c), 08D §5.2 (as with `auto` off), §18 rule 1 ("the automatic line … redraws … go on") |
| CR33·C2(c) | the skip is logged once per session per app run | C1(a)'s state after `relaunch()`, captured: `tick(1_100)` twice, then `illustrator_noted(<s>)` and `tick(1_100)` twice | exactly one line containing `illustrator.skipped session=<s> reason=published` | PD1 (f), §4.28 log line |
| CR33·C3(a) | a person's Draw still runs and names the drawing | C1(a)'s state; `illustration_draw(<s>, Front)`; ticks until the run ends | one `illustrate` run, kind `draw`, state `finished`; Front `to_check` with a WebP; `changes` = `Some(PublishedChanges { new_photos: 0, editor_edits: 0, new_drawings: 1, drawings_redrawn: false, app_edits: false, unrecorded: false })` | PD1 (d), PD2 (a), PD3, 08D §18 rules 1–2 |
| CR33·C3(b) | Send back still runs on a published session | Front delivered while unpublished; the session published; the style fake now answers another drawing (`tweaked(…)` of `id2_runs.rs`, so the WebP is new); `illustration_send_back(<Front's id>, "the left armrest is missing")`; ticks until the run ends | one more `illustrate` run, kind `correct`, `finished`; Front's WebP changed; `changes.new_drawings` = 1, `changes.app_edits` = false | PD1 (d), PD2 (a), 08D §18 rule 1 ("Send back … are theirs") |
| CR33·C4(a) | a value change redraws a published drawing, no run, its own reason | Front delivered while unpublished; the session published; Width 45 → 50 cm (`put` + `session_changed`); `tick(1_100)` | no new `illustrate` run; no new `style` or `check` call; Front's WebP changed; exactly one `session_changes` row past `published_seq`, kind `drawing_redrawn`; `changes` = `Some(PublishedChanges { new_photos: 0, editor_edits: 0, new_drawings: 0, drawings_redrawn: true, app_edits: false, unrecorded: false })` | PD1 (e), PD2 (b), PD3, 08D §18 rule 2 last sentence |
| CR33·C4(b) | Place points on a published drawing is a redraw | Front delivered (with a line); the session published; `illustration_points_set(<Front's id>, <line>, (0.2, 0.9), (0.8, 0.9))` | `changes.drawings_redrawn` = true; `changes.new_drawings` = 0; `changes.app_edits` = false | PD2 (b) (a no-call recompose), PD3 |
| CR33·C4(c) | an older `app` row keeps saying so | Front delivered; the session published; then, as an earlier build wrote it, `UPDATE sessions SET change_seq=change_seq+1` and `INSERT INTO session_changes(session_id,seq,kind,raw_path,at) SELECT id,change_seq,'app',NULL,<now> FROM sessions WHERE id=<s>`; then C4(a)'s value change | `changes.app_edits` = true and `changes.drawings_redrawn` = true; the `app` row is still there | PD2 (d), 08D §18 last paragraph |
| CR33·C4(d) | an unpublished session records nothing | Front delivered and then Width 45 → 50 cm, never published | no `session_changes` row for the session; `change_seq` as before the delivery; `changes` = `None` | PD2 (c), A10 (a change counts only after a publish) |

### Unit test commands
`cargo test -p psm-research --test engine -- cr33_ id2_` ·
`cargo test -p psm-testkit --test suite -- illustrator:: a10_ cr32_query_plans::`

## Unit 2 — The response, the note's texts, the guide

**Unit id:** `CR33·U2` · **Rows:** CR33·C5–C6 · **Changes app files:** yes

### Goal
PD3 to the window: `PublishedChangesResponse` gains `new_drawings` and `drawings_redrawn` (mapped in its `From`; a
missing mapping does not compile, so no row asserts the mapping); `bindings.ts` regenerated; `changeReasons` names the
drawings with §6 v19's texts, in §6 v19's order; a drawing alone no longer gives "edited in the app" (it never sets
`app_edits` after U1). The guide (below).

### Files
New: `apps/desktop/src/features/sessions/__tests__/cr33_drawing_reasons.test.tsx`. Edited:
`apps/desktop/src-tauri/src/commands/sessions.rs`, `apps/desktop/src/services/bindings.ts` (regenerated),
`apps/desktop/src/features/sessions/ChangedPill.tsx`, `apps/desktop/src/features/sessions/__tests__/
a10_changed_after_publish.test.tsx` (the `none` constant only), the guide files below.

### Core mechanisms
`changeReasons` (`ChangedPill.tsx`) — C5 (input → output on the real function, as `a10_changed_after_publish` does).

### Ordered tasks
1. `PublishedChangesResponse`: `#[specta(type = specta_typescript::Number)] pub new_drawings: i64`, `pub
   drawings_redrawn: bool`, mapped in `From`. `cd apps/desktop && npm run build` once (the crate needs `dist/`), then
   `cargo test -p psm-desktop export_bindings`.
2. `changeReasons` (§6 v19): after the Capture One reason, `new_drawings` = 1 → "New dimension drawing", ≥ 2 → "<n> new
   dimension drawings"; then `drawings_redrawn` → "Dimension drawing redrawn"; then "edited in the app" as today; the
   fallback unchanged (only when no reason).
3. Tests; the `none` constant.
4. The guide (below).

### Criteria (2 criteria, 5 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR33·C5(a) | one new drawing | `changeReasons({ ...none, new_drawings: 1 })` | `['New dimension drawing']` | PD3, §6 v19, 08D §18 rule 2 |
| CR33·C5(b) | several new drawings | `changeReasons({ ...none, new_drawings: 3 })` | `['3 new dimension drawings']` | §6 v19, 08D §18 rule 2 ("n new dimension drawings") |
| CR33·C5(c) | a redrawn drawing | `changeReasons({ ...none, drawings_redrawn: true })` | `['Dimension drawing redrawn']` | §6 v19, 08D §18 rule 2 last sentence |
| CR33·C5(d) | every reason, in order | `changeReasons({ ...none, new_photos: 1, editor_edits: 1, new_drawings: 2, drawings_redrawn: true, app_edits: true })` | `['1 new photo', '1 photo edited in Capture One', '2 new dimension drawings', 'Dimension drawing redrawn', 'edited in the app']` | §6 v19 (order), 08D §18 rule 2 ("next to the existing lines") |
| CR33·C6(a) | the pill names the drawing | `<ChangedPill sessionId={4} changes={{ ...none, new_drawings: 1 }} />` | the text `Changed after publishing · New dimension drawing` is shown; no text `edited in the app` | 08D §18 rule 2 ("says so in its own line … no longer counts as 'edited in the app'") |

### Unit test commands
`cd apps/desktop && npm run build` (once) · `cargo test -p psm-desktop export_bindings` ·
`cd apps/desktop && npx vitest run src/features/sessions src/features/shell` · `npm run typecheck`

## Closing gate (once, after the last unit; master_plan_corrections.md §9)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` ·
`cd apps/desktop && npm run typecheck` · `npm test`.

## Guide files (flow §7A)
- `docs/guide/03_rules_and_principles.md` §Dimension illustrator rules: one line — automatic illustrator work never
  starts a run for a published session (`published_at` set); only a person's Draw, Redraw, Send back, tap the piece or
  Use other attempt does; the no-call line and value redraws go on.
- `docs/guide/04_change_impact.md` §Persistence, the row "A new place that counts a session change": a new
  `session_changes` kind ↔ its constant in `psm_core::domain::session`, the writer (`record_change`, or
  `research::store::put_illustration` with its `DrawingChange`), the count in `published_changes`, the field in
  `PublishedChanges` / `PublishedChangesResponse` and regenerated `bindings.ts`, and its words in `changeReasons`
  (`ChangedPill.tsx`); test line adds `cargo test -p psm-research --test engine cr33_` and `npx vitest run
  src/features/sessions`. A new row beside the illustrator rows: the automatic trigger (`scan_session`, `redraw_lines`'s
  place run) ↔ `session_published` (a new automatic run path must check it) — what breaks: a published session is drawn
  on its own and reopens "Changed after publishing" (E16); test `cargo test -p psm-research --test engine cr33_`.
- `docs/guide/02_architecture.md` (the publishing paragraph that says "A new `webp_sha` on a published session records
  one A10 change (kind `app`)"): kind `drawing` for a run's delivery, `drawing_redrawn` for a no-call redraw.
- `docs/guide/01_product.md` the **Session** row of the glossary: the reasons include "New dimension drawing" / "n new
  dimension drawings" and "Dimension drawing redrawn"; the illustrator never draws a published session on its own.
- `docs/guide/05_working.md` §Where the logs are: `illustrator.skipped session=<id> reason=published` (`psm::illustrator`,
  E16) — "a published session had a view ready and never drawn (or a changed line needing the model), and the app did
  not draw it on its own; press Draw or Redraw on the card to draw it".

## Review mode
The reviewer runs, once: `cargo test -p psm-research --test engine -- cr33_ id2_` ·
`cargo test -p psm-testkit --test suite -- illustrator:: a10_` · `cd apps/desktop && npx vitest run src/features/sessions`.
The implementer's full-suite stamp stands. Only B1–B4 block. Also check, by reading: no automatic `queue_illustrate`
path is left without the published check (`grep -rn "queue_illustrate" crates/research/src`: the person actions and
`scan_session` / `redraw_lines` only); every `put_illustration` caller names its `DrawingChange`; `app_edits` still reads
only `app` rows; the phone is untouched.

## Manual try-out (the narrative is built from this)
On the work Mac, with its real data.
1. Quit and open the app: the log has `illustrator.skipped session=… reason=published` for published sessions with an
   undrawn view (once each) and no `illustrator.queued … kind=draw` for them; their "Changed after publishing" mark does
   not appear (the three sessions marked on 2026-12-09 keep theirs and still say "edited in the app").
2. On a published session with no drawing, press Draw on a card: the drawing comes, and the session shows "Changed after
   publishing · New dimension drawing".
3. On a published session with a drawing, change a width: the drawing is redrawn at once and the note says "Dimension
   drawing redrawn".
4. On an unpublished session, a new photo in a view's shot is drawn on its own as before.

## Review log

### 2026-12-09 — implement r1 (actor: codex runner; session run by Claude Opus)
**Built.** U1 (68daa2ce): `SESSION_CHANGE_DRAWING` / `SESSION_CHANGE_DRAWING_REDRAWN` and `PublishedChanges.{new_drawings,
drawings_redrawn}` (core); `research::store::DrawingChange { Delivered, Redrawn }` as a required argument of
`put_illustration`, the kind bound as `?3` (run result → `Delivered`; `store_redrawn`, `mark_out_of_date`,
`set_approved`, `illustration_remove`, Use other attempt's approval clear → `Redrawn`); `published_changes` counts
`drawing` and sees `drawing_redrawn` (`kind=?3 AND seq>?2`, constants as parameters); `session_published`,
`IllustratorLive.skipped_published`, `redraw_lines(…, may_queue) -> (changed, withheld)`; `scan_session` reads
publishing once after `session_guide`, passes `auto && !published`, and for a published session drops its timers,
queues nothing, and logs `illustrator.skipped session=<id> reason=published` once per service life when a candidate or a
place run was withheld (nothing with `auto` off). Tests: `engine/cr33_published.rs` (C1, C2(a), C2(c), C3, C4) and
`cr33_c2b_published_line_change_withholds_the_place_run` in `ic2_sets.rs`; `id4_c12a` re-derived (counts
`drawing_redrawn`). U2 (5ca8383a): `PublishedChangesResponse` fields + `From`; `bindings.ts` regenerated; `changeReasons`
words (§6 v19, in order); `cr33_drawing_reasons.test.tsx` (C5, C6); `a10_changed_after_publish`'s `none` constant;
guides 01–05.
**Assumptions.** (1) `illustrator_settings()` is read once at the top of `scan_session` (was read after the redraws and
again inside `redraw_lines`); same values within a turn. (2) The skip line needs `auto` on: with `auto` off the
candidates are not queued anyway, so nothing is withheld for being published (PD1 (f)).
**Deviations.** (1) C3(b): the style fake answers `tampered()` (Front with a leg erased) instead of `tweaked(…)`: the
tweaked pixel (0,0) is cleared as background, so the WebP was byte-identical and no change was recorded. (2) C4(d): the
fixture's photo arrival and drop already write `arrival` and `app` rows (A10 records them on any session), so the row
asserts no row was added by the delivery and the redraw (rows equal to those before the delivery, none of kind
`drawing`/`drawing_redrawn`), with `change_seq` and `changes = None` as written. (3) C2(b): in ic2's fixture the line
change's recompose is byte-identical (the only new line is the unanswered spot, left unplaced), so PD2 (a) correctly
writes no row; the test keeps every other assertion on the line change and asserts `drawings_redrawn` after the next
value change (Depth 42 → 60, the step of `ic2_c7c_auto_off_…`), still with no run and no spots call.


### 2026-12-09 — review r1 (actor: opus) — APPROVED_WITH_NOTES
**Perimeter.** `git show --stat` 68daa2ce (U1, 10 paths) and 5ca8383a (U2, 10 paths) equal the handoff's declared files;
2d6a2a26 is the close (plan, handoff). No phone file and no schema file changed.
**Checks (Review mode, once each, tree 3a2c3bd5 clean).** `cargo test -p psm-research --test engine -- cr33_ id2_` 80
passed · `cargo test -p psm-testkit --test suite -- illustrator:: a10_` 115 passed · `npx vitest run src/features/sessions`
20 files / 115 tests passed. The implementer's full closing gate stands.
**Verified correct (by reading).**
- PD1: `scan_session` reads `session_published` once, after `session_guide` and before the redraws; `redraw_lines` gets
  `auto && !published`, queues `place` only under it, otherwise recomposes as with `auto` off; `withheld` only when `auto`
  is on. Published branch: `clear_timers(session_id, &[])`, no candidate queued, one `illustrator.skipped … reason=published`
  per service life via `skipped_published.insert`; `auto` off returns before it (no line). `grep queue_illustrate`: the
  only automatic callers are `scan_session` and `redraw_lines`; the rest are `illustration_draw`, `_redraw`, `_use_other`,
  `_send_back`, `_tap_piece` (unchanged). `RunTrigger::Illustrate` is inserted nowhere else.
- PD2: `DrawingChange` is a required argument; `run.rs` result → `Delivered`; `store_redrawn`, `mark_out_of_date`,
  `set_approved`, `illustration_remove`, Use other's approval clear → `Redrawn`; the kind is bound as `?3`; the
  `published_at IS NOT NULL` guard and the `change_seq` bump are unchanged; no `put_illustration` caller outside
  `crates/research/src`.
- PD3: `new_drawings` = COUNT of `drawing`, `drawings_redrawn` = EXISTS of `drawing_redrawn`, both `seq > published_seq`
  with the constants as parameters; `app_edits` still reads only `app`; `unrecorded` unchanged. Response, `From`,
  `bindings.ts` and `changeReasons` (§6 v19 words and order) match.
- Rows: C1(a)/(b) are a discriminating pair on the same fixture; C2(a) would queue at 1.1 s without the check; C2(c)'s
  `illustrator_noted` rescan would log a second line without the set; C3(a), C4(a) assert the exact `PublishedChanges`;
  C3(b) would read `new_drawings` 0 if `correct` passed `Redrawn`; C4(b), C4(c), C4(d) observe their outcomes; C2(b) would
  show a `place` run and a spots call without `may_queue`; C5/C6 run the real `changeReasons` and `ChangedPill`.
- H1–H8: no external write, no RAW or pixel change, no new core platform concept, the command stays a thin mapping.
- Assumptions 1–2 are consistent with PD1 (f) and the intention. Deviations 1–3 change test inputs only; each row's outcome
  is still observed (C2(b) and C4(d): plan lessons in the backlog).
**Notes** (backlog `backlog_corrections/CR33_published_not_drawn.md`): C2(b) fixture cannot produce a line-change redraw
row; C4(d)'s absence was over the whole table; `redraw_lines` reads the settings a second time; the v19 fold into
`master_plan_illustrator.md` is still pending (orchestrator).
