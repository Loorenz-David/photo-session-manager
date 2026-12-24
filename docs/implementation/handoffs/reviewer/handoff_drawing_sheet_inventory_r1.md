---
plan: drawing_sheet
role: inventory
round: 1
state: DONE
date: 2026-12-24
actor: Claude (pipeline-inventory)
---
# Handoff: mechanism inventory, drawing sheet (E48) and dimensions at session creation (E49)

Every load-bearing mechanism of the two amendments now has a contract in the book: MC-DI6…DI13 (08D §32A) and
MC-MT15…MT20 (10I). The ratified decisions were not reopened. Seventeen readings and gap-fills need the owner's
ratification, and most of the guide views in this Mac's database need a line set up before they can be drawn.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. The points under "Resolved contradictions" are for ratification; planning can start on them.

## Checks
- **Gate: passed.** `intention.md`, 08D and 10I are RATIFIED; E48 and E49 are marked ratified 2026-12-24.
- **How it was grounded:** by reading code, plus one read-only look at this Mac's app database (guide tables and
  illustration states). No test, build or app run. The publish code was read around the drawings only.
- **Not tried:** that Shopify keeps a PNG's transparency (only WebP was tested, SV-8). The shop's template is not in
  `evidence/` yet.

## Fact for the owner and the planner: 4 of 6 guide views here cannot be sized
From this Mac's database; the work Mac's may differ.

| Type | View | Full width | Full height | Drawn on the new sheet |
|---|---|---|---|---|
| Dining Tables | front flat | yes | yes | yes |
| Dining Tables | side flat | depth is hand-placed (`example`) | none | no |
| Dining Tables | flat extended | yes (Width + Extensions) | none | no |
| Dining Chairs | front flat | yes | yes | yes |
| Dining Chairs | side flat | depth is hand-placed | only seat height | no |
| Dining Chairs | top down | only seat width | only seat depth | no |

This follows from §32 point 3. Until the lines are added, these views make no drawing, and existing drawings in
unpublished sessions are not sent. The build should ship the "Spans the whole piece" switch and the Settings warning before,
or together with, the refusal. The hand test needs the guides set up first.

## Inventory
Risk = how likely it is to go wrong without anyone seeing it.

| # | Mechanism | Risk | Contract status |
|---|---|---|---|
| 1 | Recomposition when another view's value, line or drawing changes (today only the row's own are compared) | critical | new: MC-DI11, M-DI13 |
| 2 | Size in cm from the lines; one of several values missing; legacy units | critical | new: MC-DI6 |
| 3 | A measuring action sent by step index while the list changes | critical | new: MC-MT17, M-MT11 |
| 4 | Republishing older products: format, ending, still sent | critical | new: MC-DI12, MC-DI13, M-DI15 |
| 5 | Scale groups; views counted before they are shot | high | new: MC-DI7, M-DI8 |
| 6 | Exact fit, silhouette threshold, specks, points and framing | high | new: MC-DI8, M-DI8, M-DI9 |
| 7 | Waiting state and automatic start (the once-only marker could stop it for good) | high | new: MC-DI12, M-DI14 |
| 8 | Live choice of the set, next step, quick second press | high | new: MC-MT18, M-MT11 |
| 9 | Condition dimensions with no place on either page | high | new: MC-MT16, MC-MT17, M-MT12 |
| 10 | Required values the same as what the drawing needs; gate in the service | high | new: MC-MT19, M-MT10 |
| 11 | Seen from above | medium | new: MC-DI7, M-DI9 |
| 12 | Rows and number places; estimated text widths; Inter Medium never asked for today | medium | new: MC-DI9, M-DI11, M-DI12 |
| 13 | Safe-area search | medium | new: MC-DI10, M-DI10 |
| 14 | PNG bytes, colour chunk, clean-up of files in a shared folder | medium | new: MC-DI13, M-DI11 |
| 15 | Redo published drawings | medium | new: MC-DI11, M-DI13 |
| 16 | New session order: active session, shop values, then pages | medium | new: MC-MT15, M-MT12 |
| 17 | "Dimensions to take" | low | new: MC-MT20, M-MT10 |
| 18 | Backstop, 8 % point check, crossings, approval, 10G set choice | low | existing; confirmed or noted in place |

## Added to the book
- 08D §32A: MC-DI6…MC-DI13; dated notes on MC-DI1…DI5; changelog line.
- 10I: MC-MT15…MC-MT20; dated notes on MC-MT6, MT7, MT8, MT9, MT11, MT12.
- Chapter 14: M-DI8…M-DI12 made exact, new M-DI13…M-DI15, M-MT10…M-MT12.
- Chapter 16: E50. `intention.md`: rows 08D, 10G, 10I. RATIFIED status lines untouched.

## Resolved contradictions and gap-fills (for owner ratification)
Full text: R-1…R-11 and R-17 at the end of 08D §32A, R-12…R-16 at the end of the 10I contracts.

**Would change what the owner sees**
- **R-3** A standing view has one line under it; a second goes on top. The ratified position of a second bottom row lies
  outside the ratified 100 px margin at every scale.
- **R-1** Only "outer edges" lines count as full width or height; the line card gets a switch "Spans the whole piece".
- **R-5** The line distance set in the guide is not used on the sheet.
- **R-7** Detail views without full lines keep their proportions.
- **R-8** More lines than the sheet holds: the view asks to be set up again.
- **R-10** Redo published drawings skips, and lists, products not set up or measured.
- **R-11** A published product keeps sending its old drawings until it is redone or one of its values changes.
- **R-9** One changed value on a published product brings all its drawings onto the sheet.
- **R-16** "Dimensions to take" also shows on open sessions from before the update.
- **R-15** A quick second press just after the list changed is not used; the screen says so.

**Make the ratified rules complete**
- **R-2** every full line needs its value; a list counted 0 is 0 cm · **R-4** outside numbers may slide along their line ·
  **R-6** extended views share one scale · **R-12** a page is skipped only when all its fields are filled ·
  **R-13** a condition's dimension always has a place · **R-14** steps added above are visited at the end ·
  **R-17** the proportion check §32 removes does not exist in the code.

Smaller choices are marked **(inventory decision)** in the contracts: detached specks are removed before fitting, and views
count for the scale before they are shot.

## For the planner
- Suggested order: (1) size, groups and Settings warning with the switch; (2) sheet composition; (3) plan, key, waiting and
  recomposition; (4) file format, publish, Redo; (5) measuring by key and live set; (6) New session on Mac and phone, gate.
- `LAYOUT_VERSION` and `layout_outdated` hold the number 3 separately; both must move.
- The New session code is `features/sessions/NewSessionDialog.tsx`. `PickerDialogs.tsx`, named in the prompt, holds the
  Move/Copy and Assign pickers.
- The safe-area search can lay out a group a few hundred times; it should work on geometry and masks, not full renders.
- `docs/guide` needs its update with the build (change-impact table: guide → scale of all views).

## Write perimeter
- **Documents changed:** `docs/intention/intention.md`; `docs/intention/book/08D_dimension_illustrator.md`,
  `10I_measuring_tape.md`, `14_measurement_ledger.md`, `16_changelog.md`; this handoff (new).
- **Code:** none. **Tool-recorded state:** none (no archgraph delta). **App database:** read only.
- **Commits:** none. Scratch files outside the repository: `/tmp/ds_inv/`.
