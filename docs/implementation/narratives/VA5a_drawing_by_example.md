# Phase VA5a_drawing_by_example: New pieces get the lines you drew by example

## What you can do now
Some lines match no outer-edge or gap rule, for example between the inner edges of two legs. Each new piece now gets those lines from one assistant call per drawing, about ½¢. The app shows the assistant your view's example with those lines drawn and named, your words for each end, and the new drawing. It keeps the ends the assistant finds only if both lie on the piece's outline. Points you placed yourself still win. The numbers always come from the piece's own values, never from the assistant. A line it doesn't find says "Show where … goes", and Place points works as before. Lines made before this change keep working until you edit them. The behind-the-scenes part of "Try on recent pieces" is also ready, but its screen comes in the next phase.

## Try it yourself
On the work Mac, with its real data. **This costs money:** about ½¢ for each new drawing that has such a line.
1. Build and open the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   tools/release/release.sh --sdk <Sony SDK folder>
   ```
2. Go to Settings → Dimensions → Views and pick a view that has its example drawing. Draw a line that no rule can describe, for example between the inner edges of two legs or two drawer fronts, and confirm it.
3. Shoot a new piece of that type, or reopen a session and let its drawing be made. The line appears on the new drawing without asking you for points. If the assistant didn't find it, the card says "Show where … goes". Place the points by hand, as before.
4. Change that piece's value for the line. The drawing shows the new number, and no new call is made.
5. Back in Settings, move one end of the line. Each piece of that type that is not yet published is drawn again once, with one new call.
6. Settings → AI spending: the calls are in today's total.

## Choices made for you
- If one photo is the source of two views that both have such lines, their two examples go to the assistant stacked as one picture, in one call. Say "one call per view" to change it.
- "Try on" will only accept pieces from its own list of the 12 newest drawings of the view. Say so if you want to pick older pieces.
- When the assistant is off (no key, offline, today's limit), "Try on" refuses even for a view whose lines need no assistant. Say "let Try on show rule-only lines when the assistant is off" to change it.
- Try on's preview pictures are kept with the app's other temporary pictures and are never written to the pieces. Nothing to change here.
- If the call fails or answers badly, only that line waits for your points, and the rest of the drawing is delivered. Nothing to change here.
- When the assistant can't find a line on a piece, it is asked again for that piece each time you edit a line of that view, as the older "spots" lines already are. Say "ask again only when I change that line" if this shows up in your spending.

## Not yet
- This phase was not tried in the real app, because the try-out is paid. The steps above are its first real run.
- The "Try on recent pieces" screen (the grid, marking a line that landed wrong, "Fix on the example") comes in the next phase.
- In a rare case, a line's card could show a short code like "day_limit" instead of words: the assistant stopped between opening the page and drawing the line. This is noted for the next phase that touches the card.

## Needs you
Nothing.
