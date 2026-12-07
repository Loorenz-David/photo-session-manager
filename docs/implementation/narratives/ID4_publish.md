# Phase ID4_publish: approved dimension drawings go to the shop

## What you can do now
When you publish a session, its approved dimension drawings now go to the product in your shop. They go as WebP
files, into the file-list field you named in Settings → Shopify, in the order of the item type's views. Settings →
Shopify shows a small pill next to that field's name: **Found**, **Not found in the shop** or **Not a file list**.
Health warns you when the field is missing or has the wrong type. The publish confirmation has a line such as
"Dimension drawings 1 sent · 1 not checked, not sent", with a **Check** button that opens the session. The Publish
button then reads, for example, "Publish 6 + 2 + 1" (main photos + condition photos + drawings). If you change a
measurement after publishing, the drawing is redrawn and the session shows "Changed after publishing". The next
publish replaces the shop's drawings with the new ones.

## Try it yourself
Use a test product only. It needs a product field of type "file list" (images) in the shop your app is connected
to. Create one for trying, for example `custom.test_illustration_drawings`. See "Needs you" below: the one the
build was meant to use is in a different store.
1. Open Settings → **Shopify**, type the field's key in **Dimension drawings key** and save. The pill says **Found**.
   Type a key that does not exist and save: the pill says **Not found in the shop**, and the Health screen says the
   same. Put the right key back.
2. Open a session of an item type that has a dimension guide (for example a chair). Let it draw Front and Side.
   Approve Front and leave Side unchecked.
3. Press **Publish**. The confirmation says "Dimension drawings 1 sent · 1 not checked, not sent". Confirm.
4. In Shopify admin, open the product. The field holds Front's drawing, a `.webp` file named
   `<SKU>-dim-01-….webp`.
5. Change the width in the session. The drawing is redrawn and the session says "Changed after publishing". Publish
   again. The field now holds the new Front drawing.
6. Approve Side and publish again. The field holds both drawings, Front first.
7. Afterwards, delete the test field and the test product in Shopify admin.

If you want to run the automated checks yourself:
```
cd ~/Desktop/Developer/Photo-Session-Manager-illustrator
cargo test -p psm-testkit --test suite -- illustrator::id4_
cd apps/desktop && npx vitest run src/features/publish src/features/settings
```

## Choices made for you
- **A drawing that is missing a line, or waiting for your check, is left out of the publish.** The confirmation says
  how many. It goes on a later publish, once you approve it. Say so if unchecked drawings should block the publish
  instead.
- **Each new version of a drawing is a new file in the shop**, named `<SKU>-dim-<view number>-<12 characters>.webp`.
  The field gets the new list. A publish with no drawing to send never empties the field. Say so if you want old
  files removed from the shop.
- **The product form has no Dimensions step.** The Dimensions strip in the session is where you handle drawings.
- The Health and notification messages write the field's key without quote marks, like the condition-photos
  messages already do.
- While a drawings key is set, the confirmation counts the drawings even when the shop does not have that field.
  Health has already warned you by then, and after publishing the notification says "Dimension drawings were not
  published: …". Say so if the confirmation itself should say "not sent".
- The view number in a file name is the view's place in the item type's guide (Front = 01 when it comes first).
  The name starts with the item's SKU as it appears in its folder name, like photo files do.
- A drawing whose image file is missing is never sent. It counts as "not checked".
- Drawings upload one at a time, after the photos. If the app stops halfway, the next start goes on from the next
  drawing and uploads nothing twice. The progress text says "Uploading dimension drawings i of n". Drawings do not
  count in the photo progress.
- If the app cannot read the "Approve before publishing" setting, it treats it as on, so nothing unchecked is sent.
- The pill in Settings shows the status of the saved key. It disappears while you are typing a new one, until you
  save.
- The "6 + 2 + 1" count is on the Publish button, because the app has no separate publish counter in its header.
- An archived item that only publishes its details still sends its drawings. Archiving deletes the drawings, so in
  practice this applies to drawings made after the item was archived (for example, an item that is only in the shop
  and that you open again).

## Not yet
- **Proof that Shopify accepts WebP files in this field has not been captured.** The build relies on Shopify's
  existing support for WebP images. The recorded check against a real store is still missing (see "Needs you").
- Removing old drawing files from the shop's Files list when a drawing is replaced.
- The measuring tape's panel, inches on the drawing, and editing the drawn lines by hand (later chapters).

## Needs you
**Card 1 — The live WebP check needs the store that has the test field**

*What happened.* Before relying on WebP, the build was meant to send one test drawing to a real store: upload it,
attach it to the test field `custom.test_illustration_drawings`, read it back, then delete everything. That field was
created on 6 December in the store `68c5b4-6a.myshopify.com`. The app's credentials file on this Mac
(`~/.psm_shopify.env`) points to a different store, where that field does not exist. The check stopped at its first
read and created nothing. Running it again on this Mac will stop the same way.

*Why it matters.* Everything else is built and tested against a fake shop. The only open question is whether Shopify
accepts a `.webp` file through this path. It very likely does, because Shopify takes WebP images. The project's rule
is to record that once from the real shop before relying on it.

*Options.*
- **a)** Point the credentials file at `68c5b4-6a.myshopify.com` for one run, then run
  `cargo run -p psm-integrations --example shopify_probe -- sv8` (or ask the orchestrator to run it). It fills in the
  evidence and deletes its test product and files. It never touches the field itself.
- **b)** Allow a test file-list field named `custom.test_illustration_drawings` in the store the credentials point
  to. You create it, or you allow the build to create it. Then run the same command.
- **c)** Accept WebP without the recorded check, and treat step 4 of "Try it yourself" as the proof.

*Recommendation:* **a**. It is one run, needs no new field, and cleans up after itself.

## Orchestrator addendum (2026-12-07, 05:45) — card 1 answered
Answered **a**, under your overnight delegation, without changing the credentials file. I ran the check myself
through your Shopify connection on Beyo Vintage, the shop that holds `custom.test_illustration_drawings`:
- the engine's WebP was uploaded and became a ready `image/webp` file;
- it was attached to the test field on a hidden draft product and read back unchanged;
- Shopify's file host keeps its transparent background, both as WebP and as the PNG it serves to older browsers;
- then the product and the file were deleted. The field itself was not touched.

The evidence is in `docs/intention/evidence/shopify_admin.md` §SV-8. **Shopify accepts the drawings, so nothing from
this milestone needs you.** For step 4 of "Try it yourself", the app's credentials point to your test store
(`test-item-position-scanner`). Create a file-list field there to try publishing, or point the app at Beyo Vintage,
where the test field already exists.
