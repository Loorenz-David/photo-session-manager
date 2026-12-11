---
plan: VA3b_views_by_hand
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-10
actor: opus
---
# VA3b — The Views page by hand — review r1

**Verdict: APPROVED_WITH_NOTES.** No B1–B4 finding. The perimeter is exact and the review checks are green. All 46
rows have a test at their boundary that fails on a wrong outcome. EX.6, UD.4/UD.5, LY, KT and H1–H8 hold by reading.
Seven notes go to the backlog. Tracker → `APPROVED`. The owner narrative is rewritten from what was built.

## Gate
The plan's Tracker line read `IMPLEMENTED`. The checkpoints `e5ac0c4e` (backend), `f0e6691d` (U1), `ede191e3` (U2),
`55b286c6` (U3), `bffc57ff` (U4), `8a105640` (U5) and the close `2d5e0873` are all in `git log` on
`feature/settings-kit`. Gate passed.

## Verified correct
- **Perimeter.** `git diff --stat e5ac0c4e^ 2d5e0873` lists 63 paths. They equal the handoff's Created / Modified /
  Deleted lists. The files outside the plan's Files lists are disclosed as deviations 7–9: `lineModel.ts`, the test
  helpers, `va3b_assistant.test.tsx`, `guideUndo.test.ts`, the kit parts, the `viewSetup.ts` type exports, and the
  edits to `va1_shell`, `va2_*`, `id3_illustrator_section` and `id4_drawings_field`. The Rust edits are the plan's own
  "Carried from VA3a review". The retired test files are exactly the six declared ones, plus the two declared mock
  removals and the `va1_shell` mock that carried item 3 names (see note 2 for `va2_c11a`).
- **Checks** (Review mode, run once, one command at a time):
  `cd apps/desktop && npx vitest run src/features/settings src/components/settings-kit src/lib/query` → 65 files, 424
  passed; `npm run typecheck` → exit 0. The implementer's full gate at `8a105640` stands (build, 3985 Rust, clippy,
  fmt, typecheck, 2047 UI). After the gate only `va3b_line_card.test.tsx` changed, and the run above covers it.
- **Rows.** For each of C1(a)–C20(b) I read the production code, then the test. Every test drives
  `<SettingsPage />` or `<ViewsPage />` under `<Assistant />` against a stateful pretend Mac (`va3b_fixture.tsx`). It
  asserts the row's exact calls, their order, the texts and the resulting list or state, so a wrong outcome fails it.
  Points worth naming:
  - C7: I re-derived all 16 cases of `snap_cases.json` by hand from SN.2–SN.3 and every expected point is correct
    (run starts and ends, the first and last opaque rows, the underside of the top and of the stretcher, the floor,
    a tie going to the smaller value, a point exactly at the radius, ⌥). VA4a's Rust test can trust the table.
  - C10(a): the end snaps to (700 / 800, 299 / 333) and stays unsnapped with ⌥. C11(c): `viewLineMove` is called
    and no draft is made.
  - C13–C14: draft update → confirm in that order. The shop field is added first. The sum is `{sum_of: [1, 4], kind:
    'sum'}`. The revision draft carries `line_id` and OE's ends.
  - C16(a)–(c): ⌫ removes the line and ⌘Z writes the previous spec back. ⌫ in a field does nothing. The Esc order is
    menu → armed → selection, with the card open.
  - C18(b): only set commands run. C19(a)–(d): the inverses use the values from before, in reverse order, and the
    stack clears when the view changes.
  - C20(a)–(b): the old modules are gone (`import.meta.glob` is empty). Existing lines are drawn at OE's ends × 800 ×
    520, and a `spots` line is listed as "Place it on the drawing".
- **Deviations accepted.**
  - C11(b) makes three `…LineSet` calls. The parking call is needed because the Mac refuses a taken side and row
    (`line_place_taken`, `crates/core/src/error.rs`, tested in `ic1_guide.rs`). The swap and its one-step undo end in
    the rows the row asks for.
  - C10(a) uses an in-stage point; the plan's point lay outside the 800 × 520 stage.
  - C11(a) uses the kit's `data-dot`.
  - `sum_of: []` is always sent.
  - A refused Redraw shows the reason as the page's alert. This matches carried item 2 and EX.4 v4.
- **EX.6.** `viewExampleMake` is reached only through `ViewsPage.makeExample`. Its callers are New view's Create (no
  free source), `changeShot` (no example, or a failed one), and `ViewCanvas`'s Make, Try again and Redraw. Opening a
  view, choosing a set, drawing, undo and As published never call it (C4(d) asserts this on open).
