# Phase VA4b_assistant_on_views: The assistant proposes, asks, or says it can't tell

> Draft written at planning (2026-12-09) from `plans/VA4b_assistant_on_views.md`. The reviewer replaces it at approval
> with what was actually built.

## What you can do now
When you draw a line on a view's example, it turns grey ("Assistant is reading the line…") and the assistant answers in
the round card: a proposal you accept or change first, one question you answer with a button or in your own words, an
offer to add a shop field the type is missing, or "can't tell", which asks you to pick. You can keep drawing while it
reads. When the card is folded, a badge counts what waits for you and a pill names the newest; clicking it takes you to
that line. The card never opens by itself. When the assistant is off, the button is dimmed, the page says why, and you
work by hand.

## Try it yourself
On the work Mac, with its real data. **Paid:** about ½¢ per line read (about 5¢ here).
1. Build and open the app (`tools/release/release.sh --sdk <Sony SDK folder>`).
2. On a view with its example drawing, drag across the legs: grey, then a proposal. Accept.
3. Draw a line that could be the front or the back legs: it asks; answer with a button, or type and press Enter.
4. Draw a floor clearance on a type without it: it offers to add the shop field.
5. Fold the card (–), draw two lines, wait: the badge counts them; click the pill.
6. Turn the Wi-Fi off and reopen the page: dimmed button, the reason in the hint, lines ask you to pick.
7. Settings → AI spending: the assistant's cost is in today's total.

## Choices made for you
- A line drawn after arming a measurement still goes to the assistant, which proposes the rest. Say "armed lines need no assistant" to change it.
- Asking the assistant clears ⌘Z's history (it is a paid step); accepting can be undone. Nothing to change here.
- The pill shows the line whose answer came last. Nothing to change here.

## Not yet
- New pieces drawn by example (VA5a) and Try on (VA5b).

## Needs you
Nothing.
