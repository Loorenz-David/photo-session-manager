# Phase VA5b_try_on_pieces: Try a view's lines on recent pieces before trusting it

> Draft written at planning (2026-12-09) from `plans/VA5b_try_on_pieces.md`. The reviewer replaces it at approval with
> what was actually built.

## What you can do now
On a view's page, "Try on recent pieces" lists the latest pieces of the type that have a drawing from the view's shot.
Tick some and "Try on N drawings" (about ½¢ each): each shows the view's lines placed exactly as a new piece would get
them. Click a line that landed wrong to mark it; "Fix on the example" takes you back to the drawing with that line
selected and tells the assistant where it went wrong. Nothing is written to the pieces' own drawings.

## Try it yourself
On the work Mac, with its real data. **Paid:** about ½¢ per drawing (about 2¢ for four).
1. Build and open the app (`tools/release/release.sh --sdk <Sony SDK folder>`).
2. On a view, "Try on recent pieces", tick four, "Try on 4 drawings".
3. Click a line that landed wrong; "Fix on the example"; accept or change the assistant's new proposal.
4. Open one of those pieces' sessions: its drawing is unchanged.

## Choices made for you
- Try on shows the 12 newest drawings of the view. Say "show more" to change it.
- Marks are kept while the page is open and forgotten when you leave it. Nothing to change here.

## Not yet
- Nothing from chapter 08E is left. The other Settings categories are redesigned one by one later.

## Needs you
Nothing.
