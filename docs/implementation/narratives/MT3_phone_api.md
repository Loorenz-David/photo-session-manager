# Phase MT3_phone_api: The phone can follow and drive the measuring run

(Draft written at planning, 2026-12-12. The reviewer rewrites it from the built result when the milestone is approved.)

## What you can do now
Nothing new on the phone's screen yet. Underneath, the phone can now read the measuring run and the tape's status, is
told of every change at once, and can do everything the Mac popup does: properties, choosing a measurement, typing a
value, answering a count, Done. The Mac and the phone always show the same run. A phone that reconnects catches up with
one read. A tap sent twice over a bad Wi-Fi counts once. A phone that disappears (put away, app killed) stops holding
the run after one minute.

## Try it yourself
On this Mac:
1. `cd ~/Desktop/Developer/Photo-Session-Manager-tape`
2. `cargo test -p psm-testkit --test suite -- tape::mt3_phone::` — every line ends `ok`.

## Choices made for you
- A phone without a connection for 60 seconds is treated as having left the run; a shorter Wi-Fi blip keeps it.
  Nothing to change here (it is the book's rule).
- The phone gets the drawing as a picture from the Mac, with the measured line highlighted. Nothing to change here.

## Not yet
- The phone page itself (next milestone).

## Needs you
Nothing.
