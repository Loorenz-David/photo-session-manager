# Phase CR7_simple_view_and_frame_position: a clean live view, a double-tap back to the start, and a crop you can move

## What you can do now
- **Simplified view.** On the phone, the ⋯ menu has a new **Simplified view** switch below Guides. It is off at first,
  and the phone remembers your choice. When it is on, the live picture has no words on it: no TEMPLATE / LIVE · LOCKED /
  FREE SHOT label, no exposure, no Left / Right labels, no AF LOCKED, and no template name. You keep the picture, your
  guides, the split's middle line, the opacity percentage while your finger slides, a camera problem while it lasts, and
  the focus circle until the camera has focused. Holding a photo in the Preview also shows no TEMPLATE label, and its
  slider shows only the percentage.
- **Double-tap back to the start.** On the live screen a double-tap, locked or not, puts the template opacity back to
  35 % and shows the template at full strength again. If live was locked, it unlocks as before. A single tap changes
  nothing new, and a single tap while locked still focuses.
- **Move a shot's crop.** In Settings → Shooting templates, a zoomed shot's crop can be dragged over the example. The
  result picture follows your finger, and the position is saved when you let go. The photo that fills that shot gets the
  same crop: when it arrives, when its size is only known later, after "Back to template", and after redo. On the phone,
  the template picture and the live picture show that crop too, and a tap to focus lands where you tapped. Templates you
  have not touched keep their centred crops.

## Try it yourself
1. Ask me to build the app from this branch for the work Mac (the camera helper built for the real camera, as for the
   last phase). Then start it:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-corrections/apps/desktop
   npm run tauri -- dev
   ```
2. **Simplified view.** On the phone, open ⋯ and switch **Simplified view** on.
   - Hold for live, lock it, and look at a split shot: only the picture, your guides and the middle line are left.
   - Slide sideways: only the percentage shows while your finger moves.
   - Turn the camera off for a moment: "Camera not connected" shows only while it lasts.
   - Switch Simplified view off: the screen is as before.
   - Close and reopen the phone app: your choice is kept.
3. **The focus circle.** In Simplified view, lock live and tap to focus. The circle shows until the camera has focused,
   then goes away. Tap somewhere else: it shows there until the camera has focused again.
4. **Double-tap.** Slide the template opacity to about 70 %.
   - Double-tap without locking: the template shows fully, and your next hold shows it at 35 %.
   - Lock live, slide again, then double-tap: live unlocks and the opacity is back at 35 %.
   - A single tap changes nothing.
5. **Moving a crop.** On the Mac, open Settings → Shooting templates. Pick a type, zoom a shot to about 30 %, and drag
   its crop to the left.
   - The result picture follows.
   - Quit and reopen: the crop is where you left it.
   - Clicking the picture without dragging still lets you replace the photo.
6. **The photo and the phone.** Open an item of that type and shoot that shot.
   - Before you shoot, the phone's template picture and live picture show the same moved crop.
   - A tap to focus lands where you tapped.
   - The photo that arrives is cropped where you dragged, also after "Back to template".
   - A template you did not touch still shows centred crops.
7. Note the clock time of anything that looks wrong, and bring back that day's log:
   ```
   ~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log
   ```
8. To run this phase's automated checks:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-corrections
   cargo test -p psm-testkit --test suite -- cr7_frame_position:: t2_template_placement::
   cd apps/desktop && npx vitest run src/phone src/features/settings
   ```

## Choices made for you
- In Simplified view the template's own name label (for example "TEMPLATE · BACK") goes too, because you asked for no text on the
  picture. Say "keep the template name in simplified view" to bring it back.
- Simplified view has no button to clear the focus point: a new tap moves it, and changing shot or Retake clears it, as
  before. Say "add a Clear focus button to the ⋯ menu" if you want one.
- "Holding live in the Preview" was read as holding a photo in the Preview, where the template shows through (the
  Preview never shows live). There the TEMPLATE label and the slider's word go. Say so if you meant something else.
- The double-tap counts any two quick taps close together, so a long hold released and tapped again within 0.3 s also
  resets the opacity to 35 %. This is harmless. Say "only short taps count" to change it.
- Choosing Simplified view gives the same short buzz as choosing guides.
- A crop moves only when you drag it by the crop itself, and only once the shot is zoomed. A movement under 3 pixels
  still counts as a click (Replace photo). The saved position is rounded to whole percent. Say "drag anywhere on the
  example" to change where a drag can start.
- The crop's position is stored as a share of the room the zoom leaves, so it can never fall outside the picture.

## Not yet
- The Mac's session view (empty shots) and the Template window still show the example without the crop, as before.
- Property rules for templates (different shots for items with given properties) come in a later phase.
- One rare case: if you move the zoom slider and finish a crop drag within a third of a second, the crop can jump back
  to where it was. Drag again and it stays. This is recorded for a later fix.

## Needs you
Nothing.
