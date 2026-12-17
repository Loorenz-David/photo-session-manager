---
plan: UCl_views_never_wait
role: implement
round: 1
state: DONE
date: 2026-12-17
actor: opus (Claude Opus 5.5)
---
# Handoff — UCl_views_never_wait, implement r1

## What was built
**For the owner:** a drawing card never says "waiting" while its shot is already in place.
- A view you add (in the Original guide, in a set, or because the session now uses another set) on a photo that already
  has its AI drawing gets **that drawing with its own lines**. A placing run does this with no new AI drawing, and it is
  tried once per app run.
- If the photo's latest drawing failed, the new view shows **Failed** with the same reason at once. Redraw draws again;
  nothing retries by itself.
- Otherwise the photo is queued as before (quiet time, automatic drawing setting, published sessions untouched).
- A card without a drawing now says **Waiting for shot N** only when the container is empty. It says **Preparing shot
  N…** while the photo's preview is being made, and **Shot N is ready** with a **Draw** button when the photo is in place
  but will not be drawn by itself (automatic drawing off, a published session, a drawing you cancelled).
- Every template change (shots, presets, order, sets, names, example photos, comparisons) makes the illustrator look at
  that item type's sessions, as a guide save already did.
- The views left waiting on 17 December come right at the first start after the update, with no step from you.

