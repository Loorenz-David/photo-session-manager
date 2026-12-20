# Phase NE1_recipes: how the app writes down and fingerprints a photo's adjustments

## What you can do now
Nothing new on screen yet. This phase builds the foundation the app's own developing will stand on. A look, a session's adjustments and a photo's own adjustments are three layers, and for every setting the most specific layer wins: the photo over the session, the session over the look. Setting a value back to zero on a photo counts as a real choice, so it beats the look's value. Every combined set of settings gets a fingerprint: the same settings always give the same fingerprint, and changing any single one gives a different one. Renaming a look never changes that fingerprint. Looks, camera calibrations and session adjustments are saved as numbered versions, and an earlier version is never overwritten. A value outside its allowed range is refused, never quietly cut to fit.

## Try it yourself
1. Open Terminal in the repository folder.
2. Run:
   ```
   cargo test -p psm-testkit --test suite -- native::ne1_recipes::
   ```
3. All 24 lines end in `ok`. They cover the layering, the fingerprint, the range checks, the saved versions surviving a restart, and the camera name matching.

## Choices made for you
- A saved look keeps only the settings you actually set, not a full copy of every setting with its default; the result is identical either way. Say "store every setting in each look version" to change it.
- The subject and the background can each carry exposure, white balance, contrast, brightness, highlights, shadows, blacks, whites, saturation and the curves; vibrance, the colour-balance wheel, the colour editor, sharpening and noise stay whole-photo only. Say "let the subject and background have vibrance too" (or another setting) to change it.
- The colour-balance wheel holds shadows, midtones and highlights, each as red, green and blue amounts from −100 to 100 in whole steps. Say "use a different wheel" (for example hue and strength) to change it.
- Each colour-editor entry holds a hue from 0 to 359 degrees and a saturation and lightness change from −100 to 100. Say "change the colour editor's ranges" to change it.
- The slot for "match to a reference photo" is kept in each look, empty until the phase that fits it. Nothing to decide now.

## Not yet
No screen, no slider, no rendered picture: the engine that turns these settings into pixels, the photo's own settings and its pins, and the Look settings screen come in the next phases. Capture One stays the way photos are developed until the switch-over phase. The calibration chart that fills in a camera's correction comes later too; for now a camera without one simply uses the engine's own defaults, and never another camera's calibration.

## Needs you
Nothing.
