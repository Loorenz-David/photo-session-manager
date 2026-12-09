# Phase CR34_lengths_in_cm: Lengths are decimal fields in centimetres, and extensions are a list

## What you can do now
- **Extensions are editable.** The shop's Extensions field (a list of decimals) can now be edited in the app. On a session, its Details show one box per extension, in order. You can add an entry at the end or remove any one, and typing `45,5` works the same as `45.5`. The shop's minimum is checked for each entry. Removing every entry clears the field the way clearing tags does: the shop keeps its own list. When you publish, the list goes back to the shop, and it is sent only when it really changed (`50` and `50.0` count as the same).
- **The phone edits the list too.**
- **Set conditions work on the list.** For example, "Extensions is greater than 45" is true when any entry is.
- **Guides use your new fields.** In Settings → Dimensions, a guide can now use the shop's `measurements` fields (plain decimals), and the app treats them as centimetres. A line shows "120 cm" or "45.5 cm" with no unit lookup, and the form shows `cm` beside those boxes.
- **Swap a dimension's field.** Each dimension row has a Field picker. Changing it keeps the dimension's lines, in every view and every set. Your drawings are not redrawn because of the swap. The new number appears the next time that value changes.
- **Extensions are drawn as repeated parts.** An Extensions dimension uses a new kind of line, "Repeated parts". You give the part a name (`extension`), pick a side, and can switch on "Show the total". The drawing puts one segment per entry, left to right, each with its own number. The model is asked where each extension starts and ends. If it finds a different number than the field has, the card says "Found 3 extensions, the field has 2" and nothing is guessed. You then place each extension's start and end yourself in Place points.
- **What redraws and what asks the model again.** Changing an entry's value redraws at once with no model call. Changing the number of entries asks the model again, but only when automatic drawing is on and the session is not published.
- **Research and the writer.** Research converts a length it finds to centimetres (47 in becomes 119.4). It never fills the Extensions list. The description writer is given "120 cm" and "Extensions: 50 cm, 50 cm".

## Try it yourself
On the work Mac, with its real data and the shop connected.
1. Build and open the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   tools/release/release.sh --sdk <Sony SDK folder>
   ```
2. Settings → Shop: refresh the shop's fields. A table's Extensions field is now editable in its Details.
3. Settings → Dimensions: in each guide (Chairs, Tables, Sideboards…), use the Field picker of Width, Height, Depth and Seat height to choose the `measurements` field of the same name. The lines stay where they were. Open a session that already has a drawing: the drawing is unchanged.
4. On that session, change the width by one centimetre. The drawing redraws at once, with the number in cm.
5. Settings → Shooting templates → Tables: add the extended-table shot. Then Settings → Dimensions → Tables:
   - add a view from that shot;
   - add Extensions (a "Repeated parts" line appears);
   - set the part name to `extension` and the side to Top;
   - switch "Show the total" on if you want it.
6. On a table session with two extensions, type `50` and `50` in Extensions (Details), then take the extended shot.
7. The drawing shows two 50 cm segments along the top, plus the total if you switched it on. If the card says "Found 3 extensions, the field has 2", open Place points and place each extension's start and end.
8. Publish one test product. Its Extensions in the shop should read 50, 50. If the shop refused the list, the publish says so and names the field.

## Choices made for you
- **Minimum and maximum.** The shop's minimum (and maximum, if one is ever set) is checked for each entry of a list. Single decimal fields are not checked, the same as today. Say "check the minimum on single decimals too" to change it.
- **Defaults.** A list never takes a template default or a saved value. Nothing to change here.
- **Which fields count as centimetres.** A decimal counts as centimetres as soon as any guide uses it, for any item type or set, because a field is one field everywhere. A decimal no guide uses stays an ordinary number. Nothing to change here.
- **Labels after a field swap.** If a dimension's name was just the old field's name, it takes the new field's name. A name you typed yourself is kept. Say "always keep the old name" to change it.
- **Old lines on a list field.** A list dimension can only get new lines of the "Repeated parts" kind. A line it already had is kept, and it shows the sum of the entries until you change it. Say "change old lines to repeated parts automatically" to change it.
- **Starting values for a new parts line.** The part name starts as the dimension's name without its plural `s`. The side starts at Top, and the total is off. You change any of these in the line editor.
- **The model's count.** The model is not told how many extensions to find, so its count is an independent check against the field. Nothing to change here.
- **When your points count.** Points you placed for a part always win over the model's. If you place every part yourself, the line is drawn even when the model counted differently. Nothing to change here.
- **The strip's caption.** The Dimensions strip writes the entries under the drawing, for example "Extensions: 50 cm, 50 cm". Say "no caption" to remove it.
- **Lists without centimetres.** A list that is not a length is given to the writer as "1, 2". Nothing to change here.

## Not yet
- Inches on the drawing. Lengths are always shown in centimetres.
- Other list types from the shop (whole numbers, dimensions) stay read-only.
- The old `custom.*_dimension` fields are not touched. You already moved their values in the shop.
- The extended-table shot is not added for you. You add it in Settings (step 5).
- An older phone build shows Extensions read-only until it is updated.

## Needs you
Nothing.
