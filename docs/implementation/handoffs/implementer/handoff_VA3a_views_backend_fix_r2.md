---
plan: VA3a_views_backend
role: fix
round: 2
state: DONE
date: 2026-12-09
actor: claude opus
---
# VA3a — The Views backend — fix 1 (round 2)

Gate: the plan's Tracker line read `CHANGES_REQUESTED` (review r1). Passed. Task list: review r1's four blocking
findings, all routed `production`.

## Finding → what changed → files

**F1 (B1, DR.4): a drawn line on a side that already has one could not be confirmed.**
`DimensionGuideService::draft_confirm` now sets the row of an Outside line before the place guard. A new line (no
`line_id`) takes `next_free_row` of its side among the view's effective lines (Original or set, from `draft_guide`).
A revision keeps its line's row when that line was Outside on the same side. Otherwise (a side or placement change) it
takes the next free row, with the revised line itself excluded. The `LinePlaceTaken` guard stays.
Test: `va3a_c18a_…` gains Width confirmed on the bottom, then a drawn sum Width + Height (row 1, exact spec) and a
drawn Depth (row 2, exact spec). It also checks that a revision of Depth with moved ends keeps row 2.
Files: `crates/core/src/services/dimension_guide.rs`, `crates/testkit/tests/suite/illustrator/va3a_drafts.rs`.

**F2 (B1, SV.2): As published numbers were not the piece's label code.**
`setup.rs` `published` no longer formats `"{} cm"` or re-parses strings. Each line kind uses the piece's code:
- **Single line:** `place::label_for(value, lengths[key])`.
- **Parts line:** `place::cm_text` for each `entries_cm` entry.
- **Sum:** `place::sum_value(…)` followed by `cm_text`.

Lengths come from `place::unit_lengths` of the guide's fields, not a hardcoded unit list. A line with no number to
show uses the line's name. That covers a missing sample, a sum member without one and an unknown unit.
Test: `va3a_c16b_…` gains Width `30.7` + Extensions `["16.9"]`. The sum's label is exactly `47.6 cm` (the old code
gave `47.599999999999994 cm`) and the part reads `16.9 cm`.
Files: `crates/research/src/illustrator/setup.rs`, `crates/research/tests/engine/va3a_setup_reads.rs`.

**F3 (B1, EX.4): a failed example's reason was a debug dump.**
A new `style_refusal(outcome)` maps outcomes as `run.rs` `refused` does, but has no run side effect:
| Outcome | Stored reason |
|---|---|
| NotDetermined | its text |
| RunFailed | its text without `style failed: ` |
| HoldOffline | `offline` |
| SkipToDecide / EndAtCap | `cost limit` |
| any other answer | `the answer could not be read` |

A new `reason_text(error)` stores an `InvalidData` / `InvalidValue` error's message without its code. Other errors
keep their `Display`.
Test: `va3a_c7d_…` asserts `reason == Some("rate limited")` (was `contains`).
Files: `crates/research/src/illustrator/setup.rs`, `crates/research/tests/engine/va3a_example.rs`.

**F4 (B2, C7(b)): the test could not fail on the long-edge bound.**
`with_photo()` now delegates to a new `with_photo_of(RgbImage)`. C7(b) builds its example photo at run time by
scaling the fixture to 2048 × 1536. It asserts the sent image is exactly 1536 × 1152 and that every pixel is grey.
Files: `crates/research/tests/engine/va3a_example.rs`.

## Divergences
None. Each correction was applied as written. Two judgment calls are recorded under **Assumptions** in the plan's
Review log:
- As published shows the line's name for an unknown unit too. A piece draws that line without a number, but
  `published_labels` gives each drawn line a label, and SV.2 names the name as the fallback.
- F1's revision assertion uses a single line, because a sum revision gets a new slot (a new line id) in
  `guide.rs::draft_commit`. No finding asks for that to change, so it is left as it was.

## Files changed (this cycle only)
- `crates/core/src/services/dimension_guide.rs`
- `crates/research/src/illustrator/setup.rs`
- `crates/research/tests/engine/va3a_example.rs`
- `crates/research/tests/engine/va3a_setup_reads.rs`
- `crates/testkit/tests/suite/illustrator/va3a_drafts.rs`
- `docs/implementation/plans/VA3a_views_backend.md` (Tracker line, Review log entry)
- this handoff (committed by the runner)

Probe files: none. No production or test file was edited temporarily. No guide page changed: none describes row
choice, label formatting or failure wording.

## Checkpoint SHA
`004bb321`: `CHECKPOINT (not approved): VA3a fix 1 — …`. It contains exactly the first six paths above. The tree was
clean after the commit.

## Stamp
These ran one at a time, on the tree that `004bb321` committed:
| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite -- illustrator::va3a_` | 9 passed |
| `cargo test -p psm-research --test engine -- va3a_` | 31 passed |
| `cargo fmt --all -- --check` | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo test --workspace --exclude psm-testkit` | 1 666 passed, 0 failed |
| `cargo test -p psm-testkit` | suite 2 313 passed, 0 failed |
| `cd apps/desktop && npm run typecheck` | clean |

The full workspace was split into two runs because a single command is limited to 10 minutes. Together they cover
`cargo test --workspace`, the same split as the implement round. No UI file, command signature or binding changed,
so `npm run build`, the bindings export and vitest were not re-run. Failure delta against the review's tree: none.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
