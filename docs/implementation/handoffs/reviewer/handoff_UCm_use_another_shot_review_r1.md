---
plan: UCm_use_another_shot
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-17
actor: opus (Claude Opus 5.5, pipeline-reviewer)
---
# Review — UCm_use_another_shot, round 1

**Gate.** The plan's Tracker line read `IMPLEMENTED`. The checkpoints `b9e89e35` (U1), `bbd15a10` (U2) and the close `16810a44` are in `git log`. Passed.

## Verified correct
- **Perimeter.** `git diff --stat b9e89e35^ 16810a44` lists 33 paths: U1 and U2 **Files**, the plan, the handoff and the disclosed re-derivations. Those are `crates/testkit/tests/suite/cr32_query_plans.rs` (new table classified) and the window tests `id3_strip`, `ucl_card_words`, `ucb_card_status` and `cr37_not_on_this_piece`. Each re-derivation only appends "Use another shot" to an exact button list, and one test was renamed. No assertion was loosened. No undeclared path.
- **SC.1** (`actions.rs` `illustration_shot_choose`):
  - Refuses a view not in the session's guide, and a photo for which `trigger::choice_out` is `Some`: in another session, `deleted`, or unknown.
  - Stores the choice in the `also` closure of `queue_illustrate_with`. That closure runs inside the queue transaction before the busy check, and the transaction commits on `Busy`, so a busy answer keeps the choice (C1(e)).
  - Picks `place` or `draw` with `latest_styled_drawing`, and reads neither `auto` nor publishing.
  - `IllustrationsChanged` is emitted on both paths: by `queue_illustrate_with` when queued, and explicitly when busy.
- **SC.2** (`trigger.rs` `view_sources`, `chosen_shots`): a view gets its in-force choice, else its container's photo. Every per-view reader goes through this one function: the list, the scan, delivery (`run.rs` `views_of_photo`), Draw and Redraw. The only direct `container_sources` reader is `shot_follow`, which is correct because it drops the choice. The card's `shot` stays the container's shoot number, so "Back to shot N" names the container.
- **SC.3** (`illustration_shot_follow`):
  - Refused without a stored choice.
  - When the container holds a photo, the drop and Draw's rule for that photo happen in one transaction.
  - An empty container only drops the choice and emits.
- **SC.4** (`drop_stale_choices`): runs first in every scan, logs `shot_dropped … reason=deleted|moved`, and makes the scan emit `IllustrationsChanged`. Between scans, `view_sources` and the card ignore a choice that is no longer in force (C4(c)).
- **SC.5–SC.6** (window):
  - `actionsOf` appends Use another shot in every state but `drawing`, and Back to shot N / Back to its shot while `chosen_photo_id` is set.
  - `ShotChosenLine` appears on the card and the large view.
  - `ShotPicker` reads the kept `reads.sessionView` with no copy of its own. It orders main, then condition, then unreviewed, each by `position`, never shows `deleted`, marks the card's `source_photo_id` "In use", and picks through the drawings lane (`queueAction`).
  - The open state lives in `useDimensionStage` and is found in the kept list.
- **Tests.** I read all 24 against their rows. Each one observes the row's exact outcome at the row's boundary: stored choices read from the store, new runs with photo, kind and state, log lines with every field, card fields, the DOM. Each would fail on a wrong outcome. C8(a)'s input is listed out of order, so the order it checks is the picker's own. C10 checks that the card and the large view show the same kept answer.
- **Checks (reviewer run).** All green:

  | Check | Result |
  |---|---|
  | `illustrator::ucm_shot_choice::` | 14 passed |
  | `illustrator::` | 188 passed |
  | `p01_storage_identity::` | 20 passed |
  | `cr32_query_plans::` | 22 passed |
  | `psm-desktop ucm_c6` | 1 passed |
  | `export_bindings` | 1 passed; `bindings.ts` unchanged afterwards |
  | `cargo clippy --workspace --all-targets -- -D warnings` | green |
  | `cargo fmt --all -- --check` | green |
  | 7 window files (the plan's five, plus `cr37_not_on_this_piece` and `cr30_read_guard`) | 77/77 passed |
  | `npm run typecheck` | green |

  The implementer's full-suite stamp stands. Its three `ucn_settings_log` failures are process-spawn errors in another phase's tests, and they pass when run alone.
- **Assumptions A1–A8.** None contradicts 08D §30.4 or SC. A2 (the card shows the chosen photo's open run) follows 08D §27.4–§27.5. A7 (C5 tested with Side having no row) follows VW.2 / 08D §30.2. All are reported to the owner in the narrative.
- **H1–H8.** Hold:
  - The commands are thin wrappers over `IllustratorApi`.
  - Nothing is written to an external platform, and no file is moved or deleted.
  - The table lives with the illustrator tables; no platform concept enters core.
  - The choice is an upsert keyed by (session, view), so repeating it is idempotent.
  - No live services in tests.
- **Guide.** 01, 02, 04 (appended) and 05 were updated for the new table, flow and log lines.

## Findings
None blocking (B1–B4).

## Notes written to backlog
`docs/implementation/backlog_uc_1217/UCm_use_another_shot.md`:
- **R1.** After Back to shot N, the card shows the old drawing "Out of date" rather than "Waiting · …" until the container's drawing lands. A2 covers only the chosen photo. This matches today's QS.2 behaviour for any container change. → a later illustrator phase.
- **R2.** The picker's "Photo N" numbering is by picker position, unrelated to the card's "shot N". → the owner's call, or a later UI pass.
- **R3.** UCm·C6's photo has no adjusted preview, although the row says "ready". No effect, because choose does not check readiness.

Lessons for the plans: none needed. The SC contract determined every outcome tested.

Mutation-probe declaration: none. No production file was touched (flow.md §4). Files written by this review: this handoff, the narrative `docs/implementation/narratives/UCm_use_another_shot.md`, the backlog file above, and the plan's Tracker line and Review log entry.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
