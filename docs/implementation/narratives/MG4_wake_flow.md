# Phase MG4_wake_flow: A sleeping Manager is woken when you work, and left asleep otherwise

*(Draft from planning; the reviewer rewrites it at approval.)*

## What you can do now
Manager's server sleeps after 30 quiet minutes outside its always-awake hours. When you open a piece, keep working on
it, or press Test connection while Manager sleeps, Session Manager now wakes it, once, and sends what was waiting as
soon as it is ready; your photography never waits for it. If the wake fails, it shows that and waits for you to press
**Try again**; if it takes more than 15 minutes, it gives up until your next action. Nothing else wakes Manager: not
the app starting, not quitting, not Settings' lists, and (later) not the completions after publishing. After you leave
a session, the app sends nothing at all to Manager while it stays open.

## Try it yourself
With the local Manager running and the dev app set up as in MG2.
1. Open the `PSMT-01` session and click in the window: `tools/manager_local/run.sh read PSMT-01` shows it working.
2. In a second Terminal: `tools/manager_local/run.sh sleep`. The local Manager stops as if asleep.
3. Wait about a minute. The launcher's log shows a wake, then status checks; the local Manager starts again by
   itself; `read PSMT-01` shows it working again.
4. `sleep` again, then go back to the Sessions page: the log shows no wake.
5. Settings → Manager → **Test connection** while asleep: **Starting Manager…**, then **Connected**.

## Choices made for you
- When you leave the piece while Manager is still waking, the wake stops: a sleeping Manager has already stopped all
  time, so there is nothing to tell it. Nothing to change here.
- Test connection stops waiting when you leave the Settings page. Nothing to change here.

## Not yet
- The header shows the waking phases in the next step (MG5).

## Needs you
Nothing.
