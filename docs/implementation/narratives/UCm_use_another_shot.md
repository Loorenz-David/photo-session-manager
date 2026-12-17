# Phase UCm_use_another_shot: Use another shot (draft)

*Draft written at planning (2026-12-17); the reviewer completes it at approval.*

## What you can do now
Every drawing card (the strip, the large view, and the item form's AI review › Drawings) has **Use another shot**,
except while it is drawing. It opens the session's photos, Main first, then condition and unreviewed, with the photo in
use marked. The photo you pick becomes that view's photo and is drawn at once (if it already has a drawing in this
session, that drawing is re-placed for the view; no new drawing is paid for). Your choice stays for that view even when
you re-order or retake the container's shot; the card says "Shot chosen by you" and offers **Back to shot N** to follow
the container again. If you delete the photo you chose, the view goes back to its container by itself. This is on the
Mac only; the phone shows the view's drawing as before.

## Try it yourself
1. Start the app on your dev data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-uc2/apps/desktop
   PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev
   ```
2. Open a session with drawings and press **Use another shot** on a card. The photos open, Main first.
3. Pick another photo (an OpenAI key is needed if it has no drawing yet): the card says "Waiting…", then shows the new
   drawing and "Shot chosen by you".
4. Re-order the photos so another photo fills that container: the view keeps your photo.
5. Press **Back to shot 2**: the view follows its container again.
6. Choose a shot again, then delete that photo: the view goes back to its container by itself.

## Choices made for you
- Use another shot draws at once even with automatic drawing off or on a published session (you asked for it).
- In the picker, photos keep the session's order inside each group.
- Back to shot N draws the container's photo at once (re-placing its drawing when it has one).
- The picker uses the app's usual dialog and thumbnails.

## Not yet
Nothing of this lane is left for later.

## Needs you
Nothing.
