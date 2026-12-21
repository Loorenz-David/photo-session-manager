# Phase NE12_native_source: the app can develop a session on its own, without Capture One

## What you can do now
With one setting, every new session is developed by the app itself instead of Capture One. Photos that arrive in such a
session show their own developed picture within seconds, framed by the template, even when Capture One is closed. The
app never asks Capture One for anything about these photos: no preview, no folder sync, no colour tag. Older sessions
keep Capture One and behave exactly as before. A whole session can also be switched from one source to the other, and a
single published photo can be moved to native development with "Develop natively". There is no button for these yet;
the screens come in a later phase.

## Try it yourself
1. Quit the app. Open the app's settings file:
   ```
   open -e ~/Library/Application\ Support/com.loorenz.sessionmanager/settings.json
   ```
   Add (or extend) the `development` block so it reads:
   ```
   "development": {"source": "native"}
   ```
   Save and start the app.
2. Create a **new** session and shoot or import two photos. Capture One may be closed.
3. Within a couple of seconds the photos appear developed and framed by the template, and the source pill reads
   "Native". Nothing says "Waiting for Capture One".
4. Open an older session. It still reads "Capture One" and behaves as before.
5. Do not export the new session yet; native export comes in the next phase (today it refuses with a clear message).
6. To go back to today's behaviour for new sessions, remove the line again and restart. Sessions already created keep
   the source they were made with.

## Choices made for you
- **Switching a session is not an edit.** When a session changes source, published photos are left on Capture One;
  only "Develop natively" moves a published photo, and that counts as a real change that will need publishing again.
  Say so if a session switch should also move published photos.
- **Develop natively has no Undo step.** The change is recorded in the photo's history but ⌘Z does not reverse it.
  Say so if you want it undoable.
- **Native photos develop even with background previews turned off.** That switch now only governs the extra
  background previews of Capture One photos.
- **Health only hides Capture One's checks when it truly isn't needed:** when your setting is native and no photo
  still depends on Capture One. A fresh install still shows them.
- **Unassigned can't be switched.** Photos there take the setting that is current when they arrive.
- **A copied photo keeps its source.** Copy a Capture One photo into a native session and the copy stays on Capture
  One (moved photos too).
- **When Capture One is missing for a Capture One export,** the export waits as before and then fails with a clear
  "Capture One needed" reason, also shown on the phone.
- **After the review:** the first review found that one check, "Capture One receives nothing for a native photo",
  could not actually catch a mistake, because in that test Capture One was simulated as switched off. The fix now runs
  that check with a simulated Capture One that answers, and the reviewer confirmed it fails if the same photo is a
  Capture One photo. No app behaviour changed; only the proof got stronger.

## Not yet
- There is no Settings switch or session menu for the source yet; that screen comes later.
- Exporting and publishing native photos come in the next phase.
- Re-developing after a decoder change, and perspective correction on native photos, come in later phases.

## Needs you
This question from the start of the phase is still open. The app is built on the "exact size" reading until you
answer; your answer is a one-place change.

**Card 1: when a session is switched to native, which framings stay as they are?**

- **Question:** Keep a framing when Capture One's picture and the native picture have the **same proportions**, or only when their **pixel sizes are exactly equal**?
- **Story:** You have an open session of 30 photos, all framed by your template shots, and you switch it to native. Capture One measured each photo on its small 2560-pixel preview. The native picture is the full 9504 × 6336. Under "exact size", none of the 30 match, so all 30 show "needs review" and you confirm each one by hand, even though nothing moved. Under "same proportions", they stay framed. Only photos you had rotated or keystoned in Capture One ask for review.
- **Branches:**
  - *Same proportions:* the switch is quiet. A framing changes only where Capture One's geometry was touched or the picture's shape differs.
  - *Exact size:* every templated or hand-framed photo in a switched session asks for review once.
- **Recommendation:** Same proportions. A preview is the same picture scaled down, and the book itself treats it that way when it defines the native frame.
- **On silence:** the gate holds. The phase is not dispatched and nothing is built on a guess.
- **Trace:** 10M MC-ND13 §7 row 2 (R-N12) · NE12·C4(a)(2)/(4) · ledger L9.
