# Phase ID2_guide_runs_strip: dimension drawings appear in your sessions

## What you can do now
Each item type can now have a dimension guide. The guide lists which measurements to show, which shot each view is
drawn from, and where each line goes. Once a session's shot has its Capture One preview, the app draws that view by
itself. It sends the photo to the image model, checks the result and places your lines. The numbers come from the
item's form. The drawing appears in a new **Dimensions** strip in the session. When you change a measurement, the
number on the drawing changes at once and costs nothing. From the strip you can Approve, Redraw and Remove a drawing.
Every call and its cost shows in the research record, and the calls count against the same day limit as research.

## Try it yourself
Uses your real model key from Settings → Research. **Each drawing costs about $0.07–0.08** (one image edit plus one
check; a retry doubles it).
1. Save the text below as `~/Desktop/dining_chairs_guide.json`. Use your shop's Dimension field keys: the import
   refuses a key it does not know and tells you which one. Put your seat-height field's key in place of
   `custom.seat_height_dimension`.
   ```json
   {"dimensions": [
      {"key": "custom.width_dimension", "required": true},
      {"key": "custom.height_dimension", "required": true},
      {"key": "custom.seat_height_dimension"}],
    "views": [
      {"name": "Front", "shot": 1, "lines": [
        {"dimension": "custom.width_dimension", "rule": "extent", "side": "bottom"},
        {"dimension": "custom.height_dimension", "rule": "extent", "side": "right"}]},
      {"name": "Side", "shot": 2, "lines": [
        {"dimension": "custom.seat_height_dimension", "rule": "spots",
         "a": {"spot": "top of the seat at its front edge"}, "b": "floor", "side": "right"}]}]}
   ```
2. In Terminal, from the illustrator folder of the repository (the Dining chairs shooting template must have shots 1
   and 2):
   ```sh
   cargo run -p psm-research-tool -- guide-set --data-dir "<your data folder>" --item-type "Dining chairs" --file ~/Desktop/dining_chairs_guide.json
   ```
3. Start the app, open a Dining chairs session, take shot 1 and wait for Capture One's preview.
4. A few seconds later a **Dimensions** strip appears below Condition. Front shows "Drawing…", then the drawing with
   its width and height lines and your numbers. Side says it is waiting for shot 2 until you take it.
5. Change the width in the form. The number on the drawing changes at once.
6. Press **Approve** (a check mark appears). Then press **Redraw**: a new drawing comes and needs approving again. Then
   press **Remove**, which asks first.
7. Open Settings → Research. The record shows the drawing's calls and their cost.

## Choices made for you
- **A failed or cancelled drawing is not retried by itself.** This is what the fix changed. Before it, a drawing that
  produced nothing was started again about every second, and with a key each attempt cost money until the day limit
  was used up. Now the app tries each photo once. After that, only you start it again, with Redraw. A new photo in the
  shot is still drawn automatically. Say so if you want one automatic retry.
- The drawing waits its turn behind a running research run and goes ahead of waiting ones. Only one call runs at a time.
- A drawing is made once per photo, not once per view. Views shot on the same photo share one drawing and its calls.
- When the model cannot be used (no key, offline, day limit, cost limit, a failed call), you get a plain drawing made
  from the photo's cut-out, with the reason shown. You never get nothing unless the cut-out itself fails.
- A drawing whose check could not run is shown as "needs check", never as checked. Only your Approve can make it
  publishable.
- The app waits 1 second after the preview is ready before it starts, counted from when it heard about the change. To
  change the wait, ask for a different `quiet_seconds`.
- A value change redraws only the numbers. It costs nothing and keeps your approval.
- Swapping to the other attempt, or drawing a removed view again on the same photo, keeps your approval. A new drawing
  clears it.
- Corrections are counted per calendar day, by when each correction started.
- When a drawing is redrawn or removed, its old image files are deleted at once if nothing else uses them. Deleting a
  session or clearing an item's data deletes its drawings too. Kept guide drawings are never touched.
- Drawings never appear in the research lists or the sessions overview.

## Not yet
The Settings screens for the guide and the illustrator, the full Dimensions strip (placing points by hand, the Send
back box, keeping a drawing as the guide's reference, cancelling a view's first drawing), and sending drawings to the
shop. Until the guide screen comes, the guide is set with the file above.

## Needs you
Nothing.
