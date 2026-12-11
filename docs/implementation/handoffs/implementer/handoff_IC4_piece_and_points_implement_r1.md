---
plan: IC4_piece_and_points
role: implement
round: 1
state: DONE
date: 2026-12-08
actor: codex (U1, gpt-6-sol) + claude-opus (U1 corrections, U2, U3; the runner's fallback when Codex was out of usage)
---
# IC4 — The piece, the session's drawings and Place points (implement r1)

## ⚠ OWNER DECISIONS REQUIRED (0)

None.

## What was built

- **The drawing shows the right piece.** On a wide shot the cut-out now keeps the object that lies most inside the
  shot's framing (ties go to the object nearest the framing's centre; an object wholly outside it is never drawn),
  not the largest object in the photo. On T1-051226's wide shot that is the table, not the stool. A photo with no
  framing at all keeps the object nearest the photo's centre.
- **Tap the piece.** If a drawing still shows the wrong object, the large view's **Photo** has **Tap the piece**: tap
  the right object and press **Redraw from this piece**. It redraws as a correction (counts toward today's
  corrections), with or without a note. Send back has **Tap the piece on the photo**, which carries the typed note
  along. The tap is remembered for that photo and shown as a marker on Photo. Later redraws use it. Saving a new
  framing forgets it, and the framing decides again.
- **The run's trace says what was kept.** Step "Cut out the piece: kept the object inside the framing (2 seen)" /
  "… nearest the photo's centre …" / "… you tapped …" / "Cut out the piece: no object inside the framing (2 seen)"
  (then the whole photo is drawn, as before).
- **Drawings come with the photos.** Opening a session asks for its drawings in the same step as its photos. A
  session seen before (up to eight, while the app runs) shows its drawings at once. Each drawing image is loaded
  ahead, once. The log line `illustrator.listed session=<id> cards=<n> ms=<n>` records each read and its time.
- **Place points lists every line by name.** Each line of the view is a button ("Height · not placed" while it has
  no ends). The first unplaced line is picked, else the first line. The picked line is drawn highlighted and is the
  only one that moves, and the other placed lines are drawn plain. Previous / Next are gone. Done sends each changed
  line once.
- **Engine and storage** (for reviewers): `psm_illustrate::choose` (PC1–PC3), `Cutout::cut(photo, hint) -> Cut`,
  `VisionCutout` returning every instance, `NothingInFrame`; core `mechanisms::composition::source_box` (PC4);
  `run.rs` cut-out unit hint, identity `{photo, framing, tap, rule: PIECE_RULE}` and output `{mask, by, seen,
  error?}` (PC5–PC6); table `illustration_taps` (TP1) via `ensure_illustrator_tables`; `tap_piece` (TP2, IS9);
  stale-tap deletion (TP3); KG.3 deletes taps; command `illustration_tap_piece`, `IllustrationCardDto.piece_tap?`,
  TS `illustrationTapPiece`; `illustrationsCache.ts` (DS1–DS3); `PlacePoints.tsx` line list (PP1–PP4);
  `DimensionStage.tsx` / `SendBackPopover.tsx` tap (TP4).

## Tests → criterion rows

