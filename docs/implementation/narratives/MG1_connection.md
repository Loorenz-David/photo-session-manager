# Phase MG1_connection: Session Manager can talk to Manager, and a private Manager runs on this Mac

## What you can do now
Nothing new is on screen yet. Underneath, Session Manager can now talk to Manager. It can store Manager's API key in the Keychain, test the connection, list Manager's photographers and their pause reasons, and remember who is shooting on this Mac. The key goes only to the Manager server address you set. It never goes to the wake address, never follows a redirect to another site, and never appears in a log, a settings file or the window. The bigger piece you can try today is a **local Manager**: one command starts a private copy of Manager on this Mac, with its own database and two test photographers. It holds five test pieces, PSMT-01 to PSMT-05, set up the way the later try-outs need. Production Manager is never touched. Every later step of this track is tried against this local Manager.

## Try it yourself
Docker's Postgres and Redis must be running (Docker Desktop open).
1. In Terminal, from the repository folder:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-manager
   tools/manager_local/run.sh up
   ```
   It says where the local Manager listens (`http://127.0.0.1:8765`) and where its wake stand-in listens (`http://127.0.0.1:8766`). It also lists the test photographers `psm-test` and `psm-test-2`.
2. In a second Terminal window:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-manager
   tools/manager_local/run.sh read
   ```
   It lists the five test pieces with their task and step states. PSMT-01 and PSMT-05 wait for photography. PSMT-02 and PSMT-03 have no photography step yet. PSMT-04 has no task.
3. Optional: `tools/manager_local/run.sh key` copies the local Manager's key to the clipboard (it prints nothing). You will paste it into Settings → Manager once that page exists.
4. Press Ctrl-C in the first window. The local Manager stops and says "Removed psm_local_manager."
5. Optional, the automatic check of all of the above (about 15 seconds):
   ```
   tools/manager_local/run.sh check
   ```
   It should end with `36 passed, 0 failed`.

## Choices made for you
- **Turning off time tracking (worth a look).** Tracking can only stay on while a key, a photographer and a pause reason are all set. If one of them goes away, the tracking switch is saved as off and does not come back on by itself. That includes choosing "Nobody" as the photographer. So if you pick "Nobody" over lunch and then pick a photographer again, tracking stays off until you turn it back on in Settings → Manager. Say "picking a photographer again should resume tracking" if you want the switch to keep your setting and tracking to simply pause while nobody is chosen.
- The Manager address may be plain http only when it points at this Mac. That is how the local Manager works. Anything else must be https. Say "https only" to forbid even the local exception.
- An empty key is refused with "Paste the API key".
- Test connection with no key stored says "Not connected" and calls nothing.
- If you remove the photographer who is currently chosen from the list, the choice is cleared.
- The connection to Manager is opened at the first call, not at app start, so an app that never uses Manager never opens one.
- A retried request to Manager sends exactly the same bytes as the first try.
- The local Manager makes a fresh database every time you start it. `--keep-db` keeps it after you stop.
- The local Manager's key is made once and kept in a hidden folder in your home folder (`~/.psm-local-manager/`), outside the repository. The launcher shows where it is but never prints the key.
- The local Manager runs from inside Manager's own folder, because Manager reads its settings from there. Nothing is written into Manager's folder, and its repository stayed unchanged.

## Not yet
- No Settings → Manager page and no "Who's shooting?" in the header. That is the next phase.
- Nothing is booked in Manager yet: no time tracking, no waking of a sleeping Manager, no Manager search, no completion after publish. Until waking arrives, Test connection against a sleeping Manager says "Manager did not answer".
- Nothing in this phase talked to production Manager. All checks ran against a stand-in or the local Manager.

## Needs you
Nothing. If you want tracking to resume when you pick a photographer again (see the first choice above), say so before the time-tracking phase starts.
