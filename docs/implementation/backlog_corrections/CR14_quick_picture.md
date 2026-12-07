# Backlog: CR14_quick_picture (reviewer notes; none of them blocks)

- **CR14 reviewer r1 (note): a quick file written just before a crash is never removed.**
  - `QuickPictures::keep` writes `<data>/quick/<id>.jpg` and then its row. A failed insert removes the file, but if the
    app dies between the two steps the file has no row. `sweep` only walks rows, so that file stays forever.
  - Why it matters: it breaks "kept at most 24 h" (QP6) in a rare case, about 60–110 KB a time. Route: a later phase
    touching QP6 could also remove files in `quick/` that have no row and are older than a day.
- **CR14 reviewer r1 (note): the phone's own frame leaves early when the Mac kept no quick picture.**
  - `WaitingImage` is shown only while the tile has a picture. If the Mac's view of the exposure has `quick: null` (its
    newest frame was older than 2 s, or the live source had stopped) while the phone had drawn a frame, the phone's frame
    leaves as soon as the Mac's view lands. The tile then shows the sweep alone until the photo arrives.
  - Why it matters: QP7 says the local picture stays until the Mac's picture for that tile has loaded. It is rare, since
    both devices see the same live stream, and nothing wrong is shown. Route: owner try-out step 1; fix only if seen.
- **CR14 reviewer r1 (note): the shutter waits its turn behind an action already on its way.**
  - Through the pending queue (PL4), a shutter pressed while an earlier action awaits its answer is sent only after that
    answer, or after the 8 s bound. This is the order QP7 asks for, but before CR14 the capture was sent at once.
  - Why it matters: on a slow Wi-Fi moment the camera could fire later than the press. Route: owner try-out; if felt,
    the coordinator could let `capture` skip the queue (the Mac's turn is already short, CR13 carry-over (1)).
- **CR14 reviewer r1 (note): the Mac's sweep inverts in the dark theme.**
  - Assumption 7: the base is `--color-accent-600` and the band is `--color-bg`. In the dark theme these swap, so the
    tile shows light with a dark band. C9(a) checks the light theme only.
  - Why it matters: it looks different from the phone's grey-and-white sweep in dark mode. Route: owner (narrative
    "Choices made for you"); two fixed tokens if the owner wants the phone's look everywhere.
- **CR14 reviewer r1 (note): the drop loop in `previews.rs` can cut the preview's events short.**
  - After `complete_preview`, `self.store.photos_for_raw(&entry.raw)?` returns early on a store read error. That would skip
    the `PhotoChanged` events and `record_sidecar` for a preview that is already committed. The drop itself only warns.
  - Why it matters: it is unlikely, but a Capture One preview would then not show until the next read. Route: the next
    phase touching `previews.rs` logs and continues instead of using `?`.
