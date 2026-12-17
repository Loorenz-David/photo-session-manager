# Phase UCl_views_never_wait: no view stays "waiting" when its shot is there (draft)

*Draft written at planning (2026-12-17); the reviewer completes it at approval.*

## What you can do now
A drawing card no longer says "waiting for shot 3" when shot 3 is already in its container. When you add or change a
view in Settings › Dimensions, or choose a template after taking the shots, the new view gets the drawing its photo
already has, with its own lines, and no new drawing is paid for. If that photo's drawing failed, the card says Failed
with the reason, and Redraw is there. While a new photo's preview is still being made, the card says "Preparing shot
2…"; "Waiting for shot 2" now only means the container is empty. Changing a template (its shots, presets or order) makes
the illustrator look at that item type's sessions, as a guide change does. The views left waiting on 17 December come
right by themselves after the update.

## Try it yourself
1. Start the app on your dev data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-uc2/apps/desktop
   PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev
   ```
2. Open a session whose drawings are done. In Settings › Dimensions › Views add a view on a shot that is already taken.
3. Back in the session, the new view's card waits a moment, then shows the same drawing with its own lines.
4. Take a new shot into an empty container: the card says "Preparing shot 2…", then the drawing starts.
5. With automatic drawing off (Settings › Illustrator), a view whose shot is in place says "Shot 2 is ready" and offers
   Draw.
6. Open a session that was stuck on "waiting for shot 3" on 17 December: its drawing is there.

## Choices made for you
- A view whose shot is in place but that is not drawn by itself (automatic drawing off, a published session, or a photo
  already tried) says "Shot N is ready" and offers Draw. Say which words you prefer.
- A view added to a photo whose drawing failed shows that failure at once and is not retried by itself; Redraw retries.
- The automatic placing of a new view is tried once per app start.
- Every template change, not only shots, presets and order, makes the illustrator look at that item type's sessions
  (looking costs nothing).

## Not yet
"Use another shot" comes in the next phase.

## Needs you
Nothing.
