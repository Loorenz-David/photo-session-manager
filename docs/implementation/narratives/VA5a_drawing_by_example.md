# Phase VA5a_drawing_by_example: New pieces get the lines you drew by example

> Draft written at planning (2026-12-09) from `plans/VA5a_drawing_by_example.md`. The reviewer replaces it at approval
> with what was actually built.

## What you can do now
A line no outer-edge or gap rule could describe is now placed on each new piece by one call per drawing (about ½¢): the
app shows the model the view's example with its lines and your words for each end, and the new drawing, and takes the
ends it finds, but only if they lie on the piece's outline. Your own points still win, the numbers always come from the
piece's values, and a line that is not found asks for its points as before. Lines from before this change keep working
until you edit them.

## Try it yourself
On the work Mac, with its real data. **Paid:** about ½¢ per new drawing that has such lines.
1. Build and open the app (`tools/release/release.sh --sdk <Sony SDK folder>`).
2. In Settings, confirm a line between two inner edges that no rule matches.
3. Let a new piece of that type be drawn: the line is there without asking for points (or the card says "Show where … goes").
4. Settings → AI spending: the call is counted.

## Choices made for you
- The call uses the instruction and answer shape of the 9 December live test unchanged, at medium effort. Nothing to change here.
- A found end farther from the outline than the spots call allows is not used. Nothing to change here.
- Each call is logged with how many lines were found, so the "landing right" share (M-VA2) can be read later. Nothing to change here.

## Not yet
- Try on recent pieces on screen (VA5b).

## Needs you
Nothing.
