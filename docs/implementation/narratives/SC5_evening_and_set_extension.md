# Phase SC5_evening_and_set_extension: an even white background, and the set continued past its edges

## What you can do now
Clean-up can now do two more things to a natively developed photo. **Even background:** the floor's light fall-off
(brighter near the lights, darker at the far edge) is evened out to the set's reference white, while the piece's own
shadow on the floor is kept, and it follows the photo's exposure. The switch is remembered per set, and a single
photo can be turned on or off on its own. **Set extension:** the app finds the white set's outline on the set's wide
plate (or uses an outline you draw), carries it onto each photo, and replaces whatever lies outside it (a light stand,
a wall) with a continuation of the floor. The piece itself is never touched. If a photo cannot be matched to the wide
plate, nothing outside the set is replaced and the photo is marked "check clean-up". Nothing of this is on screen yet.

## Try it yourself
About 2 minutes. This phase has nothing on screen, so the check is the app's own tests.
1. Open Terminal in the project folder and run:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   cargo test -p psm-testkit --test suite -- native::sc5_evening::
   ```
   Every line should end in `ok` (20 tests, about 20 seconds). Among them: an evened floor within 2 % of the white,
   one stop brighter when the exposure goes up one stop; the piece's pixels left exactly as they were; the switch and
   a photo's own setting surviving a restart; a stand and a wall replaced by the floor; and, with Even background
   on, the replaced area staying as even as the set next to it.
2. Then run:
   ```
   cargo test -p psm-infra --lib
   ```
   Every line should end in `ok`: the floor's shadow map and the automatic set outline are among them.

## Choices made for you
- **The floor's shape is measured once per photo, from the photo itself.** The app fits a smooth curve to the floor
  around the piece, ignores dark spots on a second pass, and stores the result next to the photo. The wide plate is not
  used for this. Say so if you want a different approach.
- **The set is "white enough and connected to the floor at the bottom".** On the wide plate, a pixel is part of the
  set when it is light and nearly colourless and joins the floor. You can always draw the outline yourself instead.
- **The area outside the set is filled row by row from the nearest set floor**, with a faint grain that stays the same
  each time the photo is rendered.
- **With Even background on, that fill keeps the evened white level.** In the first build it brought the floor's
  fall-off back, so the filled area was darker than the evened set beside it (about 20 % darker at the far edge). The
  fix makes it match. With Even background off, the fill still follows the floor's natural fall-off.
- **Turning Even background on or off for the whole set does not by itself redo every photo.** Changing one photo's
  setting redoes that photo. Re-cleaning all photos when the set's switch or outline changes comes in a later phase.
- **The reference white is stored as a colour, not a brightness.** Changing it, or the outline, counts as a new
  version of the set.

## Not yet
- Nothing is on screen: the Even background switch, a photo's own setting, drawing the outline and the "check
  clean-up" list come in later phases.
- When the set's switch or outline changes, photos already cleaned are not redone automatically yet.
- The contact shadow's real strength and the studio calibration come in a later phase.
- Whether stands, walls and lights really disappear on real big pieces, and how often a plain white set fails to
  match its wide plate, is your judgement on the first studio day.

## Needs you
Nothing.
