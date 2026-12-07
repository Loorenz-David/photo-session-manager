# Phase CR8_property_rules: shooting templates that adapt to an item's properties (the engine, before its editor)

## What you can do now
The app now understands **property rules** on a shooting template. Example: "for tables with 2 extensions, add a top
view and zoom the side shot to 10 %". A rule only stores what it changes. Shots it doesn't touch keep following the
template, including later edits. When several rules match, the one with the most conditions wins. On a tie, the rule
higher in the list wins. An item that matches no rule, or whose property is empty, gets the plain template exactly as
before. Everything that reads a session's template uses the chosen rule's shots: the Mac's containers, placement,
framing presets, the current shot, Next, Back to template, Shift the rest back, and the phone's shots. If you change a
property while the session is open, the next shots follow the new rule. Photos already taken keep their shot and their
framing.

There is **no screen to make rules yet**; that comes with the next phase. So today you can see that nothing changed for
your templates, plus two new labels: the Template window says "<type> template (no rule applies)", and the phone's ⋯
drawer has a "Template" row.

## Try it yourself
1. Start the app from this branch on the work Mac:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-corrections/apps/desktop
   npm run tauri -- dev
   ```
2. Open a session for an item whose type has a shooting template. The containers and the phone's shots are as before.
3. Open the Template window on the Mac. Under the description it now says, for example, "Table template (no rule
   applies)".
4. On the phone, open the ⋯ drawer. After "Angle" there is a new row "Template" reading, for example, "Table template".
   A session without a template has no such row.
5. Shoot a few shots. They fill the containers as before, with the same framing.
6. Change a field of the item in its form while the session is open. Nothing moves, and the phone stays on the same
   shots (both the Mac and the phone refresh once).
7. Note the clock time of anything that looks wrong, and bring back that day's log:
   ```
   ~/Library/Application Support/com.loorenz.sessionmanager/logs/psm.<date>.log
   ```
   A "template.rule" line only appears once rules exist and one starts or stops applying to a session.

## Choices made for you
- A property that isn't in the item type's form anymore, or whose kind changed, counts as "can't tell", so the rule
  doesn't apply. Say "treat a missing field as …" to change this.
- An AI suggestion you haven't accepted, or a value the app marked invalid, counts as empty. A rule applies only after
  you accept or fix the value. Say "let suggestions count" to change this.
- If a new rule leaves out a shot that already has a photo, the photo stays in Main after the shots and is marked as
  differing. It moves only when you press Back to template, and with the shot left out it then goes to Condition. Say
  "move it to Condition right away" to change this.
- If the rule changes back, a photo moved that way stays where it is until Back to template.
- If your shop removes an option a rule uses (say "Oval"), the rule keeps it and the editor will show it as no longer an
  option. Saving that rule again keeps it, but you can't add new unknown options. Say "drop removed options" to change
  this.
- If a measurement field has no unit list, a rule may use any unit. If it has a list, the unit must be on it.
- A rule's automatic name puts the unit after the numbers, for example "Width 100–120 cm".
- The phone's "Template" row sits after "Angle". The Mac's rule line sits under the window's description.
- Changing a property refreshes the Mac and the phone once, so the new rule shows straight away. Undo and redo of that
  change refresh them too.

## Not yet
- The screen to create and edit rules (Settings → Shooting templates), and choosing properties when you create a
  session. Both come in the next phase, together with the full try-out of rules.
- Rules shared between item types, rules on anything other than the item's own properties, and several rules at once
  are not planned.
- If you undo a step recorded before the rule changed, the photo goes back to its old shot number, which may now belong
  to a different shot. It's rare and visible, the same as editing a template mid-session today.

## Needs you
Nothing.
