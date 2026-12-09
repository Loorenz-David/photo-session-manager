# Phase VA3b_views_by_hand: The Views page: draw the lines on the example drawing

> Draft written at planning (2026-12-09) from `plans/VA3b_views_by_hand.md`. The reviewer replaces it at approval with
> what was actually built.

## What you can do now
Each view has its own page. The view's example drawing fills the middle, made from its shot's photo in the house style.
You drag across it where a measurement belongs; the ends jump to the piece's edges (hold ⌥ to stop that). You pick what
the line measures in the round Assistant's card, or arm a measurement first with "+ Add line". The card sets Across or
Outside, side, distance and where the number sits; ⌫ deletes; ⌘Z undoes. "As published" shows the drawing as it will
go to the shop, with your latest piece's numbers. "Shot" shows the photo instead. New views are made from a grid of shot
photos. Sets work on the same page. The old Dimensions editor is gone; your views open here with their lines.

## Try it yourself
On the work Mac, with its real data. **Paid:** each example drawing is about 3¢ (about 10¢ in all here).
1. Build and open the app (`tools/release/release.sh --sdk <Sony SDK folder>`).
2. Settings → Dimensions → Tables: open an existing view. It shows the shot's photo with "Make the example drawing
   (about 3¢)" and "Use a drawing from a recent piece". Use a recent piece's drawing (free): its lines appear; a line it
   cannot place says "Place it on the drawing".
3. "+ New view": pick a shot by its photo, name it, Create (about 3¢).
4. Drag across the legs, pick Leg gap; "+ Add line" › Depth and draw it.
5. Select a line: set Drawn Across, move the distance and number in "Fine placement"; ⌘Z undoes each.
6. Switch "As published", then "Shot", then back to "Drawing".
7. On a type with sets, choose a set, leave a line out and bring it back (↺).
8. Make the window as small as it goes: the whole drawing stays visible.

## Choices made for you
- Kind follows the measurement you pick (one line, one per part for a list, a sum for a sum). It is shown, and you change it by changing the measurement. Nothing to change here.
- "Drawn at" (the height in the opening) is offered for gap lines drawn across; other lines drawn across move by their ends. Nothing to change here.
- The Views list in the menu shows the views of the guide you are editing (the Original, or the chosen set's). Nothing to change here.
- Changing a view's shot makes that shot's example drawing (about 3¢), unless the view already has one for that shot. Say "ask before making it" to change it.
- Moving a view, removing it and forgetting its kept drawing are in the "⋯" menu of the page header. Nothing to change here.
- The number can sit on the line (as today), above or below it (left or right for upright lines). Nothing to change here.

## Not yet
- The assistant reading your lines and proposing (VA4).
- Lines drawn by example on new pieces (VA5a) and Try on (VA5b).

## Needs you
Nothing.