| Row | Test |
|---|---|
| IC4·C1(a)–(e) | `crates/illustrate/src/choose.rs` `ic4_c1a_table_inside_frame`, `ic4_c1b_center_breaks_full_share_tie`, `ic4_c1c_tie_band`, `ic4_c1d_outside_never_wins`, `ic4_c1e_whole_photo_center` |
| IC4·C2(a)–(d) | `choose.rs` `ic4_c2a_tap_ignores_frame`, `ic4_c2b_nearest_between`, `ic4_c2c_ties_area_then_index`, `ic4_c2d_edge_and_none` |
| IC4·C3(a)–(d) | `crates/core/src/mechanisms/composition.rs` `ic4_source_box_tests::{ic4_c3a_normal, ic4_c3b_turns, ic4_c3c_flip, ic4_c3d_straighten_and_clamp}` |
| IC4·C4(a) | `crates/illustrate/tests/engine/id1_clearing.rs` `id1_c2a_fake_cutout` (re-derived) |
| IC4·C4(b) | `crates/illustrate/tests/engine/ic4_piece.rs` `ic4_c4b_fake_instances_frame_and_empty_frame` |
| IC4·C4(c) | `ic4_piece.rs` `ic4_c4c_vision_scaled_mask`; `id1_clearing.rs` `id1_c2b_vision_cutout` (re-derived) — real Apple Vision, green on this Mac |
| IC4·C4(d) | `ic4_piece.rs` `ic4_c4d_vision_empty_corner` (real Vision, green) |
| IC4·C4(e) | `ic4_piece.rs` `ic4_c4e_nothing_in_frame_text` |
| IC4·C5(a)–(d) | `crates/testkit/tests/suite/illustrator/ic4_piece.rs` `ic4_c5a_framed_wide_shot_keeps_the_table`, `ic4_c5b_no_framing_keeps_the_object_nearest_the_centre`, `ic4_c5c_framing_around_nothing_draws_the_whole_photo`, `ic4_c5d_a_new_framing_is_cut_again` |
| IC4·C6(a)–(c) | suite `ic4_piece.rs` `ic4_c6a_tap_on_the_stool_redraws_from_it`, `ic4_c6b_a_note_goes_with_the_tap`, `ic4_c6c_refusals_and_clamping` |
| IC4·C7(a)–(c) | suite `ic4_piece.rs` `ic4_c7a_a_later_redraw_keeps_the_tapped_object`, `ic4_c7b_a_new_framing_forgets_the_tap`, `ic4_c7c_a_tap_belongs_to_its_photo` |
| IC4·C8(a) | suite `ic4_piece.rs` `ic4_c8a_the_taps_table_on_new_reopened_and_older_data`; `p01_storage_identity.rs` table list gains `illustration_taps` |
| IC4·C8(b) | suite `ic4_piece.rs` `ic4_c8b_taps_go_with_the_session_and_the_item` |
| IC4·C8(c) | `apps/desktop/src-tauri/src/lib.rs` `ic4_c8c_tap_piece_without_engine_and_bindings` (+ `export_bindings`; typecheck) |
| IC4·C9(a)–(b) | suite `ic4_piece.rs` `ic4_c9a_the_list_logs_its_cards_and_time`, `ic4_c9b_a_session_without_a_guide_logs_no_cards` |
| IC4·C10(a)–(d) | `apps/desktop/src/features/workspace/__tests__/ic4_drawings_with_session.test.tsx` `ic4_c10a…`–`ic4_c10d…` (C10(a) checked to fail with the open-step read disabled) |
| IC4·C11(a)–(d) | `__tests__/ic4_place_points.test.tsx` `ic4_c11a…`–`ic4_c11d…`; re-derived `id3_place_send_keep.test.tsx` `id3_c23a…` (list assertion) and `id3_c25a_two_unplaced_lines_are_picked_by_name_and_done_sends_both` (was `…_stepped_through_…`) |
| IC4·C12(a)–(d) | `__tests__/ic4_tap_piece.test.tsx` `ic4_c12a…`–`ic4_c12d…` |

## Assumptions

- A tap is stored even when a run of that photo is already queued or running. The queue then refuses a second run,
  the same no-op Send back gets. The tap is used by the photo's next run.
- "Tap the piece" is offered on Photo for any card with a drawing that is not removed and not being drawn. This is
  where the engine allows `tap_piece` (IS9), and it also covers `needs_points`.
- The cut-out identity's `framing` is the composition's stored revision (0 for a photo never framed). The tap's
  `composition_rev` is the same revision, so any framing save invalidates the tap.
- The large view's tap mode has a **Cancel** next to **Redraw from this piece**, and Esc leaves tap mode first.
  The marker is a small dot.
- The read at open lives in `WorkspacePage` (delegated). The cache shares a read already in flight, so the open and
  the strip make one call. A later `illustrations_changed` or an action always reads again, and the newest answer
  wins.
- DS5 measurement (debug build, IC2-shaped fixture): median 0.45 ms / 1.18 ms with three delivered drawings, slowest
  1.48 ms. That is well under 30 ms, so the double template-view computation was **not** changed. Numbers are in the
  plan's Review log.

## Deviations

- **The tap in the cut-out identity is in millionths** (`"tap": [100000, 800000]`), not `[0.1, 0.8]`. The research
  fingerprint refuses floats in a unit identity (`FloatInIdentity`). With floats, every tapped run failed at its
  first unit and stayed `running` (job error `provider`). `IC4·C6(a)` found this. It is the same tap, as integers.
- **U1 corrections to the Codex checkpoint `05175bca`** (in `ac978172`):
  1. Vision's instance loop stopped only at `usize::MAX`, but `NSIndexSet` answers `NSNotFound` (`NSIntegerMax`). So
     C4(c)/(d) aborted with "Rust cannot catch foreign exceptions". The pre-U1 code passes on this Mac, so this was a
     real bug, not the sandbox.
  2. `refine` had been switched to the soft mask. It now gets the hard mask again, as before U1.
  3. The test inputs for C1(c), C1(d) and C2(b) were changed to match the rows.
