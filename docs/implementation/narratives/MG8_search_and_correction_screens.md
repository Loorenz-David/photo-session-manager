# Phase MG8_search_and_correction_screens: Find pieces in Manager, and correct a wrong time

*(Draft from planning; the reviewer rewrites it at approval.)*

## What you can do now
In New session, from 3 typed characters, a group **In Manager** lists Manager's pieces in Manager's order, with SKU,
article number, category, upholstery and a preview photo. Pick one: the new item form is filled in (SKU, barcode =
article number, the item type when a shop type has the same name); confirm and shoot. A piece already on this Mac or in
the shop is shown once, marked **· in Manager**. If Manager is unreachable, a small **Manager unavailable** note
appears and the other results are unchanged. A session's ⋯ menu offers **Time on this item was wrong…** when Manager
has recorded time for it; confirm, and Manager uses its typical time instead. Settings → Manager lists completions that
wait, with the reason; Health names them **Manager completions**.

## Try it yourself
With the local Manager running and the dev app set up as in MG2.
1. New session: type `PSM`. **In Manager** lists `PSMT-01`…`PSMT-05`; `PSMT-01` shows Armchair and its upholstery.
2. Pick `PSMT-03`: SKU `PSMT-03`, barcode `PSMA-03` are filled in; confirm and shoot.
3. Make a local item `PSMT-02` first, then type `PSMT-02`: the Mac row says **· in Manager** and the group does not
   repeat it.
4. After tracking time on `PSMT-01`, its ⋯ menu → **Time on this item was wrong…** → **Mark time as wrong**: **Manager
   will use the typical time**. `tools/manager_local/run.sh read PSMT-01` shows it marked.
5. Replace the key with `wrong` and publish something: Settings → Manager shows **Completions waiting**; paste the
   right key back and save: the list empties.

## Choices made for you
- While Manager wakes, the group says **Starting Manager…** and fills in when ready. Nothing to change here.
- A missing preview shows a plain placeholder. Nothing to change here.
- The correction is offered only when Manager has given this Mac a reference for the piece's photography. Nothing to
  change here.

## Not yet
- The phone's search does not show Manager's pieces.
- No line in the session header saying what Manager will do with a piece (it was "only if cheap").

## Needs you
Nothing.
