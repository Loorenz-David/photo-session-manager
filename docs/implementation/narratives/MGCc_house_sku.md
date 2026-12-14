# Phase MGCc_house_sku: The app can now make a new SKU the way Manager does

## What you can do now
Behind the scenes, the app can now propose a new item's SKU the way Manager's own form does. The SKU is the item type's short code, then the next number for that day, then today's date. For example, `Ch3-141226` is the third dining chair made on 14 December 2026. The short codes come from a fixed copy of Manager's list of 27 item types. Before it proposes a number, the app checks that neither your shop nor Manager already uses it, and skips to the next number if one does. If Manager is asleep, being woken, unreachable or refusing, the app does not ask it for that proposal: it never waits for Manager to wake and never fails because of it. A type that is not in the list keeps the old proposal made from the SKU prefix in Settings, or gets no proposal if you have no prefix. The Mac and the phone both get their proposal from this one place.

You will not see any difference on screen yet. The next phase makes the SKU boxes use it.

## Try it yourself
1. In Terminal, start the app on its scratch data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-sku/apps/desktop
   PSM_DATA_DIR=$HOME/psm-manager-dev npm run tauri -- dev
   ```
   Open **New session**, type a title and choose **Create**. The SKU box behaves exactly as before: it shows the proposal from your SKU prefix, or stays empty.
2. Quit the app. In Terminal, run the check against the local test Manager:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-sku
   tools/manager_local/run.sh live
   ```
   It ends with "32 passed, 0 failed". The new line about the SKU lookup passes: Manager finds `PSMT-01` whatever the letter case, and does not count the shorter `PSMT-0` as taken.

## Choices made for you
- The proposal for a type is its own request, separate from the shop's list of types, so changing the type does not read the shop's types again each time. Say so if you prefer one request.
- Manager is asked "do you have exactly this SKU?", ignoring letter case. The question is sent as one you made in the app, and it never wakes a sleeping Manager.
- For each number, the shop is asked first, and Manager only when the shop doesn't have it.
- While the app is already waking Manager for something else, the proposal doesn't ask Manager at all.
- If Manager refuses the key during a proposal, time tracking turns off, as it does for any refused key.
- If 50 numbers in a row are taken, the proposal is the first of them, and creating it is refused with the usual message.
- A type without a short code gets exactly the old proposal from your SKU prefix, or none.
- "Today" is your Mac's own calendar day, so just after midnight the date in the SKU changes.
- Saved SKUs are compared with any surrounding spaces ignored, as Manager does.
- The type is matched ignoring letter case. Manager's own list needs the exact spelling, but your shop's types are spelled exactly like Manager's, so both give the same code.

## Not yet
- The SKU boxes on the Mac and the phone don't use the new proposal yet. That comes in the next phase.
- If Manager hangs without answering (rather than saying it is asleep), each proposal waits up to 15 seconds before going ahead without it. Once the box follows the type, you might notice this as a slow-to-fill SKU box. It is written down to check when you try the next phase.

## Needs you
Nothing.
