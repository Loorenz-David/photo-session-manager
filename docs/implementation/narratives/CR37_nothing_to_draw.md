# Phase CR37_nothing_to_draw: A line with nothing to draw never blocks a drawing

## What you can do now
A drawing line whose measurement has no value on the piece no longer stops the drawing. Example: a stool with no Shelf height. That line is not drawn, no AI call is made for it, and the drawing never says "Needs points" because of it. The drawing reads To check and can be approved. For a sum line, one member with no value is enough.

When you type the value later, the line appears. A measured line, such as a width or a gap, is drawn at once with no AI cost. A line found by AI (a named spot, or one placed from the view's example) costs one small call for that piece. If the AI cannot find it, the drawing asks for points and asks for approval again.

A Needs points card whose missing line measures something **not required** now has a third button, **Not on this piece**. It leaves that line out of this piece's drawing only, with no AI cost. The card then says "Shelf height is left out · Show it again". The choice stays through Redraw, value changes and a new photo of the piece. It is reset when you change that line in the guide. **Show it again** puts the line back.

Drawings that were already stuck on Needs points in unpublished sessions are redone once when the app starts, with no AI call. Those that were blocked only by an empty measurement become To check. The shop still receives every measurement's value.

## Try it yourself
On the work Mac, with its real data, on the side tables from the 10 December screenshots.
1. Build and open the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   tools/release/release.sh --sdk <Sony SDK folder>
   ```
2. A few seconds after the app opens, open the stool's session (Side Tables, "side flat"). Its drawing used to say Needs points for Shelf height. It now reads To check with only its depth line, and you can approve it. Settings → AI spending shows no new illustrator cost.
3. Open a side table that has a shelf but no Shelf height typed yet. Its drawing is To check, without the shelf line. Type the shelf height. Within seconds the drawing shows the line: one small AI call if the line is placed from the example, or a request for points if the shelf was not found.
4. Open a piece whose Shelf height has a value but whose drawing could not find the shelf. The card shows **Place points**, **Not on this piece** and **Remove**. Press **Not on this piece**. The card says "Shelf height is left out · Show it again", reads To check and can be approved. Press **Redraw**: the line stays out.
5. Press **Show it again**. The card asks for the shelf's points again.
6. Settings → Dimensions → Side Tables → Measurements: switch Shelf height to **Required**. On a piece where it was left out, change a value: the drawing asks for the shelf again. A Needs points card for a required line has no Not on this piece button.
7. Publish a session whose shelf line was left out. The shop still receives its Shelf height value.

## Choices made for you
- When a line has no value, an AI answer already found for it is still used to place it once the value comes back; only new AI calls are skipped. Say "forget old answers for an empty line" to change it.
- If the saved "left out" list of a drawing is ever unreadable, the app treats it as empty, so the line is asked for again. Nothing to change here.
- A drawing loses its approval only when its line turns into Needs points. That happens when a value comes back, when you press Show it again, or when an AI run finishes. A brand-new drawing has no approval to lose. Nothing to change here.
- **Show it again** is greyed out while the drawings strip is busy, like the card's other buttons. Nothing to change here.
- A left-out line stays left out when you take a new photo of the piece. It is reset only when you change that line in the guide. Say "reset left-out lines on a new photo" to change it.

## Not yet
- Settings is unchanged: the guide, the view's example drawing and Try on still ask for every line.
- **Place points** still lists every line of the view, including one that is left out or has no value.
- Drawings of published sessions that were stuck on Needs points stay as they are until something else redraws them, for example a value change or Redraw.
- The phone still shows no drawings.

## Needs you
Nothing.
