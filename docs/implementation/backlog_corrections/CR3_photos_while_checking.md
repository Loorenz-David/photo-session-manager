# Backlog: CR3_photos_while_checking (reviewer notes; none of them blocks)

- **CR3 reviewer r1 (note): the model is never told what a read's `photos` holds.**
  - EK1 adds `photos: [integer]` to each read in the Observe (with photos) and Condition schemas. `reads()` maps the
    numbers as **indexes** (from 1) of the photos sent. But nothing tells the model so:
    - `OBSERVE` and `CONDITION` (`crates/research/src/stages.rs:48–68`) were not changed.
    - The schema property has no `description`.
    - `MENTION_RULE`, appended to the same instructions, says to name photos by their **label**.
  - The Observe input lists each photo as `{index, role, label}`. Index and label usually differ: in the C6(a) run,
    index 3 is label "4" and index 4 is label "3". A model that answers labels instead of indexes stores evidence that
    names the wrong photos. The owner would then see "From photos 2 4" chips pointing at photos that do not show the
    value. No test can catch this, because the fake model answers what the test scripts.
  - Why it matters: this is the silent-failure path of A35 (6), "which photos". Fix: one sentence in `OBSERVE` and
    `CONDITION`, e.g. "In each read, `photos` lists the indexes of the photos that show it." Bump
    `INSTRUCTIONS_VERSION` to 5 at the same time. Until then, the owner's try-out step 4 (do the chips show the value?)
    is the check. Route: production (a prompt text), small.
- **CR3 reviewer r1 (note): the large view's buttons cannot be reached with Tab.**
  - `LargePhoto` is portalled to `<body>`, outside the modal dialog's focus trap. The radix FocusScope sends focus
    back into the dialog, so Previous / Next / Close work by pointer only. Esc still closes the view.
  - Why it matters: keyboard use only. A35 asks for a close button (Esc), which works. Route: production, small. Either
    give the view its own focus handling or keep arrow keys working while it is open.
- **CR3 reviewer r1 (note): a photo that leaves the form while the large view shows it swallows one Esc.**
  - `LargePhoto` renders nothing when `photoId` is no longer among the photos, but `largePhotoId` stays set.
    `FormDialog.onEscapeKeyDown` keeps treating the view as open: the first Esc clears the invisible view, and only the
    second closes the form.
  - Why it matters: rare (deleting a photo from another window while its large view is open). Fix: clear the id when
    the photo is gone. Route: production, tiny.
- **CR3 reviewer r1 (note): the dialog's outside-pointer guards for the large view are redundant in practice.**
  - `onPointerDownOutside`/`onInteractOutside` check `[data-large-photo]`. Radix already counts pointer events from a
    React portal child as inside the layer, so C2(f) would pass without the guards.
  - Why it matters: no wrong behaviour; the guard is harmless belt-and-braces. Only relevant if `LargePhoto` ever
    leaves the dialog's React tree.
- **CR3 reviewer r1 (note): a run resumed after a restart reads the photo labels again.**
  - Handoff assumption 1. PM2 says labels are taken "at the run's start". `stages::execute` reads them at every
    execution start, so calls made before and after a resume can use different labels if photos moved in between.
  - Why it matters: each call's table is built from the labels it sent, so every stored mention is still the right
    photo. Only the numbers the model saw differ between calls. Book/plan wording, not behaviour.
- **CR3 reviewer r1 (note): a visible step text changed wording outside the plan.**
  - The Observe step detail "marking photo n ignored" now reads "marking index n ignored" (handoff deviation; PM1
    forbids a call index after the word "photo"). The earlier `photo_look` assertion changed with it.
  - Why it matters: cosmetic. The owner sees "marking index 5 ignored: only 3 photos were sent" in a step's detail.
