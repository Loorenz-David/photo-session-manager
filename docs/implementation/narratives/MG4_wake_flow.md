# Phase MG4_wake_flow: Session Manager wakes a sleeping Manager, once, and only when you are working

## What you can do now
When Manager is asleep and you open a piece, keep working on it or press Test connection, Session Manager now wakes it. It sends one wake for the whole app, checks every few seconds how far the start-up has got, and when Manager is ready it sends the same message again, so your time starts the moment it lands. Several things waiting at once share that one wake, and if you switch pieces during it, only the newest piece is sent. If you leave the session, switch tracking off or close the Manager settings page during a wake, the wake stops because nobody is waiting any more. If the wake fails, takes longer than 15 minutes, or Manager's answer makes no sense, nothing knocks again by itself. After a failure only **Try again** wakes it. In the other cases your next real action does, such as opening another piece or coming back from idle. The launch, quitting, the photographer and reason lists in Settings, and a quiet open app never wake Manager.

## Try it yourself
Only automatic tests have checked this so far, not a running app against Manager. The coloured indicator that shows "Starting Manager…" in the header is the next phase, so here you watch the local Manager's log.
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
   Settings → Manager should be set up as before. The wake address is `http://127.0.0.1:8766`, the key is pasted, a photographer and the reason are chosen, and Time tracking is on.
3. Open the `PSMT-01` session and click in the window. In a third Terminal:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-manager
   tools/manager_local/run.sh read PSMT-01
   ```
   It shows **working**.
4. Put the local Manager to sleep:
   ```
   tools/manager_local/run.sh sleep
   ```
5. Wait about a minute, until the next heartbeat finds it asleep. The first Terminal's log shows one wake, then a few status checks, and the local Manager starts again by itself. `tools/manager_local/run.sh read PSMT-01` shows it **working** again.
6. Run `tools/manager_local/run.sh sleep` again, then go back to the Sessions page. Nothing wakes Manager: the log shows no wake.
7. Open Settings → Manager and press **Test connection** while it sleeps. It says **Starting Manager…**, then **Connected**.
8. Press Ctrl-C in the first Terminal to stop the local Manager.

## Choices made for you
- **A heartbeat caught by the sleep is not sent again right after the wake.** The next one goes a minute after the failed one, as Manager's guide asks. Nothing to decide.
- **Leaving a session or switching tracking off during a wake sends nothing.** A sleeping Manager has already stopped all running time, so the app just forgets the piece. Say "send the stop anyway" if you want it sent once Manager is up.
- **After "Manager couldn't start", nothing at all is sent until you press Try again**, even while you keep working. After the other failures, heartbeats and retries stay quiet, and your next real action may wake Manager again. Say so if you want time messages to keep trying without waking.
- **If a wake takes more than a minute, the message sent after it no longer takes your time back from another Mac.** This follows the existing rule that a minute-old action no longer counts as you acting here. Typical wakes take about two minutes, so the message after a wake is normally the gentle kind. Say "a woken message keeps its takeover" to change it.
- **Try again with nobody waiting still sends one wake**, because you asked for it.
- **Test connection always makes its own call**, even during a wake already running. If the wake fails while it waits, it shows the reason ("Manager couldn't start", "Manager is taking too long to start", "The wake address was refused (403)", "Manager unavailable"). Closing the page clears its "Starting Manager…" answer.
- **The "starting" state is shown only when time is waiting** (a piece or a heartbeat), not for a Test connection alone. A failed wake's message stays until something lifts it.
- **A refused wake address also shows on Settings → Manager**, as "The wake address was refused (403)".

## Not yet
- No header indicator yet: the "Starting Manager…" phases, "Manager couldn't start · Try again" and the other messages exist inside the app but are not drawn. The Try again button comes with the indicator phase.
- Searching for an item and correcting time don't wake Manager yet. That comes with the search phase.
- The outbox that tells Manager a piece was completed is a later phase. It will never wake Manager.
- If Manager comes back by itself after "Manager couldn't start", and Test connection says **Connected**, time still waits for Try again. That costs one extra wake. It is noted for the indicator phase.

## Needs you
Nothing.
