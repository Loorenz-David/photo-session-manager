# Phase VA4b_assistant_on_views: The assistant reads the lines you draw on a view

## What you can do now
Open Settings → Dimensions → a view and draw a line on its example. The assistant reads it. While it reads, the line is grey and dashed and says "Assistant is reading the line…".

The round Assistant card then shows one of four things:
- **A proposal in one sentence.** Press Accept, or change any part first. Changing a part does not accept the proposal for you.
- **One question.** Answer with a button, type your own words and press Enter, or choose "Set it by hand instead".
- **An offer to add a shop field** your type is missing.
- **"I can't tell what this line measures".** You pick the measurement yourself.

You can keep drawing while it reads. A line that waits for your answer has a "?" on the drawing. When the card is folded, a badge counts what waits and a pill names the newest one. Clicking the pill opens that line. The card never opens by itself.

When the assistant can't run (offline, no OpenAI key, today's limit reached, research not set up), its button is dimmed. The drawing and the card say why, every line is set up by hand as before, and the paid drawing buttons are disabled.

## Try it yourself
On the work Mac, with its real data. **This costs money:** each line the assistant reads is about ½¢, about 5¢ for these steps.
1. Build and open the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   tools/release/release.sh --sdk <Sony SDK folder>
   ```
2. Go to Settings → Dimensions → Views and pick a view that has its example drawing. Drag across the legs. The line turns grey and dashed, then blue with a proposal in the card. Read it, then press Accept.
3. Draw a line that could be between the front legs or the back legs. The assistant asks, and a "?" sits on the line. Answer with a button, or type an answer and press Enter.
4. Pick a type without Floor clearance and draw from the floor to the underside. It offers to add the shop field. Add it.
5. Draw two lines. While they are read, fold the card with "–". Drawing a line opens the card, so fold after drawing. When the answers come, the badge counts them and the pill names the newest. Click the pill: the card opens on that line, and the line is selected in the list and on the drawing.
6. Turn the Wi-Fi off and reopen the page. The Assistant button is dimmed and the hint says you are offline. A drawn line asks you to pick its measurement. "Redraw example" is disabled; hover over it to see why.
7. Quit the app while a line is being read, then open it again. The line reads "Could not be placed", and you can set it by hand or delete it.
8. Settings → AI spending: the assistant's cost is in today's total.

## Choices made for you
- "Can't tell" means a line whose last turn was not "set by hand". A line you set by hand, or one the assistant never answered, shows the by-hand card and is not in the badge. Say "show can't tell only when the assistant said so" to narrow it.
- A line the assistant is reading offers nothing in its card and can't be deleted until the answer comes. Say "let me delete a line while it's being read" to change it.
- A line with no measurement yet that the assistant is reading or asking about is called "Line" in the list. Say which name you prefer to change it.
- On a proposal, Fine placement offers only the side. Distance and where the number sits can be set once the line is accepted. Say "let me set distance on a proposal" to change it.
- Changing the measurement on a proposal keeps it a proposal until you press Accept. On a line the assistant couldn't tell, picking the measurement confirms the line at once, as before.
- "Set it by hand instead" can't be undone with ⌘Z, and it doesn't clear ⌘Z's history either. Say "make by hand undoable" to change it.
- If the Mac refuses to ask (for example research was switched off a moment ago), the page says so and the line waits for you to set it by hand.
- The question card also has "Delete line", and the offer to add a shop field keeps "Set it by hand instead". Say "drop them" to remove either.
- "Try again" on a failed example drawing stays enabled when the assistant is off. Say "disable Try again too" to change it.
- A waiting line without a readable history is ordered by when it was drawn.
- Each time the assistant reads a line again counts as a new turn. A turn that failed before it answered keeps its number.
- If you switch item type, set or view while a change is still saving, that change is dropped quietly. The header keeps showing the last save that was made. Say "tell me when a change is dropped" to change it.
- Also carried over from earlier phases: the photo tiles in the New view dialog are now a shared part, and the "↺" button is read out as "Bring back <line>". A line left "reading" by a quit is freed at the next start, and "by hand" waits while a line is being read.

## Not yet
- This phase was not tried in the real app, because the try-out is paid. The steps above are its first real run.
- When the assistant's turn fails (for example, the connection drops), the card doesn't yet say so. After you answer a question, a failed reply shows as "I can't tell what this line measures". This is noted for the next phase that touches the card.
- New pieces drawn by example and "Try on recent pieces" come in the next two phases.

## Needs you
Nothing.
