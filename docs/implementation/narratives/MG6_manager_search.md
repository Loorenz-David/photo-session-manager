# Phase MG6_manager_search: Finding pieces in Manager and correcting a wrong time, ready underneath the screens

## What you can do now
Nothing new is on screen yet, but the work underneath is done and tested. Once you have typed 3 characters, Session Manager can search Manager's pieces as you, and wake Manager if it is asleep. It answers "starting" straight away and gets the results when Manager is up. It recognises a Manager piece that is already on this Mac or in the shop, so the piece shows once and not twice. Picking a piece reuses or adopts the existing item, or makes a new one. That item gets Manager's link, and also its article number as the barcode if the item has no barcode yet. Manager's preview photo and upholstery swatch are only held in memory while the search is open. They are never saved on the Mac and never handed to the window as a web address. The phone gets the same search, pictures and "start from a Manager piece", through the same code. "Time on this item was wrong…" can now be sent to Manager, with clear answers: done, "no time recorded", starting, or failed.

## Try it yourself
Only automatic tests have checked this so far. The "In Manager" group and the correction menu come in the screens phase, so here you only check that nothing else changed.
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
3. Press **New session** and type `PSMT`. This Mac's items and the shop's products appear as before, just as quickly.
4. Open the `PSMT-01` session and click in the window. In a third Terminal, `tools/manager_local/run.sh read PSMT-01` shows it **working**, and the header indicator says it is tracking, as before.
5. Press Ctrl-C in the first Terminal to stop the local Manager.

## Choices made for you
- **Searching needs only the key.** It works with time tracking switched off. Nothing to decide.
- **Only one Manager search is kept at a time:** the last text typed, with its results and pictures. Typing again with the same text asks Manager nothing new. Say "keep a search per screen" if you want the Mac and the phone searching at once without disturbing each other.
- **If Manager could not answer a text** (an error, not "asleep"), that text keeps saying "Manager unavailable" until you change it or close the dialog. Say "retry the same text" to change it.
- **A piece counts as the same piece only when its SKU or barcode matches exactly** (same letters, same case) and nothing contradicts. If two Manager pieces match one row, neither is merged. Nothing to decide.
- **If an item already has a different Manager link, it is kept and noted in the log.** Its barcode is only filled in when it is empty. Nothing to decide.
- **The item type is suggested when Manager's category has the same name as one of the shop's product types,** ignoring capitals and spaces. Otherwise no type is suggested. Nothing to decide.
- **A picture that cannot be fetched simply doesn't show.** Nothing to decide.
- **The phone keeps a "starting" search alive only while it keeps asking** (10 seconds after its last ask). The Mac keeps it until the dialog closes. Nothing to decide.
- **On the phone, a taken SKU answers exactly as starting a new item does today.** The error code is the same for "taken on this Mac" and "taken in the shop", and the message says which. Nothing to decide.
- **A correction that hits a Manager error is retried after 1, 2, 4 … seconds while its dialog is open.** Closing the dialog stops it. While it retries it reads as "not answered yet". Nothing to decide.
- **During a wake, a heartbeat that found Manager asleep is not sent again after the wake.** The next one comes on its usual minute, as before. Nothing to decide.

## Not yet
- The "In Manager" group in New session, picking a piece there, the pictures and the "Time on this item was wrong…" menu and dialog all come in the screens phase. The phone's "In Manager" group comes in that phase too.
- If you search on the phone and the Mac at the same moment while Manager is starting, the Mac's box can stay on "Starting Manager…" until you type again. This is noted for the screens phase.

## Needs you
Nothing.
