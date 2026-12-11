---
plan: CR39_beside_the_part
role: implement
round: 1
state: DONE
date: 2026-12-10
actor: codex (runner slot; run on Claude Opus 5.5)
---
# Handoff — CR39_beside_the_part, implement r1

**Gate.** Intention RATIFIED; `CR38_set_view_examples` Tracker APPROVED (2026-12-10); CR39 was NOT_STARTED. Passed.
**Session note.** This fresh session found U1 (`c5dc7588`) and U2 (`7f45c220`) already checkpointed by an earlier,
interrupted run of this same prompt, and U3 partly written in the working tree. It checked that U3 work against the
plan, fixed it, finished it, and ran the closing gate once.

## What was built
- **A line can stand Beside the part.** In Settings → Dimensions → a view → a line → Fine placement, the Side control of
  an Outside, straight line now offers a third choice, **Beside the part**, next to Left/Right (or Top/Bottom). With
  it on, the card shows "Stands beside the part it measures on each piece; otherwise right." (the old side is the
  fallback). Across lines still have no Side control; Aligned lines keep their two sides only.
- **On every piece the app picks the side itself, with no AI call.** A whole-piece line (an outer-edges height or width)
  goes on the side where the piece reaches furthest: for a height, its highest point; for a width, its widest row.
  Any other line goes on the side nearer its two ends. If that spot is in the middle fifth of the piece, the line
  keeps its fallback side. The landed side is saved with the line's ends, so redraws keep it. A line that moved takes
  the first free row on its new side, after every line that did not move has kept its row.
- **The window shows where it lands.** This covers the example drawing (`lines_on_example`, `ExampleLine.side`), As
  published (`published_drawn`, now `pub`) and Try on.
- **What a switch does.** Turning Beside on or off redraws unpublished drawings with no call. It never asks the example
  call again: `side_free` compares a spec without where it is drawn. A published drawing is left alone when the
  switch is the only change, and its next redraw for another reason shows the switch. Sets can change it like any
  other line edit.
- **The setup assistant can propose it.** Its strict schema has a required `beside` field and its instruction is
  `SETUP_INSTRUCTION` (§6 v25). Only an Outside proposal keeps `beside`. Drafts store it in the new
  `dimension_line_drafts.beside` column (added at startup). Confirming a draft keeps it, except for an Across or
  Aligned line, where it is dropped rather than refused. Moving a line's ends keeps it.
- Existing lines and drawings are unchanged: a spec without `beside` is written byte for byte as before, and there is
  no `LAYOUT_VERSION` change.

## Tests → criterion rows
| Rows | Test (boundary) |
|---|---|
| C1(a)–(c) | `crates/core/src/domain/dimension_guide.rs` inline `cr39_c1a_old_specs_round_trip_without_beside`, `cr39_c1b_beside_spec`, `cr39_c1c_across_and_aligned_refused` |
| C1(d), C2(a)–(e) | `crates/research/src/illustrator/place.rs` inline `cr39_c1d_engine_reads_beside`, `cr39_c2a_height_reach`, `cr39_c2b_dead_zone_edges`, `cr39_c2c_width_widest_row`, `cr39_c2d_other_lines_from_ends`, `cr39_c2e_human_ends_and_unplaced` |
| C3(a)–(e) | `crates/illustrate/tests/engine/cr39_rows.rs` `cr39_c3a_fixed_rows_unchanged` … `cr39_c3e_parts_group_and_total` |
| C4(a)–(c), C5(a)–(c) | `crates/research/tests/engine/cr39_beside_the_part.rs` `cr39_c4a_…`, `cr39_c4b_…`, `cr39_c4c_…`, `cr39_c5a_…`, `cr39_c5b_…`, `cr39_c5c_…` |
| C6(a)–(d), C7(a)–(c) | same file `cr39_c6a_…`, `cr39_c6b_…`, `cr39_c6c_example_side_switch_without_reask_on_valid_outside_line`, `cr39_c6d_…`, `cr39_c7a_…`, `cr39_c7b_…`, `cr39_c7c_…` |
| C8(a)–(b), C9(a)–(d) | same file `cr39_c8a_…`, `cr39_c8b_…`, `cr39_c9a_…`, `cr39_c9b_…`, `cr39_c9c_…`, `cr39_c9d_…` |
| C10(a)–(e) | same file `cr39_c10a_schema_and_instruction`, `cr39_c10b_proposal_carries_beside_only_outside`, `cr39_c10c_draft_keeps_beside`, `cr39_c10d_confirmation_keeps_beside_and_across_drops_it`, `cr39_c10e_moving_the_ends_keeps_beside` |
| C11(a)–(d), C12(a)–(d) | `apps/desktop/src/features/settings/__tests__/cr39_beside_the_part.test.tsx` (8 tests, one per row) |

