# Phase CR18_smooth_updates: installing a new version just works

## What you can do now
Quitting Session Manager now always finishes. The app stops its parts side by side, waits at most 4 seconds for them, and the process is gone no later than 6 seconds after you quit, even while the camera is still searching. A "quit" sent by the system or by the installer counts the same as ⌘Q, and the quit is written to the log.

The camera helper now ends by itself within 2 seconds of the app going away. If a helper from an earlier run is still alive when the app starts, the app ends it before starting its own. Nothing else on the Mac is ever touched.

A release is now one zip with two things in it: the app and "Install Session Manager". Opening the installer checks that it is really Session Manager, asks the running app to quit, puts the new version in Applications (the old one stays in place until the new one is complete) and opens it. One command on the build Mac makes the whole release, and the app can be signed with a signature of its own made on your Mac. After the first signed version, the Mac stops asking about your saved keys at every update.

## Try it yourself
1. **The signature, once (build Mac).** Read what the script will do, then run it for real. macOS asks for your password up to two times; choose "Always Allow" for codesign's use of the key. It ends with "Signing identity ready: Session Manager Local Signing".
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-corrections
   tools/release/make_signing_identity.sh
   tools/release/make_signing_identity.sh --run
   ```
2. **The release (build Mac, or ask the orchestrator).** It should end with "Release ready: … signed by Session Manager Local Signing", not "ad hoc". The zip lands on your Desktop.
   ```
   tools/release/release.sh --sdk <Sony SDK folder>
   ```
3. **Quit with the camera searching (work Mac, the version you have now).** Open Session Manager with the camera off, so it keeps searching. Quit with ⌘Q. The window should close and the app should leave the Dock within a few seconds.
4. **Install with the old version running.** Copy the zip to the work Mac, unpack it, and open "Install Session Manager". If macOS says it cannot verify it, go to System Settings → Privacy & Security → "Open Anyway" (only once). The installer should say Session Manager was asked to quit and the new version is in Applications, then open it. It should open without bouncing and without a restart.
5. **The keychain, one last time.** This first signed version may ask once for each saved key. Choose "Always Allow" each time.
6. **The next version.** Install the following release the same way. It should open with no keychain question and no Local Network question.
7. **Moving by hand still works.** Quit the app, drag the app from the zip's folder into Applications, choose Replace, and open it.

## Choices made for you
- **The release command's signature check was corrected after the first review.** It used to read the signature in a short form that never names the signer, so every release signed with your own signature would have stopped at the check and made no zip. It now reads the long form, which names the signer. An unsigned ("ad hoc") build is checked the same way as before. Nothing to change here; step 2 confirms it.
- **Log writing was made to survive a forced quit.** The log is flushed before the process ends, even when the 6-second limit ends it.
- **Each part of the quit runs on its own named thread.** A part that crashes counts as finished, and it is written to the log.
- **A system "quit" signal is handled the way ⌘Q is.** It is set up once per run.
- **When the phone server was never started, the quit only stops the camera.**
- **The camera helper reads its input through one reader**, so it notices when the app is gone and ends within 2 seconds.
- **The check for an earlier run's helper happens just before the app starts its own helper**, not at app start. If the camera document is missing, the check waits until the helper really starts. If the check itself fails, it is logged and the start goes on.
- **The installer finds the running app by its process list and its bundle id.** It says "Ended a camera helper left from an earlier run." once for each helper it ends. Say so if you want it quieter.
- **The release zip carries no hidden Finder data or download marks**, and it is written to a hidden file first, then moved into place only when complete. If you run the command twice, the earlier zip is kept as "(previous)".
- **The signature script uses a throwaway password for its temporary files** and deletes them when it ends.

## Not yet
- No notarisation, no Developer ID, no automatic updates and no signed installer. The first time, macOS may still ask you to "Open Anyway".
- The release has not yet been run with your own signature on this Mac. Steps 1 and 2 are the first real run.
- If the app is already quitting by itself and something inside it hangs afterwards, the "forced" line may not reach the log, although the app is still ended. This is noted for later.
- If the installer cannot end the running app, it says "Nothing was changed." Your files are indeed unchanged, but the app may already have been asked to quit. This wording is noted for later.

## Needs you
Nothing.
