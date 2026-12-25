# Phase DS6_waiting_for_sizes: A drawing is made only when the app knows the view's size

## What you can do now
The app no longer pays for a dimension drawing it could not draw to size. A view whose size you have not confirmed says "Set up this view in
Settings › Views". A view without its photo says "Waiting for shot 2", and one without its values says "Waiting for measurements: Height,
Depth". When the last thing arrives, from the product form, the tape, a count or Settings, the drawing starts by itself, once. A finished
drawing that loses one of its values keeps its picture and your approval but is not sent to the shop; type the same value again and it is ready as before.

**You will notice this at once:** in every session not yet published, a view whose size is not confirmed asks to be set up, and its finished
drawings are not sent until you confirm the size. Sessions already published keep their drawings.

## Try it yourself
1. Open the app on your scratch data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager/apps/desktop
   PSM_DATA_DIR=$HOME/psm-sheet-dev npm run tauri -- dev
   ```
2. In Settings › Views, confirm the size of a side view as Depth × Height.
3. Open an unpublished session of that type, leave Depth empty, and take the side view's shot. The card says "Waiting for measurements: Depth".
4. Press Draw on it: you get the same sentence, and nothing is drawn or paid.
5. Type the depth. The drawing starts by itself shortly after. This one uses the paid drawing service, as always.
6. When it is finished, clear the depth: the card waits again and keeps its drawing. Type the same depth: it is ready again.

## Choices made for you
- A drawing you removed stays "removed" and never says it waits. Say so if it should show what is missing.
- In an already published session, the cards look as before, but Draw, Redraw and Send back still ask for a size that is missing. Say so if they should work there without one.
- "Use the other attempt" is also refused while a view waits, because it starts a run. Say so if you want it allowed.
- "Back to shot N" works while a view waits: it goes back to that shot, clears the points you placed and your approval, and draws when the value
  comes. With automatic drawing off, you press Draw. Say so if it should be refused instead.
- When one photo serves two views and only one can be drawn, the questions about the other view's points are asked in the same run, so its drawing can be
  finished later without drawing the photo again. Say so if they should wait.
- A view with neither a shot number nor a chosen shot shows what it showed before. Say so if it should ask for a shot.

## Not yet
- The even, side-by-side sheet: drawings still look the old way until the next phase.
- The final look of these cards and a link from the card straight to Settings.
- If you publish a session while one of its drawings is held back, a second publish of that session can send that drawing. This is noted for the next phase.
- If you move points or the framing on a finished drawing while it waits, its picture disappears until the value is back. This is noted too.
- Do not install this on the work Mac yet: the plan is to install only once the sheet phases are finished, and to confirm the views' sizes first.

## Needs you
Nothing
