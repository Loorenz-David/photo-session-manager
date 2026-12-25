# Phase DS5_delivered_files: Each drawing remembers whether its file is a WebP or a PNG

## What you can do now
Nothing looks different yet. Behind the scenes, every dimension drawing now records what kind of file it is: the
drawings you have today stay WebP, and the new one-sheet drawings coming in a later phase will be PNG. Everything that
handles a drawing file follows that record: the card in the session, publishing to Shopify (a PNG goes up as `.png`,
a WebP as `.webp`, each with its own bytes), finding a file already in the shop after a crash so it is not uploaded
twice, and cleaning up files when a drawing is redrawn or a session is deleted. A PNG file is never deleted while
another drawing still uses it.

## Try it yourself
1. Run this phase's tests (a couple of minutes the first time):
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   cargo test -p psm-testkit --test suite sheet::ds5_files::
   ```
   Ten tests pass.
2. Open the app on your scratch data and look at a session that already has dimension drawings:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager/apps/desktop
   PSM_DATA_DIR=$HOME/psm-sheet-dev npm run tauri -- dev
   ```
   The cards show the same drawings as before.
3. Publish that session to the test store: the drawings arrive as before, named `…-dim-01-….webp`.

## Choices made for you
- A file still in use as a drawing's "other attempt" counts as in use, the same as the drawing itself, so it is never
  cleaned away. Say so if the other attempt should not protect a file.
- The drawings made the present way are recorded as WebP and as not belonging to the new sheet. This changes only when
  the sheet phase starts making PNGs.
- A shop connection that cannot take a drawing's file type refuses it with a message naming the type (Shopify takes
  both).
- An item you confirmed for publishing before this update is sent as WebP, which is what those drawings are.

## Not yet
- No drawing is a PNG yet: the one-sheet drawings arrive in a later phase, and only then will PNGs reach the shop.
- Whether Shopify keeps a PNG's transparent background has not been tried; it is tried once on the test store in the
  publishing phase.

## Needs you
Nothing
