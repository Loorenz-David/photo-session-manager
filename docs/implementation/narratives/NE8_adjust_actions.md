# Phase NE8_adjust_actions: the editing actions behind the Look section

## What you can do now
Nothing new appears on screen yet. The Look section's panel arrives in the next phase. Underneath, the app can now do
everything that panel will ask of it: change a slider on one photo, send a photo back to its look, pick another look
for one photo or several, copy one photo's adjustments onto a selection, save a photo's adjustments as a new look, and
set a whole session's light trim. While you drag a slider, the app renders a quick picture of the change without saving
anything. The picture is kept in memory and shown from there, so the window never waits for image data. A whole slider
drag counts as one step, so one Undo takes it all back.

## Try it yourself
1. Open Terminal in the project folder and run:
   ```
   cargo test -p psm-testkit --test suite -- native::ne8_actions::
   cargo test -p psm-desktop ne8
   ```
2. Each command prints 8 lines ending in `ok`. They cover adjusting a photo, a refused out-of-range value, Back to look,
   the look picker, Copy to selected (with one Undo for all the photos), Save as look, the session trim, and the quick
   preview picture with its address.

## Choices made for you
- **Clearing a slider:** clearing a slider hands that value back to the look. For temperature and tint this means you
  can't force "as shot" over a look's value; Back to look does that. Say so if you want an explicit "as shot" setting.
- **Where a look came from:** the panel works this out each time it opens a photo; it isn't stored. If you deliberately
  pick the same look your template shot uses, it says "from the shot". If a template shot's look changes later, older
  photos from that shot say "picked". Say so if you want the origin stored instead.
- **Undo for a selection:** Copy to selected, and Back to look or a new look on several photos, are each one Undo step.
  That step lives in the session of the source photo (or the first photo), even when the targets are in other sessions.
- **What Copy to selected copies:** the source photo's own adjustments and its look. It never copies clean-up marks,
  which belong to one photo only.
- **Save as look:** the new look holds the old look's values plus the photo's own changes. The photo then uses the new
  look with nothing changed by hand, so it looks exactly the same. Undo puts the photo back, but the new look stays in
  your list.
- **Session trim:** the trim can be set for the whole picture, the piece and the background. Each change is added on
  top of the session's latest trim.
- **Setting "no look":** the look picker also accepts "no look".
- **Quick pictures:** each window keeps its 8 newest quick pictures in memory, at JPEG quality 85, and each window sees
  only its own.

## Not yet
- The Look section itself, with its sliders and buttons, comes next.
- Managing looks (rename, remove, match) comes after that, and so does removing a look you saved by mistake.
- When the app can't tell the piece apart from the background (a close-up, a hand in the frame), piece and background
  adjustments won't apply. The panel still has to show this to you.

## Needs you
Nothing.
