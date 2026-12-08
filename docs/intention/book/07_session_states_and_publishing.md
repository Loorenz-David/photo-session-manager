# 07 — Session states and publishing

## Status (derived; complete order, first match wins)
1. `publishing` — a publish item for this session is in `prepare`, `upload`, `update` or `describe`.
2. `failed` — the latest publish item is `failed` and the session has never been published.
3. `published` — `published_at` set and not dirty.
4. `ready` — at least one `main` photo, and every non-deleted photo is reviewed and has its
   adjusted preview.
5. `in_progress` — otherwise (including an empty session).
List rows show, in this order of precedence: Publishing n%, Publish failed (+ Retry), Description
failed, Published, Ready · Publish, In progress (+ "n to review"). The Open filter is everything
except `published`.

## Dirty
Any photo change (add, classify, reorder, move, delete, undo, or a Capture One retouch of a
reviewed photo: 07B) sets `dirty`; a published session
therefore returns to `ready` or `in_progress`. Attribute edits alone do not set dirty (they are
sent on the next publish regardless).

**Changed after publishing (owner correction A10, 2026-11-18).** A published session that is dirty
never reopens silently: its list row and its header say **"Changed after publishing"** with the
reasons — *n new photos* (photos that arrived after the publish), *n photos edited in Capture One*
(07B adjustments), *edited in the app* (review, move, crop by hand, template action, undo), or, for
changes made before reasons were recorded, that the reason is not known. Next to it, **"Keep as
published"** marks the session published again as it is, without publishing: the photos that
arrived after the publish are **denied** (so no later publish sends them; Deny's undo window and
RAW clean-up apply as usual), and the session's current changes count as published. It is one undo
step; undo restores the photos and the changed state. Nothing is moved to Unassigned and nothing is
published by itself.

## Completion without an integration (H6, M7)
With no integration configured the header action is **Export**. It writes the session's main and
condition photos through the provider's web recipe into
`<export folder>/<SKU>/<SKU>_<NN>_<main|condition>.jpg` in order, plus `item.json` with the
attribute values. The export is also step one of every publish.

## Publish (integration configured)
- Entry points: the session header Publish popover, "Ready · Publish" on a row, or batch
  "Review & publish N" → form queue → "Publish N confirmed".
  **Amended (owner 2026-11-28, changelog A35 (8)):** batch "Review & publish N" opens the confirmation popover for
  all N directly; there is no form queue.
  **Amended (owner 2026-12-08, changelog E13): more batch actions.** Every unpublished session row can be ticked, not
  only ready ones. The dark selection bar keeps **Review & publish N**, where N counts the selected sessions that can be
  published (disabled at 0), and gains a white **⋯** button on its right that opens a small menu:
  - **Research again (n)** — "Run again" (08B, a `manual` run) for each selected session that has photos and whose
    research is not queued or running; the others are skipped and the toast says how many were queued and skipped.
    This is how sessions whose research stopped (for example when a provider ran out of credit) are restarted together.
  - **Write texts again (n)** — the publication writer (08C) again for each selected session whose research has
    finished; the others are skipped, the toast says so.
  Both follow the research prerequisites and the day limit as a single Run again does; nothing is published.
- The popover is the **confirmation surface** (H1): main thumbnails in order, condition
  thumbnails, product-details fill count, the note "n unreviewed photos will not be published"
  (N2: unreviewed photos are excluded from every publish and export), the gallery-removal count
  (N1), and the create-item
  note for local items. Confirming writes `publish_runs` + `publish_items` with the exact summary.
- Steps per item, each a resumable job (H4, M4):
  1. `prepare` — create the item on the integration if `create_pending`; export files (above).
  2. `upload` — for each main photo, then each condition photo: skip if a `photo_links` row is
     already `ready`; otherwise stage, upload, attach, poll to ready. Progress "Uploading n of N".
  3. `update` — make the gallery exactly the session's Main list in order (N1 mirror: add
     missing, reorder, remove platform media the session does not own), set attribute values
     including the condition-photo attribute, verify by reading back.
  4. `describe` — post-MVP: agent writes the description. MVP: skipped unless a manual
     description exists, which is sent in `update`.
  5. `done` — `published_at`, `dirty = false`, notification row "Published · time".
- Publishing never blocks the workspace; rows show live progress.

## Failure and retry
A failed step marks the item `failed` with the reason; photos that uploaded keep their links.
Retry re-runs from the failed step only. No step deletes or replaces integration data except the
gallery removals announced on the confirmation popover (N1).
