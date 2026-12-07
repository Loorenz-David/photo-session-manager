# Backlog — ID3_screens (reviewer notes; none blocks)

- **2026-12-07 r1 · strip actions fail silently.** `DimensionsStrip` `run` catches every refusal and only reloads: an
  Approve, Redraw, Draw, Cancel or Remove the engine refuses shows no message; the card just stays as it was. Matters:
  the photographer presses a button, nothing happens, and they are not told why (Send back, Place points and Keep as
  guide do show their errors).
- **2026-12-07 r1 · Place points cannot correct a placed line while another is unplaced.** While any line of the view
  is unplaced only those are listed (handoff assumption 2), so a placed line beside it waits for a second pass.
  Matters a little on views with several spots lines.
- **2026-12-07 r1 · line editor shows schematic lines and has no drag.** 08D §5.1 says "the line appears on the
  example; drag to change the side or row". No row asked for it; lines on the example are a schematic of side and row,
  set with the controls. Worth a row when the editor is next touched.
- **2026-12-07 r1 · needs-check band outline not drawn.** The design page outlines the differing area in amber on a
  needs-check drawing; the list carries no band, so it is not shown (no row asked). Needs a DTO field first.
- **2026-12-07 r1 · a missing example copy shows a broken thumbnail.** `illustrator_examples` falls back to
  `<sha>.jpg` without checking it exists; if both copies are gone the thumbnail is an empty image with no message.
- **2026-12-07 r1 · the large view is not modal.** `DimensionStage` is `role="dialog"` without a focus trap or
  `aria-modal`; Tab can leave it into the workspace under it (handoff assumption 11). The workspace keys are held
  back, so no photo is changed by accident; a screen reader user may lose their place.
