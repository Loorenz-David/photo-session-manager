# Phase CR40_cut_at_crossings: Where lines cross, the guide line is cut

*Planning draft (2026-12-10). The implementer rewrites this after the build, from what was actually built and checked.*

## What you can do now
When two lines' guide lines meet on a drawing, one of them now has a small gap where the other passes. The guide lines are the thin lines that run from the piece out to a measurement. For example, on a coffee table's "front side" view, Width's long guide lines run down past the legs to the bottom. Shelf height's guide lines run out to the right. Where they meet, Width's guide line stops just before Shelf height's and starts again just after it, so you can see which line goes where. There is no circle or other mark.

The longer of the two guide lines gets the gap. A guide line also gets a gap where it passes through another line's measurement line, its small end slashes or its number, so those are never cut. A drawing where nothing crosses looks exactly as before.

Unpublished drawings are redrawn once, a few seconds after the app starts, with no AI call and their approval kept. Published drawings are not touched.

In Settings, a note under the example drawing names the lines that cross, for example "Width and Shelf height cross on the example drawing. Put Width on top?". Try on says the same over the pieces it tried: "Width and Shelf height cross on 4 of 5 pieces. Put Width on top?". The app never moves a line by itself. You decide, and nothing about crossings is shown while shooting.

## Try it yourself
On the work Mac, with its real data, on your coffee tables.
1. Build and open the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   tools/release/release.sh --sdk <Sony SDK folder>
   ```
2. A few seconds after the start, open an unpublished coffee table session. Its "front side" drawing shows Width's guide line with a small gap where each of Shelf height's guide lines crosses it. Shelf height's guide lines are whole. Settings → AI spending shows no new illustrator cost.
3. Open a published coffee table session. Its drawing is as it was.
4. Settings → Dimensions → Coffee Tables → "front side". Under the example drawing: "Width and Shelf height cross on the example drawing. Put Width on top?". **As published** shows the gaps.
5. Open **Try on recent pieces** on five coffee tables: "Width and Shelf height cross on n of 5 pieces. Put Width on top?". As published in Try on shows the gaps.
6. Set Width's Side to Top in its line card. The note goes away, and unpublished drawings are redrawn at no cost with Width on top and no gap. Set it back to the bottom: the note and the gaps come back.

## Choices made for you
- **The gap's size:** about two and a half times the line's weight on each side of the line it crosses, roughly 15 pixels across on the exported 1600-pixel drawing. Say "wider gap" or "narrower gap" if it looks wrong.
- **Two measurement lines that cross** are both kept whole, as the book says. The note still names them.
- **Equal lengths:** when the two guide lines are the same length, the line further down the view's list gets the gap.
- **Small leftovers:** a scrap of guide line shorter than four line weights left between two gaps, or before the first one, is not drawn. The piece that reaches the measurement line is always kept.
- **Lines that run almost side by side** (closer than about 10 degrees) are not treated as crossing.
- **A total line over the same guide lines as its parts:** when a "Sum of…" line and its parts share a guide line, that is not a crossing.
- **The suggested side** is given only when moving the line to the opposite side, on its first free row there, would make its guide lines shorter. Otherwise the note asks you to try another side or row.
- **The editing canvas** in Settings does not draw guide lines, so the gaps show in As published and Try on.
- **Every unpublished drawing is redrawn once** at the start, even ones without a crossing. This costs nothing and does not change how they look.

## Not yet
- The app does not move lines to avoid crossings. You move them.
- The phone and the session screens show no crossing notes. That is by design.
- Publishing sends the same values as before. A published drawing changes only when it is redrawn for another reason.

## Needs you
Nothing.
