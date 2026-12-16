# Phase UCb_illustrator_status_screens: You can see where every drawing stands, here and in the sessions list

*(Draft written by the planner on 2026-12-16; the implementer updates it at the end of the phase.)*

## What you can do now
- Settings › Illustrator has a new switch, **Use the local drawing when the AI drawing cannot be made**. It is off:
  a drawing that cannot be made waits for Redraw. Turn it on to get the rough local outline instead.
- A drawing you asked for says **Waiting…** the moment you tap, then **Waiting · 2 before it** (or **Waiting ·
  next**) while it is in line, then **Drawing…** when its turn comes.
- Tapping a drawing that is already in line or being drawn says **Already waiting** or **Already drawing** on the
  card for a few seconds.
- The sessions list, the header and the labels show a drawing pill beside the AI pill: **Drawing…**, **Drawing waits
  · 1 before it**, **Drawings need you · 2**, or **Drawing failed**. When a session's drawings are done, a notice
  **Drawings ready for <SKU>** appears once.

## Try it yourself
1. Start the app on the test data (same Terminal lines as the previous phase:
   `cd ~/Desktop/Developer/Photo-Session-Manager-uc-illustrator/apps/desktop` then
   `PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev`).
2. Open Settings › Illustrator: the new switch is there and off.
3. Start research in one session, then open another with drawings and press **Redraw**: the card says **Waiting…**
   at once, then **Waiting · 1 before it**, then **Drawing…**. (A real drawing needs your OpenAI key.)
4. Press **Redraw** again while it draws: the card says **Already drawing**.
5. Go back to the sessions list: the row shows **Drawing…**; when it ends, **Drawings ready for <SKU>** appears once.

## Choices made for you
- The refusal words stay on the card for up to 4 seconds, or until the drawings change.
- "Waiting…" shows between your tap and the app's answer. Drawing actions are AI calls, so they are not "instant"
  actions with an undo.
- A waiting card counts the run being made now, so "1 before it" can mean research is running.
- A published session shows a drawing pill only while one of its drawings is waiting or being drawn.
- The "ready" notice is skipped when the drawings ended failed; the pill already says so.
- Pill colours follow the existing pills; nothing new.

## Not yet
- More accurate placing and centred drawings come in UCc; drawings in the AI review in UCd; framing in UCe.

## Needs you
Nothing.
