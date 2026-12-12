# Phase MG9_live_check: a real run of Session Manager against a local copy of Manager

## What you can do now
With one command you can run Session Manager's real connection to Manager through a full photography day against a
private copy of Manager on this Mac. Afterwards you can read what Manager itself booked. The day covers opening,
switching and returning to pieces; publishing; keeping on working after the publish; leaving and quitting. It also
covers every answer Manager can give that a Mac must handle: a piece with no photo task, a piece Manager doesn't
know, a barcode that names a different piece, a manager pausing the work in Manager, a second Mac taking over,
completions with and without the "time was wrong" mark, corrections and the item search. It ran 29 checks, all passed,
twice (once for the build, once again for this review), in about 15 seconds of actual work. Production Manager and
Shopify are never touched: the run stops itself if anything tries to call another address, and Manager's own code
is left unchanged.

## Try it yourself
1. Make sure Manager's Postgres and Redis are running in Docker (they are now).
2. From the Session Manager folder, run the live check. It builds, starts the private Manager, runs the day, stops
   Manager and removes its test database:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-manager
   tools/manager_local/run.sh live
   ```
3. It ends with `29 passed, 0 failed`. Read the result in words:
   ```
   open docs/intention/evidence/manager_live_check.md
   ```
4. Optional, by hand: start the private Manager with `tools/manager_local/run.sh up`, point the app's
   Settings → Manager at it, and try the earlier Manager phases yourself.

## Choices made for you
- The run uses the real Manager connection, with a pretend camera and a pretend shop. Only the Manager part is real,
  so no photo or listing goes anywhere. Running against the real shop would be a separate decision; say so if you
  want one.
- Three copies of the app stand for "this Mac", "another Mac" and a third one for the barcode mix-up, and the run
  moves the app's clock forward instead of waiting in real time. Nothing to change unless you want a slower,
  real-time run.
- **Worth knowing:** the app only offers "Time on this item was wrong…" for a piece it has already worked on,
  published or corrected. A piece you never worked on and haven't published (like the test piece PSMT-05) does not
  get that menu item. To check Manager's "no recorded time" answer anyway, the run gives the app that piece's reference
  itself before pressing the correction. If you want the correction offered for every piece Manager knows, say
  "offer the time correction for any Manager item". That needs a small change to the book first, then a phase.

## Not yet
- An optional run against a staging copy of Manager, if you set one up. Same command, different addresses.
- Nothing here runs against production Manager. Your real Manager has still only been read, never written to.
- The correction for never-worked, unpublished pieces (see above).

## Needs you
Nothing.
