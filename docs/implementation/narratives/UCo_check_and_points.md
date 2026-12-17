# Phase UCo_check_and_points: right drawings of open pieces pass the size check, and a missing line can always be placed

## What you can do now
A right drawing of an open piece, like the X-legged table of 17 December, is no longer flagged with "The drawing's position or size differs from the photo". The size check now compares the piece itself, not the AI's canvas: the space between a table's top and its crossed legs counts as part of the piece on both the photo and the drawing, and the margins and shape of the AI's canvas no longer matter. A piece drawn in other proportions, such as half as tall, or moved off-centre, is still flagged. A drawing flagged before this change keeps its warning until you Redraw it or Send it back, which checks it again under the new rule. A flagged drawing with a line that has no place now says both ("…differs from the photo · Floor clearance to place") and offers **Place points**, in the strip, the large view and the AI review's Drawings section; you can still approve it as it is. The Publish window now says how many drawings it sends with lines missing and offers **Check** then.

## Try it yourself
1. Start the app on the dev data:
   ```
   cd apps/desktop && PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev
   ```
2. Open a session whose drawing says "The drawing's position or size differs from the photo" and has a line missing (for example the X-legged table T7-101226 of 17 December).
3. The card says "…differs from the photo · Floor clearance to place". Open it large: **Place points** is the dark button, with Approve beside it.
4. Press **Place points**, put the floor clearance's two points, and press Done. The card no longer names the line; the check's warning stays.
5. Press **Redraw** on that drawing (needs your OpenAI key). The new drawing of the same table is no longer flagged.
6. On another flagged drawing, leave a line missing and open the Publish window. Its drawings line ends with "· 1 approved with lines missing" and offers **Check**.

## Choices made for you
- The open spaces enclosed in a piece count as part of the piece on the photo, as they already did on the drawing. Say so if some piece should be judged by its outline only.
- A drawing of the right shape drawn smaller or larger on the AI's canvas is not flagged; a piece of other proportions still is. Say so if you want size on the canvas to matter again.
- The tolerance: one piece may fill its box up to one and a half times as much as the other. Say a stricter or looser number if right drawings are still flagged or wrong ones slip through.
- On a flagged drawing with a missing line, Place points is the dark button in the large view; Approve stays offered. The small card in the strip keeps no dark button, as for drawings that need points today.
- A flagged card with no reason and a missing line just says "Floor clearance to place".
- Place points sits after Approve (and Use other attempt) and before Send back. Say which order you prefer if not.
- The Publish window counts every drawing it sends with a missing line, whether you approved it earlier or the publish approves it. Drawings that need points are not sent, so they are not counted.
- The Publish window only asks the illustrator when it sends at least one drawing. If the illustrator can't answer, the window shows no such count and the publish goes on.
- "Not on this piece" stays only on drawings that need points.

## Not yet
- The phone: it shows no Place points on flagged drawings.
- Drawings flagged before this change are not checked again by themselves; press Redraw or Send back on each one you want re-checked.
- A piece cut off by the edge of the photo may still be judged by its outline only on that side; watch for it in your next session.

## Needs you
Nothing.
