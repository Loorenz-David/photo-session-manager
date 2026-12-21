# Phase SC3_finders_and_methods: finding the rollers and choosing how to remove them

## What you can do now
Each studio set can now hold the kinds of roller you use, for example "Violet roller, 60 mm", with how to recognise
it: by its colour, by its outline, and optionally by where it stands (right under a foot of the piece). The app can look
at a photo and find rollers of a kind by colour or by outline, combine overlapping finds into one, and accept a find
only when it is confident enough (80 % by default) and, if you asked for it, close enough to a foot. You can also mark a
roller on one photo yourself with a box; that photo then counts it as found for sure. The app can rebuild a roller's
area from the floor around it when that floor is plain enough, and says "no method" when the floor is too patterned.
Each template shot now carries its own clean-up choices (remove rollers, extend the set, how far the frame may reach
past an edge). Nothing is applied to your photos or shown on screen yet; the next phase puts it into the picture.

## Try it yourself
About 2 minutes. This phase has nothing on screen, so the check is the app's own tests.
1. Open Terminal in the project folder and run:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   cargo test -p psm-testkit --test suite -- native::sc3_finders::
   ```
   Every line should end in `ok` (7 tests): two violet rollers found under a table's feet, nothing found without
   rollers, a violet cushion on top never accepted, grey rollers found by their outline, a close-up where the roller is
   still accepted, a mark kept on one photo only, and a shot's clean-up choices saved and read back.
2. Then run:
   ```
   cargo test -p psm-infra studio
   ```
   Every line should end in `ok` (4 tests): a plain floor is rebuilt invisibly and nothing outside the roller changes,
   a wood-grain floor is refused, and the same photo always gets the same fill.

## Choices made for you
- **The colour search looks only in the lower third of the piece** (plus a small margin), and a patch counts by how much
  of it is exactly your roller's colour. Say so if rollers can also sit higher, for example on a shelf.
- **The outline search slides your roller's shape under each foot of the piece** and reports a match from 70 % up. The
  80 % acceptance bar still applies.
- **A foot is the lowest point of each separate part of the piece's bottom edge**; a find must sit within the kind's
  distance of one of them when you ask for that check. A kind that asks for that check but has no distance set accepts
  nothing, so set a distance or drop the check.
- **"Plain enough floor" is measured in a band around the roller** (3 % of the photo's long side wide), and the fill is a
  smooth colour surface matched to that band plus the band's own fine grain. Say so if you see visible patches later.
- **A photo counts as a close-up** when the piece touches two or more edges of the frame, or covers less than 2 % of it.
  Then rollers are accepted without the "near a foot" check. Both numbers are settings and can be changed.
- **Your marked boxes are stored as fractions of the photo**, so they stay right whatever the photo's size.
- **Saving a roller kind without a confidence bar keeps the bar it had.**

## Not yet
- Nothing is removed from your photos yet, and nothing appears on screen. Putting the clean-up into the picture, the
  small shift that closes the gap under a lifted foot and the soft shadow come in the next phase.
- In a close-up where the piece fills most of the frame, a roller high up in the picture may not be found yet; this
  will be widened when the clean-up is put into the picture.
- Teaching a roller kind from a photo (instead of typing its colour or shape) comes later.
- Rebuilding from a per-shot picture of the empty set, other things to remove (tape marks) and AI finders are not built.
- How well this works on your real rollers and pieces is measured on your first studio day.

## Needs you
Nothing.
