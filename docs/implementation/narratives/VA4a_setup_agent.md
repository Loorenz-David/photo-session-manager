# Phase VA4a_setup_agent: the assistant that reads your lines (behind the scenes)

## What you can do now
Nothing new is on screen yet. This phase builds the engine for the next one. The app can now send one line you drew on a
view's example to the assistant (about ½¢ a time, counted in AI spending). The assistant sees the example with your
confirmed lines and your new line highlighted. It answers in one of four ways:
- a proposal in plain words (for example "Leg gap, between the front left leg and the front right leg");
- one question with two or three choices;
- an offer to add a shop field the type does not have yet;
- "can't tell".

Every answer is checked before it is used, and its ends are snapped to the drawing the same way your own drags are.
Nothing reaches the guide until you accept it.

You can answer its question, fix a line that landed wrong on a piece, or take over by hand. When the assistant cannot
run, it says why: offline, no key, today's limit reached, or research not set up. Each accepted line is noted with
whether you changed the proposal first.

## Try it yourself
On the work Mac, with its real data. No cost.
1. Build and open the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   tools/release/release.sh --sdk <Sony SDK folder>
   ```
2. Settings → Dimensions → Views: the page works by hand as before.
3. Settings → AI spending: no new cost appears.

The first paid assistant turn happens when the assistant appears on the Views page, in the next phase.

## Choices made for you
- **The picture.** The assistant's picture is the example drawing with its usual white border. Your line is drawn on
  it by the same engine that draws piece drawings, in the highlight colour. The positions it is told and the
  positions it answers with are measured on that same picture, then turned back into positions on the drawing.
  (The review asked for this: the first version marked your line slightly off the place you drew it.)
  Nothing to change here.
- **Model.** The assistant uses the points model at medium effort. Say "use high effort for setup" to change it.
- **Snapping.** An answer's ends snap to the nearest edge of the drawing within about 9 pixels of the drawing, the same
  rule as your drags. Say "snap the assistant's ends wider" or "narrower" to change it.
- **Answers that don't fit.** An answer that does not fit turns the line into "pick a measurement" instead of guessing.
  Examples: a measurement the type does not have, a sum of one, a question with one choice. Also, for now, an end placed
  outside the drawing itself. Say "pull ends outside the drawing back onto its edge" to change the last one.
- **Adding a field.** When you accept the offer to add a shop field, the field is added at once, so the assistant's
  next turn can use it. Nothing to change here.
- **Research not set up.** The assistant reports itself as unavailable when research is not set up, and the other
  assistant actions refuse with the same reason. Nothing to change here.

## Not yet
- The assistant on the Views page (next phase).
- Fourteen small rough edges noted by the reviews. One example: a line can stay "thinking" if the app quits in the
  middle of a turn. None blocks anything; they are listed for the next phases.

## Needs you
Nothing.
