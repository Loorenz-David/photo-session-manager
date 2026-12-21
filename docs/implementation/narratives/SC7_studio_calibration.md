# Phase SC7_studio_calibration: teaching the app your rollers, the shadow under a foot, and your studio's white

## What you can do now
The app can now learn three things from your own photos. From one shot of a roller alone on the floor, it learns that
roller's colour, outline and size, and then finds that kind of roller under furniture by itself. From three or more
shots of pieces standing without rollers, it learns how dark and how wide the little shadow is where a foot touches the
floor, and puts that shadow back under each foot after a roller is removed. From the wide plate, it measures the white
of your set, which is what the background is evened to (you can still type the white by hand). Each of these saves a new
version, so photos not yet published are cleaned again with it, and published photos keep exactly what they had. The
buttons for this come with the Studio set page in the next phase.

## Try it yourself
About 2 minutes. The page comes in the next phase, so the check is the app's own tests.
1. Open Terminal in the project folder and run:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   cargo test -p psm-testkit --test suite -- native::sc7_calibration::
   ```
   Every line should end in `ok` (8 tests, about 1½ minutes; the published-photo test is the long one).
2. Optional, the three measurements on drawn pictures:
   ```
   cargo test -p psm-infra --lib imaging::studio::calibrate
   ```
   Three lines, each ending in `ok`.
3. Later, in the app's log, search for `calibration.` to see each calibration's numbers (the roller's colour band and
   height, the shadow's width and darkness and how well it fitted each photo, the measured white).

## Choices made for you
- **The roller's colour band** is its middle colour plus a small margin that covers 95 % of its pixels, and its
  weakest colour strength is set a little below its palest pixels. Say so if rollers are missed or other things are
  mistaken for them.
- **A grey or white roller gets no colour band** and is found by its shape only. Say so if you want such rollers
  refused instead.
- **The roller's outline** is traced row by row from the shot; its height in pixels is kept in that outline, not
  stored separately.
- **Calibrating a roller changes only its colour and outline**; its name, height in millimetres, the ways it is found
  and its sensitivity stay as you set them.
- **The foot shadow** is fitted by trying widths from 1 to 40 pixels and picking the best match; the floor's own
  brightness is read a little further out around each foot.
- **The app does not check that the shadow photos really have no rollers**; it counts three different photos. Each
  photo's fit is in the log, so one odd photo shows.
- **The white is measured inside your set's outline**; before you draw an outline, over the whole wide plate.
- **Only photos the app develops itself can be used** for a calibration; others are refused with "calibration needs a
  photo the app develops".
- **A typed white redoes photos as an ordinary set change**; a measured white, a roller or a shadow calibration redoes
  them as a calibration. The result for your photos is the same.

## Not yet
- No buttons on screen: the Studio set page with Calibrate roller, Calibrate contact shadow and Measure white comes
  next.
- The real calibration shots (each roller kind alone, three or more pieces without rollers, the wide plate) are taken
  on the studio's first day.
- If the shadow photos show no clear floor around the feet, the app currently saves "no shadow" without warning; the
  next phase's page should tell you.

## Needs you
Nothing.
