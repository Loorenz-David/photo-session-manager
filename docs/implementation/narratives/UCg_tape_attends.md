# Phase UCg_tape_attends: the tape keeps looking for you while you measure

## What you can do now
While the measuring page is open on the Mac or the phone, the app keeps looking for the tape for as long as you are
measuring. It never gives up and never shows "Away", "Not found" or "Connect failed". Between tries it says
**"Searching — press the tape's button"**, and the tape connects as soon as you press it. If macOS already holds the
tape connected, the app takes it straight away, without a button press. "Reconnecting…" can no longer hang, because
every Bluetooth step now gives up after 10 seconds and the app tries again. Retry now works after Bluetooth has been
turned off and on. The Mac stays awake while a measuring page is open. When you close the page, the tape goes back to
the quiet once-a-minute check it did before.

## Try it yourself
Use the real tape on this Mac, with the tape chosen in Settings › Measuring tape.

```
cd ~/Desktop/Developer/Photo-Session-Manager-uc-review/apps/desktop
PSM_DATA_DIR=$HOME/psm-uc-review-dev npm run tauri -- dev
```

1. Switch the tape off and open Measure on an item. The tape status in the ⋯ menu reads "Searching — press the tape's
   button" and stays that way. Switch the tape on and press its button: it connects within a few seconds. Measure one
   dimension.
2. Walk away with the tape (or switch it off) for a minute, then come back and press the button. It reconnects by
   itself, and the page never says "Connect failed" or "Away" while it is open.
3. Turn Bluetooth off and on in the Mac's menu bar, then choose Reconnect tape. The tape comes back, and
   "Reconnecting…" does not go on forever.
4. With the tape connected in macOS's Bluetooth settings, quit and restart the app, then open Measure. The app should
   take the tape at once, without a button press. This is the only way to check that macOS hands the tape over.
5. Leave the measuring page open for longer than the Mac's sleep time. The Mac stays awake. Close the page, and it sleeps
   as usual again.
6. Close Measure and wait. After about a minute the tape status reads "Away" or "Not found", as before.

Write what you saw (pass, or what happened) in `docs/intention/evidence/reekon_t1m.md` under Probes, with the date.

## Choices made for you
- Opening a measuring page when the tape is not connected first does what Retry does: it checks Bluetooth again and
  clears old Bluetooth handles. It skips this if the tape was already being looked for in the first minute. To change
  this, say "don't refresh Bluetooth when a page opens".
- If Bluetooth is off when you open the page, the page says Bluetooth is off. It starts looking as soon as Bluetooth
  comes back. To change this, say "keep searching even with Bluetooth off".
- A tape that answered with another serial number stays ignored until you choose a tape again or press Retry. Opening a
  page doesn't make the app try that tape again. To change this, say "opening Measure should retry ignored tapes".
- After you press Retry or Bluetooth comes back during measuring, "Reconnecting…" may flash for a moment before
  "Searching". If it bothers you, say "no Reconnecting flash while measuring".
- Between tries, the app keeps scanning, and it stops the scan just before each try. Each new search starts the retry
  timing over at 1 second.
- If the Mac refuses to stay awake, the app writes that in its log and you can keep measuring. To change this, say "warn
  me when the Mac can't be kept awake".
- The app asks macOS for an already-connected tape only when a search begins, not again on every retry. If step 4
  doesn't work in real use, say "ask macOS on every retry".

## Not yet
The tests run without real Bluetooth, so nothing has been tried with the real tape yet. The steps above are that check.
The tape's memory sync, its readings and the ⇧ button are unchanged.

## Needs you
Nothing.
