# Phase CR15_shutter_first: the shutter fires first, without focusing twice, and the Mac shows the quick picture

## What you can do now
When you press the shutter on the phone, it is sent to the Mac at once, even if a move or another action is still on its way. On the Mac it no longer waits behind other phone actions. It also no longer waits for the session to be rebuilt, so the camera fires before anything else is answered. If you tapped a shot just before pressing, the photo still lands in the shot you chose.

If you tapped to focus and the point turned green less than 10 seconds ago, the camera fires without focusing again. This also works for the Mac's own Capture button. Otherwise it focuses as before.

The Mac now shows the quick picture too: in the container, the waiting tile, the photo grid and the large view. It also shows in the hover peek and in the search window's pinned photo. The Mac also reuses the session it just built while nothing has changed, so it answers the phone faster. Finally, the log records when you pressed the shutter on the phone, so a late shutter can be traced.

## Try it yourself
1. Build and start this branch on the work Mac, with the camera helper built for the real camera. Replace `<sdk root>` with where the Sony Camera Remote SDK is installed; the orchestrator can also make this build for you:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-corrections
   tools/sidecar/build.sh --sdk <sdk root>
   cd apps/desktop && npm run tauri -- dev
   ```
2. **The Mac shows the quick picture.** Open a real session with the phone on Wi-Fi and shoot from the phone. The Mac's container, and the large view when you open the photo, should show the picture at once, under the sweep, until Capture One's picture replaces it. Hover a photo number in the form, or pin the photo in the search window, while it is still quick: the same picture should show.
3. **Shutter right after a shot change.** On the phone, tap a shot (or Next) and press the shutter straight away. The camera should fire at once, and the photo should land in the shot you tapped.
4. **Tap to focus, then shoot.** Tap to focus on the phone. When the point turns green, press the shutter: there should be no second focus sound or pause. Wait more than 10 s and shoot again: it should focus first, as before. Try the same with the Mac's Capture button.
5. **Several actions in a row.** Move a photo, choose a shot and press the shutter quickly, one after the other. The photo should be taken at once, and the rest should settle in the background.
6. Bring back that day's log:
   ```
   ~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log
   ```
   Three kinds of line matter here. The `capture.tap … tap_to_mac_ms=` lines tell how long each press took to reach the Mac. The `capture.request … af=` lines tell whether the camera focused (`af=0` means it did not focus again). The `phone.view … ms=` lines tell what each session read cost.

## Choices made for you
- **Only your newest tap-to-focus counts.** If you tap again, or clear the focus point, the earlier green no longer skips the focusing until the new tap turns green. Say "keep the earlier success while a new tap is on its way" to change this.
- **A shot you tapped that had not left the phone yet is not sent at all.** The shutter carries it. If a shot choice that was already on its way is refused because the shot has a photo, the phone says nothing, because your photo still goes to the shot you saw. Say "always tell me when a shot choice is refused" to change this.
- **The Mac remembers which shot each phone shutter named** for up to a minute, at most 32 at a time. It forgets them when you switch session; after that, a photo goes to the Mac's current shot, as before. Say "remember named shots longer" to change this.
- **If the shot you named already has a photo,** the phone shows no waiting tile there. The shot still counts as taken, and the current shot moves on. Say "show a waiting tile on a filled shot" to change this.
- **The Mac reuses a session it just built for up to 2 seconds** while nothing has changed. So a template or settings change made on the Mac can take up to 2 seconds to show on the phone's next read. Say "always rebuild after a template change" to change this.
- **A shutter press that got no answer** (a Wi-Fi hiccup) is sent again after 1 second, or as soon as the connection is back. It is never fired twice: the Mac recognises a press it has already handled.
- **The hover peek and the pinned photo show the quick picture without the loading sweep**, as the camera's live frame (not turned upright). The tiles keep the sweep. Say "show the sweep on the peek too" to change this.
- **How long the Mac took to build a session read** (`build_ms` in the log) includes waiting for the database. A large total with a small build means the time went somewhere else.

## Not yet
- Framing the photo on the quick picture before the real picture arrives comes in the next phase.
- Capture One's own picture still takes about 10 seconds after the shutter; that part is Capture One's.
- The camera body's own shutter button still focuses as the camera decides.
- The real cause of the slow 0.6-second answers is not confirmed yet. On a test copy with 400 sessions, building a session read took about 1 millisecond, so the time is probably spent waiting for the database or for other actions. The new log lines from your next real session will show where it goes.

## Needs you
Nothing.