## Assumptions
1. The window sends `beside` on a new draft only when it is on (`NewDraftDto.beside` is optional, default false), so the
   draft payloads asserted by `va3b_c8a`, `va3b_c14a` and `va3b_c19b` are unchanged.
2. The Side control still shows for an Aligned Outside line (two sides, no Beside; C11(d)) and for every proposal (an
   Across proposal shows its two sides, as before CR39). The partial U3 work in the tree had hidden both; this session
   restored them.
3. C8(b) and C9: the example drawing is stored as a `ready` `dimension_view_examples` row over a PNG of the fixture's
   mask, with no style call (the stored-row form `va5a` uses).
4. C6(c): the va5a Leg gap line is first made Outside (side Top), because Beside on an Across line is refused
   (BE1 (b)). The test then checks three changes, each with no example call and no new run: Beside on, Beside off,
   and a fixed side change Top → Bottom (row 5, free). This session added the third step so the row's "fixed side
   change" input is covered.
5. C12(c) renders the Views page directly on the set's view (`viewId 6`, `setId 7`), as `va3b_c18b` does, rather than
   choosing the set through Settings.
6. C10(d): the second (Across) line measures Floor clearance, which the test adds to the guide, because a view holds only
   one line per measurement.

## Deviations
- `guide_draft_put` / `guide_draft_get` live in `crates/infra/src/sqlite/guide.rs` (`DRAFT_JSON`, `draft_put`), not
  `store.rs`; the change is there.
- `crates/research/tests/engine/va4a_setup_call.rs`: `answer`, `fixture`, `run` and `LEG` are made `pub(crate)` for
  C10 (visibility only, no assertion changed), besides the declared `beside: false` literal.
- Declared literal additions as the plan lists: the `GuideLineSpec` / `LineSpec` / `NewDraft` literals in the engine
  and research tests and `ic2_sets.rs` (U1), `apps/desktop/src-tauri/src/lib.rs` `va3a_command_tests`,
  `cr38_set_view_examples.rs`, `va4a_setup_call.rs`, `va3a_drafts.rs`, `va3b_fixture.tsx` `draft()`, and
  `p01_storage_identity.rs`'s exact column list of `dimension_line_drafts` (gains `beside`). No other existing
  assertion was changed.

