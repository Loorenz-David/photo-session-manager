# Phase CR35_export_shape: The exported drawing's shape is a setting, square by default

## What you can do now
Every dimension drawing the app makes now comes out in one shape, which you choose in Settings → Illustrator → **Exported shape**. The default is Square (1:1), 1600 × 1600 px. The other choices are Portrait (4:5, 3:4, 2:3), Landscape (4:3, 3:2), and As drawn, which is the old behaviour. Nothing is cut off: the whole drawing, with its lines and numbers, is made smaller to fit, centred, and the space around it is transparent. When you change the shape, the drawings of unpublished sessions are redone within seconds, with no AI call and no cost, and they keep their approval. Published sessions keep their old shape until they are redrawn for another reason, so the setting alone never marks a session "Changed after publishing". The card and the large view put the checker pattern only behind the drawing, so the pattern shows the exact frame that goes to the shop.

## Try it yourself
On the work Mac, with its real data.
1. Build and open the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   tools/release/release.sh --sdk <Sony SDK folder>
   ```
2. Settings → Illustrator: **Exported shape** reads Square (1:1).
3. Open an unpublished session that already had a drawing, for example a table that was drawn wide. A few seconds after the app opened, its card is square, with the checker pattern exactly around it. If it was approved, it still is. Settings → AI spending shows no new illustrator cost.
4. Open a published session that has a drawing (one of 9 December). It keeps its shape, and no "Changed after publishing" mark appears.
5. Choose Portrait (4:5). Within seconds the unpublished drawings become tall. Choose Square (1:1) again and they come back square.
6. On the published session, change a width by one centimetre. Its drawing is redrawn square, and the session shows "Changed after publishing · Dimension drawing redrawn".
7. Publish an unpublished session that has a drawing. The drawing in the shop is square.

## Choices made for you
- The choices are listed from square outward (4:5, 3:4, 2:3 get taller; 4:3, 3:2 get wider), with As drawn last. Nothing to change here.
- The 2:3 and 3:2 shapes are 1067 px on the short side (1066.67 rounded). Nothing to change here.
- The white border the drawing always had is kept. The shape only adds transparent space on the two sides that need it. Say "no border inside the shape" to change it.
- When a tall drawing goes into a wide shape (or the other way round), the whole drawing, numbers included, is drawn smaller so it fits. Say "never make the numbers smaller" to change it.
- The first time you open this version, every drawing of an unpublished session is redone as a square, once, at no cost. Nothing to change here.
- If the saved shape is ever damaged, the app reads it as Square and keeps your other illustrator settings. Nothing to change here.
- A session that is being published (uploading, or held waiting for research) is left alone until the publish ends, because the publish is reading that very file. If the publish fails, the session is redone at its next change or the next start. If you retry a failed publish straight away, the drawing can still go out in the old shape. Say "redo it as soon as a publish fails" to change it.
- A drawing that is out of date, failed or being drawn is not redone. Its next drawing uses the new shape. Nothing to change here.
- The redo happens even when "Draw automatically" is off, since it makes no AI call. Say "only with Draw automatically on" to change it.
- Reference drawings kept for the guide, and the guide's pictures in Settings → Dimensions, stay as drawn: they are not sent to the shop. Nothing to change here.
- If a drawing's file cannot be read, that drawing is skipped (the log says so) and the rest of the session goes on. Pressing Redraw on its card draws it again. Nothing to change here.

## Not yet
- Drawings already in the shop are not re-sent. They change the next time their session is published after a redraw.
- The large Place points view still shows the drawing without the frame, since that is where you point, not what is published.
- The drawing's size in the shop is still 1600 px on the long side. There is no setting for it.

## Needs you
Nothing.
