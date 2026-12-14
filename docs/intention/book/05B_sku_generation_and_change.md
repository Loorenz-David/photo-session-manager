# 05B — SKU generation and SKU change (owner card 2)

Owner decision 2026-10-25 (chapter 15 R31, chapter 16 entry 16): **a new local item's SKU is
proposed by the app from a prefix and is editable before confirming; an item's SKU stays
editable after photos exist.** This chapter is the authority on both rules; chapter 05 (items),
05A MC-2 and MC-8, and 07A MC-11/MC-13 point here.

## MC-22 — SKU proposal, the stored folder key, and SKU change

**Proposal.** Setting `sku_prefix` (string, set once in Settings; empty or absent = no
proposal). In New session's "Create '…'" row the SKU box is pre-filled with
`<prefix>-<NNNN>`, where `NNNN` = 1 + the largest integer `n` among local items whose SKU matches
`^<prefix>-(\d+)$` exactly (case-sensitive), or 1 if none, zero-padded to at least 4 digits. The
box stays editable; the SKU sent is what the box holds at confirmation. When an integration is
configured and reachable, a proposed or typed SKU that `item.search` finds in the shop is shown
as "<SKU> is already in the shop" and the create action is disabled until it changes (the
proposal advances to the next free number). No prefix → the box starts empty and is required.

**Stored folder key.** `items.folder_key` is computed from the SKU (MC-8) at creation and
**follows the SKU while the item has no photo row in any of its sessions**. From the first photo
row on, or from the first camera delivery the ledger commits to one of its sessions (chapter 10E MC-33, **ratify R-I28**),
whichever comes first, it is **frozen**: it names the capture folder (MC-2), and that folder is never renamed
(captures already in it keep their paths; MC-1 identity is unchanged). Session attribution (MC-2
rule 2) and upload filenames (07A MC-11) use the stored `items.folder_key`, never a key
recomputed from the current SKU.

**SKU change.** An item's SKU may change at any time, including after photos and after
publishing. The new SKU must be unique and its `folder_key`, ignoring case, must not equal
another item's stored folder key or the folder key of another item's current SKU (R-I11 refusal
message). With an integration configured and reachable, a SKU found on another shop product is
refused ("<SKU> is already in the shop").

**Export.** The export folder and file names (MC-8) use `folder_key(current SKU)`, and
`item.json` carries the current SKU. An export under a previous SKU stays where it is, untouched.

**Publish.** `prepare`'s search by SKU (07A MC-11) uses the current SKU. For a linked item, the
`update` step writes the default variant's SKU and barcode when they differ from the remote
values, and reads them back (diff write, as 07A MC-13: never clears a value the app does not
hold). An identity edit does not make the session dirty; it goes out on the next publish, like
an attribute edit.

**Invariant (M29).** After any sequence of SKU edits, every capture of an item lands in, and is
attributed from, the one folder named by its stored key; the export folder and `item.json` use
the current SKU; after the next publish the shop product's variant SKU equals the current SKU.
No proposal is ever confirmed while the shop holds that SKU on another product (when reachable).

## MC-22 amended — the house SKU, as Manager makes it (owner 2026-12-14, E38; correction MGC5)

Owner: "we should generate that sku just like the manager application generates them … so that i don't have to
manually create it but they are automatically made like the manager does today; if i have to change it then i can do
that by going to the session in details". Decisions the same day: **every new item** (a Manager pick and a plain
"Create '…'", on the Mac and on the phone); a type without a house prefix **asks for the SKU**; the prefix table is a
**fixed copy of Manager's**. This replaces **Proposal** above; the stored folder key, SKU change, export, publish and
M29 are unchanged.

**House SKU.** `<prefix><N>-<DDMMYY>`, e.g. `Ch3-141226` (Manager: `domain/items/sku_prefixes.py`,
`services/queries/items/suggest_item_sku.py`; Manager's suggestion route needs a signed-in user, so the app computes the
same value itself).
1. **Prefix.** From the item type, through a fixed table copied from Manager's `ITEM_CATEGORY_SKU_PREFIXES` (keyed by
   Manager's category names, which are the shop's product types: 09D §5): Armchairs `Ach`, Bar Cabinets `Bc`, Bedside
   Tables `Bst`, Bookshelves `Bsh`, Carpets `Cpt`, Chest of Drawers `Chd`, Coffee Tables `Ct`, Dining Chairs `Ch`,
   Dining Tables `T`, Easy Chairs `Esc`, Hall Tables `Ht`, Highboards `Hb`, Lamps `Lp`, Mirrors `M`, Nest Of Tables
   `Nt`, Porcelain `Prc`, Posters `Pst`, Seating Benches `Stb`, Secretary Cabinets `Sct`, Shelving Units `Shu`,
   Sideboards `Sd`, Side Tables `Sdt`, Sofas `Sf`, Stools `Sto`, Storage Cabinets `Stc`, Wardrobes `Wdb`, Writing Desks
   `Wd` (27). The type matches a key trimmed and ignoring case (09D §5's rule for types). The table lives in core as
   data, with no Manager word in core (H7); a change in Manager's table needs an app update (owner: fixed copy).
2. **Day.** `DDMMYY` = the Mac's local calendar day when the proposal is made (Manager's form uses the device's local
   day too).
3. **Number.** `N` = 1 + the largest `n` among this Mac's items whose SKU matches `^<prefix>(\d+)-?<DDMMYY>$` ignoring
   case (Manager's pattern: the number follows the prefix directly, so `Sd` never matches `Sdt3` and `Ch` never matches
   `Chd1`; the dash is optional), or 1. No padding.
4. **Free elsewhere.** Starting at `N`, a candidate is skipped while the shop finds it on a product (`item.search`, as
   today) **or** Manager holds an item with that SKU (Manager's item search by `sku`, exact match ignoring case), up to
   50 candidates. A source that is not configured, unreachable, asleep or failing is not asked again for this
   proposal; the proposal never waits for Manager to wake (09D MC-MG15) and never fails because of it. Nothing is
   reserved: two Macs proposing at the same moment are told apart by the existing refusals at create (SKU collision,
   "already in the shop"), as Manager's own form is.
5. **No house prefix** (no type chosen yet, or a type not in the table): the earlier `<sku_prefix>-<NNNN>` proposal when
   `sku_prefix` is set, otherwise no proposal: the SKU box starts empty and is required, on the Mac and on the phone.

**Where it shows.** The SKU box of a new item (Mac New session; phone New item sheet) is filled with the house SKU of
the chosen type, and **follows the type** while the photographer has not typed in it (a changed type proposes again; a
typed SKU is kept). A Manager hit that has its own SKU keeps it (09D §5). The box stays editable; the SKU sent is what
the box holds at confirmation; the checks at create are unchanged. On the phone the New item sheet gains this editable
SKU box (required), so a Manager hit and "New item" can always be started, with or without a proposal. Later changes go
through the session's details as today (SKU change above).

**Invariant (M29 addendum).** A proposed house SKU has the table's prefix for the item's type, today's date code, and a
number one above the largest of that prefix and day on this Mac, skipping only numbers the shop or Manager were found
to hold.
