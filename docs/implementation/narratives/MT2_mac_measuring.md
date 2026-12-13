# Phase MT2_mac_measuring: Measure an item on the Mac

## What you can do now
The product form has a **Measure** button in its header, and the Dimensions strip has one beside its title. Hovering it
tells you what will be measured, or that the item's type has no measurements yet. It opens the measuring popup you
designed. First comes **Properties**: the few fields that decide how this item is shot and measured, each drawn the way
the phone draws it. Every change is saved at once. A list value such as leaf lengths shows one box per entry, with Add
and a × per entry. **Continue to measure** shows the drawing on the left, zoomed to the line being measured, and the
list of measurements on the right, with the current one as a card. Type a value in the card's **Type** field or press
the tape. The value types itself in, and half a second later the next empty measurement is current. Click any row to
redo it. For a list, the popup first asks how many there are. **Done** closes the popup, and the values are already
saved. The ⋯ menu shows the tape's status and battery and has **Reconnect tape**. Settings has a new **Tape** page,
right after Dimensions, where you pick or forget your tape. Settings › Dimensions › Measurements has a **Count field**
on list measurements.

## Try it yourself
This uses a separate scratch library; your real one is not touched.
1. Open Terminal and start the development app (the first build takes a few minutes):
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-tape/apps/desktop
   PSM_DEV_TAPE=1 PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev
   ```
2. Settings › Dimensions: give a type (for example `table`) a few measurements. On a list measurement, set **Count
   field** to a whole-number field.
3. Settings › Tape: **Development tape** is listed. Press **Use this tape**. It shows Connected, 100%.
4. Make a session for an item of that type, open its product form and press **Measure**.
5. The popup opens on **Properties**. Change a value. If the type has a list property, change one entry, add one and
   remove one. Then press **Continue to measure**.
6. Type `45,5` in the card's **Type** field and press Enter. The value types itself in, and the next measurement becomes
   current.
7. Press the dashed **Press tape** button (it exists only in this development app). Press it twice quickly: the second
   reading goes to the next measurement.
8. Click an earlier row and press again: that row is replaced. ⌘Z undoes one reading at a time.
9. Press **Done**. The form shows the values.
10. In Settings › Tape press **Forget**, then open the popup again. Typing still works, and the ⋯ menu says "No tape
    chosen — pick one in Settings › Tape".

## Choices made for you
- **Fixed after the first review:** a list property on Properties (for example leaf lengths) can now be changed on
  the Mac as it can on the phone. Each entry has its own box, there is Add and a × per entry, and the list is saved
  when you leave a box or remove an entry. A box that is not a number saves nothing until you correct it. Before the
  fix it was shown read-only.
- If a list property is one of the type's lengths, each entry box shows "cm", as a single length does. Say "no cm on
  list boxes" to change it.
- No message appears when the popup closes, whatever closed it. Say "tell me when it closes" to change it.
- Notices (for example "Type a number of 0 or more") show in the card for a moment, where the value would be. On
  Properties they show beside Continue, and at the end beside Done.
- The "3 of 12" count and the row numbers count only the measurements you can take. Rows that can't be taken carry no
  number and show why when you hover them.
- A list shows one row per entry, numbered on its first row. Entries beyond the count you gave are shown but cannot be
  clicked.
- The "how many" question starts at the count you gave before, else at the number of stored entries. Enter sends what
  it shows. Leaving the field sends only if you changed it.
- On Properties, a whole number's − is off when empty or 0, and + from empty gives 1. A number with decimals typed
  there is ignored.
- Opening the popup does not move the keyboard focus into it. Tab enters it, and Escape closes it like ×.
- **Reconnect tape** leaves the ⋯ menu open, so you can watch the status change.
- The drawing is the session's own drawing of that view, zoomed to the line. Without one, the guide's reference drawing
  is shown unzoomed. Without either, a plain square with the view's name.
- A type with no measurements opens on "No dimensions set for <type>", with a link that closes the popup and opens
  Settings › Dimensions.
- Settings › Tape lists your chosen tape first and never repeats it under Nearby. With no tape chosen, that list is
  not shown.
- In a set, changing a measurement's Count field marks it "Changed in this set", and the page's undo button undoes it.
- The grey part word after a measurement's name in your design is not shown yet. Say "show the part" to change it.

## Not yet
- The phone's measuring page and the real REEKON tape come in later phases.
- The "how many" question shows 0 instead of an empty field when a list has no entries yet. This is noted for the phone
  phase.
- Closing the popup and opening it again on the same measuring run types the last value again and repeats the last
  notice. This is cosmetic and noted for the phone phase.
- The Health page says "Measuring tape" twice (the name, then "Measuring tape: …"). The wording will be tidied.

## Needs you
Nothing.
