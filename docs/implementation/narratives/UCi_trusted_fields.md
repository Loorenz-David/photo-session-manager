# Phase UCi_trusted_fields: Fields and texts that don't need your approval (behind the scenes)

## What you can do now
You can mark a field research fills, or one of the writer's texts, as "doesn't need my approval". There is no switch
for it on screen yet: for now you add it by hand to the settings file. A trusted field's AI value still shows as an AI
suggestion, but it no longer counts as "to review" in the research status or the sessions list. Accept all leaves it
alone, and publishing sends it to the shop even at low confidence. A conflict (an AI value that would replace a value
the shop or a default gave) is always listed, trusted or not. A writer text that still carries a "Check:" note is
listed too. A trusted title becomes the item's title when you confirm a publish, as long as it doesn't replace a title
that was already there. Each field also gets a record, "a of n approved unchanged" over its last 100 checks, ready for
the settings screens that come next.

## Try it yourself
1. Quit the app if it is running. Open the scratch settings file and, inside the `"research"` block, add
   `"trusted_keys": ["<key>"]`, where `<key>` is one of the keys already listed in `"fill_keys"` in the same block (for
   example the country field):
   ```
   open -e $HOME/psm-uc-review-dev/settings.json
   ```
2. Start the app on scratch data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-uc-review/apps/desktop
   PSM_DATA_DIR=$HOME/psm-uc-review-dev npm run tauri -- dev
   ```
3. Research an item. In the sessions list and the research status, the "to review" count is one lower for that field.
   The field still shows its AI value with its popover. (The form's own AI review list still lists it until the next
   phase.)
4. Publish the item. The AI popover no longer counts that field as held back, and the shop gets its value, even at low
   confidence.
5. Optional: quit, add `"trusted_keys": ["product.title"]` inside the `"writer"` block, start again, and publish a new
   item whose title the writer suggested at medium or high confidence. After Confirm, the suggested title is the
   item's title and the shop's.
6. Remove the keys again and restart: the fields wait for your review as before.

## Choices made for you
- Trust is always read fresh from your settings, never stored with a research run, so switching it off lists the
  suggestions again at once. Nothing to change.
- A value shown without its field's definition is always treated as waiting for review, so nothing is ever hidden by
  mistake. Nothing to change.
- A trusted title is also accepted when you publish details only, and the item's title is only rewritten when it
  differs. Say "only accept a trusted title on a full publish" to change this.
- A trusted title accepted at Confirm adds no undo step and stays accepted even if the publish then fails; you can
  still edit the title by hand. Say "make the accepted title undoable" to change this.
- "Reset research settings to defaults" also clears your trusted fields. Say "keep my trusted fields when I reset" to
  change this.
- Research fields can only be trusted while research fills them; a field you stop filling keeps its mark but it has
  no effect. Writer trust only accepts the writer's five texts, and saving anything else is refused. Nothing to change.
- A trusted title that would replace an existing title (a conflict) stays a suggestion and does not hold the publish;
  your current title is sent, as before. Say "hold the publish while a title conflict is open" to change this.
- In tests, "a later research run" was checked through the single path every run writes through, not a full run.
  Nothing to change.

## Not yet
- The switches in Settings › Research and Settings › Writer, with each field's record beside them.
- The form's AI review tab, badge, Accept all list and the Research panel switching to the same rule (they still list
  trusted fields until then).

## Needs you
Nothing.
