# Phase VA2_measurements: Dimensions › Measurements, always saved, with ⌘Z

> Draft written at planning (2026-12-09) from `plans/VA2_measurements.md`. The reviewer replaces it at approval with
> what was actually built.

## What you can do now
Settings → Dimensions slides to its own menu: the item type at the top, Measurements with how many there are, and the
type's views. The Measurements page lists what the type is measured for, in measuring order. You add a measurement from
the shop's fields, rename it, give it a hint, make it required, move it up or down, point it to another shop field, or
remove it (the app asks first when a view draws it). There is no Save button: every change is saved at once and says
"Saved", and ⌘Z (or the undo arrow) takes it back. On a type with sets you choose the set at the top of the page.

## Try it yourself
On the work Mac, with its real data. No cost.
1. Build and open the app (`tools/release/release.sh --sdk <Sony SDK folder>`).
2. Settings → Dimensions: the item type is one with a shooting template; Measurements shows its count; the views are
   listed underneath.
3. Rename a measurement and press Enter: "Saved". Press ⌘Z: the old name is back, "Undone".
4. "+ Add from the shop" › Floor clearance; move it up; remove it (no question: nothing draws it); ⌘Z three times.
5. Remove a measurement a view draws: the app names the views first; Cancel.
6. On a type with sets, choose a set: rows say "Added in this set" or "Left out of this set"; leave one out and restore it.
7. Click a view under Views: the views editor you know opens for that type.

## Choices made for you
- The page is one column, as in the design: the list, then the chosen measurement's details under it. Say "details beside the list" to change it.
- An empty name falls back to the shop field's name, as before. Nothing to change here.
- Removing a measurement a view draws cannot be undone with ⌘Z, because you confirmed it in a dialog. Nothing to change here.
- Switching item type or set starts a fresh undo history. Nothing to change here.
- In a set, a measurement's name, hint and required are the Original's (changed in the Original), as before. Nothing to change here.
- Until the new Views page arrives, the Views rows open the old views editor, with its own set bar. Nothing to change here.

## Not yet
- The new Views page (VA3b).
- The assistant's "suggest shop fields this type is missing" on this page (not in this chapter).

## Needs you
Nothing.
