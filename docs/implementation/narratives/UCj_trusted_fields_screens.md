# Phase UCj_trusted_fields_screens: "Doesn't need my approval" switches, and shorter review lists

*(Draft by the planner, 2026-12-16. The reviewer rewrites it from the built result at approval.)*

## What you can do now
- **A switch per field.** In Settings › Research, each field under "Fields research fills" has a switch, **Doesn't need
  my approval**. Beside it is your record, for example "6 of 10 approved unchanged", or "Not checked yet".
- **A switch per text.** Settings › Writer has the same switch, with its record, for the title, description, condition
  report, search title and search description.
- **Shorter review lists.** Values you trust are filled in without waiting for you. They are not on the AI review list
  and not in its badge, the form doesn't jump to AI review for them, and Accept all leaves them alone. The AI review tab
  says, for example, "2 AI values you trust are filled in without waiting for you." A value that disagrees with an
  earlier one is still listed.
- **Counts follow at once.** After you flip a switch, the sessions' "to review" counts and "Next to review" update.

## Try it yourself
1. Start the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-uc-review/apps/desktop
   PSM_DATA_DIR=$HOME/psm-uc-review-dev npm run tauri -- dev
   ```
2. Open Settings › Research. Turn on "Doesn't need my approval" for a field you always accept, such as the country.
3. Open a researched item. That field is filled in but not on the AI review list, and the badge is one lower.
4. Choose Accept all. The trusted field is left as it is.
5. In Settings › Writer, turn the switch on for the title, then write texts. The title doesn't wait for you, unless it
   says "Check:".
6. Turn the switches off. The values wait for review again.

## Choices made for you
- **A switch saves as soon as you flip it**, like the page's other controls. Nothing to change.
- **The switches sit in a list below "Fields research fills"**, one row per chosen field. The field picker itself is
  unchanged. Say "put the switch inside the picker" to change this.

## Not yet
Nothing in this milestone.

## Needs you
Nothing.
