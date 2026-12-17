---
plan: UCl_views_never_wait
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-17
actor: opus (Claude Opus 5.5, pipeline-reviewer)
---
# Review — UCl_views_never_wait, r1

**Verdict: APPROVED_WITH_NOTES.** No blocking finding (B1–B4). Five notes went to the backlog.

## Gate
- The plan's tracker line read IMPLEMENTED.
- Checkpoints `cf740cb6` (U1) and `db459691` (U2) are in `git log`.
- The commits after `db459691` (`7d5c52a3`, `4deb215e`) touch documents only: the handoff, the plan, and the review
  prompt.

## Verified correct
- **Perimeter.** `git diff --stat cf740cb6^ db459691` lists exactly the 21 paths the handoff declares. U1 has 10, U2
  has 13, and `trigger.rs` and `mod.rs` are in both. Nothing is extra or missing.
- **Checks (reviewer run, code tree `db459691`):**
  - `cargo test -p psm-testkit --test suite illustrator::`: 174 passed.
  - `cargo test -p psm-desktop -- ucl_c6 cr41_`: 5 passed.
  - vitest `ucl_card_words`, `id3_strip`, `id2_dimensions_strip`, `ucb_card_status` and `ucd_review_drawings`: 54
    passed.
  - `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check` and `npm run typecheck`:
    green.
  - The implementer's full-suite stamp stands. It ran as three complementary slices with 0 failed, and the tree is the
    same.
- **`view_sources`** maps each view to the photo in its container (`container_sources`). Every per-view reader uses it:
  `views_of_photo`, `mark_out_of_date`, the scan, `illustrations_list_of`, Draw and Redraw. The list's old lookup
  (`template.photos` by slot `final_no`) gives the same mapping, because both are built from `session_view_at`.
- **The scan (VW.1–VW.3), checked row by row against master plan §6 VW.1's table:**
  - If the photo is not ready, or a run of it is open, the scan does nothing (P10).
  - If the photo is drawn, its views without a row get a `place` candidate, minus the views already in `placed_views`.
  - If the photo is not drawn and its latest run failed, the scan writes the VW.2 row. The latest run is the max by
    (`queued_at`, `id`).
  - The VW.2 row is `failed`, with `reason` = the run's error, no drawing, no WebP, not approved, and
    `DrawingChange::Redrawn`. It is written before the auto and publishing gates, as VW.2 says. It also logs
    `illustrator.view_failed` and emits one event.
  - Otherwise today's DI5.2/FP.2 draw rule applies unchanged. `follow`'s `!open` moved into the early `continue`, with
    the same outcome.
  - `placed_views` is recorded only on `Queued::Queued`, and only for `Place`.
  - The quiet timer, `auto` and PD1 apply to place candidates exactly as to draw candidates.
- **Noting template writes (VW.5).** All 28 callers of `announce` resolve the item type before the write and note only
  when the write succeeds:
  - `TemplateRef` covers template, container, rule and rule shot.
  - `template_create` notes its trimmed argument.
  - Comparisons resolve through `CardRef.template_id`.
  - The new `write`, `rules_write` and `comparisons_write` build the same services as `run`, `rules_run` and
    `comparisons_run`.
  - `item_type_of` maps NotFound to `None`, so a refused call notes nothing (C6 checks this).
- **VW.6.** The scan emits one `IllustrationsChanged` when the session's set of (view, preparing|ready) changed and is
  not empty. Skipping the unchanged case is the delegated choice (A4). C9 holds.
- **Window.** The `SHOT_WORDS` strings match §4.3 exactly. `preparing` and `ready` are handled in `actionsOf`'s first
  switch, so `ready` gets Draw. `pillOf` and `reviewDrawings` treat both new states as "no pill" and "not listed". No
  other window consumer switches on the card state.
- **Tests.** Each of C1–C10 asserts the row's exact outcome at its boundary and would fail on a wrong one. Judged by
  reading:
  - C4(d) would see a second P2 run without the `placed_views` guard.
  - C7 would see a queued run if a cancelled-only history were drawn.
  - C1 pins Side's drawing id and `approved`.
  - C2 pins the whole row and the three quiet turns.
  - C8(b) pins `preparing` and no runs.
  - C10 pins all five words and the action lists.
  - There are no orphan tests.
- **Deviations D1–D3** change fixtures only and keep the rows' wording. D1's reason holds: `property_rules::matches`
  needs at least one condition.
- **Re-derivations.** `id3_c17a`, ID2·C32(a) and `id2_c30a` change only by the capital W and by VW.6's event.
- **Assumptions A1–A9.** None contradicts 08D §30 or §18.
- **H1–H8 hold:**
  - No external write.
  - No pixel work.
  - The scan stays idempotent because its decisions read stored rows and runs.
  - The logic lives in research and core services. The commands only resolve the item type and pass it on.
- **Mutation probes:** none (flow.md §4). Production files touched by the reviewer: none.

## Findings
None blocking.

## Notes written to backlog
These are in `docs/implementation/backlog_uc_1217/UCl_views_never_wait.md`, section "Reviewer (r1)":
- **R1.** Every template edit now emits `GuideSaved`, which wakes the measuring tape for all sessions. It is harmless
  today; watch the template editor for lag.
- **R2.** `write`, `rules_write` and `comparisons_write` repeat the service construction of `run`, `rules_run` and
  `comparisons_run`.
- **R3.** The window words "Its shot is ready" (a view with no container) have no test. The list cannot answer `ready`
  for such a view today.
- **R4.** The closing gate's single `cargo test --workspace` takes about 10.5 minutes, over the 10-minute foreground
  limit. For the orchestrator: name the three-slice form in master plan §11.
- **R5.** C9 takes its event baseline before the preview arrives. Nothing else emits the event on that path today.

## Lessons for the plans
- P9's "a rule with no conditions" cannot match an item (`property_rules::matches`). Future plans should write "a rule
  with one condition the item meets" (implementer D1).
- The closing gate's command form: see R4.

## Write perimeter
- `docs/implementation/plans/UCl_views_never_wait.md`: the tracker line and the Review log entry.
- `docs/implementation/backlog_uc_1217/UCl_views_never_wait.md`: appended R1–R5.
- `docs/implementation/narratives/UCl_views_never_wait.md`: new.
- This handoff.

No code was touched. There is no tool-recorded state, and no captures were triggered.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
