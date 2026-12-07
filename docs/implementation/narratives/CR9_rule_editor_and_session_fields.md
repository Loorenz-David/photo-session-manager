# Phase CR9_rule_editor_and_session_fields: making property rules yourself, and filling in the properties when you start a session

## What you can do now
In Settings → Shooting templates, each item type now has a **Rules** list under its cards. Press **+ Rule** and build
each condition from three pickers in a row: property → condition → value. For example: Extensions · is · 2, or
Shape · is any of · Round. The rule names itself from its conditions, for example "Extensions is 2", until you rename it.
It reads back as one sentence, for example "Table where Extensions is 2". Drag rules to change which one wins. Deleting
a rule asks first. Every change is saved at once.

Select a rule and the cards above become that rule's shots. A shot you change says **Changed**. A shot you add says
**Added**, and you can drag it into the final order or the shooting order. Press × on one of the type's own shots and it
says **Left out**, with a **Bring back** button. Press the rule again to go back to the type's own cards.

When you create a session, the New session dialog now shows the properties your rules use, filled in from the item,
before the session opens. Type a value, press **Open session**, and the session uses the matching rule. If the type has
no rules, the session opens straight away as before.

## Try it yourself
You need a table type with an "Extensions" number field and a chair type with a "Quantity" field in the shop.
1. Start the app from this branch on the work Mac:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-corrections/apps/desktop
   npm run tauri -- dev
   ```
2. Settings → Shooting templates → Table. Under the cards press **+ Rule**. Pick **Extensions**, **is**, type **2**. The
   rule is named "Extensions is 2" and reads "Table where Extensions is 2".
3. With the rule selected, zoom shot 2 out a little: its card says **Changed**. Press **Add without a photo**: a new card
   says **Added**. Name it "Top view" and drag it after shot 1. Switch to **Shooting order** and drag it to the end.
   Press × on shot 3: it says **Left out**. Press **Bring back**. Press the rule's row again: the table's own cards are
   as before.
4. Start a session for a table with 2 extensions. The containers are the rule's, with Top view second. The Template
   window says "Rule in use: Extensions is 2", and the phone's ⋯ drawer shows Template "Extensions is 2". A table with 1
   extension, or with none filled in, gets the table's own shots.
5. Make a chair rule: **Quantity**, **between**, 7 and 12, with shot 1 zoomed. A chair with quantity 12 gets it, and
   one with 6 doesn't.
6. Add a second table rule with two conditions: Extensions is 2, and Shape is any of Round. A round table with 2
   extensions gets that rule, and a square one gets "Extensions is 2". Now make two one-condition rules that both match
   the same item. The one higher in the list wins; drag to swap them and the other one wins.
7. In a rule, tick Round, then untick it again. The condition shows "Pick a value". Select another rule and come back:
   Round is still unticked, and a round table no longer gets this rule.
8. Change the table's own shot 1 (its zoom or its name), then open the rule: its shot 1 shows the change.
9. Open a table session with Extensions empty and shoot two shots. Set Extensions to 2 in the item form. The two photos
   stay where they are, with the same framing, and the next shots follow the rule (it asks for the Top view).
10. New session → create a new table. Before the session opens, the dialog shows **Extensions**. Type 2 and press
    **Open session**: the session uses the rule.
11. Note the clock time of anything that looks wrong, and bring back that day's log:
    ```
    ~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log
    ```
    Each change of rule writes a "template.rule" line.

## Choices made for you
- **What the fix changed:** unticking the last option of a condition, or removing the last typed word, used to save
  nothing, so the rule kept quietly matching the old value. Now it saves straight away. The condition is kept as
  unfinished ("Pick a value"), and an unfinished rule does not apply.
- A number is saved once it is a whole number: when you switch "is 2" to "between", nothing is saved until both From and
  To are filled in. Say "save each number on its own" to change this.
- Only plain numbers like 2 or 1.5 are taken. A comma decimal ("1,5") is held without saying why. Say "accept commas" to
  change this.
- The rules list is read again whenever you change the type's own cards, because a rule's shots follow them.
- A rule is selected by clicking its sentence. The name box sits beside the sentence.
- **+ Rule** selects the new rule straight away. A new rule starts with one empty condition row.
- Typed values (for text properties) become small tags when you press Enter or leave the box.
- A left-out card is dimmed with a dashed border and keeps its name. It shows only **Bring back**.
- The Changed, Added or Left out word sits beside the card's name.
- Closing the New session dialog at the properties step just closes it. The session already exists and is in the list.
- If the item's form can't be read, or none of the rule's properties is in the form, the session opens straight away.
- Clearing a property in the dialog clears it on the item, as the item form does. A value you typed is also saved when
  you press **Open session**.
- Text, number, money, measurement, date, colour, link and tag properties save when you leave the box. The others save
  as you change them.
- If the shop's properties can't be read, the property picker is empty and nothing says why. Say "tell me when the
  properties can't be read" to change this.

## Not yet
- Rules shared between item types, and editing rules or properties from the phone. The phone's "Fill item properties"
  is unchanged.
- No new design was made for these screens. They use the existing simple style.

## Needs you
Nothing.
