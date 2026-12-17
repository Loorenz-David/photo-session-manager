# Phase UCk_cutout_second_look: a second look when you are in the shot (draft)

*Draft written at planning (2026-12-17); the reviewer completes it at approval.*

## What you can do now
When you stand at the side of a shot with the remote, the illustrator no longer gives up with "Could not find the
piece in the photo". If it finds nothing inside the photo's framing, it looks again at the framed area alone, finds the
piece there and draws it. Only when that second look also finds nothing does the drawing fail. A shot that worked
before works exactly as before, and no extra paid call is made.

## Try it yourself
1. Start the app on your dev data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-uc2/apps/desktop
   PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev
   ```
2. Open a session from 17 December whose drawing failed with "Could not find the piece in the photo" (a bookshelf or
   sideboard where you were in the picture).
3. Press Redraw on that drawing (an OpenAI key is needed). After a moment the drawing appears; no re-shoot needed.
4. Draw a shot where you were not in the picture: it behaves as before.

## Choices made for you
- The second look also runs when the first look found no object at all, and never when the photo has no framing (it
  would look at the same whole photo again). Say "always look twice" to change this.
- A tap on the piece outside the framing is not used for the second look (the framed area does not contain it).
- The research record says which look found the piece ("…found on the framed area").

## Not yet
Choosing another shot for a view yourself comes in a later phase of this lane.

## Needs you
Nothing.
