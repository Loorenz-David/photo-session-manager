---
plan: master_sheet
role: plan
round: 1
state: DONE
date: 2026-12-24
actor: claude-opus (pipeline-planner)
---
# Handoff — plan for the drawing sheet and dimensions at session creation

**Gate:** passed. 08D §32–§32B and 10I rules 17–22 are ratified (E48–E51); the inventory handoff is DONE.

## Files written (full write perimeter; nothing committed)
All new, under `docs/implementation/`: `master_plan_sheet.md`, `phases_sheet.txt`, `STATUS_sheet.md`, this file, and in `plans/`:
`DS1_drawn_at.md`, `DS2_drawn_at_settings.md`, `DS3_sheet_fit.md`, `DS4_sheet_lines.md`, `DS5_delivered_files.md`,
`DS6_waiting_for_sizes.md`, `DS7_product_plan.md`, `DS8_sheet_in_the_app.md`, `DS9_publish_and_redo.md`,
`DS10_illustrator_screens.md`, `DS11_steps_by_key.md`, `DS12_session_sequence.md`, `DS13_sequence_on_mac.md`,
`DS14_sequence_on_phone.md`. No code, book, guide or other track's file was changed. Scratch logs outside the repository:
`/tmp/ds_plan/` (can be deleted).

## Phase map
14 phases, 104 criteria (114 rows). Size: S, M or L by criteria and number of files; not a time.
| Phase | What it builds, in plain words | After it, the owner can try | Size | Criteria |
|---|---|---|---|---|
| DS1 | Each view remembers which measurements give its width and height | — | M | 8 |
| DS2 | Settings › Views shows that, filled in with a suggestion, with a Confirm button | confirm each view's size | M | 7 |
| DS3 | The piece is put on the square sheet at exactly the right size and place | — | M | 8 |
| DS4 | Lines and numbers of one size that never overlap; nothing near the edge | — | L | 8 |
| DS5 | The app can handle PNG drawings beside the old WebP ones | — | M | 7 |
| DS6 | No drawing is paid for before its size is known; it starts by itself when the values arrive | — | L | 8 |
| DS7 | All drawings of a product share one scale and change together, without cost | even drawings side by side | L | 8 |
| DS8 | Place points, the large view and Settings show the sheet; Exported shape has no effect any more | place points on the sheet | M | 6 |
| DS9 | A publish always sends up-to-date drawings; published products can be redone in one go | — | L | 7 |
| DS10 | The cards say why a drawing waits and lead to the fix; the Redo button and its list | redo published drawings | M | 7 |
| DS11 | The measuring list starts with what the sets depend on and follows the set live | the list follows the width | L | 8 |
| DS12 | The order of pages, what is required, "Dimensions to take" (behind the screens) | — | L | 8 |
| DS13 | New session on the Mac goes on into measuring | New session on the Mac | M | 7 |
| DS14 | The same on the phone | New session on the phone | M | 7 |

**Why 14 and not 6:** the six suggested phases would pass 8 criteria each, and screens go to another implementer than Rust.
The file format (DS5) comes before the first sheet (DS7), so a publish can never send PNG bytes named WebP.
**Order:** the table's. DS11–DS14 need only DS1 and can run in a second worktree.

## For the orchestrator
1. **The full suite is red before any work.** `cargo test -p psm-testkit --test suite`: 103 failed, then 98 failed in a second
   run. In the second run all are in the camera modules `p45`–`p63` and `ucn_settings_log`; the first run's list was not
   kept. Run alone, those modules pass (158 of 158). The messages point to child processes that could not start ("Bad file
   descriptor"). I did not find the cause; a run without a terminal is likely, as `master_plan_native.md` §7.7 found for 3
   of these tests. Please run the suite once from a terminal before DS1's closing gate. The rule for reading it is in
   `master_plan_sheet.md` §7.
2. One `npm test` run beside a cargo build had 1 failure whose name I did not record; the run after it was green (2 664).
3. **Not run:** clippy, `npm run build`, `cargo test --workspace`, the app.
4. **Owed once with DS9's build:** publish one PNG on the test store and look at its transparency (UNPROBED in MC-DI13).
5. DS6 first gives every older illustrator test a confirmed Drawn at. That touches many test files and is declared in the plan.
6. `projection: yes` on DS1, DS4, DS6, DS7, DS9 and DS11.
7. Some map rows of `intention.md` still call these chapters "to ratify" while the changelog and the prompt say ratified. I did
   not touch them.

## Readings I made where the book was silent (not owner cards; each is reversible and errs on the safe side)
- **PC-3:** if a set leaves out a measurement that a view's Drawn at uses, that view counts as not confirmed in that set.
  Otherwise it would wait for a value nobody is asked for.
- **PC-4:** the "current item" for a suggestion is the active session's item when it has the type shown.
- **PC-2:** Drawn at follows a measurement whose field is changed in Settings.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
