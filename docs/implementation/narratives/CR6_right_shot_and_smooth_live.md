# Phase CR6_right_shot_and_smooth_live: every photo lands in the right shot, a clear loading sweep, and a smoother live picture

## What you can do now
- **The right shot.** A photo now lands in the shot that was current when the camera fired, even when you tap the next
  shot before the photo arrives. On 29 November a photo taken with no item open was "claimed" by the next shutter, and
  from then on every photo landed one shot along. That can no longer happen. A camera report that comes after its file
  may now only take a file from the same item, filed at most 15 seconds earlier. For a shot the app asked for, the file
  must also have come after the request.
- **The loading sweep.** Every photo spot on the phone (the strip on the live screen, the Preview's photo row, the
  Preview's large picture) shows a clearly moving white band on darker grey. It runs from the shutter until the picture
  has fully loaded, including while it downloads. It used to vanish as soon as the download started, and the tile sat
  blank. An updated version of a picture you already see does not sweep again. A picture that could not be loaded
  stays plain grey and still.
- **A smoother live picture.** The phone now shows live frames at the even pace the camera took them, adding at most
  0.15 s. After a pause it jumps to the newest frame and does not rush through the backlog. When you come back to the
  phone after locking it or switching apps, a dead connection is noticed within 3 seconds and replaced at once.
- **Better logs.** The log now says how old each live picture was when the phone drew it. The camera helper's 10-second
  summaries now carry all their numbers (a bug had dropped them). Each helper start says which helper build ran and
  whether its installed copy was refreshed.

## Try it yourself
1. Ask me to build the app from this branch with the camera helper built for the real camera. The test helper has no
   live view and does not report its build. Then start it on the work Mac:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-corrections/apps/desktop
   npm run tauri -- dev
   ```
2. **The right shot.** Work a templated item. Right after each shutter, before its photo appears, tap the next empty
   shot on the phone, as you did on 29 November. Each photo must land in the shot it was taken on. Do this at least five
   times, including two quick shots in a row. Once, take a photo with no item open, then open the item and shoot: that
   stray photo must not push your next photos one shot along.
3. **The loading sweep.** After each shutter, the shot's tile shows a moving white band until the picture is really
   there. You should see the same in the Preview's large picture and in its photo row. A picture that failed is plain
   grey and still.
4. **The live picture.** Hold to see Live and watch it for a while, with and without photos uploading. It should move
   evenly with no rushes after a pause. During an upload it may be slower, but steady, and it should not feel later than
   before.
5. **Coming back.** Lock the phone or switch apps for about 30 seconds, then come back. Live should return within a few
   seconds without touching anything.
6. **Your comparison.** The camera now shoots RAW S: note the time you switched. If you can, do one stretch of about 15
   minutes with the camera on its cable and note when it starts and ends. Shoot wirelessly as usual the rest of the time.
7. Note the clock time of anything that went wrong (a wrong shot, a frozen or jerky picture, a slow return). Then bring
   back that day's log:
   ```
   ~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log
   ```
8. To run this phase's automated checks:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-corrections
   cargo test -p psm-testkit --test suite -- lv2_current_shot:: lv5_current_shot:: cr6_live::
   tools/sidecar/build.sh --stub --test
   cd apps/desktop && npx vitest run src/phone
   ```

## Choices made for you
- The phone's smoothing sits where the phone receives frames. It starts over whenever you hold, release or lock the
  picture, and whenever the connection is made again. Say "smooth in the picture itself" if you ever want it elsewhere.
- Frames waiting to be shown are not limited in number. At most 0.15 s worth of frames can wait. Say "cap the waiting
  frames" to limit them.
- To read the Mac's clock, the phone keeps its last 4 answers and trusts the quickest one. It ignores answers that took
  more than 5 seconds. Say "keep more clock samples" to change this.
- When the phone gives up on a silent connection, it also throws away any frames still waiting, then reconnects at
  once.
- Only the camera helper built for the real camera reports its build in the log. The test helper does not, because it
  never runs live view. Say "add the build to the test helper" if you want both.
- When no camera support is installed, the helper-copy line still shows the bundled helper's fingerprint, and "test"
  is reported before "no bundle". This only affects that log line.
- The loading sweep is drawn over the picture inside the same box, so no screen layout changed.
- The Mac answers the phone's clock question with the same clock that stamps each live frame.
- The automated check for the helper copy sets up a fake installed camera folder directly instead of running the full
  install. It is test-only and changes nothing you see.

## Not yet
- A camera report that arrives more than 15 seconds after its file, or after you switched items in between, does not
  take that file. The photo stays in the shot that was current when it arrived, and the "taken but not received"
  notice shows after 60 seconds. You see it; nothing is misplaced silently.
- A shutter whose file never comes (a cancelled shot or a lost upload) still takes the next file of its item within 5
  minutes, so later photos can shift by one until then. The 60-second notice shows it. Fixing this needs a new idea,
  such as using the camera's own file number. It is noted for later.
- A photo taken with no item open stays an unassigned file. It is never matched to a shutter of an item.
- Camera-side changes are not in this phase: RAW size or compression, pulling fewer frames during uploads, and resizing
  frames for phones. They wait for your word or for a measured gain.
- The Mac's own live view did not change.
- Planning suspected the helper copy is refreshed at every start (harmless, but wasteful). The new log line will show
  it in your next session, and I'll check it there. I'll also check that the helper's summaries now carry all their
  numbers, because no automated test can run the real helper's live view.

## Needs you
Nothing.
