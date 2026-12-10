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

**Tracker:** NOT_STARTED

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
