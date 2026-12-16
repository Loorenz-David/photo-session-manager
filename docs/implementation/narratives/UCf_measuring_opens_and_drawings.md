# Phase UCf_measuring_opens_and_drawings: Measuring opens on Dimensions and shows the item's own drawings

## What you can do now
- **Straight to Dimensions.** If the item's rule fields are already filled, Measure opens on Dimensions. An AI
  suggestion you have not checked yet counts as filled. The "how many" fields, such as the number of extension leaves,
  never send you to Properties.
- **Properties only when something is missing.** If a rule field is empty, or the item has no type, Measure opens on
  Properties. Filling a field there does not move the page by itself. You still choose Continue.
- **The item's own drawing.** Each view shows the item's own drawing with its lines, whether or not you have approved
  it. A view with no drawing, or with a removed or failed one, shows the example drawing as before. This works on the
  Mac and on the phone.
- **Changes show while you measure.** Measuring can stay open while you redraw the item, change a view's example or
  move a line in Settings › Views. The page then shows the new drawing by itself, so you no longer need to close it.
- **No old drawings after a restart.** Every measuring run now gets a number that was never used before, even after a
  restart. A page therefore never shows another item's drawing.

## Try it yourself
1. Start the dev app on scratch data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-uc-review/apps/desktop
   PSM_DATA_DIR=$HOME/psm-uc-review-dev PSM_DEV_TAPE=1 npm run tauri -- dev
   ```
   Use an item type that has views and lines set up, and a rule on two fields.
2. Open an item whose two rule fields are filled, one of them with an AI suggestion you have not checked, and choose
   Measure. It opens on Dimensions.
3. Empty one rule field and choose Measure again. It opens on Properties. Fill the field: the page stays on
   Properties. Choose Continue to reach Dimensions.
4. Open Measure on an item that has a drawing. Each view shows that drawing with its lines, and a view without one
   shows the example.
5. Keep the page open and move a line in Settings › Views, or redraw the item. Within a moment the page changes by
   itself. Try the same with the phone's measuring page open.
6. Quit and restart the app, then measure another item. Its own drawings show.

## Choices made for you
- **If the item cannot be read when Measure opens, the page opens on Properties.** Before, it opened on Dimensions.
  Properties is where you can fix the item. Say "open on Dimensions when the item can't be read" to change this.
- **While a new drawing loads, the page keeps showing the previous one** rather than going blank. A side effect: if you
  start measuring a different item without the page closing in between, its first moment may still show the last
  item's drawing. Say "blank the drawing while it loads" to change this.
- **A value the form cannot read counts as empty**, the same way the Properties page shows it. Say "treat unreadable
  values as filled" to change this.
- **A drawing made by code counts like any other finished drawing.** Say "show only styled drawings when measuring" to
  change this.
- **A line drawn in parts shows as one line,** from the start of its first part to the end of its last, and only once
  every part is placed. Say "show each part of a parts line" to change this.
- **Saving any view's lines refreshes an open measuring page,** even when the view belongs to another item type. This
  costs one extra read and never shows a wrong drawing. There is nothing to change here.
- **What the fix round changed:** the review found that the check for "filling a field while measuring stays on
  Properties" did not go through the measuring page's own save. The test now saves the way the page does and confirms
  the page stays on Properties. The app's behaviour was already right, so no app code changed.

## Not yet
- **Framed drawings.** The illustrator corrections in the other lane will frame the drawings. Once that work lands,
  measuring shows them framed with no further change.
- **Small leftovers were noted for later:** the phone reloads all drawings for each picture it shows, and a few
  unrelated tests occasionally fail on timing.

## Needs you
Nothing.
