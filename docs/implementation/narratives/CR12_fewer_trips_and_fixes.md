# Phase CR12_fewer_trips_and_fixes: a quicker phone, a camera that comes back, instant session switching, a quiet storage warning, and the two crop previews side by side

## What you can do now
When you tap a shot, drag a photo or swipe on the phone, the Mac's answer now carries the new state of the session. The
phone shows the change straight away, without asking the Mac again. Several changes in a row on the Mac cost the phone
one read, not one each. The phone also never swaps what it shows for something older. The phone app and the pictures it
has already loaded are kept, so reopening it is quicker. A picture request no longer writes to the Mac's database.

A camera that was switched off is checked for up to 3 seconds before the app reconnects, instead of hanging for 75
seconds. With the camera connected directly, opening another session is immediate: Capture One catches up a moment
later, and a photo you take right away lands in the new session. A storage warning that cannot change without a new
publish (the product is gone from Shopify, or Shopify is missing images) is shown once, says why, and is not retried
every 15 minutes. A file the camera link already filed becomes a photo about a second sooner.

When the live picture freezes, the log now shows how long it stood still at every step from the camera to the phone's
screen. In Settings → Shooting templates, a card with a comparison shows the two crop previews together in one row
under the two pictures, touching. Both pictures are now the same width.

## Try it yourself
1. Build and start this branch on the work Mac, with the camera helper built for the real camera (replace
   `<sdk root>` with where the Sony Camera Remote SDK is installed; the orchestrator can also make this build for you):
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-corrections
   tools/sidecar/build.sh --sdk <sdk root>
   cd apps/desktop && npm run tauri -- dev
   ```
2. **Fewer trips.** Open a real session over Wi-Fi with the phone connected. Tap empty shots, press Next, drag and
   swipe as you did on 30 November. Each change should show as soon as the Mac answers, with no second step. In the
   day's log you should see about one session read per change made on the Mac, not three to five. Each request line
   now ends with its time in milliseconds (`ms=`).
3. **Pictures kept.** Close the phone app and open it again. The app and the pictures you already saw should come
   back without loading again.
4. **Camera off and on.** Switch the camera off for a minute, then on again. It should be back within a few seconds.
   While it was off, the log shows `connect.unreachable` lines.
5. **Open a session.** Open another session. The Mac should show it at once, with Capture One following a moment
   later. Take a picture right away: it should land in the new session.
6. **Storage.** Look at the storage warning about the five items. It should name each item once and say why, either
   "the product is no longer on Shopify" or "Shopify is missing n image(s)". The log should no longer repeat it every
   15 minutes, including after you quit and reopen the app. Publishing such an item again makes it eligible for
   clearing again.
7. **Compare.** Settings → Shooting templates → Armchairs. On a card that compares with another shot, the two crop
   previews sit side by side under the two pictures, touching. Drag your own crop: your result follows it. Both
   pictures are the same width.
8. **Freezes.** When the live picture freezes, note the clock time and bring back that day's log:
   ```
   ~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log
   ```
   The guide's "How to read a freeze" explains how to find the step where the picture stopped.

## Choices made for you
- **The change counter starts from the Mac's clock.** Each time the Mac starts, the session's change counter starts
  from its clock time, so a relaunched Mac always counts higher than before. If the phone ever sees a lower number
  after a reconnect, it trusts the Mac anyway. Say "reset the counter differently" to change this.
- **How long the phone keeps pictures.** The phone keeps a picture for up to a year, but only when it asked for that
  exact version. Without the version, nothing is kept. The app's own files are kept for a year, the page itself is
  checked each time, and the icon is kept for a day. Say "shorter picture caching" to change this.
- **How an example's version is decided.** An example picture's version comes from its file name. Every new example
  gets a new file name, so a replaced example is always fetched again. Say "version examples by their date" to change
  this.
- **"Last seen" on a phone.** It is updated at most once a minute. Say "update last seen on every request" to change
  this.
- **The camera check.** It waits at most 3 seconds. It knocks on the camera's SSH port when SSH is in use, otherwise on
  its normal connection port. A camera that turns the knock away still counts as there, and the normal connect goes
  ahead. Say "longer camera check" to change this.
- **When Capture One falls behind a session switch.** With the camera connected directly, Capture One follows the
  session switch on its own. If it fails, you see the existing "Capture One is not following" warning. With a camera
  tethered through Capture One, opening a session still waits for Capture One, as before. Say "always wait for Capture
  One" to change this.
- **When the storage warning stops retrying.** An item is held back without retrying only when Shopify says the product
  no longer exists, or when published images are missing. Any other failure to read Shopify (network, server error) is
  still retried every 15 minutes. The warning remembers how many images were missing, so it reads the same after a
  restart. Say "retry blocked items daily" to change this.
- **Which files skip the one-second wait.** A file becomes a photo at once only when the camera link recorded filing it
  with the same size. Any other file still waits one second to make sure it is complete. Say "always wait a second" to
  change this.
- **Freezes that cross two log windows.** A freeze is counted in the 10-second window where the picture starts moving
  again, so one that spans two windows is still counted once. Say "count freezes where they start" to change this.
- **The crop previews' size.** In a comparison, both crop previews are the same fixed height. Yours sits on the left,
  the compared one on the right, and they meet in the middle. Say "make the results bigger" to change this.

## Not yet
- Taking a picture from the phone still makes the phone read the session once afterwards. The next phases make the
  phone's own actions instant and add the quick picture.
- The camera-side settings the 30 November notes leave to you are unchanged.
- The live picture's pacing is unchanged. This phase only measures where freezes happen. Bring back a day's log with
  a freeze, and the next step can be chosen from it.

## Needs you
Nothing.
