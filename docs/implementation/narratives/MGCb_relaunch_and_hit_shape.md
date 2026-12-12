# Phase MGCb_relaunch_and_hit_shape: After a crash the app takes back its own time, and a single photographer is chosen by itself

## What you can do now
If the app crashes, or you force it to quit, while you are shooting, you can start it again and keep working. The app remembers which run of itself was last tracking your time. When it starts again, it claims that leftover time back from Manager instead of showing "Continued on another device". Opening the session books time again without pressing **Track here**. It only ever takes back time that this Mac left behind: time running on another Mac, or left from an earlier run, is never taken. When Settings lists just one photographer, that person counts as the one shooting, so Time tracking turns on in one go without picking anyone in the header. A Manager search result no longer carries upholstery or a swatch, on the Mac or on the phone. Only the preview picture is left, and it looks the same as before.

## Try it yourself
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
3. In Settings → Manager, keep only `psm-test` as photographer. The header avatar shows its letter without you picking anyone, and Time tracking can be turned on in one go.
4. Open `PSMT-01`'s session and click in the window. In a third Terminal, check that its Photography step is working:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-manager
   tools/manager_local/run.sh read PSMT-01
   ```
5. Make the app crash:
   ```
   pkill -9 -x psm-desktop
   ```
   Within a minute, start it again with the same command as in step 2.
6. Open the avatar: it does not say "Continued on another device". Open `PSMT-01`'s session again and click in the window, without pressing **Track here**. Run `tools/manager_local/run.sh read PSMT-01` again: the step is working.
7. Click **New session** and type `PSMT`. The "In Manager" cards still show their pictures, and nothing else about them has changed.
8. Press Ctrl-C in the first Terminal to stop the local Manager.

## Choices made for you
- If you picked someone who has since been removed from Settings, that choice is dropped. With one photographer left, that one is chosen; with several, nobody is. Say "keep a removed photographer's choice" to change that.
- Settings saved by an earlier version, with one photographer and nobody picked, are read as that photographer straight away. The choice is written to the settings file at your next save. Say "write it immediately" if you prefer that.
- On the phone, asking for a swatch picture now gets the same refusal as any unknown picture kind. The message names only "preview". Say so if you want a different message.
- A startup problem in reading the Mac's own record counts as "no previous run": the app then takes back nothing. This is the safe side. Say so if you would rather see a warning.
- The automated tests check "Manager accepted it" by looking at the test Manager's stored state rather than the answer code. The same thing was also checked against the real local Manager.

## Not yet
- If the app crashes a second time within seconds of restarting, before you have done anything, the next start cannot claim the leftover time. You would press **Track here** once, as before. It never takes another Mac's time.
- A few code comments still mention the old swatch. They will be tidied in a later phase.

## Needs you
Nothing.
