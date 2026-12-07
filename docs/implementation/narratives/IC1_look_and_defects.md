# Phase IC1_look_and_defects: the house look for drawings, catalogue-style dimension lines, and the first-use fixes

## What you can do now
New dimension drawings have the house look: dark warm outlines, cream wood, grey handles, a white page and no
shadow underneath. The lines look like a catalogue: light grey lines, short slashes at the ends, and a larger number
sitting in a gap of its line. A height's number reads from bottom to top. New views and **Add line** put Width at the
bottom and Height on the right. Each new line goes on the next free row, and two lines can no longer share a side and
row. Editing a line now saves the change to that same line. A drawing's large view closes as soon as you choose
another photo, and its buttons stay visible in a short window. The illustrator uses the new style text and `low`
quality by default.

## Try it yourself
On the work Mac, with the signed build. A Redraw costs about $0.02 at low quality, plus $0.003 for the check.
1. Open a sideboard session that has a drawing and press **Redraw** on its card. The new drawing has dark warm
   outlines, cream wood and grey handles on a white page, with no shadow. The lines are light grey with short slashes
   at the ends. The number sits in a gap of its line and is larger than before. The height's number reads bottom to
   top.
2. Go to Settings → Dimensions → Sideboards and make a **new view**. Width is at the bottom and Height is on the right.
3. On the side view, remove a line, then use **Add line** for Height. It lands on the right. Add Depth: it lands at the
   bottom, on the next free row. Move a line to a side and row that another line already uses: the screen says that
   row already has a line.
4. In a session, open a drawing large, then click a photo tile. The large view closes and the photo shows. Open it
   again and press the arrow key: it closes the same way. Make the window short: the buttons under the large drawing
   stay visible.
5. Open the large view again and press **Place points**. Click one end of a line and nudge it with the arrow keys. The
   end moves, and the large view and the photo stay as they were.
6. Go to Settings → Illustrator. The style text is the new one and Quality reads `low`, unless you had changed them.

If you want to run the automated checks yourself:
```
cd ~/Desktop/Developer/Photo-Session-Manager-illustrator
cargo test -p psm-illustrate
cd apps/desktop && npx vitest run src/features/settings src/features/workspace
```

## Choices made for you
- **Every drawing is snapped to the house colours** (outline, cream, greige, grey, white and three outline blends).
  The old colour reduction used its colours on off-white shades and erased the outlines. Say so if you want more
  colours allowed.
- **Drawings made before this change keep their old look until you press Redraw.** Changing a measurement only
  redraws the lines.
- **The style text no longer mentions the sample's shadow and now says "No ground shadow".** Removing the sentence
  alone would not have asked for it.
- **The number is the sample's warm grey.** The approved sample was drawn in that colour.
- **A `medium` quality saved before this change becomes `low`.** Before this change, `medium` was saved every time
  you saved the models, so a deliberate choice could not be told apart. If you pick `medium` again, it stays.
- **A height is found by its name**: "height", "höjd", "höhe", "hauteur" or "altura" in the field or its label, in any
  case. When several fields are heights, the first one in the guide goes on the right.
- **Two lines may not share a side and row.** If an older guide already has two lines in one place, they stay
  editable, and the drawing puts the second one a row further out.
- **The large view closes whenever another photo becomes the active one**, including a photo that has just arrived.
- **Place points closes without asking when you choose a photo.** Points are saved only when you press Done.
- **Importing a guide that puts two lines in one place is refused**, and the message names the view.
- **What the fix round changed.** The first review found two problems you would have seen. (1) In an older guide
  with two lines on one row, the drawing cut an empty hole into the inner line, where the outer line's number would
  have been without the extra row. The gap is now cut only where the number is actually drawn. (2) Nudging a point
  with an arrow key in Place points also switched to the next photo, which closed Place points and lost your unsaved
  points. Now the arrow key only moves the point. The fix also made three checks stricter: line rows, end slashes and
  highlighting.

## Not yet
- The guide following template sets (the next milestone).
- Two small gaps in the automated checks are logged for later: whether a highlighted line's end slashes are
  highlighted too, and whether each slash sits exactly on its line's end. The app does both correctly today.

## Needs you
Nothing.
