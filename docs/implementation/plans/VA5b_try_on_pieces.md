---
phase: VA5b_try_on_pieces
title: Try on recent pieces — from the Views page header, pick recent pieces of this type that have a drawing from the view's shot, try the view's lines on them (about ½¢ per drawing), see the results in a grid, mark a line that landed wrong and fix it on the example with the setup agent told where it landed
difficulty: normal
projection: no
depends_on: [VA5a_drawing_by_example]
blocked_on: none
implementer: fable
---
# VA5b — Try on recent pieces (book `08E` VA-D15, VA-D17; §5 step 5, screen)

**Tracker:** APPROVED (2026-12-10, opus, review r1: APPROVED_WITH_NOTES. Perimeter = the declared paths of `eb62b14f` (14) and `1f712c18` (handoff, plan). Review-mode checks green: `npx vitest run src/features/settings src/components/settings-kit` 65 files / 432 tests, typecheck clean; code tree = the implementer's stamped `eb62b14f`, so its full gate (Rust 3636, clippy, fmt, `npm test` 2081) stands. All 9 rows and the 3 carried items have a test at their boundary that fails on a wrong outcome. C2(a)'s deviation (results drawn on the piece's drawing, the render behind "As published") matches VA-D15 and TO.2's frame for `a`/`b`. The cost note is beside the only paid button, and the panel calls no write command except the page's `viewSetupFix`. At 924 px the grid is one column (406 px ≥ 340). H1–H8 hold. No assumption contradicts 08E. 4 notes in `backlog_settings/VA5b_try_on_pieces.md`. Not tried in the real app: the try-out is paid.)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
`master_plan_settings.md` §5 **TO** (TO.3 and the screen of TO.1–TO.2): `TryOnPanel` in the Views page; marks kept
while the page is open; "Fix on the example" (VA4a `viewSetupFix`); disabled with the reason when the assistant is off.
**Not here:** a Rust change; writing anything to a piece.

## How to work this plan (flow.md §10, master_plan_settings.md §3)
One runner phase of 1 unit. After it, run its **Unit test commands**, then make a `CHECKPOINT (not approved):` commit.
- **Row ids** are `VA5b·C<n>(<row>)`. Tests are named after their row (`va5b_c1a_<slug>`).
- **Open details:** book `08E` VA-D15, VA-D17; `master_plan_settings.md` §4.9, §5 TO, AV, AS, KT.5, UD.5; the design
  README interaction 10; `View Setup.dc.html` (the Try on markup); then the smallest option. Record each under
  **Assumptions** in the Review log.
- §3's Perimeter rule applies; VA3b and VA4b tests stay green.
- **Test boundary:** as VA4b (`<ViewsPage …>` with services mocked, `AssistantProvider`); `viewTryCandidates` answers
  three pieces (`TB-101` "Oak table", `TB-102` "Pine farmhouse table", `TB-103`); `viewTryOn` answers a result per id
  with a render path and lines `[{line_id, name: 'Leg gap', a, b, found: true}, …]`.
- **Reviewer notes** go to `docs/implementation/backlog_settings/VA5b_try_on_pieces.md`.
- **Implementer:** Claude Fable (`implementer: fable`).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The Try on panel: the header action, the pick, the paid run, the results grid, marks, Fix on the example, unavailable; the guide | 5 | 9 | yes (settings, guide) |
| **Total** | | **5** | **9** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §7A, §10); `master_plan_settings.md` §4.9, §5 TO, AV, AS, UD.
- Book `08E` VA-D15, VA-D17; the design README interaction 10.
- Code: VA3b/VA4b's `dimensions/{ViewsPage.tsx, ViewCanvas.tsx, LineCard.tsx}`; VA5a's `services/viewSetup.ts`
  (`viewTryCandidates`, `viewTryOn`), VA4a's `viewSetupFix`.

## What planning found (verified in the plans, 2026-12-09)
- **Try on writes nothing** (TO.2): the marks are the page's state only (TO.3) and vanish when the page is left.
- **"Fix on the example" is a setup turn** (`viewSetupFix` makes a revision draft with `landed_wrong` and asks, SC.5):
  paid, so it clears the undo stack (UD.5) and is disabled when the assistant is off.

## Unit 1 — Try on

**Unit id:** `VA5b·U1` · **Rows:** VA5b·C1–C5 · **Changes app files:** yes

### Goal
VA-D15 on screen.

### Files
New: `apps/desktop/src/features/settings/dimensions/TryOnPanel.tsx`, `…/__tests__/va5b_try_on.test.tsx`. Edited:
`ViewsPage.tsx`; `docs/guide/{01_product.md, 02_architecture.md}`.

### Core mechanisms
None.

### Ordered tasks
1. The header text action `Try on recent pieces` ↔ `← Back to the drawing`; the panel replaces the canvas.
2. The pick: checkbox cards from `viewTryCandidates` (photo of the drawing, SKU, name); `PrimaryButton` `Try on <n>
   drawings` (disabled at 0) with the note `Uses the assistant · about ½¢ per drawing`; none → `No recent piece of
   this type has a drawing from this shot yet.`.
3. Results: a grid (`repeat(auto-fill, minmax(340px, 1fr))`) of the renders with the lines as hit targets; clicking a
   line marks it (red); each mark a row `<line> landed wrong on <piece name>` with `Fix on the example`.
4. Fix: back to the drawing, that line selected, `viewSetupFix(view, set, dimension, illustration_id, <the clicked
   point, normalised>)`; the stack cleared.
5. Off (AV): `Try on recent pieces` disabled with the title `Assistant is off · <reason>`.
6. Guide; tests (C1–C5).

### Criteria (5 criteria, 9 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| VA5b·C1(a) | opening Try on | click `Try on recent pieces` | the button now reads `← Back to the drawing`; three checkbox cards `TB-101`, `TB-102`, `TB-103` with their names; `Try on 0 drawings` `disabled`; the note `Uses the assistant · about ½¢ per drawing` | VA-D15, [design] |
| VA5b·C1(b) | nothing to try | `viewTryCandidates` answers `[]` | `No recent piece of this type has a drawing from this shot yet.`; no primary button | TO.1 |
| VA5b·C2(a) | the paid run | tick `TB-101`, `TB-102`; click `Try on 2 drawings` | `viewTryOn(3, null, [<TB-101's id>, <TB-102's id>])` once; exactly one primary in the panel; two result cards with their renders | TO.2, KT.5 |
| VA5b·C3(a) | marking | click Leg gap on `TB-102`'s result; click it again | first: that line `data-marked="true"` and the row `Leg gap landed wrong on Pine farmhouse table` with `Fix on the example`; second: unmarked, the row gone | VA-D15, TO.3 |
| VA5b·C3(b) | marks live with the page | mark one; `← Back to the drawing`; `Try on recent pieces` again | the results and the mark are still there; after leaving the page and coming back they are gone | TO.3 ("kept while the page is open") |
| VA5b·C4(a) | fix on the example | C3(a)'s mark (clicked at (0.42, 0.61)); click `Fix on the example` | the drawing shown with Leg gap selected; `viewSetupFix(3, null, <Leg gap's dimension>, <TB-102's illustration id>, {x: 0.42, y: 0.61})` once; `UndoButton` `disabled` | VA-D15, SC.5, UD.5 |
| VA5b·C5(a) | off | `viewAssistantStatus` → `{available: false, reason: 'no_key'}` | `Try on recent pieces` `disabled` with the title `Assistant is off · no OpenAI key in Settings → Research` | VA-D17, AV |
| VA5b·C5(b) | a refused run | `viewTryOn` rejects `day_limit` | the panel shows `Assistant is off · today's spending limit is reached` and keeps the ticks; no result card | VA-D17 |
| VA5b·C5(c) | Esc | the panel open | Escape returns to the drawing (the topmost layer) | VA-D18 |

### Unit test commands
`cd apps/desktop && npx vitest run src/features/settings` · `npm run typecheck`

## Carried from VA5a review (master plan v10; each with one test)
1. **Card words** (`LineCard.tsx`): an `unplaced` reason that is an AV code (`no_key`, `day_limit`, `offline`,
   `no_research`) shows the AV hint's words (§4.9), never the code.
2. **Re-ask only on that line's change** (XC.4): a piece's `example` line that was not found is queued for a new call
   only when its own spec (ends, words) changed; an edit of another line of the view queues nothing for it.
3. **Try on's line names:** the measurement's label, else the field's label, else the key (as `example::lines_for`).
4. The closing gate runs `cargo test --workspace --no-fail-fast`.

## Closing gate (once; master_plan_settings.md §3)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`npm run typecheck` · `npm test`.

## Guide files (flow §7A)
- `docs/guide/02_architecture.md` §Frontend structure › Views page: `TryOnPanel` (page state only).
- `docs/guide/01_product.md` the Dimensions guide row: Try on recent pieces (about ½¢ per drawing), Fix on the example.

## Review mode
The reviewer runs, once: `cd apps/desktop && npx vitest run src/features/settings src/components/settings-kit` ·
`npm run typecheck`. The implementer's full-suite stamp stands. Only B1–B4 block. Also check, by reading: the cost note
is where the paid action starts; nothing calls a write command from the panel but `viewSetupFix`; the grid wraps at
924 px (LY).

## Manual try-out (the narrative is built from this)
On the work Mac, with its real data. **Paid:** about ½¢ per drawing tried (about 2¢ for four).
1. On a view whose type has recent pieces from its shot: "Try on recent pieces", tick four, "Try on 4 drawings".
2. The results show the view's lines on each piece. Click a line that landed wrong: it turns red and a row names it.
3. "Fix on the example": back on the drawing with that line selected; the assistant reads it again with where it landed
   wrong; accept or change its proposal.
4. Check a piece's own drawing in its session: unchanged.

## Review log

### Implement r1 (2026-12-10, Claude Fable)

**Built.** `TryOnPanel.tsx` and its wiring in `ViewsPage.tsx`: the header action `Try on recent pieces` ↔ `← Back to
the drawing` (disabled with `Assistant is off · <reason>` when off); the pick (checkbox cards: drawing, SKU, name);
the panel's one primary `Try on <n> drawings` with the cost note; a refused run in words with the ticks kept; the
results grid (`repeat(auto-fill, minmax(340px, 1fr))`); marks (click, click again) with their rows and `Fix on the
example` (`viewSetupFix`, the revision draft selected, the stack cleared); Esc closes the panel first. The run clears
the undo stack too (UD.5). Styles in `kit.css` (`sk-try-*`). Guide: `01_product.md`, `02_architecture.md`,
`03_rules_and_principles.md`.

**Carried from the VA5a review.**
1. Card words: `words.ts` `refusalWords`; `LineCard` shows `Assistant is off · <reason>. Pick what this line measures,
   then drag the dots onto its two ends on the piece.` for an `unplaced` draft whose reason is an AV code
   (`va5b_carried_1_…`, 4 codes).
2. XC.4: `actions.rs` `redraw_lines` counts an `example` line as unanswered only when its own spec changed
   (`va5b_carried_2_…` in `va5a_example_call.rs`; `va5a_c5a` still covers "its own change asks").
3. Try on's names: `setup.rs` `try_on` uses `place::dimension_name` / `sum_name` with the fields' labels
   (`va5b_carried_3_…` in `va5a_try_on.rs`).
4. The gate ran `cargo test --workspace` as `--no-run`, then `--workspace --exclude psm-testkit --no-fail-fast`, then
   `-p psm-testkit --no-fail-fast` (v8: one command would pass the 10-minute limit).

**Deviations.**
1. **C2(a) "result cards with their renders".** `TryResult.lines[].a/b` are shares of the piece's **drawing**
   (`setup.rs` divides the geometry by the drawing's size), while `TryResult.path` is the composed picture: the drawing
   plus the lines' margin, scaled into the export frame (square by default). Click targets laid over the render would
   be off, and an Outside line's visible stroke is not between its ends at all. So each result card shows the piece's
   drawing (`TryCandidate.drawing`) with the lines drawn between their ends and named, as the design prototype draws
   its results (`dimEl(… names: true)`); the render is shown by the panel's "As published" switch (no marking there).
   The test asserts both pictures. To mark on the published picture instead, `try_on` must answer each line's drawn
   stroke in the render's frame (backend work, not in this plan).
2. **Rust files changed** although the plan says "Not here: a Rust change": its own "Carried from VA5a review" items
   2 and 3 are backend fixes (as VA4b's carried items were). The full gate of master plan §8 was run for that reason.
3. **Files beyond the unit's list:** `kit.css` (the panel's styles), `words.ts` (`refusalWords`), `LineCard.tsx`
   (carried 1), `va3b_mocks.ts` (+ `viewTryCandidates`, `viewTryOn`), `actions.rs`, `setup.rs`, the two VA5a Rust test
   files, `docs/guide/03_rules_and_principles.md` (the XC.4 rule).
4. **C5(b)** rejects with `Error('invalid_value: day_limit')`, the message the window really gets from the command
   (`CommandError.message` is the core error's text); `refusalWords` also accepts the bare code.

**Assumptions.**
1. The clicked point sent to `viewSetupFix` is a share of the piece's drawing, rounded to 4 decimals (LX.4's rounding).
2. Marks are kept after "Fix on the example" (TO.3, and the prototype keeps them); a new run drops them (the lines
   landed anew).
3. "While the page is open" = while the page shows the same item type, set and view (the scope the undo stack has):
   another view drops the ticks, results and marks.
4. After Fix, the selected row is the assistant's revision of the line (a draft with the line's name, "Assistant is
   reading the line…"); the confirmed line stays listed above it until the proposal is accepted (two rows of one name).
5. A piece without a name is named by its SKU in the result's title and the mark's row.
6. A line that was not found on a piece is listed under its card ("Not found on this piece: …") and cannot be marked.
7. `Fix on the example` and `Try on <n> drawings` are disabled with the reason while the assistant is off; a refused
   fix shows the reason in words in the page's alert.
8. The header action shows whenever a view is shown (also before its example drawing is ready).
9. Carried 1's sentence is AV's words followed by the by-hand sentence (the canvas hint's "Draw a line, …" does not
   fit a line already drawn).

**Observations for the reviewer.**
- A piece redrawn by `redraw_lines` words its reason with the field key (`Show where "ill.leg_gap" goes`), while the
  first draw says `Leg gap`: found while writing carried 2's test; not in this plan, not changed.
- Not tried in the real app (the try-out is paid and needs the work Mac's data); the 924 px wrap is by reading
  (`.sk-try-grid`, `.sk-try`).
- The three `psm-illustrate` Vision tests passed in this run (engine 113 passed).


### Review r1 — 2026-12-10, opus — APPROVED_WITH_NOTES

**Verified correct.**
- **Perimeter:** `eb62b14f` holds the 14 code, test and guide paths the handoff declares; `1f712c18` holds the handoff
  and this plan. Nothing is missing and nothing extra. The deviations (Rust for carried items 2–3, `kit.css`, `words.ts`,
  `LineCard.tsx`, `va3b_mocks.ts`, `03_rules_and_principles.md`) are disclosed and come from this plan's own carried
  items or the panel's styles.
- **Checks (Review mode, run once):** `npx vitest run src/features/settings src/components/settings-kit` 65 files /
  432 tests passed. `npm run typecheck` is clean. `git diff eb62b14f HEAD -- crates apps` is empty, so the implementer's
  full gate stands: Rust 3636 over three `--no-fail-fast` commands with each program listed, clippy, fmt, build,
  `npm test` 2081.
- **C1:** the header action toggles its text. The panel replaces `ViewCanvas`. The candidates come from
  `reads.viewTryCandidates(view, set)`. `Try on <n> drawings` is disabled at 0 (and while running or off), with the
  cost note beside it. With no candidates there is the lead sentence and no primary button.
- **C2:** `run` sends the ticked ids in candidate order to the page's `tryOn` → `viewTryOn(view, set, ids)` in the turn
  queue, then `clear()` (UD.5). The panel has one `PrimaryButton`. On the deviation: VA-D15 asks for "results in a
  grid" with clickable lines and does not name the render, and TO.2 gives `a`/`b` as shares of the drawing, so a hit
  layer over the drawing is the only frame where a click is exact. The render is one switch away. Not B1. The test
  asserts both pictures.
- **C3:** a mark is `{illustrationId, lineId, at}`, toggled per line and piece. The rows read
  `<line> landed wrong on <name or SKU>`. The panel stays mounted under `key={scopeKey}` and renders nothing while
  closed, so the marks survive "Back" and go with the page or another view. The test unmounts and remounts.
- **C4:** `fixOnExample` closes the panel and selects the line. It then runs one `change` that calls
  `viewSetupFix(view, set, stored.dimension_id, illustration, at)`, writes the revision draft and selects it, and
  answers `'clear'`. `at` is the click point as a share of the SVG's box. The box has the drawing's aspect after load,
  so the point is a share of the drawing. The test's (336, 317.2) on the 800 × 520 stub gives (0.42, 0.61) exactly,
  and Undo goes from enabled to disabled.
- **C5:** the header action is disabled with `assistantOff(off)` while off ("Back" never is). A rejected run goes
  through `refusalWords` and keeps `ticked`, with no `tried`. Esc closes Try on before the armed measurement and the
  selection.
- **Carried:** (1) `refusalWords` maps the four AV codes, bare or after `invalid_value:`, to AV's words, and `LineCard`
  uses it for an `unplaced` reason. (2) `redraw_lines`'s `unanswered` now counts example lines only through
  `changed_examples`. A new line has no old snapshot row, so it still counts. By reading, the old `any(!spots…)` would
  queue a run in the carried-2 test, so the test discriminates. (3) `try_on` names a line with
  `place::dimension_name` / `sum_name` over the fields' labels. The old fallback gave the key, so carried 3's
  `"Leg gap"` discriminates.
- **Review-mode reads:** the cost note sits beside the paid button only. `TryOnPanel` imports types alone from
  `services/viewSetup`, and its only calls are `onRun` (`viewTryOn`, which writes nothing to a piece, TO.2) and `onFix`
  (`viewSetupFix`). At 924 px the main column is 442 px; minus the main padding (32) and the panel's (4) that leaves
  406 px, so `minmax(340px, 1fr)` gives one column. The pick and mark rows wrap and use `min-width: 0`.
- **H1–H8** hold: no external write, no new pixel work, no core-module change, and the Rust change sits in the
  research service, not in a command. No live service is used in tests and no secret appears.
- **Assumptions:** none contradicts 08E (VA-D15, VA-D17, VA-D18) or TO/SC.5. All of them, and the C2(a) choice, are in
  the narrative.

**Notes:** 4, in `docs/implementation/backlog_settings/VA5b_try_on_pieces.md`: Esc does nothing while a tick box has
focus; a line's name near a result's right edge can push the panel sideways; a redrawn piece names its waiting line by
the field key; a plan lesson on which picture carries click targets.
