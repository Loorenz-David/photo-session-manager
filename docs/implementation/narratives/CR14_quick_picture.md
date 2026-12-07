# Phase CR14_quick_picture: the picture you just took shows at once, on the phone and on the Mac

## What you can do now
When the camera fires, the live picture the Mac holds at that moment becomes the shot's picture straight away. This
works whoever pressed the shutter: the phone, the Mac or the camera body. The picture appears on the Mac (in the
container, the photo grid and the large view) and on the phone (in the strip at the bottom and in the Preview), with
the loading sweep running over it. Capture One's finished picture replaces it, usually 6–13 seconds later, and the
sweep stops. The camera's built-in JPEG no longer shows in between.

Once the photo's file has reached the Mac (a few seconds after the shutter), you can crop it on this quick picture.
When Capture One's picture arrives, the crop stays the same. On the phone, the shutter now also shows the picture you
just saw on that shot and moves to the next shot at once. If the camera does not fire, the shot comes back and the phone
says "Not taken. Try again."

## Try it yourself
1. Build and start this branch on the work Mac, with the camera helper built for the real camera (replace
   `<sdk root>` with where the Sony Camera Remote SDK is installed; the orchestrator can also make this build for you):
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-corrections
   tools/sidecar/build.sh --sdk <sdk root>
   cd apps/desktop && npm run tauri -- dev
   ```
2. **From the phone.** Open a real session over Wi-Fi with the phone connected. Hold for live, frame the shot and press
   the shutter. The shot should show the picture you just saw at once, with the sweep over it, and the next shot should
   be current straight away. About 6–13 s later Capture One's picture should replace it, and the sweep should stop.
3. **From the camera body.** Press the camera's own shutter. Within about a second the shot should show the quick
   picture on the phone and on the Mac: in the container, in the grid, and in the large view when you open it.
4. **Crop on the quick picture.** A few seconds after the shutter, open the photo. Use Reframe on the phone (or compose
   on the Mac), crop and press Done. When Capture One's picture arrives, the crop should be the same.
5. **Camera upright.** Take a photo with the camera held upright and crop it on the quick picture. When Capture One's
   picture arrives, the photo should ask you to "Re-frame". This is expected: the live picture is always the camera's
   sideways picture.
6. **No live picture.** Shoot with live view off, or with the camera on Capture One's tether. The shot should show the
   sweep, then the photo, as before.
7. **A shot that never arrives.** Fire, then cancel the transfer on the camera. The quick picture should stay as "on its
   way". The "taken but not received" notice should show after a minute, and the tile should go after five minutes.
8. **Dark pictures, and a slow shutter.** Look at the first quick pictures. If any is dark (the camera may blank its
   live view at the shutter), say so. Also say if a phone shutter press ever seems to fire the camera late. Bring back
   that day's log:
   ```
   ~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log
   ```

## Choices made for you
- **The Mac's sweep uses the Mac's own colours:** dark grey with a band of the Mac's off-white background. In the dark
  theme the two swap, so it shows a light tile with a dark band. Say "use the phone's grey and white on the Mac too" to
  change this.
- **A waiting tile on the Mac without a template** sits at the end of Main. In a session with a template, a shot taken
  in Free waits at the end of Condition, and the folded strip shows only real photos. Say "show waiting tiles in the
  folded strip" to change this.
- **The Mac's large view keeps the quick picture under Capture One's picture until that one has loaded**, so nothing
  flashes in between. Nothing to decide here.
- **On the phone, the sweep over a quick picture starts once that picture has loaded.** Before that, the usual plain
  loading tile shows. Say "show the sweep before the picture loads" to change this.
- **The phone keeps only its last live frame**, until the next frame is drawn. It is used only if it was drawn less
  than a second before the press. Say "allow an older frame" to change this.
- **The phone's shutter now waits its turn** like every other phone action. If an earlier action is still on its way to
  the Mac, the shutter is sent right after it. Usually this is a few hundredths of a second. Say "let the shutter go
  first" if you ever feel a delay.
- **Quick pictures are kept in the app's own data folder** and deleted once Capture One's picture is there. One whose
  file never came is deleted after five minutes, and any left over after a day. Nothing to decide here.

## Not yet
- You cannot crop before the photo's file has reached the Mac. Until then the waiting tile shows the quick picture but
  takes no tap.
- If the camera's live view goes dark at the moment it fires, the quick picture may be dark. Step 8 checks this. Picking
  an earlier frame would need the Mac to keep more than one frame, and it does not.
- All of this has only been checked by the automated tests. Steps 2–8 above, on real Wi-Fi with the real camera, are
  the first real check.

## Needs you
Nothing.
