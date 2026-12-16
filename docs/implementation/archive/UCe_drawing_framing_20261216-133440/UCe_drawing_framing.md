# Phase UCe_drawing_framing: You can frame a drawing like a photo

*(Draft written by the planner on 2026-12-16; the implementer updates it at the end of the phase.)*

## What you can do now
- The large drawing has a **Frame** button. It opens the same framing tool you use on photos (turn, flip, straighten,
  crop, the same controls and gestures) on the drawing without its lines.
- **Done** applies it at once, with no AI call: the lines are placed again on the framed drawing, the points move with
  it, and the lines and numbers stay sharp and level. **Cancel** changes nothing.
- The framed drawing is what you see everywhere: the card, the large view, Place points, Keep as guide and Shopify.
- A new drawing (Redraw) starts unframed. Placing again after a new measurement keeps the framing.
- On a published session, framing a drawing shows up as "Dimension drawing redrawn" among the changes, so it is sent
  again with the next publish.
- **Frame** is also in the AI review's Drawings section.

## Try it yourself
1. Start the app on the test data (same Terminal lines as before). No AI key is needed.
2. Open a drawing large and press **Frame**. Turn it, straighten it a little, crop it tighter and press **Done**: it
   comes back framed at once, without "Drawing…".
3. Press **Frame** again and then **Cancel**: nothing changes. Press **Place points**: you place on the framed
   drawing.
4. Press **Redraw** (needs your OpenAI key): the new drawing comes back unframed.

## Choices made for you
- The framing belongs to each drawing view, next to its export shape, and framing keeps an approval (unless a line can
  no longer be placed, which asks for points as a value change does).
- Where straightening uncovers the corners, the drawing's background shows through.
- The measuring page shows your guide's example drawings, not a session's drawing, so it does not change; a framed
  drawing you keep as guide is kept framed.

## Not yet
Nothing more is planned in this round.

## Needs you
Nothing.
