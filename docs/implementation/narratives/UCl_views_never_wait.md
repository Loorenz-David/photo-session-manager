# Phase UCl_views_never_wait: drawing cards never wait for a shot that is already there

## What you can do now
A drawing card no longer says "waiting for shot N" when the shot is already in its container. If you add a view, or a
session switches to another set, and the photo for it already has its AI drawing, the new view gets that same drawing
with its own lines. No new AI drawing is made and nothing extra is paid. If that photo's last drawing failed, the new
view shows Failed with the same reason straight away, and Redraw is there. A card without a drawing now says what its
shot is doing: "Waiting for shot 2" only when the container is empty, "Preparing shot 2…" while the photo's preview is
being made, and "Shot 2 is ready" with a Draw button when nothing will draw it by itself. Any change to a template (its
shots, presets, order, sets, names or example photos) makes the illustrator look again at that item type's sessions,
as saving a guide already did. The sessions left waiting on 17 December come right at the first start after the
update, with no step from you.

## Try it yourself
1. Start the app on your dev data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-uc2/apps/desktop
   PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev
   ```
2. Open a session from 17 December whose cards said "waiting for shot 3". After a few seconds they show their drawings
   (an OpenAI key must be set, but no new AI drawing is made).
3. Open a session whose drawing is done. In Settings › Dimensions › Views, add a view to the item type's set on a shot
   that is already taken. Go back to the session: the new card says "Waiting · next" or "Drawing…" for a moment, then
   shows the same drawing with its own lines.
4. Optional: the app's log has one line per view placed this way:
   ```
   grep "illustrator.view_placed" ~/Library/Application\ Support/com.loorenz.sessionmanager/logs/psm.*
   ```
5. Take a new shot into an empty container: while its preview is made the card says "Preparing shot 2…", then the
   drawing starts. A container with no shot says "Waiting for shot 2".
6. Turn automatic drawing off (Settings › Illustrator) and drop a photo into an empty container: the card says "Shot 2
   is ready" and offers Draw. Press Draw to start it.

## Choices made for you
- When a photo has had several drawing attempts, "its latest one" is the one queued last. Say so if you want it judged
  differently.
- A view gets the copied drawing at most once per app run. If you cancel that copy, it is not tried again until the
  next start; press Draw to do it sooner. Say "retry it each time" to change this.
- Any template edit counts, even a renamed shot or a new example photo, so the illustrator looks again more often than
  strictly needed. That costs nothing. Say "only shots, presets and order" if you want fewer.
- A template edit that names something that no longer exists makes no one look again.
- The card's "ready" or "preparing" words only refresh the window when one of them actually changes, not on every check.
- The copy uses the photo's latest drawing, which is the AI drawing while the local drawing setting is off (as it is
  now).
- For a moment after a photo's drawing fails, a newly added view can read "Shot N is ready" before it turns to Failed
  on the same check.
- A view that shows a failure copied from its photo carries no drawing, and its approval starts off.
- Copying the drawing redraws every view of that photo, as Draw does today. Your approvals are kept. A view you had
  removed is drawn again, which a later change will fix.

## Not yet
- Choosing another shot for a view by hand, and going back to the container's shot, come in the next phase.
- Published sessions are still never drawn by themselves. Their cards say "Shot N is ready" and you press Draw.

## Needs you
Nothing.
