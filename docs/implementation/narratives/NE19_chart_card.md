# Phase NE19_chart_card: calibrating the camera from a colour chart

## What you can do now
Settings › Looks now has a working **Camera baseline** card. Each camera shows "Calibrated <date> · ΔE mean … · max …", or "Not calibrated". The **Calibrate from chart…** button opens a dialog with three steps. First you pick the chart photo from the open session. Then you drag four handles onto the chart, and 24 small squares show exactly where the colour is read. Finally **Measure** shows how close the colours come to the chart's own: the mean and maximum ΔE, a line saying whether that meets the target, and every patch side by side (the chart's colour next to the measured one). **Save as this camera's baseline** saves the result, and from then on the unpublished photos from that camera use it.

## Try it yourself
About 6 minutes. You need a photo of the ColorChecker Classic in a natively developed session. Any chart photo will do for checking the steps; the real figures come on the chart day.
1. Start the app on your test data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager/apps/desktop
   PSM_DATA_DIR=$HOME/psm-native-dev npm run tauri -- dev
   ```
2. In a native session, shoot the chart under the studio light. It should fill about a third of the frame, with no glare. Keep that session open.
3. Go to Settings › Looks › Camera baseline and click **Calibrate from chart…**. Pick the chart photo. Capture One photos are greyed out and say "Develop it natively first".
4. Drag the four handles onto the outer corners of the 24 colour patches, not onto the card's edge. Start at the brown patch (dark skin) and go clockwise. Each of the 24 small squares should sit inside its patch. The arrow keys move the selected handle by 1 pixel, or by 10 pixels with Shift.
5. Click **Measure**. Read the mean and max ΔE. The target is mean ≤ 2.0 and max ≤ 4.0. Look along the 24 patches: in each pair, the left half is the chart's colour and the right half is what the camera gives after calibration.
6. Try **Place again**: you're back at the handles, and nothing has been saved.
7. Click **Measure** again, then **Save as this camera's baseline**. The dialog closes and the message "Baseline saved. Unpublished photos of this camera follow it." appears. The camera's row now reads "Calibrated <today> · ΔE mean … · max …".
8. Open Settings › Capture One › readiness. "Colour from the chart" now shows the same figures.
9. Optional: put the handles so the shape is crossed or tiny, then click Measure. The dialog says "Those four points do not form a usable rectangle" and keeps you on the handles.

## Choices made for you
- **There is one Calibrate button for the whole card, not one per camera.** The app reads which camera it is from the chart photo itself, as the design board shows. Ask for "a button on each camera row" if you'd like that instead.
- **No chart-edition picker is shown.** The app knows only one edition, the ColorChecker Classic sold since November 2014, so it always uses that one. A picker appears if a second edition is ever added.
- **A swatch's colour is rounded off when the screen can't show it.** The swatches show the measured colours as your screen displays them, and a colour beyond the screen's range is clipped to the nearest one it can show.
- **"Not calibrated" only appears for a camera that has a baseline without chart figures.** A camera that has never been calibrated isn't listed at all. With no cameras, the card says "No camera baseline yet…" and still offers the button. Ask for "list every camera we've seen" if you want those too.
- **The date follows your Mac's medium date style**, for example "21 Dec 2026".
- **The instruction has a second line.** It says to use the corners of the 24 patches, not the card's edge, and to make the chart fill a good part of the photo.
- **The "not a usable rectangle" message adds a hint**: if the chart is small in the photo, use a shot where it fills more of the frame. A chart that is small in a wide shot is refused for that reason.
- **The outline turns the warning colour while the four points are unusable, but Measure stays clickable.** If you click it anyway, the app's own check refuses the points and you get the message above.
- **Two small additions behind the screen:** a saved baseline now remembers when it was saved, and a measurement now returns each patch's reference and measured colour. Neither changes how any photo is developed.

## Not yet
- **Checking that the saved baseline lands the same way in real development.** This means developing the chart photo with the new baseline and measuring it again. The dialog can't do that check, because Measure always reads the photo without a baseline. It needs the engine's own check or a later tool.
- **The real chart-day figures** (the target of mean ≤ 2.0 and max ≤ 4.0) can only be measured with the real ColorChecker under the studio light.
- Two small rough edges are on the list for later. First, if something other than this dialog ever saves a baseline, the card won't refresh until the window reloads. Second, if you cancel while it says "Measuring…" and quickly reopen the dialog, the old result can appear in it.

## Needs you
Nothing.
