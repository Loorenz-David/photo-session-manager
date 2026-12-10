# Phase CR39_beside_the_part: A line can stand beside the part it measures

## What you can do now
A line can now be set to stand **Beside the part** instead of always on the same side. For example, on a seating bench the Height line goes on the left when the cabinet is on the left, and on the right when it is on the right. The app decides this on each piece from where the line's ends are, with no AI call. A height looks at where the piece is tallest and a width at where it is widest. If what the line measures sits near the middle of the piece, the line stays on the side you drew it on, which is its fallback.

Turning it on or off redraws unpublished drawings for free. Published drawings are not touched. When a line moves to the other side, it takes the first free row there, so two lines never sit on top of each other. Sets can change it like any other part of a line. The setup assistant can also propose it when a line measures one part of the piece.

## Try it yourself
On the work Mac, with its real data, on your seating benches.
1. Build and open the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   tools/release/release.sh --sdk <Sony SDK folder>
   ```
2. Settings → Dimensions → Seating Benches → the front view. Select the Height line, open **Fine placement**, and under Side choose **Beside the part**. The hint reads "Stands beside the part it measures on each piece; otherwise right." The example drawing shows the height beside the cabinet.
3. Open **Try on recent pieces**. A bench with its cabinet on the left has the height on the left, and one with its cabinet on the right has it on the right. **As published** shows the same.
4. Open an unpublished bench session. Its drawing now has the height beside the cabinet. Settings → AI spending shows no new illustrator cost.
5. Open a published bench session. Its drawing is as it was.
6. Draw a new line on a view and ask the assistant, mentioning "the cabinet's height". The proposal's Side reads Beside the part, and its sentence says why.
7. Switch the Height back to Right. Unpublished drawings go back to the right side, at no cost.

## Choices made for you
- A new line from the window is saved as Beside the part only when you turn it on, so everything the window already sends is unchanged. Nothing to change here.
- Aligned lines keep their Side control with only their two sides, and an assistant proposal drawn across still shows its two sides, as before. Say "hide the side on aligned lines" if you want it gone.
- The checks used a ready-made example drawing instead of making one, because making it would have needed an AI call. Nothing to change here.
- In the check that a side change never asks the example question again, the table's leg-gap line was first set to be drawn outside, because a line drawn across has no side to choose. Nothing to change here.
- The check for a set's view opened that view directly instead of picking the set first. Nothing to change here.
- The check for a line drawn across used Floor clearance as its measurement, because a view holds only one line per measurement. Nothing to change here.

## Not yet
- Suppose you switch a line on a published session back from Beside the part to a fixed side. When one of its values changes later, the line is drawn on the fixed side, but its short guide lines still start from where it stood before. This is noted for a later fix.
- Publishing sends the same values as before. A published drawing changes only when it is redrawn for another reason.
- Lines drawn across the piece and slanted (aligned) lines cannot be set to Beside the part.
- The phone still shows no drawings.

## Needs you
Nothing.