## Files changed (declared write perimeter)
U1 (`c5dc7588`): `crates/core/src/domain/dimension_guide.rs`, `crates/illustrate/src/{layer.rs, lines.rs}`,
`crates/illustrate/tests/engine/{cr39_rows.rs (new), main.rs, cr35_frame.rs, cr36_lines.rs, ic1_look.rs, id1_lines.rs,
id1_render.rs, va3a_lines.rs}`, `crates/research/src/illustrator/{place.rs, setup.rs}`,
`crates/research/tests/engine/{cr39_beside_the_part.rs (new), main.rs}`, `crates/testkit/tests/suite/illustrator/ic2_sets.rs`.
U2 (`7f45c220`): `crates/research/src/illustrator/{actions.rs, place.rs, setup.rs, trigger.rs}`,
`crates/research/tests/engine/cr39_beside_the_part.rs`.
U3 (`98ba5e6e`): `apps/desktop/src-tauri/src/{commands/view_setup.rs, lib.rs}`, `apps/desktop/src/services/bindings.ts`
(generated), `apps/desktop/src/features/settings/dimensions/{LineCard.tsx, ViewsPage.tsx, lineModel.ts, words.ts}`,
`apps/desktop/src/features/settings/__tests__/{cr39_beside_the_part.test.tsx (new), va3b_fixture.tsx}`,
`crates/core/src/{domain,services}/dimension_guide.rs`, `crates/infra/src/sqlite/{ensure.rs, guide.rs}`,
`crates/research/src/illustrator/setup.rs`, `crates/research/tests/engine/{cr39_beside_the_part.rs, cr38_set_view_examples.rs,
va4a_setup_call.rs}`, `crates/testkit/tests/suite/{illustrator/va3a_drafts.rs, p01_storage_identity.rs}`,
`docs/guide/{02_architecture.md, 03_rules_and_principles.md, 04_change_impact.md}`.
Closing commit: `crates/research/tests/engine/cr39_beside_the_part.rs` (C6(c)'s third step; clippy `len_zero`),
`crates/illustrate/tests/engine/cr39_rows.rs` (clippy `unused_mut`), `crates/research/src/illustrator/setup.rs` (rustfmt
layout of the setup call once its instruction became a constant),
`docs/implementation/plans/CR39_beside_the_part.md` (Tracker line, Review log), this handoff.
Schema: one ensure-step column `dimension_line_drafts.beside INTEGER NOT NULL DEFAULT 0`. No archgraph state.
No mutation-probe files (flow.md: no mutation regime). Task 0 coverage map: the table above.

## Checkpoint SHA
U1 `c5dc7588` · U2 `7f45c220` · U3 `98ba5e6e` · closing: the `CHECKPOINT (not approved): CR39 closing gate …` commit that contains this handoff (SHA in the final message)

## Stamp
Run once, one command after the other (2026-12-10):
- `cd apps/desktop && npm run build`: ok.
- `cargo test --workspace --no-fail-fast`: **exit 0, 4,122 passed, 0 failed** (17:19–17:30, one command). The three
  known Vision cut-out tests (`ic4_c4c`, `ic4_c4d`, `id1_c2b`) passed on this Mac.
- `cargo clippy --workspace --all-targets -- -D warnings`: first run red on two lints in CR39 test files from U1
  (`cr39_rows.rs` `unused_mut`, `cr39_beside_the_part.rs` `len_zero`). Both fixed; re-run **exit 0**.
- `cargo fmt --all -- --check`: first run red on `setup.rs` (the setup call fits rustfmt's width now that its
  instruction is a constant). Formatted; re-run **exit 0**.
- Re-run after the fixes, failing/touched files only: `cargo test -p psm-illustrate --test engine -- cr39_` 5 ok;
  `cargo test -p psm-research --test engine -- cr39_` 24 ok (including the strengthened `cr39_c6c`).
- `cd apps/desktop && npm run typecheck`: exit 0.
- `npm test`: 2,096 / 2,097 passed. The 1 failure is `src/features/workspace/__tests__/p33_split_grid.test.tsx` C4(d), a
  known intermittent failure under full-suite load (guide `04_change_impact.md` §Fragile spots; backlog P35/P37/P45/P70)
  in a file this phase does not touch. Re-run alone twice: 7/7 passed both times. Pre-existing, not fixed.
- Unit test commands (during the units): U3's `cr39_ va4a_ va3a_` engine 86 ok, `psm-core --lib` 295 ok,
  `p01_storage_identity:: cr32_query_plans::` ok (after the declared `beside` column), `psm-desktop --lib`
  view_setup / export_bindings / va3a_command_tests 6 ok, `vitest src/features/settings` 62 files, 398 ok.

## Manual try-out
On the work Mac, on the seating benches:
1. Settings → Dimensions → Seating Benches → the front view → select the Height line → **Fine placement** → Side:
   choose **Beside the part**. The hint reads "Stands beside the part it measures on each piece; otherwise right." The
   example drawing shows the height beside the cabinet.
2. **Try on recent pieces**: a bench with its cabinet on the left has the height on the left; one with its cabinet on the
   right has it on the right. **As published** shows the same.
3. Open an unpublished bench session: its drawing now has the height beside the cabinet. Settings → AI spending shows
   no new illustrator cost.
4. Open a published bench session: its drawing is as it was.
5. Draw a new line on a view and ask the assistant, naming "the cabinet's height": the proposal's Side reads Beside the
   part.
6. Switch the Height back to Right: unpublished drawings go back to the right side, at no cost.

⚠ OWNER DECISIONS REQUIRED (0): none.
