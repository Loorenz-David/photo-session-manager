# Phase VA3a_views_backend: the engine behind the new Views page

## What you can do now
Nothing new is on screen yet. This phase builds the machinery the new Views page (next phase) will use. A line can now
be drawn by hand with its two ends, set a little further out, and have its number on either side. A view can have an
example drawing made from your own photo of the shot (one style call and one check, about 3¢, only when you ask). The
page can show that drawing "as published" with real sample numbers, suggest how each line should be placed, and keep
lines you have not confirmed yet as drafts, so nothing half-done reaches a piece. Instead of paying for a new example,
you can reuse one you kept or a recent piece's drawing for free. The app never leaves an example stuck "in progress"
after a quit. Your existing views, guides and piece drawings work as before.

## Try it yourself
On the work Mac, with its real data. No cost.
1. Build and open the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   tools/release/release.sh --sdk <Sony SDK folder>
   ```
2. Settings → Dimensions → a view: the old views editor opens and its lines are as before.
3. In a session, make a piece's drawing: it is drawn as before.
4. Settings → AI spending: no new cost appears.
The first example drawing (about 3¢) is made when the Views page arrives in the next phase.

## Choices made for you
- When you confirm a drawn line on a side that already has lines, it goes in the next free row outward. When you redraw
  a line on the same side, it keeps its row. Nothing to change here: the review asked for this.
- "As published" writes numbers exactly as a piece's drawing does (a sum of 30.7 and 16.9 reads 47.6 cm, a list on a
  normal line shows its total). Where a piece would draw a line without a number because the field's unit is unknown,
  the example shows the measurement's name instead. Say "leave the number off there too" to change it.
- When an example drawing fails, the page shows the plain reason ("rate limited", "offline", "cost limit") and not a
  technical dump. Nothing to change here.
- The example drawing is the only thing that spends money. It is made only when you press make, never by itself, and its
  photo is sent in greyscale at no more than 1536 pixels on the long side. It is checked once like a piece's drawing and
  never retried by itself; what the check noticed is kept to show beside "Redraw example". Say "retry once when the check
  finds something" to change it.
- Settings' AI calls count in the day's and month's totals and in the daily limit, but are not listed under a session.
  Nothing to change here.
- A view keeps one example drawing per shot it used, so going back to an earlier shot costs nothing. Nothing to change
  here.
- A line drawn across that only matches the outer edges is kept as "drawn like the example". Nothing to change here.
- Moving a line's ends recomputes how it is placed but keeps its row and its side settings. Say "reset the line when I
  move it" to change it.
- The example drawing tells the page to refresh its outline and lines when it changes. Nothing to change here.

## Not yet
- The Views page itself (next phase).
- The app suggesting lines for you (the setup call) and placing hand-drawn lines on new pieces (later phases). Until
  then, a line drawn "like the example" is shown as needing points on a piece.
- Twelve small rough edges noted by the review, for example a hand-drawn line across a gap usually loses its height.
  None blocks anything; they are listed for later.

## Needs you
Nothing.
