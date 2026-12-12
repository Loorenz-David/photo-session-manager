# Phase MT5_reekon_adapter: Your REEKON T1M talks to the app

(Draft written at planning, 2026-12-12. The reviewer rewrites it from the built result when the milestone is approved.)

## What you can do now
The app connects to your REEKON T1M over Bluetooth. Pick it once in Settings › Tape; from then on it connects by
itself, loads the readings stored on the tape without writing any of them, and every new press fills the current
measurement. If the tape sleeps it stays connected; if it goes out of range or is switched off, the app looks for it
quickly for a minute, then once a minute, and the ⋯ menu says what is happening. If the tape is in keyboard mode, an
old firmware, or Bluetooth is off or not allowed, the menu and the Health page say exactly what to do. The app asks
macOS for Bluetooth only once you pick a tape, so a photographer without one never sees the question.

## Try it yourself
This is the hardware check (about 20 minutes). Charge the tape and set its Bluetooth menu to **APP**.
1. `cd ~/Desktop/Developer/Photo-Session-Manager-tape`
2. `cargo run -p psm-integrations --bin psm-tape-check -- --seconds 30`, press the tape once, allow Bluetooth for
   Terminal. Note the tape's id it prints.
3. `cargo run -p psm-integrations --bin psm-tape-check -- --device <id> --seconds 300`:
   - press 20 times at different lengths: 20 readings, each equal to the display rounded up to whole cm;
   - leave it 5 minutes, then press: it still arrives;
   - switch it off for 2 minutes, then on, and press: "Reconnecting…" then "Connected".
4. Save about 50 readings with the app closed, power-cycle the tape and run the check again: they come as "stored".
5. `… --no-request --seconds 60`, press 5 times: note whether they arrive.
6. In the app (`cd apps/desktop && PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev`), Settings › Tape › **Use this
   tape**, allow Bluetooth, open **Measure** and press: the value lands in the card.
7. Send the printed lines to the orchestrator.

## Choices made for you
- The hardware check is a small Terminal command that uses the same tape code as the app. Nothing to change here.
- The app keeps asking the tape for its stored readings at connect (and ignores them), even if live readings would
  arrive without it. Say "stop asking for stored readings" to change it after the check.

## Not yet
- The live blade value while you pull the tape out (optional in the book; not built).

## Needs you
Run the hardware check above and send its lines; they are the tape's acceptance (M-MT5).
