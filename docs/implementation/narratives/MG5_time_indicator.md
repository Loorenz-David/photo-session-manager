# Phase MG5_time_indicator: the header tells you what Manager is being told

## What you can do now
Both headers, the Sessions page and a session page, now show a small indicator after "Who's shooting?" and before the camera dot. It says in words what the app is telling Manager about your time. You may see **Tracking · PSMT-01**, with **· published**, **· no Photography task** or **· Manager can't tell which item** when that applies. You may see **Starting Manager… time tracking starts when it is ready**, with the start-up step on a quiet second line. Other messages are **Tracking was stopped in Manager · Continue**, **Continued on another device · Track here**, **Time tracking offline**, **Manager is not ready yet**, **Manager couldn't start · Try again**, **Manager is taking too long to start**, **Time tracking unavailable · Settings** and **Time tracking off**. After Manager restarts your time by itself, it shows **Tracking resumed** for four seconds. While nothing is being tracked, for example when you are idle, it shows nothing. The buttons do what they say. Continue and Track here start your time on this Mac, Try again wakes Manager once more, and Settings, or a click on "Time tracking off", opens Settings → Manager. Screen readers announce changes politely. The indicator never counts or shows minutes, because Manager keeps the time. A very long item name stays on one line inside its place, ends in "…", and shows the whole text when you hover over it.

## Try it yourself
Only automatic tests and a layout measurement in Safari's engine have checked this so far, not the running app against Manager.
1. In Terminal, start the local Manager:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-manager
   tools/manager_local/run.sh up
   ```
2. In a second Terminal, start the app on its scratch data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-manager/apps/desktop
   PSM_DATA_DIR=$HOME/psm-manager-dev npm run tauri -- dev
   ```
   Settings → Manager is set up as before: the key is pasted, a photographer and the reason are chosen, and Time tracking is on.
3. Open the `PSMT-01` session and click in the window. The header says **Tracking · PSMT-01**.
4. Make and open a session for `PSMT-04`. The header says **Tracking · PSMT-04 · no Photography task**.
5. In a third Terminal, put the local Manager to sleep:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-manager
   tools/manager_local/run.sh sleep
   ```
   Keep working in the window and wait about a minute. The header says **Starting Manager… time tracking starts when it is ready**, with the start-up step under it, then **Tracking · PSMT-04** again.
6. In Settings → Manager, replace the key with `wrong` and go back to the session. After the next change the header says **Time tracking unavailable** with a **Settings** button that opens the page. Paste the right key back.
7. Leave the Mac alone past the idle pause. The indicator goes quiet. Touch the window and it shows the item again.
8. Make the window as narrow as it goes. The indicator stays on one line, ends in "…" if it has to, and never covers the camera dot. Hover over it to read the whole text.
9. Press Ctrl-C in the first Terminal to stop the local Manager.

## Choices made for you
- **The fix: long texts are now cut inside the indicator's place.** The first review found that in the real layout a long item name ran out of its box and over the camera dot. The fix adds one style rule, and the text now ends in "…" at the indicator's edge. Short texts look exactly as before.
- **The indicator is at most about 340 points wide.** Because of that, the waking sentence loses its last few letters ("…when it is rea…"), and hovering shows it whole. Say "make it a little wider" or give shorter words if you want it to fit.
- **"Tracking resumed" is green, and a refused wake address shows as "Time tracking unavailable" in red.**
- **A note beats the kind of work.** If Manager can't tell which item it is, or the item has no Photography task, you see that note whatever kind of work is being tracked.
- **"Time tracking off" with no reason shows just that. An off reason the app doesn't know shows "Time tracking unavailable · Settings"**, the safer reading. A state the app doesn't know shows nothing.
- **"Time tracking off" is itself the link to Settings → Manager**, with no separate button.
- **If Continue or Try again is refused, a short message pops up** ("Could not continue tracking: …" / "Could not start Manager: …").
- **"Tracking resumed" stays longer than four seconds only while Manager still says resumed**, and a second "resumed" inside the four seconds does not restart the clock.
- **A Mac that never set up Manager shows "Time tracking off" in the header.** Say "hide it when Manager isn't set up" to change it.

## Not yet
- If Manager comes back by itself after "Manager couldn't start", and Test connection says **Connected**, the header keeps saying "Manager couldn't start · Try again" until you press Try again. It is noted for the live check.
- In the development app only, if you change page within the four seconds of "Tracking resumed", it can stay on "Tracking resumed" until the header is drawn again. The released app is not affected. It is noted for a later screen phase.
- If the header ever squeezes the indicator very narrow, the Continue / Try again / Settings button can stick out past it. This was seen only in a test row narrower than the app's smallest window. It is noted, to fix if you see it at step 8.
- Search, correcting time and the completion outbox come in the next phases.

## Needs you
Nothing.
