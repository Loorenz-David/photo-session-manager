# Phase SC9_cleanup_in_editor_and_shooting: Clean-up in the editor, and taking the wide plate from a session

## What you can do now
When you open a photo in the editor, the **Look** section now has a **Clean-up** block. It says in one sentence what
was done ("2 rollers removed (surrounding floor)", "Background evened", "Nothing to clean"…) and has a switch to turn
clean-up off for that photo, **Show changes**, **Mark roller**, and an **Even background** switch that follows the studio
setting until you change it for this photo. Press **H** (or the new toolbar button) to outline every place clean-up
changed, each labelled with how it was done. If a roller was missed, **Mark roller** lets you drag a box over it. Photos
the app is unsure about carry a small **Check clean-up** mark on their tile, and the publish window lists them but still
lets you publish. The session's **⋯** menu now has **Take wide plate** (or **Retake wide plate**), and while it waits the
workspace says "Next shot is the wide plate…" with a Cancel button.

## Try it yourself
About 12 minutes, best on the studio's first day, with the camera tethered and rollers at hand.
1. Open Terminal and start the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager/apps/desktop
   PSM_DATA_DIR=$HOME/psm-native-dev npm run tauri -- dev
   ```
2. Open a session that develops natively. Open its **⋯** menu and choose **Take wide plate** (or **Retake wide plate**).
   Above Main images you read "Next shot is the wide plate…". Zoom out, empty the set and shoot once: the line goes, no
   photo is added, and the menu now reads **Retake wide plate**.
3. Put a piece on rollers and shoot a few photos (on the tripod, hand-held, one close-up). Wait a few seconds after each
   arrives.
4. Open a photo (C), open **Look**: the clean-up sentence says what was done. Press **H**: the changed places are
   outlined with "Surrounding floor" (or "Marked by you"). Press **H** again to hide them.
5. If a roller was missed: **Mark roller**, drag a box over it; it shows with a small × to remove it. Press Esc to leave.
6. Turn **Clean-up** off and on again. Flip **Even background**, then click **Use the studio setting**.
7. If a tile shows **Check clean-up**, hover it to read why; open Publish: the photo is listed, and Publish still works.
8. Classify a photo as Condition, or open a Capture One photo: the block is shown greyed out.

## Choices made for you
- The sentence never mentions "things outside the set replaced" yet, because the app does not count those yet; it will
  once the outside-the-frame work comes. Say "count the outside replacements now" to have that added earlier.
- Marks you drew are remembered with their × only while the app stays open; after a restart they still work but you
  cannot remove an old mark until you mark that photo again. Say "keep marks removable after a restart" to have the app
  read them back.
- A session counts as "native" (so it offers the wide plate) when its photos develop natively; an empty session follows
  your Mac's setting for new sessions. Say so if you want the entry always shown.
- While nothing has been decided for a photo yet, the sentence reads "Not cleaned yet".
- Outlines are dashed violet for what the app found and blue for what you marked, with the label underneath; the
  wide-plate line sits above Main images in every session.
- Mark roller is greyed out until your studio set has at least one roller kind; with several kinds you pick one first.
- Show clean-up stays on when you step to the next photo.

## Not yet
- The phone's clean-up controls.
- Filling in what lies outside the set's frame.
- Whether rollers are really removed well on your pieces is judged in the try-out above; the tuning numbers live in
  Settings › Studio set › Advanced.

## Needs you
Nothing.
