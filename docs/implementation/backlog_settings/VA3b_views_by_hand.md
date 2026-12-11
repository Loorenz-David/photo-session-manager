# Backlog: VA3b_views_by_hand (reviewer notes; none of them blocks)

- **VA3b reviewer r1 (note): the New view dialog defines its own button (KT.1).**
  - `dimensions/NewViewDialog.tsx` renders the shot tiles as `<button className="sk-shot" aria-pressed>`, styled by
    `.sk-shot*` rules added to `kit.css`. KT.1: "no page module defines a second button" (the reviewer's grep for
    `<button className=` hits it). It is the only hit in the page folder.
  - Why it matters: the kit is the one place buttons are styled; a page-made toggle drifts from the kit's focus, hover
    and dark-mode values. Route: VA4b/VA5b (whichever next touches the dialog): a kit `PhotoChoice` (photo tile with
    `aria-pressed`), or record the tile as a kit part.
- **VA3b reviewer r1 (note): one existing test was re-derived outside the declared retirements.**
  - `va2_measurements_sets.test.tsx` `va2_c11a_the_old_list_is_gone` asserted the old views editor's segment
    (`Front · shot 1`, `Side · shot 2`); it now asserts the Views page opens. Disclosed (handoff deviation 9); it is the
    direct consequence of VA-D19, and the plan's retirement list did not name it.
  - Why it matters: the Review mode checks "the retired tests are exactly the declared ones". Lesson for plans: list
    re-derived tests beside retired ones when a deleted module is asserted by a test of another milestone.
- **VA3b reviewer r1 (note): C6(a)'s test does not see the lines come back.**
  - `va3b_c6a_…` checks that `Drawing` brings the drawing `img` back, not that the line layer is back. The layer is
    rendered inside the same branch as the drawing (`ViewCanvas.tsx`), so the outcome holds by construction today.
  - Why it matters: a later change that keys the layer on something else would pass this test. One `svg line` count
    after `Drawing` would close it. Route: VA4b (it edits the canvas).
- **VA3b reviewer r1 (note): a dropped change reads "Not saved" on a page the owner did not edit.**
  - Carried VA2 item 1 was solved by rejecting the dropped change (`MeasurementsPage.tsx`, `ViewsPage.tsx` `change`):
    after switching item type with a save still queued, the new type's header reads `Not saved` with a Retry that is
    refused again; the typed edit is lost without naming it.
  - Why it matters: the owner sees a failure on Chests for an edit made on Tables, and Retry cannot help. "Do not track
    it" (the plan's other option) plus the page's alert naming the dropped change would be clearer. Route: orchestrator
    (UD.1 wording) or VA4b.
- **VA3b reviewer r1 (note): "↺" is named by its glyph.**
  - The left-out line's restore button (`ViewsPage.tsx` ghosts, kit `ItemList` `action`) has the accessible name `↺`
    (the implementer's known rough edge; C18 tests read it that way). VoiceOver reads "anticlockwise open circle arrow".
  - Why it matters: accessibility of the set rows. `aria-label` "Bring <line> back" on the kit's row action. Route: VA4b.
- **VA3b reviewer r1 (note): As published still takes edits from the card and ⌫.**
  - Plan U5 task 1 says "editing off" while As published is on; the canvas stops taking drags, but the Assistant's card
    and ⌫ still change the selected line, and the picture is asked again (assumption 7). VA-D14 says nothing about
    editing. Every such change is undoable.
  - Why it matters: an owner checking the preview can delete a line with ⌫ without seeing the line list react on the
    canvas. Route: orchestrator (decide whether "editing off" means the canvas only).
- **VA3b reviewer r1 (note): the drawer's Measurements count stays the Original's in a set.**
  - `useDimensionsNav.ts` lists the set's views but counts the Original's measurements (assumption 10), while the
    Measurements page shows the set's. Same as VA2's choice for the count. Route: none unless the owner asks.
