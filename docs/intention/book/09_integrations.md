# 09 — Integrations

## Shape
Commerce and publishing is one of three integration families; camera and editing providers are
chapter 10. Same rule: `core → service → interface → adapter`, adapters declare capabilities,
nothing platform-specific in core. One commerce adapter (Shopify) in the MVP. No plugin loader,
no registry beyond a settings key.

## Capabilities (declared by the adapter; the UI hides what is absent)
| Capability | Core operation |
|---|---|
| `item.search` | find items by SKU, barcode or title |
| `item.get` | item identity + existing media list with positions |
| `item.create` | create a draft item from SKU, barcode, title |
| `attributes.schema` | definitions translated to core types (chapter 08) |
| `attributes.read` | current values for an item |
| `attributes.write` | write values |
| `media.publish` | upload, attach, order gallery photos |
| `media.attribute_publish` | upload photos for a `media_list` attribute |
| `description.publish` | write the description |
A session can complete without any of them (H6).

## Shopify adapter (MVP)
Admin GraphQL API, version pinned in settings (2026-10 unless the store's evidence says
otherwise). Mapping:
- Item ↔ Product (SKU and barcode on the default variant); `item.create` makes a DRAFT product.
- `attributes.schema` ← product metafield definitions; type map in `07A` MC-13 (field kinds for the form in `evidence/design_handoff.md`).
  `metaobject_reference` and `product_reference` become `reference` (read-only in the form).
- `media.publish`: `stagedUploadsCreate` → upload → `productUpdate` media → poll `READY` →
  `productReorderMedia` → poll job.
- `media.attribute_publish`: `fileCreate` → poll → `metafieldsSet` on the `media_list` attribute.
  The condition photos attribute is the one definition named by the setting
  `integration.condition_photos_key` (initial value `custom.damage_report`, `list.file_reference`,
  images only): chapter 09A MC-24.
- Credentials: client ID and client secret of a Dev Dashboard app; the access token comes from the
  client credentials grant and lives in memory only (chapter 09A MC-23).
- Every write is preceded by a read that checks whether it already happened: by stored external
  ID, then by filename and hash (H4). Tests never touch the live store (fixtures captured once
  from the dev store).

- **Amended 2026-12-01 (owner, changelog D28): a picked product brings its values.** Owner: "when I create a session I
  search through SKU (which I should be able to search through barcode also in the same input field) and then I select
  the product, then for instance tables which already have the extension quantity metafield I still get asked the
  quantity". When a shop product is picked for a new session (newly linked or already linked), all its shop values are
  read into the item before the session-creation step shows, the same read the item form does; a set's conditions and
  the step's fields then see the shop's values. A read that fails does not hold up the session (the step shows what the
  Mac has, as today). The same search box finds a product by its **barcode** as well as by SKU or title, in the shop and
  among the Mac's items. A shop value no longer stays out of the item because an AI proposal for that field exists.

## What stays out of core
Shopify IDs (in `item_links` / `photo_links`), metafield namespaces, GraphQL, media states.
