# Phase UCj_trusted_fields_screens: "Doesn't need my approval" switches, and shorter review lists

## What you can do now
Settings › Research now has a list under "Fields research fills": each field you chose has a switch, **Doesn't need
my approval**, and beside it your record, for example "6 of 10 approved unchanged", or "Not checked yet". Settings ›
Writer has the same, in a new group "Texts that need no approval", for the title, description, condition report,
search title and search description. A switch saves as soon as you flip it, and the sessions' "to review" counts and
"Next to review" follow at once. In the item form, values you trust are filled in without waiting for you: they are
not on the AI review list or in its badge, the form doesn't open on AI review for them, and Accept all leaves them
alone. When only trusted values are left, the AI review tab says so, for example "2 AI values you trust are filled in
without waiting for you." A value that disagrees with an earlier one is still listed, trusted or not.

## Try it yourself
1. Start the app on scratch data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-uc-review/apps/desktop
   PSM_DATA_DIR=$HOME/psm-uc-review-dev npm run tauri -- dev
   ```
2. Open Settings › Research. Below "Fields research fills", find the list "Fields that need no approval". Each field
   shows how often you approved its suggestions unchanged. Turn on "Doesn't need my approval" for a field you always
   accept, such as the country. There is no Save button to press.
3. Research an item, or open one already researched. That field is filled in but not on the AI review list, and the
   badge and the session's "to review" count are one lower.
4. Choose Accept all. The trusted field is left as it is.
5. If only trusted values remain, AI review says "All checked ✓" (or "Nothing to confirm") with a line such as
   "1 AI value you trust is filled in without waiting for you."
6. Open Settings › Writer, find "Texts that need no approval", and turn the switch on for the Title. Write texts for an
   item: the title doesn't wait for you, unless it carries a "Check:" note.
7. Turn the switches off. The values wait for review again.

## Choices made for you
- Flipping a switch saves the whole Settings page as it is shown, so any other change you made on that page and had
  not saved yet is saved along with it (and if that other change is refused, the switch flips back with its error).
  Say "save only the switch" to change this.
- In Settings › Research, the switches are in their own list just below "Fields research fills", not inside it. Say
  "put the switches inside the field list" to change this.
- The new words are "Fields that need no approval", "Texts that need no approval", and one help line saying that a
  switched-on field is filled in without waiting and that a value that disagrees with an earlier one is still listed.
  Say which words you prefer to change them.
- While a record is still loading, the space beside the switch is empty instead of saying "loading". Say "show
  loading" to change this.
- A value that comes without the new "waits for review" answer is treated as before: every AI suggestion waits for
  you, so nothing is hidden by mistake. Nothing to change.

## Not yet
- The "6 of 10 approved unchanged" records are read once each time the app starts. If you review more items
  afterwards, Settings keeps showing the earlier numbers until you restart the app. This is noted for the next
  corrections round.
- The phone has no review lists, so nothing changed there.

## Needs you
Nothing.
