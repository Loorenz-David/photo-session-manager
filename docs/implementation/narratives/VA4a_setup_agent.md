# Phase VA4a_setup_agent: The assistant that reads your lines (behind the scenes)

> Draft written at planning (2026-12-09) from `plans/VA4a_setup_agent.md`. The reviewer replaces it at approval with
> what was actually built.

## What you can do now
Nothing new on screen yet. Underneath, the app can now send one line you drew to the assistant (about ½¢ a time, counted
in AI spending): it answers with a proposal in plain words, one question with two or three choices, an offer to add a
missing shop field, or "can't tell". Every answer is checked before it is used, its ends are snapped to the piece exactly
as your own drags are, and nothing reaches the guide until you accept. It also knows when it cannot run (offline, no
key, today's limit, research not set up) and says why.

## Try it yourself
On the work Mac, with its real data. No cost.
1. Build and open the app (`tools/release/release.sh --sdk <Sony SDK folder>`).
2. The Views page works by hand as before; Settings → AI spending shows no new cost.

## Choices made for you
- The assistant uses the points model at medium effort. Say "use high effort for setup" to change it.
- An answer that does not fit (a measurement the type does not have, a sum of one, a question with one choice) turns the line into "pick a measurement" instead of guessing. Nothing to change here.
- Each accepted line is logged with whether you changed the proposal first, so the "accepted without change" share (M-VA1) can be read later. Nothing to change here.

## Not yet
- The assistant on the Views page (VA4b).

## Needs you
Nothing.
