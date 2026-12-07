# Backlog — ID4_publish (reviewer notes; none blocks)

- **2026-12-07 r1 · SV-8 cannot be captured with the host's credentials either.** `~/.psm_shopify.env` names a store
  other than `68c5b4-6a.myshopify.com`, where 08D §15 (4) created `custom.test_illustration_drawings` (reviewer
  checked the domain line by count only, nothing printed). "The orchestrator runs it on the host" will stop at the
  same first read. C5(a) (the grounding of every WebP row) stays open until the owner gives credentials for that store
  or lets the probe use a test field in the store the env names (owner card in the review handoff). Matters: Shopify's
  acceptance of `image/webp` in `stagedUploadsCreate` / `fileCreate` and in a `list.file_reference` value is still
  unproven; the risk is low (Shopify takes WebP images) but rule 17 asks for the capture.
- **2026-12-07 r1 · the confirmation counts drawings as "sent" when the shop lacks the field.** `drawing_partition`
  counts and freezes whenever a key is set (handoff assumption 3), so with a missing or wrong field the popover still
  says "Dimension drawings 1 sent"; only the notification afterwards says they were not published. Health shows the
  field problem beforehand. Matters a little: the confirmation promises something the run will not do; the popover
  could say "not sent: field missing" instead.
- **2026-12-07 r1 · "header count" became the Publish button's label.** The app has no header publish count, so
  "6 + 2 + 1" is on the popover's Publish button (handoff deviation). Matches the 08D prototype; a plan that names a
  header count should say so next time.
- **2026-12-07 r1 · plan's multi-filter cargo commands do not run.** `cargo test -p psm-testkit --test suite a:: b::`
  is refused by cargo; filters after the first need `--` (`--test suite -- a:: b::`). Lesson for the planner's
  Unit test commands and Review mode lines (the reviewer ran them with `--`).
- **2026-12-07 r1 · details-only drawings rest on archived items keeping their illustrations.** C9(c) marks the item
  archived by inserting `item_retention.cleared_at` directly; real clearing deletes the illustrations (KG.3), so an
  archived item publishes drawings only when they were drawn after the clearing (a shop-only item opened in the
  workspace, 10H). Correct per 08D §10, but no test covers the real clearing followed by a new drawing.
- **2026-12-07 r1 · C12(d) compares condition-photo requests by counts, not bytes.** The test compares the number of
  JPEG stagings, photo-side mutation ops, the damage-report writes and its value with and without a drawings key;
  photo stems hold random uids so byte equality is not possible across two apps. `p14_publish_update` passing
  unchanged carries the rest of the row.
- **2026-12-07 r1 · the publish keys drawing files by (illustration, WebP SHA), not by field.** Changing the drawings
  key to another field reuses the already uploaded file ids for the new field (correct: same file); deleting a file in
  Shopify admin leaves a `ready` link pointing to it, as photo links do today (MC-11 behaviour, not new).
