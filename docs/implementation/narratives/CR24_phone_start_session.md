# Phase CR24_phone_start_session: start a new session from the phone, with the set fields and a barcode scan

## What you can do now
Type in the phone's Sessions search box and you now get three groups. **"Sessions"** lists sessions that already exist. **"Start a new session"** lists items on the Mac that have no session yet, then shop products marked "in the shop". **"New item · PSM-0502"** uses the next free SKU. Tap an item or a product and the phone shows "‹ SKU" at once while the Mac sets it up. If the item's type has sets, a short step shows only the fields those sets use, filled from the shop, with "Set in use: …". Change a field and the set updates, then tap **Start shooting**; otherwise the session opens straight away and the Mac window follows. A button at the right end of the search box takes a photo of a barcode label and puts the number into the box. The Mac's own New session dialog looks and works as before; it now runs on the same shared actions as the phone.

## Try it yourself
On the work Mac (Shopify connected, a SKU prefix set in Settings) and the paired phone, with no session open on the phone. Make the release first:
```
cd ~/Desktop/Developer/Photo-Session-Manager-corrections
tools/release/release.sh --sdk <Sony SDK folder>
```
1. **A shop product.** On the phone, type the SKU of a table whose type has a set on Extension Quantity. It shows under "Start a new session" with "in the shop". Tap it: "‹ SKU" shows at once, then a short step with only Extension Quantity, filled from the shop, and "Set in use: …". Change the number and leave the box: the "Set in use" line follows. Tap **Start shooting**. The session opens and the Mac window shows "Opened on the phone".
2. **A Mac item.** Type the SKU of an item you picked on the Mac without starting its session. It shows without "in the shop". Tap it. If its type has no sets, it opens at once.
3. **New item.** Type something new, for example "oak stool", and tap "New item · PSM-…". Choose the type and tap **Start shooting**. The new item is titled "oak stool".
4. **Scan a barcode.** Tap the barcode button at the right end of the search box and photograph a product's label. The number appears in the box and the product is found. A blank photo says "No barcode found".
5. **The Mac as before.** On the Mac, make a New session: search, pick a shop product, make a new item, fill the properties step. Each works as it did.

## Choices made for you
- **Which fields the step shows.** It shows the fields the type's sets test that the item's form has, in the sets' order; with none, the session opens at once. Say "show every field the sets name" to change this.
- **Fields the phone cannot edit.** A money amount, a measurement, a date or similar shows its value with "Change this on the Mac". Say which kind you want editable on the phone to change this.
- **A Mac item with no sets.** Its shop values are read again in the background after the session opens, so opening is not held up.
- **Numbers.** A comma is read as a decimal point. An empty box clears the field, and so does the "—" choice in a picker.
- **Start shooting with a box still open.** A value you typed but did not leave is sent before the session opens.
- **‹ while a session is being set up.** Between your tap and the Mac's answer, ‹ does nothing, because there is no session to leave yet. Say "let ‹ cancel a start" to change this.
- **The step's ‹** goes back to the list. The session stays made and shows up as a session next time you search.
- **New item needs a SKU prefix.** "New item" only appears when the Mac can propose a SKU, which needs the SKU prefix in Settings. You must pick one of the shop's types; if the types cannot be read, you type one. The title is what you typed in the box, or the SKU if the box is empty.
- **Someone took the SKU meanwhile.** The phone goes back to the list with "That SKU is taken. Try again." and offers the next SKU when you type again.
- **A field the Mac refuses** shows the usual short reason. A Start shooting queued behind it is dropped, so you stay on the list.
- **The scan.** It takes a still photo, not a live view, and reads EAN-13, EAN-8, UPC-A, UPC-E and Code 128. The reader loads at your first scan, from the Mac, never from the internet. If it fails to load, you see "No barcode found".
- **"Nothing found"** shows only when sessions, Mac items and the shop have all answered empty. "New item" still shows under it.

## Not yet
- The rest of the item form, AI, research, pricing, publishing, labels and deleting stay on the Mac.
- Small things noted for later; none of them leaves anything wrong for good:
  - Whether a Mac item is linked to the shop is checked under the name Shopify. A second shop system would need this changed.
  - Typing on the phone can start downloading pictures for search results the phone never shows. That is wasted work on the Mac, but nothing goes wrong.
  - On a slow shop, the wait between tapping a product and its step can be a few seconds, and ‹ does nothing during it.

## Needs you
Nothing.
