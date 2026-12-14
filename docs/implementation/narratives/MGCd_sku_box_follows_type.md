# Phase MGCd_sku_box_follows_type: New SKUs fill themselves in as Manager makes them, and Manager pieces start on the phone

## What you can do now
When you make a new item on the Mac or the phone, the SKU box fills in with the house SKU for the type you choose. For
example, a dining chair made today gets `Ch1-141226`. Change the type and the SKU changes with it. If you type your own
SKU over it, or clear the box, the app leaves it alone. A piece picked from Manager that already has a SKU keeps it. A
piece without a SKU gets the house SKU for its type. If a type is not in Manager's list, the box stays empty (or uses
your SKU prefix, if you set one), and you have to fill it in before you can start.

On the phone, you can now tap every "In Manager" piece, and "New item" is always there, with or without a proposed SKU.
The New item sheet has a SKU box you can edit, and it works the same way as the Mac's. You still change a SKU later in
the session's details, as before.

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
   Check that Settings → Manager holds the local key. Leave the SKU prefix in Settings empty, as you have it.
3. Click **New session**, type `oak` and choose **Create "oak"**. The SKU box is empty because no type is chosen yet.
   Choose the type **Dining Chairs** (type it if the shop's list does not appear). About a quarter of a second later,
   the box shows `Ch1-` followed by today's date as six digits.
4. Change the type to **Sofas** and the box shows `Sf1-…`. Change it to a type that is not in Manager's list, such as
   **Chair**. The box empties and **Create session** stays greyed until you type a SKU.
5. Choose **Dining Chairs** again, type your own SKU over the proposal, then change the type. Your SKU stays.
6. Put the proposed `Ch1-…` back (close and reopen the dialog if you need to), then create the session. Start another
   new session with **Dining Chairs**: it proposes `Ch2-…`.
7. Type `PSMT` and pick the "In Manager" card `PSMT-03`. The box shows `PSMT-03` and keeps it when you change the type.
   All five test pieces in the local Manager have a SKU. A piece without one fills the box as in step 3.
8. On the phone, paired with the dev app: start a new session and type `PSMT`. You can tap every "In Manager" card, and
   **New item** is there. Tap **New item** and choose **Dining Chairs**: the SKU box shows `Ch…`. Type over it, and
   changing the type no longer touches it. **Start shooting** uses whatever the box holds, with spaces at either end
   removed.
9. Press Ctrl-C in the first Terminal to stop the local Manager.

## Choices made for you
- The box asks for a new SKU once the type has stopped changing for a quarter of a second, and it uses only the answer
  for the type you chose last. Say so if you want it faster or slower.
- Once you type in the box, or clear it, it stops following the type. It starts again when you reopen the dialog or
  sheet, or pick another start (a Manager card, Create, New item). Say so if clearing the box should start the
  following again.
- If the SKU proposal can't be read, the box keeps what it shows and no message appears.
- On the phone, if the Mac can't send the New item details, the sheet still opens, with an empty SKU box and a text
  field for the type.
- On the Mac, a newly reopened dialog waits until the type has stood still before asking, so a type left over from the
  last session is never used.
- When you pick a Manager card without a SKU, the box keeps showing what it had until the house SKU for the card's type
  arrives, a fraction of a second later. It is not emptied in between. Say so if you would rather it empty first.
- On the phone, nothing is asked while the type is empty. If the type is typed by hand (because the shop's types
  could not be read), it is asked the same way, once it stands still.
- On the phone, an answer from the Mac that doesn't look like a SKU is ignored, the same as a failed one.
- On the phone, an answer for a type you have already changed away from is simply ignored when it arrives.

## Not yet
- If Manager accepts the connection but never answers (rather than saying it is asleep), each SKU proposal can take up
  to 15 seconds. Because the box now follows the type, you would see this as a box that is slow to fill after a type
  change. You can still type a SKU at any time. Tell us if you notice it while trying this out.
- When the Mac's New session dialog reopens, it sends one extra SKU request for the previous session's type in the
  background. The answer is ignored and the box is always right. It is noted for cleanup later.

## Needs you
Nothing.
