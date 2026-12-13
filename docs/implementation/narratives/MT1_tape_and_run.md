# Phase MT1_tape_and_run: the measuring tape and the measuring run, under the hood

## What you can do now
Nothing new is on screen yet. The next phase builds the Mac popup on top of this one. Underneath, the app can now:
- take readings from a measuring tape;
- ignore repeats and a tape's stored memory;
- show the tape's status in Health;
- walk an item's dimensions one by one, writing each length rounded up to whole centimetres as your own edit;
- pause briefly after each press so you can see it land;
- ask how many parts a repeated-parts dimension has;
- jump to the next empty field.

For example, a reading of 120.35 cm is stored as 121. Every reading, typed value or count is its own undo step, so
⌘Z takes them back one at a time. Undo names each step ("Measure Width", "Type Depth"). If the tape sleeps or drops out,
or you save a setting, the run stays exactly where it was. Typing works with no tape at all.

Everything is proven with a simulated tape. No Bluetooth, shop or network is involved. When a measured or typed length
is outside the field's limits, the app keeps it, marks it invalid, and says so. Nothing is sent to Shopify when you
measure.

## Try it yourself
1. Open Terminal and go to the project:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-tape
   ```
2. Run the tape checks. Every line should end `ok`, about 90 tests:
   ```
   cargo test -p psm-testkit --test suite -- tape::
   ```
3. Check that a burst of 1 000 old readings from the tape's memory fills nothing:
   ```
   cargo test -p psm-testkit --test suite -- tape::mt1_tape::mt1_c2d
   ```

## Choices made for you
- **What the fix changed.** If you type a number on a repeated-parts dimension (for example "extensions") without
  picking a part, or you pick a part past the first empty one, the number now goes into the first empty part. Before
  the fix it overwrote part 1, or was refused. Parts never get gaps.
- **What else the fix changed.** The automated checks now read the tape status the screens will actually get, not a
  copy the test kept for itself. No behaviour changed.
- **Untyped items.** An item with no type opens on its Properties page, so you can pick the type first. Say "open
  untyped items on Dimensions" to change it.
- **A failed save.** When a length can't be saved, the run shows "<field> could not be saved" and moves on to the next
  field instead of stopping.
- **Limits apply in the run only.** Limits are checked only for measured and typed lengths in the run. A length you
  type in the item's ordinary form is not marked invalid, as before. Say "check limits in the form too" if you want
  both to behave the same.
- **Published sessions.** Measuring doesn't mark a published session as changed, just as a form edit doesn't today.
- **Developer tape.** A simulated tape for development (`PSM_DEV_TAPE=1`) exists only in development builds.

## Not yet
- No screen. The Mac measuring popup comes in the next phase, and the phone in a later one.
- No real tape connection. The REEKON tape's Bluetooth link and reconnecting come in a later phase.
- **Typing during the count question is undecided.** While the app is asking how many parts a dimension has, it does
  not yet decide what a typed number should do. The design suggests hiding the keypad there, and the next phase's plan
  will settle it.

## Needs you
Nothing.
