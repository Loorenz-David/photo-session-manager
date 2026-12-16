# Phase UCb_illustrator_status_screens: You can see where every drawing stands, on the card and in the sessions list

## What you can do now
Settings › Illustrator has a new switch, **Use the local drawing when the AI drawing cannot be made**. It is off, so a drawing the AI cannot make fails and waits for Redraw instead of becoming a rough outline. A drawing's card and its large view now say **Waiting · 2 before it** (or **Waiting · next**) while the drawing is in line, and **Drawing…** with the moving dots only while it is actually being drawn. When you press Draw, Redraw, Use other attempt, Send back or Tap the piece, the card says **Waiting…** straight away. If that drawing is already in line or being drawn, it says **Already waiting** or **Already drawing** for a few seconds and nothing else changes. The sessions list, the labels list and the session header show a drawing pill beside the AI and writer pills (**Drawing…**, **Drawing waits · 1 before it**, **Drawings need you · 2**, **Drawing failed**), and a notice **Drawings ready for <SKU>** appears once when a session's drawings finish.

## Try it yourself
1. Start the app on the test data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-uc-illustrator/apps/desktop
   PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev
   ```
2. Open Settings › Illustrator. The switch **Use the local drawing when the AI drawing cannot be made** is there and off.
3. Start research in one session. Then open another session that has drawings and press **Redraw** on a card. The card says **Waiting…** at once, then **Waiting · 1 before it** (or **Waiting · next**), then **Drawing…** with the dots when its turn comes. Open the large view: it says the same thing. (A real drawing needs your OpenAI key.)
4. While it draws, press **Send back** or **Tap the piece** on that card. The card (and the popover) says **Already drawing**, and the words go after a few seconds.
5. Go back to the sessions list. The row shows **Drawing…** beside the AI pill, and the session header and the Labels list show it too. When the drawing ends, **Drawings ready for <SKU>** appears once. A session that needs points shows **Drawings need you · 1**.

## Choices made for you
- The drawing pill uses the colours of the existing AI pill (moving dot while drawing, the waiting, needs-review and failed colours); nothing new. Say so if you want it to look different.
- "Waiting…", "Already drawing" and "Already waiting" take the place of the card's status line while they show. On a card that needs checking or failed, this hides its reason for up to 4 seconds. Ask if you would rather keep the reason visible.
- "Already …" goes when the drawings next change or after 4 seconds, whichever comes first.
- "Waiting…" goes as soon as the card shows the drawing in line or being drawn, or when the app has answered your tap. A very fast drawing can therefore show its result straight away.
- Draw, Redraw and the other buttons no longer grey out while the Mac is answering, so a second tap gets "Already …" instead of being swallowed. Approve, Remove, Cancel and placing points work as before.
- A drawing in line counts the job being run now, even if that job is research, so "1 before it" can mean research is running.
- The notice is skipped when the drawings end in failure, because the pill already says so. It is shown when a session that was drawing leaves the list (for example a published session whose last drawing finished). This also happens if you cancel the only waiting drawing. Say so if that notice should not appear after a cancel.
- A published session shows a drawing pill only while one of its drawings is in line or being drawn.

## Not yet
- More accurate point placing and centred drawings come next. After that, drawings in the AI review, then framing a drawing.
- One older automatic check of the Mac installer, which times the update installer, runs too slowly on this Mac today when many programs are open. This phase did not cause it, and it is noted for the release work.

## Needs you
Nothing.
