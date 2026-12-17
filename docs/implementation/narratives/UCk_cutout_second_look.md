# Phase UCk_cutout_second_look: a second look when you are in the shot

## What you can do now
When you stand at the side of a shot, a drawing no longer gives up with "Could not find the piece in the photo". If the
illustrator finds nothing inside the photo's framing (usually because you were the only thing it saw), it looks again
at the framed area alone, finds the piece there, and draws it as usual. A drawing only fails when this second look
finds nothing either. Drawings that already failed this way come right when you press Redraw, with no re-shoot. Shots
where you were not in the picture draw exactly as before, and no extra paid call is made.

## Try it yourself
1. Start the app on your dev data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-uc2/apps/desktop
   PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev
   ```
2. Open a session from 17 December whose drawing failed with "Could not find the piece in the photo" (a bookshelf or
   sideboard where you were in the picture).
3. Press **Redraw** on that drawing (an OpenAI key is needed). After a moment the drawing appears.
4. Optional: open the run's research record (Settings › Research › Export research for today). Its cut-out step reads
   "…found on the framed area".
5. Optional: the app's log has one line for each second look:
   ```
   grep "illustrator.second_look" ~/Library/Application\ Support/com.loorenz.sessionmanager/logs/psm.*
   ```
6. Draw a shot where you were not in the picture: it behaves as before.

## Choices made for you
- The second look also runs when the first look found no object at all. It never runs when the photo has no framing,
  because it would look at the same whole photo again. Say "always look twice" to change this.
- If you tapped the piece outside the framing, that tap is not used for the second look, because the framed area does
  not contain it.
- The framed area is cut out exactly the way the research copies are cropped. The only difference is a framing that
  starts at the photo's very edge, which becomes a one-pixel strip instead of nothing.
- The framed area is looked at from a temporary lossless copy, which is deleted as soon as the look is done.
- When both looks find nothing, the research record names both counts, for example "no object inside the framing (1
  seen), nor on the framed area (0 seen)". If the second look itself breaks (for example Apple Vision is busy), it
  counts as "0 seen". Say "show the second look's error" if you want that told apart.
- A second look that finds the piece reports how many objects it saw in the framed area, not on the whole photo.

## Not yet
Choosing another shot for a view yourself, and cards that stop saying "waiting" when the shot is already there, come
in the next phases of this lane. The cut-out itself (Apple Vision) is unchanged. The automated tests never use it, so
the try-out above is the first check against your real photos.

## Needs you
Nothing.
