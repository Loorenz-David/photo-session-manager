---
plan: CR37_nothing_to_draw
role: implement
round: 1
state: DONE
date: 2026-12-10
actor: opus
---
# Handoff — CR37 A line with nothing to draw never blocks a drawing (implement r1)

Gate: intention RATIFIED; `CR36_lines_across_and_sums` APPROVED (2026-12-09) and `VA5b_try_on_pieces` APPROVED
(2026-12-10) on `feature/settings-kit`; CR37 was NOT_STARTED. Passed.

## What was built
**For the photographer.**
- A drawing line whose measurement has **no value** on the piece (for a sum line, any member without a value) is no
  longer asked for, drawn, or allowed to make the drawing **Needs points**. The stool's "Show where "Shelf height"
  goes" no longer happens when the stool has no shelf height: the drawing is To check and can be approved.
- When the value is typed later, the line is placed then. A rule line (extent, gap, sum) is drawn at once with no AI
  call. A named-spot or example line costs one small `place` run for that piece. If that run cannot find the line, the
  drawing asks for points and its approval is asked again. A published session gets no automatic run: the drawing
  shows Needs points with no call.
- A Needs points card whose asked line measures something **not required** has a third button, **Not on this piece**.
  It leaves that line out of this piece's drawing only, recomposes with no call, and the drawing reaches To check. The
  card (and the large view) then reads **"<name> is left out · Show it again"**. The mark is kept through Redraw, value
  changes, recomposes, Place points and a new photo of the piece. It is dropped when the guide line itself changes, and
  it stops applying if the measurement is switched to Required.
- **Show it again** puts the line back with no call: drawn from its stored ends or its rule, otherwise Needs points
  (approval asked again).
- Drawings from before that were Needs points in unpublished sessions are recomposed **once** at start with no call
  (log `reason=layout`). The ones blocked only by value-less lines become To check. Published sessions and drawings
  that were not Needs points are untouched.
- Publishing is unchanged: the shop still receives the measurement's value.

**In code.** U1 (`579988f4`): `place.rs` (`has_value`, `counts`, `counted_lines`, `asked_line`, `line_entry`,
`line_required`, `layout_outdated`, the four `not_on_piece` helpers; `compose_view(…, marked)`; `LAYOUT_VERSION = 2`),
`run.rs` (`go` asks counted lines only; `result` passes marks, writes `kept_not_on_piece`, NV5 for `place` runs),
`actions.rs` (`recomposed` with marks and field labels, `store_redrawn` writes kept marks, `redraw_lines`,
`redraw_values` NV3/NV5, `redraw_shape` NV6, the two actions), `setup.rs` (Try on: no marks), `ensure.rs`
(`illustrations.not_on_piece TEXT NOT NULL DEFAULT '{}'`). U2 (`ac909171`): `api.rs` `CardLine` and the card's
`offer_not_on_piece` / `left_out` / counted `unplaced`, `IllustratorApi::{not_on_piece, show_again}`, `api_impl.rs`, the two
Tauri commands and `CardLineDto`, bindings, `services/illustrations.ts`, `DimensionCard.tsx` (`not_on_piece` action,
`LeftOutLines`), `DimensionStage.tsx`, `workspace.css` (`.dimension-left-out`), guide files.

## Tests → criterion rows
| Row | Test |
|---|---|
| C1(a)–(c) | `crates/research/src/illustrator/place.rs` `cr37_c1a_single_line_value`, `cr37_c1b_list_and_zero`, `cr37_c1c_sum_requires_every_member` |
| C2(a)–(c) | `crates/research/tests/engine/cr37_nothing_to_draw.rs` `cr37_c2a_…`, `cr37_c2b_…`, `cr37_c2c_…` |
| C3(a)–(d) | same file `cr37_c3a_…` … `cr37_c3d_…` |
| C4(a)–(b) | `cr37_c4a_another_line_edit_asks_nothing`, `cr37_c4b_value_less_line_edit_asks_nothing` |
| C5(a)–(d) | `cr37_c5a_…` … `cr37_c5d_…` |
| C6(a)–(e) | `cr37_c6a_…` … `cr37_c6e_…` |
| C7(a)–(c) | `cr37_c7a_…`, `cr37_c7b_…`, `cr37_c7c_old_settled_drawing_not_recomposed` |
| C8(a)–(d) | `cr37_c8a_optional_unplaced_line_is_offered`, `cr37_c8b_required_unplaced_line_is_not_offered`, `cr37_c8c_left_out_line_listed`, `cr37_c8d_old_published_value_less_line_not_listed` |
| C9(a) | `lib.rs` `id2_c29c_illustrator_commands_without_the_engine_answer_research_unavailable` (two rows added) + `commands/illustrations.rs` `cr37_c9a_bindings_invoke_the_two_commands` |
| C9(b) | `commands/illustrations.rs` `cr37_c9b_card_line_wire_shape_and_absence` |
| C10(a)–(d), C11(a)–(b) | `apps/desktop/src/features/workspace/__tests__/cr37_not_on_this_piece.test.tsx` (`cr37_c10a_…` … `cr37_c11b_…`) |

Declared test additions used: `p01_storage_identity.rs` and `illustrator/id2_guide.rs` column lists gain
`not_on_piece`; `cr36_lines.rs` ~527 contract assertion; `BlockingFinish` gains the two methods; the `id2_c29c`
command table gains the two commands. No existing test was re-derived for NV5, and no vitest mock needed the new
functions.

## Assumptions
1. Example answers of a line that does not count are still used to place it in `redraw_lines` (placement unchanged,
   NV1 (e)). A changed example line's stale answer is dropped whatever its value. Only `unanswered` (the decision to
   ask) looks at counted lines (NV2 (a)). The U1 checkpoint had filtered the answers themselves; corrected in U2.
