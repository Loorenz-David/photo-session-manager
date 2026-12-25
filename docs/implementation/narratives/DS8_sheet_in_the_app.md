# Phase DS8_sheet_in_the_app: The app shows the same sheet the shop gets

## What you can do now
When you place points on a drawing, you now work on the square sheet itself: the piece is at its real size and position, and the line ends
where you put the point. Points you placed earlier stay on the same spot of the piece. "As published" in Settings › Views and the pictures
of Try on show the sheet too, so you judge a view by the picture the shop would get. The Exported shape setting no longer does anything.
When a view already has a width line below the piece, a second one that the assistant suggests goes above it. A second height line stays on
the right, one row further out.

## Try it yourself
1. Open the app on your scratch data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager/apps/desktop
   PSM_DATA_DIR=$HOME/psm-sheet-dev npm run tauri -- dev
   ```
2. Open an unpublished session with a finished drawing and click the drawing. The large view is square, with the piece on its floor line.
3. Choose **Place points**, drag one end of a line to a corner of the piece, and press **Done**. The line in the drawing now ends there.
4. Open Settings › Dimensions › Views, pick a type whose view has an example, and look at "As published". It shows the same kind of square sheet.

These steps do not use the paid drawing service. Trying a view on your pieces, or using the assistant, can.

## Choices made for you
- In Place points the piece is always shown at its largest size, so that it stands still while you save several lines. If a drawing has many lines, the
  finished picture can show the piece a little smaller. Say so if you want the finished size there.
- A point put outside the cropped drawing moves to the drawing's nearest edge, as before. Say so if it should be refused.
- If a view's size is not known yet, its drawing is shown in its own proportions. If it has too many lines for the sheet, it is shown at the largest size.
  Say so if you would rather see a message.
- Try on shows the sheet as well. Say so if you want the old picture back.
- A line you draw by hand in Settings without the assistant still starts below the piece, even when it is the second width. The finished drawing puts it
  above. Lines that show a sum also keep their side. Say so if hand-drawn lines should start above too.
- The note about lines that cross is still worked out on the drawing, not on the sheet, so it can sometimes differ from the picture. Say so if that bothers you.

## Not yet
- The Exported shape row is still on the settings screen. It does nothing and is not saved; a later phase removes it.
- Drawings of published products keep the old look until you change something in them. The button that redoes them comes later.
- Publishing does not yet wait for a drawing that is still to be made again.
- An example taken from one of your pieces is still treated as a full white picture when you draw lines on it, so ends can snap to the picture's edge
  instead of the piece. This is older than this phase and is on the list.
- Nobody has gone through these steps in the running app yet; the automatic tests cover them.
- Do not install this on the work Mac yet: wait until the sheet phases are finished, and confirm the views' sizes first.

## Needs you
Nothing
