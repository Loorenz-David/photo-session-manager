# Phase CR5_live_measurements: the live picture now measures itself, and the phone's help texts are gone

## What you can do now
While live view runs, the app writes a short summary of each hop to the day's log every 10 seconds. Nothing in the live
picture itself changed: how often frames are pulled, their size, the phone timings and the reconnect rules all stay as
they were. The aim is to measure first, so the cure can be chosen from your real session.

- **The camera to the Mac.** Each summary gives the pulls, how many were new frames and how many were repeats, every
  error by its code, the time a pull took, the frame sizes, and how many frame numbers the camera skipped. A summary is
  also written at the moment live view stops, so the seconds just before a drop are no longer lost.
- **The Mac's own Wi-Fi.** Signal, noise, speed and channel. Only interface names are logged, never an address or a
  network name.
- **The Mac to each phone.** Frames sent and skipped, bytes, how long each send took, and the ping time. When a phone is
  dropped, the log says why and how long the Mac had heard nothing from it.
- **Each phone's own view.** What it received and drew, how long drawing took, how long its screen was off, its kind of
  connection where the browser tells, and every reconnect: the reason it dropped and how long it was down.

The guide has a step-by-step recipe, "How to read a drop", for turning these lines into an answer.

The phone's live screen no longer shows the standing hint line ("Hold for live · slide up to lock…", "Tap to focus…",
"No template…"). The photo drawer no longer shows "Hold to view template". A camera problem ("Camera busy", "Camera not
connected") still shows, only while it lasts, and it never shrinks the picture. The swipe feedback while your finger
moves stays.

## Try it yourself
1. Start the app from this branch on the work Mac, with the camera helper built for the real camera. The test build's
   helper has no live view, so ask me to make the real-camera build first. Then:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-corrections/apps/desktop
   npm run tauri -- dev
   ```
2. Open the phone app. There is no text line over the picture: on the template, while holding, and when locked. Open
   the ⋯ menu in a photo's preview: there is no "Hold to view template" line. With the camera off, hold the picture:
   "Camera not connected" shows while you hold and goes away when you let go.
3. Work normally with your phone or phones for at least half an hour, as on 29 November, with the camera, the Mac and
   the phones on Wi-Fi. Each time the picture lags, freezes or disappears, write down the time and what you saw, for
   example "10:42 frozen ~20 s, iPhone".
4. If you can, spend about 15 minutes with **one phone only**: close the app on the other one.
5. Bring back the day's log file and your notes:
   ```
   ~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log
   ```
6. To run the automated checks for this phase:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-corrections
   tools/sidecar/build.sh --stub --test
   cargo test -p psm-testkit --test suite -- cr5_live_measurements::
   cd apps/desktop && npx vitest run src/phone
   ```

## Choices made for you
- **Fixed during review.** When a phone lost Wi-Fi and its first reconnect attempts failed, its report gave the last
  failed attempt as the reason, with a short time down. Now the report keeps the original drop: its real reason, and the
  whole time down from the drop until the phone was back. A first connection that never opened is not counted as a
  drop.
- If a value goes past what the Mac accepts, the phone sends the limit instead, so the Mac does not throw the report
  away. An example is a report window longer than 10 minutes after a long time with the screen off. Say "drop reports
  that go past the limits" to change it.
- The phone times drawing with the browser's precise clock. All other times use the normal clock.
- The camera notice sits at the bottom of the picture, where the old hint was, with the same look. Say "put the camera
  notice at the top" to move it.
- A connection type the Mac doesn't recognise is sent as unknown.
- The camera's Wi-Fi address is taken from the app's own discovery of the camera. It is used only to name the Mac's
  interface that reaches it, and is never logged.

Say what you would like different and it goes into the next correction.

## Not yet
- No cure yet. Nothing about pacing, frame size, the phone timings or reconnecting changed on purpose. That waits for
  your measured session. Keeping the phone's picture off the shared Wi-Fi is weighed then too.
- The Mac does not limit how often a phone may send its report. A normal phone sends one every 10 seconds. Only a broken
  or replayed phone page could fill the log. This is noted for the cure phase.
- If live view is stopped twice in a row, the "last summary before stop" line can appear twice. This is harmless and
  older than this phase. It is noted.
- The Mac's own live view is not in this phase.

## Needs you
Nothing.
