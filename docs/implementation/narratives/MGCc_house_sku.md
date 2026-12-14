# Phase MGCc_house_sku: The app can now make a new SKU the way Manager does (draft from planning)

*(Draft written at planning, 2026-12-14. The reviewer rewrites it at approval from what was actually built.)*

## What you can do now
Behind the scenes, the app can now propose a new item's SKU exactly as Manager's own form does: the item type's short
code, the number of the day, then today's date, for example `Ch3-141226` for the third dining chair made today. It uses
a fixed copy of Manager's list of 27 item types. Before proposing a number it checks that neither your shop nor
Manager already uses it, and skips to the next one if they do. If Manager is asleep, unreachable or refuses, the app
simply doesn't ask it this time: the proposal never waits for Manager to wake and never fails because of it. A type
that is not in Manager's list keeps the old proposal from your SKU prefix in Settings, or no proposal if you have none.
The Mac and the phone both get their proposal from this one place.

You will not see a difference on screen yet: the next phase makes the SKU box use it.

## Try it yourself
1. In Terminal, start the app on its scratch data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-sku/apps/desktop
   PSM_DATA_DIR=$HOME/psm-manager-dev npm run tauri -- dev
   ```
   Open **New session**, type a title and choose **Create**. The SKU box behaves exactly as before.
2. In a second Terminal, run the check against the local test Manager:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-sku
   tools/manager_local/run.sh live
   ```
   It ends with "0 failed". The new line about the SKU lookup passes: Manager finds `PSMT-01` whatever the letter
   case, and does not count the shorter `PSMT-0` as taken.

## Choices made for you
- The proposal for a type is asked separately from the shop's type list, so changing the type does not re-read the
  shop's types each time. Say so if you prefer one request.
- Manager is asked "do you have exactly this SKU?", ignoring letter case; that question counts as you using the app,
  but it never wakes a sleeping Manager.
- For each number, the shop is asked first; Manager only when the shop doesn't have it.
- While the app is already waking Manager for something else, the proposal doesn't ask Manager at all.
- If Manager refuses the key during a proposal, time tracking turns off, as it does for any refused key.
- If 50 numbers in a row are taken, the proposal is the first one, and creating it is refused with the usual message.
- A type without a house code gets exactly the old proposal from your SKU prefix, or none.
- "Today" is your Mac's own calendar day.
- Stored SKUs are compared without surrounding spaces, as Manager does.
- The type is matched ignoring letter case, as the book says; Manager's own list matches the exact spelling, which is
  the same for your shop's types.

## Not yet
- The SKU boxes on the Mac and the phone don't use the new proposal yet; that is the next phase.

## Needs you
Nothing.
