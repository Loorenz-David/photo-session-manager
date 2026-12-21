# Phase SC1_sets_and_plates: the studio set and its wide plate

## What you can do now
Behind the scenes, the app now knows your studio set (it starts as one set called "Studio") and can take its **wide
plate**: a picture of the empty set that later phases use to clean up your photos. Pressing Retake wide plate, from the
Mac or the paired phone, readies the app for 10 minutes: the next exposure in that session becomes the plate and
**never** an item photo. It does not count as a shot and does not move the "next shot", and the session's templates are
untouched. The app keeps its own copy of the plate's RAW and leaves your original RAW exactly where it arrived. Taking a
new plate replaces the old one, which is kept but marked as replaced. Cancel, the 10 minutes running out, or switching to
another session all end the wait, and the next exposure is then an ordinary photo again. There are no buttons on screen
yet: the menus arrive in the next screen phases.

## Try it yourself
About 2 minutes. This phase has nothing on screen, so the check is the app's own tests.
1. Open Terminal in the project folder and run:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   cargo test -p psm-testkit --test suite -- native::sc1_plates::
   ```
2. Every line should end in `ok` (20 tests): the plate arriving in every order (camera report first, file first, only
   found at the next start), the copy surviving a crash, the shot count unchanged, and the phone's Retake and Cancel.

## Choices made for you
- **The 10 minutes are checked when the app looks, not by a timer.** You will not notice a difference; say so if you
  want an expired wait recorded the moment it expires.
- **If the file arrives before the camera reports the shot, that file is taken as the plate.** This keeps "one plate,
  never a photo" in every order. The catch: if you press Retake wide plate right after an ordinary shot whose camera
  report is late, that earlier shot could become the plate and your plate a photo. Wait for the last photo to appear
  before pressing Retake. Say so if you would rather have it the other way round.
- **The plate's file name extension is lower-case** (for example `.arw`) and its time is the shot's time.
- **A plate belongs to the set that was active when its wide plate was pressed.**
- **The plate counts like a photo for locking the item's folder name**, so the folder is not renamed under the plate.
- **The plate's focal length is the 35 mm-equivalent value** the RAW reports, the only one available.
- **Switching session ends the wait**, and the end time of that one case uses the computer's clock (harmless).

## Not yet
- The buttons: Retake wide plate in the session's three-dot menu and in Settings › Studio set, the "Next shot is the wide
  plate…" line, and the phone's menu all come in the next screen phases.
- Lining the plate up with each photo, and the actual clean-up, come after that.
- The plates folder is not yet shown in the storage view.

## Needs you
Nothing.
