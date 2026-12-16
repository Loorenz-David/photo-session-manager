# Phase UCg_tape_attends: The tape keeps looking for you while you measure, and the Mac stays awake

*(Draft by the planner, 2026-12-16. The reviewer rewrites it from the built result at approval.)*

## What you can do now
- **The tape is found by itself.** While the measuring page is open (on the Mac or the phone), the app keeps looking
  for the tape and never gives up. It shows **"Searching — press the tape's button"** until the tape answers, then
  connects.
- **Already connected? Taken at once.** If macOS is already connected to the tape, the app takes it straight away,
  without a button press.
- **No more endless "Reconnecting…".** Every Bluetooth step now has a time limit. A step that hangs is retried instead
  of blocking.
- **Retry works after Bluetooth was turned off and on.** Retry now checks Bluetooth again and clears old connections.
- **The Mac stays awake while measuring.** The Mac does not go to sleep while a measuring page is open. When you close
  the last one, it sleeps as usual again.
- **Nothing changes when you are not measuring.** After a minute without the tape, it says "Away" or "Not found" as
  before.

## Try it yourself
This is the hardware check, with the real tape.
1. Start the app from this worktree:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-uc-review/apps/desktop
   PSM_DATA_DIR=$HOME/psm-uc-review-dev npm run tauri -- dev
   ```
   Choose your tape in Settings › Measuring tape.
2. With the tape off, open Measure. It says "Searching — press the tape's button". Press the button: the tape
   connects, and you can measure one dimension.
3. Switch the tape off for a minute, then on, and press its button. It reconnects by itself. The page never says
   "Connect failed" or "Away" while it is open.
4. Turn Bluetooth off and on in the menu bar, then choose Retry. The tape comes back.
5. Restart the app while macOS still shows the tape as connected, then open Measure. The tape is taken at once.
6. Leave the measuring page open for longer than your Mac's sleep time. The Mac stays awake. Close the page: it sleeps
   normally again.
7. Write down what you saw (passed, or what happened) in `docs/intention/evidence/reekon_t1m.md` §Probes, with the
   date.

## Choices made for you
- **"Searching" has its own grey dot**, like other waiting states. Nothing to change.
- **While measuring, a tape it can see but cannot reach is retried every 8 seconds** for as long as the page is open.
  The one-minute limit and its "Connect failed" apply only when no measuring page is open. Say "stop retrying after a
  minute while measuring" to change this.
- **Each Bluetooth step may take at most 10 seconds.** Say "give the tape longer" to change this.

## Not yet
Nothing in this milestone.

## Needs you
- The hardware check above, with the real tape. Write the result in `reekon_t1m.md`. It is a check, not a decision.
