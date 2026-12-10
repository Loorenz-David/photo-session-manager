# Phase CR37_nothing_to_draw: A line with nothing to draw never blocks a drawing

(Planning draft, 2026-12-10. The implementer rewrites it at the end of the phase.)

## What you can do now
A dimension drawing no longer waits for a line it has nothing to draw.

**Empty measurements don't count.** A line whose measurement has no value on the piece (the stool's Shelf height, for example) is not drawn, is not asked of the AI, and never turns the drawing into "Needs points". The stool's side view is drawn with its depth line, reads To check, and can be approved.

**A value that comes later.** When you type the missing value, the drawing catches up on its own. A line placed by its rule (outer edges, a gap) appears at once with no AI cost. A line that needs the AI to find its spot gets one AI run for that view. If the shop session is published, or automatic drawing is off, there is no call and the card asks for the points instead. If an approved drawing turns into Needs points this way, it asks for your approval again.

**Not on this piece.** When a drawing asks for points on a line the piece simply does not have, its card now offers **Not on this piece** between Place points and Remove. One click leaves the line out of that piece's drawing. The card says "Shelf height is left out · Show it again", and the drawing can be approved. The choice is remembered for that piece through Redraw, new photos and value changes. It is forgotten only when you change the guide line itself. **Show it again** brings the line back.

**Required measurements are never left out.** If the measurement is Required in the guide, the card offers no Not on this piece, and a line left out earlier comes back.

**At the update.** In the first seconds after the app opens, each unpublished drawing that said Needs points is redone once with no AI call and no cost. One that was blocked only by an empty measurement becomes To check. Published sessions keep their drawings until they are redrawn for another reason.

## Try it yourself
On the work Mac, with its real data, on your side tables.
1. Build and open the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   tools/release/release.sh --sdk <Sony SDK folder>
   ```
2. Wait a few seconds, then open the stool's session (Side Tables, "side flat"). Its drawing, which said Needs points for Shelf height, now reads To check with only its depth line. Approve it. Settings → AI spending shows no new illustrator cost.
3. Open a side table with a shelf whose Shelf height is not typed yet. Its drawing is To check without the shelf line. Type the shelf height. Within seconds the drawing shows the line, or asks for points if the AI could not find the shelf.
4. On a card that asks for the shelf's points, press **Not on this piece**. The card says "Shelf height is left out · Show it again", reads To check and can be approved. Press Redraw: the line stays out.
5. Press **Show it again**. The card asks for the shelf's points again.
6. Settings → Dimensions → Side Tables: switch Shelf height to Required. Change a value on a piece where the shelf was left out: the drawing asks for the shelf again, and the card has no Not on this piece.
7. Publish a session whose shelf line was left out. The shop still receives its Shelf height value.

## Choices made for you
- Lines placed by a rule (outer edges, gaps) are still worked out even when they have no value, at no cost, so they appear the moment the value is typed. Only lines that need the AI wait for it. Nothing to change here.
- "Not on this piece" is kept when the piece gets a new photo. The book says it resets only when the guide line itself changes, so a new photo does not bring the line back. Say "forget left-out lines on a new photo" to change it.
- Switching a measurement to Required doesn't erase a left-out choice, it just ignores it. If you switch Required off again without changing the line, the line is left out again. Say "erase the choice when Required is switched on" to change it.
- The third button always leaves out the same line the card is asking about. If two lines are missing, the card asks about the next one after that. Nothing to change here.
- A drawing asks for approval again only when it changes into Needs points. One that was already Needs points and stays so doesn't ask twice, and a redraw that ends To check keeps its approval as before. Nothing to change here.
- The one-time redo at the update only touches drawings that said Needs points. No other drawing looks any different, so no other drawing is redone. Nothing to change here.
- A published session's drawing that was blocked only by an empty measurement stays Needs points until it is redrawn (Redraw, or a value change). Its card names no missing line in the meantime. Say "redo published drawings too" to change it.
- When the AI is asked for a line that got its value later, it is asked about every line of the view that still needs it, in one run, as before. Nothing to change here.
- The buttons read Place points, Not on this piece, Remove: the main action first, the one that deletes last. Nothing to change here.
- The example in Settings (Try on) still asks about every line, because it is not a piece. Nothing to change here.
- A sum line with a missing member still says "Width + Extensions: Width has no value". That is a note, and it never blocks the drawing. Nothing to change here.

## Not yet
- "Not on this piece" is offered only when a drawing asks for points. A line that was drawn can't be left out from the card yet. Remove it from the guide, or switch its measurement off for the set.
- The phone shows no drawings, so nothing changes there.

## Needs you
Nothing.
