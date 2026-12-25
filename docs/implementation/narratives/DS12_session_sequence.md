# Phase DS12_session_sequence: New session's measuring sequence, behind the screens

## What you can do now
Nothing new shows on screen yet: this is the engine the next two phases put the Mac's and the phone's screens on. When a New session
starts, the app now opens the session, reads the shop's values first, and then decides what comes first: Properties, Dimensions, or
straight into the session when nothing is missing. If the shop fails or is too slow, the values already on the Mac decide, and the
session still starts.

Properties now asks only for what the tape cannot measure: the item type, the set fields that are no measurements, and the counts. A
width that a set depends on is measured on Dimensions. Open session is held while a needed measurement is missing and says which one,
for example "Still needed: Depth". Every unpublished session also knows its "Dimensions to take", and the list empties by itself however
the value arrives, also from the product form.

## Try it yourself
There is nothing to click yet; the screens come in the next two phases. You can run the automatic checks for this part:
1. Open Terminal and run:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   cargo test -p psm-testkit --test suite -- ds12_
   ```
2. You should see 22 tests pass. They use a simulated tape and a simulated shop; nobody has tried this by hand or with the real tape.

## Choices made for you
Say which one you want different, and it can be changed.
- Until the phone's new screens arrive, the phone's current New session page keeps working as before, only without measurements on its
  fields step, and it does not start measuring.
- A measurement of 0 that a drawing needs counts as missing: the sequence opens Dimensions for it and comes back to it before Open session.
- If you enter 0 again on the only missing measurement, the run goes to the end, and Open session stays held with its name.
- A needed measurement you skipped is visited at the end, after the others still empty; an optional one you skipped is not.
- If measuring is already open for the same item, New session joins it where it stands; "Dimensions to take" moves it to Dimensions.
- A shop item that has no item type yet also has its shop values read before the app decides.
- "Dimensions to take" reads the shop's values first too.
- A published session that you changed afterwards counts as not published, so it can show "Dimensions to take".
- A count field that a set depends on opens Properties when it is empty; a count field alone never does.
- A list without its own count field that you answered "none" still counts as missing when a drawing's size uses it.
- The note under Open session lists the measurement names; each row also says which one holds it.
- Measuring from the tape button also shows what is missing, but never holds Done.
- When a value written in the product form changes what is missing, both screens are told at once, so they never show an old list.

## Not yet
- The Mac's New session window going straight on into measuring, with Open session and its note (next phase).
- The same on the phone, and the "Dimensions to take" row there (the phase after).

## Needs you
Nothing.
