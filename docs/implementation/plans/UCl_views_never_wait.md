---
phase: UCl_views_never_wait
title: Usage corrections 2026-12-17, views never wait — a view whose shot is in place gets the photo's drawing (a placing run), its failure, or a queued drawing; template edits note the sessions; "Preparing shot N…" while the preview is on its way, "Waiting for shot N" only for an empty container
difficulty: high
projection: done (r0 2026-12-17; P1–P14 folded in Amendments v2)
depends_on: UCk_cutout_second_look
blocked_on: none
---
# UCl — Views never wait (book `08D` §30.2–§30.3; changelog E44; corrections UC22–UC23)

**Tracker:** APPROVED — 2026-12-17, opus: review r1 APPROVED_WITH_NOTES; perimeter = the declared paths (`cf740cb6`, `db459691`); illustrator suite 174, desktop ucl_c6 + cr41_ 5, window 54, clippy, fmt, typecheck green (reviewer run, code tree `db459691`); all 10 rows have a boundary test that fails on a wrong outcome; production matches VW.1–VW.6; H1–H8 hold; 5 backlog notes.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on`:
`plans/UCk_cutout_second_look.md`'s Tracker line reads APPROVED, and this plan's projection (round 0) is routed.)

## Goal
The illustrator decides **per view**: a view without a drawing whose container holds a ready photo gets that photo's
existing AI drawing re-placed for it (a placing run, no style call), or shows the photo's latest failure, or is queued
as today (VW). Template writes note the item type's sessions like guide saves. Cards say "Preparing shot N…" while the
container's photo has no ready preview, "Waiting for shot N" only when the container is empty, and "Shot N is ready"
with Draw when the photo is in place but will not be drawn by itself (D7).
**Not here:** Use another shot and Back to shot N (UCm; this plan only builds `view_sources`, the seam UCm extends); the
cut-out (UCk); any change to published sessions' rule (§18: never drawn by themselves).

## How to work this plan (flow.md §10; master_plan_uc_1217.md §3)
One runner phase of 2 units, **in order**. After each unit run its **Unit test commands**, then a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** `UCl·C<n>(<row>)`; tests named after their row (`ucl_c1a_<slug>`).
- **Open details:** book `08D` §30.2–§30.3, §18, §27.7; `master_plan_uc_1217.md` §4.3, §6 VW, §7 D7–D10;
  `master_plan_uc_illustrator.md` §6 FP, LF.3, QS.2, CD; `master_plan_illustrator.md` §5 DI5.1–DI5.7, IS1; then the
  smallest option. Record each under **Assumptions**.
- **Declared re-derivations** (`master_plan_uc_1217.md` §8, UCl): list each found with old and new outcome.
- **Never in the suite:** OpenAI (fakes), Apple Vision (`FakeCutout`), Capture One.
- **Reviewer notes** go to `docs/implementation/backlog_uc_1217/UCl_views_never_wait.md`.
- **Projection** (round 0) runs before the implementer; its routed ledger is folded into this file and the master plan.

| Unit | What it builds | Criteria | Changes app files |
|---|---|---|---|
| U1 | `view_sources`; the per-view scan (place candidate, failed row, today's draw), gates, once-guard, first-scan recovery; template writes note the item type | 7 | yes |
| U2 | Card states `preparing` / `ready`, the scan's event for them, the card's words and actions, guide | 3 | yes |
| **Total** | | **10** | |

## Read first (whole milestone)
- Book `08D` §30 (all), §27.1–§27.7, §18 items 1–2, §7.1; evidence `usage_2026-12-17.md` §2 (cases A, B, C).
- `master_plan_uc_1217.md` §4.3, §4.5, §5 (UC22, UC23), §6 VW, §7 D7–D10, §8 (UCl).
- Code: `crates/research/src/illustrator/{trigger.rs (IllustratorLive ~29, illustrator_guide_saved ~79,
  container_sources ~90, queue_illustrate_with ~120, illustrator_scan ~187, session_guide ~254, scan_session ~290–420,
  clear_timers), run.rs (views_of_photo ~65, go ~679, result ~921), actions.rs (state_name ~73, mark_out_of_date ~870,
  illustrations_list_of ~930, illustration_draw ~1170, illustration_redraw ~1205), api.rs (IllustrationCard ~21,
  IllustratorApi::guide_saved ~253)}`; `crates/research/src/{store.rs (latest_styled_drawing, illustrate_runs_of_item,
  put_illustration ~989), images.rs (source ~174)}`; `crates/infra/src/sqlite/guide.rs` (`set_replace` ~797, read
  only); `crates/core/src/services/{templates.rs, template_rules.rs (settle ~1041, read only)}`;
  `apps/desktop/src-tauri/src/commands/templates.rs` (`announce` ~332, `write` ~343, `editor_run` ~354, `rules_write`
  ~756, `rules_editor_run` ~766 and every command that uses them); `apps/desktop/src-tauri/src/lib.rs` (`guide_world`
  ~7472, `saved_call`, `cr41_c2a_each_original_save_notifies` ~7586, the `BlockingFinish` fake ~6830);
  `apps/desktop/src/features/workspace/{DimensionCard.tsx (wordsOf ~50, actionsOf ~66), drawingWords.ts}`; tests
  `crates/testkit/tests/suite/illustrator/{id2_commands.rs (ill ~61), ic2_sets.rs (fx ~80, rules ~64), mod.rs}`,
  `apps/desktop/src/features/workspace/__tests__/id3_strip.test.tsx`.

## Unit 1 — The per-view scan

**Unit id:** `UCl·U1` · **Rows:** UCl·C1–C7 · **Changes app files:** yes

### Files
New: `crates/testkit/tests/suite/illustrator/ucl_views.rs`. Edited: `crates/research/src/illustrator/{trigger.rs,
run.rs (views_of_photo through view_sources), actions.rs (mark_out_of_date, draw, redraw through view_sources)}`,
`crates/core/src/services/templates.rs` (`TemplateRef`, `item_type_of`), `apps/desktop/src-tauri/src/commands/
templates.rs` (`announce` and its callers), `apps/desktop/src-tauri/src/lib.rs` (one test),
`crates/testkit/tests/suite/illustrator/mod.rs`, the re-derived tests of §8 (UCl) this unit touches.

### Core mechanisms
None (the scan is proven at its boundary: queued runs, stored rows, the list).

### Ordered tasks
1. `view_sources` (§4.3); every per-view reader uses it (`views_of_photo`, `mark_out_of_date`, scan, list, Draw,
   Redraw); behaviour unchanged by this step alone.
2. The per-view scan (VW.1–VW.3): place candidates, the failed row, today's draw candidate, `placed_views`, log lines.
3. VW.5: `TemplatesService::item_type_of`; `announce` notes the item type through `guide_saved` after a successful
   write (template, container and rule writes; the item type resolved before the write).
4. Re-derive the §8 (UCl) tests this unit touches.

### Criteria (7 criteria)
Fixture (testkit rows, `ucl_views.rs`): an App with the research engine and illustrator (`id2_commands.rs` `ill()`
shape): item type "Chairs", a template with containers S1, S2 (shots 1, 2), the Original guide views Front (S1) and
Side (S2) with lines; `auto` on, quiet time 0 unless a row says otherwise; `FakeImageEdit` and the check answered;
`FakeCutout::new(silhouette)`; photo P1 in S1 and P2 in S2, both with adjusted previews; "drawn" = a finished `draw`
run with a styled drawing delivered to the views of that photo; "a turn" = the runner's turn that scans noted sessions.
"No style call" = `FakeImageEdit` received no new request.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| UCl·C1(a) | runner turns + `illustrations_list` | P2 drawn (Side `to_check`, approved by hand); then the Original guide gets view "Side flat" on S2 (`DimensionGuideService::view_add`) and the guide-saved note; turns until idle | exactly one new run for P2, kind `place`; no style call; "Side flat" has a row with P2's `drawing_id`, state `to_check` or `needs_points`; Side's row keeps its `drawing_id` and `approved == true`; one `illustrator.view_placed … view=<Side flat> photo=<P2>` line | 08D §30.2 bullet 1 "after a guide or set save that adds or replaces a view"; VW.1, VW.3; evidence §2 A (photo 4738) |
| UCl·C1(b) | same | as C1(a) but the new view comes from the session's **set** (`set_view_add` on the set the session's rule uses, on S2) | the same outcome for the set's view | 08D §30.2; VW.1; evidence §2 A (set 15) |
| UCl·C2 | same | `local_fallback` off and no model key: P2's `draw` run ends `failed` ("No AI key is set"); then view "Side flat" added on S2; turns until idle | no run added; "Side flat" has a row `failed`, `reason` "No AI key is set", `source_photo_id` P2, no `drawing_id`, no WebP; one `illustrator.view_failed` line; 3 more noted turns add nothing; `illustration_redraw(<its id>)` then queues one `draw` for P2 | 08D §30.2 bullet 2; VW.2; LF.3; evidence §2 A (photo 4776) |
| UCl·C3 | same | P1 drawn under the Original guide (no rule); then a rule R matching the item is added with a shot container R1 and its set's view "Seat" on R1 (`TemplateRulesService`, as `ic2_sets.rs`); the session's rule becomes R on its next read; P1 dropped into R1 (`template_placement::drop_on_container`); turns until idle | exactly one new run for P1, kind `place`; no style call; "Seat" has a row with P1's drawing | 08D §30.2 "after a session takes a template (or another rule) when photos are already there … dropped into containers"; VW.1, VW.5; evidence §2 B (photo 4808) |
| UCl·C4(a) | same | C1(a)'s setup with `auto` off | no run queued; "Side flat"'s card `ready` | 08D §30.2 "queued as today (… auto setting …)"; VW.3; D7 |
| UCl·C4(b) | same | C1(a)'s setup on a **published** session | no run queued; one `illustrator.skipped session=<id> reason=published`; the card `ready` | 08D §18; §30.2; VW.3 |
| UCl·C4(c) | same | C1(a) with quiet time 30 s | a turn before 30 s queues nothing; the first turn after 30 s queues the one `place` run | VW.3 (DI5.2's timer) |
| UCl·C4(d) | same | C1(a)'s place run **cancelled** (`illustration_cancel_source`) before it starts; 3 more noted turns in the same service life | no further run for P2; the card `ready` | VW.3 once-guard; D9 |
| UCl·C5 | App restarted (`TestApp::kill_and_restart`, `crates/testkit/src/test_app.rs` ~864: a fresh App and research service over the same data folder, so its first scan) | the state of C1(a) before any turn (Side flat added, no row, no note) — the 12-17 state | the first turn after the reopen queues the one `place` run for P2 with no note and no person's step; then "Side flat" gets its row | 08D §30.2 "come right on the first scan after the update"; VW.5 |
| UCl·C6 | the Mac commands through the mock app with a recording `IllustratorApi` (as `cr41_c2a`) | one successful call each of: `template_create`, `template_delete`, `template_container_add`, `template_container_remove`, `template_containers_reorder`, `template_shooting_order_set`, `template_container_presets_set`, `template_rule_add`, `template_rule_delete`, `template_rules_reorder`, `template_rule_conditions_set`, `template_rule_condition_unit_set`, `template_rule_shot_set`, `template_rule_shot_add`, `template_rule_shot_remove`, `template_rule_shot_presets_set`, `template_rule_shots_order_set`, `template_rule_order_reset`, on the "Sideboards" template | after each call `guide_saved` received exactly `["Sideboards"]`; a refused call (an unknown container id) adds nothing | 08D §30.2 "a template edit (its shots, presets or order) notes the sessions of that item type"; VW.5; D10 |
| UCl·C7 | runner turns + list | P2 had only a `draw` run that was cancelled (no drawing); a new view on S2; turns | no run queued; the new view's card `ready`; `illustration_draw(session, <new view>)` queues one `draw` for P2 | VW.1 last table row; CD.2 |

**Unit test commands:** `cargo test -p psm-testkit --test suite illustrator::ucl_views::` · `cargo test -p psm-testkit
--test suite illustrator::` · `cargo test -p psm-research --test engine id2_` · `cargo test -p psm-research --test engine
uca_` · `cargo test -p psm-desktop ucl_c6` · `cargo test -p psm-desktop cr41_`.

## Unit 2 — Card states, the event, the card's words

**Unit id:** `UCl·U2` · **Rows:** UCl·C8–C10 · **Changes app files:** yes

### Files
New: `crates/testkit/tests/suite/illustrator/ucl_cards.rs`,
`apps/desktop/src/features/workspace/__tests__/ucl_card_words.test.tsx`. Edited:
`crates/research/src/illustrator/{actions.rs (illustrations_list_of), api.rs (state doc), trigger.rs (VW.6 event)}`,
`apps/desktop/src/features/workspace/{DimensionCard.tsx, drawingWords.ts}`, `apps/desktop/src/features/workspace/
__tests__/id3_strip.test.tsx` (§8), `docs/guide/{01_product.md, 02_architecture.md, 04_change_impact.md,
05_working.md}`.

### Core mechanisms
None.

### Ordered tasks
1. `illustrations_list_of` per VW.1/VW.4 (`preparing`, `ready`, `source_photo_id`).
2. VW.6: the scan's one `IllustrationsChanged` for a session with a `preparing` or `ready` view.
3. Window: `SHOT_WORDS`, `wordsOf`, `actionsOf` (§4.3).
4. Guide: `01` (the card states the owner sees), `02` (per-view scan, `view_sources`), `04` (append: "template writes ↔
   illustrator noting"; "a view's photo readiness ↔ card state"), `05` (`illustrator.view_placed`, `.view_failed`).

### Criteria (3 criteria)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| UCl·C8(a) | `illustrations_list` (`ucl_cards.rs`, U1's fixture) | S2 empty | Side's card `state == "waiting"`, `source_photo_id == None` | 08D §30.3 "Waiting for shot N only when the container is empty"; VW.1 |
| UCl·C8(b) | same | P2 in S2 with **no** adjusted preview (raw only) | Side's card `state == "preparing"`, `source_photo_id == Some(P2)`; no run queued by a turn | 08D §30.3 "Preparing shot N…"; VW.1; evidence §2 C |
| UCl·C8(c) | same | P2 ready, `auto` off, never drawn | `state == "ready"`, `source_photo_id == Some(P2)` | VW.1, VW.4; D7 |
| UCl·C8(d) | same | C2's state | the new view's card `state == "failed"`, `reason == Some("No AI key is set")`, `illustration_id` set | VW.2, VW.4 |
| UCl·C8(e) | same | C1(a)'s place run queued, not started | the new view's card `state == "queued"` with `queue_before` | QS.2 (unchanged, now reached) |
| UCl·C9 | events (the harness's event sink) + list | C8(b)'s session; P2's adjusted preview arrives (as the preview job writes it, with its photo event); one turn | at least one `IllustrationsChanged {session}` after the turn; the list then shows Side `ready` (auto off) or `queued` (auto on) — never `preparing` | VW.6 |
| UCl·C10(a) | window DOM (`DimensionsStrip` with `illustrationsList` mocked, as `id3_strip.test.tsx`) | cards: waiting shot 2; waiting shot `null`; preparing shot 2; preparing shot `null`; ready shot 2 | the words "Waiting for shot 2", "Waiting for its shot", "Preparing shot 2…", "Preparing its shot…", "Shot 2 is ready"; the actions `[]`, `[]`, `[]`, `[]`, `['Draw']` | 08D §30.3; §4.3 words; D7 |
| UCl·C10(b) | same | press Draw on the ready card | `illustrationDraw` called once with `(sessionId, viewId)`; the card says "Waiting…" until the list answers | RT.4 (UCb); D7 |

**Unit test commands:** `cargo test -p psm-testkit --test suite illustrator::ucl_cards::` · `cargo test -p psm-testkit
--test suite illustrator::` · `cd apps/desktop && npx vitest run src/features/workspace/__tests__/ucl_card_words.test.tsx
src/features/workspace/__tests__/id3_strip.test.tsx src/features/workspace/__tests__/ucb_card_status.test.tsx
src/features/form/__tests__/ucd_review_drawings.test.tsx`.

## Files expected to change
As U1 and U2 **Files**.

## Delegated choices (implementer decides; record under Assumptions)
- How the scan computes "P's latest illustrate run" (already read: `illustrate_runs_of_item`); ties by `id`.
- Where `placed_views` is cleared (never within a service life; a new service starts empty).
- How `announce` receives the item type (a parameter resolved by each command before its write, or a small wrapper):
  the observable is C6's.
- Whether VW.6's event is skipped when nothing changed since the last scan (allowed; C9 must hold).

## Manual try-out (owner; this Mac, dev data, master plan §11; an OpenAI key is needed for step 2's placing call)
1. Start the app on the dev data. Open a session whose drawing is done, then in Settings › Dimensions › Views add a view
   to the item type's set on a shot that is already taken.
2. Go back to the session: the new view's card says "Waiting · next" or "Drawing…" for a moment, then shows the same
   drawing with its own lines — no new drawing is made.
3. Take a new shot into an empty container: while its preview is prepared the card says "Preparing shot 2…", then the
   drawing starts.
4. A container with no shot says "Waiting for shot 2".
5. With automatic drawing off (Settings › Illustrator), a view with its shot in place says "Shot 2 is ready" and offers
   Draw.
6. The sessions left on "waiting for shot 3" on 17 December show their drawings after the update, with no step from you.

## Guide files
`docs/guide/01_product.md` (card states), `02_architecture.md` (per-view scan, `view_sources`), `04_change_impact.md`
(append, U2 task 4), `05_working.md` (two log lines).

## Amendments v2 (projection r0, 2026-12-17; coordinator; these win over the text above where they differ)

- **P1 (unit boundary).** U2 task 1 (VW.1/VW.4 list states `preparing`, `ready`, `source_photo_id` in
  `illustrations_list_of`) moves into **U1 as task 2b**; `crates/research/src/illustrator/api.rs` (the state's doc) joins
  U1's Files. U2 keeps VW.6, the window and the guide. C8 stays in U2 and runs on U1's code.
- **P2.** C1(a) and C1(b) pin **`to_check`** for Side flat (no "or"). Side flat's lines are the width and height lines
  `view_add` gives a new view (as `ill()`'s Front/Side); the placing run places them from the silhouette Side was placed
  from.
- **P3.** C9 runs with `auto` **off**; outcome: at least one `IllustrationsChanged {session}` after the turn, and Side
  `ready`.
- **P4 (holding a queued run).** C4(d) and C8(e): before the turn that queues the place run, leave another photo's run
  `running` (SQL `UPDATE research_runs SET state='running'`, the `uca_commands.rs` `start_latest` precedent ~71), so
  `tick` starts nothing; C8(e) pins `queue_before == Some(1)` (QS.2).
- **P5.** C6's call order: every edit command first, then `template_delete` (the Sideboards template), then
  `template_create("Sideboards")`; each asserts `guide_saved == ["Sideboards"]`.
- **P6 (contract).** Master plan §4.3 gains **`TemplateRef::Shot(i64)`** (rule shot → its rule → template → item type,
  through `TemplateRulesService::shot_of` / `template_rule_shot_owner`); `template_create` notes its own trimmed
  `item_type` argument. "`templates.item_type`" in §4.3 means the table **`shooting_templates`** (`item_type`).
- **P7.** C6 enumerates **all 28** callers of `announce` (the 18 listed plus `template_container_example_set`,
  `template_container_label_set`, `template_rule_name_set`, `template_rule_shot_example_set`,
  `template_rule_type_example_set`, `template_rule_type_example_reset`, `template_rule_type_label_set`,
  `template_rule_shot_label_set`, `template_comparison_set`, `template_comparison_remove`); comparisons resolve through
  `CardRef.template_id` → `TemplateRef::Template`. D10 stands as written (every template change notes).
- **P8 (fixture).** P1 is shot only where a row names it (C3 and C8's Front). Each row's setup ends with "turns until
  idle" before the measured step; "no style call" and log counts are taken from that point.
- **P9.** C1(b): before P2 is shot, add a rule with no conditions (`TemplateRulesService::rule_add`, as `ic2_sets.rs`
  `fx()` ~84) so the session takes it at its next read (`settle`); then `set_view_add(set, "Side flat", Some(S2), None)`
  and the guide-saved note.
- **P10 (delegated, decided).** The scan forms no candidate for a photo with an open run (that run's delivery writes V,
  V being among `views_of_photo(P)`); `placed_views` is recorded only when a run is actually queued.
- **P11 (delegated, decided).** A placing run re-places every view of its photo, as Draw does today (approval kept); a
  `removed` sibling is rewritten as today. Write a backlog note in `backlog_uc_1217/UCl_views_never_wait.md`: "a
  scan-queued placing run should leave `removed` rows alone (needs the job to carry its views)".
- **P12 (assumption).** The place run reuses `store::latest_drawing` (any source); with local fallback off (E39 default)
  that is the styled drawing. Record under Assumptions; no row.
- **P13 (delegated, decided).** `item_type_of` returns `shooting_templates.item_type`; noting matches sessions as LN2
  does today (exact `i.item_type`).
- **P14.** Unchanged (already delegated).
- **Window seam.** `ready` (and `preparing`) are handled in `actionsOf`'s **first** switch (before the
  `illustration_id === null` early return), so a `ready` card gets `['draw']`.
- Line drift noted by the projection (run.rs `go` ~712, `result` ~954; lib.rs `guide_world` ~7527) is cosmetic.

## Review log

### 2026-12-17 — implement r1 (Claude Opus 5.5)
**Built.** U1 (`cf740cb6`): `ResearchService::view_sources` (view → the photo in its container), read by
`views_of_photo`, `mark_out_of_date` (now takes the view map), the scan, `illustrations_list_of`, Draw and Redraw. The scan
decides per photo of the guide's views (VW.1–VW.3): no candidate while the photo's preview is not ready or a run of it is
open (P10); views **without a row** get a `place` candidate when the photo has a styled drawing in the session (filtered by
`IllustratorLive.placed_views`, recorded only when a run is actually queued, `illustrator.view_placed` per view), a `failed`
row when the photo's latest illustrate run (by `queued_at`, `id`) failed (`illustrator.view_failed`, `IllustrationsChanged`,
written whatever `auto` / publishing), else today's DI5.2/FP.2 `draw` rule unchanged. Candidates go through the quiet timer,
`auto` and PD1 as before. The list gives a no-row view `waiting` / `preparing` / `ready` (task 2b, P1) and the state's doc in
`api.rs`. VW.5: `psm_core::services::templates::{TemplateRef, TemplatesService::item_type_of}`; `announce` in
`commands/templates.rs` takes the app handles and the item type resolved before the write, and calls
`IllustratorApi::guide_saved` after a successful write (all 28 callers: `write` / `rules_write` / `comparisons_write` take
what the command names, `editor_run` / `rules_editor_run` map their `EditorTarget`). U2 (`db459691`): VW.6 (`scan_session`
= `scan_views` + `shot_event`; one `IllustrationsChanged` when the session's set of `preparing`/`ready` views changed and is
not empty, `IllustratorLive.shot_states`); window `SHOT_WORDS`, `wordsOf`, `actionsOf` (`ready` → Draw in the first switch);
guide `01`, `02`, `04` (appended), `05`. No DTO or command changed (`bindings.ts` not regenerated).
**Assumptions.** A1 latest run of P = max (`queued_at`, `id`) among the item's illustrate runs whose job is P. A2
`placed_views` is never cleared in a service life; a new service starts empty. A3 `announce` receives the item type through
a small `Noted` value (what the command names, or `template_create`'s trimmed argument), resolved inside the command's
blocking task before its write; a name that resolves to nothing notes nothing. A4 VW.6's event is skipped when the session's
set of (view, preparing|ready) equals the last scan's (delegated choice); the set lives in a new internal field
`IllustratorLive.shot_states`. A5 (P12) the place run reuses `store::latest_drawing` unchanged. A6 (P13) `item_type_of` =
`shooting_templates.item_type`; noting matches `items.item_type` exactly (LN2). A7 A no-row view whose photo's latest run
failed reads `ready` in the list until the scan writes its `failed` row (the scan of the same turn that noticed it). A8 The
VW.2 row is written with `DrawingChange::Redrawn` (no WebP, so no session change), `approved` false, empty geometry. A9
Tests: "turns until idle" = 6 runner turns, each past the quiet time; P4's hold is an inserted `running` illustrate run of
another (non-existent) photo of the session, as no other photo has a run in those fixtures (P8).
**Deviations.** D1 (fixture, P9) A rule with **no** conditions never matches (`property_rules::matches` requires at least
one), so C1(b) and C3 use a rule with one condition the item meets (`custom.width` at least 40 cm; the item's is 45): the
rows' "a rule matching the item" holds; production untouched. D2 (C6 fixture) the mock app has no shop integration, so the
rule condition in C6 uses the built-in "Restoration done" (`local.restoration` any of Oiled). D3 C6 registers the 28 template
commands (and `template_get`, `template_rules_list`) in `guide_world`'s mock handler (one shared helper in `lib.rs`).
**Declared re-derivations (§8 UCl).** `id3_strip.test.tsx` `id3_c17a`: "waiting for shot 1" → "Waiting for shot 1".
Found: `id2_dimensions_strip.test.tsx` `ID2·C32(a)`: "waiting for shot 2" → "Waiting for shot 2". Found:
`id2_commands.rs` `id2_c30a_one_event_after_the_run_commits`: events after the first turn (quiet time running) 0 → 1 (VW.6:
Front is `ready` until queued), after the run 3 → 1 + 3. No Rust row expected `waiting` for a ready photo, and no row
added a view after a drawing expecting no run (the illustrator suite, engine `id2_` / `uca_` and desktop `cr41_` stayed green).
**Not done.** No red baseline was captured before the production edits (the tests were written after the code).


### 2026-12-17 — review r1 (Claude Opus 5.5) — APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED; checkpoints `cf740cb6`, `db459691` in `git log`. Perimeter: `git diff --stat
cf740cb6^ db459691` = the 21 declared paths exactly (U1 10, U2 13, overlap trigger.rs and mod.rs); nothing after
`db459691` but documents.
**Checks (reviewer run, code tree `db459691`).** `cargo test -p psm-testkit --test suite illustrator::` 174 passed;
`cargo test -p psm-desktop -- ucl_c6 cr41_` 5 passed; vitest `ucl_card_words`, `id3_strip`, `id2_dimensions_strip`,
`ucb_card_status`, `ucd_review_drawings` 54 passed; clippy `-D warnings`, fmt, typecheck green. The implementer's
full-suite stamp (three complementary slices, 0 failed) stands.
**Verified correct.**
- `view_sources` = `container_sources` per view; every reader (views_of_photo, mark_out_of_date, scan, list, Draw,
  Redraw) goes through it; the list's former `template.photos` slot lookup is the same mapping (`container_sources` is
  built from the same `session_view_at`).
- The scan follows VW.1's table row by row: not ready or open run → nothing (P10); drawn → `place` for row-less views
  minus `placed_views`; not drawn and latest (`queued_at`, `id`) failed → VW.2 row (Failed, reason = run error, no
  drawing, no WebP, `Redrawn`, written before the auto/published gates) + `view_failed` + one event; else today's
  DI5.2/FP.2 draw rule unchanged (`follow`'s `!open` moved into the early `continue`, same outcome). `placed_views` is
  recorded only on `Queued::Queued` and only for `Place`; quiet timer, `auto` and PD1 apply to place candidates as to
  draw.
- VW.5: all 28 `announce` callers resolve the item type before the write (`TemplateRef` incl. `Shot`; create = trimmed
  argument; comparisons via `CardRef.template_id`) and note only on success; `write`/`rules_write`/
  `comparisons_write` build the same services as `run`/`rules_run`/`comparisons_run`.
- VW.6: one `IllustrationsChanged` when the session's (view, preparing|ready) set changes and is non-empty (delegated
  skip, A4); C9 holds.
- Window: `SHOT_WORDS` words exactly §4.3; `preparing`/`ready` handled in `actionsOf`'s first switch; `pillOf` and
  `reviewDrawings` default the new states to none/not listed.
- Tests: each of C1–C10 asserts the exact outcome at the row's boundary and fails on a wrong one (C4(d) would see a
  second P2 run without `placed_views`; C7 a queued run if cancelled-only history drew; C1 the `approved` flag and
  drawing id of Side). Deviations D1–D3 are fixture-only and keep the rows' wording. Re-derivations (id3_c17a,
  id2 C32(a), id2_c30a) are the declared/consequent outcome changes.
- Assumptions A1–A9: none contradicts 08D §30 or §18. H1–H8 hold (no external write, no pixels, scan idempotent via
  stored rows, logic in research/core services, commands thin).
**Findings.** None blocking.
**Notes** (`backlog_uc_1217/UCl_views_never_wait.md` R1–R5): template edits now also wake the measuring tape
(`GuideSaved`); write wrappers duplicate the service construction; "Its shot is ready" untested in the window; closing
gate's single cargo command exceeds the 10-min foreground limit; C9's event baseline is taken before the preview
arrives.
