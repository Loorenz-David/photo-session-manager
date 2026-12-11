# Phase MG5_time_indicator: The header shows what Manager is being told

*(Draft from planning; the reviewer rewrites it at approval.)*

## What you can do now
Beside **Who's shooting?** a small indicator shows the tracking state in words: **Tracking · PSMT-01**, or
**· published** for published-item work, **· no Photography task**, or **· Manager can't tell which item**. When a
manager stopped your time in Manager it says so, with **Continue**; when you continued on the other Mac, **Continued on
another device** with **Track here**. While Manager wakes it says **Starting Manager… time tracking starts when it is
ready**, with the phase under it (Starting the database, the server, Manager, Final checks). Problems show as **Time
tracking offline**, **Manager is not ready yet**, **Manager couldn't start** (with **Try again**), **Manager is taking
too long to start**, or **Time tracking unavailable** with a **Settings** button. It never shows a duration: Manager
keeps the time.

## Try it yourself
With the local Manager running and the dev app set up as in MG2.
1. Open the `PSMT-01` session and click: **Tracking · PSMT-01**.
2. Open a session for `PSMT-04`: **Tracking · PSMT-04 · no Photography task**.
3. `tools/manager_local/run.sh sleep` in a second Terminal; within a minute the header shows **Starting Manager…** with
   the phase, then **Tracking · PSMT-04** again.
4. Settings → Manager: replace the key with `wrong`. Back on the session, after your next switch: **Time tracking
   unavailable** with **Settings**. Paste the right key back.
5. Leave the Mac alone past the idle pause: the indicator goes quiet; touch the window: it shows the piece again.

## Choices made for you
- With no key, the indicator says **Time tracking off** and opens Settings → Manager when clicked; while you are idle
  or on the Sessions page it shows nothing. Say "hide it when Manager is not set up" to change it.
- **Tracking resumed** shows for 4 seconds after Manager restarted the time by itself. Nothing to change here.
- **Continue** and **Track here** are the same action behind the scenes. Nothing to change here.

## Not yet
- Finding pieces in Manager from New session (MG6, MG8).

## Needs you
Nothing.
