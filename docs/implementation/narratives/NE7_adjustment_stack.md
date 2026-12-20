# Phase NE7_adjustment_stack: the app's own engine now adjusts the picture, the piece and the floor separately

## What you can do now
The app's own engine can now apply the whole set of adjustments a look needs: contrast, brightness, highlights, shadows, black and white levels, curves, colour balance, the colour editor, saturation and sharpening. It applies them to the whole picture first. Then it applies a separate set to the piece and another to the background, using the Subject mask, so you can brighten the piece without touching the floor. A look's colour match comes last. The app makes the Subject mask once per photo, keeps it as a file, and reuses it for every preview and export. If a kept mask goes missing, it is rebuilt when the app starts. On screen nothing changes yet, because the sliders arrive in later phases. Applying the adjustments is fast on this Mac: about 10 milliseconds per preview and under a fifth of a second for a full-size picture.

## Try it yourself
1. Open Terminal in the repository folder.
2. Save a small look file on your Desktop:
   ```
   echo '{"global":{"contrast":30,"saturation":-20},"subject":{"exposure":20}}' > ~/Desktop/look.json
   ```
3. Pick any RAW from a real session (it is only read, never changed) and run:
   ```
   cargo run --release -p psm-apple-engine --example develop_check -- <path to a .ARW> ~/Desktop/develop-check --full --look ~/Desktop/look.json
   ```
4. Open `~/Desktop/develop-check/preview.jpg`. It should show more contrast and a little less colour than before, and the piece slightly brighter against an unchanged floor. `mask.png` in the same folder shows which part counts as the piece.
5. Read the printed "preview finish" line. It is the time the adjustments take for one preview, about 10 ms on this Mac. The target for a slider step on the work Mac is under 150 ms, and the slower part, reading the RAW, comes before this step.

## Choices made for you
- The formulas for contrast, brightness, highlights, shadows, saturation and the colour editor's colour ranges are simple, even curves that do nothing at their default value. Say "make contrast stronger/softer" or "widen the colour ranges" to change them.
- The adjustments work on the picture's normal screen values, the same values an editor shows. Nothing to decide.
- The mask is stretched smoothly to the picture's size and is not refined further. Say "soften/tighten the mask edge" if the border between the piece and the floor looks wrong.
- A setting left at its default changes nothing, including at the ends of a slider whose end is its default. Vibrance does nothing yet, as planned.
- The piece's own brightness and white balance are worked out from the white balance the photo already has. Nothing to decide.
- The first version ran the adjustments on the processor, one pixel at a time, which made a preview about 70 times slower. The fix moved every step to the Mac's graphics chip, as planned. The pictures are the same to within one brightness level out of 255. The curves are now calculated exactly instead of being looked up in a table. Nothing to decide.

## Not yet
There are no sliders or look editor on screen yet; those come with the Look screens. Making a colour match from a reference photo comes later, as does straightening the picture and the mask together. On close-up shots where a hand is in the picture, the mask may pick the hand instead of the piece. That has to be settled before the screens offer piece-only adjustments. The 150 ms target is measured on the work Mac in a later phase.

## Needs you
Nothing.
