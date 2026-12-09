# Phase CR36_lines_across_and_sums: Lines across what they measure, extension lines that stop at the piece, sum lines

## What you can do now
The lines on a dimension drawing now follow your three screenshots of 9 December.

**Extension lines stop at the piece.** An extension line now starts just outside the drawing (about 3 px at full size) and never crosses the piece. The side view's floor clearance has both of its lines outside the legs. The upper one starts just past the leg it used to cross, not under the apron in the middle. The measured ends do not move.

**Lines can go across.** Every line is either **Outside** (as before: beside the piece, with extension lines) or **Across** (drawn on what it measures, with its number on the line and no extension lines). Gap lines are Across by default. The front view's leg gap is drawn between the legs' inner edges, halfway up the opening, instead of under the piece. You can move it higher or lower with **Height in the opening** in the line editor, and watch it move on the example picture.

**Sum lines.** In Settings → Dimensions, **Add line → Sum of…** lets you tick two or more dimensions. Width + Extensions draws the extended length, for example 126.8 + 47.5 + 47.5 = 221.8 cm. It can sit beside the Width and Extensions lines. If one of them has no value, the sum is not drawn and the card says "Width + Extensions: Width has no value". When a value changes, the drawing is redrawn at once with no AI call.

**At the update.** Every "Show the total" you had switched on becomes a sum line of that list on its own, in the same place. Every gap line becomes Across. In the first seconds after the app opens, the drawings of unpublished sessions are redone once in the new look. There is no AI call and no cost, and approved drawings stay approved. Published sessions keep their drawings until they are redrawn for another reason, so the update alone never marks a session "Changed after publishing".

## Try it yourself
On the work Mac, with its real data, on the same table as your screenshots.
1. Build and open the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   tools/release/release.sh --sdk <Sony SDK folder>
   ```
2. Wait a few seconds, then open the table's unpublished session. Its drawings have been redone. An approved one is still approved, and Settings → AI spending shows no new illustrator cost.
3. Front view: the 109 cm leg gap is drawn across, between the legs, halfway up, with its number on the line. The long lines under the piece are gone.
4. Side view: the 62.5 cm floor clearance has its extension lines outside the legs.
5. Settings → Dimensions → Tables, the extended view: the old Extensions total is now a sum line called "Extensions". Choose **Add line → Sum of…**, tick Width and Extensions, then **Add sum line**. The extended drawing shows Width + Extensions with the extended length. Remove the old Extensions sum line if you don't want both.
6. Open a gap line: Placement reads Across. Move **Height in the opening** and watch the line move on the example picture. Switch it to Outside and back.
7. Clear the table's width. The extended view's card says "Width + Extensions: Width has no value" and the sum line disappears. Type the width again: the drawing is redrawn at once, with no AI cost.
8. Open a published session from 9 December. Its drawings are unchanged, and no new "Changed after publishing" mark appears.

## Choices made for you
- The gap before an extension line is a quarter of a tick, about 3 px at full size. Lines whose ends were already outside the piece look exactly as before. Say "a bigger gap" to change it.
- "Outside the piece" is checked along the extension line itself, so a line starts just past the part it would have crossed. It does not jump out to the edge of the whole piece. Nothing to change here.
- An Across gap sits by default halfway between the floor and the underside of the part above the gap, measured in the gap's middle. The height control moves in steps of 5 %, from 5 % to 95 %. Nothing to change here.
- If the opening's middle is blocked (a centre leg, for example), an Across gap is drawn where the gap was measured rather than guessed. Nothing to change here.
- Outer edges and Repeated parts lines are always Outside, as the book says. Named spot lines can be either; they start Outside. Nothing to change here.
- An Across line does not use up a row, so the Outside lines around it keep their places. If you switch a line back to Outside onto a row that is taken, it moves to the next free row instead of being refused. Nothing to change here.
- A sum line can sit next to the lines of the dimensions it adds up. The same set of dimensions can only be summed once per view. Nothing to change here.
- A sum line's name uses the names you gave the dimensions (for example "Width + Extensions"). When two or more have no value, the card says "Width and Extensions have no value". Nothing to change here.
- A sum line starts as an Outer edges line at the bottom. You can change its rule, side and placement like any other line, but it cannot be a Repeated parts line. Nothing to change here.
- A converted total is an Outer edges line across the whole piece, as the book says. It no longer spans only from the first extension to the last. Say "keep the total over the extensions only" to change it.
- If a set had switched the total off or left the line out, it leaves the new sum line out too. A set that had switched it on gets its own sum line. So no set looks different after the update. Nothing to change here.
- A published session that had a total keeps its old drawing. It shows the sum line the next time it is redrawn (a value change, Place points or Redraw). Until then, a line change in the guide does not redraw that one drawing. Say "redraw published drawings when a line changes" to change it.

## Not yet
- Drawings already in the shop are not re-sent. They change the next time their session is published after a redraw.
- A sum cannot include another sum, and it cannot add up dimensions from different views.
- The phone shows no drawings and no guide, so nothing changes there.

## Needs you
Nothing.
