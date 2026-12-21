# Phase NE17_perspective_compose: squaring up a table top in the editor

## What you can do now
- In the editor, the Composition section has a new **Perspective** row. Press **K**, or click **4 points**, and four handles appear on the photo.
- Drag the handles onto the corners of a flat surface, such as a table top or a drawer front, then press **Apply**. The surface becomes a true rectangle.
- If its proportions look slightly off, an **Aspect** slider fine-tunes them. **Clear** removes the perspective again.
- Afterwards, straightening, cropping and Split all work on the squared picture, and the framing can't wander into the empty area the squaring leaves.
- Every place that shows the photo shows it squared: the stage, the grid tiles, the Split previews, the output preview and the phone.
- On the phone you can re-frame a squared photo, but you can't place the points there.

## Try it yourself
About 6 minutes.
1. Start the app on your test data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager/apps/desktop
   PSM_DATA_DIR=$HOME/psm-native-dev npm run tauri -- dev
   ```
2. Open a top-down photo of a table top in a session developed natively.
3. Press C, then **K** (or click **4 points** in Composition). Four handles appear.
4. Drag them onto the table top's four corners.
   - The loupe helps with precision.
   - The arrow keys move the selected handle 1 pixel, or 10 pixels with Shift.
   - If the corners cross or the shape is impossible, the outline turns to the warning colour and Apply is greyed out.
5. Press **Apply** (or Return). The top becomes a rectangle. If it looks too wide or too tall, press K again and move **Aspect**.
6. Straighten, crop and Split as usual. Close the editor: the grid tile shows the squared, framed photo. Export it and open the file.
7. Open the same photo on the phone. It shows squared, and re-framing works.
8. Press Cmd+Z: the perspective goes away in one step.
9. Open a Capture One photo in the editor. The **4 points** button is greyed out and tells you to develop the photo natively first.

## Choices made for you
- **The Perspective row is the last row in Composition.** The design board shows it above Centre / Reset / Done. Say "move the Perspective row up" if you prefer the board's place.
- **The framing stays 2 pixels inside the usable area,** so the Mac never rejects a crop the editor sends. Say so if you need to frame right to the very edge.
- **When a photo already has a perspective,** pressing K shows the original, unsquared photo with your earlier corners, so you can adjust them.
- **The arrow keys move a handle by screen pixels** of the picture as drawn, the same unit as the framing nudge.
- **The corners can be placed in any order.** The app sorts them as you see them: top-left, top-right, bottom-right, bottom-left.
- **The photo is not darkened outside the four corners.** The handles are round, and the loupe follows the handle you are moving. Say "dim outside the corners" if you'd like that.
- **Return applies the corners** while you are placing them. Escape, or K again, leaves without saving.
- **Saving a perspective doesn't wait for a framing save that is still in progress.** In rare cases, changing the framing and pressing Apply at the same moment can show "Not saved"; pressing Apply again fixes it.
- **On the phone, the crop is held inside the usable area while you drag.** It is not corrected only after you let go.
- **The fix round added the missing link to the phone.** The Mac now sends each photo's perspective to the phone together with its framing, and sends nothing extra for photos without one. Before this, the phone would have shown a squared photo unsquared, with its crop in the wrong place.

## Not yet
- The colour chart dialog, which reuses these four handles, comes in a later phase.
- Framing beyond the photo's edge, filling the empty corners, comes later.
- The automatic checks don't cover undo (step 8). It relies on the Mac's history from the previous phase, so please confirm it in your try-out.

## Needs you
Nothing.
