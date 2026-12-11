---
plan: CR41_lines_reach_drawings
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-11
actor: opus
---
# CR41 review r1 handoff

## Gate
Tracker read `IMPLEMENTED`; checkpoints `4d5521d6` (unit U1) and `614f2ab7` (clippy-only test fix) exist on
`feature/settings-kit`. Review ran on HEAD `803fc160` with a clean working tree.

## Verified correct
- **Perimeter.** `git diff --stat 4d5521d6^ 614f2ab7` = exactly the handoff's 12 declared paths (3 desktop, 1 infra,
  3 research, 2 testkit, 3 guide). The second checkpoint changes only the new test file.
- **Checks (Review mode, run once).** `cargo test -p psm-testkit --test suite -- illustrator::cr41_ cr32_query_plans::`
  → 28 passed. `cargo test -p psm-desktop --lib va3a_command_tests` → 9 passed. `cargo fmt --all -- --check` → clean.
  The implementer's full-suite stamp stands: its only failures are the documented Vision (`ic4_c4c`, `ic4_c4d`,
  `id1_c2b`) and `cr18_smooth_updates` sandbox groups. Clippy was re-run on the one crate the follow-up commit touched.
- **LN1 (reading check).** `commands/dimension_guide.rs` has 28 commands. The 5 reads keep `guide`, and the 23 saves
  use `guide_save`. `guide_save` calls `guide_saved` only after `op` returned `Ok`, because the `?` returns first. The
  14 Original saves pass `DimensionGuide.item_type` and the 9 set saves pass `GuideSetView.guide.item_type`. Like
  `guide`, it refuses with `research_unavailable` when there is no illustrator. `view_draft_confirm` and
  `view_line_move` call `guide_saved(&confirmed.guide.item_type)` after the save.
- **LN2/LN3.** `illustrator_guide_saved` inserts into a `BTreeSet` and never fails. `illustrator_scan` takes the set
  and `noted` under the same lock. It adds each type's sessions to the turn's `BTreeSet`, so a session is scanned once
  per turn, and those sessions get `noted_at` = now. It writes one `illustrator.guide_saved item_type=<Debug>
  sessions=<n>` line per type. Item types match exactly on both sides (`for_session` reads the guide by
  `items.item_type`).
- **LN4/LN5.** The `items_item_type` index is in `ensure_illustrator_tables`. `cr32_query_plans` passes and `ALLOWED`
  is unchanged. `actions.rs` is not in the diff (`redraw_lines`, `redraw_values`, `redraw_shape`), and `scan_session`
  and the PD1 checks are unchanged.
- **Rows → tests (each at its boundary, each fails on a wrong outcome, none coupled to internals).**
  - C1(a): WebP changed, state `to_check`, approval kept, snapshot equal to the effective lines, both log lines, and
    no call or run.
  - C1(b): exactly one type line with `sessions=2`, so the Benches item is excluded.
  - C1(c): the published world matches the restarted world on (state, approved, webp, snapshot) and on the
    call/run/`session_changes` counts.
  - C1(d): the set's effective lines reach the drawing, with no call.
  - C1(e): one type line, one redraw line, and the last save's snapshot.
  - C1(f): no notice leaves the drawing unchanged; the notice redraws it.
  - C2(a)/(b): per command, exactly `["Sideboards"]` is appended, so a command left on `guide` fails its own
    assertion.
  - C2(c): both assistant saves notify.
  - C2(d): the 5 reads and the two refused saves (`line_place_taken`, `not_found`) leave `saved` empty.
- **H1–H8.** H1: nothing is written to the shop. H4: the notice lives in memory, and after a crash the start-up full
  scan covers it. H7/H8: the commands pass only an item type, and research decides what to scan. The other
  constraints are untouched.
- **Guide (§7A).** `02_architecture.md`, `03_rules_and_principles.md` and `04_change_impact.md` describe the new
  coupling.
- **Assumptions.** None contradicts the book. The item type is read before the DTO is made (a thin command). Saved
  sessions use `noted_at` = now, as LN2 says. The Wide fixture's Extension value is a test-only detail. All three are
  reported to the owner in the narrative.

## Findings
None blocking (B1–B4 checked: no behaviour contradicts LN1–LN5, every row has a discriminating boundary test, H1–H8
hold, the Review-mode checks are green).

## Notes written to backlog
`docs/implementation/backlog_corrections/CR41_lines_reach_drawings.md`:
1. A failed per-type lookup returns early from `illustrator_scan` after the turn's `noted` and `guide_saved` were
   taken, so those notices are lost until the next event or restart. The existing first-turn lookup already works
   this way.
2. `IllustratorApi::guide_saved` has no doc comment, unlike `noted`.
3. No archgraph delta was written, because the MCP workspace saw this repo's paths as missing. The orchestrator may
   want to look at that mismatch once.

## Write perimeter of this session
- `docs/implementation/plans/CR41_lines_reach_drawings.md` (Tracker line; Review log entry appended)
- `docs/implementation/backlog_corrections/CR41_lines_reach_drawings.md` (new)
- `docs/implementation/narratives/CR41_lines_reach_drawings.md` (the planner's draft replaced with the approval
  narrative)
- this handoff
- No production code or test touched, no probes, no commits. Build products from the test runs (`target/`) only.

## Lessons for the plans
- The `settled(width)` fixture asks for a settle turn "whose log has no `illustrator.redrawn` line", but no row
  asserts that line is absent. C1(f) covers the same risk at its boundary, so nothing was lost. Next time, a fixture
  precondition that rows depend on could be stated as part of a row.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
