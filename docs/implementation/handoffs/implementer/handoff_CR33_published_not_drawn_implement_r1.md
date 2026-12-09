---
plan: CR33_published_not_drawn
role: implement
round: 1
state: DONE
date: 2026-12-09
actor: codex runner (session run by Claude Opus 5.5)
---
# Handoff — CR33_published_not_drawn, implement r1

Gate: intention RATIFIED; `CR32_database_stays_fast` APPROVED; CR33 was NOT_STARTED. Passed.

## What was built
- **A published session is no longer drawn on its own.** Opening the app, a new photo, the quiet timer and a changed
  measurement line no longer start a drawing run for a session that has been published. The app writes one log line
  per session per app run: `illustrator.skipped session=<id> reason=published`. A person's Draw, Redraw, Send back, tap
  the piece and Use other attempt still run. Redraws that need no model call (a changed value, a changed line, Place
  points) still happen.
- **A drawing says so in its own words.** On a published session, a drawing a run delivered is recorded as
  `drawing` and a redraw without a call as `drawing_redrawn` (before, both were `app`). The "Changed after publishing" note
  now reads "New dimension drawing", "n new dimension drawings" and "Dimension drawing redrawn". The order is: new
  photos, Capture One edits, new drawings, redrawn, "edited in the app". Older `app` rows still say "edited in the app".
- Code: `SESSION_CHANGE_DRAWING(_REDRAWN)` and `PublishedChanges.{new_drawings, drawings_redrawn}` (core);
  `DrawingChange` (required argument of `put_illustration`); `published_changes` counts; `session_published`,
  `IllustratorLive.skipped_published`, `redraw_lines(…, may_queue) -> (changed, withheld)`, `scan_session`'s published
  branch; `PublishedChangesResponse` + `bindings.ts`; `changeReasons`. Guides 01–05 updated.

## Tests → criterion rows
| Row | Test |
|---|---|
| C1(a) | `crates/research/tests/engine/cr33_published.rs::cr33_c1a_startup_scan_skips_a_published_session` |
| C1(b) | `…::cr33_c1b_startup_scan_still_draws_an_unpublished_session` |
| C2(a) | `…::cr33_c2a_quiet_timer_started_before_the_publish_never_fires` |
| C2(b) | `crates/testkit/tests/suite/illustrator/ic2_sets.rs::u2::cr33_c2b_published_line_change_withholds_the_place_run` |
| C2(c) | `…::cr33_c2c_skip_logged_once_per_session_per_app_run` |
| C3(a) | `…::cr33_c3a_draw_on_a_published_session_runs_and_names_the_drawing` |
| C3(b) | `…::cr33_c3b_send_back_still_runs_on_a_published_session` |
| C4(a) | `…::cr33_c4a_value_redraw_on_a_published_session_is_drawing_redrawn` |
| C4(b) | `…::cr33_c4b_place_points_on_a_published_drawing_is_a_redraw` |
| C4(c) | `…::cr33_c4c_an_older_app_row_keeps_saying_so` |
| C4(d) | `…::cr33_c4d_an_unpublished_session_records_nothing` |
| C5(a)–(d), C6(a) | `apps/desktop/src/features/sessions/__tests__/cr33_drawing_reasons.test.tsx` (one `it` per row) |

Re-derived (declared by the plan): `id4_c12a_redraw_after_publish_marks_the_session_changed` (its helper now counts
`drawing_redrawn`; still +1 and `dirty`); the `none` constant of `a10_changed_after_publish.test.tsx`. No other test changed.

## Assumptions
1. `illustrator_settings()` is read once at the top of `scan_session` and passed down (before, it was read after the
   redraws and again inside `redraw_lines`). The values are the same within one turn.
2. The skip line is written only with `auto` on. With `auto` off the candidates are not queued anyway, so nothing is
   held back because of the publish (PD1 (f)).

## Deviations (test inputs only; production follows PD1–PD3 verbatim)
1. **C3(b):** the style fake answers `tampered()` (Front with a leg erased) instead of `tweaked(…)`. The tweaked pixel
   (0,0) is cleared as background, so the WebP came out byte-identical and nothing was recorded. The row needs a new WebP.
2. **C4(d):** "no `session_changes` row for the session" does not hold for this fixture. The photo's arrival and its
   drop on the shot write `arrival` and `app` rows before any drawing (A10 records these on every session). The test
   instead asserts that the delivery and the value redraw add no row: the rows equal those before the delivery, and
   none is `drawing` or `drawing_redrawn`. `change_seq` is unchanged and `changes = None`, as the row says.
3. **C2(b):** in ic2's fixture the line change's recompose is byte-identical, because the only new line is the
   unanswered spot, which is left unplaced. So PD2 (a) correctly writes no row. Every other assertion of the row is made
   after the line change. `drawings_redrawn = true` is asserted after the next value change (Depth 42 → 60, the same step
   `ic2_c7c_auto_off_…` uses), still with no run and no spots call.

## Files changed
U1 (68daa2ce): `crates/core/src/domain/session.rs`, `crates/infra/src/sqlite/store.rs`, `crates/research/src/store.rs`,
`crates/research/src/illustrator/{trigger.rs, actions.rs, run.rs}`, `crates/research/tests/engine/main.rs`,
`crates/research/tests/engine/cr33_published.rs` (new), `crates/testkit/tests/suite/illustrator/{ic2_sets.rs, id4_publish.rs}`.
U2 (5ca8383a): `apps/desktop/src-tauri/src/commands/sessions.rs`, `apps/desktop/src/services/bindings.ts` (regenerated),
`apps/desktop/src/features/sessions/ChangedPill.tsx`, `apps/desktop/src/features/sessions/__tests__/{a10_changed_after_publish.test.tsx, cr33_drawing_reasons.test.tsx (new)}`,
`docs/guide/{01_product.md, 02_architecture.md, 03_rules_and_principles.md, 04_change_impact.md, 05_working.md}`.
Close (final checkpoint): `docs/implementation/plans/CR33_published_not_drawn.md` (Tracker line, Review log), this handoff.
No schema, no archgraph, no phone files.

## Checkpoint SHA
- U1: `68daa2ce`
- U2: `5ca8383a`
- Close (tracker, review log, handoff): see the last `CHECKPOINT (not approved): CR33 close` commit on the branch.

## Stamp
| Command | Result |
|---|---|
| `cargo test -p psm-research --test engine -- cr33_ id2_` | 80 passed |
| `cargo test -p psm-testkit --test suite -- illustrator:: a10_ cr32_query_plans::` | 137 passed (after the C2(b) fix) |
| `cd apps/desktop && npm run build` | ok |
| `cargo test --workspace` | all green (suite 2268 passed, research engine 476, …; 0 failed) |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | clean |
| `cd apps/desktop && npm run typecheck` | clean |
| `npm test` | 267 files, 1938 tests passed |

No pre-existing failures.

## Manual try-out
On the work Mac, with its real data:
1. Quit and open the app. The log (`~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log`) has
   `illustrator.skipped session=… reason=published` once for each published session with an undrawn view, and no
   `illustrator.queued … kind=draw` for those sessions. No new "Changed after publishing" mark appears. The three
   sessions marked on 2026-12-09 keep their mark and still say "edited in the app".
2. On a published session with no drawing, press Draw on a card. The drawing arrives and the session shows "Changed
   after publishing · New dimension drawing".
3. On a published session with a drawing, change a width. The drawing is redrawn at once and the note says "Dimension
   drawing redrawn".
4. On an unpublished session, a new photo in a view's shot is drawn on its own, as before.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
