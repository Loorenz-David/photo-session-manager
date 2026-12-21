# Phase NE16_perspective_core: four-point perspective, the engine underneath

## What you can do now
Nothing new appears on screen yet; the handles you drag come in the next phase. What exists now is the engine behind
them:
- A natively developed photo can carry a **four-point perspective**: four corners of the flat surface (a table top,
  a drawer front) that the app straightens into a true rectangle.
- The app works out the surface's real proportions from the lens's focal length, so a square table top comes out
  square, not stretched. When that cannot be worked out, it keeps the proportions of the four points you set.
- Point sets that would tear the photo are refused: corners that cross, angles that are too sharp, or a surface too
  small.
- The straightened photo has a **usable area**, the part that still holds real picture. Framing is kept inside that
  area, and "reset framing" makes the largest default framing that fits in it.
- Exports and previews are straightened first, and then framed and toned. The subject cut-out follows the same
  straightening, so it stays on the furniture.
- Setting, changing or removing a perspective is one step that one undo reverses. A published item shows as changed.
- Copying, pasting and applying a framing to other photos never carries the perspective. Each photo keeps its own.

## Try it yourself
About 2 minutes. These are the automatic checks; the handles arrive in the next phase.
1. In Terminal:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   cargo test -p psm-testkit --test suite -- native::ne16_perspective::
   cargo test -p psm-core perspective
   ```
2. Every line ends in `ok`.

## Choices made for you
- **Angles and sizes are measured in the photo's real pixels,** not as fractions of the frame. Fractions would make a
  wide photo's angles look different from what they are.
- **If the straightening would reach the horizon,** the frame is cut to the photo's real picture area instead of
  growing without limit. Only extreme corner choices reach this.
- **The default framing is the largest one that fits the usable area.** Straighten is not taken into account for it.
- **When a perspective changes on a framing you set by hand,** the app moves your framing to match and asks you to
  review it. If nothing valid is left, it offers the default instead.
- **Capture One photos take no perspective.** Asking for one gives a clear refusal.
- **The Mac's straightening smooths pixels the way Core Image does** (bilinear), not the slightly sharper "bicubic".
  Say so if exported edges look soft; a sharper method can be added.
- **A copied photo keeps its perspective together with its frame.**
- **The review's fix:** switching a session back to Capture One now removes each photo's perspective in the same step.
  The framing then goes back to the photo's normal size: the default framing if you never touched it, or a
  "please review" proposal if you had framed it yourself. Before the fix, such a photo could no longer be framed or
  reset at all.

## Not yet
- The handles on the photo, the Aspect slider and the K key come in the next phase.
- The colour chart's use of four points comes later.
- A few smaller items are noted for the next phase:
  - Pasting a framing made on a different photo size may be refused where it could have been fitted.
  - "Back to template" and "Re-develop" can make a framing that reaches past the usable area.
  - Undoing an old "remove perspective" after a switch to Capture One can store the perspective again. While the photo
    stays on Capture One nothing changes. A switch back to the app's own development would bring the old perspective
    back.

## Needs you
Nothing.
