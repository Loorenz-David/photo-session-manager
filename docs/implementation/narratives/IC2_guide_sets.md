# Phase IC2_guide_sets: the dimension guide follows the shooting template's sets

## What you can do now
The dimension guide now follows the sets of your shooting template. In Settings → Dimensions you can step from the
Original to a set, such as "Width greater than 180 cm". There you can:
- give a view the set's own shot, picked by its picture;
- add a dimension or a line;
- leave out a dimension, view or line and bring it back.

Everything a set changes or adds is marked. Everything it does not change follows the Original, including later
edits.

In a session, the drawings use the set the template already chose for that item, and publishing sends them in that
set's order. When an item switches sets, the app adjusts the drawings:
- a view whose only change is its lines is redrawn on the same drawing, at no cost;
- a view whose shot changed goes out of date and is drawn again from the new shot.

## Try it yourself
On the work Mac, with the signed build. A drawing costs about $0.02 (low quality) plus $0.003 for the check.
1. Go to Settings → Shooting templates → Sideboards. Make sure the set "Width greater than 180 cm" exists, and give
   it its own side shot.
   - To make the set: condition **Width Dimension is greater than 180 cm**.
   - To give it a side shot: **Add shot** to the set, then **Replace photo** if you like.
2. Go to Settings → Dimensions → Sideboards. The bar at the top shows Original, then your set. Step to the set.
3. In the set, open the Side view and press its **Shot**. Pick the set's side shot by its picture; it is in the set's
   group.
4. Still in the set:
   - Add the dimension Extension (or another dimension field), then **Add line** for it on Front. The changed and
     added things are marked.
   - **Leave out** Depth, then **Bring back** Depth.
5. Open a session of a sideboard 190 cm wide. The drawings follow the set: the side drawing comes from the set's side
   shot, and Front shows the extra line.
6. Change the width to 120 cm.
   - Front redraws its lines at once, at no cost.
   - The side drawing goes out of date and is drawn again from the Original's side shot.

If you want to run the automated checks yourself:
```
cd ~/Desktop/Developer/Photo-Session-Manager-illustrator
cargo test -p psm-testkit --test suite illustrator::
cargo test -p psm-core --lib dimension_guide
cd apps/desktop && npx vitest run src/features/settings
```

## Choices made for you
- **The guide has no conditions of its own.** The set the shooting template uses for an item is the guide's set too,
  so you choose once, in the template.
- **In a set, everything keeps the Original's order.** Dimensions, views and lines stay in the Original's order, and
  what a set adds comes after it. Say so if you want to reorder inside a set.
- **A view's name is changed in the Original only.** A set changes a view's shot, not its name. A view the set added
  is named in the set.
- **Shots: the Original may use any shot of the template, a set only its own.** In the Original, a view's shot may be
  any shot of the template, including one a set added. In a set, a view's shot is one of that set's shots. "No shot"
  is offered only in the Original.
- **When only a view's lines change, the drawing is kept and only its lines are redrawn.** This happens when the set
  in use changes. A spot the drawing does not know yet, such as "top of the back", costs one small check (about
  $0.003). When the view's shot changes, the drawing goes out of date and is drawn again.
- **A drawing of a view the set leaves out is kept but not shown or published.** It comes back if the item switches
  back to a set that includes the view.
- **Deleting a set in Shooting templates also deletes its guide changes.**
- **In a set, some things are read-only.** A dimension's label, hint and "required", and an Original view's name, can
  only be changed in the Original. The reference drawing beside the editor is hidden in a set.
- **The set bar and the shot picker appear only for templates that have sets.** Templates without sets look and work
  exactly as before.
- **Editing the Original's lines also redraws drawings you already have, at no cost.** This includes items already
  in the shop. Those show "Changed after publishing", and only your Publish replaces their drawings. This was a
  question for you; it was answered "yes, everywhere" so that you can see guide edits on the drawings while you tune
  them. Say "only unpublished items should follow my guide edits" if you want published drawings left as sent.
- **What the fix rounds changed.**
  - First fix, automatic drawing off: a new spot in a view no longer starts a check on its own. That spot's line is
    simply not placed.
  - Second fix: such a drawing still follows later measurement changes. Its card asks you to place that one spot,
    with **Place points**. Before this fix, the drawing silently froze and kept showing an old number.
  - A drawing that still needs points is never sent to the shop.
  - The fixes also made two automated checks stricter: removed guide entries leave no stored set rows behind, and
    the number colour is checked correctly.

## Not yet
- Reordering dimensions, views or lines inside a set.
- Sets in the developer tool's guide import.
- The measuring tape.
- Ten small follow-ups are logged for later. None of them changes what you see today.

## Needs you
Nothing.
