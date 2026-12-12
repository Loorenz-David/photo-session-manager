# Phase MGCa_header_avatar_and_cards: A quiet header with one avatar, and one kind of card in the search

## What you can do now
The header no longer has the "Who's shooting?" picker or the tracking pill. In their place is one round avatar at the far right showing the first letter of whoever is shooting, or an empty person mark when nobody is chosen. It appears once a Manager key is stored, and it gets a small dot only when something is wrong: Manager refused the tracking, can't be reached, failed to start, or has completions waiting. Click the avatar and a small panel shows the tracking state in words, the one action the state offers (**Continue**, **Track here** or **Try again**), who is shooting, and **Manager settings**. In New session, Manager's pieces now look exactly like shop and Mac results, on the Mac and on the phone: the preview picture, the SKU in bold and a line like `PSMT-01 · Armchair · in Manager`, with no fabric or swatch. In Settings → Manager, the note beside Time tracking now names exactly what is missing.

## Try it yourself
The automated tests pass, but nobody has looked at this in the running app yet, so this is the first real look at sizes and placement.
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
3. Look at the Sessions page header. There is no "Who's shooting?" text and no tracking pill, only a round avatar with a letter at the far right, after **New session**. Open a session: the avatar sits after the **⋯** button. Check that it looks right beside the buttons.
4. Click the avatar. The panel shows **Who's shooting?** with a check beside the current name, then the other photographer, **Nobody** and **Manager settings**. Pick `psm-test-2`. The letter stays (both names start with p); hover over the avatar to see the new name.
5. Open `PSMT-01`'s session, click in the window, then open the avatar. It says **Tracking · PSMT-01**.
6. In a third Terminal, run this and keep working for a minute:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-manager
   tools/manager_local/run.sh sleep
   ```
   Open the avatar: it says **Starting Manager…** with the start-up step, then **Tracking · PSMT-01** again. Check that the long sentence wraps neatly inside the panel.
7. Click **New session** and type `PSMT`. The "In Manager" rows look like the other rows: a picture, the SKU in bold and `PSMT-01 · Armchair · in Manager`, with no fabric line. Try the same search on the phone.
8. In the avatar choose **Nobody**, then open Settings → Manager. The note beside Time tracking reads **Choose who's shooting in the header**. Pick `psm-test` again in the avatar and the note goes away.
9. Turn Time tracking off. The panel says **Time tracking off** and there is no dot. Turn it back on.
10. In Settings → Manager, paste the key `wrong` and open a session. A small red dot appears on the avatar, and its panel says **Time tracking unavailable**. Remove the key: the avatar disappears. Print the right key and paste it back:
    ```
    tools/manager_local/run.sh key
    ```
    Open a session: the avatar is back, without a dot.
11. Press Ctrl-C in the first Terminal to stop the local Manager.

## Choices made for you
- In the "Unassigned" session, which has no ⋯ button, the avatar sits after **Assign product**, still at the far right. Say "put it elsewhere in Unassigned" to change that.
- The old pill's **Settings** button and its "Time tracking off" link are now the panel's **Manager settings** line. Say so if you want them back as separate actions.
- **Continue**, **Track here** and **Try again** are the panel's first line, so the keyboard reaches them like any other line. Opened from the keyboard, the panel starts on that line.
- **Nobody** is offered only when two or more photographers are listed. With none listed, the panel shows only **Manager settings**.
- **Nobody** never shows a check, even when nobody is chosen; the avatar's empty person mark says it instead. Say "check Nobody when nobody is chosen" to change that.
- Waiting completions show only as a count in the panel ("1 completion waiting"); their list stays in Settings → Manager. If the state is idle and some are waiting, the panel shows only that count line.
- The dot follows your list exactly. "Tracking was stopped in Manager", "Manager is not ready yet" and the tracking notes ("no Photography task", "can't tell which item") get no dot, because nothing failed and the panel names them. Say "dot for those too" to change that.
- A Manager piece's card is titled by its SKU (or its article number if it has none), the name it gets once you pick it. So the SKU shows twice on that card, once in bold and once in the line, where a shop result shows its title. Say "use the type as the title" if that reads oddly.
- The avatar is 26 points, in the Settings kit's own colours; the dot uses the app's existing "danger" red, with no new colour. The avatar has no button frame, only a soft ring on hover; its name appears as a tooltip.
- In the panel, the state's words wrap onto a second line instead of being cut off with "…".
- The avatar and the panel's new menu features (checks, headings, a top block) are reusable parts of the Settings kit, so other pages can use them later.
- A shop or Mac result whose SKU is empty used to have its line start with " · ". It now starts with the next part.

## Not yet
- After a crash, the restarted app still shows "Continued on another device" until you act. The next phase fixes this.
- With a single photographer listed, you still have to pick them once in the avatar (until then the switch's note says "Choose who's shooting in the header"). The next phase makes them the one shooting automatically.
- The Mac still receives the fabric data from Manager and ignores it. The next phase stops it there.

## Needs you
Nothing.
