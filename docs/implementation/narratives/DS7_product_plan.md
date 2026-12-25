# Phase DS7_product_plan: One product's drawings share one scale and change together

## What you can do now
All dimension drawings of a product now belong together. Each is a square picture of 1600 × 1600 with a transparent background. The front and the
side stand on the same floor line, a top view lies in the middle, and 10 cm is the same length on each of them. An extended table has a
scale of its own. When you change a measurement, every drawing that shows it or is sized by it is made again, all at the same moment, and
the others are left alone. Your approval stays and nothing is paid.

Sessions you have not published move to the new look by themselves the first time the app starts. Published sessions stay exactly as they are until you
change something in them yourself.

## Try it yourself
1. Open the app on your scratch data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager/apps/desktop
   PSM_DATA_DIR=$HOME/psm-sheet-dev npm run tauri -- dev
   ```
2. Open an unpublished sideboard that already has a front and a side drawing, with both views' sizes confirmed in Settings › Views. Give the
   app some seconds: this development version needs about 4 seconds for each old session, once.
3. Compare the two cards: the piece has the same height on both and stands on the same line.
4. Approve both, then change the depth in the product form. The side drawing changes; the front does not.
5. Change the width. All drawings of the product change together, and they are still approved.
6. Open a published session. Its drawings look as before. Change its width: all its drawings move to the new look together, and the session says it changed
   after publishing.

None of these steps uses the paid drawing service. Only a new drawing does.

## Choices made for you
- If you place points or frame a drawing while another drawing of the product is being made, or during a publish, your change is kept, the old picture stays,
  and the new one appears when that work ends. Say so if you would rather have the action refused.
- If a drawing's file on disk cannot be read, that drawing stays as it is and the others go on. Say so if you want to be told on the card.
- A drawing with more lines than the sheet can hold says "Too many lines to fit the sheet". It is not sent, and it does not make the others smaller. Say so if
  you want other words.
- If you remove a drawing that forced the others to be smaller, the others grow back by themselves. Say so if they should keep their size.

## Not yet
- Place points, the large view and "As published" still show the old look; the next phase changes them. The Exported shape setting is still there but no longer
  changes any drawing.
- Publishing does not yet wait for a drawing that is still to be made again. If you publish at that moment, the old picture can be sent.
- If a requested redraw is waiting for a missing measurement, the product's other drawings also wait. Fill in the measurement or cancel the
  redraw.
- There is no button yet to bring published products to the new look.
- That the shop keeps the transparent background has not been tried yet.
- Do not install this on the work Mac yet: wait until the sheet phases are finished, and confirm the views' sizes first.

## Needs you
Nothing
