# Phase UCo_check_and_points: a missing line you can always place, and a size check that looks at the piece (draft)

*Draft written at planning (2026-12-17); the reviewer completes it at approval.*

## What you can do now
A drawing the check flagged that also misses a line now says both, for example "The drawing's position or size differs
from the photo · Floor clearance to place", and offers **Place points** as its main button, with Approve still beside
it. You can place the missing line yourself, or approve the drawing as it is; the Publish window then tells you how many
drawings it sends with lines missing ("· 1 approved with lines missing") and offers Check.

The size check no longer compares the AI's canvas with your photo. It compares the piece itself, in its own box, and
counts the open spaces inside the piece (between a table's top and its crossed legs) the same way on both sides. A
right drawing of an X-legged table, even with slightly thicker legs or on a canvas of another shape, is no longer
flagged. A drawing of the wrong proportions (half as tall), one with the open spaces filled in, or one moved off centre
is still flagged.

Drawings flagged before this change keep their warning until their next check: press Redraw or Send back to have them
looked at again. Nothing is redrawn by itself.

## Try it yourself
1. Start the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-uc2/apps/desktop
   PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev
   ```
2. Open a session whose drawing says "The drawing's position or size differs from the photo" and misses a line (the
   X-legged table T7-101226 of 17 December is the example).
3. The card names the missing line and offers Place points. Place the two points and confirm: the card no longer names
   the line.
4. Press Redraw (an OpenAI key is needed): the new drawing of the same table is no longer flagged.
5. Leave a line missing on a flagged drawing and open the Publish window: the drawings line says "· 1 approved with lines
   missing" and offers Check.

## Choices made for you
- The open spaces inside a piece count as part of the piece on the photo, as they always did on the drawing.
- A drawing of the right shape drawn smaller or larger on the AI's canvas is not flagged (the drawing you get is cropped
  to the piece anyway); other proportions, such as half as tall, still are.
- One piece may fill its box up to one and a half times as much as the other before the drawing is flagged.
- On a flagged drawing with a missing line, Place points is the main button; Approve stays offered.
- The Publish window counts every drawing it sends with a missing line, whether you approved it earlier or the publish
  approves it.
- If the illustrator cannot say which drawings miss lines, the Publish window shows no such count and the publish goes
  on.
- "Not on this piece" stays on drawings that only need points.

## Not yet
Nothing else from 17 December is left in this lane.

## Needs you
Nothing.
