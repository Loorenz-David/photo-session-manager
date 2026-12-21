# Phase NE14_readiness_and_redevelop: the app measures itself, and Re-develop

## What you can do now
The app now keeps a record of how its own developing performs. For every photo it notes how long the first native
preview took after the photo arrived, how long each edit took to show in the editor, and how long each exported file
took. A photo the app cannot develop after eight tries is counted as a failure, and Health names its RAW file until a
later try works. From these records the app builds a readiness report for the four checks in the plan for leaving
Capture One: enough native photos over two weeks with no failures, colour close to your camera's reference, your own
side-by-side judgement (stored only when you mark it), and speed (previews within 2 seconds, edits within 0.15 seconds,
exports within 3 seconds, for most photos). The report never switches anything by itself; the switch stays yours.

There is also a **Re-develop** action for a session or a selection. It moves those photos to the current engine and
the current look, on purpose. Photos you pinned stay pinned. It runs in the background behind what you are looking at,
and one Undo puts the photos back as they were. If the engine's RAW reader has changed, a framing the app chose is
redone for the new reader, and a framing you set by hand is marked for you to check. Without Re-develop, nothing
changes on its own.

## Try it yourself
About 3 minutes. The report's card and the Re-develop buttons arrive in the next phase, so today you can only check
that the pieces work.
1. In Terminal, in the project folder:
   ```
   cargo test -p psm-testkit --test suite -- native::ne14_readiness::
   ```
   Every line ends `ok` (12 lines).
2. Use the app for a few photos in a native session: shoot or import, edit, export. The numbers this produces will
   be on the readiness card in the next phase.

## Choices made for you
- **The app keeps the newest 5,000 records of each kind** (previews, edits, exports, failures). The review changed
  this from a shared 5,000: under a shared limit, a long editing session pushed old failures out, and the report
  could have said "no failures" after a real one. Now edits can never push a failure or a preview record out. Say so
  if you want a different number.
- **"Days covered" counts calendar days, up to today, on which at least one photo got its first native preview.**
- **A develop that works on a retry is not a failure.** A photo now gives up after eight tries; before this phase it
  retried forever. A photo still waiting for its RAW fingerprint keeps waiting and is not counted as a failure.
- **Export time covers the whole file:** developing the RAW, framing, saving the JPEG. Re-exporting an unchanged
  photo copies the saved file and adds no time.
- **"The camera of the most recent photo"** (for the colour check) is taken from the newest photo the app has RAW
  details for. Say so if you would rather it used the newest capture time.
- **The preview time is counted from when the photo arrived in the app.** If you switch an old session to native
  developing, its photos record a very long "preview time" and hold the speed check back for a while. The planners
  will look at counting only photos that arrive while native developing is on.

## Not yet
- The readiness card, its "I've compared them" mark, and the Re-develop buttons come in the next phase.
- Undo of a Re-develop restores the photos' look and settings, but not a framing the Re-develop redid or marked for
  checking. That is noted for later.
- The card will show fresh counts only if it re-reads them; this is noted for the next phase.

## Needs you
Nothing.
