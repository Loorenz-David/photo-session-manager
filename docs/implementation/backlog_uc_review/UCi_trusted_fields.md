# UCi_trusted_fields — reviewer notes (r1, 2026-12-16, opus)

Notes never block (flow.md §5). Each: what, why it matters, where it goes.

- **N1 — UCi·C9(d)'s clause "listed in the popover's conflicts" cannot hold.** `partition` skips every `product.title`
  row (WC4.8; must-stay-green `w3_partition_skips_every_product_title_row`, `w3_c3b`), so a title conflict is never
  pending. The test asserts the rest of the row and that the conflict still waits for review (08A §7B.4). Nothing
  wrong reaches the shop: the item's own title is sent. → orchestrator: amend the row to "listed for review"; only if
  the owner wants title conflicts to hold publishing is it a WC4.8 change.
- **N2 — a change to `product.title` trust between the popover and Confirm is not refused.** The confirmation recheck
  compares `n_withheld` and conflict keys, and titles are in neither, so turning title trust on after the popover
  shown makes Confirm accept and send the AI title without `SuggestionsChanged`. Low risk until UCj puts the switch
  on screen. → UCj (or a later PT amendment): include the trusted-title outcome in what the popover shows/rechecks.
- **N3 — until UCj the window keeps its own review rule.** The form's lists, badge and Accept all key list
  (`FormDialog.tsx` `toReview`, `useReviewDecisions.ts` `acceptAllKeys`, `ResearchPanel.tsx`) still list trusted rows,
  while the backend's Accept all leaves them alone and returns a smaller count; the sessions pills already follow
  trust. Planned ("Not here"). → UCj must switch all three to `AttributeValueDto.waits_for_review`.
- **N4 — "Reset research settings to defaults" empties `research.trusted_keys`** (implementer assumption 7) while it
  keeps `fill_keys`. A reset would silently drop every trust switch. → UCj / owner: keep trust beside `fill_keys` on
  reset, or say so on the reset confirmation.
- **N5 — a trusted title accepted at Confirm has no undo step and stays accepted even if the publish run later fails
  or is cancelled** (by contract PT: the confirmation is the recorded confirmation). The owner can still edit the title
  by hand. → narrative "Choices made for you"; no action unless the owner objects.
