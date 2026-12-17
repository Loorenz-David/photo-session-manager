# Phase UCn_settings_and_export: trust switches that stay saved, and an export that works

## What you can do now
In Settings › Research, a "Doesn't need my approval" switch now stays as you left it: close Settings, come back, and it
is still on; switching another field or pressing Save never undoes an earlier switch. Trusted sites and Reset are kept
the same way. If a save is refused, the reason shows right under the switches and the switch goes back. Export research
works again for any range of days, also the days you used the Views assistant: its runs are in a `setup` folder of the
zip, and a run whose item you deleted is still exported. If the folder chooser itself fails, its message shows under
Export and you can simply try again.

## Try it yourself
1. Start the app on your dev data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-uc2/apps/desktop
   PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev
   ```
2. Open Settings › Research. Under "Fields that need no approval", turn on "Doesn't need my approval" for Country.
3. Close Settings, open another page, then open Settings › Research again: Country is still on.
4. Turn on Wood, change "Per run (USD)", press Save research settings, close and reopen: both switches and the new amount
   are there.
5. Research an item: Country and Wood are filled in without waiting for review.
6. In Export research choose "Runs started between" with today's date and export: a zip is written; if you used the
   Views assistant that day, it has a `setup` folder holding those runs.
7. Optional: the app's log now has one line per settings save. Look for it with:
   ```
   grep "settings.saved" ~/Library/Application\ Support/com.loorenz.sessionmanager/logs/psm.*
   ```

## Choices made for you
- A switch still saves the whole Research page as shown (as before), now one save after the other so none is lost.
  Say "save only the switch" to change this.
- A refused switch says why right under the switches; other refusals stay where they were. Say where you want it
  instead.
- The app's log gets one line per settings save naming which part was saved and whether it was refused (never a value).
  Say "no settings log" to remove it.
- That log line is written once the settings file is saved, just before the app switches to the new settings; in the
  very rare case the switch-over itself fails, the line still says "saved". Say so if you want it written later.
- A run whose item was deleted is exported in a folder named by its item number alone. Say which name you prefer.

## Not yet
Nothing of this phase is left for later. One small leftover is on the list for later: if you flip two switches very
quickly and the save is refused, the first switch can show as on although it was not saved (reopening Settings shows
the truth).

## Needs you
Nothing.
