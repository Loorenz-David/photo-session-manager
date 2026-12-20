# Phase NE6_following_and_pinning: which photos follow a look change, and published photos stay as they were

## What you can do now
Nothing new is on screen yet. Underneath, every photo now remembers which look it started with: the look its template shot names, a property rule's look for that shot, or otherwise the main look from Settings (a photo that lands in Condition gets the condition look). Later, when you change a look, only photos that still follow it change. A photo you adjusted by hand keeps its look as it was, and a published photo never changes by itself. Publishing now freezes how each published photo is developed; exporting does not. Undo and redo bring a photo's development back exactly. A copy to another session keeps the look and your adjustments, but it is never frozen.

## Try it yourself
1. Run this phase's checks (about two minutes):
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   cargo test -p psm-testkit --test suite -- native::ne6_pinning::
   ```
   Every line ends in `ok` (34 tests).
2. Start the app and work as usual: shoot or import into a templated session, use Back to template, reclassify, undo and redo, publish.
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager/apps/desktop && npm run tauri -- dev
   ```
   Everything looks and behaves as before. The rules added here only show once looks and adjustments are on screen in later phases.

## Choices made for you
- If a look chosen in Settings has since been deleted, new photos still record it and develop as if they had no look. Say "use the main look when the chosen one is gone" to change this.
- If no condition look is set in Settings, Condition photos get no look, not the main look. Say "Condition photos use the main look when no condition look is set" to change this.
- If the app cannot develop a photo right now (no engine, or the photo's file is still being checked), an adjustment on it is refused and nothing is saved. Back to template still sets the right look and develops the photo later. Say "queue the adjustment until the photo can be developed" if you want it accepted.
- "Undo is no longer possible because the photo changed" is judged only on what a person sets: the look, the adjustments, the "changed by hand" mark and the frozen state. Nothing to decide.
- Older photos without development data still get it the first time the app needs it. Only the plain "show me the photo" read stopped creating it. Nothing to decide.
- A photo published before the app ever developed it, whose camera is not yet known, is frozen without a camera calibration. No calibrations exist yet, so nothing changes today. A later phase closes this gap.
- When the app develops a photo by itself, it does not tell the window. The window updates once the new picture is ready. Your own changes and look changes do tell the window straight away. Nothing to decide.

## Not yet
- Choosing a look, the adjustment sliders, "Back to look", "Copy to selected" and "Save as look" arrive in later phases. So does choosing a look per template shot.
- Re-develop for a whole session or selection comes later. So do native exports and native publishing.
- A change to the main look reaches every photo that follows it, all at once. How long that takes on a large library will be measured when look saving is on screen.

## Needs you
Nothing.
