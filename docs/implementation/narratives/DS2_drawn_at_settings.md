# Phase DS2_drawn_at_settings: Confirm each view's size in Settings

## What you can do now
Every view in Settings › Dimensions › Views now has a **Drawn at** line under its header, for example "Width × Height".
For a view you have not confirmed yet, the app fills in a suggestion and says "Confirm this view's size". One press on
**Confirm** saves it. Each side can be one measurement or a sum, such as "Width + Extensions" for an extended table.
Once a view is confirmed, changing a side saves by itself, like the rest of the page, and ⌘Z takes it back. In the
list of views on the left, a view that goes to the shop and still needs its size reads "… · Size to confirm". The
drawing's lines never change when you set a size.

## Try it yourself
1. Start the app on scratch data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager/apps/desktop
   PSM_DATA_DIR=$HOME/psm-sheet-dev npm run tauri -- dev
   ```
2. Open Settings › Dimensions and pick a type such as a sideboard. In the views list, views on a shot whose size is not
   confirmed read "… · Size to confirm".
3. Open the front view. Under the header you see **Drawn at: Width × Height** and "Confirm this view's size". Press
   **Confirm**. The sentence goes away, and so does the "Size to confirm" mark in the list.
4. Do the side view (Depth × Height) and the top view (Width × Depth). If a suggestion is wrong, open that side's menu
   and choose the right measurement before you confirm.
5. Open an extending table's extended view. Open the first side's menu and choose **+ Extensions**. It now reads
   "Width + Extensions".
6. Press ⌘Z. The last change goes back.
7. Choose a set in the header's "Set" menu. The row says "Same as the Original". Change a side and it says "Changed in
   this set". **Use the Original's size** takes it back.

## Choices made for you
- Each side has a menu with two parts: "One measurement" replaces the side, and "A sum" ("+ Extensions") adds a
  measurement to the side or takes one out. If you want plain checkboxes instead, say so.
- The "Size to confirm" mark is added as words to the view's line in the list, not as a badge. Say if you want a badge.
- A view counts as going to the shop when it is on a shot and is not a detail view. Only those views get the mark.
- Detail views and views without a shot also show the Drawn at line and "Confirm this view's size". Confirming them is
  optional, and the list never marks them. Say if they should hide the sentence.
- A view whose saved size uses a measurement the type no longer has counts as not confirmed. It shows the suggestion
  and Confirm. The old value is kept until you confirm.
- Words the book does not give were chosen to match the page: "Same as the Original", "Changed in this set", "Use the
  Original's size", "Size to confirm", "One measurement", "A sum", "Choose…". Say which you want reworded.
- In a set, undoing a change made while the view used the Original's size goes back to using the Original's size. It
  does not keep a copy of the Original's size as the set's own.

## Not yet
- The drawings do not use these sizes yet. The one-sheet drawings arrive in later phases.
- The illustrator's cards and their link to Settings come later.
- The app does not require a confirmed size before shooting yet. That comes in a later phase, after you have had the
  chance to confirm your sizes.
- After you press "Use the Original's size" in a set, the page header may still count that view as changed in the set.
  This is a known small issue from the previous phase, and it is in the backlog.

## Needs you
Nothing.
