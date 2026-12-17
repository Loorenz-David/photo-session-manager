---
plan: UCo_check_and_points
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-17
actor: opus (claude-opus-5.5, pipeline-reviewer)
---
# Handoff — UCo_check_and_points, review r1

**Gate.** Tracker read `IMPLEMENTED`; checkpoints `7a4a1627` (U1), `3b2e3c29` (U2) and the close commit `a25d5870` exist
in `git log`. Passed.

## Verified correct
- **Perimeter.** `git diff --stat 7a4a1627^ 3b2e3c29` = exactly the 25 files of the plan's U1 + U2 **Files** (no extra, none
  missing; no Rust literal of `PublishPreviewItem` outside core, as the handoff says). The close commit holds only the plan
  and the implementer handoff.
- **CP.1** `Mask::filled`: unset pixels reachable from the four edges (4-connected queue) stay unset, every other pixel is
  set; `Mask::box_fill` is §4.6's formula verbatim, `None` on an empty mask. Inline tests `uco_c3a`/`uco_c3b` assert the
  plan's exact counts and values.
- **CP.2** `placement_differs` fills both inputs itself, keeps the position rule on the filled masks' offsets (bboxes equal
  the unfilled ones), takes the aspect from the photo's bbox, flags `max(fd/fp, fp/fd) > FILL_RATIO_MAX (1.5)`; `FILL_MAX`
  removed. C1(a)–(f), C2(a)–(d) each assert the exact `Option<PlacementDiff>`; (a)–(c) were `Some(Fill)` under the old rule,
  so they discriminate.
- **CP.3** `run.rs` changes only the IoU input to `mask.filled()`; order, outcomes, reasons and log values unchanged. C4(a)
  asserts calls `style:1, check:1`, `Passed`, IoU ≥ `IOU_MIN`; C4(b) exactly one `backstop outcome=ok` for the run and no
  `fill/position/differs`.
- **CP.4** no code re-checks a stored drawing; C5(a) three noted turns → no run, state/reason/drawing unchanged; C5(b) Redraw
  and C5(c) Send back produce a `Draw`/`Correct` run that passes both backstops and leaves `needs_check`.
- **CP.5** window: only the `needs_check` branch of `wordsOf`, `stateActionsOf`, `primaryOf` changed; UCl/UCm words and
  actions untouched; words exact. C6 (engine card data: findings reason + `["Seat height"]`; approve keeps `unplaced`; points
  empty it, state and reason stay), C8 (words, order, no Place points when `unplaced` is empty, Unapprove + Place points when
  approved), C9 (`onPlace` once with the card; `data-primary` on Place points in `DimensionStage`; Place points in the AI
  review's Drawings section).
- **CP.6** `lines_missing_of`: preview only, after `drawing_partition`, outside any store transaction, |sent ∩
  `lines_missing`|; absent illustrator or error → 0 with one `tracing::warn` (`psm::publish`); the confirmation never calls
  it. `IllustratorPublishDrawings` reads `IllustratorApi::list` (read-only: one research transaction plus the
  `illustrator.listed` line) through a `OnceLock` set right after `build_research`. C7 runs through the real `App` wiring
  (`TestApp::with_research`), so the `OnceLock` path is exercised; C7(d) proves the intersection with sent drawings. DTO field
  skip-if-zero with `specta` number type; `bindings.ts` diff matches the DTO. C10(a)–(c) assert the exact line and the Check
  button.
- **Re-derivations** `ucc_c7b` and `ucc_c12a` are exactly master plan §8's (old → new input, assertions unchanged).
- **Assumptions A1–A11**: none contradicts 08D §31 or D15–D21 (A1/A2 = CP.6/D20; A5 = §4.6's "toPlace alone"; A6 = D18 where
  a dark button exists). Reported to the owner in the narrative.
- **H1–H8**: preview-only read, no shop write (H1); mask arithmetic is not pixel decoding (H3); the core port speaks of
  illustration ids only (H7); no Tauri in core, command DTO thin (H8). No live services in the tests (fakes, `FakeCutout`,
  fake commerce).
- **Guide**: 01, 02, 04 (appended), 05 updated for both units.
- **Checks (reviewer run on this tree, one cargo command at a time):** `psm-illustrate --lib mask::` 4 · `psm-illustrate
  --test engine` (whole) 169 · `psm-research --test engine -- uco_check:: ucc_accuracy:: id2_runs:: cr34_parts::` 67 ·
  `psm-testkit --test suite -- illustrator::uco_publish:: illustrator::id4_publish:: illustrator::cr42_publish_approves::` 30
  · `cargo clippy --workspace --all-targets -- -D warnings` clean · `cargo fmt --all -- --check` clean · 7 window files
  (the plan's list) 66/66 · `npm run typecheck` ok. All green. The implementer's full-suite stamp (4931 passed; 3
  `ucn_settings_log` spawn flakes and `p33_split_grid` C4(d) under load, each green alone, files untouched by UCo) stands.

## Findings
None blocking (B1–B4). No should-fix.

## Notes written to backlog
`docs/implementation/backlog_uc_1217/UCo_check_and_points.md`:
- R1 `uco_c10d` has no plan row; traces to CP.6's Check button (record only).
- R2 an open space reaching the crop/canvas edge is not filled (a piece cut off by the photo frame); watch in try-out.
- R3 one illustrator card list per item in each publish preview (expected; watch Publish window open time).

## Lessons for the plans
- C10 could have named the "count alone offers Check" case as a row; the implementer added it as `uco_c10d`.

## Write perimeter (this session)
`docs/implementation/plans/UCo_check_and_points.md` (Tracker line, Review log entry),
`docs/implementation/backlog_uc_1217/UCo_check_and_points.md` (new),
`docs/implementation/narratives/UCo_check_and_points.md`, this handoff. No production or test file touched; no probes
(flow.md §4: no mutation regime); no tool-recorded state. Nothing committed (the runner commits).

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
