# Phase VA2_measurements: Dimensions gets its own menu and a Measurements page that saves by itself, with ⌘Z

## What you can do now
Settings → Dimensions now slides the left column to its own menu: the item type at the top (only types that have a
shooting template), "Measurements" with how many the type has, then its views, each with the shot it uses, and
"+ New view". The Measurements page lists what the type is measured for, in measuring order, with the shop field
each one shows and that field's kind. You can add one from the shop's fields, rename it, give it a hint, make it
required, move it up or down, point it to another shop field, or remove it. If a view draws it, the app asks first and
names the views. There is no Save button: every change saves by itself, the header says "Saved", and ⌘Z (or the undo
arrow) takes the last change back. On a type whose template has sets, a "Set" choice in the header shows that set's
measurements.

## Try it yourself
On the work Mac, with its real data. No cost.
1. Build and open the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   tools/release/release.sh --sdk <Sony SDK folder>
   ```
2. Settings → Dimensions. The left column slides over: the item type is one of your types with a shooting template,
   "Measurements" shows a count, and the views are listed under "Views".
3. On Measurements, click a measurement, type a new name and press Enter: "Saved" shows. Click outside the field and
   press ⌘Z: the old name is back and "Undone" shows. Type a hint and just wait a moment: "Saved" shows.
4. "+ Add from the shop" › Floor clearance. Move it up with ↑. Click "Remove measurement" (no question: nothing draws
   it). Press ⌘Z three times: the list is as it was.
5. Click "Remove measurement" on a measurement a view draws: the app asks first and names the views. Click Cancel.
6. On a type with sets, choose a set in "Set" at the top. Rows say "Added in this set", and the ones the set leaves out
   are faded at the end with "Left out of this set" and Restore. Leave one out, then press ⌘Z or click Restore. Name,
   hint and Required are greyed out there (they belong to the Original).
7. Click a view under "Views": the views editor you know opens for that type, without its old list of dimensions.
   "+ New view" opens it with the New view form.
8. Make the window as small as it goes: nothing is cut off at the right. Check the ↑/↓ buttons and the faded rows in
   light and dark. Nobody has looked at this page in a real window yet, only in the automatic tests.

## Choices made for you
- The page opens with no measurement chosen; the details appear when you click one, and a measurement you just added is
  chosen for you. Say "open on the first measurement" to change it.
- With no item type chosen yet, the first type in your template list is shown, and choosing another type starts at the
  Original, not a set. Say "remember the last type" to change it.
- The count and the views in the left column are always the Original's, even while the page shows a set. Say "follow
  the set in the left column" to change it.
- "+ New view" and the Views rows open the old views editor until the new Views page arrives. Nothing to change here.
- The measurements, the shop's fields and a set's measurements are read again each time you open the page or choose a
  type or set, so they are never stale. Nothing to change here.
- Changes are sent one after the other, each from what the Mac last saved, so two quick edits never overwrite each other.
  Nothing to change here.
- The order and typed text show at once; a switch, a field choice, an add or a removal shows when the Mac has saved it.
  A failed save says "Not saved" with Retry, shows the reason above the list, and keeps what you typed. Say "show
  everything at once" to change it.
- In a set, leaving out a measurement the set itself added deletes it. ⌘Z adds it back. If the set's lines draw it,
  those lines go too, without a question, and ⌘Z's history is emptied (that is how sets have always worked).
  Say "ask first in a set too" to get the same question as on the Original.
- If a set is deleted in Shooting templates while it is open here, the page goes back to the Original. Nothing to change
  here.
- A faded, left-out row cannot be chosen, only restored. In a set, the count shows only the set's own measurements.
  Nothing to change here.
- The old views editor's first sentence now says where the measurements went, and it no longer says "Make a shooting
  template first" (the left column only offers types that have one). Nothing to change here.
- The page's sentence under the title ("What Tables are measured for, in measuring order.") and the undo names were
  written during the build. Say which words you want to change them.

## Not yet
- The new Views page, which replaces the old views editor and its set bar.
- The assistant's "suggest shop fields this type is missing" on this page.
- When the shop has no fields to offer yet (Shopify not set up), "+ Add from the shop" opens empty with no explanation.

## Needs you
Nothing.
