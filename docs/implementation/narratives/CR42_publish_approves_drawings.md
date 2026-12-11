# Phase CR42_publish_approves_drawings: Confirming the publish approves the drawings

*Planning draft (2026-12-11). The implementer rewrites this after the build, from what was actually built and checked.*

## What you can do now
You no longer have to approve each drawing by hand. When you confirm a session in the Publish window, every drawing
that is To check or Needs check is approved and sent in that publish. This includes drawings the check flagged. You can
still approve by hand beforehand, as today.

Before you confirm, the window says what will happen, for example "Dimension drawings: 2 sent, 1 approved by this
publish (1 flagged by the check)". A Check button beside it opens the session, so a look is one click away, but it is
never required.

Drawings that are not ready are not approved and not sent. That means drawings still being drawn, drawings that need
points, out-of-date drawings and failed ones. The window counts them: "· 1 not ready, not sent".

After the publish, a drawing approved this way says "Approved by publishing" on its card. A drawing you approved
yourself still says "Approved". Unapprove works on both.

If a publish stops halfway and resumes, it sends the same drawings without asking again. With approval turned off in
Settings, the same drawings are approved and sent, including flagged ones.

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
7. Unapprove one drawing, then approve it by hand: it says "Approved".
8. Remove a drawing and publish again: it is not sent, and the others stay.

## Choices made for you
- **Unapprove does not keep a drawing out of the next publish.** The next confirmation approves it again, and the
  window counts it among "approved by this publish". To keep a drawing out, Remove it.
- **"Not ready" counts only drawings that exist and cannot be sent:** still drawing, needs points, out of date, failed.
  A view whose shot was never taken, and a drawing you removed, are not counted. Otherwise a view you never shoot would
  say "1 not ready" on every publish.
- **The approval is written at the moment you confirm,** together with the list of what is sent. A refused
  confirmation approves nothing. A drawing that is redrawn or goes out of date in that instant is not approved and not
  sent.
- **A drawing that becomes ready while the window is open** is approved and sent too. The window updates its counts
  when a session's drawings change, so this is rare.
- **If the shop's drawings field is missing,** the drawings are still approved. They are not sent, and the publish says
  so as today. They go out with the next publish once the field is fixed.
- **The window's words** are the ones above. Say so if you want them shorter.
- **The log** gets one line per publish that approved drawings, with how many and how many were flagged.

## Not yet
- The phone shows no drawings, so nothing changes there.
- Approving from the writer's Accept is not part of this. The Publish window is the step.

## Needs you
Nothing.
