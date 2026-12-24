---
plan: DS2_drawn_at_settings
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-24
actor: opus
---
# Review: DS2 Drawn at in Settings, round 1

Gate: plan Tracker read `IMPLEMENTED`; checkpoint `27a5fd30` ("CHECKPOINT (not approved): DS2 drawn_at_settings
implement r1") is in `git log` on `feature/drawing-sheet`. Passed.

## Verified correct
- **Perimeter.** `git show --stat 27a5fd30` lists 14 paths. They are exactly the handoff's "Files changed": the 10 code
  and test files, 2 guide files, the plan, and the handoff. All are inside the plan's list. No Rust, bindings or stored
  state changed.
- **Checks (reviewer run, one at a time, foreground).** `npx vitest run src/features/settings`: 84 files, 502 passed.
  `npm run typecheck`: exit 0. `cargo fmt --all -- --check`: exit 0. `cargo clippy --workspace --all-targets -- -D
  warnings`: exit 0. The plan has no Review mode or Closing gate section, so the default applies. No Rust file changed,
  so the implementer's full-suite stamp stands: workspace green apart from the known camera/`ucn_settings_log` modules,
  which passed when run alone (master_plan_sheet §7 rule).
- **C1(a).** `DrawnAtRow.startOf` uses the stored Drawn at only when `sizable`, otherwise the suggestion. The test sees
  the sentence, the sides "Width × Height", Confirm enabled, and zero save calls.
- **C1(b).** Confirm calls `onSet` once with both sides, through `change` → `GuideCommands.drawnAtSet` →
  `dimension_guide_view_drawn_at_set`. The test asserts exactly `[[3, width×height]]`, and that the sentence and the
  button go after the answer.
- **C2.** On a confirmed view, `choose('sum:extensions')` saves at once. The test asserts one call with
  `["width","extensions"]` and the text "Width + Extensions × Height".
- **C3.** An empty suggested side reads "Choose…" and Confirm is disabled until the side is filled. Choosing Height
  enables Confirm, and choosing alone saves nothing (zero calls asserted).
- **C4.** `follows_original` from the read drives "Same as the Original", then "Changed in this set" with "Use the
  Original's size", which sends the set command with `null`. The test asserts the exact two set calls and that the
  Original's command is never called.
- **C5.** The `inverseOfViews` `drawn_at` case restores the Drawn at from `before`: none becomes `null`, otherwise the
  earlier sides. In a set, a view that followed the Original is cleared again (`followed` is read fresh in the change's
  turn), so it never gets the Original's sides as its own. Proven by three unit tests on the named core mechanism and
  two page tests through ⌘Z, each with exact calls and the shown state.
- **C6.** The drawer marks only a view that is on a shot, is not a detail, and is not `sizable`. The test's detail view
  is unconfirmed, so a missing detail check would fail it. The confirmed view and the view with no shot stay unmarked.
  The rows are asserted exactly.
- **C7.** The test compares the line rows and the stored lines before and after Confirm, and asserts that no line or
  draft command was called. The row's only write is `drawnAtSet`.
- **Freshness.** Every guide or set answer the page shows invalidates every `['dimensions','drawnAt',…]` key, so the
  drawer's mark follows a confirm.
- **Assumptions 1–7.** I read each one against 08D §32B. None contradicts it. Assumption 3 (exported decided in
  TypeScript) is not one of PC-1's four questions, so it is a note (below), not B1/B3.
- **H1–H8.** No external write, no file operation, no automation, no core change. H8: one predicate is duplicated in
  the UI (note 1). Nothing blocks. No live service and no secret in the fixtures.
- **Guide.** `02_architecture.md` (Settings › Views) and the `04_change_impact.md` undo row are updated and match the code.
- **Probes.** None. The mutation regime is off (flow.md §4). No file was touched or reverted, and no state was changed.

## Findings
None blocking (B1–B4: none).

## Notes written to backlog
`docs/implementation/backlog.md`, "DS2_drawn_at_settings reviewer r1":
1. "Exported" for the drawer mark is decided in TypeScript, a copy of `drawing_size::exported_views`. The two can
   differ: a container with no listed shot counts as "No shot" in TypeScript but as exported in Rust. Add `exported` to
   `dimension_guide_drawn_at`'s answer before DS6 starts requiring sizes.
2. Detail views and views without a shot show "Confirm this view's size" as if it were required.
3. The pretend Mac clears the set's "changed" mark when the set's Drawn at is cleared, but the real Mac keeps it (DS1
   note 3), so C4 cannot see that leftover mark.

Carry-forward: note 1 goes to DS6 (the measuring/illustrator gate reads exported views); notes 2 and 3 go to DS10
(cards and the link to Settings) or the orchestrator's next Settings fix, together with DS1 note 3.

## Lessons for the plans
- DS2's row C6 says "exported", but the DS1 read gives no exported flag. A plan whose UI must answer a PC-1-style
  question should check that the read it depends on carries that answer.

## Write perimeter
- `docs/implementation/handoffs/reviewer/handoff_DS2_drawn_at_settings_review_r1.md` (this file)
- `docs/implementation/narratives/DS2_drawn_at_settings.md`
- `docs/implementation/plans/DS2_drawn_at_settings.md` (Tracker line, Review log entry)
- `docs/implementation/backlog.md` (3 notes appended)

No code, no commits, no archgraph.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
