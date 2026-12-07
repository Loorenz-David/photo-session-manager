# Phase CR10_rule_sets_and_order_per_set: sets you step through above the cards, each with its own order

## What you can do now
A template's rules are now shown and named **sets**. Above the cards a set bar always says what you are editing:
**Original** ("Used when no set matches") or a set's name, its sentence and how many shots it changes. Use **Previous
set** / **Next set** to step through them, use **Choose set** to jump to any set or drag sets into priority order, and use
**+ Set** to add one. You name a set, edit its conditions and delete it right in the bar. While a set is open, its cards
sit in a coloured frame under a line like "Editing set Sets: changes apply only to Armchairs where Quantity is 1–5 ·
Original". Press "Original" in that line to go back.

The × on a card now says what it does. On the Original it is **Delete shot**, and it asks first. On one of the
Original's shots inside a set it is **Leave out … in this set**, which acts at once and **Bring back** undoes it. In a set
you can drag any shot, in the final order or the shooting order. Once you reorder the Original's shots there, the set
keeps its **Own order** until you press **Use the Original's order**. Sessions, the phone, Next and the Main/publish
order all follow the set's order. The Template window says "Set in use: …" and the phone's ⋯ drawer has a **Set** row.

## Try it yourself
1. Start the app from this branch on this Mac:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-corrections/apps/desktop
   PSM_DATA_DIR=$HOME/psm-corrections-dev npm run tauri -- dev
   ```
2. Settings → Shooting templates → Armchairs. The bar shows **Original**. Press **Next set**: "Sets" opens, the cards get
   a frame, and the changed, added and left-out shots are marked. Press **Original** in the line: no frame, no marks.
3. Press **+ Set** a few times, name each one in "Name of set" and give it a condition. Press **Choose set** and jump to
   one. Then **drag one set above another in that list**: please check this drag works by hand, because the automatic
   tests can't move the mouse inside that list.
4. On the Original press × on a shot: it asks "Delete … and its example photo?". Press **Keep**. In "Sets" press × on a
   shot: it is left out at once. Press **Bring back**.
5. In "Sets", **Final order**: drag shot 4 before shot 2. **Shooting order**: drag the last shot first. "Own order"
   shows. Start a session for an armchair with Quantity 3: the Mac and the phone ask for the shots in the set's shooting
   order, and the Main photos follow its final order. An armchair with Quantity 8 uses the Original. In "Sets" press **Use
   the Original's order**: the set follows the Original again.
6. In that session the Template window says "Set in use: Sets", and the phone's ⋯ drawer row **Set** says "Sets" (or
   "Original").
7. Open an armchair session with Quantity empty and take two shots, then set Quantity to 3. Both photos stay in their
   shots with their framing, and the next shots follow the set's order.
8. Move a shot's zoom slider and right away drag its crop: the crop stays where you dropped it.
9. Note the clock time of anything that looks wrong, and bring back that day's log:
   ```
   ~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log
   ```
   Each change of set writes one "template.rule" line, and an action that fails writes none.

## Choices made for you
- The phone still lists its shots in shooting order, as before. Each shot keeps the set's final number. Say "list the
  phone's shots in final order" to change this.
- **Use the Original's order** puts an added shot back where you last placed it while the set followed the Original.
  Say "reset added shots too" to change this.
- **Previous set** / **Next set** stop at the first and last set instead of wrapping around. Say "make the arrows wrap"
  to change this.
- The set bar sits at the top, above the order switch. The open set's name is shown apart from the **Choose set**
  button, with the shot count under the sentence. Say so if you want the name itself to open the list.
- A set's frame, its line and the open row in the list use the app's accent colour. Say "use another colour for sets"
  to change it.
- "Own order" is a small badge beside the order switch, with the reset button next to it. A left-out shot has no drag
  handle.
- The Original's row in the list also says "Used when no set matches".
- An own order is saved as a list of shots, written each time the set is saved. Sets saved earlier as "New rule" now
  read "New set" without any stored data being rewritten.

## Not yet
- Using every form field in a condition, "is any of" for every kind of field, comma decimals, and a message when the
  fields can't be read. These come in the next phase.
- Comparing a shot side by side with another item type's shot (next phase).
- The work-Mac build of this branch is made separately.

## Needs you
Nothing.
