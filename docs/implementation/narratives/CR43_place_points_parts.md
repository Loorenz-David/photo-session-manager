# Phase CR43_place_points_parts: Place points with parts, and lines named by their names

*Planning draft (2026-12-11). The implementer rewrites this after the build, from what was actually built and checked.*

## What you can do now
- **Handles land where you tap.** Place points draws its handles and lines exactly where you tap, whatever the shape of
  the window. Before, a narrow and tall window drew them higher (or lower) than the tap, even though the points stored
  were right. They also stay on the drawing when you resize the window.
- **A part you placed shows as placed.** On a table with extensions, a leaf you placed by hand now reads as placed when
  you open Place points again, even while another leaf still has no points. Reset points works on it. The drawing
  still waits for every leaf before it leaves Needs points, as before.
- **Done tells you what is left.** When Done saves your points and something still has no place, Place points stays
  open on the first one and says so, for example "Saved. Extension 2 still needs its points." Click Done again (or
  Cancel) to close anyway. When nothing is left, Done closes as before.
- **Settings uses the lines' names.** Settings names lines the way the Lines list does. The crossing note on the
  example drawing now reads "Extensions and Width + Extensions cross …" instead of `measurements.extensions and …`.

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
6. Place Extension 2 and click Done: it closes, and within a moment the drawing leaves Needs points.
7. Go to Settings → Dimensions → Tables → "flat front extended". If lines cross on the example drawing, the note names
   them "Extensions" and "Width + Extensions".

## Choices made for you
- **A second Done always closes**, even if something is still missing. You are never held in Place points, and you can
  finish the rest later. Say so if you want it to keep asking.
- **Done closes at once when you changed nothing**, as before. The message appears only after Done saved something.
- **The message names the first missing line and counts the rest**, for example "Saved. Extension 2 and 1 more still
  need their points." This keeps it short on a chest with many drawers.
- **The example drawing in Settings uses names too.** A line with no sample value shows its name there ("Width"),
  never a field key. The assistant is also told a sum line's name in words ("Width + Extensions").

## Not yet
- Nothing from these four corrections is left for later.

## Needs you
Nothing.
