# Phase CR19_shutter_always_fires_and_number_conditions: the shutter after a tap always takes the photo, and number conditions

## What you can do now
After you tap to focus and the mark is confirmed, the camera now keeps that focus until you press the shutter, for up to 10 seconds. The shutter then fires at once, without focusing again. If a press gets no photo within about 1.5 seconds, the camera is pressed once more with normal focusing, so a photo is not silently lost.

The shot now moves on only when the camera reports that it fired. Until then the phone shows your own frame on that shot and keeps it as the current shot. If no photo comes, the phone and the Mac both say "The camera did not take the picture" and the shot stays where it was. If one press ends up giving two photos, both go to the same shot (the second as a Condition photo), and the next shot is not skipped.

In shooting templates, a field whose choices are all numbers (such as Extension Quantity 1–8) can now be compared as a number: is, greater than, less than, at least, at most, between, and still "is any of". Number fields also gain "greater than" and "less than". A set reads, for example, "Tables where Extension Quantity is greater than 2".

## Try it yourself
On the work Mac, with the camera on Wi-Fi and the phone paired. The camera part was only built on this Mac without the Sony SDK, so make the release with the SDK first:
```
cd ~/Desktop/Developer/Photo-Session-Manager-corrections
tools/release/release.sh --sdk <Sony SDK folder>
```
1. **Tap, then shoot at once (phone).** On the live screen, tap the product. As soon as the mark is confirmed, press the shutter. The camera should fire at once, with no second focusing sound. The shot shows your picture, and the next shot comes up once the camera has fired.
2. **The same from the Mac.** Tap to focus on the phone, then press "Take photo" on the Mac. It should fire at once.
3. **Tap, wait 12 seconds, shoot.** The camera focuses first, then fires. The photo lands in the shot you saw.
4. **No focus possible.** Put the lens cap on (or point at a plain white wall) and press the shutter. After a few seconds the phone says "The camera did not take the picture" and stays on the same shot, and the Mac shows the same message. Take the cap off and press again: the photo lands in that same shot.
5. **Tap, then the cap.** Tap to focus, put the cap on within a few seconds, and press. Either a photo lands in the shot or the message comes. A shot is never skipped.
6. **A table set.** In Settings → Shooting templates → Tables, open a set (or + Set) and choose "Extension Quantity". The condition list offers is any of, is, greater than, less than, at least, at most, between. Pick "greater than" and type 2. The set reads "Tables where Extension Quantity is greater than 2". A table session with Extension Quantity 3 uses that set; one with 2 does not.
7. **The log.** In the day's log, look for `focus.hold state=started` after a tap, `capture.request … af=0` for step 1, and `capture.not_taken` for step 4.

## Choices made for you
- **If the camera refuses a shutter command outright** (for example, it is busy), the phone says "The camera did not take the picture" but the Mac shows no message, and the camera is not pressed again. Say "show the message on the Mac too when the camera refuses" to change this.
- **The log line saying the shutter was pressed again** is written after the camera's second focusing, because only then does it know whether a second press was needed.
- **The time window in which a second photo from one press is matched to that shot** ends early when you press the shutter again.
- **When the live view stops,** the camera lets go of the held focus after any focusing still under way has finished.
- **A held focus older than 10 seconds is not used:** the shutter focuses again, and that held focus is spent.
- **On the phone, the shot being taken stays the current shot,** including a shot you picked on the phone that had not reached the Mac yet.
- **Pressing on a shot that already has a photo** shows one extra waiting tile until the camera answers.
- **A second or third photo from one press** goes to the same shot and never moves the current shot on.
- **For a number condition on a choice or text field you type the number.** There is no list of the choices to pick from. Say "pick from the choices" if you want a list instead.
- **A text field counts as a number field** when every value saved for it is a number.

## Not yet
- The camera part with the Sony SDK has not been built or run yet. The release in the first step above is its first real build, and steps 1–5 are its first real test.
- Two things only the real camera can show: whether the a7R keeps a remote half-press for the full 10 seconds, and whether a long exposure (slower than about 1 second) shows the message even though the photo arrives.
- The camera's own settings (focus priority, focus mode) are not changed by the app.
- Number conditions on multi-choice fields and tags are not offered.
- If you open a set with "greater than 2" in the previous version (the CR17 zip), it acts as "at least 2" there. A number condition on a choice field matches nothing in that version. Nothing breaks, and the set is kept.

## Needs you
Nothing.
