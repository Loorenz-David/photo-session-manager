# Phase DS10_illustrator_screens: Each waiting drawing says why, and published drawings can be redone with one button

## What you can do now
A drawing that cannot be made yet says why on its card: its view is not set up, its shot is missing, a measurement is missing, or it has
too many lines for the sheet. When the view is not set up, the sentence is a link that takes you to that view in Settings. A
waiting drawing is not counted as "to check", and it offers no Draw, Redraw or Approve.

Settings › Illustrator has a new button, **Redo published drawings**. It moves the drawings of published products to the new look, at
no AI cost, and keeps your approvals. It shows how far it is, and then lists the products that need something from you. Click one to open it.
Nothing goes to the shop until you publish the product again.

The Exported shape setting is gone, because every drawing is now the same square sheet.

## Try it yourself
1. Open the app on your scratch data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager/apps/desktop
   PSM_DATA_DIR=$HOME/psm-sheet-dev npm run tauri -- dev
   ```
2. Open a session with a view whose size is not confirmed. Its card says "Set up this view in Settings › Views".
3. Click that sentence. Settings opens on the view. Confirm its size and go back: the card no longer asks you to set it up. If the view has
   never been drawn and its photo and measurements are there, the app may now draw it by itself, which costs money.
4. In a session with finished drawings, clear the depth. The card of the view that uses it says "Waiting for measurements: Depth". Type the
   depth again and the drawing comes back.
5. Open Settings › Illustrator. Exported shape is gone. At the bottom, press **Redo published drawings** and read the result.
6. If products are listed, click one: its session opens. A product that was redone says that it changed after publishing.

Neither the implementer nor the reviewer opened the app for this phase, so please also look at how the link and the list appear.

## Choices made for you
- "Use another shot" is hidden while a view is not set up or misses a measurement, because the app would refuse it. Say so if you want to
  choose the shot in advance.
- If the app cannot find out which set a view belongs to, the link opens the view in the Original. Say so if you would rather see an error.
- A product opened from the Redo list opens as a normal session, without a button back to Settings. Say so if you want one.
- The Redo list stays until you press the button again or restart the app. Say so if it should be kept longer.
- If there is nothing to redo, it says "0 redone, 0 need attention". Say so if you prefer other words.
- The heading "Published drawings", its short explanation and "Looking…" are our words. Tell us if you want different ones.

## Not yet
- If a view is fine in the Original and only the set in use stops it from being sized, the link opens the Original, where nothing looks wrong.
  Choose the set at the top of that page to see what is missing.
- The link takes a moment to find the view, and the card shows nothing while it looks.
- That the shop keeps the transparent background has still not been tried.
- Before this is installed on the work Mac, confirm the sizes of your views in Settings › Views. Otherwise drawings will wait.

## Needs you
Nothing