2. A `not_on_piece` text that does not parse reads as `{}`.
3. NV5 in a run's result applies when a previous row existed whose state was not `needs_points`.
4. "Show it again" is disabled while the strip is busy, like the card's other buttons.
5. Actor `opus`: this session ran on Claude Opus.

## Deviations
1. `apps/desktop/src/lib/query/readGuard.ts` is outside the perimeter. The CR30 read guard (`cr30_c14a`) requires every
   service export to be classified, so the two new functions were added to the write class.
2. `cr36_lines.rs` ~527 is written `const { assert!(place::LAYOUT_VERSION >= 1) }` (clippy `assertions_on_constants`).
3. `recomposed_with_marks` carries `#[allow(clippy::too_many_arguments)]` (as `compose_view`).
4. An earlier session of this run made the U1 checkpoint and left U2 partly written. This session checked U1 against
   NV1–NV6 (one correction, assumption 1), finished U2 and ran the closing gate.

## Files changed
Write perimeter (all three checkpoints):
- U1 `579988f4`: `crates/infra/src/sqlite/ensure.rs`, `crates/research/src/illustrator/{place.rs, run.rs, actions.rs,
  setup.rs}`, `crates/research/tests/engine/{cr37_nothing_to_draw.rs, main.rs, cr36_lines.rs}`,
  `crates/testkit/tests/suite/illustrator/id2_guide.rs`, `crates/testkit/tests/suite/p01_storage_identity.rs`.
- U2 `ac909171`: `crates/research/src/{api_impl.rs, illustrator/api.rs, illustrator/actions.rs}`,
  `crates/research/tests/engine/cr37_nothing_to_draw.rs`, `apps/desktop/src-tauri/src/{commands/illustrations.rs,
  lib.rs}`, `apps/desktop/src/services/{bindings.ts, illustrations.ts}`,
  `apps/desktop/src/features/workspace/{DimensionCard.tsx, DimensionStage.tsx, workspace.css,
  __tests__/cr37_not_on_this_piece.test.tsx}`, `docs/guide/{02_architecture.md, 03_rules_and_principles.md,
  04_change_impact.md, 05_working.md}`.
- Closing commit: `crates/research/src/illustrator/actions.rs` (clippy allow), `crates/research/tests/engine/cr36_lines.rs`
  (const assert), `apps/desktop/src/lib/query/readGuard.ts`, `docs/implementation/plans/CR37_nothing_to_draw.md`
  (tracker line, Review log), this handoff.
- Stored state: new column `illustrations.not_on_piece` (ensure step, no migration). No archgraph delta (flow.md has no
  archgraph). No mutation-probe files (mutation regime off). No tester role, so no Task 0 coverage map; the row table
  above is the coverage map.

## Checkpoint SHA
`579988f4` (U1) · `ac909171` (U2) · the closing commit `CHECKPOINT (not approved): CR37 closing gate and handoff` (the
commit that contains this file).

## Stamp
Run one after the other, in the foreground, on 2026-12-10:
- `cd apps/desktop && npm run build`: ok.
- `cargo test --no-fail-fast -p psm-core -p psm-infra -p psm-integrations -p psm-illustrate -p psm-research-tool -p psm-desktop`: 790 passed, 0 failed (2 min 08 s).
- `cargo test --no-fail-fast -p psm-research`: 963 passed, 0 failed (199 s).
- `cargo test --no-fail-fast -p psm-testkit`: 2313 passed, 0 failed (317 s). The whole workspace in 3 commands (one
  command would pass the 10-minute limit; `master_plan_settings.md` §10 v8): **4066 passed, 0 failed**. The three known
  Vision tests (`ic4_c4c`, `ic4_c4d`, `id1_c2b`) passed on this Mac.
- `cargo clippy --workspace --all-targets -- -D warnings`: two errors in U1 code (too many arguments;
  assertion on a constant). Fixed (deviations 2–3), then green. `cargo test -p psm-research --test engine cr36_` re-run:
  19 passed.
- `cargo fmt --all -- --check`: clean.
- `cd apps/desktop && npm run typecheck`: clean.
- `npm test`: 289 files, 2087 tests. 4 failed: 3 × `cr30_read_guard` (the new exports were unclassified; fixed,
  deviation 1) and `p33_split_grid` C4(d), which received "Main 6 of 6" under full load. Re-run of the two files: 22/22
  passed. `p33_split_grid` is a load flake unrelated to CR37: it does not touch the dimension strip. Earlier the same
  day, one `waitFor` timeout in `src/features/workspace` did not repeat in two re-runs.

## Manual try-out
On the work Mac, with its real data:
1. Open the app and wait a few seconds, then open the stool's session (Side Tables, "side flat"). Its drawing, which said
   Needs points for Shelf height, now reads To check with only its real lines, and can be approved. Settings → AI
   spending shows no new illustrator cost.
2. A side table with a shelf but no Shelf height typed yet: its drawing is To check without the shelf line. Type the
   shelf height: within seconds the drawing shows the line (one small AI call when placed by example), or asks for
   points if the shelf was not found.
3. A piece whose shelf height has a value but whose drawing could not find the shelf: the card shows **Place points**,
   **Not on this piece**, **Remove**. Press Not on this piece: the card says "Shelf height is left out · Show it again",
   reads To check and can be approved. Press Redraw: the line stays out.
4. Press Show it again: the card asks for the shelf's points again.
5. Settings → Dimensions → Side Tables → Measurements: switch Shelf height to Required. On a piece where it was left
   out, change a value: the drawing asks for the shelf again. A Needs points card of a required line has no Not on this
   piece.
6. Publish a session whose shelf line was left out: the shop still receives its Shelf height value.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
