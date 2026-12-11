# Phase CR43_place_points_parts: Points land where you tap, placed leaves stay placed, and Settings uses the lines' names

## What you can do now
Place points now draws its handles and lines exactly where you tap, whatever the shape of the window, and they stay on
the drawing when you resize it. On a table with extensions, a leaf you placed by hand reads as placed when you open
Place points again, even while another leaf still has no points, and Reset points works on it; the drawing still waits
for every leaf before it leaves Needs points. When Done saves something and a line or leaf still has no place, Place
points stays open on the first one and says so ("Saved. Extension 2 still needs its points."); Done again or Cancel
closes it. In Settings, the example drawing's crossing note and As published name lines the way the Lines list does
("Extensions", "Width + Extensions"), never with a field key like `measurements.extensions`.

## Try it yourself
On the work Mac, with its real data.
1. Build and open the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   tools/release/release.sh --sdk <Sony SDK folder>
   ```
2. Open the extending table session whose "flat front extended" drawing says "Show where each extension starts and
   ends".
3. Make the window narrow and tall, then click Place points. Tap where Extension 1 starts and ends on the tabletop. The
   handles and the line appear exactly where you tapped. Resize the window: they stay on the tabletop.
4. Click Done. Place points stays open on Extension 2 and says "Saved. Extension 2 still needs its points."
5. Click Done again: it closes. Open Place points again: Extension 1 reads placed, and Reset points works on it.
6. Place Extension 2 and click Done: it closes, and the drawing leaves Needs points.
7. Go to Settings → Dimensions → Tables → "flat front extended". If lines cross on the example drawing, the note names
   them "Extensions" and "Width + Extensions", never `measurements.…`.

## Choices made for you
- **"The first one still missing" is the first in the Lines list's order.** Say so if you want a different order (for
  example, the line you were last working on).
- **A leaf you half placed is kept.** If you set only one end of a leaf before Done, that end stays on screen while the
  leaves you finished are saved. One thing to know: the next tap after that message moves that end again rather than
  placing the other one; say so if you want the next tap to place the missing end instead.
- **A second Done always closes**, even if something is still missing, so you are never held in Place points and can
  finish later. Say so if you want it to keep asking.
- **Done closes at once when you changed nothing**, as before; the message only appears after Done saved something.

## Not yet
- The drawing's own message on its card for a line placed "as in the example" ("Show where … goes") can still show a
  field key when that measurement has no name of its own. This round left the card's messages unchanged; it is noted
  for a later correction.

## Needs you
Nothing.
