# Phase CR35_export_shape: The exported drawing's shape is a setting, square by default

## What you can do now
Every dimension drawing the app makes now comes out in one shape, square by default: 1600 × 1600 px. Until now it took the drawing's own shape, so a table came out wide, a cabinet tall and a chair square.

Settings → Illustrator has a new row, **Exported shape**:
- Square (1:1), the default;
- Portrait (4:5), Portrait (3:4) and Portrait (2:3);
- Landscape (4:3) and Landscape (3:2);
- As drawn, which is the old behaviour.

Nothing is cut off. The whole drawing, with its lines and numbers, is made smaller to fit inside the shape and centred. The space around it is transparent, so on the shop's white page it simply looks like white space. The long side stays 1600 px.

When you change the shape, the drawings of every **unpublished** session are redone in the background within seconds:
- no AI is asked, so there is no cost;
- an approved drawing stays approved.

Drawings of **published** sessions, including the ones already in the shop, keep their old shape. They change only when they are redrawn for another reason, for example when you change a width or press Redraw. So changing the setting never marks a published session "Changed after publishing" by itself.

The card in the Dimensions strip and the large view now draw the grey-and-white checker pattern only behind the drawing itself. That pattern is the drawing's exact frame, so what you approve is what gets published.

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
- A session that is being published (uploading, or held waiting for research) is left alone until the publish ends, because the publish is reading that very file. If the publish fails, the session is redone at its next change or the next start. Nothing to change here.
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
