# Phase SC11_beyond_the_edge: Framing past the photo's edge (the engine part)

## What you can do now
Nothing new appears on screen yet. Under the hood, the app now knows how far a framing may reach past each edge of a
photo. A framing may go past an edge only when studio clean-up applies to the photo, the shot's template gives that side
a margin, and the photo has no perspective correction. The reach is the margin, but never more than the wide plate
covers on that side. Without a wide plate, or with a short one, the limit is 15 %. When you export, the part outside the
photo is filled from the wide plate's floor, developed with the photo's own exposure and colour. Where the plate does not
reach, the set is continued. The photo's own pixels stay exactly as they were.
If something later takes that room away, the framing is marked **needs review** and is never cut back silently. That
covers making the photo a Condition photo, switching clean-up off, lowering the margin, a new wide plate that covers less,
or adding a perspective. Export and publishing then refuse the session and name the photo until you re-frame it. Such a
framing also survives an app restart unchanged, and undo and redo bring it back exactly.

## Try it yourself
About 2 minutes. The editors you would draw with come in the next phase, so this check runs the tests.
1. Open Terminal and run:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   cargo test -p psm-core composition
   cargo test -p psm-testkit --test suite -- native::sc11_beyond_edge::
   ```
2. Every line ends in `ok`. The second command runs 13 checks: past-the-edge exports, the five ways the room can be lost,
   the restart and the undo.

## Choices made for you
- The room past the edge counts on the photo as you see it after turning and flipping. A side with no margin gets none.
- If the wide plate's position was saved before this phase, the app does not know how far it reaches. It then allows the
  15 % minimum.
- Outside the photo, the "is this the object" mask counts as background, so clean-up treats that area as set, never as
  the item.
- Where the wide plate does not reach, the set is continued from the nearest edge, with the same falloff and grain as the
  set extension.
- A photo with no room past its edges sends no "room" value to the Mac or phone screens, and they read a missing value
  as zero. Data for ordinary photos is exactly as before.
- **What the fix changed:** the first review found two places that still assumed zero room. Starting the app pulled a
  framing that reached past the edge back inside the photo. Undo refused to bring such a framing back. Now both use the
  photo's real room. At start-up, a framing that goes further than its room is marked needs review and is not moved. An
  edit from an editor that reaches past the edge is not quietly squeezed back into a preview of another shape: it is
  saved if it fits the room and refused visibly if it does not.
- Kept for the next phase: if you frame past an edge and then turn the photo, undoing the turn is refused. The app
  checks the room for the old turn instead of the new one. You cannot reach this today because no editor draws past the
  edge yet. The next phase fixes it together with the editors. Say "fix it now" if you want it done first.

## Not yet
- Drawing past the edge in the Mac and phone editors, and showing the outside region (the next phase).
- One wide plate per set, as before; no per-shot plates.

## Needs you
Nothing.
