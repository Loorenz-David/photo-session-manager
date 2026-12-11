---
plan: VA5b_try_on_pieces
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-10
actor: opus
---
# Review — VA5b_try_on_pieces, round 1

**Gate:** the tracker read `IMPLEMENTED`, and checkpoints `eb62b14f` (U1) and `1f712c18` (closing) are in `git log`.
Passed. First review of this phase. Process authority: `docs/process/flow.md` (no mutation probes, blocking only for
B1–B4).

## Verified correct
- **Perimeter:** `git show --stat eb62b14f` lists the 14 declared code, test and guide paths. `1f712c18` adds the
  implementer handoff and the plan (Tracker line, Review log). Nothing is missing and nothing extra. The paths beyond
  the unit's file list are disclosed (deviations 2–3). They come from the plan's own "Carried from VA5a review" items
  and from the panel's styles.
- **Checks (plan Review mode, run once):** `cd apps/desktop && npx vitest run src/features/settings
  src/components/settings-kit` gave 65 files / 432 tests passed. `npm run typecheck` is clean.
  `git diff --stat eb62b14f HEAD -- crates apps` is empty, so the implementer's stamp stands on this exact code tree:
  Rust 3636 / 0 over three `--no-fail-fast` commands with each program's count listed, clippy, fmt, `npm run build`,
  `npm test` 288 / 2081. The worktree was clean at review start.
