# Phase MTC2_mac_corrections: The Mac's measuring drawing shows at once, zooms like the design, and you can start over

## What you can do now
- **Your view's drawing, at once.** When you open measuring on the Mac, the drawing is the example drawing you made
  for the view in Settings › Views. It shows at once and is not redrawn at each step. All of that view's lines are drawn
  over it: the one you are measuring is highlighted, with its value typing in beside it, and the others are faint.
- **The design's zoom.** The frame glides onto each line, as in the design. Short lines zoom in more (up to 2.5×); long
  lines barely zoom.
- **Never an empty square.** Moving between measurements keeps the old drawing until the next one is ready. A
  measurement with no line, and Done, show the first view whole.
- **Gaps are marked.** A measurement with no value says "Not measured" on its row, with a small dot.
- **Start over.** "Start over…" in the ⋯ menu clears every dimension in one go. One undo brings them all back.
- **Keep as guide is gone** from the drawing cards. Making a view's drawing in Settings › Views is enough.

## Try it yourself
1. Start the dev app with the development tape:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-tape/apps/desktop
   PSM_DEV_TAPE=1 PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev
   ```
2. Open a Dining Tables session, then choose Measure → Continue to measure. The view's drawing shows at once, zoomed onto
   the first line. That line is highlighted, with its value beside it.
3. Press the tape, or the dashed "Press tape" button. The frame glides to the next line, and no grey square appears at
   any step.
4. Choose a measurement that has no line on any view (for example End leg gap). The first view shows whole, with
   nothing highlighted. Do the same with Done.
5. Leave one measurement empty and go on. Its row says "Not measured" with a small dot, and Done says "1 not measured".
6. Open ⋯ → "Start over…". Read the question, then choose Start over. Every dimension is empty and the first
   measurement is current. Close the popup and press ⌘Z in the session: every value comes back. With nothing measured,
   "Start over…" is greyed out.
7. In the session's drawing cards, there is no "Keep as guide" button any more.

## Choices made for you
- **Other lines are faint grey, not hidden.** Say "hide the other lines" to show only the current one.
- **The glide eases out over 0.6 s, the design's curve.** It is turned off when macOS is set to reduce motion. Say
  "make the glide faster or slower" to change it.
- **A drawing file that fails to load counts as ready**, so the frame never waits forever on a broken file. Say "keep
  the previous drawing when a file is broken" to change it.
- **"The first view" is the first view in the guide's order that has a drawing.** It is what a measurement without a
  line, and Done, show. Say "use another view for steps without a line" to change it.
- **Start over clears every dimension of the guide, partly measured lists included, and forgets your "How many?"
  answers.** It is offered only on the Dimensions page. If nothing has a value, it is greyed out. Say "keep the 'How
  many?' answers on start over" to change it.
- **A cleared value is cleared the way the form's own Clear does it.** If the AI had suggested a dimension, clearing it
  is recorded as you clearing that suggestion. Say "record start over as my own edit only" to change it.
- **"Not measured" shows on every row without a value, apart from the current one.** At the very start of a run, every
  row except the first says "Not measured". Say "mark only measurements I have passed" to change it.
- **The words "Not measured" and the Start over question are shared with the phone**, so both screens say the same.
  Nothing to change.
- **The automatic check for Start over begins from the third measurement, not the fifth**, because its test table is
  shorter. The result it checks is the same.

## Not yet
- **The phone gets the same drawing, zoom, mark and Start over entry in the next phase.** The phone's choices will also
  show at once there.
- **The square can still be empty in three cases:**
  - for a moment the very first time the popup opens, while the drawings load;
  - when one view's example file is missing or damaged, which blanks the drawings of every view;
  - when no view of the guide has a drawing yet.

  These are noted for a later fix.

## Needs you
Nothing.
