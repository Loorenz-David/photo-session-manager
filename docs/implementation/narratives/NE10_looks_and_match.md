# Phase NE10_looks_and_match: looks you can manage, and Match to an approved photo

## What you can do now
There is no new screen yet, but everything the Looks page in Settings needs is now working behind the scenes. The app
can list your looks and say where each one is used: which template shots, which rules, whether Settings uses it as the
main or condition look, and how many photos carry it. Looks can be created, renamed, changed, duplicated and removed.
A look that is still in use cannot be removed. A template shot can name its own look, and the next photo taken in that
shot gets it. **Match to reference** works: give the app an approved picture of a look's reference photo, and it works
out a colour correction that makes the look's rendering match that picture. The correction is stored with the look
and gives exactly the same result after a restart.

## Try it yourself
1. Open Terminal in the project folder and run the Match to reference checks:
   ```
   cargo test -p psm-testkit --test suite -- native::ne10_looks::
   ```
   Every line ends in `ok`. They check four things: a known colour change is found again, a picture of a different
   shape is refused, a later change to the look keeps the match, and the match is the same after a restart.
2. Run the looks commands as the app calls them:
   ```
   cargo test -p psm-desktop --lib ne_tests::ne10
   ```
   Seven lines end in `ok`. They cover the list with where each look is used, save, rename, duplicate, refusing to
   remove a used look, a template shot's look reaching the next photo, Settings refusing a look that does not exist, and
   a look's Before and After pictures.

## Choices made for you
- "Where used" lists template shots first, then rules, then Settings, and gives the number of photos separately. Say
  so if you want another order or grouping.
- Creating a look "from" another look copies its adjustments but not its Match correction. Say so if the copy should
  keep the match too.
- **Duplicate** copies everything, including the Match correction, but not the reference photo. Say so if the copy
  should keep the reference photo.
- A look whose correction was fitted before this phase (with no record of how it was fitted) counts as "fitted".
- The approved picture can be any common image file: JPEG, PNG, TIFF and others. Say so if you want to allow fewer
  kinds.
- The approved picture is compared at the size of the app's own rendering, 384 pixels on the long side, as in the
  measured method.
- Only smooth areas of both pictures count for Match; edges and small shifts are left out.
- A template shot or Settings cannot name a look that does not exist or has been removed.
- Look names lose spaces at the start and end, cannot be empty and can be at most 60 characters long. Say so if you
  want a different limit.
- How a correction was fitted is stored together with its numbers, in the same place.

## Not yet
- The Looks page in Settings and the look field in the template editor come in the next phase. The look picker in
  the photo editor will offer your other looks then too.
- On that page, a look whose reference photo cannot be shown should still open. Right now the reference pictures and
  the look are read together, so a missing reference stops both. This is noted for the next phase.
- Saving a look still updates every photo that follows it straight away. With a large library this could be slow.
  It is noted for a later phase.
- The chart calibration and the Camera baseline card come later.

## Needs you
Nothing.
