# Phase VA3a_views_backend: What the new Views page stands on (nothing new on screen)

> Draft written at planning (2026-12-09) from `plans/VA3a_views_backend.md`. The reviewer replaces it at approval with
> what was actually built.

## What you can do now
Nothing new to see yet. Underneath, the app can now make a view's example drawing from the shot's black-and-white
example photo in the house style (one drawing and one check, about 3¢, counted in AI spending), or reuse a kept or a
recent piece's drawing for free; it keeps one example per shot, never makes one by itself, and never leaves one stuck
"in progress" after a quit. A line can now carry the two ends you drew, a distance from the piece and where its number
sits; the app works out from your drawn ends whether the line is an outer-edge, gap or repeated-parts line, or one drawn
by example. Lines you have drawn but not finished are kept apart from the guide, so nothing half-done reaches a piece.

## Try it yourself
On the work Mac, with its real data. No cost.
1. Build and open the app (`tools/release/release.sh --sdk <Sony SDK folder>`).
2. Settings → Dimensions → a view: the views editor works as before.
3. Make a piece's drawing in a session: it is drawn as before.
4. Settings → AI spending: no new cost.

## Choices made for you
- The example drawing is made from the shot's example photo turned black and white, at most 1536 px, checked once like a piece's drawing, and never retried by itself. What the check noticed is kept to show beside "Redraw example". Say "retry once when the check finds something" to change it.
- Settings' AI calls count in the day's and month's totals and in the daily limit, but are not listed under a session. Nothing to change here.
- A view keeps one example drawing per shot it used, so going back to an earlier shot costs nothing. Nothing to change here.
- A line drawn across that only matches the outer edges is kept as drawn by example. Nothing to change here.
- Until drawing by example arrives (VA5a), a line drawn by example asks for its points on new pieces ("Show where … goes"). Nothing to change here.

## Not yet
- The Views page that uses all this (VA3b).

## Needs you
Nothing.
