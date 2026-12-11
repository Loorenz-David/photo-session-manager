# Phase IC4_piece_and_points: the right piece is drawn, drawings come with the session, Place points names its lines

## What you can do now
On a wide shot the drawing is made from the object that sits inside the shot's framing. It is no longer the largest
object in the photo, so on T1-051226 the table is drawn, not the stool. If a drawing still shows the wrong object,
open its large view, show the photo, tap the right object and press **Redraw from this piece**. The app remembers the
tap for that photo until you change the photo's framing. The research panel's "Cut out the piece" step now says which
object was kept (inside the framing, nearest the centre, or the one you tapped) and how many objects it saw. A
session's drawings are asked for together with its photos, and a session you opened before shows its drawings at
once. **Place points** lists every dimension of the view by name, and only the one you pick moves.

## Try it yourself
On the work Mac, with the signed build. A drawing costs about $0.02 (low quality) plus $0.003 for the check.
1. Open T1-051226. Its drawings appear together with the photos. Open another session and come back: the drawings
   are there at once.
2. Open the wide shot's drawing (Front) and press **Redraw**. The table is drawn, not the stool. In the research
   panel, the run's step "Cut out the piece" says it kept the object inside the framing and how many it saw.
3. If a drawing still shows the wrong object, open the large view and press **Photo**, then **Tap the piece**. Tap
   the table and press **Redraw from this piece**. Or press **Send back**, type a note, then press **Tap the piece on
   the photo**: the note goes with the tap. The drawing is made again from the table, and today's corrections count
   goes up by one. Press Redraw again later: it still draws the table, and a dot on Photo shows where you tapped.
   Change the photo's framing: the tap is forgotten and the framing decides again.
4. Try step 3 once on a **portrait** (upright) photo too. Check that the dot sits where you tapped and that the
   whole photo is visible. This is the one thing the automatic tests cannot see.
5. **Place points**: the bar lists every dimension of the view by name ("Height · not placed" when it has no line
   yet). Pick "Height" and click or drag its two ends: only Height moves, and the other lines stay where they are,
   drawn plain. Press **Done**.

To see how long each opening took to fetch its drawings, and to run the new checks without spending anything:
```
grep illustrator.listed ~/Library/Application\ Support/com.loorenz.sessionmanager/logs/psm.*.log
cd ~/Desktop/Developer/Photo-Session-Manager
cargo test -p psm-testkit --test suite -- illustrator::ic4_piece::
```

## Choices made for you
- "Lies most within the framing" means the share of the object that is inside the framing. Objects within 5 points
  of the best share count as a tie, and the tie goes to the one nearest the framing's centre. So a small object wholly
  inside and nearer the centre can win over the piece; a tap fixes that. Say "prefer the larger object on a tie" to
  change it.
- Without a framing the whole photo is the frame, so with several objects the one nearest the photo's centre is drawn
  (before, it was the largest). Say "keep the largest when there is no framing" to change it.
- A tap ignores the framing: the object you tapped is drawn even if it lies outside the framing. Say "only accept taps
  inside the framing" to change it.
- The tap is made on the whole photo, the same picture the cut-out looks at, not on the framed crop. Say "tap on the
  framed photo" to change it.
- A tap redraws as a correction and counts toward today's corrections, with or without a note. Say "don't count taps"
  to change it.
- The last drawings of up to eight sessions are remembered while the app runs, not after a restart. Say "remember
  more sessions" or "keep them across restarts" to change it.
- If a drawing of that photo is already being made when you tap, the tap is saved but no second drawing is started
  (as with Send back). The tap is used by that drawing if it has not cut out the piece yet, otherwise by the next
  one. Say "start a fresh drawing after the current one" to change it.
- **Tap the piece** is offered on any drawing that is not removed and not being drawn, including one that still
  needs points. Say "only offer it on drawings to check" to change it.
- In tap mode there is a **Cancel** button, and Esc leaves tap mode before it closes the large view. The tapped
  spot is a small dot. Say "use a crosshair" (or another look) to change it.
- Fetching a session's drawings measured about 1 ms on test data, so the extra work the app does there was left
  as it is. Say "make it faster anyway" if an opening still feels slow (the log line above shows the time).

## Not yet
- The drawing is still made from the whole photo cropped to the chosen object, not from the framed photo; only the
  choice of object uses the framing.
- Pointing at parts of the piece stays with Place points; there is no new way to point at parts.
- The cut-out works on the Mac only (Apple's Vision).
- The dot and the photo in tap mode have not been seen on a real screen with a portrait photo (step 4).

## Needs you
Nothing.
