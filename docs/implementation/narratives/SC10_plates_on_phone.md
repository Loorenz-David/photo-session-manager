# Phase SC10_plates_on_phone: Taking the wide plate from the phone

## What you can do now
The phone's menu (the drawer behind the Item button) now has a **Wide plate** section for a session that develops
natively. It uses the Mac's words: "Wide plate · 09:12" with **Retake wide plate**, or "No wide plate yet" with
**Take wide plate**. Tap it and, once the Mac confirms, the line reads "Next shot is the wide plate…" with **Cancel**.
The shot you take next becomes the set's wide plate: the phone does not count it as a photo, and the current shot does
not move on. Whatever you do on the Mac (arm, cancel, a new plate arriving) shows on the phone within a moment, and the
other way round. A Capture One session shows no wide-plate section on the phone.

## Try it yourself
About 3 minutes, with the camera tethered and the phone paired as usual.
1. Open Terminal and start the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager/apps/desktop
   PSM_DATA_DIR=$HOME/psm-native-dev npm run tauri -- dev
   ```
2. On the Mac, open a session that develops natively. On the phone, tap the **Item** (menu) button. The drawer shows
   "WIDE PLATE" with "Wide plate · <time>" and **Retake wide plate**, or "No wide plate yet" and **Take wide plate**.
3. Tap **Retake wide plate**. The line changes to "Next shot is the wide plate…" and the button becomes **Cancel**. The
   Mac shows the same line.
4. Zoom out, empty the set and shoot once. The line becomes "Wide plate · <new time>". The shot counter and the current
   shot did not move, and no photo was added.
5. Tap **Retake wide plate**, then **Cancel**. Nothing is armed, and your next shot is a normal photo.
6. On the Mac, choose **Retake wide plate** from the session's ⋯ menu: the phone's drawer follows by itself.
7. Open a Capture One session: the phone's drawer has no wide-plate section. The shot list and dock never show plate
   marks in any session.

## Choices made for you
- The phone treats a session as native when the session itself is set to develop natively. The Mac's ⋯ menu looks at
  the session's photos (or, for an empty session, your setting for new sessions), so in rare cases, such as an empty
  session made before you switched that setting, the Mac offers the wide plate and the phone does not. Say "use the
  Mac's rule on the phone too" to make them always agree.
- The wide-plate section sits after the session buttons and before Guides; its line is in the drawer's normal ink, and
  in the live dot's colour while it waits. Say where you would rather have it.
- The time is shown on a 24-hour clock, like on the Mac.
- If the Mac refuses the tap (for example the session is no longer the active one), the phone shows its usual "could
  not do that" notice.

## Not yet
- Nothing per template shot: no plate chip on a shot and nothing in the dock. One wide plate per set is what this first
  build has.
- Framing past the photo's edge on the phone comes in a later phase.

## Needs you
Nothing.
