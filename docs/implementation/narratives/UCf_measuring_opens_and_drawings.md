# Phase UCf_measuring_opens_and_drawings: Measuring opens on Dimensions and shows the item's own drawings

*(Draft by the planner, 2026-12-16. The reviewer rewrites it from the built result at approval.)*

## What you can do now
- **Straight to Dimensions.** When the item's rule fields are already filled, Measure opens on Dimensions. An AI
  suggestion you have not checked yet counts as filled. The "how many" fields (for example the number of extension
  leaves) never send you to the Properties page.
- **Properties only when something is missing.** If a rule field is empty, or the item has no type, Measure opens on
  Properties as before.
- **The item's own drawing.** Each view shows the item's own drawing with its lines, whether you have approved it or
  not. A view without a drawing, or with a removed or failed one, shows the example drawing as before. This works on the
  Mac and on the phone.
- **Changes show while you measure.** If you redraw the item, change a view's example or move a line in Settings › Views
  while measuring is open, the page shows the new drawing by itself. You no longer need to close it.
- **No old drawings after a restart.** Each measuring run gets a new number, so after a restart a page never shows
  another item's drawing.

## Try it yourself
1. Start the dev app on scratch data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-uc-review/apps/desktop
   PSM_DATA_DIR=$HOME/psm-uc-review-dev PSM_DEV_TAPE=1 npm run tauri -- dev
   ```
2. Open an item whose rule fields are filled (one of them an unchecked AI suggestion) and choose Measure. It opens on
   Dimensions.
3. Empty one rule field and choose Measure again. It opens on Properties. Fill the field and choose Continue.
4. Open Measure on an item that has a drawing. Each view shows that drawing with its lines.
5. Keep the page open and move a line in Settings › Views. The page changes by itself. Try the same with the phone's
   measuring page open.
6. Quit and restart the app, then measure another item. Its own drawings show.

## Choices made for you
- **A value the form cannot read counts as empty**, the same way the Properties page shows it. Say "treat unreadable
  values as filled" to change this.
- **A drawing made by code counts like any other delivered drawing.** Say "show only styled drawings when measuring"
  to change this.
- **A line drawn in parts shows as one line, from the start of its first part to the end of its last.** Say "show each
  part of a parts line" to change this.
- **Any save of a view's lines refreshes an open measuring page,** even when the view belongs to another item type. It
  is cheap and never shows a wrong drawing. Nothing to change.

## Not yet
- **Framed drawings.** If the illustrator corrections frame the drawings (the other lane), measuring shows them framed
  automatically once that work lands.

## Needs you
Nothing.
