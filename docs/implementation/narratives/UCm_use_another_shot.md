# Phase UCm_use_another_shot: pick your own photo for a drawing

## What you can do now
Every drawing card now has a **Use another shot** button, except while that drawing is being drawn. You find it in the strip, in the large view and in the item form's AI review › Drawings. It opens the session's photos: Main first, then condition, then unreviewed, each in the session's order. Deleted photos are never listed, and the photo the view uses now is marked **In use**. Pick one and the view is drawn from it straight away, even if automatic drawing is off or the session is published. If that photo already has an AI drawing in this session, the drawing is reused and nothing is paid for. Your choice stays with that view even if you re-order the photos; the card says **Shot chosen by you** and offers **Back to shot N** to return to the container's photo. If you delete the chosen photo or move it to another session, the view goes back to its container by itself.

## Try it yourself
1. Start the app on the dev data:
   ```
   cd apps/desktop && PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev
   ```
2. Open a session that has drawings.
3. On a drawing card press **Use another shot**. The session's photos open, Main first, with the one in use marked "In use".
4. Pick another photo. The card says "Waiting…", then the drawing is made from that photo, and the card says "Shot chosen by you". A photo that was never drawn needs your OpenAI key.
5. Re-order the photos so that another photo fills that container. The view keeps your photo.
6. Press **Back to shot 2** (the number is the card's shot). The view follows its container's photo again.
7. Choose a shot again, then delete that photo. The view goes back to its container by itself, and its drawing shows "Out of date" until it is redrawn.
8. Open the large view, and the item form's AI review › Drawings: the same button is there.

## Choices made for you
- When there is no choice, the card simply carries no chosen photo. Nothing to change unless you see a card wrongly say "Shot chosen by you".
- While your chosen photo is being drawn, the card shows its place in the line ("Waiting · next"). Say so if you would rather it said something else.
- A photo that no longer exists counts as deleted: you can't choose it, and a stored choice for it drops by itself.
- Both buttons tell the app to look at the session again at once, so the old drawing is marked out of date without waiting for anything else.
- Button order: the card's usual buttons first, then **Use another shot**, then **Back to shot N**. Say which order you prefer if not.
- The picker shows 4 square thumbnails per row in the usual dialog, with no new colours, and the large view stays open after you pick.
- The picker's photos are named "Photo 1", "Photo 2", … by where they sit in the list, because the app has no file name to show there. These numbers are not the card's shot numbers. Say if you want the capture time or the file name instead.
- In the item form, the picker is the same one as in the strip.

## Not yet
- The phone: it still shows each view's drawing as before, with no Use another shot.
- After **Back to shot N**, while the container's photo is being drawn, the card shows the old drawing as "Out of date" rather than "Waiting · next". The right drawing arrives by itself. This is how any container change behaves today, and it is noted for a later pass.

## Needs you
Nothing.
