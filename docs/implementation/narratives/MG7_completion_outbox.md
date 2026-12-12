# Phase MG7_completion_outbox: Manager hears that the photography is done, every time you publish

## What you can do now
Every time a piece is published, Session Manager now tells Manager that its photography step is done. A note is saved
together with the publish itself, so the two always happen together, and a publish that fails or is cancelled saves
nothing. In the background the note is delivered to Manager. It is not lost if the app quits or crashes, or if the
network drops. If Manager is asleep at night, Session Manager does not wake it. It waits until Manager's morning
(07:00 on weekdays, 10:00 at weekends, Swedish time), or until Manager answers something else sooner. Manager's photo
time is marked as "inaccurate" only when nobody ever worked on that step and this Mac never tracked the piece. Time
someone really recorded is never marked. If Manager refuses a note (a wrong key, for example), Health shows how many
are waiting. Saving Settings → Manager sends them again.

## Try it yourself
You need the local Manager and a connected Shopify dev store on the scratch data, as for earlier publish try-outs.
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
3. Switch time tracking off in Settings → Manager and shoot `PSMT-05`. Switch tracking back on, then publish it. In a
   third Terminal:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-manager
   tools/manager_local/run.sh read PSMT-05
   ```
   The photography step is **completed** and its time is **marked inaccurate**.
4. With tracking on, shoot and publish `PSMT-01`. `tools/manager_local/run.sh read PSMT-01` shows the step completed
   with real minutes, **not** marked. The header now says **Tracking · PSMT-01 · published**.
5. Put Manager to sleep, then republish `PSMT-01`:
   ```
   tools/manager_local/run.sh sleep
   ```
   Settings → Manager shows nothing held, and the local Manager's log shows no wake. Open a session again (that wakes
   Manager): the note is delivered, and Manager answers that it was already completed.
6. In Settings → Manager, replace the key with `wrong` and publish `PSMT-02`. Health shows **1 completion(s) to Manager
   waiting**. Paste the right key back (`tools/manager_local/run.sh key` prints it) and save: the note is delivered and
   the Health line goes away.
7. Press Ctrl-C in the first Terminal to stop the local Manager.

## Choices made for you
- **The photographer named in the note is whoever was chosen on this Mac when you pressed Publish,** even if tracking
  was switched off then. Whether a note is written is decided when the publish finishes: tracking on and a key
  stored. Nothing to decide.
- **Sending the note again after a refusal happens on every save of Settings → Manager**: choosing a photographer,
  setting the key, or removing the key. Nothing to decide.
- **A refused note keeps its count of earlier tries when it is sent again.** So if Manager then has a server error,
  the next try can come minutes later rather than after one second. Say "start the retries over after a save" to
  change it.
- **"Wait for Manager's morning" is kept only while the app runs.** After a restart, a waiting note goes out at the
  morning time it already had. If Manager answers something else before then, the note does not go out early. Nothing
  to decide.
- **Any refusal Manager's contract does not list is held** and shown as waiting, the same as "invalid request".
  An answer the app cannot read is retried later like a server error. Nothing to decide.
- **If the check before sending fails,** it follows the same rules as the note itself. Nothing to decide.
- **The retry waits are 1, 2, 4 … seconds, at most 10 minutes.** The 10-minute cap is first reached on the 11th try.
  Nothing to decide.

## Not yet
- Settings → Manager does not list the waiting notes on screen yet, and Health's window has no friendly name for the
  new line. Both come in the screens phase.
- Publishes made before this phase send no note. That is by design: nothing is backfilled.
- Two rare cases are noted for later. If the Mac's keychain cannot be read at the moment a publish finishes, no note
  is written, and nothing says so. If you delete a session in the few seconds while its note is being sent, a small
  leftover record can remain.

## Needs you
Nothing.
