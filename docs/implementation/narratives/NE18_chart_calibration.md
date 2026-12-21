# Phase NE18_chart_calibration: the app can calibrate your camera from a colour chart shot

## What you can do now
The app now has the arithmetic behind "Calibrate from chart". You give it a photo of a ColorChecker Classic and the four outer corners of its 24 coloured squares. It develops that photo plainly, with none of your looks or adjustments and the camera's own white balance, then reads each square's colour and works out the colour correction that makes your camera match the chart maker's published values. It reports how close it got: an average and a worst-square colour difference. Nothing is saved until you confirm. Once you confirm, the correction becomes your camera's new colour baseline: every photo from that camera that still follows its look picks it up, while photos you have pinned and photos from other cameras stay exactly as they were. The readiness check then shows the chart result. There is no button for this yet. The card and the dialog where you place the corners come in the next phase.

## Try it yourself
1. Open Terminal in the project folder and run the chart maths checks:
   ```
   cargo test -p psm-core chart
   ```
   You should see seven lines ending in `ok`.
2. Run the end-to-end checks on a painted test chart:
   ```
   cargo test -p psm-testkit --test suite -- native::ne18_chart::
   ```
   You should see five lines ending in `ok`. On the painted chart, the calibration lands at an average colour difference of about 0.22. Anything under 1 cannot be seen.

## Choices made for you
- The chart is measured on its own short turn in the app's development queue. The app waits for it, much like "Match to reference" does. Say "measure the chart in the background" if you'd rather not wait.
- The app brightens or darkens the chart shot to the middle grey square only to do the calculation. The saved baseline holds the colour correction and leaves exposure alone, so exposure stays your control. Say "store the exposure too" if you want the baseline to carry a brightness offset.
- Only one measurement waits for confirmation at a time. A new measurement replaces it, and it is forgotten when the app quits. Say "keep several measurements" if you want to compare a few before choosing.
- Corners count as positions on the photo as you see it, turned the right way up. The order is dark skin, then the far end of that row, then white's opposite corner, then white. This holds however the chart is turned.
- Only the chart edition sold since November 2014 is known to the app. An older chart is refused rather than measured against the wrong values. Say "add the pre-2014 edition" if your chart is older.
- If the camera of the photo cannot be identified, the app refuses to make a baseline for it. That way it never lands on the wrong camera.

## Not yet
- The Camera baseline card and the dialog where you place the four corners on the chart photo (next phase).
- The real check on chart day, under your studio light: whether your camera reaches an average below 2 and a worst square below 4.
- A second check that re-develops the chart photo with the new baseline and measures it again. It would confirm that the developed photo matches the figure the app reports.
- If the chart covers less than about a twentieth of the photo, it is refused with a message about perspective. For now, fill more of the frame with the chart when you shoot it.

## Needs you
Nothing.
