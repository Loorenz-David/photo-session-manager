# Phase MT2_mac_measuring: Measure an item on the Mac

(Draft written at planning, 2026-12-12. The reviewer rewrites it from the built result when the milestone is approved.)

## What you can do now
The product form has a **Measure** button in its header (the Dimensions strip has it too). It opens the measuring
popup you designed: first **Properties** (the few fields that decide how this item is shot and measured, and the count
of a list such as extensions), then **Continue to measure** shows the drawing on the left, zoomed to the line being
measured, and the list of measurements on the right with the current one as a card. You can type a value in the card's
**Type** field, or click any row to redo it. The value types itself in, and half a second later the next empty
measurement is current. **Done** closes the popup; the values are already saved. The ⋯ menu shows the tape's status,
battery and **Reconnect tape**. Settings has a new **Tape** page to pick or forget your tape, and Settings ›
Dimensions › Measurements has a **Count field** on list measurements. The Health page names "Measuring tape" when the
tape needs you.

## Try it yourself
On this Mac, with a separate scratch library (your real one is not touched):
1. `cd ~/Desktop/Developer/Photo-Session-Manager-tape/apps/desktop`
2. `PSM_DEV_TAPE=1 PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev`
3. Settings › Dimensions: give a type (for example a table) a few measurements; on a list measurement choose a
   **Count field**.
4. Settings › Tape: press **Use this tape** on "Development tape".
5. Open a session of that type, open the product form, press **Measure**.
6. Change a property, **Continue to measure**, type `45,5` in **Type** and press Enter.
7. Press the dashed **Press tape** button (it exists only in this development app). Press it twice quickly: the second
   value goes to the next measurement.
8. Click an earlier row and press again to redo it. ⌘Z undoes one value at a time.
9. **Done**: the form shows the values.

## Choices made for you
- The button is in the product form's header and in the Dimensions strip. Say "put it somewhere else" to change it.
- For a type with no measurements yet, the popup still opens (Properties is useful) and Dimensions says "No dimensions
  set for <type>" with a link to Settings › Dimensions. Nothing to change here.
- The drawing is the session's own drawing of that view with the measured line highlighted; without one, the guide's
  reference drawing; without either, a plain square with the view's name. Nothing to change here.
- A list's count question sends the number when you press Enter, leave the field, or stop clicking − / + for under a
  second. Say "send it at once" to change it.
- A typed value that is not a number shows "Type a number of 0 or more" for a moment, where the value would be.
  Nothing to change here.
- The grey word after a measurement's name in the design (its part) is not shown yet. Say "show the part" to change it.

## Not yet
- The phone page (two milestones on).
- The real tape (last milestone).

## Needs you
Nothing.
