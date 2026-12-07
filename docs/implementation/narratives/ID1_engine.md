# The drawing engine — what you can do now

## What you can do now
The illustration engine exists as its own package, with no Session Manager code inside, so it can travel to other apps.
From a styled drawing and a view description it clears the white background, finds the piece's outline, places
dimension lines (outer edges, the gap between legs, named spots; straight or following the edge's angle; flipped;
in rows), writes the centimetre numbers from the values you give it, and saves a small transparent WebP. It can also
cut the piece out of a photo with the Mac's own Vision and make a plain drawing without the AI. A command-line tool
runs all of this on one image.

## Try it yourself
Nothing to try in the app yet: the engine is wired into sessions in the next step. If you are curious, the
command-line tool is `cargo run -p psm-illustrate --bin psm-illustrate -- --help` in the illustrator worktree.

## Choices made for you
- One known flaw is carried into the next step on purpose: after the file is made smaller, the lines and numbers on
  about a third of the drawings come out pale grey. The reviewer found it after the two allowed fixes; rather than
  break your two-fix rule, it is the very first task of the next step, with a test on all 15 of your drawings
  (every line column dark, numbers readable, copper only on a highlighted line).
- Lines sit on the drawing's outer outline; the file is transparent wherever the drawing was pure white.

## Not yet
The guide, the automatic drawing in sessions, the strip, the screens and publishing.

## Needs you
Nothing.
