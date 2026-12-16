# Phase UCc_illustrator_accuracy: Fewer lines left to you, and drawings that sit centred

## What you can do now
The illustrator places more lines by itself. For an extending table, the AI is now told how many leaves to find. Its
answer counts even when it describes the side in its own words, like "top, left to right". When it sees the leaves as
one block, the block is split by your measured leaf lengths. Your measurements also check the AI's points: once a view
has a line placed from the outline (for example Width by Extent) with a value in cm, any line the AI placed that is
more than 8 % off your measurement is corrected. A straight line where the AI found only one end gets its other end at
your measured length. Points you placed by hand are never changed. A new drawing is cut to the piece with a small even
border, so the piece sits centred in its square. When the app cannot find the piece in the photo, it stops before any
AI call and says **Could not find the piece in the photo**. A drawing whose piece is clearly shifted, or clearly a
different size from the piece in the photo, is held for your check. The Views assistant in Settings now suggests the
clearer setups, and a small command lists the guide lines you might want to change.

## Try it yourself
1. Start the app on the test data (an OpenAI key is needed for steps 2–4):
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-uc-illustrator/apps/desktop
   PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev
   ```
2. Open an extending-table session whose Extended shot is taken and press **Redraw** on the Extended view. The leaves
   should be placed by themselves more often, and a single block is split by your leaf lengths.
3. On dining chairs, enter Width and Seat depth as cm values, then press **Redraw**. Seat depth should land where your
   tape says. This needs a view whose Width line uses the Extent rule (step 5 shows which views do not).
4. Look at a new drawing: the piece sits centred in its square. On a photo where the piece cannot be found, the card
   says **Could not find the piece in the photo** (Failed, with Redraw) instead of drawing the whole room.
5. To see which of your guide lines differ from the suggestions, run this in Terminal. It only reads. Nothing is
   changed:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-uc-illustrator
   cargo run -p psm-research-tool -- guide-advice --data-dir $HOME/psm-tape-dev
   ```
   It prints lines like `Dining Chairs · Front · Width: use Extent (…)`. If you agree, change those lines in
   Settings › Views. For your real data, use
   `--data-dir "$HOME/Library/Application Support/com.loorenz.sessionmanager"`.

## Choices made for you
- Only lines placed from the outline (Extent, Gap) set the scale. Lines the AI placed and lines you placed never do.
  Say "let my own points set the scale" to change this.
- Which end stays when a line is corrected: a floor end first, otherwise the end farther from the piece's centre (on a
  tie, the first end). Say which end you trust more to change it.
- Only values entered as plain cm numbers count. An old value stored with a unit (like "50 CENTIMETERS") gives no
  scale and no correction. Say so if your older items should count too.
- The corrections also apply when a value changes on a drawing that already exists, so a line can move without a new
  drawing. Only a new drawing writes the change to the log. Say "only correct on a new drawing" to change this.
- A block of leaves is split only when exactly one block came back and two or more leaves were expected. The split
  uses the same cm numbers the labels show. Any other mismatch is left for you, as before.
- The border around a centred drawing is 4 % of the piece's longer side, white where the picture ran out. Both drawn
  attempts are cropped, and so is the code drawing when the local drawing is on.
- Drawings made before this phase keep their canvas. Only new drawings are centred.
- The app lists suggestions for your guides instead of changing them. The list reads your main guides only, not
  guide sets. Say "include guide sets" if you set up chairs or tables in a set.
- The "shifted or different size" check holds a drawing when its centre is more than 10 % off, or its fill differs by
  more than 25 %. It never retries the drawing by itself. Watch for drawings held with "The drawing's position or
  size differs from the photo" that look right to you. If they come often, say so: the size check may be sensitive to
  the shape of the picture the AI sends back.

## Not yet
- Drawings in the AI review tab come in the next phase, and framing a drawing by hand comes after that.
- The guide changes are suggestions only. Your saved guides stay as they are until you change them in Settings › Views.

## Needs you
Nothing.
