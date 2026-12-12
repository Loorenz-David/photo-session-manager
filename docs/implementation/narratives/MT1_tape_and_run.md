# Phase MT1_tape_and_run: The tape and the measuring run, behind the scenes

(Draft written at planning, 2026-12-12. The reviewer rewrites it from the built result when the milestone is approved.)

## What you can do now
Nothing new on screen yet. Underneath, the app now knows what a measuring tape is and what a measuring run is. A
reading from a tape is turned into whole centimetres, always rounded up (120.35 cm becomes 121), and written into the
measurement the run is on, as if you had typed it. A quick second press while the value is still showing goes to the
next empty measurement, never over the one just filled. Readings the tape had stored while it was not connected are
never written. The same reading never counts twice. Every reading, typed value or count is its own undo step, so ⌘Z
takes back one at a time. If the tape sleeps, drops out, or you save a setting, the run stays exactly where it was.
Typing works with no tape at all.

## Try it yourself
On this Mac:
1. `cd ~/Desktop/Developer/Photo-Session-Manager-tape`
2. `cargo test -p psm-testkit --test suite -- tape::` — every line ends `ok`.

## Choices made for you
- The run lives beside the app, not inside it, so saving any setting never touches it. Nothing to change here.
- Undo shows "Measure Width", "Type Depth" or "Set Extension count", so you can tell a reading from a typed value.
  Nothing to change here.
- A count answered while measuring a list (for example how many extensions) is written to the count field when the
  list has one, otherwise kept only for this run. Nothing to change here.
- A list asks for its count with a whole number from 0 to 99. Say "allow more than 99" to change it.

## Not yet
- No screen: the Mac popup is the next milestone, the phone page after that.
- The real tape: the Bluetooth part comes last; until then a development tape stands in.

## Needs you
Nothing.
