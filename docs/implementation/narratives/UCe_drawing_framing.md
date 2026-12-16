# Phase UCe_drawing_framing: Frame a drawing like a photo

## What you can do now
A drawing's large view now has **Frame**, in the Dimensions strip and in the form's AI review. It opens the same
framing tool you use on photos (turn, flip, straighten, crop, the same handles and gestures), over the drawing alone
without its lines. **Done** keeps the framing and redraws the drawing at once. There is no AI call and no "Drawing…".
The outline lines are placed again on the framed drawing, and the points already placed move with it, so the lines and
numbers stay sharp and level. **Cancel** changes nothing. **Reset framing** puts the drawing back as it was drawn.
Every place that shows the drawing shows it framed: the card, Place points, the measuring page, Keep as guide and what
goes to Shopify. A new drawing (Redraw, a new run, Use other attempt) comes back unframed. Framing a drawing of a
session you already published counts as "Dimension drawing redrawn", and the next publish sends the framed drawing.

## Try it yourself
1. Start the app on the test data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-uc-illustrator/apps/desktop
   PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev
   ```
2. Open a session with a drawing, open the drawing large and press **Frame**.
3. Turn it, straighten it a little, drag a crop handle in, press **Done**. The drawing comes back framed with its lines
   and numbers, at once.
4. Press **Frame** again and then **Cancel**: nothing changes. Press **Place points**: you place on the framed drawing.
5. Press **Frame**, then **Reset framing**: the drawing comes back as drawn.
6. Press **Redraw**: the new drawing comes back unframed.
7. Open the product form's **AI review**, open a drawing under **Drawings** that needs a check: **Frame** is there and
   the tool opens over the photos on the left of the form.
8. On a session you already published, frame a drawing: the session shows "Dimension drawing redrawn" among its changes.

## Choices made for you
- **Frame** is offered only on drawings that are to check, need a check or need points. Out-of-date and failed
  drawings don't get it, because redrawing them would change their state. Say so if you want to frame those too.
- After you press Done, every outline line is placed again from the model's answers. So if a crop cut off a point and
  you later widen the crop or reset it, that line comes back by itself. Approval is cleared only when the crop makes the
  drawing newly need points.
- If the crop cuts off part of a line, the model's parts for that line are dropped and your own points (or the line's
  rule) take over. A point you placed that falls outside the crop is not used while the crop stays.
- Where straightening uncovers a corner, it stays empty (the drawing's background shows), not white or stretched.
- A framing has no history of its own. There is no "re-frame" reminder like photos have.
- In the tool, Return means Done and Esc means Cancel. The tool's single-letter shortcuts are off, because the large
  view keeps the workspace's keys away from the photo underneath.
- Loupe, Snapping and Copy/Paste framing work as they do on photos. A pasted Split framing comes in as a single frame.

## Not yet
- I believe the framing tool (and the photo tool it reuses) shows **a quarter turn combined with Flip** upside down
  compared with the result after Done. Other turns and flips match. I found this by reading the code and did not run
  it. Please check it once: on a photo, turn right once, flip, press Done and compare the output with what the tool
  showed. It is written down for a fix that covers photos and drawings together.
- If the app stopped in the split second after Done, the drawing could keep its old picture with the new framing stored
  until its next redraw. Written down for later.

## Needs you
Nothing.
