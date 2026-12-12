# Phase MGCa_header_avatar_and_cards: a quiet header, one kind of card (draft, written at planning; the implementer and the reviewer complete it)

## What you can do now
- **The header is quiet.** The "Who's shooting?" text and the tracking pill are gone from both headers. There is one
  round avatar instead, showing the first letter of the photographer who is shooting. It sits at the far right: after
  **New session** on the Sessions page, and after the **⋯** button in a session. It appears once a Manager key is
  stored. If nobody is chosen it shows an empty person mark. Nothing else in the header has moved: the disk warning,
  the camera dot and the buttons are where they were.
- **A small dot shows when something is wrong.** You see it when Manager refuses the tracking, cannot be reached,
  could not be woken, or has refused completions that are now waiting. There is no dot when you turned tracking off
  yourself, while Manager is starting, when you are idle, or when another Mac is tracking.
- **Clicking the avatar opens a small panel.** At the top it says the tracking state in words, the same words the pill
  used, and how many completions are waiting if any are. If the state offers an action (**Continue**, **Track here**,
  **Try again**), that is the first line. Below that comes **Who's shooting?** with your photographers (a check beside
  the current one) and **Nobody**, then **Manager settings**.
- **One kind of card in the New session search.** Manager's pieces look exactly like the shop's and your Mac's: a
  picture (Manager's preview), the SKU in bold, and a line such as `PSMT-01 · Armchair · in Manager`. The category,
  fabric and swatch lines are gone, on the Mac and on the phone.
- **The time tracking switch says what is missing.** Settings → Manager now names exactly what is missing, for example
  **Needs a pause reason**, or **Choose who's shooting in the header** when photographers are listed but none is picked.

## Try it yourself
Only automatic tests have checked this so far, not the running app against Manager.
1. In Terminal, start the local Manager:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-manager
   tools/manager_local/run.sh up
   ```
2. In a second Terminal, start the app on its scratch data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-manager/apps/desktop
   PSM_DATA_DIR=$HOME/psm-manager-dev npm run tauri -- dev
   ```
   Settings → Manager is set up as before: the key, `psm-test` and `psm-test-2`, **Product photos**, Time tracking on.
3. Look at the Sessions page header. There is no "Who's shooting?" text and no tracking pill, only a round avatar with
   a letter at the far right, after **New session**. Open a session: the avatar is after the **⋯** button.
4. Click the avatar. The panel shows who is shooting, with a check beside the name, then **Nobody** and **Manager
   settings**. Pick `psm-test-2`.
5. Open `PSMT-01`'s session, click in the window, then open the avatar. The panel says **Tracking · PSMT-01**.
6. In a third Terminal, run `tools/manager_local/run.sh sleep` and keep working for a minute. Open the avatar: it says
   **Starting Manager…** with the start-up step, then **Tracking · PSMT-01** again.
7. Click **New session** and type `PSMT`. The "In Manager" rows look like the others: a picture, the SKU in bold and
   `… · in Manager`, with no fabric line. Do the same search on the phone: it looks the same there.
8. In the avatar choose **Nobody**, then open Settings → Manager. The note beside Time tracking reads **Choose who's
   shooting in the header**. Pick `psm-test` again in the avatar and the note goes.
9. Turn Time tracking off. The panel says **Time tracking off** and there is no dot. Turn it back on.
10. In Settings → Manager, paste the key `wrong` and open a session. A small dot appears on the avatar and its panel
    says **Time tracking unavailable**. Remove the key: the avatar disappears. Paste the right key back
    (`tools/manager_local/run.sh key` prints it) and open a session. The avatar is back, without a dot.
11. Press Ctrl-C in the first Terminal to stop the local Manager.

## Choices made for you
- In the "Unassigned" session, which has no ⋯ button, the avatar sits after **Assign product**, still at the far right.
- The old pill's **Settings** button and its "Time tracking off" link have become the panel's **Manager settings** line.
- **Continue**, **Track here** and **Try again** are the panel's first line, so the keyboard reaches them like any
  other line.
- **Nobody** is offered only when two or more photographers are listed. With one, that one is the one shooting.
- Waiting completions show only as a count in the panel. Their list stays in Settings → Manager.
- The dot follows your list exactly. "Tracking was stopped in Manager", "Manager is not ready yet" and the tracking
  notes ("no Photography task", "can't tell which item") get no dot, because nothing failed and the panel names them.
  Say "dot for those too" to change that.
- A Manager piece's card is titled by its SKU, or by its article number if it has no SKU. That is the name it gets once
  you pick it.
- The avatar is a reusable part of the Settings kit, so other pages can use it later.

## Not yet
- After a crash, the restarted app still shows "Continued on another device" until you act. The next phase (MGCb)
  fixes this.
- With a single photographer listed you still pick them once in the avatar. MGCb makes them the one shooting
  automatically.
- The Mac still receives the fabric data from Manager and simply ignores it. MGCb stops it there.

## Needs you
Nothing.
