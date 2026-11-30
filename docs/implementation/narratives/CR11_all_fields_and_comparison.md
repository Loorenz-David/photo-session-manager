# Phase CR11_all_fields_and_comparison: every field in a set's conditions, and comparing a shot with another item type's shot

## What you can do now
A set's conditions can now use **every field** of the item type's form. That includes the built-in ones (Title,
Description, Tags, the search texts, Restoration done) and every shop field except photo lists. Every field offers
**is any of**. Numbers, measurements and weights also keep is / at least / at most / between.

A choice field shows its options as ticks, and you can also type a value that is not an option; it becomes a chip with
×. A yes/no field shows **Yes** and **No** ticks. Conditions saved earlier as "is yes" / "is no" show as the matching
tick and keep working. A comma counts as a decimal sign, so **1,5** is saved as 1.5. A typed value that is not a number
says **Not a number**. If the shop's fields can't be read, the conditions say **Fields could not be read** instead of
showing an empty list.

On any shot card (except one left out in a set) a **Compare** button lets you pick another item type, then its Original
or one of its sets, then one of its shots. That shot appears beside the card's own shot, each with its own crop and
presets, and a × removes it. The comparison is remembered per card and per set, survives a restart, and changes
neither template. It never appears in sessions or on the phone.

## Try it yourself
1. Start the app from this branch on this Mac:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-corrections/apps/desktop
   PSM_DATA_DIR=$HOME/psm-corrections-dev npm run tauri -- dev
   ```
2. Settings → Shooting templates → **Armchairs**. Open **Sets** in the set bar and press **+ condition**. The property
   list has every field of the Armchairs form, Title, Tags and Restoration done too, but no photo list.
3. Pick a choice field. Its options are ticks. Type a value that is not an option and press Enter: it becomes a chip.
4. Pick a number field and type **1,5**, then leave the box: it is saved as 1.5. Switch it to "is any of", type
   **abc** and press Enter: the row says "Not a number" and nothing is saved.
5. Pick a yes/no field: it shows **Yes** and **No** to tick, and no typing box.
6. With no shop connected, the conditions say **Fields could not be read** and "+ condition" is greyed out.
7. On the Armchairs Original, shot 2, press **Compare** → **Dining chair** → **Original** → shot 3. The two shots show
   side by side, each with its own crop. **Please look at whether the two pictures look the same size**: the compared
   one has a thin accent line on its left and may be a little narrower. Then adjust shot 2's zoom and crop to match.
8. Quit and reopen the app: the comparison is still there. Press × on it: it goes. Open Dining chair: its template is
   unchanged.
9. In "Sets", compare a shot with one of a dining-chair set's shots. It shows only while "Sets" is open.
10. Delete the dining-chair shot you compared with. The comparison disappears without a message.
11. Note the clock time of anything that looks wrong, and bring back that day's log:
    ```
    ~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log
    ```

## Choices made for you
- A comparison with another type's set shows that set's own name. If the set has no name of its own, it shows the
  name last written from its conditions, even if those conditions have since become incomplete. Say "re-check the
  compared set's name" to change this.
- In the picker, a set's shots are labelled with their number in that set. Say "number them as in the Original" to
  change this.
- Typing a value that matches an option (ignoring capital letters) ticks that option instead of adding a chip. The
  "Not a number" message goes away at the next good value or when you empty the box. The typing box sits after the
  ticks and says "Type a value".
- A card with a comparison takes two columns of the grid, its own shot and the compared one each taking half. Say
  "keep the card one column wide" to change this.
- If saving a comparison fails, the section shows the error like any other change. Only a failed *read* of the
  comparisons stays quiet.
- Conditions saved earlier as "is yes" / "is no" stay as they are until you next tick, which saves them as "is any of".
- A typed choice value that isn't one of the shop's options only matches items that really hold it, for example an
  option the shop adds later. It never matches by a guess.
- A price field's "is any of" doesn't check for a number while you type. A value like "abc" is refused when saved,
  with the section's error message.

## Not yet
- Comparing with a photo from a real session, comparisons on the phone, and editing the other template from the
  comparison (not part of this step).
- Conditions on anything other than the item's own fields.
- The work-Mac build of this branch is made separately.

## Needs you
Nothing.
