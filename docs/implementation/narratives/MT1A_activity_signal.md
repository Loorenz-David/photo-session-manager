# Phase MT1A_activity_signal: anything you do on the item keeps Manager's clock running

## What you can do now
When Manager time tracking is on, the app pauses your time after the idle minutes you set. Until now only a key, a
click, a phone action or a new photo counted as you being at work. Now every change you make to the item counts too:
- a value typed or measured in the measuring form, or set in the item's form, on the Mac or the phone;
- undo and redo;
- the item type, and the SKU or barcode;
- every live press of the measuring tape, even when no measuring form is open.

Changes you did not make leave the pause alone. That covers AI suggestions, "Fill defaults", research fills, values read
from the shop or Manager, and bringing a session back. Everything now goes through one shared entry point, so a future
form or device counts once it is wired to that entry point. With Manager off, nothing changes.

## Try it yourself
1. Open Terminal and go to the project:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-tape
   ```
2. Run the activity checks. Every line should end `ok`, about 220 tests (Manager's own included):
   ```
   cargo test -p psm-testkit --test suite -- manager::
   ```
3. To see it live, start the local Manager, then the app:
   ```
   tools/manager_local/run.sh
   ```
   In Settings → Manager, connect to it and set the idle pause to 1 minute.
4. Open a session and wait one minute without touching anything. The time indicator shows the idle pause.
5. Without touching the Mac, type a value in the phone's item form. The indicator shows the time running again.
6. Wait for the pause again, then press undo on the phone. The time runs again.
7. Once the Mac measuring screen is in (the next phase), start the app with `PSM_DEV_TAPE=1` and use "Press tape" to try
   the same thing with the tape.

## Choices made for you
- A change counts in any session, not only the one Manager is timing. If you want only changes to the timed session
  to count, say "only edits in the tracked session".
- An undo or redo counts even when the step could no longer be applied and was dropped. "Nothing to undo" does not
  count.
- A tape press made while the tape is still sending its stored memory, just after it connects, counts as memory, not as
  a press. That is how the tape tells old readings from new ones. If you want those presses counted, say so; it would
  change how memory is told apart.
- A tape press with a negative length (refused with a note) does not count, because it makes no reading. Say "count
  negative presses too" if you want it to.
- Answering the "how many parts" question writes nothing when the item has no count field, so it does not count as a
  change by itself. On the Mac your click or key already counts, and on the phone your tap does.
- Making a new item or session does not count, so the app still starts paused as before.
- Bursts are not merged: each change refreshes the clock, which costs nothing.

## Not yet
- Opening the measuring form from the phone counts once the phone's measuring routes are built (a later phase).
- The on-screen tape press needs the Mac measuring screen (the next phase), and the real REEKON tape comes last.

## Needs you
Nothing.
