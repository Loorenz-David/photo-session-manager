# Phase MG1_connection: Session Manager can talk to Manager, and a private Manager runs on this Mac for testing

*(Draft from planning; the reviewer rewrites it at approval.)*

## What you can do now
Nothing new is on screen yet. Under the hood, Session Manager now knows how to speak to Manager: how to send its key,
how to read Manager's answers (including "key refused", "not ready yet" and "asleep"), and how to read Manager's wake
service. The key will live in the Mac's Keychain and is never written to a file, a log or the screen. There is also a
new tool that starts a **private copy of Manager on this Mac**, with its own empty database, filled with five test
pieces (`PSMT-01` to `PSMT-05`) and two test photographers. Every later step is tried against this copy, so the real
Manager and your colleagues' time records are never touched.

## Try it yourself
On the dev Mac, with Docker running (Manager's database and Redis).
1. In Terminal, in the project folder:
   ```
   tools/manager_local/run.sh up
   ```
   It says the local Manager listens on `http://127.0.0.1:8765` and its wake stand-in on `http://127.0.0.1:8766`,
   and lists the test photographers `psm-test` and `psm-test-2`.
2. In a second Terminal: `tools/manager_local/run.sh read`. You see the five test pieces with their task and step
   states.
3. Press Ctrl-C in the first Terminal. The local Manager stops and its database is removed.

## Choices made for you
- For a Manager running on this Mac, the address may start with `http://` (only for this Mac's own addresses); every
  other address must be `https://`. Your key never leaves the Mac this way. Say "https only, always" to change it.
- The local Manager's key is made once and kept in a hidden folder in your home folder, so you paste it into Settings
  only once. The tool never prints it; `tools/manager_local/run.sh key` copies it to the clipboard. Nothing to change
  here.
- The local Manager also starts Manager's background workers, so a forgotten session is stopped after 3 minutes, as in
  the real one. Nothing to change here.
- Session Manager never follows a redirect from Manager, so the key can never be sent somewhere else. Nothing to change
  here.

## Not yet
- No Settings page (next step) and no time tracking.
- Waking a sleeping Manager comes in MG4.

## Needs you
Nothing.
