# Phase CR41_lines_reach_drawings: Lines you change in Settings reach your drawings without a restart

*Planning draft (2026-12-11). The implementer rewrites this after the build, from what was actually built and checked.*

## What you can do now
When you change a view's lines in Settings → Dimensions, your sessions' drawings follow within a few seconds. You no
longer have to restart the app. This covers changing a line's side, row or placement, adding or removing a line,
moving it on the example drawing, accepting a line the assistant proposed, and the same changes inside a set.

An unpublished drawing whose lines changed is redrawn with no AI call, and its approval is kept. A published session
gets exactly what it would have got after a restart, as before. Several quick changes in a row are handled together:
each drawing is redrawn once, with the last change.

## Try it yourself
On the work Mac, with its real data.
1. Build and open the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   tools/release/release.sh --sdk <Sony SDK folder>
   ```
2. Open an unpublished coffee table session whose "front side" drawing is ready. Note where Width is.
3. Go to Settings → Dimensions → Coffee Tables → "front side" and set Width's Side to Top.
4. Go back to the session without restarting. Within a few seconds the drawing shows Width on top. Its approval is as
   it was. Settings → AI spending shows no new illustrator cost.
5. Set Width back to the bottom. The drawing follows again.
6. Open a published coffee table session. It shows what it would have shown after a restart.

## Choices made for you
- **Every save in Dimensions counts, not only line changes.** A measurement's name, whether it is required, a view's
  shot, or leaving something out in a set can also change a drawing. A save that changed nothing costs a quick look at
  that item type's sessions and redraws nothing.
- **All sessions of the item type are looked at.** Each session's own set decides what changed, so only drawings whose
  lines really changed are redrawn.
- **Adding a view, or giving a view a shot, draws it within seconds** for unpublished sessions that already have a
  photo in that shot. This is the normal AI drawing, so it costs what a drawing costs. Until now this happened at the
  next restart. Published sessions are never drawn on their own.
- **Changing a set's conditions in Shooting templates is not covered.** The sessions it moves into or out of the set
  follow when that session changes, or at the next restart, as today. Say so if you want this to follow at once too.
- **The log** gets one line per change, naming the item type and how many sessions were looked at.

## Not yet
- A set whose conditions changed in Shooting templates still waits, as described above.
- A guide imported from a file while the app is running reaches drawings at the next start.

## Needs you
Nothing.
