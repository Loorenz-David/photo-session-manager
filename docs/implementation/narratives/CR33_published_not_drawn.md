# Phase CR33_published_not_drawn: Published sessions are not drawn on their own, and the note says when a drawing changed

## What you can do now
The app no longer draws a dimension drawing by itself for a session you have already published. This covers opening the app, a new photo arriving, the short wait after a photo, and a measurement line that needs the model. You can still press Draw, Redraw or Send back on a published session, and tapping the piece or choosing the other attempt still works too. When the app holds a drawing back, the log says so once for that session. Redraws that need no model call still happen on a published session, such as a changed width or placing points by hand. When a drawing changes a published session, the "Changed after publishing" note now names it: "New dimension drawing", "3 new dimension drawings" or "Dimension drawing redrawn". It no longer says "edited in the app" for a drawing.

## Try it yourself
On the work Mac, with its real data.
1. Build and open the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   tools/release/release.sh --sdk <Sony SDK folder>
   ```
2. Open today's log:
   ```
   open ~/Library/Application\ Support/com.loorenz.sessionmanager/logs/
   ```
   For each published session that has a view ready but never drawn, there is one line `illustrator.skipped session=… reason=published`, and no `illustrator.queued … kind=draw` line for those sessions. No new "Changed after publishing" mark appears. The three sessions marked on 9 December keep their mark and still say "edited in the app".
3. On a published session with no drawing, press Draw on a card. The drawing arrives, and the session shows "Changed after publishing · New dimension drawing".
4. On a published session that has a drawing, change a width. The drawing is redrawn at once, and the note says "Dimension drawing redrawn".
5. On a session you have not published, take a new photo for a view's shot. It is drawn by itself, as before.

## Choices made for you
- The "held back" log line is written only when automatic drawing is switched on. With it off, nothing is held back because of the publish, since nothing would have been drawn anyway. Say "log published sessions even with automatic drawing off" to change it.
- The drawing settings are read once at the start of each check of a session, not several times during it. You will see no difference. Nothing to change here.
- The note counts each delivered drawing since the publish, including a drawing you asked for again. "Dimension drawing redrawn" appears once, however many times a value changed. Say "count the redraws too" to change it.
- Changing a measurement line on a published session, when the new line needs the model, leaves that spot for you to place by hand ("Show where …" on the card), the same as with automatic drawing off. Say "ask the model for the spot on published sessions too" to change it.

## Not yet
- Drawings already made by the start-up on 9 December are unchanged. Those sessions keep "edited in the app" until you publish them again.
- The phone does not show the reasons. It never has.
- A drawing run already waiting when you published still finishes.

## Needs you
Nothing.
