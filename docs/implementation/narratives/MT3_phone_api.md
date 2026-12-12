# Phase MT3_phone_api: The phone can follow and drive the measuring run

## What you can do now
Nothing new shows on the phone's screen yet; the next milestone builds the phone page. What this milestone adds is what
the phone page will run on.

- **Reading.** The phone can read the measuring run and the tape's status at any time.
- **Updates.** The phone is told of every change the moment it happens.
- **Actions.** The phone can do everything the Mac popup does: change Properties, choose a measurement, type a value,
  answer "how many", go back, press Done, and reconnect the tape.
- **One run, two screens.** Every action goes through the same path as the Mac's, so the Mac and the phone always show
  the same run and the same values.
- **Reconnecting.** A phone that reconnects catches up with one read.
- **Double taps.** A tap sent twice over bad Wi-Fi counts once.
- **Phones that go away.** A phone that disappears (put away, app killed) stops holding the run after one minute. A
  shorter blip keeps it.
- **Drawings.** The phone can fetch the drawing of the step with the current line highlighted, plus the line's position
  on it.

## Try it yourself
On this Mac:
1. Open Terminal and run:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-tape
   cargo test -p psm-testkit --test suite -- tape::mt3_phone::
   ```
   Every line ends `ok` (25 tests).
2. Optional, with the development app of the previous milestone running and a phone paired: open the measuring popup on
   the Mac and press the dashed **Press tape** button. The phone's page does not change yet, but nothing breaks.

## Choices made for you
- **Fixed after the first review: a failed drawing.**
  - The case: the session's drawing of a view failed (for example the drawing service was offline).
  - Before the fix, the phone got an error.
  - Now it gets the type's reference drawing, as the Mac popup already does. When there is no reference either, it
    gets "no drawing".
- A phone that opens the run without a live connection starts its one-minute countdown at once. It is not held forever.
  Say "wait for the phone to connect first" to change it.
- If you removed the session's drawing of a view, the phone gets the type's reference drawing instead. Say "show the
  removed drawing" to change it.
- The phone can read an item's Properties even when that item's session is not the active one. Say "only the active
  session" to change it.
- The one-minute rule is the book's own rule, so there is nothing to change there.

## Not yet
- The phone page itself (next milestone).
- A small mismatch the next milestone should settle. When you removed a session drawing, the phone gets the reference
  drawing, but the line positions it gets still come from the removed one. On the Mac the removed drawing still shows.
  The next milestone has to settle this when it draws values on the phone.

## Needs you
Nothing.
