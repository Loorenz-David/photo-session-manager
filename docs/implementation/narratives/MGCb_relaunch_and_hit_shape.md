# Phase MGCb_relaunch_and_hit_shape: no lost minutes after a crash (draft, written at planning; the implementer and the reviewer complete it)

## What you can do now
- **After a crash the app takes back its own time.** The Mac now remembers the last time it started. If it crashes or
  is forced to quit while you shoot, and you start it again, Manager still holds the time of the copy that crashed.
  The new copy sees that this time is its own and takes it over. Your next session is tracked straight away: no
  "Continued on another device" and no **Track here** to press.
- **Another Mac is never taken over.** If the running time belongs to a different Mac, or to an older start of this
  one, the app leaves it alone and says so, as before. Starting the app still never wakes a sleeping Manager.
- **One photographer needs no choice.** When Settings → Manager lists exactly one photographer, that person is the one
  shooting. The avatar shows their letter and Time tracking can be turned on in one go.
- **Fabric and swatch are gone from the search data too.** The previous phase stopped showing them. Now the Mac no
  longer keeps or passes them on, on the Mac or to the phone. The preview picture stays.

## Try it yourself
Only automatic tests have checked this so far. The live check against the local Manager adds two lines for the crash
(MGCb·C5) and is run before the review.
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
3. In Settings → Manager keep only `psm-test` as photographer. The avatar shows its letter without you picking anyone,
   and Time tracking turns on in one go.
4. Open `PSMT-01`'s session and click in the window. In a third Terminal, check that its Photography step is working:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-manager
   tools/manager_local/run.sh read PSMT-01
   ```
5. Make the app crash: `pkill -9 -x psm-desktop`. Within a minute, start it again with the command of step 2.
6. Open the avatar: it does not say "Continued on another device". Open `PSMT-01`'s session again and click in the
   window. `tools/manager_local/run.sh read PSMT-01` shows the step working again, and you did not press Track here.
7. Click **New session** and type `PSMT`. The "In Manager" cards still show their pictures and look as in the previous
   phase.
8. Press Ctrl-C in the first Terminal to stop the local Manager.

## Choices made for you
- "This Mac's previous start" means the last start that actually talked to Manager. A start with tracking off all
  along said nothing, so it cannot own anything.
- The Mac keeps that start's id in its own database, not in the settings file. If it cannot be read, the app plays
  safe and takes nothing over.
- When the app starts it still tells Manager "nothing yet" (you begin on the Sessions page). What changes is that this
  message is now accepted, so your next session is tracked straight away.
- The search data keeps Manager's category, because the proposed product type comes from it. Only the fabric and the
  swatch are gone.

## Not yet
- Nothing else is planned in this corrections batch. More corrections start when you bring the next batch.

## Needs you
Nothing.
