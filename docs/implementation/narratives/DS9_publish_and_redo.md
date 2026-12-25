# Phase DS9_publish_and_redo: Publishing always sends the present drawings, and published products can move to the new look

## What you can do now
When you change a measurement and press Publish at once, the shop gets drawings with the new number. The app makes the drawings again
before it asks you to confirm, at no cost. Detail views stay in the app: they are not sent, and they are not counted as "not ready". A
drawing that cannot be brought up to date is held back, and the confirmation counts it.

Products you published before the new look keep their old drawings when you change only a price. If you change one of their
measurements, all their drawings move to the new look together before they are sent.

The work behind "Redo published drawings" is also finished. It moves every published product to the new look, keeps your approvals, and lists the
ones that need something from you. Its button comes with the next phase. It sends nothing to the shop: you publish when you want to.

## Try it yourself
1. Open the app on your scratch data, connected to the **test store**:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager/apps/desktop
   PSM_DATA_DIR=$HOME/psm-sheet-dev npm run tauri -- dev
   ```
2. Open an unpublished product with a front and a side drawing, with both views' sizes confirmed in Settings › Views.
3. Change the height in the product form and press Publish at once. Confirm.
4. Open the product in the test store: the drawings show the new height.
5. Open one of these pictures on a coloured background. The colour should show through around the piece. This has never been tried
   with the real shop, so please tell us what you see.
6. Clear the depth and press Publish again. The confirmation says that one drawing is not ready; the others are sent.

None of these steps uses the paid drawing service. Only a new drawing does.

## Choices made for you
- If a view of an unpublished product has a new line that only the drawing service can place, the publish does not wait for it: that drawing is
  held back and the others are sent. Say so if publishing should wait instead.
- If you add such a line in Settings after a product was published on the new look, the app does not pay to place it. The drawing then asks you to
  place the point and is left out of the next publish until you do. Say so if the drawing already in the shop should stay there meanwhile.
- A drawing that only needs points does not by itself move an old published product to the new look. Say so if it should.
- Redo leaves a product alone when one of its drawings would drop out of the shop, and says what that view needs. This includes a view that has no
  shot of its own. Say so if you would rather redo the others anyway.
- If a product keeps changing while its drawings are being made, the publish stops with an error, and Redo lists it as "Could not be redone".
- If a first publish fails and a drawing changes before you retry, the retry sends the drawing you confirmed, and the product says it
  changed after publishing. Say so if a retry should send the newest drawing.

## Not yet
- There is no button for Redo published drawings yet, and no list on screen. The next phase adds them.
- Opening the publish confirmation already brings the drawings up to date, even if you then cancel.
- If you settle a conflict with a new value after confirming, that publish still sends the old drawing. The product then says it changed, and the
  next publish corrects it.
- In rare cases an old drawing file stays on the disk after a failed publish. It takes a little space and does no harm.
- That the shop keeps the transparent background has not been tried yet (step 5).
- Do not install this on the work Mac yet: wait until the sheet phases are finished, and confirm the views' sizes first.

## Needs you
Nothing
