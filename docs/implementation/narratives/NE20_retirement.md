# Phase NE20_retirement: Session Manager works without Capture One

## What you can do now
Native development is now the default. A new installation never starts Capture One. Once no older photo still depends on
Capture One, your installation stops starting it too: Session Manager doesn't launch it, set it up, install its hooks,
set its capture folder or colour tags in it, and Health has no Capture One line. New sessions and the camera's photos go
into an app-owned **Capture folder** (by default `~/Pictures/Session Manager/Capture`). You can change that folder under
Settings › Storage. Older Capture One sessions stay where they are: their photos still open, their RAWs are never moved,
and their folder is still checked for new files as long as an item there has not been cleared.

## Try it yourself
About 15 minutes for the first look. The real test is two working weeks.
1. Settings › Capture One › Development source: choose **Native** if it doesn't say so already. A settings file from
   before this build may still say Capture One.
2. Quit Capture One, then quit and reopen Session Manager. Capture One should stay closed, and Health should not mention
   it. If it opens anyway, some older photo still depends on it (see "Choices made for you"). The log line says which
   case you're in:
   ```
   grep -hE "editing\.(skipped|needed)" ~/Library/Application\ Support/com.loorenz.sessionmanager/logs/* | tail -1
   ```
3. Settings › Storage shows **Capture folder** with `~/Pictures/Session Manager/Capture`. Press **Change…** and choose a
   folder inside `~/Library/Application Support/com.loorenz.sessionmanager`. The sentence "Choose a folder outside
   Session Manager's own data" should appear and nothing is saved. Then choose a normal folder: it is saved, and the line
   says it takes effect the next time Session Manager starts. Change it back if you like.
4. Create a session, select it, and shoot three photos with the camera connected to Session Manager (Wi-Fi or cable).
   They arrive in that session. In Finder they are in `<Capture folder>/<session folder>/`.
5. Classify, frame, export and publish as usual. Capture One stays closed the whole time. Taking the camera back does
   not reopen it.
6. Open an older session from before the switch. Its photos are still there and open. A published photo looks as
   before. To change one, use **Develop natively** on it.
7. To try a completely fresh install without touching your real library, start a scratch copy of the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager/apps/desktop
   PSM_DATA_DIR=$HOME/psm-ne20-scratch npm run tauri -- dev
   ```
   Settings should say Native, and Capture One should not start.

## Choices made for you
- **Capture One keeps starting while any older photo still depends on it.** That means a photo that is not pinned (in
  practice, not yet published) and that still uses Capture One's look. This is the book's rule, and it counts cleared
  items too. Each such photo stops counting once it is published or developed natively. Say "stop counting cleared
  items" if old cleared items should not keep Capture One in the path.
- **While Capture One is still needed, new sessions go into the Capture One session's own Capture folder, not your
  chosen Capture folder.** On a default setup these are the same folder, so you won't see a difference. If you chose a
  different Capture One session or a different Capture folder, the new folders go to the Capture One one until no older
  photo needs Capture One. Nothing is lost either way. Say "always use my Capture folder" if new sessions should go
  there at once.
- If an older photo starts needing Capture One while the app is open (for example, a RAW copied into an old Capture One
  session's folder), Capture One starts at the next launch, not right away. Say "start Capture One at once" to change
  that.
- A new Capture folder takes effect the next time Session Manager starts. Folders inside the app's own data are refused.
  So are folders it can't write to, with "Session Manager cannot write to that folder". Say so if you want other wording.
- Session Manager remembers where Capture One's capture folder is from the last time it talked to Capture One. It keeps
  that in a small file next to its database and never asks Capture One again just to find old photos.
- Photos shot with no session selected (Unassigned) follow your Development source setting. With Native they go into
  the Capture folder.
- Taking the camera back still frees the camera as before. It just doesn't reopen Capture One.
- The start-up log line says whether any older Capture One photo is still unpinned (yes or no), not how many there are.

## Not yet
- Capture One's code is still in the app, so older sessions keep working. It will be removed later.
- Older Capture One photos are not converted by themselves. Use **Develop natively** on the ones you want to change.
- If you still tether through Capture One instead of connecting the camera to Session Manager, keep the Development
  source on Capture One. Native sessions can't steer Capture One's tethered shots.
- The two working weeks are yours. If no routine item needed Capture One in that time, the retirement holds, and you no
  longer need the Capture One licence for Session Manager.

## Needs you
Nothing.
