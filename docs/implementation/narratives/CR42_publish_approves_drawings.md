# Phase CR42_publish_approves_drawings: Confirming the publish approves the drawings

## What you can do now
You no longer have to approve each dimension drawing by hand. When you confirm a session in the Publish window, every
drawing that is To check or Needs check is approved and sent in that publish, including the ones the check flagged.
Before you confirm, the window says what will happen, for example "Dimension drawings: 2 sent, 1 approved by this
publish (1 flagged by the check)", with a Check button one click away (never required). Drawings that are not ready
(still drawing, needs points, out of date, failed) are not approved and not sent, and the window counts them ("· 1 not
ready, not sent"). Afterwards a drawing approved this way says "Approved by publishing" on its card, one you approved
yourself still says "Approved", and Unapprove works on both.

## Try it yourself
On the work Mac, with its real data and Shopify connected.
1. Build and open the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   tools/release/release.sh --sdk <Sony SDK folder>
   ```
2. Open an unpublished session with two drawings: one To check and one Needs check. Approve neither.
3. Click Review & publish. The window says "Dimension drawings: 2 sent, 2 approved by this publish (1 flagged by the
   check)", with a Check button.
4. Click Check: the session opens on its drawings. Nothing is required there. Open Review & publish again and confirm.
5. Both drawings now say "Approved by publishing". The shop's dimension drawings field has both.
6. In a session where a drawing still needs points, the window says "· 1 not ready, not sent". After the publish, that
   drawing is still not approved and is not in the shop.
7. Unapprove one drawing: it goes back to To check (or Needs check). Approve it by hand: it says "Approved".
8. Remove a drawing and publish again: it is not sent, and the others stay.

## Choices made for you
- **Unapprove does not keep a drawing out of the next publish.** The next confirmation approves it again and the window
  counts it among "approved by this publish". To keep a drawing out, Remove it. Say so if you want Unapprove to hold a
  drawing back instead.
- **"Not ready" counts only drawings that exist and cannot be sent.** A view whose shot was never taken and a drawing
  you removed are not counted, so a view you never shoot does not say "1 not ready" on every publish. Say so if you
  want them counted.
- **The approval is written at the moment you confirm, together with the list of what is sent.** A refused
  confirmation approves nothing, and a drawing that is redrawn or goes out of date in that instant is neither approved
  nor sent.
- **A drawing that becomes ready while the window is open is approved and sent too.** The window now refreshes its
  counts whenever a session's drawings change, so what you read is what you confirm.
- **If the shop's drawings field is missing, the drawings are still approved.** They are not sent, the publish says so
  as today, and they go out with the next publish once the field is fixed.
- **With approval turned off in Settings,** the same drawings are approved and sent, flagged ones included.
- **The log** gets one line per publish that approved drawings, with how many and how many were flagged.
- **Drawings approved before this change** read as approved by you ("Approved").
- **Test details with no effect on you:** the automatic tests approve one drawing through the app's own Approve rather
  than by editing the database, check two related outcomes in one test where they share a setup, and change a height
  value through the normal attribute path to trigger a free redraw.

## Not yet
- The phone shows no drawings, so nothing changes there.
- Approving from the writer's Accept is not part of this. The Publish window is the step that approves.

## Needs you
Nothing.
