# Backlog: CR7_simple_view_and_frame_position (reviewer notes; none of them blocks)

- **CR7 reviewer r1 (note): a zoom change followed at once by a crop drag can lose the drag.**
  - `TemplatesSection.tsx` `useZoomDraft` saves the zoom 300 ms after the slider rests with `{...container.presets,
    zoom}`, where `container` is the one captured when the slider moved. A crop drag released inside those 300 ms
    sends `{zoom, frame_position: new}` first. The zoom timer then fires and sends the old `frame_position`, so the
    stored crop goes back to where it was.
  - Why it matters: the card would show the crop jumping back after a quick slide-then-drag. Rare (the drag must
    finish within 300 ms of letting go of the slider) and no data is lost beyond that one drag. Route: backlog. Fix
    shape: cancel the pending zoom timer when a drag saves (the drag already carries the zoom draft), or read the
    latest presets when the timer fires.
- **CR7 reviewer r1 (note): planner lesson, three survey slips the implementer had to absorb.**
  - The plan's phone fixtures say "shot B", but `chairSession`'s current shot is A (`shots[1]`). The implementer read
    it as the current shot (Assumption 2), which is correct.
  - "The live screen's text is all in `Stage.tsx`" missed `TemplateLayer`'s "TEMPLATE · <name>" label, which
    Invariant SV also removes (Assumption 1).
  - The construction-only list missed `features/workspace/__tests__/t2_template_containers.test.tsx` (a `Presets`
    fixture; disclosed under Deviations).
  - Why it matters: each slip costs an assumption or a deviation, and a less careful round could have missed the label.
    Route: lesson for the planner (when a row changes a rendered element's text, search every component the tree
    renders, and count fixtures by type, not by file name).
