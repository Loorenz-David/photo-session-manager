# Phase NE9_look_section: the Look section in the editor, with live sliders

## What you can do now
The editor's left panel now has a second section, **Look**, under Composition. It starts folded. Its header shows the
photo's look and an amber dot when you have changed the photo by hand. Open it to see the look and where it came from,
then open **Adjust this photo…** for sliders on the whole picture, the piece or the background: Exposure, Contrast,
Highlights, Shadows, Temperature, Tint and Saturation. The picture follows a slider while you drag it, and one Undo
takes back the whole drag. From the same panel you can send the photo back to its look, copy its adjustments to the
other selected photos, or save them as a new look.

## Try it yourself
1. Start the app from the project folder:
   ```
   cd apps/desktop && npm run tauri dev
   ```
2. Open a session, select a photo and press C. In the small tag on the toolbar choose **Native**.
3. In the left panel, under Composition, a folded **Look** section shows the look's name. Open it: you see the look
   and a line saying where it came from.
4. Click **Adjust this photo…** and drag Exposure. The picture follows while you drag. Let go.
5. Press Cmd+Z once: the whole drag is undone.
6. Click **Subject** and raise Contrast: only the piece changes. Click **Background** and lower Saturation: only the
   background changes.
7. The section header now shows a dot. Click **Back to look**: the photo returns to its look and the dot goes away.
8. Select three photos in the grid, open the editor on one, adjust it, and click **Copy to 2 selected**: the other two
   match.
9. Click in a slider's number box, type a value and press Enter. Press Escape in the box: you leave the box and the
   editor stays open.
10. On a photo whose tag shows **Capture One**, the open section says "Adjustments apply to the native rendering".
    **Show Native** switches the tag.
11. Check that framing, straighten and Split still work as before.

## Choices made for you
- Exposure is shown in EV with two decimals and Temperature in kelvin. The other sliders show whole numbers. Tint
  shows its stored unit, so "50" means 5.0. Say so if you want Tint shown in whole tint units.
- When the photo keeps its camera white balance, Temperature and Tint read "As shot".
- **Adjust this photo…** starts closed. It stays open or closed while the window is open and is never saved.
- The look list never offers looks you have removed.
- The link "Colour ranges, curves, detail ›" is hidden until the Looks settings page exists.
- **Copy to selected** copies to every selected photo except the one you are editing.
- **Save as look…** asks for the name in a small box under the buttons. Enter or Save confirms. Escape or Cancel
  closes the box.
- While a change is being rendered, the editor stays on Native and keeps showing the last native picture. It does not
  briefly switch back to Capture One's picture.
- The line saying where the look came from is worked out when the photo is read, as agreed in the previous phase.
- The section stays empty on a shot that is still arriving, until the photo has been read.

## Not yet
- For now the look list shows only the photo's current look. Choosing among all your looks arrives with looks
  management.
- The panel can't yet warn you when the app can't tell the piece from the background. In that case piece and
  background adjustments won't apply.
- Clean-up, the Perspective row and the phone come in later phases.

## Needs you
Nothing.
