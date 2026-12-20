# Phase NE3_apple_engine: the app develops a RAW itself, with Apple's engine

## What you can do now
The app now has its own photo engine on the Mac. It opens a Sony RAW with Apple's RAW engine, corrects the lens, and makes a 2560-pixel preview or a full-size picture, with no Capture One involved. The same photo with the same settings comes out exactly the same every time. It also makes the "Subject mask", a black-and-white picture that is white where the piece is, which later phases use to treat the piece and the floor separately. The app connects this engine when it starts, so Health no longer warns that this Mac cannot develop photos. On screen nothing else changes yet. The previews are deliberately flat and low in contrast; the look that adds tone comes in a later phase.

## Try it yourself
1. Open Terminal in the repository folder.
2. Pick any RAW from a real session (it is only read, never changed) and run:
   ```
   cargo run -p psm-apple-engine --example develop_check -- <path to a .ARW> ~/Desktop/develop-check --full
   ```
3. Open `~/Desktop/develop-check/preview.jpg`. You should see the photo upright and lens-corrected, flat and low in contrast.
4. Open `~/Desktop/develop-check/mask.png`. It should be white where the piece is and black elsewhere.
5. Read the printed lines: decoder `8`, the size (9504 × 6336 for your camera), each step's time, and "preview repeats byte-equal: true". On this Mac a preview took about 0.4 seconds after the first one.
6. If you have a photo taken with the camera turned on its side, run step 2 on it too and tell the orchestrator whether the preview is upright. None of the 1,629 RAWs on this Mac is a portrait photo, so this has not been checked yet.
7. Start the app as usual. Health no longer shows "Photo engine".

## Choices made for you
- Apple's automatic tone settings (contrast, boost, shadow boost, local tone mapping, extra dynamic range) are all turned off, so the engine's picture is flat, and tone comes only from the camera profile and the look. Say "let Apple's engine add some contrast" to change it.
- Two camera calibration values (the camera's base exposure and its shadow setting) are kept exactly as Apple's engine gives them for your camera, not written down by the app; they only change when macOS or the decoder version changes, and the app records both. Say "pin every engine value" to have the app write them down too.
- Noise reduction, detail and moiré use the slider value divided by 100, and sharpening its value divided by 1000; every one is off at 0, which is the default. Say "change the sharpening scale" to change it.
- The developed picture is held in high-precision floating point before it is turned into the preview or the export. Nothing to decide.
- The picture the Subject mask is computed from uses the same flat settings with no exposure change and the camera's own white balance. Say "make the mask from a brighter picture" if masks miss parts of dark pieces.
- The app reads the macOS build number directly from the system. Nothing to decide.
- At start the engine warms itself up once on a tiny grey picture, so the first real photo does not wait for it. Nothing to decide.

## Not yet
The app does not yet save these previews or show them anywhere; that comes in the next phases. The look, curves, colour editing and use of the mask in the picture come later, which is why today's preview is flat. Portrait photos are untested until you try one (step 6).

## Needs you
Nothing.
