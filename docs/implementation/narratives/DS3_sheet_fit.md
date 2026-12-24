# Phase DS3_sheet_fit: The new drawing sheet's engine places each piece at its exact size

## What you can do now
Nothing changes on screen yet. Inside the app there is now the engine that the one-sheet drawings will use. Given a
cleared drawing and a view's size in centimetres, it puts the piece on a transparent 1600 × 1600 sheet at exactly the
right size. A sideboard of 160 × 71 cm becomes a front of 1020 × 453 px. Its side, 45 cm deep, is drawn exactly as tall.
A standing view has its feet on the same floor line in every file, and a top view sits in the middle. A drawing whose
proportions are a little off is stretched to its numbers instead of being flagged. The file is a PNG with transparency
that comes out byte-for-byte the same every time.

## Try it yourself
1. Run the engine's tests for this phase (about a minute and a half the first time):
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   cargo test -p psm-illustrate --test engine ds3_
   ```
   Nine tests pass.
2. Open the sheet one of the tests leaves behind:
   ```
   open "$TMPDIR/ds3_sideboard_front.png"
   ```
   You see a transparent square sheet with a simple sideboard front drawn by the test, 1020 px wide and 453 px tall,
   centred left to right, its feet 240 px above the bottom edge.

## Choices made for you
- A loose speck beside the drawing is ignored when the piece's size is measured. Two pixels touching only at a corner
  count as connected, so a thin slanting leg is never mistaken for specks.
- The drawing is resized with the same smoothing filter the present drawings use.
- A detail view without a set size keeps its proportions and fills the middle area of the sheet.
- A point on the drawing that your framing cut away has no place on the sheet, either way. A line that needs it stays
  unplaced, as today.
- The test drawings are simple shapes drawn by the tests themselves. None of your photos or drawings is in the code.

## Not yet
- No lines or numbers on the sheet yet. They come in the next phase.
- The app does not use the sheet yet. Your drawings and what is sent to the shop stay exactly as they are until a later
  phase switches them over.
- Where a piece has a gap between its legs, the edge of the gap may get a thin dark line, one pixel wide. Real drawings
  already have an outline there, so it is probably invisible. It will be checked on a real drawing when the app starts
  using the sheet.

## Needs you
Nothing
