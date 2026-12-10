# Phase VA3b_views_by_hand: The Views page — draw a view's lines on its example drawing, by hand

## What you can do now
Settings → Dimensions now opens each view on its own page. The middle shows the view's example drawing: a black-and-white
drawing of the piece in the house style, made from the shot's example photo (about 3¢), or reused for free from a recent
piece. Drag across the drawing where a measurement belongs: the ends jump to the piece's edges (hold ⌥ to stop that).
Choose what the line measures in the round Assistant's card at the bottom right, or choose a measurement first with
"+ Add line" so the next line is ready at once. The card also sets Across or Outside, the side, the distance and where
the number sits. ⌫ deletes the selected line, ⌘Z takes back the last change, and everything saves by itself. "As
published" shows the drawing as it will go to the shop, with your latest piece's numbers, and "Shot" shows the photo
instead. The old Dimensions editor is gone; your existing views open here with their lines.

## Try it yourself
On the work Mac, with its real data. **This costs money:** each example drawing the app makes is about 3¢ (two or three
here, about 10¢ in all). Nobody has opened this page in a real window yet, only in the automatic tests.
1. Build and open the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   tools/release/release.sh --sdk <Sony SDK folder>
   ```
2. Settings → Dimensions → Tables. The views are listed in the left column, each with its shot ("Shot 1 · Front"),
   "Detail of …" or "No shot". Click one. If it has no example drawing yet you see the shot's photo with "Make the
   example drawing (about 3¢)" and "Use a drawing from a recent piece". Use a recent piece's drawing (free): the
   lines appear on it. A line the drawing cannot place says "Place it on the drawing"; click it and drag across the
   drawing to place it.
3. "+ New view": the shots are shown by their photos. Pick one, type a name, click "Create view" (about 3¢): the page
   says "Making the example drawing…", then shows the drawing. If a recent piece already has a drawing of that shot,
   the dialog offers it for free instead.
4. Drag across the legs: the ends jump to the legs' outer edges (hold ⌥ while you let go to stop that). The new line
   says "Pick measurement". Click it, and in the card choose Leg gap under "Measures": it is confirmed. Then
   "+ Add line" › Depth and draw: it is confirmed at once. Press Esc before drawing to cancel an armed measurement.
5. Select a line: the card opens on the right. Switch "Drawn" between Across and Outside, open "Fine placement" and
   move Distance, choose Number "Above". Press ⌘Z after each: it is taken back, and the header says "Undone".
6. Turn on "As published": the drawing as the shop will get it, with the numbers of your latest table (the
   measurement's name where no table has a value yet). Turn it off again.
7. Click "Shot": the black-and-white photo. Click "Drawing" to go back.
8. On a type whose template has sets, choose a set in "Set" at the top. A banner counts this view's differences from
   the Original. Delete a line (it says "Leave out of this set"), then bring it back with "↺".
9. Make the window as small as it goes: the whole drawing stays visible and nothing is cut off at the right. Check
   that the lines sit exactly on the drawing after resizing, that a drag ends where your pointer is, and that the
   Assistant's card does not hide the last line in the list.

## Choices made for you
- When a recent piece has a drawing of the chosen shot, New view offers it as a small list ("Make a new one (about
  3¢)" or "Use the drawing of TB-104 (free)"), with making a new one chosen by default. Say "use the free drawing by
  default" to change it.
- On the page each line is drawn as a plain line between its two ends; the gap beside the piece, the extension lines
  and the numbers are shown only with "As published". Say "draw the lines as published while I edit" to change it.
- ⌘Z also takes back moving a view earlier or later and changes to a line that has no measurement yet. Removing the
  kept drawing, removing a view and leaving a view out of a set cannot be taken back (the undo history is emptied, as
  for a paid drawing). Say which of these you want to work differently.
- In a set, "⋯" offers "Leave out of this set", "Use the Original's shot" (when the set changed the shot) and "Bring
  back <view>" for each view the set leaves out. Only a view the set itself added can be renamed there. Nothing to
  change here unless you want renaming in a set.
- "Between" in the card describes the two ends in words when it has them (for example "The outer edges of the piece"),
  else "The two dots on the drawing". Fine placement appears only for a confirmed line, and Across / Outside is fixed
  for outer-edge and one-per-part lines (their kind decides it). Say "let me draw outer edges across" to change it.
- A confirmed line the drawing cannot place must be placed first (select it and drag) before you can change what it
  measures; the page says so. Nothing to change here.
- While "As published" is on, the picture is made again when you change a line from the card, and it turns off when
  you change the shot. The card and ⌫ still work while it is on. Say "no editing while As published is on" to change
  it.
- When a line goes Outside it keeps its row beside the piece if that row is free, otherwise it takes the first free
  row; changing the side does the same. Moving a line up or down (↑/↓) swaps two rows in one step. Nothing to change
  here.
- If a redraw is refused before it starts (no OpenAI key, the day's limit, offline), the drawing you had stays and the
  reason is shown above the page. Nothing to change here.
- Texts the design did not give were written plainly, for example "Every measurement is on this view.", "No recent piece
  has a drawing from this shot yet.", "Remove Front?" / "Its drawings on pieces go too." and "No view yet. A view is one
  drawing of the piece, made from one shot of the template." Say which words you want changed.
- In a set, the left column lists the set's views, but the Measurements count stays the Original's. Say "count the
  set's measurements" to change it.
- If you switch item type while a change is still being saved, that change is not made and the header says "Not
  saved". Say "tell me which change was dropped" if you want a clearer message.

## Not yet
- The setup assistant that works out what a drawn line measures, its proposals, questions and "?" badges come next.
  Until then every line you draw waits for you to pick its measurement.
- "Try on recent pieces" comes after that.
- A one-per-part line (like Extensions) from before cannot yet be drawn on the example from its rule; it says "Place it
  on the drawing" until you place it by hand.
- The page has not been opened in a real window: layout at the smallest size, dragging with a real pointer and a real
  paid drawing are only checked by your try-out above.

## Needs you
Nothing.
