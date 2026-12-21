# Phase SC2_registration: lining up the wide plate with each photo

## What you can do now
Behind the scenes, every photo developed by the app's own engine is now lined up against your set's wide plate (the
picture of the empty set) as soon as it arrives. The app gives one of three results: **lined up** (it knows exactly how
the plate sits inside the photo), **doesn't match** (the scene changed, for example the floor was moved), or **nothing
to hold on to** (a plain white floor gives the app no marks to compare). The result is kept per photo and per plate, and
the plate's own small working copy and outline of anything standing on the set are kept beside the plate. Taking a new
wide plate lines it up again with the photos that still follow the set, and leaves photos you have already confirmed
alone. The strictness of the matching is a setting, so it can be tuned on your first studio day. Nothing is visible on
screen yet: later phases use the result to find the set's outline in each photo and to extend the set past its edges.

## Try it yourself
About 2 minutes. This phase has nothing on screen, so the check is the app's own tests.
1. Open Terminal in the project folder and run:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   cargo test -p psm-testkit --test suite -- native::sc2_registration::
   ```
2. Every line should end in `ok` (9 tests): a shifted and slightly turned photo lines up to within a pixel, a different
   floor doesn't match, a white field has nothing to hold on to, running it twice gives the same answer, a stricter
   setting changes the result, and a new plate reaches only the photos that still follow the set.

## Choices made for you
- **The app finds its own marks on the floor** (corners in the floor's colours, away from the piece) and fits the
  alignment itself, with no extra library. Say so if you would rather use an established vision library.
- **The photo's working copy is made again when it is lined up**, rather than kept as a second file. It costs a moment of
  work per photo; say so if you prefer it kept on disk.
- **The wide plate used is the one of the set that is active when the photo is processed.** With your single studio set
  this makes no difference. With several sets, a new plate or a changed setting would also line up photos taken in
  another set; this will be narrowed to each photo's own set when photos start remembering their set (a later phase).
  Say so if you want that sooner.
- **Changing the matching strictness re-checks the photos that still follow the set**, never confirmed ones.

## Not yet
- Using the result: the set's outline in each photo and extending the set past the frame come in later phases.
- On a plain white floor "nothing to hold on to" may be the usual result; how often is checked on your first studio day.
- Set marks (tape lines on the floor as extra reference points) are not built; the app is ready to add them later.
- Nothing on screen.

## Needs you
Nothing.
