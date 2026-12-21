# Phase SC4_decisions_and_audit: rollers removed in the picture, with a check that nothing else changed

## What you can do now
When clean-up is switched on for a natively developed photo, the app now removes the rollers from the picture itself:
the roller's area is rebuilt from the floor around it, the piece is moved down by exactly the roller's height so its
feet stand on the floor again, and the strip it leaves above is rebuilt too. The app decides once per photo where the
rollers are and how to remove them, and keeps that decision; changing the exposure or a look does not redo it, the
cleaned floor simply follows the new exposure. Every exported file is checked pixel by pixel: if anything outside the
roller areas and the moved piece changed, the clean-up is dropped for that photo and the untouched picture is used
everywhere, with the photo marked "check clean-up". A close-up (where the piece fills the frame) gets its rollers
rebuilt but is not moved, and is also marked for a check. Nothing of this is on screen yet.

## Try it yourself
About 2 minutes. This phase has nothing on screen, so the check is the app's own tests.
1. Open Terminal in the project folder and run:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   cargo test -p psm-testkit --test suite -- native::sc4_decisions::
   ```
   Every line should end in `ok` (8 tests, about 30 seconds): rollers of one colour and of two colours removed and the
   legs back on the floor, a photo without rollers left exactly as it was, a wood-grain floor left alone and marked
   "no method", a close-up rebuilt without moving the piece, a clean-up that touched a pixel elsewhere dropped, a
   look change keeping the decision while the pixels follow, and no plate or analysis work during a render.
2. Then run:
   ```
   cargo test -p psm-core studio_cleanup
   cargo test -p psm-infra studio
   ```
   Every line should end in `ok`: the decision's fingerprint, the per-column move, the area the clean-up may touch,
   the soft contact shadow and the pixel check.

## Choices made for you
- **Each decision is one small file next to the photo's other app-made files**, and the photo's small analysis picture
  is now kept on disk too, so a render never has to look at the photo again. Say so if you would rather not keep them.
- **The piece is moved only when every roller under it and the strip it leaves can be rebuilt**; otherwise nothing is
  moved and the photo is marked "no method". Say so if you would prefer the rebuildable rollers removed and the piece
  left where it is in that case.
- **A floor band under the piece moves with it** (as deep as the tallest roller), so the shadow right under the feet
  follows the piece.
- **A clean-up that failed the pixel check stays off for that photo** until something that changes the decision does
  (a new plate, a roller kind, a mark). Say so if it should be retried by itself.
- **The soft contact shadow is off** until the studio is calibrated in a later phase.
- **The check runs on exports and on the first run after a photo arrives, not on every preview.** A preview could show a
  clean-up the export would refuse; say so if previews should be checked too (it costs time on each preview).
- **Switching clean-up off for a photo does not yet refresh its preview by itself**; the switch you will use comes in a
  later phase and will do that.

## Not yet
- Nothing is on screen: the switch per photo, the "check clean-up" list and seeing the rollers removed in the editor
  come in later phases.
- Which photos are cleaned automatically (main and unreviewed photos, by template shot) comes in a later phase; for now
  only the tests switch it on.
- The evening look, extending the set beyond its edges and the contact shadow's real strength come in later phases.
- Whether the moved pieces look right on real studio photos is your judgement at the try-out on real shots.

## Needs you
Nothing.
