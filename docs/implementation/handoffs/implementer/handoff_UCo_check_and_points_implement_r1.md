---
plan: UCo_check_and_points
role: implement
round: 1
state: DONE
date: 2026-12-17
actor: claude-opus-5.5 (pipeline-implementer)
---
# Handoff — UCo_check_and_points, implement r1

Gate: intention RATIFIED; `plans/UCm_use_another_shot.md` Tracker APPROVED; UCo NOT_STARTED → now IMPLEMENTED.

## What was built
- **A right drawing of an open piece is no longer flagged.** The size check now compares the piece, not the AI's canvas:
  the drawing's silhouette and the photo's cut-out are both filled (open spaces enclosed in the piece, such as the
  triangle between an X table's top and its crossed legs, count as the piece on both sides), and each one's fill is
  measured in its own box brought to the photo box's shape. One filling its box more than 1.5 times the other is still
  "The drawing's position or size differs from the photo". Position is unchanged. The shape check (IoU) now compares
  with the filled cut-out too, so the same right drawing is not stopped there next. The 17 December X table (T7) passes
  both and goes to the AI check.
- **Old warnings are not redone by themselves.** A drawing flagged before keeps its state, reason and drawing through
  ordinary turns; Redraw and Send back check it again under the new rule.
- **A flagged drawing with a missing line offers Place points.** Its card says both ("The drawing's position or size
  differs from the photo · Floor clearance to place"; several lines comma-separated), offers **Place points** after
  Approve/Unapprove (and Use other attempt), before Send back, and makes it the dark button in the large view. The same
  card appears in the strip, the large view and the AI review's Drawings section. Placing the points recomposes the
  drawing; the check's warning stays; approving with the line still missing stays possible.
- **The Publish window counts drawings sent with lines missing.** Its drawings line gains "· n approved with lines
  missing" (whether approved earlier by hand or by this publish) and offers **Check** then. Drawings that need points are
  not sent and not counted. Core: `PublishDrawings::lines_missing`, `PublishPreviewItem.drawings_lines_missing` (preview
  only, outside any transaction); integrations: `IllustratorPublishDrawings` reads the illustrator's cards; desktop DTO
  field + regenerated bindings.

## Tests → criterion rows
| Row | Test |
|---|---|
| UCo·C1(a)–(f) | `crates/illustrate/tests/engine/uco_fill.rs` `uco_c1a_…` … `uco_c1f_…` |
| UCo·C2(a), (d) | `ucc_centre.rs` `ucc_c7a_…`, `ucc_c7c_…` (unchanged, green) |
| UCo·C2(b) | `ucc_centre.rs` `ucc_c7b_a_larger_drawing_differs_in_fill` (re-derived §8) |
| UCo·C2(c) | `uco_fill.rs` `uco_c2c_the_same_solid_shape_at_another_size_passes` |
| UCo·C3(a), (b) | `crates/illustrate/src/mask.rs` `uco_tests::uco_c3a_…`, `uco_c3b_…` (core mechanisms) |
| UCo·C4(a), (b) | `crates/research/tests/engine/uco_check.rs` `uco_c4a_…`, `uco_c4b_one_backstop_ok_line` |
| UCo·C5(a)–(c) | `uco_check.rs` `uco_c5a_…`, `uco_c5b_redraw_…`, `uco_c5c_send_back_…` |
| UCo·C6(a)–(c) | `uco_check.rs` `uco_c6a_…`, `uco_c6b_…`, `uco_c6c_…` |
| UCo·C7(a)–(d) | `crates/testkit/tests/suite/illustrator/uco_publish.rs` `uco_c7a_…` … `uco_c7d_…` |
| UCo·C8(a)–(d) | `apps/desktop/src/features/workspace/__tests__/uco_place_points.test.tsx` `uco_c8a_…` … `uco_c8d_…` |
| UCo·C9(a)–(c) | same file `uco_c9a_…`, `uco_c9b_…` (DimensionStage), `uco_c9c_…` (FormDialog AI review) |
| UCo·C10(a)–(c) | `apps/desktop/src/features/publish/__tests__/uco_publish_line.test.tsx` `uco_c10a_…` … `uco_c10c_…` (+ `uco_c10d_lines_missing_alone_offers_check`) |

C4(a) was checked to fail with the old IoU input (the unfilled mask), then restored.

## Assumptions
- A1 The preview asks the illustrator only when the item sends at least one drawing (the count is 0 otherwise anyway).
- A2 D20 fallback (no row, as the plan says): without an illustrator `lines_missing` answers an error; core turns any error
  into an empty set with one `tracing::warn` (target `psm::publish`) and the preview answers (`lines_missing_of`).
- A3 Delegated: the illustrator reaches `IllustratorPublishDrawings` through a `OnceLock` set right after `build_research`.
- A4 Delegated: `Mask::filled` walks a queue over unset pixels from the edges, 4-connected (as `clear_white`).
- A5 A needs-check card without a reason but with missing lines says the lines alone ("Floor clearance to place").
- A6 The strip's small card has no dark button (unchanged, as for needs points); the dark Place points shows in the large
  view, where dark buttons exist (D18).
- A7 C6's check answer is an inline findings answer with one shape difference (no recorded answer has exactly one).
- A8 C7 removes Front's geometry entry with the lowest line-id key (a line with a value) and sets states by SQL as
  `cr42_publish_approves::state` does.
- A9 C5(c) "both backstops ran" = the one `stage=backstop outcome=ok` log line (logged only after both pass) plus the
  check call.
- A10 Delegated: the X-table helper is a local function in each test program (`uco_fill.rs` as a mask, `uco_check.rs` as an
  RGB drawing and a mask).
- A11 Tracker actor written as `opus` (this session is Claude Opus 5.5, as UCm recorded), not the prompt template's `codex`.

## Deviations
None. Every changed file is in the plan's perimeter. Declared re-derivations (§8, UCo):
- `ucc_centre.rs` `ucc_c7b`: old input (solid 300 × 400 vs solid 200 × 300, same centre) old `Some(Fill)` → under CP
  `None`; re-derived input (the photo block with an opening x 400–599, y 400–699 open at its bottom) → `Some(Fill)`. The
  old input is now `uco_c2c` (`None`).
- `ucc_accuracy.rs` `ucc_c12a`: old answer (crop shifted 15 %, clipped) → new answer (crop content scaled to 70 % at
  (0.27·W, 0.15·H), unclipped); assertions unchanged (stopped by `position`).
- No other test's outcome moved in the full suite; no Rust literal of `PublishPreviewItem` existed outside core.

## Files changed
U1: `crates/illustrate/src/{mask.rs, backstop.rs}`, `crates/illustrate/tests/engine/{main.rs, ucc_centre.rs, uco_fill.rs}`,
`crates/research/src/illustrator/run.rs`, `crates/research/tests/engine/{main.rs, ucc_accuracy.rs, uco_check.rs}`,
`docs/guide/{02_architecture.md, 04_change_impact.md, 05_working.md}`.
U2: `crates/core/src/{services/publish.rs, domain/publish.rs}`, `crates/integrations/src/lib.rs`,
`apps/desktop/src-tauri/src/commands/publish.rs`, `apps/desktop/src/services/bindings.ts`,
`apps/desktop/src/features/workspace/{DimensionCard.tsx, drawingWords.ts}`, `apps/desktop/src/features/publish/PublishPopover.tsx`,
`crates/research/tests/engine/uco_check.rs` (C6), `crates/testkit/tests/suite/illustrator/{mod.rs, uco_publish.rs}`,
`apps/desktop/src/features/workspace/__tests__/uco_place_points.test.tsx`,
`apps/desktop/src/features/publish/__tests__/uco_publish_line.test.tsx`, `docs/guide/{01_product.md, 02_architecture.md, 04_change_impact.md}`.
Close: `docs/implementation/plans/UCo_check_and_points.md` (Tracker line, Review log), this handoff.
No tool-recorded state (no archgraph). No mutation-probe files.

## Checkpoint SHA
- U1: `7a4a1627`
- U2: `3b2e3c29`
- Close (tracker, review log, handoff): the commit after these (subject `CHECKPOINT (not approved): UCo close …`).

## Stamp
| Command | Result |
|---|---|
| U1 unit commands (`mask::`, `uco_fill::`, `ucc_centre::`, `uco_check::`, `ucc_accuracy::`, `id2_runs::`, clippy illustrate+research, `cargo check --workspace`) | 4, 7, 6, 5, 12, 27 passed; clippy clean; check ok |
| U2 unit commands (`uco_check::`, `illustrator::uco_publish::`, `illustrator::id4_publish::`, `illustrator::cr42_publish_approves::`, bindings, 7 window files, typecheck) | 8, 4, 16, 10 passed; bindings regenerated (one field); 66/66 window; typecheck ok |
| `cd apps/desktop && npm run build` | ok |
| `cargo test --workspace --no-fail-fast` | 4931 passed, 3 failed: `ucn_settings_log` ×3 "start the isolated test process: Bad file descriptor" (process spawn under the parallel suite, same flake as UCm's gate); re-run alone 3/3 green |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | clean |
| `npm run typecheck` | ok |
| `npm test` | 2449/2450; `p33_split_grid` C4(d) failed under load (file untouched by UCo); file alone 7/7 green |

## Manual try-out
1. Start the app (`cd apps/desktop && PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev`, or your usual data folder).
   Open a session whose drawing says "The drawing's position or size differs from the photo" and has a line missing
   (for example the X-legged table T7-101226 of 17 December).
2. The card says "…differs from the photo · Floor clearance to place"; open it large: **Place points** is the dark
   button, Approve is beside it.
3. Press Place points, put the floor clearance's two points, Done: the card no longer names the line (the warning stays).
4. Press **Redraw** on that drawing (OpenAI key needed): the new drawing of the same table is no longer flagged.
5. Leave a line missing on a flagged drawing and open the Publish window: the drawings line says "· 1 approved with lines
   missing" and offers **Check**.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
