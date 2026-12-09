# Phase CR31_phone_reads_one_client: the phone remembers what it has read, so going back is instant

## What you can do now
The phone's page now remembers what it has already read from the Mac, the same way the Mac window has since the last two phases. Go back to the Sessions list and it is there at once, then quietly checks the Mac for anything newer and updates if something changed. Search for a text you searched before and its results show as soon as the short typing pause ends, while a fresh search runs behind them. Two New items in a row still each get their own SKU, because the phone never remembers a SKU. When the Mac app is quit and reopened, the phone accepts the restarted Mac's session again instead of waiting for numbers it already had. Reads also keep working when the phone believes it is offline, which happens on studio Wi-Fi without internet.

## Try it yourself
On the work Mac and the phone, paired, with the Mac's phone server on.
1. Build and open the app on the Mac:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   tools/release/release.sh --sdk <Sony SDK folder>
   ```
2. On the phone, open Sessions, open a session, then tap ‹ to go back to Sessions. The list is there at once and refreshes quietly.
3. Type "ab" in the box, clear it, and type "ab" again. The results show as soon as the short pause after typing ends.
4. Start two New items in a row: type a text, tap "New item · …", start it; come back to Sessions and do it again. Each shows its own SKU.
5. Leave the phone on a session. Quit Session Manager on the Mac and open it again. When the phone reconnects it shows the session again, and later changes on the Mac (move a photo, take a picture) still reach it.
6. Optional: turn off the phone's mobile data while it stays on the studio Wi-Fi. Changes on the Mac still show on the phone.

## Choices made for you
- A search typed again shows its earlier results at once and also asks the Mac again, so results never go stale. Say "show remembered search results without asking again" to change it.
- If the phone reconnects while it is still waiting for an answer from before, that late answer is thrown away and the phone uses the fresh one. Say "keep the late answer" to change it (not recommended: after a Mac restart it could be out of date).
- Pages added with "Show more" are dropped when the first page changes, and reopening Sessions shows the first page only, as before. Say "keep the extra pages when reopening" to change it.
- The phone can also remember a session's fields, but no screen uses that yet, as before. Say so if a screen should.
- The phone records what it shows at the same moment it draws the screen, so the screen never lags one step behind. Nothing to change here unless you see the dock flicker.
- The shared rule for when to read a session is unchanged; the phone only adds "forget what was remembered" at each reconnect. Nothing to change here.

## Not yet
- The phone remembers only until the page is reloaded; a reload reads everything once more, as today.
- The live picture and taking pictures are unchanged by this phase.

## Needs you
Nothing.
