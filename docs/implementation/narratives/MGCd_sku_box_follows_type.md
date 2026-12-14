# Phase MGCd_sku_box_follows_type: New SKUs fill themselves in as Manager makes them, and Manager pieces start on the phone (draft from planning)

*(Draft written at planning, 2026-12-14. The reviewer rewrites it at approval from what was actually built.)*

## What you can do now
When you make a new item, on the Mac or on the phone, the SKU box fills itself with the house SKU for the type you
choose, for example `Ch1-141226` for a dining chair today. Change the type and the SKU changes with it. Type your own
SKU over it and the app leaves yours alone. A piece picked from Manager that already has a SKU keeps it; one without a
SKU gets the house SKU of its type. A type that is not in Manager's list leaves the box empty (or uses your SKU prefix
if you set one), and the box must be filled before you can start.

On the phone, every "In Manager" piece can now be tapped, and "New item" is always there, even without a proposal. The
New item sheet has a SKU box you can edit, which works the same way as the Mac's. Later changes to a SKU still go
through the session's details, as before.

## Try it yourself
1. In Terminal, start the local test Manager:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-sku
   tools/manager_local/run.sh up
   ```
2. In a second Terminal, start the app on its scratch data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-sku/apps/desktop
   PSM_DATA_DIR=$HOME/psm-manager-dev npm run tauri -- dev
   ```
   Leave the SKU prefix in Settings empty, as you have it.
3. Click **New session**, type `oak`, choose **Create "oak"**. The SKU box is empty. Choose the type **Dining Chairs**
   (type it if the shop's list is not there): the box shows `Ch1-` and today's date as six digits.
4. Change the type to **Sofas**: the box shows `Sf1-…`. Change it to a type that is not in Manager's list, such as
   **Chair**: the box empties and **Create session** waits for a SKU.
5. Choose **Dining Chairs** again, then type your own SKU over it, then change the type: your SKU stays.
6. Create the session with the proposed `Ch1-…`. Start another new session with **Dining Chairs**: it proposes `Ch2-…`.
7. Type `PSMT` and pick the "In Manager" card `PSMT-03`: the box shows `PSMT-03` and keeps it when you change the type.
   (The test Manager's five pieces all have a SKU; a piece without one fills the box as in step 3.)
8. On the phone, paired with the dev app, start a new session and type `PSMT`: every "In Manager" card can be tapped,
   and **New item** is there. Tap **New item**: choose **Dining Chairs** and the SKU box shows `Ch…`; type over it and
   changing the type no longer touches it; **Start shooting** uses what the box holds.
9. Press Ctrl-C in the first Terminal to stop the local Manager.

## Choices made for you
- The box asks again once the type has stopped changing for a quarter of a second, and only the answer for the type
  you chose last is used.
- Once you type in the box (clearing it too), it stops following the type until you open the dialog or sheet again,
  or pick another start (a Manager card, Create, New item).
- If the proposal cannot be read, the box keeps what it shows and no message appears.
- On the phone, if the Mac cannot give the New item details, the sheet still opens with an empty SKU box and a typed
  type.

## Not yet
- Nothing left from this correction.

## Needs you
Nothing.
