# Backlog: CR17_shop_values_review_and_writer (reviewer notes; none of them blocks)

- **CR17 reviewer r1 (note, route: plan): short damage stems match inside other words.**
  - WR1's table is matched as substrings of the lowercased report (`postcheck.rs` `check`, `report.contains(t)`), as
    the contract says. Several new short stems sit inside common words: "ring" (Water, both languages) is inside
    "during", "restoring", "covering" and the Swedish "renovering"; "mark" inside "remarkable"; "slag" inside "inslag";
    "lös" inside "lösning". So a Water Damage field stated "Minor" is never flagged when the report says "restored
    during…" or "renovering", even if it never mentions the water mark.
  - Why it matters: WR1 exists to stop false findings, but these stems now hide real misses, mostly on Swedish reports.
    Correction for the next writer phase: match stems of four letters or fewer at a word start (`\bring`), keep longer
    stems as substrings. Plan lesson: a word table matched by substring needs a check of its short entries against
    the report's ordinary vocabulary.
- **CR17 reviewer r1 (note): every shop search now sends one more Shopify request.**
  - `item_find` always sends the barcode `VariantSearch` (SH5), also for a typed title. One more request per debounced
    search; cheap, but it is spent on queries that cannot be barcodes (spaces, letters).
  - Why it matters: Shopify request budget and latency of the New session list. Option: send it only when the query has
    no whitespace. The `barcode:` filter itself is still unconfirmed (guide book-pending row; try-out step 3).
- **CR17 reviewer r1 (note): a shop variant with a barcode but no SKU is not found by its barcode.**
  - `variant_items` (shared with the SKU search) skips a variant without a SKU before the barcode test. SH5 says "a
    variant is kept when one of its barcodes equals q".
  - Why it matters: probably none (a picked product needs a SKU to become an item), but the narrowing is unstated.
    Plan lesson: SH5 should say whether a SKU-less variant is a hit.
- **CR17 reviewer r1 (note): a stale queue read can bring a decided suggestion back for a moment.**
  - `useReviewDecisions` drops the stored decisions after `reload()` returns, but `useFormState.reload` ignores its own
    answer when a newer read started meanwhile (e.g. the shop read on opening). For the time between the two reads
    the shown form is the old stored one with no pending decision: the decided row shows again until the newer read
    lands.
  - Why it matters: cosmetic and short (the newer read already holds the decision). Correction when U3's hook is next
    touched: drop the decisions when a read that started after they settled is applied, not when the queue's own read
    returns.
- **CR17 reviewer r1 (note): an arrow move less than 0.3 s before the card goes away is not saved.**
  - `PresetPreview` clears the arrows' save timer on unmount (no flush), exactly as the zoom slider already does
    (`TemplatesSection` `useZoomDraft`). A drag saves at release, so it is not affected.
  - Why it matters: switching item type or leaving Settings right after a nudge loses the last move. Rare.
- **CR17 reviewer r1 (note): plan lessons.**
  - C10(a) names one checked state, but the review tab has two (A19: "All checked ✓" with Next to review when a review
    queue exists, the sentence otherwise); the implementer tested both (Assumption 8). A row should name the variant.
  - The Review mode command `cargo test -p psm-research --test engine cr17_shop_read:: cr17_writer_rules::` is
    rejected by cargo (two filters need `--`); the reviewer ran it with `--`.
  - The implementer wrote the tracker actor as `codex` on the prompt's instruction while running on Claude Opus.
