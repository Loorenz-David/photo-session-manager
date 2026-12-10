# Phase CR40_cut_at_crossings: Where lines cross, the guide line is cut

## What you can do now
When guide lines cross on a drawing, one of them now has a small gap where the other passes. There is no circle or other mark: the line just stops and starts again. Of two crossing guide lines, the longer one gets the gap. A guide line also gets a gap where it runs through another line's measurement line, its end slashes or its number, and those are never cut. A drawing where nothing crosses looks exactly as before. Unpublished drawings are redrawn once, shortly after the app starts, with no AI call and their approval kept; published drawings are not touched. In Settings, a note under a view's example drawing names the lines that cross, for example "Width and Shelf height cross on the example drawing. Put Width on top?". Try on recent pieces says how many of the tried pieces have each crossing ("… cross on 4 of 5 pieces. Put Width on top?"). The app never moves a line by itself, and nothing about crossings shows while you shoot.

## Try it yourself
On the work Mac, with its real data, on your coffee tables.
1. Build and open the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   tools/release/release.sh --sdk <Sony SDK folder>
   ```
2. Wait a few seconds after the app starts, then open an unpublished coffee table session. Its "front side" drawing shows Width's long guide line with a small gap where each Shelf height guide line crosses it. Shelf height's guide lines are whole, and there is no circle or mark. Settings → AI spending shows no new illustrator cost.
3. Open a published coffee table session. Its drawing is as it was.
4. Go to Settings → Dimensions → Coffee Tables → "front side". Under the example drawing you see "Width and Shelf height cross on the example drawing. Put Width on top?". Turn on **As published**: the gaps show.
5. Click **Try on recent pieces** and tick five coffee tables. The note says "Width and Shelf height cross on n of 5 pieces. Put Width on top?". With As published on in Try on, the gaps show.
6. In Width's line card, set its Side to Top. The note goes away, and unpublished drawings are redrawn at no cost with Width on top and no gap. Set it back to the bottom: the note and the gaps come back.
7. Shoot a piece in a session. Nothing about crossings is shown or asked.

## Choices made for you
- **Gap size:** the clear space is two and a half line weights on each side of the crossed line's middle, about 15 pixels of opening on the 1600-pixel export, and the same on every drawing. Say "wider gap" or "narrower gap" to change it.
- **Equal lengths:** when two crossing guide lines are the same length (within one pixel), the line further down the view's list gets the gap. Say "on a tie, cut the earlier line" to change it.
- **Small leftovers:** a scrap of guide line shorter than four line weights (before the first gap, or between two gaps) is not drawn, but the piece that reaches its own measurement line is always kept. Say "keep every scrap" or "drop shorter scraps too" to change it.
- **Nearly parallel lines** (within about 10 degrees of each other) do not count as crossing. Say "count shallower crossings" to change it.
- **A guide line shared by a total and its parts** (e.g. "Width + Extensions" over the leaves) does not count as crossing them. Say so if you want those cut too.
- **The suggested side** appears only when moving the line to the opposite side, on its first free row there, would make its guide lines noticeably shorter. Otherwise the note asks you to try another side or row. Say "always suggest the other side" to change it.
- **Which line the note names first:** the line that gets the gap at most of the crossings, because moving that line is what would remove them. Say "name the other one first" to change it.
- **Try on, one pair seen both ways round:** the pieces count as one pair, named the way most pieces name it. A side is suggested only when every one of those pieces suggests the same side for the same line. Say so if you want it counted differently.
- **The example-drawing note** appears only while the view's example drawing is ready. Without a ready example there is nothing to read crossings from.
- **The notes' look:** both notes use the same banner as the page's other notes (no new style). Say so if you want them to stand out.
- **A test detail with no effect on you:** the automatic tests draw their coffee table with a one-pixel opening in the shelf so the cut-out check accepts it, as it would a real drawing.

## Not yet
- The app does not move lines to avoid a crossing. You move them in Settings.
- The editing canvas in Settings draws lines end to end with no guide lines, so it shows no gaps. As published and Try on do.
- A published drawing gets its gaps only when it is redrawn for another reason.
- Sessions, the large view and the phone show nothing about crossings. That is by design.

## Needs you
Nothing.
