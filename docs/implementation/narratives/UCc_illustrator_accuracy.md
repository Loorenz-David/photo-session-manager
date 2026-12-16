# Phase UCc_illustrator_accuracy: Fewer lines left to you, and drawings that sit centred

*(Draft written by the planner on 2026-12-16; the implementer updates it at the end of the phase.)*

## What you can do now
- Extending tables: the AI's answer about the leaves is matched properly now (before, an answer like "top, left to
  right" was thrown away). The AI is also told how many leaves to find. If it sees the leaves as one block, the block
  is split by your measured leaf lengths.
- Your measurements now check the AI's points: when a line the AI placed is more than 8 % off what you measured, it
  is corrected from its surer end; when the AI found only one end of a straight line, the other end is put at your
  measured length. Points you placed yourself are never touched.
- The Views assistant in Settings now suggests the clearer setups from your usage: Extent for a chair's overall
  width; both ends named for seat depth ("front edge of the seat" and "where the seat meets the backrest"); and the
  parts' own name ("leaf") for repeated parts. Your saved guides are not changed by the app.
- A small command lists the lines in your guides that differ from these suggestions, so you can change them in
  Settings › Views when you choose.
- Drawings are cut to the piece with a small even border, so the piece sits centred in its square.
- When the app cannot find the piece in the photo, it stops before any AI call and says **Could not find the piece in
  the photo** (instead of drawing the whole room).
- A drawing whose piece is clearly shifted or a different size from the photo's piece is held for your check.

## Try it yourself
1. Start the app on the test data (same Terminal lines as before). An OpenAI key is needed for steps 2–3.
2. On an extending table whose extended shot is taken, press **Redraw** on the extended view: the leaves are placed
   by themselves more often.
3. On dining chairs, measure Width and Seat depth first, then **Redraw**: seat depth lands where your tape says.
4. To see which of your guide lines differ from the suggestions, run in Terminal:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-uc-illustrator
   cargo run -p psm-research-tool -- guide-advice --data-dir "$HOME/Library/Application Support/com.loorenz.sessionmanager"
   ```
   It only reads; nothing is changed. Change the named lines in Settings › Views if you agree.

## Choices made for you
- Only lines placed by the outline rules (extent, gap) give the scale; AI-placed and hand-placed lines never do.
- "Surer end": a floor end first; otherwise the end farther from the piece's centre.
- The border around a centred drawing is 4 % of the piece's longer side, white where the picture ran out.
- Drawings made before this phase keep their canvas; only new drawings are centred.
- The app lists suggestions for your guides instead of changing them.

## Not yet
- Drawings in the AI review come in UCd; framing a drawing by hand in UCe.

## Needs you
Nothing.
