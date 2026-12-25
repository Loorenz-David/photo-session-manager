# Phase DS11_steps_by_key: The measuring list follows what you measure

## What you can do now
The Dimensions list now starts with the measurements your shooting-template sets depend on. If a set is for "Width greater than 180 cm",
Width comes first. As soon as you measure or type a value, the app chooses the set again, and the list and the drawing change on the
spot, on the Mac and on the phone. Measurements that the new set hides keep their values and come back if you change the width back.

A value can no longer land in the wrong field because the list moved. If a value changes which measurement is next, a very quick second
press is not used, and the screen says "The list changed — press again". New session does not open measuring by itself yet.

## Try it yourself
1. Start the app on scratch data with the development tape:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager/apps/desktop
   PSM_DEV_TAPE=1 PSM_DATA_DIR=$HOME/psm-sheet-dev npm run tauri -- dev
   ```
2. Use an item type that has a set for "Width greater than 180 cm", where that set adds or leaves out a measurement. Open a session of
   that type and open measuring. Width is the first row.
3. Type 182. The list and the drawing change.
4. Choose Width again and type 170. They change back.
5. Open the same session's measuring page on the phone and repeat. Both screens show the same list.

This was tested automatically with a simulated tape. Nobody has tried it by hand or with the real tape yet.

## Choices made for you
Say which one you want different, and it can be changed.
- A measurement that joins the list above the place you have reached is visited at the end. One you skipped on purpose is not visited again.
- If you are already at Done and something outside measuring adds a measurement, you stay at Done and the row shows as not measured.
- Going back to Properties and pressing Continue starts from the first empty measurement again.
- The half-second wait also applies when the change comes from the product form or the phone. If that change only filled the next
  measurement, the message still says that the list changed.
- If you change an item type's dimensions in Settings while measuring is open, the list changes at your next action, not at that moment.
- When a value may change the list, the screen shows the value and stays on that row until the app has the new list.
- Start over clears only the measurements listed at that moment, as one undo step. Hidden ones keep their values.
- A phone page that was open before the update is told "The list changed — choose the row again" and writes nothing. Reload the page.
- If a field is deleted from the shop while you measure, its row now says "This field is not in the shop".

## Not yet
- New session going straight on into measuring, first on the Mac and then on the phone.
- Required measurements before "Open session", and the "Dimensions to take" reminder.

## Needs you
Nothing.
