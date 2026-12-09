# Phase CR34_lengths_in_cm: Lengths are plain numbers in centimetres, and extensions are an editable list drawn as repeated parts

## What you can do now
The shop's Extensions field can now be edited in the app, on the Mac and on the phone. It shows one box per extension, in order, with Add and remove, and `45,5` counts the same as `45.5`. It is sent back to the shop only when the list really changed, so `50` and `50.0` count as the same. A plain decimal or list field used by any Dimensions guide is treated as centimetres everywhere:
- the drawing shows "120 cm" without looking up a unit;
- the form shows `cm` beside the box;
- research converts what it finds to centimetres (47 in becomes 119.4);
- the description writer is given "120 cm" and "50 cm, 50 cm".

In Settings → Dimensions, each dimension has a Field picker. Use it to move Width, Height and the rest to the new `measurements` fields. The lines stay, and no drawing is redrawn until a value changes. Extensions are drawn as a new kind of line, "Repeated parts": one segment per entry along one side, each with its own number, and an optional total. If the model counts a different number of extensions than the field has, the card says so ("Found 3 extensions, the field has 2"). Nothing is guessed, and you place each extension's start and end yourself in Place points.

## Try it yourself
On the work Mac, with its real data and the shop connected.
1. Build and open the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   tools/release/release.sh --sdk <Sony SDK folder>
   ```
2. Settings → Shop: refresh the shop's fields. Open a table: its Extensions field in Details now shows one box per entry, an Add button, and a × on each box.
3. Settings → Dimensions: in each guide (Chairs, Tables, Sideboards…), use the Field picker on Width, Height, Depth and Seat height to choose the `measurements` field of the same name. The lines stay where they were. Open a session that already has a drawing: the drawing is unchanged.
4. On that session, change the width by one centimetre. The drawing redraws at once with the new number in cm, and no model is asked.
5. Settings → Shooting templates → Tables: add the extended-table shot.
6. Settings → Dimensions → Tables:
   1. Add a view from that shot.
   2. Add Extensions with "Add dimension".
   3. In the new view's line editor, add a line for Extensions. It starts as "Repeated parts" with the part name `extension` on the top side.
   4. Switch "Show the total" on if you want it.
7. On a table session with two extensions, type `50` and `50` in Extensions (Details), then take the extended shot.
8. The drawing shows two 50 cm segments along the top (and the total if you switched it on). The card's caption reads "Extensions: 50 cm, 50 cm". If the card says "Found 3 extensions, the field has 2", open Place points and place "Extension 1" and "Extension 2" by their start and end.
9. Change one entry to `55`: the drawing redraws with the new number and no model call. Add a third `50` instead: with automatic drawing on, the model is asked again where the extensions are.
10. Publish one test product. Its Extensions in the shop should read 50, 50. If the shop refuses the list, the publish says so and names the field.

## Choices made for you
- The shop's minimum (and a maximum, if one is ever set) is checked on each entry of a list. Single decimals are not checked, the same as before. Say "check the minimum on single decimals too" to change it.
- A list never takes a template default or a saved value. Say "let lists have defaults" to change it.
- A decimal counts as centimetres as soon as any guide, for any item type or set, uses it. A decimal that no guide uses stays an ordinary number. Say "only count it in the guide of the item's type" to change it.
- After a field swap, a dimension whose name was just the old field's name takes the new field's name, and a name you typed yourself is kept. Say "always keep the old name" to change it.
- In a set, the Field picker appears only on dimensions the set added. The Original's dimensions are swapped in the Original. Say "let a set swap the Original's fields" to change it.
- A new view starts with lines for your other dimensions but not for a list. You add the list's line yourself, and it starts as Repeated parts. Say "start new views with a parts line too" to change it.
- A list dimension can only get new lines of the Repeated parts kind. A line it already had is kept and shows the sum of the entries. Say "change old lines to repeated parts automatically" to change it.
- A new parts line is named after the field, lower-cased without a trailing "s" ("Extensions" gives `extension`), on the top side with the total off. You can change all of these in the line editor.
- The model is not told how many extensions to expect, so its count is an independent check. Nothing to change here.
- Points you place for a part always win over the model's. If you place every part, the line is drawn even when the model counted differently. Nothing to change here.
- When only an entry's value changes, the line redraws without a call. When the number of entries changes, the model is asked again, but only with automatic drawing on, the session unpublished and no drawing of that photo already running. Otherwise the card waits for your points. Say "never ask again by itself" to change it.
- The strip's caption uses the dimension's name, or the field's name when the dimension has none. Say "no caption" to remove it.
- A "greater than" or "is any of" condition on a list is true when any one entry matches, compared as numbers. Say "all entries must match" to change it.
- On the Mac, a box with something that is not a number says "Not a number" and nothing is written. On the phone, the list is sent only when every box holds a number. Nothing to change here.
- Research must answer a length with a unit (mm, cm, m or in). A bare number is refused rather than guessed as centimetres. Say "read a bare number as centimetres" to change it.
- Research never fills a list, and the search window never offers one. The description writer is given lists that are not lengths as "1, 2". Nothing to change here.

## Not yet
- Inches on the drawing. Lengths are always shown in centimetres.
- Other list types from the shop (whole numbers, dimensions) stay read-only.
- The old `custom.*_dimension` fields are not touched. You already moved their values in the shop.
- The extended-table shot is not added for you (step 5).
- The phone does not check the shop's minimum for each entry. A negative extension typed there is saved but marked invalid, and you fix it on the Mac.

## Needs you
Nothing.