**Technically.**
- U1 (`cf740cb6`):
  - `trigger.rs`: `ResearchService::view_sources`; the per-view scan (VW.1–VW.3: place candidates with
    `IllustratorLive.placed_views`, the VW.2 failed row, today's draw rule); log lines `illustrator.view_placed` and
    `illustrator.view_failed`.
  - `run.rs` `views_of_photo` and `actions.rs` (`mark_out_of_date` taking the view map, Draw, Redraw,
    `illustrations_list_of` with `preparing` / `ready`) now read `view_sources`; the state's doc is in `api.rs`.
  - `psm_core::services::templates::{TemplateRef, TemplatesService::item_type_of}`.
  - `commands/templates.rs` `announce`: kept views plus `guide_saved(item type)` for all 28 template write commands.
- U2 (`db459691`):
  - VW.6 in `trigger.rs` (`scan_session` = `scan_views` + `shot_event`, `IllustratorLive.shot_states`).
  - Window `drawingWords.ts` `SHOT_WORDS`; `DimensionCard.tsx` `wordsOf` and `actionsOf` (`ready` → Draw).
  - Guide `01`, `02`, `04` (appended), `05`.
- No DTO or command signature changed; `bindings.ts` was not regenerated (state strings only, as master plan §10 says).

## Tests → criterion rows
| Row | Test | Shape as the row specifies? |
|---|---|---|
| UCl·C1(a) | `crates/testkit/tests/suite/illustrator/ucl_views.rs` `ucl_c1a_a_guide_view_added_on_a_drawn_photo_is_placed` | yes: exactly one new run (P2, `place`); style calls unchanged; Side flat's row = P2's `drawing_id`, `to_check` (P2 pins it), source P2; Side keeps `drawing_id` and `approved`; one `view_placed` line with view and photo |
| UCl·C1(b) | `ucl_c1b_a_set_view_added_on_a_drawn_photo_is_placed` | yes: same assertions, the view from `set_view_add` (rule: see Deviation D1) |
| UCl·C2 | `ucl_c2_a_view_added_on_a_failed_photo_shows_the_failure` | yes: no run added; the row equals {no drawing, `failed`, not approved, source P2, "No AI key is set", no WebP}; one `view_failed` line with view, photo, failed run; 3 noted turns add nothing; Redraw queues one `draw` for P2 |
| UCl·C3 | `ucl_c3_a_rule_view_gets_the_dropped_photos_drawing` | yes: one new run (P1, `place`); no style call; Seat's row has P1's drawing (rule: Deviation D1) |
| UCl·C4(a) | `ucl_c4a_automatic_drawing_off_queues_nothing` | yes: no new run; card `ready` |
| UCl·C4(b) | `ucl_c4b_a_published_session_queues_nothing` | yes: no new run; exactly one `illustrator.skipped session=<id> reason=published`; card `ready` |
| UCl·C4(c) | `ucl_c4c_the_quiet_time_holds_the_placing_run` | yes: turns at 0 s and 29 s queue nothing; the turn at 31 s queues the one `place` run for P2 |
| UCl·C4(d) | `ucl_c4d_a_cancelled_placing_run_is_not_queued_again` | yes: the place run queued (held by P4's running run), cancelled, 3 noted turns → still one P2 run (`cancelled`); card `ready` |
| UCl·C5 | `ucl_c5_the_first_scan_after_a_reopen_places_a_waiting_view` | yes: view added with no note, `kill_and_restart`, first turn queues one `place` for P2; then Side flat's row has P2's drawing |
| UCl·C6 | `apps/desktop/src-tauri/src/lib.rs` `ucl_c6_template_writes_note_the_item_type` | yes: each of the 28 callers (P7), edits first, then delete, then create (P5), through `saved_call` (exactly `["Sideboards"]` per call); a refused `template_container_remove` (unknown id) adds nothing; 28 notes in all |
| UCl·C7 | `ucl_c7_a_photo_whose_draw_was_cancelled_waits_for_draw` | yes: after a cancelled-only `draw`, turns queue nothing; card `ready`; Draw queues one `draw` for P2 |
| UCl·C8(a) | `ucl_cards.rs` `ucl_c8a_an_empty_container_is_waiting` | yes: `waiting`, `source_photo_id None` |
| UCl·C8(b) | `ucl_c8b_a_photo_without_its_preview_is_preparing` | yes: `preparing`, `Some(P2)`; no run after turns |
| UCl·C8(c) | `ucl_c8c_a_ready_photo_not_drawn_by_itself_is_ready` | yes: `ready`, `Some(P2)` (auto off) |
| UCl·C8(d) | `ucl_c8d_a_view_on_a_failed_photo_is_failed` | yes: `failed`, reason "No AI key is set", `illustration_id` set |
| UCl·C8(e) | `ucl_c8e_a_queued_placing_run_shows_its_place_in_line` | yes: `queued`, `queue_before == Some(1)` (P4) |
| UCl·C9 | `ucl_c9_the_scan_tells_the_window_when_the_preview_arrives` | yes (P3, auto off): `preparing` before; preview written plus `PhotoChanged`; after one turn more `IllustrationsChanged {session}` than before, and Side `ready` |
| UCl·C10(a) | `apps/desktop/src/features/workspace/__tests__/ucl_card_words.test.tsx` `ucl_c10a_cards_without_a_drawing_say_what_their_shot_is_doing` | yes: the five words exactly; actions `[]`,`[]`,`[]`,`[]`,`['Draw']` |
| UCl·C10(b) | `ucl_c10b_draw_on_a_ready_card_draws_and_says_waiting` | yes: `illustrationDraw` once with `(7, 5)`; "Waiting…" while the call is pending, the ready words gone |

Every test in the new files maps to a row above; there are no orphan tests. **No red baseline** was captured before the
production edits (the tests were written after the code).

## Assumptions
- A1 "P's latest illustrate run" = the max by (`queued_at`, `id`) of the item's illustrate runs whose job is P (delegated).
- A2 `placed_views` is never cleared within a service life; a new service (restart, settings rebuild) starts empty
  (delegated).
- A3 `announce` gets the item type through a small `Noted` value: what the command names (`TemplateRef`), or
  `template_create`'s trimmed argument. It is resolved inside the command's blocking task, before the write.
  `editor_run` / `rules_editor_run` map their `EditorTarget`; comparisons use `CardRef.template_id` (delegated; C6 is
  the observable).
- A4 VW.6's event is skipped when the session's set of (view, preparing|ready) equals the last scan's set (delegated). The
  set is kept in a new internal field `IllustratorLive.shot_states` (not a registry name); no event when the set is
  empty.
- A5 (P12) The place run reuses `store::latest_drawing` unchanged (with the local drawing off, the E39 default, that is the
  styled drawing).
- A6 (P13) `item_type_of` returns `shooting_templates.item_type`; noting matches `items.item_type` exactly (LN2).
- A7 A view without a row whose photo's latest run failed reads `ready` in the list until the scan writes its `failed` row.
  The scan writes it on the same turn that sees it.
- A8 The VW.2 row is written with `DrawingChange::Redrawn` (no WebP, so no "changed after publishing"), `approved` false,
  empty geometry, points and values.
- A9 Tests: "turns until idle" means 6 runner turns, each past the quiet time. P4's hold is an inserted `running`
  illustrate run of another (non-existent) photo of the same session: P8 leaves no other photo with a run to update.

## Deviations
- **D1 (fixture, Amendments v2 P9, rows C1(b) and C3).** A rule with **no** conditions never matches the item:
  `psm_core::mechanisms::property_rules::matches` is `!conditions.is_empty() && …`, so the session never takes it, and with
  P9's construction C1(b) and C3 fail before production code is reached. Both tests use a rule with one condition the item
  meets (`custom.width` at least 40 cm; the item's is 45 cm), which is the rows' own wording ("a rule matching the item").
  Production code and assertions are unchanged. → orchestrator: fold into P9 ("a rule with one condition the item
  meets").
- **D2 (C6 fixture).** `guide_world`'s app has no shop integration, so `custom.width` is not a property of "Sideboards".
  C6's condition is therefore the built-in "Restoration done" (`local.restoration` any of Oiled), and
  `template_rule_condition_unit_set` is called with an empty `fromUnit` (not a measured field).
- **D3 (C6 harness).** The 28 template commands, plus `template_get` and `template_rules_list`, are registered in the
  shared `guide_world` mock handler (`lib.rs`). The cr41 tests are unaffected (they stay green).
- **Re-derivations (master plan §8 UCl; old → new):**
  - `id3_strip.test.tsx` `id3_c17a`: "waiting for shot 1" → "Waiting for shot 1" (declared).
  - **Found:** `id2_dimensions_strip.test.tsx` `ID2·C32(a)`: "waiting for shot 2" → "Waiting for shot 2".
  - **Found:** `crates/testkit/tests/suite/illustrator/id2_commands.rs` `id2_c30a_one_event_after_the_run_commits`: the
    events after the first turn (quiet time still running) go 0 → 1, because VW.6 says Front is `ready` until it is
    queued; the events after the run go 3 → 1 + 3. The row's intent (one event per run step) is kept.
  - No Rust row expected `waiting` for a ready photo, and none added a view after a drawing while expecting no run. The
    whole illustrator app suite, engine `id2_` / `uca_` and desktop `cr41_` stayed green unchanged.

## Files changed (write perimeter)
U1 (`cf740cb6`):
- `crates/research/src/illustrator/{trigger.rs, run.rs, actions.rs, api.rs}`
- `crates/core/src/services/templates.rs`
- `apps/desktop/src-tauri/src/commands/templates.rs`
- `apps/desktop/src-tauri/src/lib.rs` (the C6 test; `guide_world`'s handler list)
- `crates/testkit/tests/suite/illustrator/{ucl_views.rs (new), mod.rs}`
- `docs/implementation/backlog_uc_1217/UCl_views_never_wait.md` (new; P11's note I1)

U2 (`db459691`):
- `crates/research/src/illustrator/trigger.rs`
- `crates/testkit/tests/suite/illustrator/{ucl_cards.rs (new), mod.rs, id2_commands.rs (id2_c30a)}`
- `apps/desktop/src/features/workspace/{DimensionCard.tsx, drawingWords.ts}`
- `apps/desktop/src/features/workspace/__tests__/{ucl_card_words.test.tsx (new), id3_strip.test.tsx, id2_dimensions_strip.test.tsx}`
- `docs/guide/{01_product.md, 02_architecture.md, 04_change_impact.md, 05_working.md}`

Close commit:
- `docs/implementation/plans/UCl_views_never_wait.md` (the Tracker line, the Review log)
- this handoff

Mutation-probe files: none (no mutation regime, flow.md §4). Tool-recorded state: none (no architecture graph in this
repo). Hardware: no capture was triggered.

## Checkpoint SHA
- U1: `cf740cb6`
- U2: `db459691`
- Close (tracker, Review log, handoff): the commit after `db459691` (subject `CHECKPOINT (not approved): UCl close — …`)

## Stamp
Tree: `db459691` plus only this close's documents (no code after it). Run once at the end, one command after the other:

| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ok |
| `cargo test --workspace --no-run` | ok (compile) |
| `cargo test --workspace --no-fail-fast --exclude psm-testkit` | ok, 0 failed (engine 778, research lib 347, desktop 171, illustrate engine 162, …), 5 min 25 s |
| `cargo test -p psm-testkit --test suite --no-fail-fast -- <the 56 p[0-9]* modules>::` | ok, 826 passed, 0 failed |
| `cargo test -p psm-testkit --test suite --no-fail-fast -- --skip <the same 56>::` | ok, 2001 passed, 0 failed (826 + 2001 = the suite's 2827) |
| `cargo clippy --workspace --all-targets -- -D warnings` | ok |
| `cargo fmt --all -- --check` | ok |
| `cd apps/desktop && npm run typecheck` | ok |
| `npm test` | ok, 346 files, 2430 tests |

No pre-existing failures. **Note for the orchestrator:** the gate's single `cargo test --workspace --no-fail-fast` takes
about 10.5 min here (5:25 + 1:24 + 3:48). That is over a Claude session's 10-min foreground command limit, and background
cargo is not allowed. So it ran as three complementary foreground commands that together cover the same tests. Master
plan §11 may want that form.

## Manual try-out
On this Mac, with the dev data (master plan §11). An OpenAI key is needed for step 2's placing call.
1. `cd apps/desktop && PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev`. Open a session whose drawing is done. In
   Settings › Dimensions › Views, add a view to the item type's set on a shot that is already taken.
2. Go back to the session. For a moment the new view's card says "Waiting · next" or "Drawing…". Then it shows the same
   drawing with its own lines; no new AI drawing is made (`illustrator.view_placed` in the log).
3. Take a new shot into an empty container. While its preview is being made the card says "Preparing shot 2…"; then the
   drawing starts.
4. A container with no shot says "Waiting for shot 2".
5. With automatic drawing off (Settings › Illustrator), a view with its shot in place says "Shot 2 is ready" and offers
   Draw.
6. The sessions left on "waiting for shot 3" on 17 December show their drawings after the update, with no step from you.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