- **C1(a), C1(b):** `ViewsPage`'s header `QuietButton` toggles between `Try on recent pieces` and `← Back to the
  drawing`. While open, `TryOnPanel` takes the stage's place (`ViewCanvas` is not rendered). The pick comes from
  `reads.viewTryCandidates(view, set)`. The checkbox cards show the drawing, the SKU and the name (no name line when
  the name is empty). `Try on <n> drawings` is disabled at 0, and the cost note sits beside it. An empty answer shows
  the lead sentence and no primary button. The tests assert the exact texts, the order of the SKUs and names, the
  disabled state, and that the canvas is gone.
- **C2(a):** `run` passes the ticked ids, in candidate order, to the page's `tryOn`. That calls
  `viewTryOn(view, set, ids)` in the page's turn queue and then `clear()` (paid, UD.5). The panel has exactly one
  `PrimaryButton`. The test asserts the call `(3, null, [71, 72])` once, one primary, and two cards. **The declared
  deviation is not B1:**
  - VA-D15 asks for "results in a grid" where "clicking a line that landed wrong marks it". It does not ask for the
    render.
  - TO.2's `lines[].a/b` are shares of the piece's drawing, while `path` is the framed render. A hit layer is exact
    only over the drawing.
  - The render is shown by "As published", and the test asserts both pictures.
- **C3(a), C3(b):**
  - A mark is `{illustrationId, lineId, at}`. Clicking toggles it per piece and line, sets `data-marked="true"` (red),
    and adds the row `<line> landed wrong on <name, else SKU>` with `Fix on the example`.
  - The panel stays mounted under `key={scopeKey}` (item type | set | view) and returns `null` while closed. Its state
    therefore survives "Back" and is dropped when the page unmounts or the scope changes, which matches TO.3.
  - The test checks a mark and an unmark, and that results and the mark are kept after Back and gone after an
    unmount and remount.
- **C4(a):**
  - `fixOnExample` closes the panel, selects the line, and runs one `change`. That change looks up the stored line,
    calls `viewSetupFix(view, set, dimension_id, illustration_id, at)`, writes the answered draft into
    `qk.viewDrafts`, selects it, and answers `'clear'`.
  - `at` is the click point as a share of the SVG's box, rounded to 4 places. Once the drawing has loaded, the box has
    its aspect, so `at` is a share of the drawing.
  - The test clicks at (336, 317.2) on the 800 × 520 stub, which is (0.42, 0.61) exactly. It asserts the exact call
    once, the selected row "Leg gap", and Undo going from enabled to disabled. A wrong point, id, dimension or a
    stack left as it was would each fail it.
- **C5(a)–(c):**
  - The header action is disabled while `off !== null`, with `assistantOff(off)` as its title. "Back" is never
    disabled.
  - A rejected run goes through `refusalWords`: `invalid_value: day_limit` → "Assistant is off · today's spending
    limit is reached". The ticks stay and no result is set. The test also checks that the code is never shown.
  - Esc checks `trying` before the armed measurement and the selection, and the Assistant's `layer` includes `trying`.
- **Carried from VA5a:**
  - (1) `refusalWords` covers the four AV codes, bare or after `invalid_value:`, and passes any other text through.
    `LineCard` words an `unplaced` reason that is an AV code. The test covers four cases.
  - (2) `redraw_lines` builds `unanswered` from `!changed_examples.is_empty()` instead of "any example line without
    a spot". A line with no old snapshot row still counts as changed, so a new line is still asked. By reading, the
    old expression queues a `place` run in the carried-2 fixture (the not-found line has no spot), so the
    `(runs, calls)` equality discriminates.
  - (3) `try_on` names a line with `place::dimension_name` / `sum_name` over the fields' labels. The old fallback
    returned `attribute_key`, so the `"Leg gap"` assertion discriminates.
- **Review-mode reads:**
  - The cost note is beside the only button that starts the paid run.
  - `TryOnPanel` imports only types from `services/viewSetup`. Its only side effects are `onRun` (`viewTryOn`, which
    writes nothing to a piece, TO.2) and `onFix` (the page's `viewSetupFix`).
  - LY at 924 px: the main column is 442 px; minus `.sk-views-main`'s 32 px padding and `.sk-try`'s 4 px that leaves
    406 px, and `repeat(auto-fill, minmax(340px, 1fr))` gives one column. The pick cards and mark rows wrap with
    `min-width: 0`. One edge case is a note (N2).
- **Over-engineering test:** the tests assert outcomes at `<ViewsPage>` with the services mocked. They use the suite's
  usual kit class selectors (`.sk-primary-button`, `.sk-line-hit`), as VA3b and VA4b do. No call counts of internals
  and no private helpers.
- **H1–H8:** no external write (H1). No RAW touched (H2). No new pixel work: `try_on`'s render was VA5a's (H3). No core
  module or table change, and no Tauri dependency in the changed Rust, which sits in the `psm-research` service (H7,
  H8). No secret and no live service in tests.
- **Assumptions (1–9):** none contradicts 08E VA-D15 / VA-D17 / VA-D18, TO.1–TO.3 or SC.5. SC.5 leaves the frame of
  `at` open, and the drawing's frame is the one TO.2's ends use. The narrative states each one and the C2(a) choice in
  plain words.
- **Guide (flow §7A):** `01_product.md` (Dimensions row), `02_architecture.md` (Views page › Try on, the carried backend
  rules) and `03_rules_and_principles.md` (XC.4) are current for the changed area.

## Findings
None blocking (B1–B4). Verdict `APPROVED_WITH_NOTES`.

## Notes written to backlog
Four, in `docs/implementation/backlog_settings/VA5b_try_on_pieces.md`, with a pointer line in
`docs/implementation/backlog.md`.

| Id | Note | Destination |
|---|---|---|
| N1 | Esc does nothing while a Try on tick box has focus (`inField` counts checkboxes as fields; VA-D18) | the next touch of `ViewsPage.tsx` |
| N2 | A line's name near a result's right edge can make `.sk-try` scroll sideways (absolute `nowrap` label, no clip; LY) | the next touch of `kit.css`; the owner's try-out step 9 |
| N3 | `redraw_lines` words a waiting example line with the field key (`Show where "ill.leg_gap" goes`); from the implementer's observation | the next touch of `actions.rs` |
| N4 | Plan lesson: a row with click targets on a picture must name the frame of the coordinates (C2(a) mixed the render and the drawing) | planner |

## Lessons for the plans
- N4. Also: the plan said "Not here: a Rust change" while its own carried items 2–3 were Rust fixes. A plan with
  carried backend items should list their files and drop that sentence.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Write perimeter
- `docs/implementation/plans/VA5b_try_on_pieces.md`: Tracker line, Review log entry "Review r1".
- `docs/implementation/narratives/VA5b_try_on_pieces.md`: the planning draft replaced by the approval narrative.
- `docs/implementation/backlog_settings/VA5b_try_on_pieces.md` (new).
- `docs/implementation/backlog.md`: one pointer line appended.
- This handoff.
No production or test file touched; no probes; no commit (the runner commits).
