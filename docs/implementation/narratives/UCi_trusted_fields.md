# Phase UCi_trusted_fields: Fields you trust stop waiting for your approval (behind the scenes)

*(Draft by the planner, 2026-12-16. The reviewer rewrites it from the built result at approval.)*

## What you can do now
This step builds the engine behind the trust switches. The switches themselves come in the next step.
- **One rule for "waits for review".** A field you trust no longer waits for your approval, at any confidence. It is
  not counted in "to review", and Accept all leaves it alone. Two exceptions are always listed: a value that disagrees
  with an earlier one, and a text the writer marked "Check:".
- **Trusted values are published.** When you publish, a trusted value goes to the shop even at low confidence. A
  trusted title is accepted when you confirm the publish, and the item's title follows it. A trusted value that
  disagrees with an earlier one is still held for you.
- **A record per field.** The app counts how often you approved each field's suggestion unchanged, over your last 100
  checks. The switches will show it.
- **A later research run can still improve a trusted value.**

## Try it yourself
There is nothing new on screen yet. To try the engine early:
1. Quit the app. Open `$HOME/psm-uc-review-dev/settings.json` and add `"trusted_keys": ["<a field research fills>"]`
   inside `research`. Then start the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-uc-review/apps/desktop
   PSM_DATA_DIR=$HOME/psm-uc-review-dev npm run tauri -- dev
   ```
2. Research an item. The "to review" count is one lower for that field.
3. Publish. The AI popover no longer holds that field back.

## Choices made for you
- **The record counts your last 100 checks of that field**, over all items. "Looks right" counts as approved
  unchanged. An edit, Clear or Keep previous counts as checked but not approved. A trusted acceptance at publish is not
  counted. Say "count the last 50" (or another number) to change this.
- **A field you trust but later stop letting research fill keeps its trust,** with no effect until research fills it
  again. Nothing to change.
- **Writer trust works only for the writer's five texts.** Nothing to change.

## Not yet
- **The switches and records on screen, and the form's lists,** come in UCj.

## Needs you
Nothing.
