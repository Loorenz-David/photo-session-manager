# Phase CR25_split_frame_and_rule_units: split framing keeps working after the full photo arrives, and set conditions get a unit picker

## What you can do now
You can drag, zoom or press S on a split (or a fixed shape like 1:1) right after Capture One's full photo has arrived, on the Mac and on the phone's Reframe, and it saves. Before, these saves were refused as "invalid split framing" until you made the photo Normal and Split again. A framing you made on the picture you were looking at is now fitted to the full photo and saved. When the full photo replaces the preview, both apps are told, so the Mac's open editor switches to it on its own. If a framing is ever still refused, the Mac's log now has one line that names the photo, the reason and both picture sizes. In Settings → Shooting templates, a set condition on a measurement (width, height, weight) now has a small unit picker. A new condition starts in the unit your items of that type already use. Switching unit converts the numbers you typed, for example 1800 mm becomes 180 cm.

## Try it yourself
On the work Mac and the paired phone. Make the release first:
```
cd ~/Desktop/Developer/Photo-Session-Manager-corrections
tools/release/release.sh --sdk <Sony SDK folder>
```
1. **Split right after the full photo.** Shoot a shot of a split template. As soon as the full photo has arrived (the picture sharpens), open it on the Mac, drag or zoom the split, then press S twice. It saves every time, with no "invalid split framing". Do the same on the phone with Reframe. If anything is still refused, look in the Mac's log for a line starting `composition.refused`.
2. **A set condition in cm.** In Settings → Shooting templates → Sideboards, add a set condition on Width Dimension. It starts in cm, because your sideboards' widths are in cm. Type 180 and choose "greater than". The set's title reads "Width Dimension is greater than 180 cm".
3. **Switch a unit.** On a condition in mm with 1800, pick cm in the unit picker. The number becomes 180 and the title says cm.
4. **The Sideboards set applies.** With only the width condition (greater than 180 cm, or 1800 mm), start a session for a 190 cm sideboard: "Set in use" names the set. Add "Height less than 70 cm" and a 76 cm high sideboard gets the Original.

## Choices made for you
- **Which picture size a save belongs to.** Every save uses the picture size the editor was showing when you made that change. To change this, say "use the size at the moment the save is sent".
- **The editor after the full photo arrives.** The open editor jumps to the photo as now stored, on the full photo. Pressing Esc afterwards goes back to that stored framing, not to the one you saw when you opened the editor on the preview. To change this, say "Esc should go back to where I opened the editor".
- **Which photos are announced.** Only the two places where a full photo is stored (prepared in advance, or delivered to an export) announce a photo whose picture size or framing changed. Other places already announced their changes.
- **Where the starting unit comes from (first step).** The default value set for that field in the type's settings is checked in every group (Details, Condition, Product). The first one in a unit the field allows wins. To change this, say "only look at the Details group".
- **Matching items to a type.** Items count toward "the unit most items use" only when their type name matches exactly.
- **Checking the old unit.** For a measured field that lists its units, the unit you are switching from must be one of them, or nothing is changed.
- **Numbers that don't parse.** When you switch unit, only the numbers that read as numbers are converted and kept. A half-typed value is dropped from that change.
- **Units without a conversion.** Feet and yards have no conversion factor yet, so a number switched to or from them stays as typed. Inches, mm, cm and m convert, exact where possible and otherwise rounded to 4 decimals.
- **Quick-picture framings on the phone** don't send a picture size, because a quick picture's size never changes.

## Not yet
- The 1 px strictness for splits and fixed shapes stays as it was, on purpose: it keeps a split's two halves square in the final file.
- The phone's set-fields step still shows measured values as "Change this on the Mac".
- Small things noted for later; none of them leaves anything wrong for good:
  - An old, known on-screen test of the photo grid still fails now and then when the whole test set runs. It passes when run again.
  - The phone's framing save does its fitting step twice. The second time changes nothing.
  - The build record names the wrong assistant for who built this phase.

## Needs you
Nothing.
