# Phase MT5_reekon_adapter: Your REEKON T1M talks to the app

## What you can do now
The app can now connect to your REEKON T1M over Bluetooth. Pick the tape once in Settings › Tape. From then on the
app finds it and connects by itself. It loads the readings saved on the tape without writing any of them, and each
new press fills the current measurement. If the tape sleeps, it stays connected. If it goes out of range or is
switched off, the app searches hard for a minute, then once a minute. The ⋯ menu shows what is happening. Keyboard
mode, old tape software, Bluetooth off or Bluetooth not allowed each get a notice that says what to do. The app asks
macOS for Bluetooth only when you pick a tape or open Settings › Tape, so a photographer without a tape never sees
that question. There is also a small Terminal command that runs the same tape code and prints every reading. It is
tonight's acceptance test, and only you can run it.

## Try it yourself
The hardware check takes about 20 minutes. Charge the tape and set its Bluetooth menu to **APP** (not keyboard).
1. Open Terminal:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-tape
   ```
2. Find the tape. Run the command below and press the tape's button once. When macOS asks whether Terminal may use
   Bluetooth, allow it. The tape is listed with its id, and the check uses it if it is the only one. A line starting
   with `tape` shows its firmware, protocol, MTU, battery and serial. If it asks, rerun with `--device <that id>`.
   ```
   cargo run -p psm-integrations --bin psm-tape-check -- --seconds 30
   ```
3. Listen for 5 minutes:
   ```
   cargo run -p psm-integrations --bin psm-tape-check -- --device <id> --seconds 300
   ```
   a. Press 20 times at different lengths. You should get 20 `reading … origin=live` lines, each in cm equal to the
      tape's display rounded up.
   b. Leave the tape alone for 5 minutes, then press. There should be no `status` line in between, and the reading
      should arrive.
   c. Switch the tape off, wait 2 minutes, switch it on and press. You should see `status Reconnecting…`, then
      `status Loading tape memory…`, then `status Connected`.
4. Close the check and save about 50 readings on the tape. Switch the tape off and on, then run step 3's command
   again. Those readings should arrive as `origin=stored`, and the summary should count them as stored.
5. Check whether presses arrive without asking the tape for its memory. Press 5 times and note whether 5 readings
   arrive:
   ```
   cargo run -p psm-integrations --bin psm-tape-check -- --device <id> --no-request --seconds 60
   ```
6. Try the app itself, without the development tape:
   ```
   cd apps/desktop
   PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev
   ```
   That folder may still have "Development tape" chosen from earlier try-outs. The app will then ask for Bluetooth at
   once and say "Not found" until you choose the real tape. That is expected. In Settings › Tape, choose **Use this
   tape** on your T1M and allow Bluetooth for Session Manager. Open **Measure** on an item and press the tape: the
   value should land in the card. Also note whether macOS asked for Bluetooth again later.
7. Send the printed lines, or a photo of them, to the orchestrator. They become the tape's recorded result. If
   anything differs, that is a correction for later, not a failure of tonight's build.

## Choices made for you
- **A returning tape reconnects by itself.** After "The tape would not connect", the app keeps checking once a minute.
  When it sees the tape again it makes up to 5 more attempts. Say "stop looking after the tape would not connect" to
  change it.
- **Reconnect tape while connected** drops the connection and connects again. Say "Reconnect tape does nothing when
  connected" to change it.
- **Bluetooth off** shows "Turn Bluetooth on" only when a tape is chosen. Without a tape there is no notice and no
  Health entry. Say "always warn when Bluetooth is off" to change it.
- **Bluetooth coming back on** resumes the search at once with "Reconnecting…", even for a tape you had just picked.
  Say "show Connecting… there" to change the wording.
- **A Mac without a usable Bluetooth adapter** ends the search with "Not found — is another app connected?". The app
  tries again on your next tape action, never in a loop. Say "a separate notice for no Bluetooth adapter" to change it.
- **A tape whose serial number differs from what it advertises** is skipped until you choose a tape again or press
  Reconnect tape. This should never happen on a T1M. Say "retry it in the next search" to change it.
- **A tape with no name** is listed by its model, for example "T1M 16 ft".
- **The app still asks the tape for its saved readings** when it connects, and ignores them. Say "stop asking for
  stored readings" after the check if step 5 shows live presses arrive anyway.
- **The Terminal check** also prints the tape's raw serial, a line for a negative length it refused, and any tape in
  keyboard mode. With several tapes nearby it asks you to choose one with `--device`. It does not print the app's
  internal log lines. If the tape will not connect, say "show the connect steps in the check" so we can see which step
  failed.
- **Commands never wait for Bluetooth.** Clicking in the app never hangs while the app is connecting to the tape.

## Not yet
- The live blade value while you pull the tape out (optional in the book, not built).
- Keyboard mode is only detected and explained. It is never used to type.
- Other REEKON tools or other tape brands.
- A few rough edges are written down for later. One example: a press made in the same instant the tape drops out of
  range could be lost. Your check in step 3c will show whether that happens in practice.

## Needs you
Nothing to decide. Please run the hardware check above and send its lines. They are the tape's acceptance test, and
no automated test can replace them.