- **Files outside the units' lists:**
  - `crates/research/src/illustrator/trigger.rs` (`queue_illustrate_with`: the tap and its run in one transaction).
  - `crates/infra/src/sqlite/session_delete.rs` (where KG.3's SQL actually lives; `core/services/storage/session_delete.rs` needed no change).
  - `apps/desktop/src/test/setup.ts` (forgets the drawings cache between tests, as it does the view cache).
  - `docs/guide/04_change_impact.md`, `02_architecture.md` (named in §Guide files).
- `IllustrationCardDto.piece_tap` is serialised only when present (`piece_tap?: PointDto`), so existing card fixtures
  in the `id2`/`id3`/`ic1` tests compile unchanged. Specta writes the command's `f64` arguments as `number | null`,
  as it does for the existing `searchWebPlace`.
- The suite fixture scripts the check answer for `check:2` too. A run that keeps the stool fails the backstop against
  the table drawing and makes a second attempt.
- No `id2_*`/`ic2_*` test needed re-deriving for U2 (none sets a framing that misses its `FakeCutout` mask).

## Files changed

Write perimeter (all committed in the checkpoints below):
- Engine: `crates/illustrate/src/{choose.rs (new), cutout.rs, vision.rs, error.rs, cli.rs, lib.rs}`, `crates/illustrate/tests/engine/{ic4_piece.rs (new), id1_clearing.rs, main.rs}`
- Core: `crates/core/src/mechanisms/composition.rs`
- Infra: `crates/infra/src/sqlite/{ensure.rs, session_delete.rs}`
- Research: `crates/research/src/{store.rs, api_impl.rs}`, `crates/research/src/illustrator/{run.rs, actions.rs, api.rs, trigger.rs}`, `crates/research/tests/engine/harness.rs`
- Testkit: `crates/testkit/src/test_app.rs`, `crates/testkit/tests/suite/illustrator/{ic4_piece.rs (new), mod.rs}`, `crates/testkit/tests/suite/p01_storage_identity.rs`
- Desktop: `apps/desktop/src-tauri/src/{commands/illustrations.rs, lib.rs}`, `apps/desktop/src/services/{illustrations.ts, bindings.ts (generated)}`
- Frontend: `apps/desktop/src/features/workspace/{illustrationsCache.ts (new), useIllustrations.ts, WorkspacePage.tsx, DimensionsStrip.tsx, DimensionCard.tsx, DimensionStage.tsx, PlacePoints.tsx, SendBackPopover.tsx, workspace.css}`, `apps/desktop/src/test/setup.ts`
- Frontend tests: `apps/desktop/src/features/workspace/__tests__/{ic4_drawings_with_session, ic4_place_points, ic4_tap_piece}.test.tsx (new)`, `id3_place_send_keep.test.tsx` (two rows re-derived)
- Docs: `docs/guide/{02_architecture.md, 04_change_impact.md, 05_working.md}`, `docs/implementation/plans/IC4_piece_and_points.md` (Tracker line, Review log), this handoff.

No archgraph or other tool-recorded state. No mutation-probe files (flow.md: no mutation regime).

## Checkpoint SHA

1. `05175bca` — U1 (Codex)
2. `ac978172` — U1 corrections
3. `45668bee` — U2
4. `425ea4a1` — U3
5. The record commit carrying this handoff and the plan's Tracker / Review log (the commit after `425ea4a1`).

## Stamp

| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ok (the usual chunk-size warning) |
| `cargo test --workspace` | 3663 passed, 0 failed (suite program 2167 passed) |
| `cargo clippy --workspace --all-targets -- -D warnings` | ok |
| `cargo fmt --all -- --check` | ok |
| `cd apps/desktop && npm run typecheck` | ok |
| `npm test` | 1811 passed, 1 failed: `p33_split_grid.test.tsx` C4(d), the known full-suite flake (backlog rows P33 / P35→P33 / P41→P33 / P45); the file alone 6/6 green, and it passed in an earlier full workspace-folder run on the same tree |

Apple Vision rows (`IC4·C4(c)`, `(d)`, `id1_c2b`) ran for real on this Mac and are green.

## Manual try-out

On the work Mac with the signed build (a drawing costs about $0.02 plus $0.003 for the check):
1. Open T1-051226. Its drawings appear together with the photos. Open another session and come back: the drawings
   are there at once.
2. Open the wide shot's drawing (Front) and press **Redraw**. The table is drawn, not the stool. In the research
   panel's run, step "Cut out the piece" says "kept the object inside the framing (N seen)".
3. If a drawing still shows the wrong object, open the large view and press **Photo**, then **Tap the piece**. Tap the
   table and press **Redraw from this piece**. Or use **Send back**: type a note, then press "Tap the piece on the
   photo". The drawing is redrawn from the table, and today's corrections count goes up by one. Redraw again: it still
   draws the table (the marker shows on Photo). Change the photo's framing: the tap is forgotten and the framing
   decides again.
4. **Place points**: the bar lists every dimension of the view by name ("Height · not placed" when it has no line
   yet). Pick "Height", then click or drag its two ends: only Height moves. Press Done.
5. Log check: `grep illustrator.listed ~/Library/Application\ Support/com.loorenz.sessionmanager/logs/psm.*.log`
   shows one line per read, with `ms=`.
