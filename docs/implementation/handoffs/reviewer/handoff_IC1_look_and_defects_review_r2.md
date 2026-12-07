---
plan: IC1_look_and_defects
role: review
round: 2
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-07
actor: opus
---
# Re-review: IC1 look and defects, round 2 (after fix 1)

**Verdict: APPROVED_WITH_NOTES.** All five round-1 blocking findings are resolved as their corrections asked, and no
divergences were declared or needed. The perimeter is clean and every check is green. Nothing blocking remains, and
two new notes went to the phase backlog. Gate passed: the tracker read `IMPLEMENTED` with the note "codex fix 1", and
fix checkpoint `856c05d8` exists. Reviewed tree: `342ce635` (`856c05d8` plus the runner's re-review prompt), with
`git status --porcelain` clean.

**Review history.** Round 1 (`8be74d37`) settled the following: the HL snap and its C1 rows, LS in `line_svg`
including the stacked offsets, MIG, the SL service rules and the import refusal, the line editor, photo-choice
closing, the re-derived rows, and H1–H8. It also recorded 8 notes. This round is scoped to the fix's delta.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. Nothing needs the owner.

## Perimeter check
`git show --stat 856c05d8` lists 6 paths:
- `crates/illustrate/src/compose.rs`, allowed by B1-1.
- `crates/illustrate/tests/engine/ic1_look.rs`, allowed by B1-1, B2-1, B2-2 and B2-3.
- `apps/desktop/src/features/workspace/PlacePoints.tsx`, allowed by B1-2.
- `apps/desktop/src/features/workspace/__tests__/ic1_large_view.test.tsx`, allowed by B1-2.
- The fix handoff.
- The plan file, where only the tracker line and one Review log entry changed (read in the diff).

Nothing is outside the allowed files. `342ce635` adds only `prompts/reviewer/IC1_look_and_defects_review_r2.md`.

**Checks** (each run once on `342ce635`, one cargo command at a time):

| Command | Result |
|---|---|
| `cargo test -p psm-illustrate` | 71 + 2 passed. This includes all 12 `ic1_look` tests and `id1_c2b_vision_cutout` on the host. |
| `cd apps/desktop && npx vitest run src/features/workspace` | 26 files, 192 tests passed. This includes the new `ic1_c11b_place_points_arrow_nudge_keeps_large_view_and_photo`. The first invocation's summary was cut by `tail`, so it was re-run once (4 s) to read the count. |
| `npm run typecheck` | Exit 0. |
| `cargo clippy -p psm-illustrate --all-targets -- -D warnings` | Exit 0. Clippy ran for the changed crate only: the edit is inside `compose`'s body and no public signature changed. |
| `cargo fmt --all -- --check` | Exit 0. |

No testkit stem is named by the findings, so `psm-testkit` was not run. Under §4A the implementer's full-suite stamp
stands.

## Findings resolved

**B1-1 (stacked line leaves a hole in the inner line): resolved.**
- `compose` now builds the clearing boxes from `crate::layer::stacked_rows(lines)`, zipped over the same `lines`
  slice that `line_svg` receives. It applies `spec.row = row` before `layout`, which is the identical construction in
  `line_svg`. The boxes are built only when `opts.numbers` is true.
- Unplaced lines appear in both zips, so the indices stay aligned.
- Test bite, checked by reading:
  - Under the old stored-row clearing, the gap line's box would sit on the extent row at the gap's midpoint (about
    22.5 % of the width line). That is about 0.275 × L from the extent's midpoint, so part of the box falls outside the
    ±170 px exclusion for any line longer than about 240 px.
  - The cleared band (± `font` × 0.55, scaled) is taller than `near_colour`'s ±4 rows.
  - So the new compose loop in C3(a) would redden. This is the shape of the r1 probe.

**B1-2 (arrow nudge in Place points steps the photo): resolved.**
- `PlacePoints`'s window-capture `onKey` now calls `stopPropagation()` after `preventDefault()`, and only when it
  consumes the key (a focused end and a `NUDGE` key).
- The workspace keyboard (`useKeyboard.ts`, a window-bubble listener) and the other bubble listeners no longer
  receive a consumed nudge.
- `DimensionStage`'s own window-capture listener can still run, because it is on the same node and phase. It ignores
  arrows since Unit 4, so that is harmless.
- Arrows with no end focused still reach the workspace, so C10(b) is unchanged.
- The new test focuses "End 1 of Width", presses `ArrowRight`, and asserts three things: the end moved (`left:
  20.5%`), the large view is still open, and the active tile is still 1. It is the r1 probe turned into a test. That
  probe reddened on the pre-fix code (`expected 2 to be 1`). This test itself was not run against the pre-fix code.

**B2-1 (C3(a) cannot see stacking): resolved.**
- The test uses the plan's input (extent row 0 and gap row 0, extent first).
- It reads each line's `data-line-id` path `d` and asserts y = `bbox.y1 + margin + base + step × row` for rows 0 and 1.
- If stacking were ignored, the gap would be drawn at row 0 and the test would fail.
- The B1-1 compose check sits beside it.

**B2-2 (C2(c) cannot tell ticks from arrowheads, nor see the gap): resolved.**
- `path_points` asserts exactly two points per path, so a three-point arrowhead fails.
- Each `TICK` path must satisfy `|dx| = |dy|` (±0.01) and length `2·tick·√2` (±1).
- The bottom and right lines must each be two `LINE` segments on their offset axis.
- The bottom number's x must lie strictly inside the bottom gap.
- The dead `L0 0 L` assertion was removed, as r1's note asked. Two sub-clauses are still unasserted (note N2).

**B2-3 (C2(e) misses details and fixtures): resolved.**
- The test now covers all 15 fixtures. It checks:
  - the highlighted bottom line, column by column outside the gap;
  - both end boxes (± `tick` + 2, scaled), each with ≥ 6 `HIGHLIGHT` pixels;
  - the number box (±2 `font` × ±1 `font`), with ≥ 30 `HIGHLIGHT` pixels;
  - the right line, which must meet C2(a) in `LINE`;
  - zero `HIGHLIGHT` pixels when nothing is highlighted.
- The number box cannot be filled by the line: the gap for "120 cm" is about ±2.475 `font`, wider than the box. So
  the number check bites on a grey number.
- The end-box clause is literally the plan's row, but the highlighted line itself satisfies it (note N1).

**Changed seam, read adversarially.** Clearing only when numbers are on matches `line_svg`, which draws no gap
without numbers, so a line drawn with numbers off is now unbroken. Clearing repaints only pixels whose nearest
colour is `LINE`, so a highlighted line is not cleared; its gap comes from the SVG's two segments. Nothing wrong was
seen in passing.

## Triage (flow.md §5)
No round-1 blocking item remains. The items below are new observations from this round.

| Item | Class | Why |
|---|---|---|
| N1: C2(e)'s end-box measure is met by the highlighted line alone, so dark ticks on a highlighted line would pass | DROP (note) | The test implements the plan row as written. Production is right (LS.6 in `line_svg`). Changing it means more tests or a plan rewording, not a wrong outcome. |
| N2: C2(c) does not assert "through a line end" or the vertical line's anchor-in-gap | DROP (note) | Production is right (r1 probe; `line_svg` centres every gap on the label anchor). This would mean more tests. |

There are no MUST items. Both notes were appended to `docs/implementation/backlog_illustrator/IC1_look_and_defects.md`.

## Remaining findings
None blocking. The notes are N1 and N2 above (backlog).

## Lessons for the plans
- A highlight row that counts colour in a box around a line end should exclude the line's own axis, or read the
  tick's stroke at `line_svg`. Otherwise the line satisfies the tick clause.

## Closing
- **Tracker:** `APPROVED` (2026-12-07, opus re-review r2).
- **Review log:** one entry added.
- **Narrative:** `docs/implementation/narratives/IC1_look_and_defects.md`. Its "Choices made for you" describes the
  fix round's changes in plain words.
- **Carry-forward:** N1 and N2 go to the phase backlog file, as the plan names. No later phase is bound to them.

## Write perimeter (this session)
- **Written:**
  - this handoff;
  - `docs/implementation/narratives/IC1_look_and_defects.md` (new);
  - `docs/implementation/backlog_illustrator/IC1_look_and_defects.md` (2 notes appended);
  - `docs/implementation/plans/IC1_look_and_defects.md` (the Tracker line and one Review log entry).
- **Probes:** none. No file was created or edited, production or test, not even temporarily. No database or settings
  state was touched.
- **Commits:** none (the runner commits).
