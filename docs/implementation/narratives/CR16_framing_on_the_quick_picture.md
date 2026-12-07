# Phase CR16_framing_on_the_quick_picture: crop the photo on the quick picture, before the real picture arrives

## What you can do now
Right after the shutter, you can frame the photo on the quick picture instead of waiting about 10 seconds for Capture One. On the phone, tap the waiting tile that shows the quick picture and Reframe opens on it. On the Mac, click the waiting container (or the waiting tile) and Compose opens on it.

The crop you make there is kept on that shot. When the real photo arrives, it becomes the photo's crop, and the shot's usual framing is not applied over it. A crop you finish just after the photo landed still goes to the photo, unless someone changed that photo's crop in the meantime. On the Mac, an editor left open while the photo lands carries on with the photo itself. Compose on a photo that only has its quick picture so far now shows that quick picture.

## Try it yourself
1. Build and start this branch on the work Mac, with the camera helper built for the real camera. Replace `<sdk root>` with where the Sony Camera Remote SDK is installed; the orchestrator can also make this build for you:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-corrections
   tools/sidecar/build.sh --sdk <sdk root>
   cd apps/desktop && npm run tauri -- dev
   ```
2. **Phone.** Open a real session with the phone on Wi-Fi. Shoot from the phone, then at once tap that shot's tile in the dock (it shows the quick picture under the sweep). Reframe should open on it. Crop, press Done. When Capture One's picture arrives (about 10 s), the crop should be the same.
3. **Mac.** Shoot, then at once click the shot's container on the Mac. Compose should open on the quick picture. Crop, and keep the editor open while the real picture lands: the editor should carry on with the photo, and the crop should stay.
4. **Crop while it lands.** Open Reframe on the phone just after the shutter, and press Done about 5–10 s later, as the photo arrives. The crop should be kept.
5. **Retake.** Crop a quick picture, then Retake that shot. The new shot should start from the shot's usual framing, not from the old crop.
6. **Camera upright.** Crop the quick picture of an upright photo. When Capture One's picture arrives it should ask to "Re-frame", as before (live view is the camera's sideways picture).
7. Bring back that day's log:
   ```
   ~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log
   ```
   Each crop saved before the photo shows a `quick.framing_saved` line. Each crop that became the photo's shows a `quick.framing_carried` line.

## Choices made for you
- **Reset on a quick picture gives the app's default framing** (your default shape, centred), the same as Reset on a photo, not the shot's preset framing. Say "Reset on a quick picture goes back to the shot's framing" to change this.
- **Making the crop on the quick picture adds no undo step**, because the photo did not exist yet. A crop finished after the photo arrived adds one, like any crop. Say "let me undo the crop made on the quick picture" to change this.
- **The starting crop follows the shot's container**, even when that container already holds a photo you placed by hand. In that case the photo actually lands in Condition with the default framing, unless you saved a crop.
- **The Mac also offers the crop on a waiting shot in a session that is not the active one**, but saving it there is refused. Say "hide the crop outside the active session" to change this.
- **If Capture One's picture already replaced the quick picture**, a late crop is checked the way a photo's crop is checked.
- **The `quick.framing_saved` log line is written only for crops saved before the photo arrived.** A crop that goes to the photo is logged as a normal photo crop.
- **On the phone, Reframe keeps the quick picture it opened on until you press Done or Cancel**, even if the photo arrives meanwhile. Done then shows the crop on the photo.
- **On the phone, if the Mac sent no framing for that photo or quick picture**, Done changes nothing on screen until the Mac answers.
- **On the Mac, every waiting tile that has a quick picture opens Compose**, including a Condition waiting tile in a session with a template, as on the phone.
- **While Compose is on a quick picture, the counter at the top reads "Main 0 of N"**, because the photo does not count until it arrives.

## Not yet
- A shot with no quick picture still has nothing to crop until its photo arrives, as before.
- Only one crop is kept per shot.
- **A small known edge on the Mac.** If you are still adjusting the crop at the very moment the photo arrives (for example holding an arrow key), the next save can be refused before the editor switches over to the photo. You would see "Not saved" and the crop steps back once; the next adjustment saves normally. This is noted for a follow-up.

## Needs you
Nothing.
