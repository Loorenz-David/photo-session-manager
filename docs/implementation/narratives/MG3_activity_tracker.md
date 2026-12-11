# Phase MG3_activity_tracker: Manager books the photographer's time on the piece on screen

## What you can do now
With time tracking on, Session Manager now tells Manager what the chosen photographer is working on, moment to moment. That is the piece whose session is on screen, or the one the phone opened. A piece never published is booked as photography-task time. A published one (including an archived or shop-only piece you open just to look) is booked as published-item work under your pause reason. Going back to the Sessions page, Settings or Health stops the time. The idle pause also stops it: ten quiet minutes by default with no key, click or scroll in the app, no phone action and no new photo of that piece. Locking the Mac or putting it to sleep stops it at once. Your next touch starts it again. The app starts paused, so time begins at your first touch, not when the app opens. Quitting stops the time.
If Manager has no task for a piece, or can't tell which piece it is, the time is still booked as published-item work. If someone stops your time in Manager, or you carry on at another Mac, this Mac does not take the time back until you act here. A refused key, photographer or pause reason switches tracking off until you next save Settings → Manager. With Manager off, missing or refusing, shooting, search and publishing work exactly as before.

## Try it yourself
Only automatic tests have checked this so far, not a running app against Manager.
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
   Settings → Manager should be set up as in the previous phase: the local addresses, the key, `psm-test` and `psm-test-2`, **Product photos**, Time tracking on, and **Who's shooting?** = `psm-test` in the header.
3. Create a session for a new item `PSMT-01` with barcode `PSMA-01`. Then click anywhere in the window (the app starts paused). In a third Terminal:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-manager
   tools/manager_local/run.sh read PSMT-01
   ```
   Its Photography step is **working** for `psm-test`.
4. Go back to the Sessions page and run `read PSMT-01` again: **paused**.
5. Set **Idle pause after** to 1 minute, open the session, click once, then leave the Mac alone for 2 minutes (or lock the screen): `read` shows it paused. Click in the window: working again.
6. Create and open a session for `PSMT-04` (Manager has no task for it): `read PSMT-04` shows the time booked as **Product photos**.
7. With `PSMT-01` open, switch **Who's shooting?** to `psm-test-2`: `read PSMT-01` shows `psm-test` paused and `psm-test-2` working.
8. Quit with Cmd-Q, then `read PSMT-01`: nothing is running.
9. Press Ctrl-C in the first Terminal to stop the local Manager.

## Choices made for you
- **Every phone request that does something counts as activity**: focus, move, delete, compositions and so on, not only open, leave, finish, start, capture, retake and set field. Reads and live-view pictures never count. Say "only the listed phone actions" to narrow it.
- **The check of what Manager holds at launch waits** for the window's first screen, or 5 seconds, so it names what you see. It is not a separate step at startup. Nothing to decide.
- **Quitting waits for a message already on its way to Manager**, still at most 2 seconds. If that message hangs, the app quits anyway and Manager stops the time by itself within 3 minutes. Say so if you want quitting to cut the hanging message instead.
- **When Manager says the work on a piece was completed elsewhere**, this Mac books further time on that piece as published-item work until you restart or change the piece's identifiers.
- **Tracking never reads the Mac's Keychain unless Manager is set up**, so a Mac that doesn't use Manager is never asked for the key.
- **Accepted task time is remembered per piece**, and forgotten when the piece's session is deleted.
- **Until the wake step arrives, a Manager that doesn't answer is asked again** after 1, 2, 4 … 30 seconds while you stay on the piece. It is not woken.

## Not yet
- No time indicator in the header yet, so you can't see the tracking state or press Continue / Track here. That is the indicator phase.
- A sleeping Manager is not woken yet. That is the next phase.
- Publishing does not tell Manager the photography is complete yet.
- Typing or scrolling in a "Search this photo" window doesn't count as activity. Only the main window does. Spending longer than the idle pause there pauses the time until you touch the main window.

## Needs you
**Question:** After a crash, should this Mac take back its own leftover time at relaunch: (a) no, as now, or (b) yes, when the leftover is this Mac's own?
**Story:** The app crashes while you shoot PSMT-01. You restart it within a minute and it reopens PSMT-01. Manager still holds the crashed copy's time and refuses the new one as "another device". You keep shooting for 40 minutes: none of it is booked until you open another session or press Track here.
**Branches:** (a) keep: after a crash you open a session or press Track here (visible once the indicator arrives). (b) The Mac remembers its last launch and silently takes back only its own leftover. Another Mac is never disturbed.
**Recommendation:** (b). A crash is not another device, and the photographer shouldn't have to notice.
**On silence:** stays (a). Nothing else waits on it.
**Trace:** 09D §6.5, MC-MG11 §4 and §8, probe P4; MG4 or MG5.
