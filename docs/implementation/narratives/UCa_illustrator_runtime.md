# Phase UCa_illustrator_runtime: The illustrator stops drawing rough outlines by itself, follows a moved photo, and says when it is busy

*(Draft written by the planner on 2026-12-16; the implementer updates it at the end of the phase.)*

## What you can do now
- When the AI drawing cannot be made (no key, no credit, the day's limit, offline, the AI call fails), the app no
  longer makes the rough local outline in its place. The drawing is marked **Failed** with a plain reason, for
  example "No AI key is set" or "No AI credit left", and it waits for you to press **Redraw**. Nothing retries by
  itself. A setting lets you have the old behaviour back; it starts off, and its switch arrives in the next phase.
- A rough outline made earlier no longer counts as "drawn": **Draw** makes a real drawing for it, and the automatic
  drawing treats such a view as not drawn yet. The old outline stays on screen until the new drawing replaces it.
- When you change which photo fills a drawing's shot, the drawing follows: the old one is marked out of date and the
  new photo is drawn by itself (when automatic drawing is on and the session is not published). **Redraw** also uses
  the photo that is in the shot now.
- Pressing Draw, Redraw, Send back, Tap the piece or Use other attempt on a drawing that is already waiting or
  drawing is now refused with a clear answer, instead of silently doing nothing. The next phase shows the words.
- Behind the scenes, the app knows each waiting drawing's place in line and which sessions have drawings that need
  you; the next phase shows it.
- When a measurement arrives while a drawing is being made, a short placing run follows by itself, so the new line
  is placed without a second paid drawing.
- Each delivered drawing writes one line in the log with its size and where the piece sits, which helps find
  off-centre drawings.

## Try it yourself
1. In Terminal, start the app on the test data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-uc-illustrator/apps/desktop
   PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev
   ```
2. In Settings › Research, remove the OpenAI key for a moment. Open a session with a Dimensions drawing and press
   **Redraw**: after a moment the card says **Failed** with "No AI key is set". No rough outline appears.
3. Put the key back and press **Redraw**: a real drawing comes.
4. In a chair session, put another photo in the drawing's shot: the old drawing fades, and the new photo is drawn by
   itself.

## Choices made for you
- A missing setting reads as off; your settings file is not rewritten.
- The provider's own words about credit or quota show as "No AI credit left"; other failures say "The AI drawing
  failed:" followed by the provider's words.
- A refused tap answers with an error the screen can recognise, not a second kind of success.
- The placing run that follows a late measurement only happens where automatic runs happen today (automatic drawing
  on, session not published).
- Send back and Tap the piece keep correcting the drawing you opened them on, even if the shot's photo changed.

## Not yet
- The Settings switch, the card's "Waiting" words, the refusal words and the pill in the sessions list come in the
  next phase (UCb).

## Needs you
Nothing.
