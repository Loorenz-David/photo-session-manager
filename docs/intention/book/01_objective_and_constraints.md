# 01 — Objective and hard constraints

**Outcome.** A photographer positions the piece, presses the shutter, and sorts. Session Manager
turns that into a completed photography session: adjusted photos in the chosen order, split into
main images and condition images, with the item's information filled in, ready to export locally
or to send to the connected platform. For the first customer the platform is Shopify, and the
finished product page shows the gallery in the chosen order and the condition photos in the
condition metafield.

**Hard constraints (never traded for scope).**

| # | Constraint | Why |
|---|---|---|
| H1 | Nothing is written to an external platform without an explicit, recorded confirmation by the photographer. | A wrong image on a live listing is a customer-facing defect. |
| H2 | RAW files are never modified, moved or deleted by Session Manager. **Exception (owner 2026-11-09, 10F):** published, clean items are cleared N days after publish, Shopify being the archive. "Delete" in the UI hides a photo; bytes stay on disk. | Non-destructive; the capture folder belongs to the editing provider. |
| H3 | **Rewritten on ratifying 10K (owner 2026-12-19, changelog N10; chapter 15 R49):** Pixel processing is Session Manager's own, through the native image engine of 10K (and 10L's studio clean-up), behind ports: RAW decoding, development, masks, perspective, composition and a single encode per output. Content-changing edits exist only as 10L defines them. Copying an embedded JPEG out of a RAW stays allowed. The editing provider (Capture One) is an optional external editor until 10K's retirement step. While a photo's development source is Capture One, the earlier rule still holds for it: 10D MC-28's composition renderer and 08A's research copies work from the provider's master and preview. *(Earlier text, 2026-11-04/11-12: no pixel processing except the composition renderer of 10D MC-28 and 08A's research copies; RAW decoding not allowed.)* | Reuse; keeps the codebase small. Framing moved to the app so the final file is exactly the developed image, framed, compressed once. |
| H4 | Every step is idempotent. After a crash at any point, resuming yields the same end state: no lost associations, no duplicate uploads. | Single operator, no engineer on site. |
| H5 | No UI automation of other apps. External applications are driven only through interfaces they publish (Capture One: its AppleScript dictionary). | Breaks on every update otherwise. |
| H6 | The core photography workflow runs with no commerce integration configured. Publishing is optional and last. | Different customers have different systems after photography. |
| H7 | Device-, application- and platform-specific concepts (a camera protocol, Capture One variant ids, Shopify products, metafields, media IDs) never appear in core modules or core tables. They live in adapters and link tables. | A second customer, camera or editor must not require a core rewrite. |
| H8 | Business logic is independent of Tauri, of any HTTP server and of the UI. Tauri commands and events, and any later server, are thin interfaces to application services. | Commercial packaging and the phone remote must not force a rewrite. |
