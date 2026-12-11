# Phase MG3_activity_tracker: Manager books the photographer's time on the piece on screen

*(Draft from planning; the reviewer rewrites it at approval.)*

## What you can do now
With time tracking on, Session Manager tells Manager, moment to moment, what the chosen photographer is working on:
the piece of the session on screen (or the one the phone opened), as **first-time photography** while it was never
published, and as **published-item work** (under your pause reason) once it was. Going back to the Sessions page,
Settings or Health stops the time. Ten quiet minutes (no key, click or scroll in the app, no phone action, no new
photo), locking the Mac or putting it to sleep pause the time; your next action resumes it. The app starts paused, so
time starts at your first touch, not when the app opens. Quitting stops the time. If Manager has no task for a piece,
or cannot tell which piece it is, the time is still booked, as published-item work. If a manager stops your time in
Manager, or you continue on the other Mac, this Mac does not take it back until you act on it here.

## Try it yourself
With the local Manager running and the dev app set up as in MG2 (**Who's shooting?** = `psm-test`).
1. Create a session for a new item `PSMT-01` with barcode `PSMA-01`, then click in the window. In a second Terminal:
   `tools/manager_local/run.sh read PSMT-01` shows its Photography step **working** for `psm-test`.
2. Go back to the Sessions page; `read PSMT-01`: **paused**.
3. Set **Idle pause after** to 1 minute, open the session, wait 2 minutes: `read` shows it paused. Click in the
   window: working again.
4. Create and open a session for `PSMT-04` (no task in Manager): `read PSMT-04` shows the time booked as **Product
   photos**.
5. With `PSMT-01` open, switch **Who's shooting?** to `psm-test-2`: `read PSMT-01` shows `psm-test` paused and
   `psm-test-2` working.
6. Quit with Cmd-Q: `read` shows nothing running.

## Choices made for you
- Every request from the phone that does something (not a read or a live-view picture) counts as activity, not only
  open, leave, finish, start, capture, retake and set field. Say "only the listed phone actions" to change it.
- Until the next step (MG4), a Manager that does not answer is simply asked again a little later (1, 2, 4 … 30
  seconds) while you stay on the piece; it is not woken. Nothing to change here.
- If quitting cannot reach Manager within 2 seconds, the app quits anyway; Manager stops the time by itself within 3
  minutes. Nothing to change here.

## Not yet
- No indicator in the header yet (MG5); a sleeping Manager is not woken yet (MG4).
- Publishing does not tell Manager yet (MG7).

## Needs you
Nothing.
