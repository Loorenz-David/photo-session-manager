# Phase DS4_sheet_lines: The new drawing sheet's engine draws the lines and numbers, all the same size, never overlapping, inside the margin

## What you can do now
Nothing changes on screen yet. The engine behind the one-sheet drawings can now put the dimension lines and their numbers
on the sheet. Every number is the same size (68 px, Inter Medium) and every line is 4 px, whether the piece is a wide
sideboard or a narrow side. Lines stand in fixed rows: the first 60 px beside the piece (80 px above or below it), each
next one 90 px further out. A number never sits on the piece or on another number; when there is no room it slides along
its line, then moves out by one row. Line crossings are cut where the numbers finally are. For a group of views the
engine picks one scale, lowered in steps of a hundredth only as far as needed, so everything keeps 100 px from the
sheet's edge.

## Try it yourself
1. Run the engine's tests for this phase (a minute or two the first time):
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   cargo test -p psm-illustrate --test engine ds4_
   ```
   Fourteen tests pass.

## Choices made for you
- Each number is centred on the ink it really draws, not on the font's nominal box. Say so if you want another anchor.
- Every line outside the piece takes a row, also one without a number. Say so if unlabelled lines should not use a row.
- When a bottom line moves to the top of a standing view, its number moves to the matching side of the line, as today.
- A number placed past the end of a line inside the piece stops at the sheet's edge.
- A view "fits" only when every line and number is on the sheet as well as inside the margin.
- A group of detail views without sizes gets no common scale, and one that cannot fit is listed as having too many
  lines. A later phase picks the words for that case (the book also says such views are never refused).
- A line only avoids other lines' numbers, not its own.
- To stay fast, the scale search skips a step without drawing it only when a line certainly falls outside the margin.
  The review found that this quick check counted lines your crop had cut away and so could pick a smaller scale than
  needed. The fix makes the quick check use exactly the lines the drawing uses, and a test now covers that case.

## Not yet
- The app does not use the sheet yet. Your drawings and what is sent to the shop stay as they are until a later phase
  switches them over.
- A label made only of spaces would still get an (empty) number on the sheet; the switch-over phase can skip it as the
  present drawings do.

## Needs you
Nothing