- **UD.4 / UD.5.** Every write of the page goes through `change`, whose step answers an inverse or `'clear'`.
  `inverseOfViews` follows UD.4's view, line and draft rows: lines are named by key or by the sum's member keys and
  resolved when the undo runs; a line confirmed from a draft → remove + `viewDraftAdd`; a removed line → `…LineSet`,
  or `…SetRestore` in a set. The stack clears on view removal, paid actions, removing the kept drawing, leaving a
  view out of a set, and a change of item type, set or view. The extra inverses (views order, draft added or edited)
  follow VA-D3 ("⌘Z undoes the last change") and contradict nothing.
- **Kit fixes (VA1 notes 1–2).**
  - `AssistantProvider.update` compares the registration's parts, so an inline registration plus `useAssistant()`
    renders a bounded number of times (tested).
  - The Assistant leaves Esc to a field and to a page whose registration sets `layer` (tested; C16(c) passes with the
    card open).
- **LY by reading.**
  - The side panel is `clamp(290px, 26vw, 340px)`; the main column is `flex: 1; min-width: 0`.
  - `.sk-canvas-frame` is `min(100%, (100cqh − 36px) × var(--sk-canvas-aspect), var(--sk-canvas-max))`, with 1080 px
    above 1.8:1, inside the `container-type: size` stage.
  - The page header is `flex-wrap: wrap`, and the list rows keep 72 px at the end for the Assistant's circle.
  - No `overflow-x: scroll` and no fixed width above these values.
- **KT.** The only page-made control is the New view shot tile (note 1). The switch, segmented controls, menus, list,
  dialog and disclosure are kit parts. `<input type="range">` is what the plan names.
- **Carried items.** VA3a 1–5 are each done with a Rust test: the mean height of tilted ends, a refused Redraw keeps
  the `ready` row, a moved parts line keeps its part / direction / flip, As published draws a legacy Across gap at its
  height, and `rule_for` uses the set's shot. VA2 items 1, 2 and 5 are tested. VA2 item 4's CSS is removed.
  `view_line_move` now only passes on to `IllustratorApi::line_move`, which moved the rule choice out of the command
  (H8).
- **H1–H8.** No external write (H1). No pixel processing added (H3). No platform concepts in core (H7). The command
  layer is thinner (H8). No test calls OpenAI or Shopify, and no secret is touched.
- **Guide.** `01_product.md`, `02_architecture.md`, `03_rules_and_principles.md` and `04_change_impact.md` are
  updated as the plan's Guide files list, including the Snapping ↔ setup agent row.
- **Assumptions 1–10.** None contradicts 08E. They are relayed in plain words in the narrative.

## Findings
None blocking (B1–B4: none).

## Notes written to backlog
In `docs/implementation/backlog_settings/VA3b_views_by_hand.md`, the track's backlog that the plan names:
1. The New view dialog defines its own `<button className="sk-shot">` and its styles live in `kit.css` (KT.1) → a kit
   photo-choice part.
2. `va2_c11a_the_old_list_is_gone` was re-derived outside the declared retirement list. It was disclosed and is a
   direct consequence of VA-D19.
3. C6(a)'s test does not assert that the lines come back with "Drawing". They do by construction today.
4. A change dropped by an item-type switch reads "Not saved", with a Retry that cannot succeed, on a page the owner
   did not edit.
5. The "↺" restore button is named by its glyph.
6. As published still takes edits from the card and ⌫ ("editing off" in task 1 vs assumption 7) → orchestrator.
7. The drawer's Measurements count stays the Original's in a set (assumption 10).

## Carry-forward
| Note | Destination |
|---|---|
| 1, 3, 5 | VA4b (it edits the canvas, the card and the list) |
| 4, 6 | orchestrator (UD.1 wording; what "editing off" covers) |
| 2 | plan lesson (coordinator) |
| 7 | none unless the owner asks |

## Lessons for the plans
- C10(a)'s input point (720, 560) lay outside the stubbed 800 × 520 stage. A row's pointer input should be checked
  against the stub.
- C11(b) expected two `…LineSet` calls. Writing two lines onto each other's side and row needs a free row first
  (`line_place_taken`). Rows that swap places should say "ends with" rather than list calls.
- C11(a) named `data-state` for the dot; the kit's attribute is `data-dot`.
- When a milestone deletes a module that another milestone's test asserts, list that test as re-derived beside the
  retirements.

## Probe declaration
No file was edited for probing. No production code was touched. The only commands that ran were the two review checks
above, which have no side effect on the repository or on any database.

## Files written by this review
- `docs/implementation/handoffs/reviewer/handoff_VA3b_views_by_hand_review_r1.md` (this file)
- `docs/implementation/plans/VA3b_views_by_hand.md` (the Tracker line and the Review log entry only)
- `docs/implementation/narratives/VA3b_views_by_hand.md` (rewritten from the built result)
- `docs/implementation/backlog_settings/VA3b_views_by_hand.md` (new: the 7 notes)

Nothing is committed; the runner commits these files.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
