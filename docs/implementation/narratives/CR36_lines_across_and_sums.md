# Phase CR36_lines_across_and_sums: Lines across what they measure, extension lines that stop at the piece, and sum lines

## What you can do now
Extension lines in the dimension drawings no longer run across the piece. Each one starts just outside the drawing's edge, and the measured points stay where they were.

Every gap or named-spot line can now be drawn **Outside**, beside the piece with extension lines as before, or **Across**, on what it measures, with no extension lines. A gap line is Across by default, drawn between the legs at the middle of the opening. A slider in Settings → Dimensions moves it up or down.

**Add line → Sum of…** makes a line that shows the total of two or more dimensions in cm, for example Width + Extensions = 221.8 cm. It is named "Width + Extensions". While one of its dimensions has no value it is not drawn, and the card says which one is missing. When a value changes it is redrawn at once, with no AI cost.

"Show the total" on a repeated-parts line is gone. At this update every total that was switched on became a sum line of that list alone, in the same place. Drawings of unpublished sessions are redone once, in the new layout, with no AI call, and they keep their approval. Published sessions keep their drawings.

## Try it yourself
On the work Mac, with its real data, on the table from the 9 December screenshots.
1. Build and open the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   tools/release/release.sh --sdk <Sony SDK folder>
   ```
2. A few seconds after the app opens, open the table's unpublished session. Its drawings have been redone. An approved drawing is still approved, and Settings → AI spending shows no new illustrator cost.
3. Front view: the leg gap (109 cm) is drawn across, between the legs' inner edges at mid-height, with its number on the line. There are no long extension lines under the piece.
4. Side view: the floor clearance (62.5 cm) keeps its extension lines outside the legs. The upper one starts just past the leg, not under the apron in the middle.
5. Settings → Dimensions → Tables, extended view: the old Extensions total is now a line called "Extensions". Choose Add line → **Sum of…**, tick Width and Extensions, then press **Add sum line**. The extended view now shows the full extended length, for example 126.8 + 47.5 + 47.5 = 221.8 cm. You can remove the old "Extensions" line if you don't want it.
6. Open a gap line. Placement reads Across. Move **Height in the opening** and watch the line move on the example picture. Switch to Outside, then back to Across.
7. Clear the table's width. The extended view's card says "Width + Extensions: Width has no value", and the sum line is not drawn. Type the width again: the drawing is redrawn at once, with no AI cost.
8. Open a published session from 9 December. It keeps its drawings, and no new "Changed after publishing" mark appears.

## Choices made for you
- The height slider moves in 5 % steps, from 5 % to 95 %. Arrow keys save at once, and a drag saves when you let go. Say "make the height a handle on the picture" to change it.
- While you tick the dimensions of a new sum, the checklist takes the place of the line's form. It has a Cancel button. Nothing to change here.
- On the example picture in Settings, a line drawn Outside now shows two short extension strokes, and an Across line shows none. This makes the switch visible. Nothing to change here.
- In a guide set, a converted total keeps what that set showed:
  - a set that hid the total also hides the new sum line;
  - a set that turned the total on gets its own sum line.

  Nothing to change here.
- The new sum line from a converted total sits on the same side as the parts line, on the first free row past it. Nothing to change here.
- The note "lines switched" appears in the log once, at the first start, and only if something was converted. Nothing to change here.
- A sum line keeps its dimensions in the guide's order, and its name follows that order ("Width + Extensions"). Say "name it in the order I ticked" to change it.

## Not yet
- Drawings already in the shop are not re-sent. They change the next time their session is published after a redraw.
- A published session whose view held a converted total keeps its old drawing even after you add Width to the new sum line. It is redrawn at the next change of one of the sum's values, or when you press Redraw.
- You can't make a sum of sums, add up dimensions across views, or show inches.
- The phone still shows no drawings.

## Needs you
Nothing.
