# Phase CR39_beside_the_part: A line can stand beside the part it measures

*Planning draft (2026-12-10). The implementing session rewrites it when the phase closes.*

## What you can do now
A line's **Side** now has a third choice: **Beside the part**, next to Left and Right (or Top and Bottom). With it, each
piece's drawing puts the line on the side nearer to what it measures. Example: a seating bench's **Height** stands
beside the cabinet, on the left for one bench and on the right for another.

How the app decides, with no AI call:
- A line drawn between two points (a gap, a named spot, an example line, a repeated part) goes on the side its ends
  are nearer to.
- A line that measures the whole piece goes on the side where the piece reaches furthest: the highest point for a
  height, the widest row for a width.
- When that point is near the middle of the piece, the line stays on the side you drew it on in Settings. The hint
  under the choice says which: "Stands beside the part it measures on each piece; otherwise right."

The line takes the next free row on the side it lands on, so two lines never overlap. The example drawing in Settings,
**As published** and **Try on recent pieces** show where it lands.

Switching a line to or from Beside the part costs nothing. Unpublished drawings are redone with no AI call. Published
drawings stay as they are. Sets can change it like any other part of a line. When you draw a line and ask the
assistant, it can propose Beside the part and say why. Existing lines keep their side until you switch them.

## Try it yourself
On the work Mac, with its real data, on your seating benches.
1. Build and open the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   tools/release/release.sh --sdk <Sony SDK folder>
   ```
2. Settings → Dimensions → Seating Benches → the front view → the Height line → **Fine placement** → Side: choose
   **Beside the part**. Read the hint. The example drawing shows the height beside the cabinet.
3. **Try on recent pieces**: on a bench with the cabinet on the left, the height is on the left. With the cabinet on
   the right, it is on the right. **As published** shows the same.
4. Open an unpublished bench session. Its drawing now has the height beside the cabinet. Settings → AI spending shows
   no new illustrator cost.
5. Open a published bench session. Its drawing is unchanged.
6. On a view, draw a new line and ask the assistant, saying "the cabinet's height". The proposal's Side reads Beside the
   part, and its sentence says why.
7. Switch the Height back to **Right**. Unpublished drawings go back to the right side, with no cost.

## Choices made for you
- "Near the middle" means the middle fifth of the piece. A part has to sit at least a tenth of the piece's width away
  from the centre to move the line, so a symmetric piece never flips. Say "widen" or "narrow the middle zone" to tune
  it after trying it.
- A sum line that measures the whole piece follows where the piece reaches furthest, like any whole-piece line.
  Nothing to change here.
- When a line moves to the other side, its number moves to that side's outside too. Nothing to change here.
- Changing only where a line is drawn (its side or row) never asks the AI again for an example line. Before, a side
  change on an example line asked again and cost a small call. Nothing to change here.
- On a published session, a pure switch is skipped. Any other change to the same line redraws it as before. Nothing to
  change here.
- Lines drawn across the piece, and lines drawn aligned to their ends, have no Beside choice: they already have their
  own place.
- Settings' own canvas still draws lines between their ends. The side shows in As published and Try on. Nothing to
  change here.

## Not yet
- A published drawing shows a switch only when it is redrawn for another reason, for example a value change.
- The phone still shows no drawings.

## Needs you
Nothing.
