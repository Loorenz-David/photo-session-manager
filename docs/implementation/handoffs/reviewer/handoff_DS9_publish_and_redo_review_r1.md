---
plan: DS9_publish_and_redo
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-25
actor: claude-opus (pipeline-reviewer)
---
# Review — DS9_publish_and_redo, round 1

**Gate.** Tracker read `IMPLEMENTED`; checkpoint `387a94ad` exists. Passed. Only the implement handoff and this review's prompt were
committed after it, so the reviewed code tree is `387a94ad`.

## ⚠ OWNER DECISIONS REQUIRED (0)
none

## Verified correct
- **Perimeter.** `git show --stat` gives 39 paths, the number the handoff declares; it refers to the commit instead of listing them. Paths
  outside the plan's list (with Amendments v2) are named under its Deviations.
- **Checks** (reviewer run, one cargo command at a time, no code changed):

| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite -- sheet:: illustrator:: cr32_query_plans:: publish` | 544/544 |
| `cargo test -p psm-research` | 361 + 836 + 1 passed |
| `cargo test -p psm-core -p psm-infra -p psm-integrations -p psm-desktop` | no failure (463, 34, 202, 204, and 2 others) |
| `cargo clippy --workspace --all-targets -- -D warnings`; `cargo fmt --all -- --check`; `npm run typecheck` | ok |
| `npx vitest run src/lib/query src/services` | 29/29 in 7 files |
| the camera modules, `ucn_settings_log`, `lv1_frame_channel` together | 181 passed, **1 failed** (`lv1_c16d_disconnected_focus_refused`) |
| `lv1_frame_channel::` alone, three times | 24/24 each time |

  The full suite, `npm run build` and the full `npm test` were not repeated; they rest on the implementer's stamp.
- **The `lv1` failure is not this phase's.** The test counts the lines sent to the fake camera helper and expects none more; at 1 against 0,
  the helper's own start line most likely arrived in between (cause by reading, not proven). No camera file is in the diff. Not B4; backlog note 5.

| Row | Judgement |
|---|---|
| C1 | `drawing_partition` calls `bring_up_to_date` before it reads the rows. The test runs no research turn between the change and the confirmation, and checks the frozen shas, the uploaded bytes, the piece's height in pixels (425 → 510) and the calls. |
| C2 | `exported_views` decides what is sent; `details` keeps detail views out of the count. (a) a ready detail with the exact order, (b) a not-ready one. |
| C3 | Unsized and unanswered views are `stale`, so held back. Counts and the one uploaded file are exact; (b) also asserts zero calls. |
| C4 | (a) Same rows, frozen shas and format, uploads and shop list, with the views' sizes unconfirmed. (b) Both drawings go onto the sheet with the new height. |
| C5 | Files, scale in pixels, approval, change number, no call, no run, and `total` 3 beside an unpublished session. |
| C6 | Exact status with title and need of each; files, keys and change numbers of the skipped sessions unchanged. (b) too many lines. |
| C7 | (a) A press while running and one after the end; (b) `relaunch` after one session; (c) a publish at `upload`, then done. |
| C8 | The uploaded bytes are the frozen file's although the scan replaced the drawing; the session stays changed. |

- **Order in `confirm`.** `confirmed_change_seq` is read inside the transaction, after the drawings were brought up to date, so a publish
  that recomposes does not leave the session "changed after publishing". A drawing replaced after the partition refuses the confirmation there.
- **Lock.** `composing` is taken once in `recompose` and never inside a store transaction; the runner's turn, hand actions and the publish
  all go through it.
- **`sha_in_use`.** It names every step of `PublishStep` except `done` and `cancelled`.
- **`cr32_query_plans.rs`, the exception to look at.** Justified: the read happens once per press, on the runner's thread, and must visit
  every published session by definition. The other new statement uses an index.
- **Re-derived older tests.** `ds5_files`, `ds7_after_publish`, `ds6_ready`: only the fixture changed (confirmed first, then the old files put in
  place), same expected results. `uco_publish`: the drawing's check now agrees with the state, same counts.
- **Assumptions.** None contradicts the book. The reading of A7 for published sessions is in the narrative and backlog note 1.
- **Hard constraints.** H1: nothing is sent without the confirmation, and Redo sends nothing. H2: no RAW is touched. H4: retry, second press and
  restart are covered by C7 and C8. H3, H5, H6: not affected. H7: core gains no provider word. H8: commands are thin.
  HD1, HD4: numbers by code, zero calls.
- **Guide.** `02_architecture.md` and `04_change_impact.md` match the code.

## Findings
None blocking.

## Notes written to backlog
Five, under "DS9_publish_and_redo reviewer r1": (1) a published sheet product with a new line that needs the model loses that view at the
next publish; (2) opening the confirmation can change drawings; (3) counts shown are not compared at confirmation (older than DS9);
(4) paths without a test that are not criterion rows; (5) the `lv1` test's timing race, and the known-module list.

**Owed, not a gate:** the transparency try-out on the test store (`STATUS_sheet.md`). It is step 5 of the narrative.

## Write perimeter
This file; `narratives/DS9_publish_and_redo.md`; `backlog.md` (appended); `plans/DS9_publish_and_redo.md` (Tracker line, Review log). No mutation
probes, no production or test file touched, no archgraph delta, nothing committed.
