# Phase MG8_search_and_correction_screens: Find pieces in Manager when you start a session, and correct a wrong time

## What you can do now
In New session, once you have typed three characters, a group **In Manager** lists Manager's pieces in Manager's own
order. Each shows its SKU, article number, category, upholstery with a small swatch, and the preview photo. Pick one:
the new item form opens already filled in (SKU, the article number as its barcode, the item type when the shop has a
type of that name). Confirm, and the session opens with the item linked to Manager. A piece that is already on this Mac
or in the shop is shown once, on its usual row, which ends with **· in Manager**. Picking that row opens it as before
and adds the Manager link. The paired phone's start list has the same group and works the same way. A session's ⋯ menu
offers **Time on this item was wrong…** when time tracking is set up and Manager has reported photography for that
piece to this Mac. Settings → Manager lists completions Manager
refused, and Health calls them **Manager completions**.

## Try it yourself
You need the local Manager and the scratch data, as for the earlier Manager try-outs. These steps were not tried by
hand during the build (the automated tests pass), so this is the first real look.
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
3. Click New session and type `PS`: nothing from Manager. Type one more letter (`PSM`): a group **In Manager** lists
   `PSMT-01`…`PSMT-05` with their article numbers. `PSMT-01` shows **Armchair** and its upholstery.
4. Pick `PSMT-03`. The form shows SKU `PSMT-03` and the line "Barcode PSMA-03 · from Manager". Choose a type if none is
   filled in, click **Create session** and shoot a frame.
5. Make a local item `PSMT-02` the usual way first. Then open New session again and type `PSMT-02`: the Mac row ends
   with **· in Manager**, and the In Manager group does not list it a second time.
6. Track some time on `PSMT-01` (open its session for a while with a photographer chosen), then open the session's ⋯
   menu: **Time on this item was wrong…** → **Mark time as wrong**. The dialog says **Manager will use the typical
   time**. Check it in the first Terminal's window:
   ```
   tools/manager_local/run.sh read PSMT-01
   ```
   On a piece Manager has not yet reported any photography for to this Mac (`PSMT-05` before you track it), the menu
   entry is not there.
7. On the paired phone, start a session and type `PSM`: the same **In Manager** group. Tap `PSMT-04`, then **Start
   shooting**: the session opens on the phone and the Mac.
8. In Settings → Manager, replace the key with `wrong`, then publish something. Settings → Manager shows **Completions
   waiting**, and Health shows **Manager completions**. Paste the right key back and save (this prints it):
   ```
   tools/manager_local/run.sh key
   ```
   The list empties.
9. Press Ctrl-C in the first Terminal to stop the local Manager.

## Choices made for you
- **A piece made from Manager is named by its SKU**, not by what you typed in the search box (Manager gives no title).
  Say "use the typed text as the title" to change it.
- **The article number is shown in the new item form, not editable.** It becomes the item's barcode. Say "let me edit
  the barcode there" to change it.
- **Manager's pieces appear only after the app has checked which of them are already rows of the Mac or the shop,** so
  a piece never shows twice, even for a moment. If that check fails, every piece is listed with no marks. When every
  piece found is already a row, the group does not show. Nothing to decide.
- **If the app cannot ask for the search at all, the group simply does not show,** as when Manager is off. Nothing to
  decide.
- **A piece without a SKU in Manager gets the next SKU the Mac proposes,** and is listed by its article number. On
  the phone it can be tapped only once the Mac has proposed that SKU. Nothing to decide.
- **The correction entry is checked each time you open the ⋯ menu,** not for every session in the list. Nothing to
  decide.
- **The correction dialog names the session's SKU** by reading the same summary the Delete dialog uses. Until it has
  it, the sentence says "this item". Nothing to decide.
- **Right after you press Mark time as wrong the dialog says "Sending…",** and then it has one button, **Close**.
  Closing it while Manager is still starting stops the wait. Say "word it differently" to change the text.
- **Waiting completions are listed without a count,** and a reason the app does not know is shown as Manager's own
  code. Nothing to decide.
- **On the phone, a failed Manager search shows nothing and no warning.** "Nothing found" is not shown while Manager has
  pieces. Nothing to decide.

## Not yet
- No line in the session header says what Manager will do with a piece (it was "only if cheap").
- The waiting completions on Settings → Manager are listed but cannot be clicked for details. They look clickable but
  do nothing, which is noted for a later pass.
- The full scripted check against the local Manager, with its readback, comes in the next phase.

## Needs you
Nothing.
