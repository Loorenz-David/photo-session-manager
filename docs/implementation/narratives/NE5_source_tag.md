# Phase NE5_source_tag: a tag on the Adjusted pill that switches between Capture One's picture and the app's own

## What you can do now
The Original / Adjusted pill under the photo now has a small tag after "Adjusted" that says which picture you are looking at: "Capture One" or "Native" (the app's own rendering). When a photo has both, the tag is clickable and switches the big picture between them. The choice holds for the whole window: after you pick Native, every photo that has a native picture shows it, and a photo without one shows Capture One's with a plain tag. The editor has the same tag at the end of its toolbar; switching there changes the picture under the frame but never moves the frame. Nothing else changes: thumbnails, export, publish and the phone still use Capture One's pictures, and the choice is forgotten when you close the window.

## Try it yourself
1. Start the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager/apps/desktop && npm run tauri -- dev
   ```
2. Shoot or import two photos into a session and wait a few seconds, so the app can make its own picture of each.
3. Select a photo. The pill under the picture reads "Adjusted · CAPTURE ONE".
4. Click "CAPTURE ONE". The picture changes to the app's own rendering and the tag reads "NATIVE". It looks flat and low in contrast for now: the tone curve and looks come in later phases. Click again to go back.
5. With Native chosen, step to a photo taken before this update. It shows Capture One's picture, and its tag is plain text. Step back and Native shows again.
6. Press Space to see the Original: the tag stays, greyed out, and clicking it does nothing.
7. Press R to open the editor. The same tag is at the end of the toolbar and switches the editor's picture; the frame and its handles stay where they are.
8. Export the session: the files are the same as before (Capture One's).

## Choices made for you
- The tag is a small, muted, capitalised label inside the pill; in the editor it sits at the end of the toolbar. Say "make the tag stand out more" to change it.
- Grid thumbnails show no sign that a native picture exists. Say "mark photos that have a native picture in the grid" if you want one.
- The tag appears a moment after you select a photo, once the app knows which pictures the photo has. It does not guess in the meantime, and a photo still arriving has no tag. Say "show the tag straight away" to change it.
- In the window, the Capture One picture is the same one the photo already showed. Nothing to decide.
- When the app's own picture is out of date (its settings changed and a new one is still being made), the old one is never offered; the tag stays on Capture One until the new picture is ready. Nothing to decide.

## Not yet
- Photos taken before the previous update, copies made with "Copy to session", and brought-back photos have no native picture yet, so their tag cannot switch. A later phase makes their pictures.
- Looks, adjustments and the tone curve come later, so the native picture looks flat for now.
- Choosing which picture is actually used for export and publishing comes in later phases. This tag only changes what you see.
- The phone keeps showing Capture One's pictures.

## Needs you
Nothing.
